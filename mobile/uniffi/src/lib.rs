//! UniFFI facade over the shared Factkeep mobile core, fixture and live.
//!
//! This is the E1 lab proof: the shared fixture core (`factkeep-mobile-core`)
//! and the shared live core (`factkeep-mobile-live`, which talks to the real
//! server's `/v1` API) exposed to Swift and Kotlin through generated UniFFI
//! 0.32 bindings instead of the lab's C ABI.
//!
//! The native shell does not get a struct graph to reimplement. It gets an
//! opaque `AppHandle` whose `dispatch(event_json)` returns the full
//! `AppState` JSON, and `state_json()` returns the current state. For a real
//! signed-in workspace it gets an opaque `LiveApp` with the same state shape
//! plus a `connection` object. All state transitions, counts, network calls
//! and toasts stay in the shared Rust cores.
//!
//! Round 20 (architecture phase 2a, additive) adds the headless UI bridge for the
//! tree renderers; the existing methods and their semantics are unchanged:
//! - `ui_json(context_json)` presents the current screen from the current state as
//!   the golden-shaped `UiTree` JSON (today/settings/devices), or a tiny legacy
//!   sentinel (`{"schema":1,"screen":"...","renderer":"legacy"}`) for any other
//!   screen so the renderer falls back to the legacy view. The live connection is
//!   filled from `LiveCore::connection()` on `LiveApp`; the fixture handle never
//!   carries a live half. The key is never in the context, state or tree.
//! - `revision()` and `set_listener(Option<Box<dyn UiListener>>)`: the revision
//!   starts at 0 and moves once per successful dispatch / refresh / refusal; the
//!   listener is called with the new revision after the state lock is dropped.
//! - `refresh_async()` on `LiveApp` runs the same refresh as the sync `refresh()`
//!   on a worker thread (single-flight), then bumps the revision and wakes the
//!   listener; on `AppHandle` it is a no-op so both generated APIs match.
//!
//! Screens still render legacy by default in phase 2a: only a renderer that asks
//! for `ui_json` uses the tree, and only today/settings/devices have one.

uniffi::setup_scaffolding!();

use std::panic::AssertUnwindSafe;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;

use factkeep_mobile_core::app::{AppCore, AppState, Event};
use factkeep_mobile_core::presenters::{present_devices, present_settings, present_today, PresentConnection, PresentContext, PresentError};
use factkeep_mobile_live::{LiveCore, LiveError};

/// A wake-up listener for the tree renderers.
///
/// `on_ui_changed(revision)` is called after a dispatch, a synchronous refresh or
/// refusal, or an asynchronous refresh completion changed the app state, with the new
/// `revision()`. It is a wake-up only: call `ui_json`/`state_json` to read the new
/// state. The callback runs on whatever thread changed the state (a worker thread for
/// `refresh_async()`), with **no internal lock held**, so a renderer marshals to its
/// main thread. It must not call `dispatch` or `refuse_with_reason` re-entrantly;
/// `ui_json`, `state_json`, `revision` and `set_listener` are safe from inside the
/// callback. A panic in the callback is caught and ignored.
#[uniffi::export(callback_interface)]
pub trait UiListener: Send + Sync {
    fn on_ui_changed(&self, revision: u64);
}

/// The new revision after one successful state change (starts at 1).
fn bump_revision(revision: &AtomicU64) -> u64 {
    revision.fetch_add(1, Ordering::SeqCst) + 1
}

/// Wakes the current listener, if any, with no lock held. The listener is cloned out of
/// its slot first so `set_listener` is safe from inside the callback; a panicking
/// listener is caught so it cannot poison the core.
fn notify_listener(listener: &Mutex<Option<Arc<dyn UiListener>>>, revision: u64) {
    let listener = { listener.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).clone() };
    if let Some(listener) = listener {
        let _ = std::panic::catch_unwind(AssertUnwindSafe(|| listener.on_ui_changed(revision)));
    }
}

/// Replaces or clears the listener slot. The lock only covers the pointer swap, never a
/// callback, so a listener may call `set_listener` from inside `on_ui_changed`.
fn set_listener_slot(listener: &Mutex<Option<Arc<dyn UiListener>>>, replacement: Option<Box<dyn UiListener>>) {
    let mut slot = listener.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    *slot = replacement.map(Arc::from);
}

/// Parses the shell's context JSON: empty (or whitespace) is the default context, `{}`
/// and any partial `PresentContext` work through serde defaults, unknown fields are
/// ignored (a smuggled `key` field is not part of the context and is never echoed).
fn parse_ui_context(context_json: &str) -> Result<PresentContext, FkError> {
    if context_json.trim().is_empty() {
        return Ok(PresentContext::default());
    }
    serde_json::from_str::<PresentContext>(context_json)
        .map_err(|error| FkError::invalid(format!("context is not valid: {error}")))
}

/// The legacy sentinel for screens without a phase-1 presenter: no body, fixed key order,
/// so the renderer falls back to its existing legacy view for that screen.
fn legacy_tree_json(screen: &str, tab: &str) -> String {
    let screen = if !screen.trim().is_empty() {
        screen.trim()
    } else if !tab.trim().is_empty() {
        tab.trim()
    } else {
        "today"
    };
    let quoted = serde_json::to_string(screen).unwrap_or_else(|_| "\"today\"".into());
    format!("{{\"schema\":1,\"screen\":{quoted},\"renderer\":\"legacy\"}}")
}

/// Presents the current screen from the state and context.
///
/// Today/Settings/Devices map to the golden-shaped `UiTree` JSON (the presenters own
/// every label, count and action). Any other screen is the legacy sentinel: the current
/// screen name (falling back to the tab, then `today` when both are empty) with no body.
fn ui_json_from(state: &AppState, ctx: &PresentContext) -> Result<String, FkError> {
    let tree = match state.screen.as_str() {
        "today" => present_today(state, ctx),
        "settings" => present_settings(state, ctx),
        "devices" => present_devices(state, ctx),
        _ => return Ok(legacy_tree_json(&state.screen, &state.tab)),
    };
    serde_json::to_string(&tree).map_err(|error| FkError::invalid(format!("UI tree could not be encoded: {error}")))
}

/// The live connection as the presenters need it: status, address, user, workspace, role,
/// last sync, the error (kind/code/message/retryable), pending and retryable. No key and
/// no secret lives in `Connection`.
fn present_connection(connection: &factkeep_mobile_live::Connection) -> PresentConnection {
    PresentConnection {
        status: connection.status.clone(),
        address: connection.address.clone(),
        user: connection.user.clone(),
        workspace: connection.workspace.clone(),
        role: connection.role.clone(),
        last_sync: connection.last_sync.clone(),
        error: connection.error.as_ref().map(|error| PresentError {
            kind: error.kind.clone(),
            code: error.code.clone(),
            message: error.message.clone(),
            retryable: error.retryable,
        }),
        pending: connection.pending,
        retryable: connection.retryable,
    }
}

/// An error the shared core reports to the native host.
///
/// The message is written for a person: it says what is wrong and what to do
/// next. Swift sees `FkError`, Kotlin sees `FkException`.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum FkError {
    /// The fixture or an event was rejected by the core; nothing was changed.
    // The field is `detail`, not `message`: the Kotlin generator makes a data class
    // property from it, and a property called `message` collides with `Throwable.message`
    // (Kotlin 2.3 refuses to compile the generated bindings).
    #[error("{detail}")]
    InvalidInput { detail: String },

    /// The live server refused the call, the address or key was refused
    /// before any call, or the server could not be reached.
    ///
    /// `kind` is the stable word from the live core (`signedOut`, `offline`,
    /// `forbidden`, ...), `code` is the server's own code when it gave one,
    /// `detail` is written for a person, and `retryable` says whether trying
    /// again can help. The key is never in any of these fields.
    #[error("{kind}: {detail}")]
    Live { kind: String, code: Option<String>, detail: String, retryable: bool },
}

impl FkError {
    fn invalid(message: impl Into<String>) -> Self {
        Self::InvalidInput { detail: message.into() }
    }

    fn live(error: LiveError) -> Self {
        Self::Live { kind: error.kind, code: error.code, detail: error.message, retryable: error.retryable }
    }
}

/// The shared mobile core as the native shells use it.
///
/// Construct it with the fixture JSON, dispatch event JSON, read state JSON.
/// The core is behind a mutex so one handle can be shared across the app;
/// a poisoned lock becomes an ordinary host error instead of a panic across
/// the FFI boundary.
#[derive(uniffi::Object)]
pub struct AppHandle {
    core: Mutex<AppCore>,
    /// Monotonic revision: starts at 0, moves once per successful dispatch.
    revision: AtomicU64,
    /// The renderer's wake-up listener, if any. Cloned out before calling, never locked
    /// while a callback runs.
    listener: Mutex<Option<Arc<dyn UiListener>>>,
}

#[uniffi::export]
impl AppHandle {
    /// Build the app from a fixture. Fails with `FkError.InvalidInput` when the
    /// fixture is not valid for the core.
    #[uniffi::constructor]
    pub fn new(fixture_json: String) -> Result<Arc<Self>, FkError> {
        let core = AppCore::new(&fixture_json).map_err(FkError::invalid)?;
        Ok(Arc::new(Self {
            core: Mutex::new(core),
            revision: AtomicU64::new(0),
            listener: Mutex::new(None),
        }))
    }

    /// Dispatch one event (for example `{"type":"tab","tab":"inbox"}`)
    /// and return the state JSON after it.
    ///
    /// Unknown or malformed events are refused before the core is touched, so
    /// a bad event cannot leave the app in an impossible state.
    pub fn dispatch(&self, event_json: String) -> Result<String, FkError> {
        let event: Event = serde_json::from_str(&event_json)
            .map_err(|error| FkError::invalid(format!("event is not valid: {error}")))?;
        let (state, revision) = {
            let mut core = self.lock()?;
            core.dispatch(&event);
            (core.state_json(), bump_revision(&self.revision))
        };
        // Nothing is locked here: a listener may call ui_json/state_json/revision (and
        // set_listener) without deadlocking. A refused event above bumped nothing.
        notify_listener(&self.listener, revision);
        Ok(state)
    }

    /// The current state JSON, without changing it.
    pub fn state_json(&self) -> Result<String, FkError> {
        let core = self.lock()?;
        Ok(core.state_json())
    }

    /// The headless UI tree for the current screen, as compact JSON.
    ///
    /// `context_json` is `{}` (or empty) or a serialized `PresentContext` (`dialog`,
    /// `busy`, `busyKey`, `connect`, `live`). The fixture handle never has a live
    /// half, so a `live` value in the context is ignored and no banner appears. Today,
    /// Settings and Devices return the golden-shaped `UiTree` (`schema: 1`); any other
    /// screen returns the legacy sentinel `{"schema":1,"screen":"<screen>","renderer":
    /// "legacy"}` with no `body`, so the renderer falls back to its legacy view. Invalid
    /// context JSON is `FkError.InvalidInput` and changes no state or revision. The
    /// key is never in the context or the tree.
    pub fn ui_json(&self, context_json: String) -> Result<String, FkError> {
        let mut context = parse_ui_context(&context_json)?;
        context.live = None;
        let state = {
            let core = self.lock()?;
            core.state().clone()
        };
        ui_json_from(&state, &context)
    }

    /// The current revision: 0 until the first successful dispatch, then +1 per accepted
    /// dispatch (even when the state JSON happens to stay the same). A refused event or a
    /// failed `refresh_async` no-op does not move it.
    pub fn revision(&self) -> u64 {
        self.revision.load(Ordering::SeqCst)
    }

    /// Sets or clears the renderer's wake-up listener. `None` clears it. Replacing the
    /// listener is safe from any thread and from inside a callback; the old listener is
    /// simply no longer called.
    pub fn set_listener(&self, listener: Option<Box<dyn UiListener>>) {
        set_listener_slot(&self.listener, listener);
    }

    /// Uniform with `LiveApp`: the fixture has nothing to refresh, so this is a no-op
    /// (no request, no revision bump, no listener call).
    pub fn refresh_async(&self) {}
}

// Kept outside the exported block: `#[uniffi::export]` exports every method
// it sees, and a mutex guard is not an FFI type. (The listener/revision helpers are
// free functions above; only exported methods live in the exported block.)
impl AppHandle {
    fn lock(&self) -> Result<MutexGuard<'_, AppCore>, FkError> {
        self.core.lock().map_err(|_| FkError::invalid("the app state was poisoned by an earlier panic; build a new AppHandle from the fixture"))
    }
}

/// The Today view model as JSON, derived by the shared core. Kept alongside
/// `AppHandle` to show the facade can also pass through the typed Today API.
#[uniffi::export]
pub fn today_view_json(input_json: String) -> Result<String, FkError> {
    let view = factkeep_mobile_core::today_view(&input_json).map_err(FkError::invalid)?;
    serde_json::to_string(&view).map_err(|error| FkError::invalid(format!("today view could not be encoded: {error}")))
}

/// The live, server-backed core as the native shells use it.
///
/// One `LiveApp` is one signed-in workspace: it owns its own `LiveCore` behind
/// a mutex (there is no global state), talks to the real server through the
/// same `factkeep-store-remote` client as the CLI and desktop, and returns the
/// shared `AppState` JSON plus a `connection` object. The key is never in the
/// state JSON.
///
/// `new` creates the core and loads the workspace once. A bad address, a key
/// the transport refuses, a key the server rejects (`signedOut`) or a server
/// that cannot be reached is a typed `FkError` from the constructor. After
/// that, server failures are data, not exceptions: `refresh`, `dispatch` and
/// `refuse_with_reason` return the state JSON and `connection.status` /
/// `connection.error` say what happened. Only a poisoned lock is an error.
/// The shared state behind a `LiveApp` handle. `refresh_async` keeps an `Arc` of this
/// on its worker thread, so the worker can update the core, bump the revision and wake
/// the listener even after the caller has dropped its handle; the worker never needs the
/// caller's lock, so a listener may re-enter `ui_json`/`state_json` safely.
struct LiveShared {
    core: Mutex<LiveCore>,
    /// Monotonic revision: starts at 0, moves once per successful dispatch, refresh,
    /// refusal or async refresh completion.
    revision: AtomicU64,
    /// The renderer's wake-up listener, if any. Cloned out before calling, never locked
    /// while a callback runs.
    listener: Mutex<Option<Arc<dyn UiListener>>>,
    /// True while a `refresh_async` worker is in flight: a second call is coalesced.
    refresh_in_flight: AtomicBool,
}

/// Clears `refresh_in_flight` when the worker ends: normally (after the core lock and
/// before the listener is called), early on a poisoned lock, or while unwinding, so a
/// failed worker can never wedge `refresh_async`. `clear()` disarms the drop guard so a
/// new worker that starts after the explicit clear keeps the flag true.
struct ClearInFlight(Option<Arc<LiveShared>>);

impl ClearInFlight {
    fn new(shared: Arc<LiveShared>) -> Self {
        Self(Some(shared))
    }

    fn clear(&mut self) {
        if let Some(shared) = self.0.take() {
            shared.refresh_in_flight.store(false, Ordering::SeqCst);
        }
    }
}

impl Drop for ClearInFlight {
    fn drop(&mut self) {
        self.clear();
    }
}

#[derive(uniffi::Object)]
pub struct LiveApp {
    inner: Arc<LiveShared>,
}

#[uniffi::export]
impl LiveApp {
    /// Build a live app for `address` and `key`, and load the workspace once.
    ///
    /// `address` is `https://...`, or `http://` on loopback for the lab.
    /// `offset_minutes` is the person's UTC offset, for the greeting and day.
    ///
    /// Fails with `FkError.Live`: `kind` is `invalid` when the transport
    /// refuses the address or key before any call (`code` `bad_address`), and
    /// the failure kind when the first load does not reach `ready` (for
    /// example `signedOut` for a wrong key, or `offline` for a server that
    /// cannot be reached).
    #[uniffi::constructor]
    pub fn new(address: String, key: String, offset_minutes: i32) -> Result<Arc<Self>, FkError> {
        let mut core = LiveCore::new(&address, &key, offset_minutes).map_err(FkError::live)?;
        core.refresh();
        if core.connection().status != "ready" {
            return Err(match core.connection().error.clone() {
                Some(error) => FkError::live(error),
                None => FkError::Live {
                    kind: core.connection().status.clone(),
                    code: None,
                    detail: "the live server did not become ready; check the address and key".into(),
                    retryable: core.connection().retryable,
                },
            });
        }
        Ok(Arc::new(Self {
            inner: Arc::new(LiveShared {
                core: Mutex::new(core),
                revision: AtomicU64::new(0),
                listener: Mutex::new(None),
                refresh_in_flight: AtomicBool::new(false),
            }),
        }))
    }

    /// Ask the server again and return the state JSON after the attempt.
    ///
    /// A failed refresh does not throw: the last good data stays on screen and
    /// `connection.status` and `connection.error` say what went wrong. A successful call
    /// bumps `revision()` and wakes the listener after the lock is dropped (even when the
    /// refresh ends in a recorded connection error, the state did change).
    pub fn refresh(&self) -> Result<String, FkError> {
        let (state, revision) = {
            let mut core = self.lock()?;
            core.refresh();
            (core.state_json(), bump_revision(&self.inner.revision))
        };
        notify_listener(&self.inner.listener, revision);
        Ok(state)
    }

    /// Dispatch one event JSON and return the state JSON after it.
    ///
    /// This accepts the shared `Event` contract plus the live events
    /// `{"type":"refresh"}` (or `"retry"`) and
    /// `{"type":"refuse","id":"...","reason":"..."}`. Messages are sent to the
    /// server inside the core; a failure becomes `connection` data in the
    /// returned state, never a panic or a thrown error.
    pub fn dispatch(&self, event_json: String) -> Result<String, FkError> {
        let (state, revision) = {
            let mut core = self.lock()?;
            let state = core.dispatch_json(&event_json);
            (state, bump_revision(&self.inner.revision))
        };
        notify_listener(&self.inner.listener, revision);
        Ok(state)
    }

    /// The current state JSON, without changing it.
    pub fn state_json(&self) -> Result<String, FkError> {
        let core = self.lock()?;
        Ok(core.state_json())
    }

    /// Refuse waiting item `id` with `reason`, and return the state JSON.
    ///
    /// The live server requires a no to say what is wrong; this is the live
    /// path for `Event::Refuse`.
    pub fn refuse_with_reason(&self, id: String, reason: String) -> Result<String, FkError> {
        let (state, revision) = {
            let mut core = self.lock()?;
            core.refuse_with_reason(&id, &reason);
            (core.state_json(), bump_revision(&self.inner.revision))
        };
        notify_listener(&self.inner.listener, revision);
        Ok(state)
    }

    /// The headless UI tree for the current screen, as compact JSON.
    ///
    /// `context_json` is `{}` (or empty) or a serialized `PresentContext` (`dialog`,
    /// `busy`, `busyKey`, `connect`, `live`). On `LiveApp` the `live` half of the
    /// context is always filled from the current `connection` snapshot (status, address,
    /// user, workspace, role, last sync, error, pending, retryable), overwriting whatever
    /// a caller sent, so the tree carries the banner/ready state exactly like the live
    /// goldens. Today, Settings and Devices return the golden-shaped `UiTree`
    /// (`schema: 1`); any other screen returns the legacy sentinel
    /// `{"schema":1,"screen":"<screen>","renderer":"legacy"}` with no `body`, so the
    /// renderer falls back to its legacy view. Invalid context JSON is
    /// `FkError.InvalidInput` and changes no state or revision. The key is never in the
    /// connection snapshot, the context or the tree.
    pub fn ui_json(&self, context_json: String) -> Result<String, FkError> {
        let mut context = parse_ui_context(&context_json)?;
        let (state, connection) = {
            let core = self.lock()?;
            (core.state().clone(), present_connection(core.connection()))
        };
        context.live = Some(connection);
        ui_json_from(&state, &context)
    }

    /// The current revision: 0 until the first successful dispatch/refresh/refusal, then
    /// +1 per accepted dispatch (even if the state JSON happens to stay the same), per
    /// `refresh()` call and per completed `refresh_async()` worker.
    pub fn revision(&self) -> u64 {
        self.inner.revision.load(Ordering::SeqCst)
    }

    /// Sets or clears the renderer's wake-up listener. `None` clears it. Replacing the
    /// listener is safe from any thread and from inside a callback; the old listener is
    /// simply no longer called.
    pub fn set_listener(&self, listener: Option<Box<dyn UiListener>>) {
        set_listener_slot(&self.inner.listener, listener);
    }

    /// Refreshes the workspace on a worker thread, then bumps the revision and wakes the
    /// listener (only after the core lock is dropped).
    ///
    /// Single-flight: a call while a worker refresh is already in flight is a no-op; the
    /// in-flight worker's completion wakes the listener with the new state. The worker
    /// runs `LiveCore::refresh()` exactly like the sync `refresh()` and records a failure
    /// in `connection` as data, never as a thrown error. `refresh()`/`dispatch()` stay
    /// unchanged; `ui_json`/`state_json` remain callable from any thread while the worker
    /// runs (they wait for the core lock while the network call is in flight, then return).
    pub fn refresh_async(&self) {
        if self.inner.refresh_in_flight.swap(true, Ordering::SeqCst) {
            return;
        }
        let shared = Arc::clone(&self.inner);
        let spawned = thread::Builder::new().name("factkeep-refresh".into()).spawn(move || {
            let mut in_flight = ClearInFlight::new(Arc::clone(&shared));
            let Ok(mut core) = shared.core.lock() else {
                // A poisoned lock means the state is unusable anyway; leave it untouched.
                return;
            };
            core.refresh();
            let revision = bump_revision(&shared.revision);
            drop(core);
            // Release single-flight only after the core lock is gone and before the
            // listener runs: a listener may call refresh_async again, and a new worker
            // must not have its flag cleared by this one.
            in_flight.clear();
            notify_listener(&shared.listener, revision);
        });
        if spawned.is_err() {
            // The OS refused a thread: clear the flag so a later call can try again. The
            // state is unchanged (no revision bump, no listener call).
            self.inner.refresh_in_flight.store(false, Ordering::SeqCst);
        }
    }
}

// Kept outside the exported block: a mutex guard is not an FFI type.
impl LiveApp {
    fn lock(&self) -> Result<MutexGuard<'_, LiveCore>, FkError> {
        self.inner.core.lock().map_err(|_| FkError::invalid("the live app state was poisoned by an earlier panic; build a new LiveApp from the address and key"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread;
    use std::time::Duration;

    use serde_json::{Value, json};

    const FIXTURE: &str = include_str!("../../mvp/fixture.json");
    const TODAY: &str = include_str!("../../spec/today.json");

    fn state(handle: &AppHandle, event: &str) -> Value {
        let json = handle.dispatch(event.to_owned()).expect("event is accepted");
        serde_json::from_str(&json).expect("state is JSON")
    }

    #[test]
    fn the_handle_runs_the_review_flow_the_hosts_depend_on() {
        let handle = AppHandle::new(FIXTURE.to_owned()).expect("fixture is valid");
        let initial: Value = serde_json::from_str(&handle.state_json().unwrap()).unwrap();
        assert_eq!(initial["screen"], "today");
        assert_eq!(initial["waitingCount"], 5);

        let inbox = state(&handle, r#"{"type":"tab","tab":"inbox"}"#);
        assert_eq!(inbox["screen"], "inbox");
        let item = state(&handle, r#"{"type":"openItem","id":"chioggia"}"#);
        assert_eq!(item["screen"], "item");
        assert_eq!(item["item"]["id"], "chioggia");
        let approved = state(&handle, r#"{"type":"approve","id":"chioggia"}"#);
        assert_eq!(approved["screen"], "inbox");
        assert_eq!(approved["waitingCount"], 4);
        assert_eq!(approved["savedStory"]["approved"], 1);
        assert_eq!(approved["stats"]["approved"], 1);
        assert_eq!(approved["news"][0]["summary"], "Approved by you");
    }

    #[test]
    fn a_malformed_event_is_refused_and_changes_nothing() {
        let handle = AppHandle::new(FIXTURE.to_owned()).expect("fixture is valid");
        state(&handle, r#"{"type":"approve","id":"chioggia"}"#);
        let error = handle.dispatch("not json".to_owned()).expect_err("not valid JSON");
        let FkError::InvalidInput { detail } = error else { panic!("expected InvalidInput") };
        assert!(detail.contains("event is not valid"), "{detail}");
        let after: Value = serde_json::from_str(&handle.state_json().unwrap()).unwrap();
        assert_eq!(after["waitingCount"], 4);
        assert_eq!(after["savedStory"]["approved"], 1);
    }

    #[test]
    fn an_invalid_fixture_is_a_typed_error() {
        let error = AppHandle::new("not json".to_owned()).err().expect("fixture is rejected");
        let FkError::InvalidInput { detail } = error else { panic!("expected InvalidInput") };
        assert!(detail.contains("MVP fixture is not valid"), "{detail}");
    }

    #[test]
    fn today_view_passes_through_the_shared_core() {
        let view: Value = serde_json::from_str(&today_view_json(TODAY.to_owned()).unwrap()).unwrap();
        assert_eq!(view["selectedDayIndex"], 1);
        assert_eq!(view["counts"]["days"], 8);
        assert_eq!(view["counts"]["sections"], 3);
        assert!(view["days"][1]["selected"].as_bool().unwrap());
        assert!(today_view_json("not json".to_owned()).is_err());
    }

    // --- live facade ------------------------------------------------------ //

    const LIVE_KEY: &str = "fk_test_key_0123456789abcdef";

    /// A tiny HTTP server answering what a test tells it to, so the live
    /// facade can be tested without a real server. It reads a whole request
    /// and closes the connection after the answer.
    fn mock_server(
        handler: impl Fn(&str, &str) -> (u16, String) + Send + 'static,
    ) -> (String, Arc<AtomicBool>, thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
        let address = format!("http://{}", listener.local_addr().expect("mock address"));
        listener.set_nonblocking(true).expect("nonblocking mock");
        let stop = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&stop);
        let handle = thread::spawn(move || {
            while !flag.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        // Accepted sockets can inherit non-blocking mode from the listener
                        // on macOS; make this one blocking so a request arriving in pieces
                        // is not mistaken for a disconnect.
                        let _ = stream.set_nonblocking(false);
                        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                        let mut buf: Vec<u8> = Vec::new();
                        let mut chunk = [0u8; 4096];
                        let mut header_end = None;
                        loop {
                            let n = stream.read(&mut chunk).unwrap_or(0);
                            if n == 0 {
                                break;
                            }
                            buf.extend_from_slice(&chunk[..n]);
                            if let Some(at) = buf.windows(4).position(|window| window == b"\r\n\r\n") {
                                header_end = Some(at);
                                break;
                            }
                        }
                        let Some(at) = header_end else { continue };
                        let head = String::from_utf8_lossy(&buf[..at]).to_string();
                        let first = head.lines().next().unwrap_or("");
                        let mut words = first.split_whitespace();
                        let method = words.next().unwrap_or("").to_string();
                        let path = words.next().unwrap_or("").to_string();
                        let length: usize = head
                            .lines()
                            .find_map(|line| {
                                let (name, value) = line.split_once(':')?;
                                if name.eq_ignore_ascii_case("content-length") { value.trim().parse().ok() } else { None }
                            })
                            .unwrap_or(0);
                        while buf.len() < at + 4 + length {
                            let n = stream.read(&mut chunk).unwrap_or(0);
                            if n == 0 {
                                break;
                            }
                            buf.extend_from_slice(&chunk[..n]);
                        }
                        let (status, answer) = handler(&method, &path);
                        let response = format!(
                            "HTTP/1.1 {status} x\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}",
                            answer.len()
                        );
                        let _ = stream.write_all(response.as_bytes());
                        let _ = stream.flush();
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => thread::sleep(Duration::from_millis(4)),
                    Err(_) => break,
                }
            }
        });
        (address, stop, handle)
    }

    fn stop(server: (String, Arc<AtomicBool>, thread::JoinHandle<()>)) {
        server.1.store(true, Ordering::SeqCst);
        let _ = server.2.join();
    }

    fn me_json() -> String {
        json!({ "workspace": "larkmoor", "title": "Larkmoor Seeds", "name": "people/ana", "role": "manage", "version": "0.2.0", "protocol": 1 }).to_string()
    }

    fn today_json(waiting: bool) -> String {
        let yes = if waiting {
            json!([{ "kind": "rule", "key": "handbook/how-we-work", "version": 1, "title": "How we work here", "by": "agents/writer", "at": "2026-12-30T23:03:12.115Z" }])
        } else {
            json!([])
        };
        json!({
            "stopped": { "list": [], "total": 0, "complete": true },
            "yes": { "list": yes, "total": 0, "complete": true },
            "own": { "list": [], "total": 0, "complete": true },
            "news": { "list": [], "total": 0, "complete": true },
            "upto": 5
        })
        .to_string()
    }

    fn handbook_page_json() -> String {
        json!({
            "key": "handbook/how-we-work",
            "text": {
                "markdown": "# How we work here\n\nSay where it comes from.\n\n- A person says yes.\n",
                "key": "handbook/how-we-work",
                "title": "How we work here",
                "by": { "agent": "agents/writer", "session": "s-1" },
                "at": "2026-12-30T23:03:12.115Z",
                "properties": { "list": [] }
            },
            "review": { "standing": "waiting" }
        })
        .to_string()
    }

    #[test]
    fn a_live_app_loads_refuses_with_a_reason_and_keeps_the_key_out_of_state() {
        let waiting = Arc::new(AtomicBool::new(true));
        let flag = Arc::clone(&waiting);
        let server = mock_server(move |method, path| match (method, path) {
            ("GET", "/v1/me") => (200, me_json()),
            ("GET", "/v1/today") => (200, today_json(flag.load(Ordering::SeqCst))),
            ("GET", p) if p.starts_with("/v1/my-tasks") => (200, json!({ "this_week": [] }).to_string()),
            ("GET", p) if p.starts_with("/v1/today/one") => (
                200,
                json!({ "kind": "rule", "key": "handbook/how-we-work", "version": 1, "title": "How we work here", "by": "agents/writer", "at": "2026-12-30T23:03:12.115Z", "reason": "A person says yes to changes of the handbook.", "more": 0, "reaches_total": 0, "shown": "abc123" })
                    .to_string(),
            ),
            ("GET", p) if p.starts_with("/v1/page") => (200, handbook_page_json()),
            ("POST", "/v1/do/page.decide") => {
                flag.store(false, Ordering::SeqCst);
                (200, json!({ "commit": 6, "key": "handbook/how-we-work", "version": 1 }).to_string())
            }
            _ => (404, json!({ "code": "not_found", "message": format!("unexpected {method} {path}") }).to_string()),
        });

        let app = LiveApp::new(server.0.clone(), LIVE_KEY.to_owned(), 60).expect("the live app loads the workspace");
        let initial_json = app.state_json().expect("state JSON");
        assert!(!initial_json.contains(LIVE_KEY), "the key must never be in the state");
        let initial: Value = serde_json::from_str(&initial_json).unwrap();
        assert_eq!(initial["connection"]["mode"], "live");
        assert_eq!(initial["connection"]["status"], "ready");
        assert_eq!(initial["connection"]["pending"], false);
        assert_eq!(initial["waitingCount"], 1);
        assert_eq!(initial["waiting"][0]["id"], "handbook/how-we-work");

        let refreshed: Value = serde_json::from_str(&app.refresh().expect("refresh returns state")).unwrap();
        assert_eq!(refreshed["connection"]["status"], "ready");
        assert_eq!(refreshed["waitingCount"], 1);

        let opened: Value = serde_json::from_str(&app.dispatch(r#"{"type":"openItem","id":"handbook/how-we-work"}"#.to_owned()).unwrap()).unwrap();
        assert_eq!(opened["screen"], "item");
        assert_eq!(opened["item"]["id"], "handbook/how-we-work");
        assert_eq!(opened["item"]["title"], "How we work here");

        let refused_json = app.refuse_with_reason("handbook/how-we-work".to_owned(), "Name the source of every number.".to_owned()).expect("refuse returns state");
        assert!(!refused_json.contains(LIVE_KEY), "the key must never be in the state");
        let refused: Value = serde_json::from_str(&refused_json).unwrap();
        assert_eq!(refused["connection"]["status"], "ready");
        assert_eq!(refused["waitingCount"], 0);
        assert!(refused["waiting"].as_array().unwrap().is_empty());
        assert_eq!(refused["savedStory"]["refused"], 1);
        assert_eq!(refused["stats"]["refused"], 1);
        assert_eq!(refused["toast"]["kind"], "warn");
        assert!(refused["toast"]["text"].as_str().unwrap().contains("Refused"), "toast: {}", refused["toast"]["text"]);
        stop(server);
    }

    #[test]
    fn a_bad_address_is_a_typed_error() {
        let error = LiveApp::new("http://facts.example.test".to_owned(), LIVE_KEY.to_owned(), 0).err().expect("plain http beyond loopback is refused");
        let FkError::Live { kind, code, detail, retryable } = error else { panic!("expected Live") };
        assert_eq!(kind, "invalid");
        assert_eq!(code.as_deref(), Some("bad_address"));
        assert!(!retryable);
        assert!(detail.contains("https"), "{detail}");
    }

    #[test]
    fn a_bad_key_is_a_typed_signed_out_error() {
        let server = mock_server(|_, path| {
            if path.starts_with("/v1/me") {
                (401, json!({ "code": "no_key", "message": "this needs a good key" }).to_string())
            } else {
                (200, json!({ "this_week": [] }).to_string())
            }
        });
        let error = LiveApp::new(server.0.clone(), "fk_wrong".to_owned(), 0).err().expect("the server rejects the key");
        let FkError::Live { kind, code, detail, retryable } = error else { panic!("expected Live") };
        assert_eq!(kind, "signedOut");
        assert_eq!(code.as_deref(), Some("no_key"));
        assert!(!retryable);
        assert!(!detail.is_empty());
        stop(server);
    }

    #[test]
    fn an_unreachable_server_is_a_retryable_construction_error() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind a port");
        let port = listener.local_addr().expect("port").port();
        drop(listener);
        let error = LiveApp::new(format!("http://127.0.0.1:{port}"), LIVE_KEY.to_owned(), 0).err().expect("a closed port is not ready");
        let FkError::Live { kind, retryable, .. } = error else { panic!("expected Live") };
        assert_eq!(kind, "offline");
        assert!(retryable);
    }

    // --- phase 2a: headless UI bridge, listener, revision, refresh_async ---- //

    const GOLDEN_TODAY: &str = include_str!("../../core/tests/golden/today_fixture.json");
    const GOLDEN_SETTINGS: &str = include_str!("../../core/tests/golden/settings_fixture.json");
    const GOLDEN_SETTINGS_CONNECT: &str = include_str!("../../core/tests/golden/settings_fixture_connect.json");
    const GOLDEN_SETTINGS_RESET: &str = include_str!("../../core/tests/golden/settings_fixture_reset_dialog.json");
    const GOLDEN_DEVICES_FIXTURE: &str = include_str!("../../core/tests/golden/devices_fixture.json");
    const GOLDEN_DEVICES_END: &str = include_str!("../../core/tests/golden/devices_end_dialog.json");
    const GOLDEN_TODAY_LIVE_BUSY: &str = include_str!("../../core/tests/golden/today_live_busy.json");

    fn golden(text: &str) -> Value {
        serde_json::from_str(text).expect("golden is JSON")
    }

    /// Finds a node/control/action by id anywhere in a tree.
    fn find_node<'a>(node: &'a Value, id: &str) -> Option<&'a Value> {
        match node {
            Value::Object(map) => {
                if map.get("id").and_then(Value::as_str) == Some(id) {
                    return Some(node);
                }
                map.values().find_map(|child| find_node(child, id))
            }
            Value::Array(items) => items.iter().find_map(|child| find_node(child, id)),
            _ => None,
        }
    }

    /// A listener that records the revisions it is called with.
    #[derive(Clone)]
    struct RecordingListener {
        revisions: Arc<Mutex<Vec<u64>>>,
    }

    impl RecordingListener {
        fn new() -> Self {
            Self { revisions: Arc::new(Mutex::new(Vec::new())) }
        }

        fn seen(&self) -> Vec<u64> {
            self.revisions.lock().unwrap().clone()
        }
    }

    impl UiListener for RecordingListener {
        fn on_ui_changed(&self, revision: u64) {
            self.revisions.lock().unwrap().push(revision);
        }
    }

    /// A ready mock live server: /v1/me, /v1/today (one waiting item), /v1/my-tasks,
    /// /v1/keys (3 keys: this device, an active other key, an ended key), a page, decide.
    fn ready_live_server() -> (String, Arc<AtomicBool>, thread::JoinHandle<()>) {
        let waiting = Arc::new(AtomicBool::new(true));
        let flag = Arc::clone(&waiting);
        let keys = Arc::new(
            json!({
                "keys": [
                    { "id": "me1", "workspace": "larkmoor", "name": "people/ana", "role": "manage", "kind": "hand", "made_at": "2026-12-31T05:29:47.878Z", "ends_at": null, "ended_at": null },
                    { "id": "w1", "workspace": "larkmoor", "name": "agents/writer", "role": "work", "kind": "hand", "made_at": "2026-12-31T05:29:47.911Z", "ends_at": null, "ended_at": null },
                    { "id": "old", "workspace": "larkmoor", "name": "agents/writer", "role": "work", "kind": "hand", "made_at": "2026-12-31T05:29:47.911Z", "ends_at": null, "ended_at": "2026-12-31T05:30:35.958Z" }
                ],
                "yours": "me1",
                "complete": true
            })
            .to_string(),
        );
        let keys_in_handler = Arc::clone(&keys);
        mock_server(move |method, path| match (method, path) {
            ("GET", "/v1/me") => (200, me_json()),
            ("GET", "/v1/today") => (200, today_json(flag.load(Ordering::SeqCst))),
            ("GET", p) if p.starts_with("/v1/my-tasks") => (200, json!({ "this_week": [] }).to_string()),
            ("GET", "/v1/keys") => (200, (*keys_in_handler).clone()),
            ("GET", p) if p.starts_with("/v1/today/one") => (
                200,
                json!({ "kind": "rule", "key": "handbook/how-we-work", "version": 1, "title": "How we work here", "by": "agents/writer", "at": "2026-12-30T23:03:12.115Z", "reason": "A person says yes to changes of the handbook.", "more": 0, "reaches_total": 0, "shown": "abc123" })
                    .to_string(),
            ),
            ("GET", p) if p.starts_with("/v1/page") => (200, handbook_page_json()),
            ("POST", "/v1/do/page.decide") => {
                flag.store(false, Ordering::SeqCst);
                (200, json!({ "commit": 6, "key": "handbook/how-we-work", "version": 1 }).to_string())
            }
            _ => (404, json!({ "code": "not_found", "message": format!("unexpected {method} {path}") }).to_string()),
        })
    }

    #[test]
    fn fixture_ui_json_presents_today_and_settings_from_the_goldens_and_others_as_legacy() {
        let handle = AppHandle::new(FIXTURE.to_owned()).expect("fixture is valid");

        // Default context: "{}", empty and whitespace all render the fixture Today golden.
        let today = golden(GOLDEN_TODAY);
        for context in ["{}", "", "   "] {
            let tree: Value = serde_json::from_str(&handle.ui_json(context.to_owned()).expect("today tree")).unwrap();
            assert_eq!(tree, today, "context {context:?} must give the golden Today tree");
        }
        assert_eq!(today["schema"], 1);
        assert_eq!(today["screen"], "today");

        // Settings: dispatch the existing tab event, then ui_json presents Settings.
        state(&handle, r#"{"type":"tab","tab":"settings"}"#);
        let settings: Value = serde_json::from_str(&handle.ui_json("{}".into()).expect("settings tree")).unwrap();
        assert_eq!(settings, golden(GOLDEN_SETTINGS), "fixture Settings must match the golden tree");
        assert_eq!(settings["screen"], "settings");

        // Inbox and Capture have no phase-1 presenter: the legacy sentinel, no body.
        state(&handle, r#"{"type":"tab","tab":"inbox"}"#);
        assert_eq!(handle.ui_json("{}".into()).unwrap(), r#"{"schema":1,"screen":"inbox","renderer":"legacy"}"#);
        state(&handle, r#"{"type":"tab","tab":"capture"}"#);
        assert_eq!(handle.ui_json("{}".into()).unwrap(), r#"{"schema":1,"screen":"capture","renderer":"legacy"}"#);

        // Open item and open page are legacy screens too.
        state(&handle, r#"{"type":"tab","tab":"today"}"#);
        state(&handle, r#"{"type":"openItem","id":"chioggia"}"#);
        assert_eq!(handle.ui_json("{}".into()).unwrap(), r#"{"schema":1,"screen":"item","renderer":"legacy"}"#);
        state(&handle, r#"{"type":"openPage","id":"black-krim"}"#);
        assert_eq!(handle.ui_json("{}".into()).unwrap(), r#"{"schema":1,"screen":"page","renderer":"legacy"}"#);

        // Back to Today: the tree again.
        state(&handle, r#"{"type":"back"}"#);
        let again: Value = serde_json::from_str(&handle.ui_json("{}".into()).unwrap()).unwrap();
        assert_eq!(again["screen"], "today");
        assert!(again["body"].is_array());
    }

    #[test]
    fn fixture_devices_state_presents_the_devices_golden() {
        // The fixture 12 events cannot navigate to Devices (devices is a live screen; the
        // fixture events have no openDevices), so the shared presentation helper is
        // checked with a fixture state on screen "devices". LiveApp reaches the same
        // screen through openDevices in the live bridge test below.
        let mut state = AppCore::new(FIXTURE).expect("fixture is valid").state().clone();
        state.screen = "devices".into();
        state.tab = "settings".into();
        let tree: Value = serde_json::from_str(&ui_json_from(&state, &PresentContext::default()).expect("devices tree")).unwrap();
        assert_eq!(tree, golden(GOLDEN_DEVICES_FIXTURE));
        assert_eq!(tree["screen"], "devices");
        assert_eq!(tree["topbar"]["back"]["action"]["id"], "back");
        assert!(tree["body"][0].to_string().contains("No devices here."));
    }

    #[test]
    fn a_dialog_context_from_the_golden_produces_the_golden_tree() {
        let handle = AppHandle::new(FIXTURE.to_owned()).expect("fixture is valid");
        state(&handle, r#"{"type":"tab","tab":"settings"}"#);
        let expected = golden(GOLDEN_SETTINGS_RESET);
        let context = json!({ "dialog": expected["overlay"]["dialog"].clone() });
        let tree: Value = serde_json::from_str(&handle.ui_json(context.to_string()).expect("dialog tree")).unwrap();
        assert_eq!(tree, expected, "dialog JSON from the golden context must reproduce the golden tree");
        assert_eq!(tree["overlay"]["dialog"]["title"], "Reset the demo?");
        assert_eq!(tree["overlay"]["dialog"]["kind"], "destructive");
        assert_eq!(tree["overlay"]["dialog"]["presentation"], "alert");
        assert_eq!(tree["a11y"]["announce"], "Reset the demo?");
        // Without the dialog context the same state presents the plain Settings tree.
        let plain: Value = serde_json::from_str(&handle.ui_json("{}".into()).unwrap()).unwrap();
        assert!(plain.get("overlay").is_none());
        assert!(plain.get("a11y").is_none());
    }

    #[test]
    fn fixture_ui_json_passes_connect_and_busy_context_and_never_echoes_a_key() {
        let handle = AppHandle::new(FIXTURE.to_owned()).expect("fixture is valid");
        state(&handle, r#"{"type":"tab","tab":"settings"}"#);

        // The connect form context matches the golden settings_fixture_connect tree.
        let connect_context = json!({
            "connect": { "address": "https://factkeep.example", "keyPresent": true, "savedKey": true }
        });
        let tree: Value = serde_json::from_str(&handle.ui_json(connect_context.to_string()).unwrap()).unwrap();
        assert_eq!(tree, golden(GOLDEN_SETTINGS_CONNECT));
        let raw = serde_json::to_string(&tree).unwrap();
        assert!(!raw.contains("fk_") && !raw.contains("Bearer"), "no key material in the tree");
        let key_field = find_node(&tree, "connectKey").expect("connectKey field");
        assert_eq!(key_field["input"], "secure");
        assert_eq!(key_field["value"], "");
        assert!(key_field.get("action").is_none());
        let submit = find_node(&tree, "connect.submit").expect("connect.submit button");
        assert_eq!(submit["action"]["id"], "submitConnect");
        assert!(submit["action"]["params"].as_object().unwrap().is_empty(), "the renderer supplies address + key at commit");

        // busy=true: fixture Settings rows are disabled (the same shape as a busy golden).
        let busy: Value = serde_json::from_str(&handle.ui_json(r#"{"busy":true}"#.into()).unwrap()).unwrap();
        let sections = busy["body"].as_array().unwrap();
        assert_eq!(sections.len(), 4);
        let demo_rows = sections[3]["body"][0]["body"].as_array().unwrap();
        let rows: Vec<&Value> = demo_rows.iter().filter(|node| node["kind"] == "row").collect();
        assert_eq!(rows.len(), 2, "Reset demo and Sign out rows");
        for row in rows {
            assert_eq!(row["enabled"], false, "busy disables the fixture Settings rows");
            assert!(row.get("action").is_none(), "a disabled row has no action");
        }

        // A context that tries to smuggle a key (an unknown field) never reaches the tree.
        let sentinel = "fk_sentinel_never_in_a_tree";
        let smuggle = json!({
            "busy": true,
            "key": sentinel,
            "connect": { "address": "https://factkeep.example", "keyPresent": true, "key": sentinel, "savedKey": true }
        });
        let raw = handle.ui_json(smuggle.to_string()).unwrap();
        assert!(!raw.contains(sentinel) && !raw.contains("fk_"), "a key in the context must never reach the tree");

        // Invalid context JSON is a typed InvalidInput error and changes nothing.
        let before = handle.state_json().unwrap();
        let revision = handle.revision();
        let error = handle.ui_json("not json".into()).expect_err("context must be valid JSON");
        let FkError::InvalidInput { detail } = error else { panic!("expected InvalidInput") };
        assert!(detail.contains("context is not valid"), "{detail}");
        assert_eq!(handle.state_json().unwrap(), before);
        assert_eq!(handle.revision(), revision);

        // A live value in the context is ignored on the fixture handle: no banner, fixture tree.
        let tree: Value = serde_json::from_str(
            &handle.ui_json(r#"{"live":{"status":"offline","address":"http://127.0.0.1:1","retryable":true}}"#.into()).unwrap(),
        )
        .unwrap();
        assert_eq!(tree["screen"], "settings");
        assert!(tree.get("banner").is_none(), "the fixture handle never carries a live banner");
        assert!(tree.to_string().contains("Demo workspace"));
    }

    #[test]
    fn fixture_revision_bumps_and_the_listener_can_be_set_replaced_and_cleared() {
        let handle = AppHandle::new(FIXTURE.to_owned()).expect("fixture is valid");
        assert_eq!(handle.revision(), 0);
        let first = RecordingListener::new();
        handle.set_listener(Some(Box::new(first.clone())));
        state(&handle, r#"{"type":"tab","tab":"settings"}"#);
        assert_eq!(handle.revision(), 1);
        assert_eq!(first.seen(), vec![1]);
        state(&handle, r#"{"type":"selectDay","index":2}"#);
        assert_eq!(handle.revision(), 2);
        assert_eq!(first.seen(), vec![1, 2]);
        // A refused event changes nothing and does not move the revision or notify.
        assert!(handle.dispatch("not json".into()).is_err());
        assert!(handle.dispatch(r#"{"type":"nope"}"#.into()).is_err());
        assert_eq!(handle.revision(), 2);
        assert_eq!(first.seen(), vec![1, 2]);
        // refresh_async is a no-op on the fixture handle.
        handle.refresh_async();
        assert_eq!(handle.revision(), 2);
        assert_eq!(first.seen(), vec![1, 2]);
        // Clearing the listener stops calls; the revision still moves.
        handle.set_listener(None);
        state(&handle, r#"{"type":"tab","tab":"today"}"#);
        assert_eq!(handle.revision(), 3);
        assert_eq!(first.seen(), vec![1, 2]);
        // Replacing the listener: only the new one is called, with the new revision.
        let second = RecordingListener::new();
        handle.set_listener(Some(Box::new(second.clone())));
        state(&handle, r#"{"type":"selectDay","index":3}"#);
        assert_eq!(handle.revision(), 4);
        assert_eq!(first.seen(), vec![1, 2]);
        assert_eq!(second.seen(), vec![4]);
    }

    struct ReentrantListener {
        app: Arc<AppHandle>,
        seen: Arc<Mutex<Vec<(u64, Value, Value)>>>,
    }

    impl UiListener for ReentrantListener {
        fn on_ui_changed(&self, revision: u64) {
            // ui_json/state_json/revision are safe inside the callback: no lock is held
            // while the listener runs.
            let tree: Value = serde_json::from_str(&self.app.ui_json("{}".into()).expect("ui_json inside the listener")).unwrap();
            let state: Value = serde_json::from_str(&self.app.state_json().expect("state_json inside the listener")).unwrap();
            assert_eq!(self.app.revision(), revision, "the listener sees the new revision");
            self.seen.lock().unwrap().push((revision, tree, state));
        }
    }

    #[test]
    fn a_listener_may_read_ui_and_state_from_inside_the_callback_without_deadlocking() {
        let handle = AppHandle::new(FIXTURE.to_owned()).expect("fixture is valid");
        let seen: Arc<Mutex<Vec<(u64, Value, Value)>>> = Arc::new(Mutex::new(Vec::new()));
        handle.set_listener(Some(Box::new(ReentrantListener { app: Arc::clone(&handle), seen: Arc::clone(&seen) })));
        // Run the dispatch on another thread so a deadlock fails on the timeout instead of
        // hanging the suite.
        let (tx, rx) = std::sync::mpsc::channel();
        let dispatcher = Arc::clone(&handle);
        let worker = thread::spawn(move || {
            let result = dispatcher.dispatch(r#"{"type":"tab","tab":"settings"}"#.into());
            let _ = tx.send(result.is_ok());
        });
        let ok = rx.recv_timeout(Duration::from_secs(10)).expect("the listener must not deadlock dispatch");
        assert!(ok);
        worker.join().unwrap();
        let seen = seen.lock().unwrap();
        assert_eq!(seen.len(), 1);
        let (revision, tree, state) = &seen[0];
        assert_eq!(*revision, 1);
        assert_eq!(tree["schema"], 1);
        assert_eq!(tree["screen"], "settings");
        assert_eq!(state["screen"], "settings");
        assert_eq!(handle.revision(), 1);
    }

    #[test]
    fn live_ui_json_fills_the_connection_from_the_live_half_and_sends_other_screens_to_legacy() {
        let server = ready_live_server();
        let address = server.0.clone();
        let app = LiveApp::new(address.clone(), LIVE_KEY.to_owned(), 60).expect("the live app loads the workspace");
        let state: Value = serde_json::from_str(&app.state_json().unwrap()).unwrap();
        assert!(!state.to_string().contains(LIVE_KEY), "the key is never in state");

        // The connection snapshot maps onto the presenters' PresentConnection.
        let connection: PresentConnection = serde_json::from_value(state["connection"].clone()).expect("connection maps");
        assert_eq!(connection.status, "ready");
        assert_eq!(connection.address, address);
        assert_eq!(connection.user.as_deref(), Some("Ana"));
        assert_eq!(connection.workspace.as_deref(), Some("Larkmoor Seeds"), "the live workspace title");
        assert_eq!(connection.role.as_deref(), Some("manage"));
        assert!(!connection.pending);
        assert!(connection.error.is_none());

        // Today: ready live tree, golden-shaped, no banner, 5 tools, footnote.
        let golden_busy = golden(GOLDEN_TODAY_LIVE_BUSY);
        let today: Value = serde_json::from_str(&app.ui_json("{}".into()).expect("live today tree")).unwrap();
        assert_eq!(today["schema"], 1);
        assert_eq!(today["screen"], "today");
        assert_eq!(today["topbar"], golden_busy["topbar"]);
        assert!(today.get("banner").is_none(), "a ready connection has no banner");
        let labels: Vec<&str> = today["tools"].as_array().unwrap().iter().map(|tool| tool["label"].as_str().unwrap()).collect();
        assert_eq!(labels, vec!["Search", "Journal", "Graph", "Members", "Trust"]);
        assert!(today["tools"].as_array().unwrap().iter().all(|tool| tool["enabled"] == true));

        // Context pass-through: busy=true matches the golden busy shape (disabled tools and
        // the same Today block order as the golden live-busy tree).
        let busy: Value = serde_json::from_str(&app.ui_json(r#"{"busy":true}"#.into()).unwrap()).unwrap();
        assert_eq!(busy["topbar"], golden_busy["topbar"]);
        assert_eq!(busy["tools"], golden_busy["tools"], "busy tools match the golden busy tree");
        assert_eq!(busy["screen"], golden_busy["screen"]);
        let busy_kinds: Vec<&str> = busy["body"].as_array().unwrap().iter().map(|node| node["kind"].as_str().unwrap()).collect();
        let golden_kinds: Vec<&str> = golden_busy["body"].as_array().unwrap().iter().map(|node| node["kind"].as_str().unwrap()).collect();
        assert_eq!(busy_kinds, golden_kinds, "the body follows the golden Today block order");

        // A live value in the context is overwritten from the real connection (still ready).
        let live_override: Value = serde_json::from_str(
            &app.ui_json(r#"{"live":{"status":"offline","address":"http://127.0.0.1:1","retryable":true}}"#.into()).unwrap(),
        )
        .unwrap();
        assert!(live_override.get("banner").is_none(), "the live half is filled from connection, not the context");
        // The tree never contains the key.
        assert!(!app.ui_json("{}".into()).unwrap().contains(LIVE_KEY));
        assert!(!app.ui_json("{}".into()).unwrap().contains("fk_"));

        // Legacy sentinel for a pushed screen: openItem -> item.
        app.dispatch(r#"{"type":"openItem","id":"handbook/how-we-work"}"#.into()).unwrap();
        assert_eq!(app.ui_json("{}".into()).unwrap(), r#"{"schema":1,"screen":"item","renderer":"legacy"}"#);

        // Live Settings tree (tab settings), then Devices (openDevices).
        app.dispatch(r#"{"type":"tab","tab":"settings"}"#.into()).unwrap();
        let settings: Value = serde_json::from_str(&app.ui_json("{}".into()).unwrap()).unwrap();
        assert_eq!(settings["screen"], "settings");
        let titles: Vec<&str> = settings["body"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|node| node["kind"] == "section")
            .map(|node| node["title"].as_str().unwrap())
            .collect();
        assert_eq!(titles, vec!["Live workspace", "Activity", "Live session"]);
        assert!(!settings.to_string().contains("submitConnect"), "live Settings has no connect form");

        app.dispatch(r#"{"type":"openDevices"}"#.into()).unwrap();
        let devices: Value = serde_json::from_str(&app.ui_json("{}".into()).unwrap()).unwrap();
        assert_eq!(devices["schema"], 1);
        assert_eq!(devices["screen"], "devices");
        assert_eq!(devices["topbar"]["title"], "Devices");
        assert_eq!(devices["topbar"]["back"]["action"]["id"], "back");
        assert_eq!(devices["body"][0]["text"], "3 keys");
        assert_eq!(devices["body"][1]["title"], "This device");
        assert_eq!(devices["body"][2]["title"], "Other keys (2)");
        let me_row = find_node(&devices, "row.device.me1").expect("this device row");
        assert_eq!(me_row["chips"][0]["text"], "This device");
        let active = find_node(&devices, "row.key.w1").expect("active other key");
        assert_eq!(active["trailing"]["button"]["title"], "End");
        assert_eq!(active["trailing"]["button"]["action"]["id"], "requestEndKey");
        let ended = find_node(&devices, "row.key.old").expect("ended key");
        assert_eq!(ended["chips"][0]["text"], "Ended");
        assert!(ended.get("trailing").is_none());
        let devices_text = devices.to_string();
        assert!(!devices_text.contains(LIVE_KEY) && !devices_text.contains("fk_"), "no key in the devices tree");

        // Context on Devices: busyKey shows Ending... on that key.
        let busy_devices: Value = serde_json::from_str(&app.ui_json(r#"{"busy":true,"busyKey":"w1"}"#.into()).unwrap()).unwrap();
        let w1 = find_node(&busy_devices, "row.key.w1").expect("w1 row");
        assert_eq!(w1["trailing"]["button"]["title"], "Ending…");
        assert_eq!(w1["trailing"]["button"]["busy"], true);
        assert_eq!(w1["trailing"]["button"]["enabled"], false);

        // Context on Devices: a dialog JSON from the golden adds the semantic overlay and
        // the tree-level announcement.
        let end_dialog = golden(GOLDEN_DEVICES_END)["overlay"]["dialog"].clone();
        let with_dialog: Value = serde_json::from_str(&app.ui_json(json!({ "dialog": end_dialog }).to_string()).unwrap()).unwrap();
        assert_eq!(with_dialog["overlay"]["dialog"]["title"], "End “writer”'s key?");
        assert_eq!(with_dialog["overlay"]["dialog"]["presentation"], "alert");
        assert_eq!(with_dialog["overlay"]["dialog"]["confirm"]["action"]["id"], "confirmDialog");
        assert_eq!(with_dialog["a11y"]["announce"], "End “writer”'s key?");
        assert!(with_dialog["overlay"]["dialog"].to_string().contains("w1"));

        // Back to Today: the tree again.
        app.dispatch(r#"{"type":"tab","tab":"today"}"#.into()).unwrap();
        let again: Value = serde_json::from_str(&app.ui_json("{}".into()).unwrap()).unwrap();
        assert_eq!(again["screen"], "today");
        stop(server);
    }

    #[test]
    fn live_sync_refresh_dispatch_and_refusal_bump_revision_and_notify_the_listener() {
        let server = ready_live_server();
        let app = LiveApp::new(server.0.clone(), LIVE_KEY.to_owned(), 60).expect("the live app loads the workspace");
        assert_eq!(app.revision(), 0, "construction starts the revision at 0");
        let listener = RecordingListener::new();
        app.set_listener(Some(Box::new(listener.clone())));

        let refreshed: Value = serde_json::from_str(&app.refresh().unwrap()).unwrap();
        assert_eq!(refreshed["connection"]["status"], "ready");
        assert_eq!(app.revision(), 1);
        assert_eq!(listener.seen(), vec![1]);

        app.dispatch(r#"{"type":"openItem","id":"handbook/how-we-work"}"#.into()).unwrap();
        assert_eq!(app.revision(), 2);
        app.refuse_with_reason("handbook/how-we-work".into(), "Name the source of every number.".into()).unwrap();
        assert_eq!(app.revision(), 3);
        assert_eq!(listener.seen(), vec![1, 2, 3]);

        // Clearing the listener stops calls; the revision still moves.
        app.set_listener(None);
        app.refresh().unwrap();
        assert_eq!(app.revision(), 4);
        assert_eq!(listener.seen(), vec![1, 2, 3]);
        stop(server);
    }

    struct LiveReentrantListener {
        app: Arc<LiveApp>,
        seen: Arc<Mutex<Vec<(u64, Value, Value)>>>,
    }

    impl UiListener for LiveReentrantListener {
        fn on_ui_changed(&self, revision: u64) {
            // Worker thread, no lock held: reading the tree and state must work and must
            // already see the refreshed connection state.
            let tree: Value = serde_json::from_str(&self.app.ui_json("{}".into()).expect("ui_json inside the worker listener")).unwrap();
            let state: Value = serde_json::from_str(&self.app.state_json().expect("state_json inside the worker listener")).unwrap();
            assert_eq!(self.app.revision(), revision);
            self.seen.lock().unwrap().push((revision, tree, state));
        }
    }

    #[test]
    fn refresh_async_records_an_unreachable_server_bumps_once_and_wakes_the_listener() {
        let server = ready_live_server();
        let app = LiveApp::new(server.0.clone(), LIVE_KEY.to_owned(), 60).expect("the live app loads the workspace");
        stop(server); // drop the mock server: the next refresh cannot connect

        let seen: Arc<Mutex<Vec<(u64, Value, Value)>>> = Arc::new(Mutex::new(Vec::new()));
        app.set_listener(Some(Box::new(LiveReentrantListener { app: Arc::clone(&app), seen: Arc::clone(&seen) })));
        let before = app.revision();
        app.refresh_async();

        // Wait for the worker to notify (the listener reads ui_json/state_json inside the
        // callback, on the worker thread, without deadlocking).
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while seen.lock().unwrap().is_empty() && std::time::Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }
        let recorded = seen.lock().unwrap().clone();
        assert_eq!(recorded.len(), 1, "one worker completion notifies once");
        let (revision, tree, state) = &recorded[0];
        assert_eq!(*revision, before + 1);
        assert_eq!(app.revision(), before + 1);
        assert_ne!(state["connection"]["status"], "ready", "the unreachable refresh is recorded as an error connection");
        assert_eq!(state["connection"]["error"]["retryable"], true);
        assert_eq!(state["waitingCount"], 1, "the last good data stays on screen (same as sync refresh)");
        assert_eq!(tree["schema"], 1);
        assert_eq!(tree["screen"], "today");
        assert_eq!(tree["banner"]["kind"], "warn");
        assert_eq!(tree["banner"]["action"]["id"], "refresh");
        assert!(tree["banner"]["text"].as_str().is_some_and(|text| !text.is_empty()));

        // A completed worker allows another async refresh: it notifies again and bumps.
        app.refresh_async();
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while seen.lock().unwrap().len() < 2 && std::time::Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }
        let recorded = seen.lock().unwrap().clone();
        assert_eq!(recorded.len(), 2);
        assert_eq!(recorded[1].0, before + 2);
        assert_eq!(app.revision(), before + 2);

        // No key ever reaches the tree or state.
        let raw_tree = app.ui_json("{}".into()).unwrap();
        assert!(!raw_tree.contains(LIVE_KEY) && !raw_tree.contains("fk_"));
        assert!(!app.state_json().unwrap().contains(LIVE_KEY));
    }

    #[test]
    fn refresh_async_is_single_flight_and_ui_json_stays_callable_while_the_worker_runs() {
        let delay = Arc::new(AtomicBool::new(false));
        let todays = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let waiting = Arc::new(AtomicBool::new(true));
        let delay_in_handler = Arc::clone(&delay);
        let todays_in_handler = Arc::clone(&todays);
        let waiting_in_handler = Arc::clone(&waiting);
        let server = mock_server(move |method, path| match (method, path) {
            ("GET", "/v1/me") => (200, me_json()),
            ("GET", "/v1/today") => {
                // Count the request as soon as the worker starts it, then hold the
                // response so the second refresh_async call arrives while it is in flight.
                todays_in_handler.fetch_add(1, Ordering::SeqCst);
                if delay_in_handler.load(Ordering::SeqCst) {
                    thread::sleep(Duration::from_millis(400));
                }
                (200, today_json(waiting_in_handler.load(Ordering::SeqCst)))
            }
            ("GET", p) if p.starts_with("/v1/my-tasks") => (200, json!({ "this_week": [] }).to_string()),
            _ => (404, json!({ "code": "not_found", "message": format!("unexpected {method} {path}") }).to_string()),
        });
        let app = LiveApp::new(server.0.clone(), LIVE_KEY.to_owned(), 60).expect("the live app loads the workspace");
        let base_todays = todays.load(Ordering::SeqCst);
        assert!(base_todays >= 1, "construction loaded /v1/today once");
        delay.store(true, Ordering::SeqCst);
        let listener = RecordingListener::new();
        app.set_listener(Some(Box::new(listener.clone())));
        let before = app.revision();

        app.refresh_async();
        // Wait until the worker's /v1/today request is in flight (the handler holds it).
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while todays.load(Ordering::SeqCst) <= base_todays && std::time::Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }
        assert!(todays.load(Ordering::SeqCst) > base_todays, "the worker started its request");

        // A second async refresh while the first is in flight is coalesced (single-flight).
        app.refresh_async();

        // A read from another thread stays callable while the worker runs: it waits for
        // the core lock (held across the network call, as in the sync model), then returns
        // the refreshed tree without deadlocking.
        let reader = Arc::clone(&app);
        let (tx, rx) = std::sync::mpsc::channel();
        thread::spawn(move || {
            let _ = tx.send(reader.ui_json("{}".into()));
        });
        let read = rx.recv_timeout(Duration::from_secs(10)).expect("ui_json from another thread while refresh_async runs");
        let read = read.expect("ui_json while the worker runs returns a tree");
        assert!(read.contains("\"screen\":\"today\""));
        assert!(!read.contains(LIVE_KEY));

        // Wait for the worker to finish and notify.
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while listener.seen().is_empty() && std::time::Instant::now() < deadline {
            thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(listener.seen(), vec![before + 1], "one worker completion, one bump, one notification");
        assert_eq!(app.revision(), before + 1);

        // Give a stray second worker time to show up, then confirm single-flight.
        thread::sleep(Duration::from_millis(600));
        assert_eq!(todays.load(Ordering::SeqCst), base_todays + 1, "two refresh_async calls while in flight ran one refresh");
        assert_eq!(listener.seen(), vec![before + 1]);
        assert!(!app.state_json().unwrap().contains(LIVE_KEY));
        stop(server);
    }
}
