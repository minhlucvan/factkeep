//! Effects: what the core asks the outside world to do, in three classes.
//!
//! Architecture §5 / §10 decision (phase 1):
//! - **Transport** (Rust workers, variants only here): network/session work the core will
//!   run on workers in phase 2/3 (connect, refresh, end key, approve/refuse, thread
//!   actions, find, save edit, capture). No transport is executed in phase 1.
//! - **Port** (thread-safe platform services, called on workers): SecureStore persistence
//!   of the session. PersistSession carries the key as a Secret (Debug redacts it); it is
//!   never in AppState, a tree or a golden.
//! - **Platform intents** (drained via drain_effects()/queue, executed on the main thread,
//!   results come back as actions): alerts, sheets, share, WebView, push registration,
//!   haptics, permission requests. The core never blocks a worker on them.
//!
//! plan_effects is a small pure seed for typed Events that already have a clear effect.
//! It is NOT the live orchestration: live string events (refresh, openDevices, endKey,
//! ...) are handled by LiveCore today and join the store in phase 2/3. No scheduler lives
//! here; concurrency is per-resource and epoch-guarded (see CONTRACT.md).
//!
//! Concurrency sketch (documented in CONTRACT.md, not implemented phase 1): session /
//! connect / sign-out are single-flight + epoch; refresh coalesces; search is
//! latest-wins; page/threads are per-resource; writes are per-target; an epoch guard
//! drops stale results (an epoch bump is not cancellation of in-flight work).

use std::collections::VecDeque;

use crate::app::Event;
use crate::ports::{HapticKind, PortError, Ports, Secret, StoredSession};

/// What the outside world is asked to do. Derived Debug redacts keys because the key
/// field is a Secret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    // ---- Transport (Rust workers; variants only in phase 1) ----
    /// Connect to a server with the renderer-held key (comes from submitConnect).
    Connect { address: String, key: Secret },
    /// Reload the workspace from the server (refresh/retry).
    Refresh,
    /// End another device key on the server.
    EndKey { id: String },
    /// Approve a waiting item.
    Approve { id: String },
    /// Refuse a waiting item with a reason.
    Refuse { id: String, reason: String },
    /// Start a comment thread on a page.
    ThreadComment { page_key: String, text: String },
    /// Reply in a thread.
    ThreadReply { thread: String, text: String },
    /// Resolve a thread.
    ThreadResolve { thread: String },
    /// Reopen a resolved thread.
    ThreadReopen { thread: String },
    /// Search the workspace.
    Find { query: String },
    /// Save the page editor.
    SaveEdit { title: String, body: String },
    /// Capture a new note.
    Capture { title: String, body: String },

    // ---- Port (thread-safe storage, called on workers) ----
    /// Save the session (address + key) in SecureStore for auto sign-in.
    PersistSession { address: String, key: Secret },
    /// Forget the saved session (sign-out / signedOut).
    ClearSession,

    // ---- Platform intents (drained, executed on main; results come back as actions) ----
    /// Present a confirm/destructive alert for a dialog id.
    PresentAlert { dialog_id: String, title: String, message: String, confirm: String, cancel: Option<String> },
    /// Present a text-entry sheet (e.g. refusal reason, composer, editor).
    PresentSheet { sheet_id: String, title: String },
    /// Present the native share sheet.
    PresentShare { text: String },
    /// Open the native WebView island.
    OpenWebView { url: String },
    /// Dismiss the WebView island.
    DismissWebView,
    /// Register for push notifications (after permission).
    RegisterPush,
    /// Play a haptic.
    Haptic { kind: HapticKind },
    /// Ask for a platform permission (e.g. notifications).
    RequestPermission { permission: String },
}

/// The three effect classes from the architecture (§5 / §10).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectClass {
    /// Network/session work the core runs on Rust workers.
    Transport,
    /// Thread-safe storage/clock/SecureStore services called on workers.
    Port,
    /// Main-thread intents drained via drain_effects(); results return as actions.
    Platform,
}

impl Effect {
    /// Convenience: Connect with the key wrapped as a Secret.
    pub fn connect(address: impl Into<String>, key: impl Into<String>) -> Self {
        Self::Connect { address: address.into(), key: Secret::new(key) }
    }

    /// Convenience: PersistSession with the key wrapped as a Secret.
    pub fn persist_session(address: impl Into<String>, key: impl Into<String>) -> Self {
        Self::PersistSession { address: address.into(), key: Secret::new(key) }
    }

    /// Which class this effect belongs to.
    pub fn class(&self) -> EffectClass {
        match self {
            Effect::Connect { .. }
            | Effect::Refresh
            | Effect::EndKey { .. }
            | Effect::Approve { .. }
            | Effect::Refuse { .. }
            | Effect::ThreadComment { .. }
            | Effect::ThreadReply { .. }
            | Effect::ThreadResolve { .. }
            | Effect::ThreadReopen { .. }
            | Effect::Find { .. }
            | Effect::SaveEdit { .. }
            | Effect::Capture { .. } => EffectClass::Transport,
            Effect::PersistSession { .. } | Effect::ClearSession => EffectClass::Port,
            Effect::PresentAlert { .. }
            | Effect::PresentSheet { .. }
            | Effect::PresentShare { .. }
            | Effect::OpenWebView { .. }
            | Effect::DismissWebView
            | Effect::RegisterPush
            | Effect::Haptic { .. }
            | Effect::RequestPermission { .. } => EffectClass::Platform,
        }
    }

    /// True for effects a UI drain hands to the main thread (platform intents).
    pub fn is_platform_intent(&self) -> bool {
        self.class() == EffectClass::Platform
    }
}

/// The pure seed: typed Events that already imply an effect. Everything else returns an
/// empty list; live orchestration (refresh on load, connect, openDevices, endKey, ...)
/// is not duplicated here.
pub fn plan_effects(event: &Event) -> Vec<Effect> {
    match event {
        // Signing out clears the saved session key.
        Event::SignOut => vec![Effect::ClearSession],
        // Reset reloads the workspace from the server in live mode (fixture reset is the
        // reducer's own job).
        Event::Reset => vec![Effect::Refresh],
        _ => Vec::new(),
    }
}

/// A small FIFO queue of effects. MobileApp owns one behind its state lock: dispatch
/// appends, drain_effects() takes everything (and drops the lock before the caller runs
/// platform intents on the main thread). Not internally synchronized: the owner's lock
/// is the synchronization point.
#[derive(Clone, Debug, Default)]
pub struct EffectQueue {
    queue: VecDeque<Effect>,
}

impl EffectQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, effect: Effect) {
        self.queue.push_back(effect);
    }

    pub fn extend(&mut self, effects: impl IntoIterator<Item = Effect>) {
        self.queue.extend(effects);
    }

    /// Takes every queued effect in order.
    pub fn drain(&mut self) -> Vec<Effect> {
        self.queue.drain(..).collect()
    }

    pub fn peek(&self) -> Option<&Effect> {
        self.queue.front()
    }

    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }

    pub fn len(&self) -> usize {
        self.queue.len()
    }
}

/// Runs one effect through the platform ports. Returns Ok(true) when a port was called,
/// Ok(false) when the effect is not a port/platform call (e.g. a transport effect a
/// worker owns). Errors are PortError; the caller decides copy and whether to retry.
pub fn run_port_effect(effect: &Effect, ports: &Ports) -> Result<bool, PortError> {
    match effect {
        Effect::PersistSession { address, key } => {
            ports.secure_store.save(&StoredSession { address: address.clone(), key: key.clone() })?;
            Ok(true)
        }
        Effect::ClearSession => {
            ports.secure_store.clear()?;
            Ok(true)
        }
        Effect::RegisterPush => {
            ports.notifications.register_push()?;
            Ok(true)
        }
        Effect::PresentShare { text } => {
            ports.share.present_share(text)?;
            Ok(true)
        }
        Effect::OpenWebView { url } => {
            ports.web_view.open(url)?;
            Ok(true)
        }
        Effect::DismissWebView => {
            ports.web_view.dismiss()?;
            Ok(true)
        }
        _ => Ok(false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::testing::FakePorts;
    use crate::ports::{HapticKind, StoredSession};

    fn every_effect() -> Vec<Effect> {
        vec![
            Effect::connect("http://127.0.0.1:4850", "fk_sentinel"),
            Effect::Refresh,
            Effect::EndKey { id: "w1".into() },
            Effect::Approve { id: "chioggia".into() },
            Effect::Refuse { id: "chioggia".into(), reason: "Where from?".into() },
            Effect::ThreadComment { page_key: "black-krim".into(), text: "A note".into() },
            Effect::ThreadReply { thread: "t1".into(), text: "A reply".into() },
            Effect::ThreadResolve { thread: "t1".into() },
            Effect::ThreadReopen { thread: "t1".into() },
            Effect::Find { query: "chioggia".into() },
            Effect::SaveEdit { title: "A title".into(), body: "Body".into() },
            Effect::Capture { title: "A title".into(), body: "Body".into() },
            Effect::persist_session("http://127.0.0.1:4850", "fk_sentinel"),
            Effect::ClearSession,
            Effect::PresentAlert { dialog_id: "endKey".into(), title: "End “writer”'s key?".into(), message: "That key will stop working.".into(), confirm: "End key".into(), cancel: Some("Cancel".into()) },
            Effect::PresentSheet { sheet_id: "refuse".into(), title: "Refuse this change?".into() },
            Effect::PresentShare { text: "https://example.test/page".into() },
            Effect::OpenWebView { url: "https://example.test/page".into() },
            Effect::DismissWebView,
            Effect::RegisterPush,
            Effect::Haptic { kind: HapticKind::Light },
            Effect::RequestPermission { permission: "notifications".into() },
        ]
    }

    #[test]
    fn every_effect_has_exactly_one_class() {
        let effects = every_effect();
        let transport = effects.iter().filter(|e| e.class() == EffectClass::Transport).count();
        let port = effects.iter().filter(|e| e.class() == EffectClass::Port).count();
        let platform = effects.iter().filter(|e| e.class() == EffectClass::Platform).count();
        assert_eq!((transport, port, platform), (12, 2, 8));
        assert_eq!(transport + port + platform, effects.len());
        assert!(Effect::Haptic { kind: HapticKind::Selection }.is_platform_intent());
        assert!(!Effect::Refresh.is_platform_intent());
        assert!(!Effect::ClearSession.is_platform_intent());
    }

    #[test]
    fn debug_redacts_every_key() {
        for effect in [Effect::connect("http://127.0.0.1:4850", "fk_live_sentinel_never_printed"), Effect::persist_session("http://127.0.0.1:4850", "fk_live_sentinel_never_printed")] {
            let debug = format!("{effect:?}");
            assert!(debug.contains("http://127.0.0.1:4850"), "{debug}");
            assert!(!debug.contains("fk_"), "{debug}");
            assert!(debug.contains("redacted"), "{debug}");
        }
        let stored = StoredSession::new("http://127.0.0.1:4850", "fk_live_sentinel_never_printed");
        assert!(!format!("{stored:?}").contains("fk_"));
    }

    #[test]
    fn plan_effects_is_a_small_pure_seed() {
        assert_eq!(plan_effects(&Event::SignOut), vec![Effect::ClearSession]);
        assert_eq!(plan_effects(&Event::Reset), vec![Effect::Refresh]);
        for event in [
            Event::Tab { tab: "today".into() },
            Event::SelectDay { index: 0 },
            Event::OpenItem { id: "chioggia".into() },
            Event::OpenPage { id: "black-krim".into() },
            Event::Back,
            Event::Approve { id: "chioggia".into() },
            Event::Refuse { id: "chioggia".into() },
            Event::Later { id: "chioggia".into() },
            Event::SavePage { title: "A note".into(), body: "One line.".into() },
            Event::ClearToast,
        ] {
            assert!(plan_effects(&event).is_empty(), "{event:?}");
        }
        // Live-only work (refresh, connect, endKey) is not planned from typed events in
        // phase 1; plan_effects stays a small seed.
        assert_eq!(plan_effects(&Event::Tab { tab: "settings".into() }).len(), 0);
    }

    #[test]
    fn the_queue_drains_in_fifo_order() {
        let mut queue = EffectQueue::new();
        assert!(queue.is_empty());
        queue.push(Effect::Refresh);
        queue.extend(plan_effects(&Event::SignOut));
        queue.push(Effect::Haptic { kind: HapticKind::Selection });
        assert_eq!(queue.len(), 3);
        assert_eq!(queue.peek(), Some(&Effect::Refresh));
        let drained = queue.drain();
        assert_eq!(drained, vec![Effect::Refresh, Effect::ClearSession, Effect::Haptic { kind: HapticKind::Selection }]);
        assert!(queue.is_empty());
        assert!(queue.drain().is_empty());
    }

    #[test]
    fn port_and_platform_effects_run_through_the_fake_ports() {
        let fake = FakePorts::new();
        let ports = fake.ports();
        // Port: persist and clear the session in SecureStore.
        assert!(run_port_effect(&Effect::persist_session("http://127.0.0.1:4850", "fk_sentinel"), &ports).unwrap());
        let saved = fake.secure_store.session().expect("saved session");
        assert_eq!(saved.address, "http://127.0.0.1:4850");
        assert_eq!(saved.key.expose(), "fk_sentinel");
        assert_eq!(fake.secure_store.saves().len(), 1);
        assert!(run_port_effect(&Effect::ClearSession, &ports).unwrap());
        assert!(fake.secure_store.session().is_none());
        assert_eq!(fake.secure_store.clears(), 1);
        // Platform intents.
        assert!(run_port_effect(&Effect::PresentShare { text: "hello".into() }, &ports).unwrap());
        assert_eq!(fake.share.shared(), vec!["hello".to_string()]);
        assert!(run_port_effect(&Effect::OpenWebView { url: "https://example.test/page".into() }, &ports).unwrap());
        assert_eq!(fake.web_view.opened(), vec!["https://example.test/page".to_string()]);
        assert!(run_port_effect(&Effect::DismissWebView, &ports).unwrap());
        assert_eq!(fake.web_view.dismissed(), 1);
        assert!(run_port_effect(&Effect::RegisterPush, &ports).unwrap());
        assert_eq!(fake.notifications.pushes(), 1);
        // Main-thread-only intents are not port calls here: the renderer presents them.
        assert!(!run_port_effect(&Effect::PresentAlert { dialog_id: "endKey".into(), title: "End?".into(), message: "Stops.".into(), confirm: "End key".into(), cancel: Some("Cancel".into()) }, &ports).unwrap());
        assert!(!run_port_effect(&Effect::Haptic { kind: HapticKind::Light }, &ports).unwrap());
        assert!(!run_port_effect(&Effect::RequestPermission { permission: "notifications".into() }, &ports).unwrap());
        // Transport effects belong to workers.
        assert!(!run_port_effect(&Effect::connect("http://127.0.0.1:4850", "fk_sentinel"), &ports).unwrap());
        assert!(!run_port_effect(&Effect::Refresh, &ports).unwrap());
        assert!(!run_port_effect(&Effect::EndKey { id: "w1".into() }, &ports).unwrap());
        assert!(fake.share.shared().len() == 1, "transport effects did not touch ports");
    }

    #[test]
    fn a_failing_port_returns_the_error() {
        let fake = FakePorts::new();
        let ports = fake.ports();
        fake.secure_store.set_failure(Some("keychain is locked"));
        let error = run_port_effect(&Effect::persist_session("http://127.0.0.1:4850", "fk_sentinel"), &ports).unwrap_err();
        assert_eq!(error.message, "keychain is locked");
        let error = run_port_effect(&Effect::ClearSession, &ports).unwrap_err();
        assert_eq!(error.message, "keychain is locked");
    }
}
