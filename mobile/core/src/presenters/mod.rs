//! Pure presenters: the shared state plus transient shell context -> a headless UiTree.
//!
//! Presenters own all screen composition, copy, derived counts and control actions; the
//! native renderers only draw the tree (architecture phase 1). They never read the clock,
//! the network or the platform.
//!
//! What comes from where:
//! - State-derived: everything read from AppState (greeting, days, rows, counts, devices,
//!   toast).
//! - Context overlay (shell-owned today): the live connection snapshot, the open dialog,
//!   the connect form draft, and the busy flag. Dialogs and the connect draft belong in
//!   core state from phase 3; the connection belongs to the live half and will be folded
//!   into the store when orchestration moves. Until then Store::ui takes them as
//!   PresentContext and the shells pass what they already hold.
//!
//! The connect key never appears here: PresentConnectForm carries only the last committed
//! address and booleans; the renderer owns the secure text buffer and sends it only in
//! the commit action submitConnect {address, key}.

use serde::{Deserialize, Serialize};

use crate::app::AppState;
use crate::headless::*;

pub mod devices;
pub mod settings;
pub mod today;

pub use devices::present_devices;
pub use settings::present_settings;
pub use today::present_today;

/// The failure the live transport last saw (mirrors the live connection error).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresentError {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub retryable: bool,
}

/// The live half of the state as the presenters need it. Filled from
/// LiveCore::connection() by the shell today; phase 3 moves it into Store.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresentConnection {
    /// loading | ready | signedOut | offline | forbidden | invalid | version | busy |
    /// network | notFound | server (the live connection status vocabulary).
    pub status: String,
    #[serde(default)]
    pub address: String,
    #[serde(default)]
    pub user: Option<String>,
    #[serde(default)]
    pub workspace: Option<String>,
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default)]
    pub last_sync: Option<String>,
    #[serde(default)]
    pub error: Option<PresentError>,
    #[serde(default)]
    pub pending: bool,
    #[serde(default)]
    pub retryable: bool,
}

impl Default for PresentConnection {
    fn default() -> Self {
        Self {
            status: "loading".into(),
            address: String::new(),
            user: None,
            workspace: None,
            role: None,
            last_sync: None,
            error: None,
            pending: false,
            retryable: false,
        }
    }
}

impl PresentConnection {
    /// A ready live connection with the given address and workspace facts.
    pub fn ready(address: &str, workspace: &str, user: &str, role: &str, last_sync: &str) -> Self {
        Self {
            status: "ready".into(),
            address: address.into(),
            user: Some(user.into()),
            workspace: Some(workspace.into()),
            role: Some(role.into()),
            last_sync: Some(last_sync.into()),
            error: None,
            pending: false,
            retryable: false,
        }
    }

    /// A non-ready live connection with an optional server error and retryability.
    pub fn failed(status: &str, error: Option<PresentError>, retryable: bool) -> Self {
        Self { status: status.into(), error, retryable, ..Self::default() }
    }
}

/// The connect form as the tree may see it: last committed address + booleans only.
/// The secure key buffer lives in the renderer; it is never part of this struct, the
/// state or a tree. key_present only enables the submit button.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresentConnectForm {
    /// Last committed/echoed server address (empty before a sign-in attempt).
    #[serde(default)]
    pub address: String,
    /// True when the renderer's secure buffer holds a non-empty key.
    #[serde(default)]
    pub key_present: bool,
    /// True when a key for this device is already saved in SecureStore.
    #[serde(default)]
    pub saved_key: bool,
    /// True while a connection attempt is in flight.
    #[serde(default)]
    pub connecting: bool,
    /// A form-level notice from the last attempt (shown in a card above the fields).
    #[serde(default)]
    pub notice: Option<String>,
    /// The last connect failure (shown under the fields).
    #[serde(default)]
    pub error: Option<String>,
}

/// Transient shell-owned context around the shared state. See the module docs: dialogs,
/// the connect draft, busy and the connection snapshot move into state/orchestration in
/// later phases; phase 1 passes them in so presenters stay pure and goldens stay fixed.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresentContext {
    /// Some in live mode; None for the fixture demo (fixture mode has no banner).
    #[serde(default)]
    pub live: Option<PresentConnection>,
    /// The open confirm dialog, if any (end key, sign out on this device, reset demo).
    #[serde(default)]
    pub dialog: Option<UiDialog>,
    /// The connect form draft on fixture Settings.
    #[serde(default)]
    pub connect: PresentConnectForm,
    /// True while the shell has a request in flight (disables rows/buttons uniformly).
    #[serde(default)]
    pub busy: bool,
    /// The key id whose End request is in flight (shows End -> Ending… on that card).
    #[serde(default)]
    pub busy_key: Option<String>,
}

impl PresentContext {
    /// Fixture context: no live half, no dialog, empty connect form.
    pub fn fixture() -> Self {
        Self::default()
    }

    /// Live context with the given connection snapshot.
    pub fn live(connection: PresentConnection) -> Self {
        Self { live: Some(connection), ..Self::default() }
    }

    /// True when the live half is present and ready (Today tools and live Settings rows).
    pub fn live_ready(&self) -> bool {
        self.live.as_ref().is_some_and(|live| live.status == "ready")
    }
}

/// True when the live half is present and ready.
pub fn live_ready(ctx: &PresentContext) -> bool {
    ctx.live_ready()
}

// ------------------------------------------------------------------------- //
// Shared copy and status mapping
// ------------------------------------------------------------------------- //

/// Label for a live connection status (the chip on the Server row and the banner line).
/// Canonical: the Swift table; Android differs for network ("Offline") and lacks
/// "Server busy"; both are reported in CONTRACT.md and not silently changed.
pub fn status_label(status: &str) -> String {
    match status {
        "loading" => "Connecting".into(),
        "ready" => "Connected".into(),
        "signedOut" => "Signed out".into(),
        "offline" => "Offline".into(),
        "forbidden" => "Not allowed".into(),
        "invalid" => "Refused by the server".into(),
        "version" => "Version mismatch".into(),
        "busy" => "Server busy".into(),
        "network" => "Network problem".into(),
        "notFound" => "Not found".into(),
        "server" => "Server problem".into(),
        "" => "Unknown".into(),
        other => {
            let mut chars = other.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => "Unknown".into(),
            }
        }
    }
}

/// Chip tone for a live connection status (Android's LiveStatusChip mapping, which uses
/// the design tokens; the server row's tag reads this).
pub fn status_tone(status: &str) -> &'static str {
    match status {
        "ready" => "green",
        "offline" | "network" => "orange",
        "signedOut" | "forbidden" | "invalid" | "version" => "red",
        _ => "grey",
    }
}

/// The offline/error sentence used when the server's message is absent. Canonical: the
/// shared Swift/Android fallback table.
pub fn error_fallback(status: &str) -> &'static str {
    match status {
        "loading" => "The workspace is still loading.",
        "busy" => "It is busy right now. Try again in a moment.",
        "forbidden" => "This key is not allowed to read this workspace.",
        "version" => "Update the app or the server so both use the same version.",
        "notFound" => "Check the server address and the workspace name.",
        "invalid" => "The server did not accept this request.",
        "server" => "The server stopped while answering. Try again.",
        "signedOut" => "This key isn’t accepted. Go back to the demo, or connect again with a valid key.",
        _ => "Check the address, and whether the server is running, then try again.",
    }
}

/// The connection banner: none when ready; an error for signed out; info while loading;
/// warn when the failure is retryable and error otherwise. text is the server's message
/// when there is one, else the fallback. The retry action (id refresh) is present only
/// when a retry can help and the shell is not already busy/pending — the renderer draws a
/// secondary Retry button for it (label Retry / Retrying… by state).
pub fn banner_for(connection: &PresentConnection, busy: bool) -> Option<UiBanner> {
    let status = connection.status.as_str();
    if status == "ready" {
        return None;
    }
    let message = connection
        .error
        .as_ref()
        .map(|error| error.message.trim().to_string())
        .filter(|text| !text.is_empty())
        .unwrap_or_else(|| error_fallback(status).to_string());
    let kind = if status == "loading" {
        "info"
    } else if status == "signedOut" {
        "error"
    } else if connection.retryable {
        "warn"
    } else {
        "error"
    };
    let retry = status != "loading"
        && status != "signedOut"
        && connection.retryable
        && !connection.pending
        && !busy;
    Some(UiBanner {
        kind: kind.into(),
        text: message,
        action: if retry { Some(action("refresh")) } else { None },
    })
}

/// The overlay for a tree: the state toast plus the context dialog.
pub fn overlay_for(state: &AppState, ctx: &PresentContext) -> Option<UiOverlay> {
    let toast = state.toast.as_ref().map(|toast| UiToast { kind: toast.kind.clone(), text: toast.text.clone() });
    let dialog = ctx.dialog.clone();
    if toast.is_none() && dialog.is_none() {
        return None;
    }
    Some(UiOverlay { toast, dialog })
}

/// Tree-level accessibility: announce the current toast text, else the open dialog title.
pub fn a11y_for(state: &AppState, ctx: &PresentContext) -> Option<TreeA11y> {
    let announce = state
        .toast
        .as_ref()
        .map(|toast| toast.text.clone())
        .or_else(|| ctx.dialog.as_ref().map(|dialog| dialog.title.clone()))
        .filter(|text| !text.is_empty());
    announce.map(|announce| TreeA11y { announce: Some(announce) })
}

/// The persistent tab bar: the selected tab and the Inbox badge (waiting count, omitted
/// when zero). Every screen carries it (the shells keep the tab bar on review, page,
/// search, settings sub-screens and devices).
pub fn tabbar_for(selected: &str, waiting_count: usize) -> UiTabbar {
    UiTabbar {
        selected: selected.to_string(),
        badge: if waiting_count > 0 { Some(waiting_count as u64) } else { None },
    }
}

/// The greeting heading's decorative sun tile icon name.
pub const ICON_SUN: &str = "sun";

/// The info icon used for notes/footnotes.
pub const ICON_INFO: &str = "info";

/// Applies the shared overlay, a11y and tab bar to a tree and seals ids.
pub fn finish(mut tree: UiTree, state: &AppState, ctx: &PresentContext, tabbar: Option<UiTabbar>) -> UiTree {
    tree.overlay = overlay_for(state, ctx);
    tree.a11y = a11y_for(state, ctx);
    tree.tabbar = tabbar;
    tree.seal()
}

/// A text node helper for the shared role names.
pub fn text_node(id: &str, role: &str, body: &str, tone: Option<&str>) -> UiNode {
    UiNode::Text(UiText { id: id.into(), role: role.into(), text: body.into(), tone: tone.map(str::to_string) })
}

/// A heading node helper.
pub fn heading_node(id: &str, role: &str, body: &str, icon: Option<&str>) -> UiNode {
    UiNode::Heading(UiHeading { id: id.into(), role: role.into(), text: body.into(), icon: icon.map(str::to_string) })
}

/// Strips a trailing period so composed a11y sentences read naturally.
fn sentence(text: &str) -> &str {
    text.trim().trim_end_matches('.')
}

/// "Title. Summary. Meta." style a11y label for a row, skipping empty parts.
pub fn spoken(parts: &[&str]) -> String {
    let mut out = String::new();
    for part in parts {
        let cleaned = sentence(part);
        if cleaned.is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(cleaned);
        out.push('.');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_labels_and_tones_match_the_shared_table() {
        assert_eq!(status_label("ready"), "Connected");
        assert_eq!(status_label("signedOut"), "Signed out");
        assert_eq!(status_label("network"), "Network problem");
        assert_eq!(status_label("server"), "Server problem");
        assert_eq!(status_label(""), "Unknown");
        assert_eq!(status_label("mystery"), "Mystery");
        assert_eq!(status_tone("ready"), "green");
        assert_eq!(status_tone("network"), "orange");
        assert_eq!(status_tone("signedOut"), "red");
        assert_eq!(status_tone("busy"), "grey");
    }

    #[test]
    fn banner_is_absent_when_ready_and_retry_follows_retryable_and_busy() {
        let ready = PresentConnection::ready("http://127.0.0.1:4850", "larkmoor", "Ana", "manage", "just now");
        assert!(banner_for(&ready, false).is_none());

        let mut connection = PresentConnection { status: "offline".into(), retryable: true, ..Default::default() };
        let banner = banner_for(&connection, false).unwrap();
        assert_eq!(banner.kind, "warn");
        assert!(banner.action.is_some());
        assert_eq!(banner.action.as_ref().unwrap().id, "refresh");

        connection.pending = true;
        assert!(banner_for(&connection, false).unwrap().action.is_none());
        connection.pending = false;
        assert!(banner_for(&connection, true).unwrap().action.is_none());

        let error = PresentConnection {
            status: "invalid".into(),
            retryable: false,
            error: Some(PresentError { kind: "http".into(), code: Some("invalid".into()), message: "The key was refused.".into(), retryable: false }),
            ..Default::default()
        };
        let banner = banner_for(&error, false).unwrap();
        assert_eq!(banner.kind, "error");
        assert_eq!(banner.text, "The key was refused.");
        assert!(banner.action.is_none());

        let signed_out = PresentConnection { status: "signedOut".into(), ..Default::default() };
        let banner = banner_for(&signed_out, false).unwrap();
        assert_eq!(banner.kind, "error");
        assert!(banner.text.contains("isn’t accepted"));
        assert!(banner.action.is_none());
    }

    #[test]
    fn spoken_composes_sentences_without_double_periods() {
        assert_eq!(spoken(&["Open page.", "Your day", ""]), "Open page. Your day.");
        assert_eq!(spoken(&["Only", ""]), "Only.");
    }
}
