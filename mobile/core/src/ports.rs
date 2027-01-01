//! Ports: the traits the platform implements for the shared core (architecture phase 1).
//!
//! No platform implementation lives here — only the trait definitions and in-memory
//! fakes under testing for unit tests. The renderers implement these over Keychain /
//! Keystore, notification permission, share sheet, WebView, deep links, lifecycle,
//! haptics and the clipboard.
//!
//! Threading (see the Rust core architecture §5 and CONTRACT.md):
//! - SecureStore is called by workers (after a successful Connect): load on auto
//!   sign-in, save after sign-in, clear on sign-out. Implementations must be thread-safe.
//! - Clock is used on workers to stamp cache/outbox entries; thread-safe.
//! - The remaining ports are platform adapters invoked from the main thread when the app
//!   drains platform intents (share, WebView, push registration, haptics, clipboard).
//!   Their results come back to the core as actions, never by blocking a worker.

use std::sync::{Arc, Mutex};

/// A key or other secret that must never be printed by Debug. It is intentionally not
/// Serialize: secrets never cross into state, a tree or a golden.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct Secret(pub String);

impl Secret {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// Reads the secret for the one place that may use it (a transport call or the
    /// SecureStore port). Everything else keeps it wrapped.
    pub fn expose(&self) -> &str {
        &self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.trim().is_empty()
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("\"<redacted>\"")
    }
}

/// A failure from a platform port. It says what is wrong; callers decide the copy.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PortError {
    pub message: String,
}

impl PortError {
    pub fn new(message: impl Into<String>) -> Self {
        Self { message: message.into() }
    }
}

impl std::fmt::Display for PortError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for PortError {}

/// What SecureStore keeps for auto sign-in: the server address and the key. The key is a
/// Secret (Debug redacts it); it is never serialized into AppState or a UiTree.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct StoredSession {
    pub address: String,
    pub key: Secret,
}

impl StoredSession {
    pub fn new(address: impl Into<String>, key: impl Into<String>) -> Self {
        Self { address: address.into(), key: Secret::new(key) }
    }
}

impl std::fmt::Debug for StoredSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StoredSession").field("address", &self.address).field("key", &self.key).finish()
    }
}

/// Keychain / Keystore. Called on workers; must be thread-safe.
pub trait SecureStore: Send + Sync {
    fn load(&self) -> Result<Option<StoredSession>, PortError>;
    fn save(&self, session: &StoredSession) -> Result<(), PortError>;
    fn clear(&self) -> Result<(), PortError>;
}

/// Wall clock for cache/outbox timestamps and relative labels. Called on workers.
pub trait Clock: Send + Sync {
    fn now_unix_ms(&self) -> i64;
}

/// Push registration / notification preference. Called on the main thread.
pub trait Notifications: Send + Sync {
    fn register_push(&self) -> Result<(), PortError>;
    fn set_enabled(&self, enabled: bool) -> Result<(), PortError>;
}

/// Native share sheet. Called on the main thread.
pub trait Share: Send + Sync {
    fn present_share(&self, text: &str) -> Result<(), PortError>;
}

/// Native WebView island for links (e.g. a server page). Called on the main thread.
pub trait WebViewHost: Send + Sync {
    fn open(&self, url: &str) -> Result<(), PortError>;
    fn dismiss(&self) -> Result<(), PortError>;
}

/// Pending deep link, if any. Polled on the main thread when the app becomes active.
pub trait DeepLinks: Send + Sync {
    fn take_pending(&self) -> Option<String>;
}

/// Foreground/background state. Read on the main thread to decide whether a worker may
/// refresh, reconnect or present a platform intent.
pub trait Lifecycle: Send + Sync {
    fn is_foreground(&self) -> bool;
}

/// Haptic feedback kinds (design-system names).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HapticKind {
    Light,
    Medium,
    Heavy,
    Selection,
}

/// Haptics. Called on the main thread.
pub trait Haptics: Send + Sync {
    fn impact(&self, kind: HapticKind);
}

/// Clipboard. Called on the main thread.
pub trait Clipboard: Send + Sync {
    fn write_text(&self, text: &str) -> Result<(), PortError>;
    fn read_text(&self) -> Option<String>;
}

/// The platform ports the core is given. Cloning shares the same implementations (Arc).
#[derive(Clone)]
pub struct Ports {
    pub secure_store: Arc<dyn SecureStore>,
    pub clock: Arc<dyn Clock>,
    pub notifications: Arc<dyn Notifications>,
    pub share: Arc<dyn Share>,
    pub web_view: Arc<dyn WebViewHost>,
    pub deep_links: Arc<dyn DeepLinks>,
    pub lifecycle: Arc<dyn Lifecycle>,
    pub haptics: Arc<dyn Haptics>,
    pub clipboard: Arc<dyn Clipboard>,
}

impl Ports {
    /// Builds ports from the in-memory fakes (tests only).
    pub fn fake() -> (testing::FakePorts, Ports) {
        let fakes = testing::FakePorts::new();
        let ports = fakes.ports();
        (fakes, ports)
    }
}

/// In-memory fakes for unit tests. No platform code, no I/O.
pub mod testing {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    /// In-memory SecureStore. Records saves and clears so tests can assert on them.
    #[derive(Default)]
    pub struct MemorySecureStore {
        inner: Mutex<MemorySecureInner>,
    }

    #[derive(Default)]
    struct MemorySecureInner {
        session: Option<StoredSession>,
        saves: Vec<StoredSession>,
        clears: usize,
        fail: Option<String>,
    }

    impl MemorySecureStore {
        pub fn new() -> Self {
            Self::default()
        }

        pub fn with_session(session: StoredSession) -> Self {
            let store = Self::default();
            store.inner.lock().unwrap().session = Some(session);
            store
        }

        /// Makes every call fail with this message until set to None.
        pub fn set_failure(&self, message: Option<&str>) {
            self.inner.lock().unwrap().fail = message.map(str::to_string);
        }

        pub fn session(&self) -> Option<StoredSession> {
            self.inner.lock().unwrap().session.clone()
        }

        pub fn saves(&self) -> Vec<StoredSession> {
            self.inner.lock().unwrap().saves.clone()
        }

        pub fn clears(&self) -> usize {
            self.inner.lock().unwrap().clears
        }
    }

    impl SecureStore for MemorySecureStore {
        fn load(&self) -> Result<Option<StoredSession>, PortError> {
            let inner = self.inner.lock().unwrap();
            if let Some(message) = &inner.fail {
                return Err(PortError::new(message.clone()));
            }
            Ok(inner.session.clone())
        }

        fn save(&self, session: &StoredSession) -> Result<(), PortError> {
            let mut inner = self.inner.lock().unwrap();
            if let Some(message) = &inner.fail {
                return Err(PortError::new(message.clone()));
            }
            inner.session = Some(session.clone());
            inner.saves.push(session.clone());
            Ok(())
        }

        fn clear(&self) -> Result<(), PortError> {
            let mut inner = self.inner.lock().unwrap();
            if let Some(message) = &inner.fail {
                return Err(PortError::new(message.clone()));
            }
            inner.session = None;
            inner.clears += 1;
            Ok(())
        }
    }

    /// A clock fixed at a chosen millisecond instant; tests can advance it.
    pub struct FixedClock {
        now: Mutex<i64>,
    }

    impl FixedClock {
        pub fn new(now_unix_ms: i64) -> Self {
            Self { now: Mutex::new(now_unix_ms) }
        }

        pub fn set(&self, now_unix_ms: i64) {
            *self.now.lock().unwrap() = now_unix_ms;
        }

        pub fn advance(&self, by_ms: i64) {
            *self.now.lock().unwrap() += by_ms;
        }
    }

    impl Clock for FixedClock {
        fn now_unix_ms(&self) -> i64 {
            *self.now.lock().unwrap()
        }
    }

    #[derive(Default)]
    pub struct MemoryNotifications {
        pushes: Mutex<usize>,
        enabled: Mutex<Option<bool>>,
    }

    impl MemoryNotifications {
        pub fn new() -> Self {
            Self::default()
        }

        pub fn pushes(&self) -> usize {
            *self.pushes.lock().unwrap()
        }

        pub fn enabled(&self) -> Option<bool> {
            *self.enabled.lock().unwrap()
        }
    }

    impl Notifications for MemoryNotifications {
        fn register_push(&self) -> Result<(), PortError> {
            *self.pushes.lock().unwrap() += 1;
            Ok(())
        }

        fn set_enabled(&self, enabled: bool) -> Result<(), PortError> {
            *self.enabled.lock().unwrap() = Some(enabled);
            Ok(())
        }
    }

    #[derive(Default)]
    pub struct MemoryShare {
        shared: Mutex<Vec<String>>,
    }

    impl MemoryShare {
        pub fn new() -> Self {
            Self::default()
        }

        pub fn shared(&self) -> Vec<String> {
            self.shared.lock().unwrap().clone()
        }
    }

    impl Share for MemoryShare {
        fn present_share(&self, text: &str) -> Result<(), PortError> {
            self.shared.lock().unwrap().push(text.to_string());
            Ok(())
        }
    }

    #[derive(Default)]
    pub struct MemoryWebView {
        opened: Mutex<Vec<String>>,
        dismissed: Mutex<usize>,
    }

    impl MemoryWebView {
        pub fn new() -> Self {
            Self::default()
        }

        pub fn opened(&self) -> Vec<String> {
            self.opened.lock().unwrap().clone()
        }

        pub fn dismissed(&self) -> usize {
            *self.dismissed.lock().unwrap()
        }
    }

    impl WebViewHost for MemoryWebView {
        fn open(&self, url: &str) -> Result<(), PortError> {
            self.opened.lock().unwrap().push(url.to_string());
            Ok(())
        }

        fn dismiss(&self) -> Result<(), PortError> {
            *self.dismissed.lock().unwrap() += 1;
            Ok(())
        }
    }

    #[derive(Default)]
    pub struct MemoryDeepLinks {
        pending: Mutex<Option<String>>,
    }

    impl MemoryDeepLinks {
        pub fn new() -> Self {
            Self::default()
        }

        pub fn set_pending(&self, link: Option<&str>) {
            *self.pending.lock().unwrap() = link.map(str::to_string);
        }
    }

    impl DeepLinks for MemoryDeepLinks {
        fn take_pending(&self) -> Option<String> {
            self.pending.lock().unwrap().take()
        }
    }

    pub struct MemoryLifecycle {
        foreground: AtomicBool,
    }

    impl MemoryLifecycle {
        pub fn new(foreground: bool) -> Self {
            Self { foreground: AtomicBool::new(foreground) }
        }

        pub fn set_foreground(&self, foreground: bool) {
            self.foreground.store(foreground, Ordering::SeqCst);
        }
    }

    impl Lifecycle for MemoryLifecycle {
        fn is_foreground(&self) -> bool {
            self.foreground.load(Ordering::SeqCst)
        }
    }

    #[derive(Default)]
    pub struct MemoryHaptics {
        kinds: Mutex<Vec<HapticKind>>,
    }

    impl MemoryHaptics {
        pub fn new() -> Self {
            Self::default()
        }

        pub fn kinds(&self) -> Vec<HapticKind> {
            self.kinds.lock().unwrap().clone()
        }
    }

    impl Haptics for MemoryHaptics {
        fn impact(&self, kind: HapticKind) {
            self.kinds.lock().unwrap().push(kind);
        }
    }

    #[derive(Default)]
    pub struct MemoryClipboard {
        text: Mutex<Option<String>>,
    }

    impl MemoryClipboard {
        pub fn new() -> Self {
            Self::default()
        }

        pub fn set(&self, text: Option<&str>) {
            *self.text.lock().unwrap() = text.map(str::to_string);
        }
    }

    impl Clipboard for MemoryClipboard {
        fn write_text(&self, text: &str) -> Result<(), PortError> {
            *self.text.lock().unwrap() = Some(text.to_string());
            Ok(())
        }

        fn read_text(&self) -> Option<String> {
            self.text.lock().unwrap().clone()
        }
    }

    /// All fake ports at once, with handles for assertions.
    pub struct FakePorts {
        pub secure_store: Arc<MemorySecureStore>,
        pub clock: Arc<FixedClock>,
        pub notifications: Arc<MemoryNotifications>,
        pub share: Arc<MemoryShare>,
        pub web_view: Arc<MemoryWebView>,
        pub deep_links: Arc<MemoryDeepLinks>,
        pub lifecycle: Arc<MemoryLifecycle>,
        pub haptics: Arc<MemoryHaptics>,
        pub clipboard: Arc<MemoryClipboard>,
    }

    impl FakePorts {
        pub fn new() -> Self {
            Self {
                secure_store: Arc::new(MemorySecureStore::new()),
                clock: Arc::new(FixedClock::new(1_800_000_000_000)),
                notifications: Arc::new(MemoryNotifications::new()),
                share: Arc::new(MemoryShare::new()),
                web_view: Arc::new(MemoryWebView::new()),
                deep_links: Arc::new(MemoryDeepLinks::new()),
                lifecycle: Arc::new(MemoryLifecycle::new(true)),
                haptics: Arc::new(MemoryHaptics::new()),
                clipboard: Arc::new(MemoryClipboard::new()),
            }
        }

        pub fn ports(&self) -> Ports {
            Ports {
                secure_store: self.secure_store.clone(),
                clock: self.clock.clone(),
                notifications: self.notifications.clone(),
                share: self.share.clone(),
                web_view: self.web_view.clone(),
                deep_links: self.deep_links.clone(),
                lifecycle: self.lifecycle.clone(),
                haptics: self.haptics.clone(),
                clipboard: self.clipboard.clone(),
            }
        }
    }

    impl Default for FakePorts {
        fn default() -> Self {
            Self::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testing::{FakePorts, MemorySecureStore};
    use super::*;

    #[test]
    fn secrets_are_redacted_by_debug_and_equality_still_compares_them() {
        let secret = Secret::new("fk_live_sentinel_never_printed");
        assert_eq!(format!("{secret:?}"), "\"<redacted>\"");
        assert_eq!(secret.expose(), "fk_live_sentinel_never_printed");
        assert!(!format!("{secret:?}").contains("fk_"));
        assert_eq!(Secret::new("a"), Secret::new("a"));
        assert_ne!(Secret::new("a"), Secret::new("b"));
        let session = StoredSession::new("http://127.0.0.1:4850", "fk_live_sentinel_never_printed");
        let debug = format!("{session:?}");
        assert!(debug.contains("http://127.0.0.1:4850"));
        assert!(!debug.contains("fk_"), "{debug}");
    }

    #[test]
    fn memory_secure_store_saves_loads_clears_and_can_fail() {
        let store = MemorySecureStore::new();
        assert!(store.load().unwrap().is_none());
        let session = StoredSession::new("http://127.0.0.1:4850", "fk_sentinel");
        store.save(&session).unwrap();
        assert_eq!(store.load().unwrap().as_ref().unwrap().address, "http://127.0.0.1:4850");
        assert_eq!(store.load().unwrap().as_ref().unwrap().key.expose(), "fk_sentinel");
        assert_eq!(store.saves().len(), 1);
        store.clear().unwrap();
        assert!(store.load().unwrap().is_none());
        assert_eq!(store.clears(), 1);
        store.set_failure(Some("keychain is locked"));
        assert_eq!(store.load().unwrap_err().message, "keychain is locked");
        assert_eq!(store.save(&session).unwrap_err().message, "keychain is locked");
        assert_eq!(store.clear().unwrap_err().message, "keychain is locked");
    }

    #[test]
    fn the_other_fakes_record_their_calls_and_are_thread_safe() {
        let fake = FakePorts::new();
        let ports = fake.ports();
        assert_eq!(ports.clock.now_unix_ms(), 1_800_000_000_000);
        fake.clock.advance(500);
        assert_eq!(ports.clock.now_unix_ms(), 1_800_000_000_500);
        ports.notifications.register_push().unwrap();
        ports.notifications.set_enabled(true).unwrap();
        assert_eq!(fake.notifications.pushes(), 1);
        assert_eq!(fake.notifications.enabled(), Some(true));
        ports.share.present_share("hello").unwrap();
        assert_eq!(fake.share.shared(), vec!["hello".to_string()]);
        ports.web_view.open("https://example.test/page").unwrap();
        ports.web_view.dismiss().unwrap();
        assert_eq!(fake.web_view.opened(), vec!["https://example.test/page".to_string()]);
        assert_eq!(fake.web_view.dismissed(), 1);
        fake.deep_links.set_pending(Some("factkeep://open?id=1"));
        assert_eq!(ports.deep_links.take_pending().as_deref(), Some("factkeep://open?id=1"));
        assert!(ports.deep_links.take_pending().is_none());
        assert!(ports.lifecycle.is_foreground());
        fake.lifecycle.set_foreground(false);
        assert!(!ports.lifecycle.is_foreground());
        ports.haptics.impact(HapticKind::Selection);
        assert_eq!(fake.haptics.kinds(), vec![HapticKind::Selection]);
        ports.clipboard.write_text("copied").unwrap();
        assert_eq!(ports.clipboard.read_text().as_deref(), Some("copied"));

        // The fake ports can be shared across threads (Arc + Mutex/Atomic).
        let clone = ports.clone();
        let handle = std::thread::spawn(move || {
            clone.notifications.register_push().unwrap();
            clone.share.present_share("from worker").unwrap();
        });
        handle.join().unwrap();
        assert_eq!(fake.notifications.pushes(), 2);
        assert_eq!(fake.share.shared(), vec!["hello".to_string(), "from worker".to_string()]);
    }
}
