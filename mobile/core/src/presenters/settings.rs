//! Settings presenter: fixture demo + connect form, or the live workspace/session.
//!
//! Order follows the shells: live = Live workspace -> Activity -> Live session; fixture =
//! Demo workspace -> Live server (connect form) -> Activity -> Demo. Host-only sections
//! (Swift Appearance/caveat/footer, Android About and the "Disconnect and use demo" row)
//! are not part of the shared tree; they are reported in CONTRACT.md.
//!
//! The connect form's key field is secure: its value is always empty and only its
//! placeholder describes it. The renderer owns the typed key in its secure buffer and
//! commits it through submitConnect {address, key}; nothing here ever sees a key.

use serde_json::json;

use crate::app::AppState;
use crate::headless::*;

use super::{finish, spoken, status_label, status_tone, tabbar_for, text_node, ICON_INFO, PresentConnection, PresentContext};

/// Builds the Settings tree. Pure: same state + context -> same JSON.
pub fn present_settings(state: &AppState, ctx: &PresentContext) -> UiTree {
    let mut tree = UiTree::new("settings", "Settings", Vec::new());
    if let Some(live) = &ctx.live {
        tree.banner = super::banner_for(live, ctx.busy);
    }
    let mut body: Vec<UiNode> = Vec::new();
    match &ctx.live {
        Some(live) => {
            body.push(live_workspace(state, live));
            body.push(activity(state));
            body.push(live_session(live, ctx));
        }
        None => {
            body.push(fixture_workspace(state));
            body.push(connect_section(ctx));
            body.push(activity(state));
            body.push(demo_section(ctx));
        }
    }
    tree.body = body;
    let tab = if state.tab.is_empty() { "settings" } else { state.tab.as_str() };
    finish(tree, state, ctx, Some(tabbar_for(tab, state.waiting_count)))
}

fn capitalise(raw: &str) -> String {
    let mut chars = raw.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

fn nonempty(value: &Option<String>) -> Option<String> {
    value.as_deref().map(str::trim).filter(|text| !text.is_empty()).map(str::to_string)
}

fn note_row(id: &str, note: &str) -> UiNode {
    UiNode::Row(UiRow {
        id: id.into(),
        row_kind: "info".into(),
        icon: Some(ICON_INFO.into()),
        avatar: None,
        title: note.into(),
        summary: None,
        meta: None,
        chips: Vec::new(),
        trailing: None,
        tone: Some("grey".into()),
        enabled: true,
        action: None,
        a11y: Some(a11y(note, None, None, None, None)),
    })
}

/// A grouped navigation row (icon tile, title, summary, chevron). The a11y label is
/// "title. summary" and disabled rows keep their chevron (as in the shells).
fn settings_row(
    id: &str,
    icon: &str,
    title: &str,
    summary: Option<&str>,
    tone: &str,
    enabled: bool,
    act: Option<UiAction>,
    hint: Option<&str>,
) -> UiNode {
    let label = spoken(&[title, summary.unwrap_or("")]);
    UiNode::Row(UiRow {
        id: id.into(),
        row_kind: "settings".into(),
        icon: Some(icon.into()),
        avatar: None,
        title: title.into(),
        summary: summary.map(str::to_string),
        meta: None,
        chips: Vec::new(),
        trailing: chevron(),
        tone: Some(tone.into()),
        enabled,
        action: act,
        a11y: Some(a11y(&label, hint, if enabled { Some("button") } else { None }, None, if enabled { None } else { Some(true) })),
    })
}

fn live_workspace(state: &AppState, live: &PresentConnection) -> UiNode {
    let workspace = nonempty(&live.workspace).unwrap_or_else(|| state.demo.workspace.clone());
    let user = nonempty(&live.user).unwrap_or_else(|| state.demo.person.clone());
    let server = if live.address.trim().is_empty() { state.demo.server.clone() } else { live.address.trim().to_string() };
    let role = nonempty(&live.role).map(|role| capitalise(&role)).unwrap_or_else(|| "—".into());
    let last_sync = nonempty(&live.last_sync).unwrap_or_else(|| "Not yet".into());
    let rows = vec![
        UiPropertyRow { icon: Some("leaf".into()), label: "Workspace".into(), value: workspace, trailing: None },
        UiPropertyRow { icon: Some("person".into()), label: "User".into(), value: user, trailing: None },
        UiPropertyRow {
            icon: Some("server".into()),
            label: "Server".into(),
            value: server,
            trailing: Some(UiChip {
                id: "settings.workspace.server.chip".into(),
                text: status_label(&live.status),
                tone: Some(status_tone(&live.status).into()),
                icon: None,
            }),
        },
        UiPropertyRow { icon: Some("agents".into()), label: "Role".into(), value: role, trailing: None },
        UiPropertyRow { icon: Some("clock".into()), label: "Last sync".into(), value: last_sync, trailing: None },
    ];
    let note = if state.demo.note.is_empty() { "Live server workspace." } else { state.demo.note.as_str() };
    let body = vec![
        UiNode::PropertyList(UiPropertyList { id: "settings.workspace.list".into(), rows }),
        divider("settings.workspace.divider"),
        note_row("settings.workspace.note", note),
    ];
    section("settings.workspace", "Live workspace", None, vec![card("settings.workspace.card", body)])
}

fn fixture_workspace(state: &AppState) -> UiNode {
    let rows = vec![
        UiPropertyRow { icon: Some("leaf".into()), label: "Workspace".into(), value: state.demo.workspace.clone(), trailing: None },
        UiPropertyRow { icon: Some("person".into()), label: "Person".into(), value: state.demo.person.clone(), trailing: None },
        UiPropertyRow {
            icon: Some("server".into()),
            label: "Server".into(),
            value: state.demo.server.clone(),
            trailing: Some(UiChip { id: "settings.workspace.server.chip".into(), text: "Not connected".into(), tone: Some("grey".into()), icon: None }),
        },
    ];
    let note = if state.demo.note.is_empty() { "Demo fixture." } else { state.demo.note.as_str() };
    let body = vec![
        UiNode::PropertyList(UiPropertyList { id: "settings.workspace.list".into(), rows }),
        divider("settings.workspace.divider"),
        note_row("settings.workspace.note", note),
    ];
    section("settings.workspace", "Demo workspace", None, vec![card("settings.workspace.card", body)])
}

/// Activity stat grid, two columns, row-major: Waiting | Approved, Tasks | Refused,
/// News | Added, Pages. The saved-story note follows when present.
///
/// The Swift live-only line "Approved, Refused and Added count this session on this Mac
/// only." is platform-specific copy and is not in the shared tree (reported).
fn activity(state: &AppState) -> UiNode {
    let stats = &state.stats;
    let items = vec![
        UiStat { label: "Waiting".into(), value: stats.waiting.to_string() },
        UiStat { label: "Approved".into(), value: stats.approved.to_string() },
        UiStat { label: "Tasks".into(), value: stats.tasks.to_string() },
        UiStat { label: "Refused".into(), value: stats.refused.to_string() },
        UiStat { label: "News".into(), value: stats.news.to_string() },
        UiStat { label: "Added".into(), value: stats.added.to_string() },
        UiStat { label: "Pages".into(), value: stats.pages.to_string() },
    ];
    let mut body: Vec<UiNode> = vec![UiNode::StatGrid(UiStatGrid { id: "settings.activity.stats".into(), columns: 2, items })];
    if !state.saved_story.note.is_empty() {
        body.push(divider("settings.activity.divider"));
        body.push(text_node("settings.activity.note", "helper", &state.saved_story.note, Some("soft")));
    }
    section("settings.activity", "Activity", None, vec![card("settings.activity.card", body)])
}

fn live_session(live: &PresentConnection, ctx: &PresentContext) -> UiNode {
    let reloading = ctx.busy || live.pending;
    let reload_enabled = !reloading;
    let open_enabled = !ctx.busy;
    let reload_title = if reloading { "Reloading…" } else { "Reload from server" };
    let rows = vec![
        settings_row(
            "settings.reload",
            "reset",
            reload_title,
            Some("Refresh the workspace from the server."),
            "grey",
            reload_enabled,
            if reload_enabled { Some(action("refresh")) } else { None },
            None,
        ),
        settings_row(
            "settings.devices",
            "lock",
            "Devices & keys",
            Some("This device and the other keys in this space."),
            "grey",
            open_enabled,
            if open_enabled { Some(action("openDevices")) } else { None },
            Some("Opens devices"),
        ),
        settings_row(
            "settings.signOut",
            "signOut",
            "Sign out",
            Some("Forget this key on this device"),
            "grey",
            open_enabled,
            if open_enabled { Some(action("requestSignOut")) } else { None },
            None,
        ),
    ];
    section("settings.liveSession", "Live session", None, vec![card("settings.liveSession.card", with_dividers("settings.liveSession", rows))])
}

fn connect_section(ctx: &PresentContext) -> UiNode {
    let form = &ctx.connect;
    let locked = ctx.busy || form.connecting;
    let intro = text_node(
        "connect.intro",
        "summary",
        "Connect to a Factkeep server. Fixture mode stays the default until you connect; after a successful sign-in the key is kept on this device, encrypted, so the app can sign in again.",
        Some("soft"),
    );
    let mut nodes: Vec<UiNode> = vec![intro];
    if let Some(notice) = form.notice.as_deref().map(str::trim).filter(|text| !text.is_empty()) {
        nodes.push(toned_card("connect.notice", "red", vec![text_node("connect.notice.text", "summary", notice, Some("ink"))]));
    }
    let mut card_body: Vec<UiNode> = vec![
        UiNode::Field(UiField {
            id: "connectAddress".into(),
            input: "text".into(),
            label: "Server address".into(),
            // The last committed/echoed address, keyed by id. The renderer keeps a dirty
            // buffer locally and does not overwrite it with this echo.
            value: Some(form.address.clone()),
            placeholder: Some("Paste the server URL".into()),
            helper: Some("Plain http is allowed only on loopback (127.0.0.1 / localhost) for the lab; every other server must be HTTPS.".into()),
            error: None,
            action: Some(action("fieldChanged").param("field", json!("connectAddress"))),
            enabled: !locked,
        }),
        UiNode::Field(UiField {
            id: "connectKey".into(),
            input: "secure".into(),
            label: "Key".into(),
            // Secure rule: the typed key is never part of the tree. Empty value + placeholder
            // only; the renderer owns the secure buffer and commits via submitConnect.
            value: Some(String::new()),
            placeholder: Some("Paste your person key".into()),
            helper: Some(
                if form.saved_key {
                    "A key for this device is saved."
                } else {
                    "The key is kept on this device, encrypted, only after a successful sign-in."
                }
                .into(),
            ),
            error: None,
            action: None,
            enabled: !locked,
        }),
    ];
    if let Some(error) = form.error.as_deref().map(str::trim).filter(|text| !text.is_empty()) {
        card_body.push(text_node("connect.error", "error", "Couldn’t connect", Some("red")));
        card_body.push(text_node("connect.error.message", "summary", error, Some("soft")));
    }
    let can_connect = !locked && !form.address.trim().is_empty() && form.key_present;
    card_body.push(UiNode::Button(UiButton {
        id: "connect.submit".into(),
        title: if form.connecting { "Connecting…" } else { "Connect" }.into(),
        variant: "primary".into(),
        icon: None,
        enabled: can_connect,
        busy: form.connecting,
        action: action("submitConnect"),
        a11y: None,
    }));
    nodes.push(card("connect.card", card_body));
    section("settings.connect", "Live server", None, nodes)
}

fn demo_section(ctx: &PresentContext) -> UiNode {
    let enabled = !ctx.busy;
    let rows = vec![
        settings_row(
            "settings.reset",
            "reset",
            "Reset demo",
            Some("Go back to how the fixture started"),
            "red",
            enabled,
            if enabled { Some(action("requestReset")) } else { None },
            None,
        ),
        settings_row(
            "settings.signOut",
            "signOut",
            "Sign out",
            Some("Demo mode only."),
            "grey",
            enabled,
            if enabled { Some(action("signOut")) } else { None },
            None,
        ),
    ];
    section("settings.demo", "Demo", None, vec![card("settings.demo.card", with_dividers("settings.demo", rows))])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::AppCore;
    use crate::presenters::PresentConnectForm;

    const FIXTURE: &str = include_str!("../../../mvp/fixture.json");

    fn fixture_state() -> AppState {
        AppCore::new(FIXTURE).expect("fixture").state().clone()
    }

    fn sections(tree: &UiTree) -> Vec<String> {
        let value = serde_json::to_value(tree).unwrap();
        value["body"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|node| node["kind"] == "section")
            .map(|node| node["title"].as_str().unwrap().to_string())
            .collect()
    }

    #[test]
    fn fixture_settings_has_the_connect_form_and_never_carries_a_key() {
        let state = fixture_state();
        let mut ctx = PresentContext::fixture();
        ctx.connect = PresentConnectForm { address: "http://127.0.0.1:4850".into(), key_present: true, saved_key: true, ..Default::default() };
        let tree = present_settings(&state, &ctx);
        assert_eq!(sections(&tree), vec!["Demo workspace", "Live server", "Activity", "Demo"]);
        let value = serde_json::to_value(&tree).unwrap();
        let connect = &value["body"][1];
        assert_eq!(connect["id"], "settings.connect");
        // The address echoes the committed value; the key field is empty + placeholder.
        let text = value.to_string();
        let key_field = text_find_field(&value, "connectKey");
        assert_eq!(key_field["input"], "secure");
        assert_eq!(key_field["value"], "");
        assert_eq!(key_field["placeholder"], "Paste your person key");
        assert!(key_field.get("action").is_none(), "secure field has no change action");
        // The submit button is enabled only with an address and a key in the renderer buffer.
        let submit = find_button(&value, "connect.submit");
        assert_eq!(submit["enabled"], true);
        assert_eq!(submit["action"]["id"], "submitConnect");
        assert!(submit["action"]["params"].as_object().unwrap().is_empty(), "params are only supplied by the renderer at commit");
        assert_eq!(key_field["value"], "", "no key value is ever in the tree");
        let _ = text;
    }

    fn text_find_field<'a>(value: &'a serde_json::Value, id: &str) -> &'a serde_json::Value {
        fn walk<'a>(node: &'a serde_json::Value, id: &str) -> Option<&'a serde_json::Value> {
            match node {
                serde_json::Value::Object(map) => {
                    if map.get("id").and_then(|v| v.as_str()) == Some(id) {
                        return Some(node);
                    }
                    map.values().find_map(|child| walk(child, id))
                }
                serde_json::Value::Array(items) => items.iter().find_map(|child| walk(child, id)),
                _ => None,
            }
        }
        walk(value, id).expect("field in tree")
    }

    fn find_button<'a>(value: &'a serde_json::Value, id: &str) -> &'a serde_json::Value {
        text_find_field(value, id)
    }

    #[test]
    fn live_settings_has_workspace_activity_and_session_and_uses_the_live_rows() {
        let mut state = fixture_state();
        state.tab = "settings".into();
        state.screen = "settings".into();
        let ctx = PresentContext::live(PresentConnection::ready(
            "http://127.0.0.1:4850", "larkmoor", "Ana", "manage", "just now",
        ));
        let tree = present_settings(&state, &ctx);
        assert_eq!(sections(&tree), vec!["Live workspace", "Activity", "Live session"]);
        let value = serde_json::to_value(&tree).unwrap();
        assert_eq!(value["body"][0]["body"][0]["body"][0]["rows"][0]["label"], "Workspace");
        assert_eq!(value["body"][0]["body"][0]["body"][0]["rows"][0]["value"], "larkmoor");
        assert_eq!(value["body"][0]["body"][0]["body"][0]["rows"][2]["trailing"]["text"], "Connected");
        assert_eq!(value["body"][0]["body"][0]["body"][0]["rows"][2]["trailing"]["tone"], "green");
        assert_eq!(value["body"][0]["body"][0]["body"][0]["rows"][3]["value"], "Manage");
        assert_eq!(value["body"][0]["body"][0]["body"][0]["rows"][4]["value"], "just now");
        let session = &value["body"][2]["body"][0]["body"];
        let ids: Vec<String> = session.as_array().unwrap().iter().filter_map(|n| n["id"].as_str().map(str::to_string)).collect();
        assert!(ids.iter().any(|id| id == "settings.reload"));
        assert!(ids.iter().any(|id| id == "settings.devices"));
        assert!(ids.iter().any(|id| id == "settings.signOut"));
        assert!(value.to_string().contains("requestSignOut"));
        assert!(!value.to_string().contains("submitConnect"), "live settings has no connect form");
    }

    #[test]
    fn error_banner_and_busy_disable_live_rows() {
        let mut state = fixture_state();
        state.tab = "settings".into();
        let mut ctx = PresentContext::live(PresentConnection {
            status: "offline".into(),
            address: "http://127.0.0.1:4850".into(),
            error: Some(super::super::PresentError { kind: "network".into(), code: None, message: "The server didn’t answer.".into(), retryable: true }),
            retryable: true,
            ..Default::default()
        });
        ctx.busy = true;
        let tree = present_settings(&state, &ctx);
        let banner = tree.banner.as_ref().unwrap();
        assert_eq!(banner.kind, "warn");
        assert_eq!(banner.text, "The server didn’t answer.");
        assert!(banner.action.is_none());
        let value = serde_json::to_value(&tree).unwrap();
        assert!(value.to_string().contains("Reloading…"));
        assert!(value.to_string().contains("\"enabled\":false"));
        assert_eq!(value["tabbar"]["selected"], "settings");
    }
}
