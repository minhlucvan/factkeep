//! Headless UI golden tests (architecture phase 1).
//!
//! Each golden is the pretty-printed UiTree for one fixed input: a fixture or live-like
//! AppState plus a PresentContext. Live-like states are fixture state clones with live
//! half facts and devices laid over them (phase 2 owns the real live mapping and store
//! orchestration); no clock, no network, no randomness is touched here.
//!
//! Regenerate the goldens after an intended tree change:
//!
//!     BLESS=1 cargo test --manifest-path mobile/core/Cargo.toml --test headless_golden
//!
//! Otherwise the test compares the JSON exactly and names the first differing line.
//! Also guarded here:
//! - every node/control/action carries a non-empty id and every action id is in the single
//!   ACTION_REGISTRY;
//! - every TypedEvent action deserializes to an Event and dispatches through Store, every
//!   LiveEvent action names an event LiveCore::dispatch_json handles, and every UiIntent
//!   has no event mapping (all three classes appear in the goldens);
//! - the secure key rule: no golden, state or context contains a key (a sentinel fk_ key
//!   never appears), secure fields are empty + placeholder with no change action, and
//!   submitConnect carries no params (the renderer supplies address + secure buffer only
//!   at commit).

use std::collections::BTreeSet;

use factkeep_mobile_core::app::{AppCore, AppState, Day, Demo, DeviceKey, Devices, Event, SavedStory, Stats, Toast};
use factkeep_mobile_core::effects::Effect;
use factkeep_mobile_core::headless::{
    action_event_json, action_spec, sample_action, ActionKind, UiAction, UiDialog, ACTION_REGISTRY,
};
use factkeep_mobile_core::presenters::{PresentConnectForm, PresentConnection, PresentContext, PresentError};
use factkeep_mobile_core::store::Store;
use serde_json::Value;

const FIXTURE: &str = include_str!("../../mvp/fixture.json");
const LIVE_SOURCE: &str = include_str!("../../live/src/lib.rs");
/// A fake typed key used only to prove it never leaks into a tree, state or golden.
const SENTINEL_KEY: &str = "fk_sentinel_never_in_a_tree";

/// The node kinds the schema defines. Banners, toasts and dialogs also carry a kind field,
/// but they are tree fields, not nodes; they are checked separately.
const NODE_KINDS: &[&str] = &[
    "section",
    "card",
    "heading",
    "text",
    "row",
    "chip",
    "button",
    "iconButton",
    "field",
    "propertyList",
    "statGrid",
    "dayStrip",
    "emptyState",
    "keyPill",
    "divider",
];

struct Case {
    name: &'static str,
    screen: &'static str,
    state: AppState,
    ctx: PresentContext,
}

fn fixture_state() -> AppState {
    AppCore::new(FIXTURE).expect("MVP fixture is valid").state().clone()
}

/// Live-like Today/Settings/Devices state: the fixture's workspace data with live facts
/// (workspace title, person name, server address, note and greeting). Phase 2 replaces
/// this with the real LiveCore mapping.
fn live_base(screen: &str, tab: &str) -> AppState {
    let mut state = fixture_state();
    state.screen = screen.into();
    state.tab = tab.into();
    state.demo = Demo {
        workspace: "larkmoor".into(),
        person: "Ana".into(),
        server: "http://127.0.0.1:4850".into(),
        note: "Live server · real workspace data".into(),
    };
    state.greeting = "Good morning, Ana".into();
    state
}

/// The state after a signedOut failure, matching LiveCore: workspace data and routes are
/// cleared to the initial live state, the address stays in the connection.
fn signed_out_state() -> AppState {
    let mut state = live_base("today", "today");
    state.demo = Demo { workspace: String::new(), person: String::new(), server: String::new(), note: "Live server".into() };
    state.greeting = "Good morning".into();
    state.selected_day_index = 0;
    state.days = vec![Day { weekday: "Thu".into(), day: "31".into(), label: "Thursday 31 December".into(), selected: true }];
    state.waiting.clear();
    state.waiting_count = 0;
    state.tasks.clear();
    state.news.clear();
    state.pages.clear();
    state.item = None;
    state.page = None;
    state.search = None;
    state.journal = None;
    state.graph = None;
    state.members = None;
    state.trust = None;
    state.task_board = None;
    state.task = None;
    state.edit = None;
    state.devices = None;
    state.toast = None;
    state.saved_story = SavedStory::default();
    state.stats = Stats { waiting: 0, tasks: 0, news: 0, pages: 0, approved: 0, refused: 0, added: 0 };
    state
}

fn device_key(id: &str, name: &str, role: &str, you: bool, active: bool, made: &str, ended: &str) -> DeviceKey {
    DeviceKey {
        id: id.into(),
        name: name.into(),
        role: role.into(),
        kind: "hand".into(),
        made: made.into(),
        ends: String::new(),
        ended: ended.into(),
        you,
        active,
    }
}

/// Ready with 2 keys including one ended (this device + an ended writer key).
fn devices_two() -> Devices {
    Devices {
        keys: vec![
            device_key("me1", "Ana", "manage", true, true, "just now", ""),
            device_key("old", "writer", "work", false, false, "5 min ago", "just now"),
        ],
        yours: "me1".into(),
        complete: true,
    }
}

/// Ready with 3 keys: this device, one active other key (End button) and one ended key.
fn devices_three() -> Devices {
    Devices {
        keys: vec![
            device_key("me1", "Ana", "manage", true, true, "just now", ""),
            device_key("w1", "writer", "work", false, true, "5 min ago", ""),
            device_key("old", "writer", "work", false, false, "5 min ago", "just now"),
        ],
        yours: "me1".into(),
        complete: true,
    }
}

fn ready_connection() -> PresentConnection {
    PresentConnection::ready("http://127.0.0.1:4850", "larkmoor", "Ana", "manage", "just now")
}

fn offline_connection() -> PresentConnection {
    PresentConnection {
        status: "offline".into(),
        address: "http://127.0.0.1:4850".into(),
        error: Some(PresentError { kind: "network".into(), code: None, message: "The server didn’t answer.".into(), retryable: true }),
        retryable: true,
        ..Default::default()
    }
}

fn signed_out_connection() -> PresentConnection {
    PresentConnection { status: "signedOut".into(), address: "http://127.0.0.1:4850".into(), ..Default::default() }
}

fn cases() -> Vec<Case> {
    let fixture = fixture_state();
    let mut fixture_settings = fixture.clone();
    fixture_settings.tab = "settings".into();
    fixture_settings.screen = "settings".into();
    let mut fixture_devices = fixture.clone();
    fixture_devices.tab = "settings".into();
    fixture_devices.screen = "devices".into();

    let ready = ready_connection();
    let live_today = live_base("today", "today");
    let live_settings = live_base("settings", "settings");
    let mut dev_ready = live_base("devices", "settings");
    dev_ready.devices = Some(devices_two());
    let mut dev_three = live_base("devices", "settings");
    dev_three.devices = Some(devices_three());

    let signed_out = signed_out_state();
    let mut so_settings = signed_out.clone();
    so_settings.tab = "settings".into();
    so_settings.screen = "settings".into();
    let mut so_devices = signed_out.clone();
    so_devices.tab = "settings".into();
    so_devices.screen = "devices".into();

    let mut today_toast = live_today.clone();
    today_toast.toast = Some(Toast { kind: "ok".into(), text: "Approved “Chioggia”".into() });
    let mut settings_toast = live_settings.clone();
    settings_toast.toast = Some(Toast { kind: "ok".into(), text: "Saved “A note”".into() });
    let mut devices_toast = dev_ready.clone();
    devices_toast.toast = Some(Toast { kind: "ok".into(), text: "Ended “writer”".into() });

    let fixture_ctx = PresentContext::fixture();
    let live_ready = PresentContext::live(ready.clone());

    vec![
        // --- Today ---
        Case { name: "today_fixture", screen: "today", state: fixture, ctx: fixture_ctx.clone() },
        Case { name: "today_live_ready", screen: "today", state: live_today.clone(), ctx: live_ready.clone() },
        Case { name: "today_live_error", screen: "today", state: live_today.clone(), ctx: PresentContext::live(offline_connection()) },
        Case { name: "today_live_signed_out", screen: "today", state: signed_out.clone(), ctx: PresentContext::live(signed_out_connection()) },
        Case {
            name: "today_live_busy",
            screen: "today",
            state: live_today.clone(),
            ctx: PresentContext { live: Some(ready.clone()), busy: true, ..Default::default() },
        },
        Case { name: "today_live_toast", screen: "today", state: today_toast, ctx: live_ready.clone() },
        // --- Settings ---
        Case { name: "settings_fixture", screen: "settings", state: fixture_settings.clone(), ctx: fixture_ctx.clone() },
        Case {
            name: "settings_fixture_connect",
            screen: "settings",
            state: fixture_settings.clone(),
            ctx: PresentContext {
                connect: PresentConnectForm {
                    address: "https://factkeep.example".into(),
                    key_present: true,
                    saved_key: true,
                    ..Default::default()
                },
                ..Default::default()
            },
        },
        Case {
            name: "settings_fixture_connect_error",
            screen: "settings",
            state: fixture_settings.clone(),
            ctx: PresentContext {
                connect: PresentConnectForm {
                    address: "http://127.0.0.1:4850".into(),
                    key_present: false,
                    saved_key: false,
                    connecting: false,
                    notice: Some("The server refused that key.".into()),
                    error: Some("The key was not accepted.".into()),
                },
                ..Default::default()
            },
        },
        Case {
            name: "settings_fixture_reset_dialog",
            screen: "settings",
            state: fixture_settings.clone(),
            ctx: PresentContext { dialog: Some(UiDialog::reset_demo()), ..Default::default() },
        },
        Case { name: "settings_live_ready", screen: "settings", state: live_settings.clone(), ctx: live_ready.clone() },
        Case {
            name: "settings_live_error",
            screen: "settings",
            state: live_settings.clone(),
            ctx: PresentContext::live(offline_connection()),
        },
        Case {
            name: "settings_live_signed_out",
            screen: "settings",
            state: so_settings,
            ctx: PresentContext::live(signed_out_connection()),
        },
        Case {
            name: "settings_live_busy",
            screen: "settings",
            state: live_settings.clone(),
            ctx: PresentContext { live: Some(PresentConnection { pending: true, ..ready.clone() }), busy: true, ..Default::default() },
        },
        Case { name: "settings_live_toast", screen: "settings", state: settings_toast, ctx: live_ready.clone() },
        // --- Devices ---
        Case { name: "devices_fixture", screen: "devices", state: fixture_devices, ctx: fixture_ctx },
        Case { name: "devices_live_ready", screen: "devices", state: dev_ready.clone(), ctx: live_ready.clone() },
        Case { name: "devices_live_three", screen: "devices", state: dev_three.clone(), ctx: live_ready.clone() },
        Case {
            name: "devices_live_error",
            screen: "devices",
            state: dev_ready.clone(),
            ctx: PresentContext::live(offline_connection()),
        },
        Case {
            name: "devices_live_signed_out",
            screen: "devices",
            state: so_devices,
            ctx: PresentContext::live(signed_out_connection()),
        },
        Case {
            name: "devices_live_busy",
            screen: "devices",
            state: dev_three.clone(),
            ctx: PresentContext {
                live: Some(PresentConnection { pending: true, ..ready.clone() }),
                busy: true,
                busy_key: Some("w1".into()),
                ..Default::default()
            },
        },
        Case { name: "devices_live_toast", screen: "devices", state: devices_toast, ctx: live_ready.clone() },
        Case {
            name: "devices_end_dialog",
            screen: "devices",
            state: dev_three.clone(),
            ctx: PresentContext { live: Some(ready.clone()), dialog: Some(UiDialog::end_key("writer", "w1")), ..Default::default() },
        },
        Case {
            name: "devices_sign_out_dialog",
            screen: "devices",
            state: dev_ready,
            ctx: PresentContext { live: Some(ready), dialog: Some(UiDialog::sign_out_device()), ..Default::default() },
        },
    ]
}

fn golden_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden")
}

fn render(case: &Case) -> String {
    let tree = Store::from_state(case.state.clone()).ui(case.screen, &case.ctx);
    format!("{}\n", serde_json::to_string_pretty(&tree).expect("tree is JSON"))
}

fn first_difference(expected: &str, actual: &str) -> String {
    let expected_lines: Vec<&str> = expected.lines().collect();
    let actual_lines: Vec<&str> = actual.lines().collect();
    let total = expected_lines.len().max(actual_lines.len());
    let mut out = String::new();
    for at in 0..total {
        let left = expected_lines.get(at).copied().unwrap_or("<missing>");
        let right = actual_lines.get(at).copied().unwrap_or("<missing>");
        if left != right {
            let from = at.saturating_sub(6);
            for line in from..at {
                out.push_str(&format!("  {:>4} | {}\n", line + 1, expected_lines.get(line).copied().unwrap_or("")));
            }
            out.push_str(&format!("  {:>4} | expected: {}\n", at + 1, left));
            out.push_str(&format!("  {:>4} | actual:   {}\n", at + 1, right));
            break;
        }
    }
    if out.is_empty() {
        out.push_str("  (they differ only in trailing whitespace)\n");
    }
    out
}

#[test]
fn headless_goldens_match() {
    let bless = std::env::var("BLESS").as_deref() == Ok("1");
    let dir = golden_dir();
    if bless {
        std::fs::create_dir_all(&dir).expect("create golden dir");
    }
    let all = cases();
    for case in &all {
        let text = render(case);
        let path = dir.join(format!("{}.json", case.name));
        if bless {
            std::fs::write(&path, &text).expect("write golden");
            continue;
        }
        let expected = std::fs::read_to_string(&path).unwrap_or_else(|_| {
            panic!(
                "golden {} is missing; run BLESS=1 cargo test --manifest-path mobile/core/Cargo.toml --test headless_golden",
                case.name
            )
        });
        if expected != text {
            panic!(
                "golden {} changed. If the tree change is intended, regenerate with BLESS=1 cargo test --manifest-path mobile/core/Cargo.toml --test headless_golden\nfirst difference:\n{}",
                case.name,
                first_difference(&expected, &text)
            );
        }
        // Determinism: a fresh state/store/context renders byte-identical JSON.
        assert_eq!(text, render(case), "{} must render deterministically", case.name);
    }
    if !bless {
        let mut names: Vec<String> = all.iter().map(|case| case.name.to_string()).collect();
        names.sort();
        let mut on_disk: Vec<String> = std::fs::read_dir(&dir)
            .expect("golden dir")
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.file_name().to_string_lossy().to_string())
            .filter(|name| name.ends_with(".json"))
            .map(|name| name.trim_end_matches(".json").to_string())
            .collect();
        on_disk.sort();
        assert_eq!(on_disk, names, "every golden on disk has a case and every case has a golden");
    }
}

fn golden_values() -> Vec<(String, Value)> {
    let dir = golden_dir();
    let mut entries: Vec<(String, Value)> = std::fs::read_dir(&dir)
        .unwrap_or_else(|_| panic!("golden dir {} is missing; run BLESS=1", dir.display()))
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "json"))
        .map(|entry| {
            let name = entry.path().file_stem().unwrap().to_string_lossy().to_string();
            let text = std::fs::read_to_string(entry.path()).expect("read golden");
            let value: Value = serde_json::from_str(&text).unwrap_or_else(|error| panic!("{name} is not JSON: {error}"));
            (name, value)
        })
        .collect();
    entries.sort_by(|left, right| left.0.cmp(&right.0));
    assert!(!entries.is_empty(), "bless the goldens first");
    entries
}

/// Walks every object: checks ids, action registry membership and known kinds. Collects
/// every action id seen.
fn check_tree(value: &Value, name: &str, seen: &mut BTreeSet<String>) {
    fn walk(node: &Value, name: &str, seen: &mut BTreeSet<String>, path: &str) {
        match node {
            Value::Object(map) => {
                let kind = map.get("kind").and_then(Value::as_str);
                let is_action = map.contains_key("params");
                // A banner is a tree field (kind info/warn/error + text) whose action is the
                // retry control itself (the action object carries its id); it is not a node.
                let is_banner = kind.is_some_and(|kind| ["info", "warn", "error"].contains(&kind)) && map.contains_key("text");
                let has_action = map.contains_key("action") && !is_banner;
                // A row trailing wrapper is { kind: "button", button: {...} } — its kind is
                // the trailing slot, not a node; the wrapped button is the node.
                let is_node = kind.is_some_and(|kind| NODE_KINDS.contains(&kind)) && !map.contains_key("button");
                if is_node || is_action || has_action {
                    let id = map.get("id").and_then(Value::as_str).unwrap_or("");
                    assert!(!id.is_empty(), "{name}:{path}: node/control/action without an id");
                }
                if is_action {
                    let id = map["id"].as_str().expect("action id");
                    assert!(map["params"].is_object(), "{name}:{path}: action {id} params must be an object");
                    assert!(action_spec(id).is_some(), "{name}:{path}: action {id} is not in ACTION_REGISTRY");
                    assert!(map.get("kind").is_none(), "{name}:{path}: an action object must not also be a node");
                    seen.insert(id.to_string());
                }
                if let Some(kind) = kind {
                    if !NODE_KINDS.contains(&kind) {
                        assert!(
                            ["info", "warn", "error", "ok", "confirm", "destructive", "reason", "composer", "edit", "chevron"].contains(&kind),
                            "{name}:{path}: unknown kind {kind}"
                        );
                    }
                }
                for (key, child) in map {
                    walk(child, name, seen, &format!("{path}.{key}"));
                }
            }
            Value::Array(items) => {
                for (at, child) in items.iter().enumerate() {
                    walk(child, name, seen, &format!("{path}[{at}]"));
                }
            }
            _ => {}
        }
    }
    walk(value, name, seen, "$");
}

fn actions_in(value: &Value) -> Vec<Value> {
    fn walk(node: &Value, out: &mut Vec<Value>) {
        match node {
            Value::Object(map) => {
                if map.contains_key("params") && map.get("id").is_some_and(Value::is_string) {
                    out.push(Value::Object(map.clone()));
                }
                for child in map.values() {
                    walk(child, out);
                }
            }
            Value::Array(items) => {
                for child in items {
                    walk(child, out);
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(value, &mut out);
    out
}

fn fields_in(value: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    fn walk(node: &Value, out: &mut Vec<Value>) {
        match node {
            Value::Object(map) => {
                if map.get("kind").and_then(Value::as_str) == Some("field") {
                    out.push(Value::Object(map.clone()));
                }
                for child in map.values() {
                    walk(child, out);
                }
            }
            Value::Array(items) => {
                for child in items {
                    walk(child, out);
                }
            }
            _ => {}
        }
    }
    walk(value, &mut out);
    out
}

#[test]
fn every_golden_is_a_well_formed_tree_with_ids_on_every_node_and_control() {
    let goldens = golden_values();
    assert_eq!(goldens.len(), 24, "expected 24 goldens");
    let mut seen = BTreeSet::new();
    for (name, value) in &goldens {
        assert_eq!(value["schema"], 1, "{name}: schema");
        assert!(value["screen"].is_string(), "{name}: screen");
        assert!(value["topbar"]["title"].is_string(), "{name}: topbar.title");
        assert!(value["topbar"]["actions"].is_array(), "{name}: topbar.actions");
        assert!(value["body"].is_array(), "{name}: body");
        check_tree(value, name, &mut seen);
        // Dialogs are semantic: kind + presentation, ids and actions on both buttons.
        if let Some(dialog) = value.get("overlay").and_then(|overlay| overlay.get("dialog")) {
            assert!(!dialog["id"].as_str().unwrap_or("").is_empty(), "{name}: dialog id");
            assert!(["confirm", "destructive", "reason", "composer", "edit"].contains(&dialog["kind"].as_str().unwrap()), "{name}: dialog kind");
            assert!(["alert", "sheet"].contains(&dialog["presentation"].as_str().unwrap()), "{name}: dialog presentation");
            for button in ["confirm", "cancel"] {
                assert!(!dialog[button]["id"].as_str().unwrap_or("").is_empty(), "{name}: dialog {button} id");
                assert!(dialog[button]["action"]["id"].is_string(), "{name}: dialog {button} action");
            }
        }
        // Tree-level announce when a toast or dialog is present.
        let has_overlay = value.get("overlay").is_some_and(|overlay| !overlay.is_null());
        if has_overlay {
            assert!(value["a11y"]["announce"].as_str().is_some_and(|text| !text.is_empty()), "{name}: overlay must announce");
        }
    }
    // The three vocabularies all appear in the goldens.
    for id in ["back", "selectDay", "openItem", "openPage", "signOut"] {
        assert!(seen.contains(id), "typed action {id} missing from goldens");
    }
    for id in ["refresh", "openSearch", "openJournal", "openGraph", "openMembers", "openTrust", "openTasks", "openDevices"] {
        assert!(seen.contains(id), "live action {id} missing from goldens");
    }
    for id in ["requestEndKey", "requestSignOut", "requestReset", "fieldChanged", "submitConnect", "confirmDialog", "cancelDialog"] {
        assert!(seen.contains(id), "future UI intent {id} missing from goldens");
    }
}

#[test]
fn every_action_in_every_golden_covers_its_vocabulary_class() {
    let mut typed = BTreeSet::new();
    let mut live = BTreeSet::new();
    let mut intents = BTreeSet::new();
    for (name, value) in &golden_values() {
        for action in actions_in(value) {
            let id = action["id"].as_str().expect("action id").to_string();
            let spec = action_spec(&id).unwrap_or_else(|| panic!("{name}: action {id} is not in ACTION_REGISTRY"));
            let ui_action: UiAction = serde_json::from_value(action.clone()).expect("action deserializes to UiAction");
            match spec.kind {
                ActionKind::TypedEvent => {
                    typed.insert(id.clone());
                    let json = action_event_json(&ui_action).unwrap_or_else(|| panic!("{name}: typed action {id} has no event JSON"));
                    let event: Event = serde_json::from_str(&json)
                        .unwrap_or_else(|error| panic!("{name}: typed action {id} does not deserialize to Event: {error} ({json})"));
                    // Dispatches through the shared Store with the existing semantics.
                    let mut store = Store::from_fixture(FIXTURE).expect("fixture store");
                    let revision = store.dispatch(&event);
                    assert_eq!(revision, 1, "{name}: typed action {id} dispatches once");
                }
                ActionKind::LiveEvent => {
                    live.insert(id.clone());
                    let event = spec.event.unwrap_or_else(|| panic!("{name}: live action {id} has no event name"));
                    assert!(
                        LIVE_SOURCE.contains(&format!("\"{event}\"")),
                        "{name}: live action {id} names {event}, which LiveCore::dispatch_json does not handle"
                    );
                    let json = action_event_json(&ui_action).expect("live event JSON");
                    let parsed: Value = serde_json::from_str(&json).expect("live event JSON parses");
                    assert_eq!(parsed["type"], event, "{name}: live action {id} maps to {event}");
                    // Every param the tree carries is merged into the event JSON as-is.
                    for (key, value) in action["params"].as_object().expect("params object") {
                        assert_eq!(parsed[key], *value, "{name}: live action {id} loses param {key}");
                    }
                }
                ActionKind::UiIntent => {
                    intents.insert(id.clone());
                    assert!(spec.event.is_none(), "{name}: intent {id} must not map to an event");
                    assert!(action_event_json(&ui_action).is_none(), "{name}: intent {id} must not produce event JSON");
                }
            }
        }
    }
    assert!(!typed.is_empty() && !live.is_empty() && !intents.is_empty(), "goldens must cover typed, live and intent actions");
    assert!(typed.contains("back") && typed.contains("openPage") && typed.contains("signOut"));
    assert!(live.contains("refresh") && live.contains("openDevices") && live.contains("openSearch"));
    assert!(intents.contains("submitConnect") && intents.contains("requestEndKey") && intents.contains("fieldChanged"));
}

#[test]
fn the_registry_covers_all_three_vocabularies_and_samples_are_usable() {
    let mut typed = 0;
    let mut live = 0;
    let mut intents = 0;
    for spec in ACTION_REGISTRY {
        let sample = sample_action(spec.id).unwrap_or_else(|| panic!("{} has a sample", spec.id));
        assert_eq!(sample.id, spec.id);
        match spec.kind {
            ActionKind::TypedEvent => {
                typed += 1;
                let json = action_event_json(&sample).unwrap_or_else(|| panic!("{} needs event JSON", spec.id));
                let event: Event = serde_json::from_str(&json).unwrap_or_else(|error| panic!("{} sample is not an Event: {error} ({json})", spec.id));
                let mut store = Store::from_fixture(FIXTURE).expect("fixture store");
                assert_eq!(store.dispatch(&event), 1, "{} sample dispatches through Store", spec.id);
                assert!(store.dispatch_event_json(&json).is_ok(), "{} event JSON dispatches", spec.id);
            }
            ActionKind::LiveEvent => {
                live += 1;
                let event = spec.event.unwrap_or_else(|| panic!("{} needs a live event name", spec.id));
                assert!(
                    LIVE_SOURCE.contains(&format!("\"{event}\"")),
                    "{} maps to live event {event}, not found in mobile/live/src/lib.rs",
                    spec.id
                );
                let json = action_event_json(&sample).expect("live event JSON");
                let value: Value = serde_json::from_str(&json).expect("live event JSON parses");
                assert_eq!(value["type"], event, "{} maps to {event}", spec.id);
            }
            ActionKind::UiIntent => {
                intents += 1;
                assert!(spec.event.is_none(), "{} is an intent without an event", spec.id);
                assert!(action_event_json(&sample).is_none(), "{} has no event JSON", spec.id);
            }
        }
        assert!(action_spec(&sample.id).is_some());
    }
    assert_eq!(typed, 12, "the 12 typed Events");
    assert_eq!(live, 18, "the live string events the presenters can emit");
    assert_eq!(intents, 10, "the future UI intents");
    assert_eq!(typed + live + intents, ACTION_REGISTRY.len());
}

#[test]
fn no_golden_state_or_context_carries_a_key_and_secure_fields_stay_empty() {
    let goldens = golden_values();
    let mut secure_fields_seen = 0;
    for (name, value) in &goldens {
        let text = value.to_string();
        assert!(!text.contains("fk_"), "{name}: key material fk_ in golden");
        assert!(!text.contains(SENTINEL_KEY), "{name}: sentinel key in golden");
        assert!(!text.contains("Bearer"), "{name}: auth header in golden");
        for field in fields_in(value) {
            if field["input"] == "secure" {
                secure_fields_seen += 1;
                assert_eq!(field["value"], "", "{name}: secure field {} carried a value", field["id"]);
                assert!(field["placeholder"].is_string(), "{name}: secure field {} has no placeholder", field["id"]);
                assert!(field.get("action").is_none(), "{name}: secure field {} must have no change action", field["id"]);
                assert_eq!(field["id"], "connectKey", "{name}: only the connect key field is secure today");
            }
        }
        for action in actions_in(value) {
            if action["id"] == "submitConnect" {
                assert!(
                    action["params"].as_object().unwrap().is_empty(),
                    "{name}: submitConnect carries no params (the renderer supplies address + key at commit)"
                );
                assert!(action["params"].get("key").is_none(), "{name}: submitConnect params carry a key");
            }
        }
    }
    assert!(secure_fields_seen >= 1, "the connect form goldens must render the secure key field");

    // State never holds a key (device key ids are not secrets; the auth key never is).
    let mut store = Store::from_fixture(FIXTURE).expect("fixture store");
    store.dispatch_event_json(r#"{"type":"signOut"}"#).unwrap();
    store.dispatch_event_json(r#"{"type":"reset"}"#).unwrap();
    let state_json = store.state_json();
    assert!(!state_json.contains("fk_"), "state must not hold key material");
    assert!(!state_json.contains("Bearer"));

    // A renderer holding the sentinel in its secure buffer is not an input to the core:
    // PresentConnectForm carries booleans only, and its serialization has no key.
    let mut ctx = PresentContext::fixture();
    ctx.connect = PresentConnectForm { address: "https://factkeep.example".into(), key_present: true, saved_key: true, ..Default::default() };
    let ctx_json = serde_json::to_string(&ctx).expect("context JSON");
    assert!(!ctx_json.contains("fk_"), "context must not hold a key: {ctx_json}");
    assert!(ctx_json.contains("\"keyPresent\":true"));
    assert!(!ctx_json.contains("\"key\""), "context uses keyPresent, never a key value");
    let tree = Store::from_state(fixture_state()).ui("settings", &ctx);
    let tree_text = serde_json::to_string(&tree).expect("tree JSON");
    assert!(!tree_text.contains("fk_"));
    assert!(!tree_text.contains(SENTINEL_KEY));

    // The registry's submitConnect sample carries no key either, and the Effect Debug for
    // a connect/persist never prints the sentinel.
    let sample = sample_action("submitConnect").expect("sample");
    assert!(!serde_json::to_string(&sample).unwrap().contains("fk_"));
    for effect in [Effect::connect("https://factkeep.example", SENTINEL_KEY), Effect::persist_session("https://factkeep.example", SENTINEL_KEY)] {
        let debug = format!("{effect:?}");
        assert!(!debug.contains(SENTINEL_KEY), "Effect Debug leaked the sentinel: {debug}");
        assert!(debug.contains("redacted"), "{debug}");
    }
}
