//! Headless UI tree shared by the native renderers (architecture phase 1).
//!
//! A pure, deterministic description of what a screen must show and what each control
//! does. SwiftUI/Compose map these semantic nodes to the design-system kits; they never
//! decide content, order, labels or actions. See `docs/research/mobile/rust-core-architecture.md`
//! §4 and §10 and `mobile/mvp/CONTRACT.md` "Headless UI".
//!
//! Conventions: `schema` is 1; every node/control carries a stable `id` (presenters set
//! semantic ids where one exists and `UiTree::seal` fills deterministic path ids for the
//! rest); optional fields are omitted when absent; node kinds are the renderer's
//! vocabulary and map to `mobile/design/components.json` blocks (tree-level pieces such
//! as top-bar/tab-bar/tool-pills/banner/toast/dialog are fields on `UiTree`). A row's
//! semantic kind is `rowKind` because `kind` is the node discriminator.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

/// Version of the headless UI tree schema. Bump only with a renderer change.
pub const SCHEMA_VERSION: u32 = 1;

/// Palette tones accepted by chip/button/row/text tones (design tokens).
pub const TONES: &[&str] = &["grey", "yellow", "green", "teal", "red", "orange", "blue"];
/// Text tones: the palette ink/soft plus the semantic tones.
pub const TEXT_TONES: &[&str] = &["ink", "soft", "act", "grey", "yellow", "green", "teal", "red", "orange", "blue"];
/// Button variants from the design system.
pub const BUTTON_VARIANTS: &[&str] = &["primary", "secondary", "danger", "quiet", "smallDanger", "link"];
/// Row semantic kinds (rowKind). history/thread are reserved for the next screens.
pub const ROW_KINDS: &[&str] = &["waiting", "task", "news", "info", "settings", "history", "thread", "device", "key"];
/// Field inputs.
pub const FIELD_INPUTS: &[&str] = &["text", "textarea", "search", "secure"];
/// Dialog semantic kinds and presentation hints (see §10: text-entry dialogs are sheets;
/// confirm/destructive dialogs are alerts).
pub const DIALOG_KINDS: &[&str] = &["confirm", "destructive", "reason", "composer", "edit"];
pub const DIALOG_PRESENTATIONS: &[&str] = &["alert", "sheet"];

// ------------------------------------------------------------------------- //
// Actions
// ------------------------------------------------------------------------- //

/// One control intent: an id plus JSON params. `id` is either one of the 12 typed
/// `Event`s, one of the live string events handled by `LiveCore::dispatch_json`, or a
/// clearly named future UI intent (see `ACTION_REGISTRY`).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct UiAction {
    pub id: String,
    /// Action params. Always present (possibly empty) so dispatch/coverage are simple.
    pub params: Map<String, Value>,
}

impl UiAction {
    pub fn new(id: &str) -> Self {
        Self { id: id.to_string(), params: Map::new() }
    }

    pub fn param(mut self, name: &str, value: Value) -> Self {
        self.params.insert(name.to_string(), value);
        self
    }
}

/// Which vocabulary an action id belongs to (§10 decision, action registry).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ActionKind {
    /// One of the 12 typed `Event`s: deserializable and dispatchable through `Store`.
    TypedEvent,
    /// A live string event handled by `LiveCore::dispatch_json` (phase 2 orchestrates it;
    /// the phase 1 Store does not own transport).
    LiveEvent,
    /// A future UI intent with no core handler yet; the shell or phase 2 routes it
    /// (open/confirm a dialog, commit a form, present share, ...).
    UiIntent,
}

/// One row of the action registry: the single home for the action vocabulary.
#[derive(Clone, Copy, Debug)]
pub struct ActionSpec {
    pub id: &'static str,
    pub kind: ActionKind,
    /// The dispatch type string for typed/live events ("tab", "openSearch", ...); None for
    /// UI intents.
    pub event: Option<&'static str>,
    /// Sample params (JSON object text) used by coverage tests and useful to shells.
    pub sample_params: &'static str,
    pub description: &'static str,
}

macro_rules! typed {
    ($id:literal, $sample:literal, $description:literal) => {
        ActionSpec { id: $id, kind: ActionKind::TypedEvent, event: Some($id), sample_params: $sample, description: $description }
    };
}
macro_rules! live {
    ($id:literal, $sample:literal, $description:literal) => {
        ActionSpec { id: $id, kind: ActionKind::LiveEvent, event: Some($id), sample_params: $sample, description: $description }
    };
}
macro_rules! intent {
    ($id:literal, $sample:literal, $description:literal) => {
        ActionSpec { id: $id, kind: ActionKind::UiIntent, event: None, sample_params: $sample, description: $description }
    };
}

/// The single action registry: id -> existing typed Event, live string event, or future UI
/// intent. Navigation/selection actions are typed events; opening/fetching routes, saves
/// and device key actions are live events; dialog/form/platform intents are UI intents.
pub const ACTION_REGISTRY: &[ActionSpec] = &[
    // The 12 typed Events (fixture reducer / shared Event).
    typed!("tab", r#"{"tab":"today"}"#, "Switch tab (today/inbox/capture/settings)."),
    typed!("selectDay", r#"{"index":0}"#, "Select a day in the strip."),
    typed!("openItem", r#"{"id":"chioggia"}"#, "Open a waiting item."),
    typed!("openPage", r#"{"id":"black-krim"}"#, "Open a page by key."),
    typed!("back", r#"{}"#, "Go back one screen."),
    typed!("approve", r#"{"id":"chioggia"}"#, "Approve the open waiting item."),
    typed!("refuse", r#"{"id":"chioggia","reason":"Say where the number comes from."}"#, "Refuse the open waiting item; a reason is the live path."),
    typed!("later", r#"{"id":"chioggia"}"#, "Put a waiting item aside."),
    typed!("savePage", r#"{"title":"A note","body":"One line."}"#, "Save a capture note (fixture and live typed event)."),
    typed!("clearToast", r#"{}"#, "Dismiss the current toast."),
    typed!("reset", r#"{}"#, "Reset/reload: fixture baseline; live reload."),
    typed!("signOut", r#"{}"#, "Sign out (fixture info toast; live clears session)."),
    // Live string events handled by LiveCore::dispatch_json.
    live!("refresh", r#"{}"#, "Reload from the server / retry the last call."),
    live!("pageComment", r#"{"text":"A comment"}"#, "Start a thread on the open page."),
    live!("threadReply", r#"{"thread":"sys/reviews/x/c1","text":"A reply"}"#, "Reply in a thread."),
    live!("threadResolve", r#"{"thread":"sys/reviews/x/c1"}"#, "Resolve a thread."),
    live!("threadReopen", r#"{"thread":"sys/reviews/x/c1"}"#, "Reopen a resolved thread."),
    live!("openSearch", r#"{}"#, "Open the search screen."),
    live!("find", r#"{"query":"chioggia"}"#, "Run a search query."),
    live!("openJournal", r#"{}"#, "Open the journal."),
    live!("openGraph", r#"{}"#, "Open the graph list reading."),
    live!("openMembers", r#"{}"#, "Open members."),
    live!("openTrust", r#"{}"#, "Open trust."),
    live!("openTasks", r#"{}"#, "Open the task board."),
    live!("openTask", r#"{"task":"sys/tasks/2026-12-31-0000/example"}"#, "Open one task from the board."),
    live!("editPage", r#"{}"#, "Open the page editor from an open page."),
    live!("saveEdit", r##"{"title":"A title","body":"# A title\n\nBody."}"##, "Save the editor title + whole Markdown."),
    live!("cancelEdit", r#"{}"#, "Leave the editor for the cached page."),
    live!("openDevices", r#"{}"#, "Open the Devices list from Settings (reload on Devices)."),
    live!("endKey", r#"{"id":"00000000"}"#, "End another key (confirm before dispatch)."),
    // Future UI intents (no core handler yet).
    intent!("requestEndKey", r#"{"id":"00000000","name":"writer"}"#, "Ask once before ending another key; opens the end-key dialog."),
    intent!("requestSignOut", r#"{}"#, "Ask once before signing out on this device; opens the sign-out dialog."),
    intent!("requestReset", r#"{}"#, "Ask once before resetting the demo; opens the reset dialog."),
    intent!("confirmDialog", r#"{"dialog":"endKey","id":"00000000","name":"writer"}"#, "Confirm the open dialog (shell resolves to endKey/signOut/reset)."),
    intent!("cancelDialog", r#"{"dialog":"endKey"}"#, "Cancel the open dialog."),
    intent!("fieldChanged", r#"{"field":"connectAddress","value":"https://factkeep.example"}"#, "Non-secure field edit; the renderer sends its buffer, the tree echoes the last committed value."),
    intent!("submitConnect", r#"{"address":"https://factkeep.example","key":"<renderer secure buffer>"}"#, "Commit the connect form. The renderer supplies address and the secure key buffer at dispatch; the key never appears in the tree/state/goldens."),
    intent!("openShare", r#"{"text":"A shared link"}"#, "Present the native share sheet (platform intent)."),
    intent!("openWebView", r#"{"url":"https://example.test"}"#, "Open the native WebView island (platform intent)."),
    intent!("dismissWebView", r#"{}"#, "Dismiss the WebView island."),
];

/// Looks up one action in the registry.
pub fn action_spec(id: &str) -> Option<&'static ActionSpec> {
    ACTION_REGISTRY.iter().find(|spec| spec.id == id)
}

/// True when every action id in the registry is unique (a unit test guards this).
pub fn registry_is_unique() -> bool {
    let mut seen = std::collections::BTreeSet::new();
    ACTION_REGISTRY.iter().all(|spec| seen.insert(spec.id))
}

/// The existing dispatch JSON for a typed or live event action; None for a future UI
/// intent. The params become top-level fields beside `type`.
pub fn action_event_json(action: &UiAction) -> Option<String> {
    let spec = action_spec(&action.id)?;
    let event = spec.event?;
    let mut map = Map::new();
    map.insert("type".into(), Value::String(event.to_string()));
    for (key, value) in &action.params {
        if key != "type" {
            map.insert(key.clone(), value.clone());
        }
    }
    Some(Value::Object(map).to_string())
}

/// Sample action from a registry spec (used by tests and as documentation).
pub fn sample_action(id: &str) -> Option<UiAction> {
    let spec = action_spec(id)?;
    let params: Value = serde_json::from_str(spec.sample_params).ok()?;
    let mut action = UiAction::new(id);
    if let Value::Object(map) = params {
        action.params = map;
    }
    Some(action)
}

// ------------------------------------------------------------------------- //
// Tree and node model
// ------------------------------------------------------------------------- //

/// What one screen shows. Deterministic JSON; every field is derived from AppState plus
/// the small shell-owned PresentContext (connection, dialog, connect form, busy lock).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiTree {
    pub schema: u32,
    /// Stable screen id: "today", "settings", "devices" (more screens join in phase 2).
    pub screen: String,
    /// Screen title, same as topbar.title.
    pub title: String,
    pub topbar: UiTopbar,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub banner: Option<UiBanner>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<UiTool>,
    pub body: Vec<UiNode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overlay: Option<UiOverlay>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tabbar: Option<UiTabbar>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub a11y: Option<TreeA11y>,
}

impl UiTree {
    pub fn new(screen: &str, title: &str, body: Vec<UiNode>) -> Self {
        Self {
            schema: SCHEMA_VERSION,
            screen: screen.to_string(),
            title: title.to_string(),
            topbar: UiTopbar { title: title.to_string(), back: None, actions: Vec::new() },
            banner: None,
            tools: Vec::new(),
            body,
            overlay: None,
            tabbar: None,
            a11y: None,
        }
    }

    /// Fills a deterministic id on every node/control that does not already carry a
    /// semantic one, then returns the tree. Presenters call this last, so every emitted
    /// node/control has an `id`.
    pub fn seal(mut self) -> Self {
        let screen = self.screen.clone();
        if let Some(back) = self.topbar.back.as_mut() {
            if back.id.is_empty() { back.id = format!("{screen}.topbar.back"); }
        }
        for (at, action) in self.topbar.actions.iter_mut().enumerate() {
            if action.id.is_empty() { action.id = format!("{screen}.topbar.action[{at}]"); }
        }
        for (at, tool) in self.tools.iter_mut().enumerate() {
            if tool.id.is_empty() { tool.id = format!("{screen}.tool[{at}]"); }
        }
        for (at, node) in self.body.iter_mut().enumerate() {
            let path = format!("{screen}.body[{at}]");
            node.seal(&path);
        }
        if let Some(overlay) = self.overlay.as_mut() {
            if let Some(dialog) = overlay.dialog.as_mut() {
                dialog.seal(&format!("{screen}.dialog"));
            }
        }
        self
    }
}

/// Top bar: title, optional back control, optional actions. Today/Settings have no back;
/// Devices is pushed from Settings and carries a back button.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiTopbar {
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub back: Option<UiIconButton>,
    pub actions: Vec<UiIconButton>,
}

/// Connection banner for a live state: ready has none; loading is info; failures are warn
/// (retryable) or error; signedOut is error with no retry. `text` is the server message or
/// the canonical fallback; `action` is Retry (refresh).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiBanner {
    pub kind: String,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<UiAction>,
}

/// A Today tool pill (live-ready only): Search, Journal, Graph, Members, Trust.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiTool {
    pub id: String,
    pub label: String,
    pub icon: String,
    pub enabled: bool,
    pub action: UiAction,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiOverlay {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub toast: Option<UiToast>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dialog: Option<UiDialog>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiToast {
    pub kind: String,
    pub text: String,
}

/// A dialog overlay. Dialogs are shell-owned context today; phase 3 moves them into state.
/// `kind` is semantic (confirm/destructive/reason/composer/edit) and `presentation` is the
/// native hint: alert for confirm/destructive, sheet for text-entry dialogs.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiDialog {
    pub id: String,
    pub kind: String,
    pub presentation: String,
    pub title: String,
    pub message: String,
    pub confirm: UiDialogButton,
    pub cancel: UiDialogButton,
}

impl UiDialog {
    fn seal(&mut self, path: &str) {
        if self.id.is_empty() { self.id = path.to_string(); }
        if self.confirm.id.is_empty() { self.confirm.id = format!("{}.confirm", self.id); }
        if self.cancel.id.is_empty() { self.cancel.id = format!("{}.cancel", self.id); }
    }

    /// Confirm ending another key. The server ends the key; it stays listed, inactive.
    /// Never offered for this device's own key (the server refuses ending it).
    pub fn end_key(name: &str, key_id: &str) -> Self {
        Self {
            id: "endKey".into(),
            kind: "destructive".into(),
            presentation: "alert".into(),
            title: format!("End “{name}”'s key?"),
            message: "That key will stop working.".into(),
            confirm: UiDialogButton {
                id: "endKey.confirm".into(),
                label: "End key".into(),
                icon: Some("x".into()),
                tone: "danger".into(),
                action: UiAction::new("confirmDialog").param("dialog", json!("endKey")).param("id", json!(key_id)).param("name", json!(name)),
            },
            cancel: UiDialogButton {
                id: "endKey.cancel".into(),
                label: "Cancel".into(),
                icon: None,
                tone: "quiet".into(),
                action: UiAction::new("cancelDialog").param("dialog", json!("endKey")),
            },
        }
    }

    /// Confirm signing out on this device. Local only: the server does not end the key
    /// you are signed in with; it stays valid until ended from another manage key.
    pub fn sign_out_device() -> Self {
        Self {
            id: "signOut".into(),
            kind: "confirm".into(),
            presentation: "alert".into(),
            title: "Sign out on this device?".into(),
            message: "This device forgets its key and returns to the demo. The key stays valid on the server.".into(),
            confirm: UiDialogButton {
                id: "signOut.confirm".into(),
                label: "Sign out".into(),
                icon: Some("signOut".into()),
                tone: "danger".into(),
                action: UiAction::new("confirmDialog").param("dialog", json!("signOut")),
            },
            cancel: UiDialogButton {
                id: "signOut.cancel".into(),
                label: "Cancel".into(),
                icon: None,
                tone: "quiet".into(),
                action: UiAction::new("cancelDialog").param("dialog", json!("signOut")),
            },
        }
    }

    /// Confirm resetting the demo fixture.
    pub fn reset_demo() -> Self {
        Self {
            id: "reset".into(),
            kind: "destructive".into(),
            presentation: "alert".into(),
            title: "Reset the demo?".into(),
            message: "Approvals, refusals, saved notes and the selected day go back to how the fixture started.".into(),
            confirm: UiDialogButton {
                id: "reset.confirm".into(),
                label: "Reset demo".into(),
                icon: Some("reset".into()),
                tone: "danger".into(),
                action: UiAction::new("confirmDialog").param("dialog", json!("reset")),
            },
            cancel: UiDialogButton {
                id: "reset.cancel".into(),
                label: "Cancel".into(),
                icon: None,
                tone: "quiet".into(),
                action: UiAction::new("cancelDialog").param("dialog", json!("reset")),
            },
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiDialogButton {
    #[serde(default)]
    pub id: String,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    pub tone: String,
    pub action: UiAction,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiTabbar {
    /// Selected tab id: today / inbox / capture / settings.
    pub selected: String,
    /// Inbox badge (waiting count), omitted when zero.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub badge: Option<u64>,
}

/// Tree-level accessibility: an announcement for the current toast/dialog.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TreeA11y {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub announce: Option<String>,
}

/// Per-node accessibility semantics (label/hint/value/role/selected/disabled).
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiA11y {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disabled: Option<bool>,
}

// ------------------------------------------------------------------------- //
// Nodes
// ------------------------------------------------------------------------- //

/// One semantic node. `kind` is the node discriminator and maps to a design-system
/// block: section/card/heading/text/row/chip/button/iconButton/field/propertyList/
/// statGrid/dayStrip/emptyState/keyPill/divider.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum UiNode {
    Section(UiSection),
    Card(UiCard),
    Heading(UiHeading),
    Text(UiText),
    Row(UiRow),
    Chip(UiChip),
    Button(UiButton),
    IconButton(UiIconButton),
    Field(UiField),
    PropertyList(UiPropertyList),
    StatGrid(UiStatGrid),
    DayStrip(UiDayStrip),
    EmptyState(UiEmptyState),
    KeyPill(UiKeyPill),
    Divider(UiDivider),
}

impl UiNode {
    fn seal(&mut self, path: &str) {
        match self {
            UiNode::Section(node) => {
                seal_id(&mut node.id, path);
                let base = node.id.clone();
                for (at, child) in node.body.iter_mut().enumerate() {
                    child.seal(&format!("{base}.body[{at}]"));
                }
            }
            UiNode::Card(node) => {
                seal_id(&mut node.id, path);
                let base = node.id.clone();
                for (at, child) in node.body.iter_mut().enumerate() {
                    child.seal(&format!("{base}.body[{at}]"));
                }
            }
            UiNode::Heading(node) => seal_id(&mut node.id, path),
            UiNode::Text(node) => seal_id(&mut node.id, path),
            UiNode::Row(node) => {
                seal_id(&mut node.id, path);
                let base = node.id.clone();
                for (at, chip) in node.chips.iter_mut().enumerate() {
                    seal_id(&mut chip.id, &format!("{base}.chips[{at}]"));
                }
                if let Some(trailing) = node.trailing.as_mut() {
                    if let Some(button) = trailing.button.as_mut() {
                        seal_id(&mut button.id, &format!("{base}.trailing.button"));
                    }
                }
            }
            UiNode::Chip(node) => seal_id(&mut node.id, path),
            UiNode::Button(node) => seal_id(&mut node.id, path),
            UiNode::IconButton(node) => seal_id(&mut node.id, path),
            UiNode::Field(node) => seal_id(&mut node.id, path),
            UiNode::PropertyList(node) => seal_id(&mut node.id, path),
            UiNode::StatGrid(node) => seal_id(&mut node.id, path),
            UiNode::DayStrip(node) => {
                seal_id(&mut node.id, path);
                let base = node.id.clone();
                for (at, day) in node.days.iter_mut().enumerate() {
                    if day.id.is_empty() { day.id = format!("{base}.day[{at}]"); }
                }
            }
            UiNode::EmptyState(node) => {
                seal_id(&mut node.id, path);
                let base = node.id.clone();
                if let Some(button) = node.action.as_mut() {
                    seal_id(&mut button.id, &format!("{base}.action"));
                }
            }
            UiNode::KeyPill(node) => seal_id(&mut node.id, path),
            UiNode::Divider(node) => seal_id(&mut node.id, path),
        }
    }
}

fn seal_id(id: &mut String, fallback: &str) {
    if id.is_empty() { *id = fallback.to_string(); }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiSection {
    #[serde(default)]
    pub id: String,
    pub title: String,
    /// Trailing count chip (e.g. "Waiting for you" 5); omitted when none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<UiAction>,
    pub body: Vec<UiNode>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiCard {
    #[serde(default)]
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tone: Option<String>,
    pub body: Vec<UiNode>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiHeading {
    #[serde(default)]
    pub id: String,
    /// greeting | title | section | ...
    pub role: String,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiText {
    #[serde(default)]
    pub id: String,
    /// date | body | summary | helper | meta | caption | footnote | error | notice | ...
    pub role: String,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tone: Option<String>,
}

/// One list row. `rowKind` is the semantic row kind; `tone` is the leading tile tint;
/// `enabled = false` marks an inactive row (e.g. an ended key, shown soft and with no
/// action). `trailing` is a chevron or a trailing button (e.g. End).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiRow {
    #[serde(default)]
    pub id: String,
    pub row_kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chips: Vec<UiChip>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trailing: Option<UiTrailing>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tone: Option<String>,
    pub enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<UiAction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub a11y: Option<UiA11y>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiTrailing {
    /// "chevron" or "button".
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub button: Option<UiButton>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiChip {
    #[serde(default)]
    pub id: String,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tone: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiButton {
    #[serde(default)]
    pub id: String,
    pub title: String,
    /// primary | secondary | danger | quiet | smallDanger | link
    pub variant: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    pub enabled: bool,
    pub busy: bool,
    pub action: UiAction,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub a11y: Option<UiA11y>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiIconButton {
    #[serde(default)]
    pub id: String,
    pub icon: String,
    pub label: String,
    pub enabled: bool,
    pub action: UiAction,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub a11y: Option<UiA11y>,
}

/// A form field. `input` is text/textarea/search/secure. A secure field never carries a
/// typed value: its `value` is empty and only its placeholder describes it; the renderer
/// owns the secure buffer and commits through `submitConnect`. Non-secure field values
/// are the last committed/echoed value, keyed by `id`; a renderer does not overwrite a
/// dirty buffer. `action` is the commit/change intent for non-secure fields (and absent
/// for secure ones here).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiField {
    #[serde(default)]
    pub id: String,
    pub input: String,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub helper: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<UiAction>,
    pub enabled: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiPropertyList {
    #[serde(default)]
    pub id: String,
    pub rows: Vec<UiPropertyRow>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiPropertyRow {
    pub icon: Option<String>,
    pub label: String,
    pub value: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trailing: Option<UiChip>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiStatGrid {
    #[serde(default)]
    pub id: String,
    pub columns: u8,
    pub items: Vec<UiStat>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiStat {
    pub label: String,
    pub value: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiDayStrip {
    #[serde(default)]
    pub id: String,
    /// Accessibility label for the strip ("Days").
    pub label: String,
    pub days: Vec<UiDay>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiDay {
    #[serde(default)]
    pub id: String,
    pub index: usize,
    pub weekday: String,
    pub day: String,
    /// Spoken label (e.g. "Thursday 31 December").
    pub label: String,
    pub selected: bool,
    pub action: UiAction,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub a11y: Option<UiA11y>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiEmptyState {
    #[serde(default)]
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub action: Option<UiButton>,
}

/// Monospaced key pill: visible text "Key <id>" plus the raw id (a device-key id is not a
/// secret; the auth key never appears in a tree).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiKeyPill {
    #[serde(default)]
    pub id: String,
    pub text: String,
    pub value: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tone: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UiDivider {
    #[serde(default)]
    pub id: String,
}

// ------------------------------------------------------------------------- //
// Small constructors used by presenters
// ------------------------------------------------------------------------- //

/// `UiAction::new(id)` shorthand.
pub fn action(id: &str) -> UiAction {
    UiAction::new(id)
}

/// Section with a card body.
pub fn section(id: &str, title: &str, count: Option<u64>, body: Vec<UiNode>) -> UiNode {
    UiNode::Section(UiSection { id: id.to_string(), title: title.to_string(), count, action: None, body })
}

/// Card with body.
pub fn card(id: &str, body: Vec<UiNode>) -> UiNode {
    UiNode::Card(UiCard { id: id.to_string(), tone: None, body })
}

/// Card with a tone (e.g. "red" for a notice/error).
pub fn toned_card(id: &str, tone: &str, body: Vec<UiNode>) -> UiNode {
    UiNode::Card(UiCard { id: id.to_string(), tone: Some(tone.to_string()), body })
}

pub fn text(id: &str, role: &str, body: &str, tone: Option<&str>) -> UiNode {
    UiNode::Text(UiText { id: id.to_string(), role: role.to_string(), text: body.to_string(), tone: tone.map(str::to_string) })
}

pub fn divider(id: &str) -> UiNode {
    UiNode::Divider(UiDivider { id: id.to_string() })
}

/// Interleaves hairline dividers between nodes.
pub fn with_dividers(prefix: &str, nodes: Vec<UiNode>) -> Vec<UiNode> {
    let mut out = Vec::new();
    for (at, node) in nodes.into_iter().enumerate() {
        if at > 0 {
            out.push(divider(&format!("{prefix}.divider[{at}]")));
        }
        out.push(node);
    }
    out
}

/// A chevron trailing for an actionable row.
pub fn chevron() -> Option<UiTrailing> {
    Some(UiTrailing { kind: "chevron".into(), button: None })
}

/// A trailing button (e.g. End) for a row.
pub fn trailing_button(button: UiButton) -> Option<UiTrailing> {
    Some(UiTrailing { kind: "button".into(), button: Some(button) })
}

/// Accessibility helper.
pub fn a11y(label: &str, hint: Option<&str>, role: Option<&str>, selected: Option<bool>, disabled: Option<bool>) -> UiA11y {
    UiA11y { label: Some(label.to_string()), hint: hint.map(str::to_string), value: None, role: role.map(str::to_string), selected, disabled }
}

/// The design-system icon tile tone for a row/icon: agents teal, check green, x red, else grey.
pub fn icon_tone(icon: &str) -> &'static str {
    match icon {
        "agents" => "teal",
        "check" => "green",
        "x" => "red",
        _ => "grey",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_ids_are_unique_and_classified() {
        assert!(registry_is_unique());
        for spec in ACTION_REGISTRY {
            assert!(!spec.id.is_empty());
            assert!(serde_json::from_str::<Value>(spec.sample_params).is_ok(), "sample params for {} must be JSON", spec.id);
            match spec.kind {
                ActionKind::TypedEvent | ActionKind::LiveEvent => assert!(spec.event.is_some(), "{} needs an event", spec.id),
                ActionKind::UiIntent => assert!(spec.event.is_none(), "{} is not an event", spec.id),
            }
        }
        // A UI intent has no dispatch JSON; event actions do.
        assert!(action_event_json(&UiAction::new("requestSignOut")).is_none());
        assert_eq!(action_event_json(&UiAction::new("back")).as_deref(), Some(r#"{"type":"back"}"#));
        assert_eq!(
            action_event_json(&UiAction::new("selectDay").param("index", json!(2))).as_deref(),
            Some(r#"{"index":2,"type":"selectDay"}"#)
        );
    }

    #[test]
    fn every_sample_params_action_is_registered_and_a_known_class() {
        for spec in ACTION_REGISTRY {
            let action = sample_action(spec.id).expect("sample action");
            assert_eq!(action.id, spec.id);
            assert!(action_spec(&action.id).is_some());
        }
    }

    #[test]
    fn dialogs_are_semantic_and_confirm_with_dialog_intents() {
        let end = UiDialog::end_key("writer", "be0ec804");
        assert_eq!(end.kind, "destructive");
        assert_eq!(end.presentation, "alert");
        assert_eq!(end.title, "End “writer”'s key?");
        assert_eq!(end.message, "That key will stop working.");
        assert_eq!(end.confirm.label, "End key");
        assert_eq!(end.confirm.action.id, "confirmDialog");
        assert_eq!(end.confirm.action.params["dialog"], "endKey");
        assert_eq!(end.confirm.action.params["id"], "be0ec804");
        assert_eq!(end.cancel.action.id, "cancelDialog");
        let sign_out = UiDialog::sign_out_device();
        assert_eq!(sign_out.kind, "confirm");
        assert_eq!(sign_out.presentation, "alert");
        assert_eq!(sign_out.title, "Sign out on this device?");
        assert_eq!(sign_out.confirm.action.id, "confirmDialog");
        let reset = UiDialog::reset_demo();
        assert_eq!(reset.kind, "destructive");
        assert_eq!(reset.title, "Reset the demo?");
        assert_eq!(reset.confirm.label, "Reset demo");
    }

    #[test]
    fn seal_gives_every_node_an_id_and_keeps_semantic_ones() {
        let tree = UiTree::new(
            "today",
            "Today",
            vec![section("today.waiting", "Waiting for you", Some(1), vec![card("", vec![
                UiNode::Row(UiRow {
                    id: "row.item.chioggia".into(),
                    row_kind: "waiting".into(),
                    icon: Some("document".into()),
                    avatar: None,
                    title: "T".into(),
                    summary: None,
                    meta: None,
                    chips: vec![UiChip { id: String::new(), text: "Waits".into(), tone: Some("yellow".into()), icon: None }],
                    trailing: chevron(),
                    tone: Some("grey".into()),
                    enabled: true,
                    action: Some(action("openItem").param("id", json!("chioggia"))),
                    a11y: None,
                }),
            ])])],
        )
        .seal();
        let value = serde_json::to_value(&tree).unwrap();
        let section = &value["body"][0];
        assert_eq!(section["id"], "today.waiting");
        let card = &section["body"][0];
        assert_eq!(card["id"], "today.waiting.body[0]");
        let row = &card["body"][0];
        assert_eq!(row["id"], "row.item.chioggia");
        assert_eq!(row["rowKind"], "waiting");
        assert_eq!(card["body"][0]["chips"][0]["id"], "row.item.chioggia.chips[0]");
    }

    #[test]
    fn helper_constructors_are_deterministic() {
        let a = divider("d");
        let b = divider("d");
        assert_eq!(a, b);
        assert_eq!(icon_tone("agents"), "teal");
        assert_eq!(icon_tone("check"), "green");
        assert_eq!(icon_tone("x"), "red");
        assert_eq!(icon_tone("document"), "grey");
    }
}
