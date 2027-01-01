//! Store: the shared state owner (architecture phase 1).
//!
//! Owns one AppState snapshot, the origin baseline Reset restores, and a monotonic
//! revision. Pure: no I/O, no network, no platform, no clock. Live orchestration, effects
//! and session handling join in phase 2/3; phase 1 dispatches the existing 12 typed
//! Events through the shared reducer and renders the three presenters.
//!
//! - from_fixture builds from mvp/fixture.json exactly like AppCore (Reset = fixture
//!   baseline).
//! - from_state adopts an existing AppState; Reset restores that initial snapshot.
//! - dispatch_event_json parses one Event and delegates to AppState::dispatch (Reset
//!   restores origin); a failed parse or unknown event changes nothing and does not bump
//!   the revision.
//! - ui(screen, ctx) renders today/settings/devices; an unknown screen falls back to Today
//!   (the phase 1 presenters cover only these three screens; the remaining screens are a
//!   follow-up).
//!
//! AppState's serde shape and Event's semantics are unchanged by this module.

use crate::app::{AppCore, AppState, Event};
use crate::headless::UiTree;
use crate::presenters::{present_devices, present_settings, present_today, PresentContext};

/// The shared state owner. Cloneable snapshot for tests/diagnostics.
#[derive(Clone, Debug)]
pub struct Store {
    state: AppState,
    origin: AppState,
    revision: u64,
}

impl Store {
    /// Builds the store from the MVP fixture, with the same validation and initial state
    /// as AppCore. Reset restores this fixture baseline.
    pub fn from_fixture(fixture_json: &str) -> Result<Self, String> {
        let core = AppCore::new(fixture_json)?;
        let state = core.state().clone();
        Ok(Self { origin: state.clone(), state, revision: 0 })
    }

    /// Adopts an existing AppState (e.g. a live-mapped state). Reset restores this
    /// initial snapshot.
    pub fn from_state(state: AppState) -> Self {
        Self { origin: state.clone(), state, revision: 0 }
    }

    /// The current state snapshot.
    pub fn state(&self) -> &AppState {
        &self.state
    }

    /// The current state as JSON (same shape as AppCore::state_json).
    pub fn state_json(&self) -> String {
        serde_json::to_string(&self.state).unwrap_or_else(|_| "{}".into())
    }

    /// The baseline Reset restores.
    pub fn origin(&self) -> &AppState {
        &self.origin
    }

    /// Monotonic revision: starts at 0 and bumps once per dispatched event. A wake-up
    /// listener gets this number; it is not a content hash.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Applies one typed Event through the shared reducer and returns the new revision.
    /// Reset restores the origin snapshot; every other event keeps the existing semantics
    /// of AppState::dispatch.
    pub fn dispatch(&mut self, event: &Event) -> u64 {
        if matches!(event, Event::Reset) {
            self.state = self.origin.clone();
        } else {
            self.state.dispatch(event);
        }
        self.revision += 1;
        self.revision
    }

    /// Parses one Event JSON and dispatches it. On invalid JSON or an unknown event the
    /// state and revision are unchanged and the error explains why.
    pub fn dispatch_event_json(&mut self, event_json: &str) -> Result<u64, String> {
        let event: Event = serde_json::from_str(event_json).map_err(|error| format!("event is not valid: {error}"))?;
        Ok(self.dispatch(&event))
    }

    /// Renders one screen for the given context. today/settings/devices are covered;
    /// anything else falls back to Today.
    pub fn ui(&self, screen: &str, ctx: &PresentContext) -> UiTree {
        match screen {
            "settings" => present_settings(&self.state, ctx),
            "devices" => present_devices(&self.state, ctx),
            "today" => present_today(&self.state, ctx),
            _ => present_today(&self.state, ctx),
        }
    }

    /// Renders the state's current screen.
    pub fn ui_current(&self, ctx: &PresentContext) -> UiTree {
        self.ui(&self.state.screen, ctx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presenters::PresentContext;

    const FIXTURE: &str = include_str!("../../mvp/fixture.json");

    fn store() -> Store {
        Store::from_fixture(FIXTURE).expect("fixture store")
    }

    #[test]
    fn fixture_store_starts_at_revision_zero() {
        let store = store();
        assert_eq!(store.revision(), 0);
        assert_eq!(store.state().screen, "today");
        assert_eq!(store.state().tab, "today");
        assert_eq!(store.state_json(), AppCore::new(FIXTURE).unwrap().state_json());
        assert_eq!(store.origin().screen, "today");
    }

    #[test]
    fn dispatch_bumps_the_revision_and_updates_state() {
        let mut store = store();
        assert_eq!(store.dispatch_event_json(r#"{"type":"tab","tab":"settings"}"#).unwrap(), 1);
        assert_eq!(store.state().screen, "settings");
        assert_eq!(store.state().tab, "settings");
        assert_eq!(store.dispatch_event_json(r#"{"type":"selectDay","index":2}"#).unwrap(), 2);
        assert_eq!(store.state().selected_day_index, 2);
        assert!(store.state().days[2].selected);
        assert_eq!(store.dispatch_event_json(r#"{"type":"openPage","id":"black-krim"}"#).unwrap(), 3);
        assert_eq!(store.state().screen, "page");
        assert_eq!(store.state().page.as_ref().unwrap().id, "black-krim");
        assert_eq!(store.revision(), 3);
    }

    #[test]
    fn reset_restores_the_fixture_baseline() {
        let mut store = store();
        store.dispatch_event_json(r#"{"type":"tab","tab":"settings"}"#).unwrap();
        store.dispatch_event_json(r#"{"type":"selectDay","index":2}"#).unwrap();
        store.dispatch_event_json(r#"{"type":"openItem","id":"chioggia"}"#).unwrap();
        let changed = store.state_json();
        let revision_before = store.revision();
        assert_eq!(store.dispatch_event_json(r#"{"type":"reset"}"#).unwrap(), revision_before + 1);
        assert_eq!(store.state_json(), AppCore::new(FIXTURE).unwrap().state_json());
        assert_ne!(changed, store.state_json());
        // Reset again at the baseline still bumps the revision.
        assert_eq!(store.dispatch_event_json(r#"{"type":"reset"}"#).unwrap(), revision_before + 2);
    }

    #[test]
    fn from_state_reset_restores_the_adopted_snapshot() {
        let mut fixture = AppCore::new(FIXTURE).unwrap();
        fixture.dispatch(&Event::SelectDay { index: 4 });
        let initial = fixture.state_json();
        let mut store = Store::from_state(fixture.state().clone());
        assert_eq!(store.state_json(), initial);
        store.dispatch_event_json(r#"{"type":"tab","tab":"inbox"}"#).unwrap();
        assert_eq!(store.state().screen, "inbox");
        store.dispatch_event_json(r#"{"type":"reset"}"#).unwrap();
        assert_eq!(store.state_json(), initial);
        assert_eq!(store.state().screen, "today");
    }

    #[test]
    fn invalid_and_unknown_events_change_nothing() {
        let mut store = store();
        let before = store.state_json();
        for bad in ["not json", "{}", r#"{"type":"nope"}"#, r#"{"type":"tab"}"#, r#"{"type":"selectDay","index":"two"}"#] {
            let error = store.dispatch_event_json(bad).unwrap_err();
            assert!(error.contains("event is not valid"), "{bad}: {error}");
            assert_eq!(store.state_json(), before, "{bad} must not change state");
            assert_eq!(store.revision(), 0, "{bad} must not bump the revision");
        }
    }

    #[test]
    fn store_matches_appcore_for_every_fixture_event() {
        let mut app = AppCore::new(FIXTURE).unwrap();
        let mut store = store();
        let events = [
            r#"{"type":"tab","tab":"settings"}"#,
            r#"{"type":"tab","tab":"today"}"#,
            r#"{"type":"selectDay","index":3}"#,
            r#"{"type":"openItem","id":"chioggia"}"#,
            r#"{"type":"back"}"#,
            r#"{"type":"openItem","id":"chioggia"}"#,
            r#"{"type":"approve","id":"chioggia"}"#,
            r#"{"type":"openItem","id":"sown-march"}"#,
            r#"{"type":"refuse","id":"sown-march"}"#,
            r#"{"type":"later","id":"red-kuri"}"#,
            r#"{"type":"openPage","id":"black-krim"}"#,
            r#"{"type":"back"}"#,
            r#"{"type":"savePage","title":"A note","body":"One line."}"#,
            r#"{"type":"clearToast"}"#,
            r#"{"type":"reset"}"#,
            r#"{"type":"signOut"}"#,
        ];
        for json in events {
            let event: Event = serde_json::from_str(json).unwrap();
            app.dispatch(&event);
            store.dispatch_event_json(json).unwrap();
            assert_eq!(store.state_json(), app.state_json(), "mismatch after {json}");
        }
    }

    #[test]
    fn ui_routes_known_screens_and_falls_back_to_today() {
        let state = store();
        let fixture = PresentContext::fixture();
        assert_eq!(state.ui("today", &fixture).screen, "today");
        assert_eq!(state.ui("settings", &fixture).screen, "settings");
        assert_eq!(state.ui("devices", &fixture).screen, "devices");
        assert_eq!(state.ui("nope", &fixture).screen, "today", "unknown screens fall back to Today");
        assert_eq!(state.ui_current(&fixture).screen, "today");
        let mut store = state;
        store.dispatch_event_json(r#"{"type":"tab","tab":"settings"}"#).unwrap();
        assert_eq!(store.ui_current(&fixture).screen, "settings");
        assert_eq!(store.ui("today", &fixture).screen, "today");
    }

    #[test]
    fn state_json_never_holds_a_key() {
        let mut store = store();
        store.dispatch_event_json(r#"{"type":"approve","id":"chioggia"}"#).unwrap();
        store.dispatch_event_json(r#"{"type":"reset"}"#).unwrap();
        let json = store.state_json();
        assert!(!json.contains("fk_"), "no key material in state");
        assert!(!json.contains("Bearer"));
        // The connect form and context are not state either; serializing the context also
        // carries no key (only the address + booleans).
        let ctx = PresentContext::fixture();
        let ctx_json = serde_json::to_string(&ctx).unwrap();
        assert!(!ctx_json.contains("fk_"));
    }
}
