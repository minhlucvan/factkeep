//! Devices presenter: the live Settings sub-screen listing device keys.
//!
//! Follows the shells' Devices layout: a quiet "N keys" caption, a This device card (teal
//! lock tile, name, This device chip, role, monospaced Key pill + made meta, the helper
//! sentence, and the quiet Sign out on this device row), then Other keys (N): one card per
//! key with a small danger End while active, or an Ended chip and no action when ended.
//! The server refuses ending the key you are signed in with, so This device only offers a
//! local sign-out; ending another key is how a device's key is revoked.

use serde_json::json;

use crate::app::{AppState, DeviceKey};
use crate::headless::*;

use super::{finish, tabbar_for, text_node, PresentContext};

/// Builds the Devices tree. Pure: same state + context -> same JSON.
pub fn present_devices(state: &AppState, ctx: &PresentContext) -> UiTree {
    let mut tree = UiTree::new("devices", "Devices", Vec::new());
    tree.topbar = UiTopbar {
        title: "Devices".into(),
        back: Some(UiIconButton {
            id: "devices.back".into(),
            icon: "back".into(),
            label: "Back".into(),
            enabled: true,
            action: action("back"),
            a11y: Some(a11y("Back", Some("Returns to Settings"), Some("button"), None, None)),
        }),
        actions: Vec::new(),
    };
    if let Some(live) = &ctx.live {
        tree.banner = super::banner_for(live, ctx.busy);
    }

    let mut body: Vec<UiNode> = Vec::new();
    match &state.devices {
        Some(devices) => {
            body.push(text_node("devices.count", "caption", &count_text(devices.keys.len()), Some("soft")));
            body.push(this_device(devices, ctx));
            body.push(other_keys(devices, ctx));
        }
        None => {
            body.push(card(
                "devices.empty",
                vec![UiNode::EmptyState(UiEmptyState {
                    id: "devices.emptyState".into(),
                    icon: Some("lock".into()),
                    title: "No devices here.".into(),
                    message: Some("Go back to Settings and choose Devices & keys.".into()),
                    action: Some(UiButton {
                        id: "devices.empty.back".into(),
                        title: "Go back".into(),
                        variant: "primary".into(),
                        icon: Some("back".into()),
                        enabled: true,
                        busy: false,
                        action: action("back"),
                        a11y: Some(a11y("Go back", Some("Returns to Settings"), Some("button"), None, None)),
                    }),
                })],
            ));
        }
    }
    tree.body = body;
    let tab = if state.tab.is_empty() { "settings" } else { state.tab.as_str() };
    finish(tree, state, ctx, Some(tabbar_for(tab, state.waiting_count)))
}

fn count_text(count: usize) -> String {
    match count {
        0 => "No keys".into(),
        1 => "1 key".into(),
        other => format!("{other} keys"),
    }
}

/// "made … / ends … / ended …" joined with a middle dot; empty parts drop.
pub fn device_meta(key: &DeviceKey) -> String {
    let mut parts: Vec<String> = Vec::new();
    if !key.made.is_empty() {
        parts.push(format!("made {}", key.made));
    }
    if !key.ends.is_empty() {
        parts.push(format!("ends {}", key.ends));
    }
    if !key.ended.is_empty() {
        parts.push(format!("ended {}", key.ended));
    }
    parts.join(" · ")
}

/// Spoken row label: name, role, this device, key id, made/ends/ended, not active.
pub fn device_row_label(key: &DeviceKey) -> String {
    let mut parts: Vec<String> = vec![key.name.clone()];
    if !key.role.is_empty() {
        parts.push(key.role.clone());
    }
    if key.you {
        parts.push("this device".into());
    }
    if !key.id.is_empty() {
        parts.push(format!("key {}", key.id));
    }
    if !key.made.is_empty() {
        parts.push(format!("made {}", key.made));
    }
    if !key.ends.is_empty() {
        parts.push(format!("ends {}", key.ends));
    }
    if !key.ended.is_empty() {
        parts.push(format!("ended {}", key.ended));
    }
    if !key.active && key.ended.is_empty() {
        parts.push("not active".into());
    }
    parts.join(", ") + "."
}

fn key_pill(key: &DeviceKey) -> UiNode {
    UiNode::KeyPill(UiKeyPill {
        id: format!("key.pill.{}", key.id),
        text: format!("Key {}", key.id),
        value: key.id.clone(),
        tone: Some("grey".into()),
    })
}

fn meta_node(key: &DeviceKey) -> Option<UiNode> {
    let meta = device_meta(key);
    if meta.is_empty() {
        return None;
    }
    Some(text_node(&format!("key.meta.{}", key.id), "meta", &meta, Some("soft")))
}

const SIGN_OUT_HELPER: &str =
    "Signing out forgets this key on this device. The server does not end the key you are signed in with — end it from another key that may manage.";

fn sign_out_row(busy: bool) -> UiNode {
    let enabled = !busy;
    UiNode::Row(UiRow {
        id: "devices.signOut".into(),
        row_kind: "settings".into(),
        icon: Some("signOut".into()),
        avatar: None,
        title: "Sign out on this device".into(),
        summary: None,
        meta: None,
        chips: Vec::new(),
        trailing: chevron(),
        tone: Some("grey".into()),
        enabled,
        action: if enabled { Some(action("requestSignOut")) } else { None },
        a11y: Some(a11y(
            "Sign out on this device",
            Some("Asks once, then signs out and forgets this key on this device"),
            if enabled { Some("button") } else { None },
            None,
            if enabled { None } else { Some(true) },
        )),
    })
}

fn this_device(devices: &crate::app::Devices, ctx: &PresentContext) -> UiNode {
    let me = devices.keys.iter().find(|key| key.you);
    let mut body: Vec<UiNode> = Vec::new();
    match me {
        Some(me) => {
            body.push(UiNode::Row(UiRow {
                id: format!("row.device.{}", me.id),
                row_kind: "device".into(),
                icon: Some("lock".into()),
                avatar: None,
                title: me.name.clone(),
                summary: if me.role.is_empty() { None } else { Some(me.role.clone()) },
                meta: None,
                chips: vec![UiChip { id: "devices.this.chip".into(), text: "This device".into(), tone: Some("teal".into()), icon: None }],
                trailing: None,
                tone: Some("teal".into()),
                enabled: true,
                action: None,
                a11y: Some(a11y(&device_row_label(me), None, None, None, None)),
            }));
            body.push(key_pill(me));
            if let Some(meta) = meta_node(me) {
                body.push(meta);
            }
        }
        None => {
            body.push(text_node("devices.this.missing", "body", "This device's key isn't listed.", Some("soft")));
        }
    }
    body.push(text_node("devices.this.helper", "helper", SIGN_OUT_HELPER, Some("soft")));
    body.push(divider("devices.this.divider"));
    body.push(sign_out_row(ctx.busy));
    section("devices.this", "This device", None, vec![card("devices.this.card", body)])
}

fn other_keys(devices: &crate::app::Devices, ctx: &PresentContext) -> UiNode {
    let others: Vec<&DeviceKey> = devices.keys.iter().filter(|key| !key.you).collect();
    let title = format!("Other keys ({})", others.len());
    if others.is_empty() {
        return section(
            "devices.others",
            &title,
            None,
            vec![card(
                "devices.others.empty",
                vec![UiNode::EmptyState(UiEmptyState {
                    id: "devices.others.emptyState".into(),
                    icon: None,
                    title: "No other keys.".into(),
                    message: None,
                    action: None,
                })],
            )],
        );
    }
    let cards: Vec<UiNode> = others.iter().map(|key| other_key_card(key, ctx)).collect();
    section("devices.others", &title, None, cards)
}

fn other_key_card(key: &DeviceKey, ctx: &PresentContext) -> UiNode {
    let ending = ctx.busy_key.as_deref() == Some(key.id.as_str());
    let end_enabled = !ctx.busy && !ending;
    let chips: Vec<UiChip> = if !key.active && !key.ended.is_empty() {
        vec![UiChip { id: format!("key.ended.{}", key.id), text: "Ended".into(), tone: Some("grey".into()), icon: None }]
    } else {
        Vec::new()
    };
    let trailing = if key.active {
        trailing_button(UiButton {
            id: format!("key.end.{}", key.id),
            title: if ending { "Ending…" } else { "End" }.into(),
            variant: "smallDanger".into(),
            icon: None,
            enabled: end_enabled,
            busy: ending,
            action: action("requestEndKey").param("id", json!(key.id)).param("name", json!(key.name)),
            a11y: Some(a11y(
                &format!("End {}'s key", key.name),
                Some("Ends that key; it will stop working"),
                Some("button"),
                None,
                if end_enabled { None } else { Some(true) },
            )),
        })
    } else {
        None
    };
    let mut body: Vec<UiNode> = Vec::new();
    body.push(UiNode::Row(UiRow {
        id: format!("row.key.{}", key.id),
        row_kind: "key".into(),
        icon: Some("key".into()),
        avatar: None,
        title: key.name.clone(),
        summary: if key.role.is_empty() { None } else { Some(key.role.clone()) },
        meta: None,
        chips,
        trailing,
        tone: Some("grey".into()),
        // An ended key row is soft/inactive (no action on the row itself; End lives on the
        // trailing button while the key is active).
        enabled: key.active,
        action: None,
        a11y: Some(a11y(&device_row_label(key), None, None, None, if key.active { None } else { Some(true) })),
    }));
    body.push(key_pill(key));
    if let Some(meta) = meta_node(key) {
        body.push(meta);
    }
    card(&format!("devices.key.{}", key.id), body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{AppCore, DeviceKey, Devices};

    const FIXTURE: &str = include_str!("../../../mvp/fixture.json");

    fn fixture_state() -> AppState {
        AppCore::new(FIXTURE).expect("fixture").state().clone()
    }

    fn key(id: &str, name: &str, role: &str, you: bool, active: bool, ended: &str) -> DeviceKey {
        DeviceKey {
            id: id.into(),
            name: name.into(),
            role: role.into(),
            kind: "hand".into(),
            made: "just now".into(),
            ends: String::new(),
            ended: ended.into(),
            you,
            active,
        }
    }

    fn devices_state() -> AppState {
        let mut state = fixture_state();
        state.tab = "settings".into();
        state.screen = "devices".into();
        state.devices = Some(Devices {
            keys: vec![
                key("me1", "Ana", "manage", true, true, ""),
                key("w1", "writer", "work", false, true, ""),
                key("old", "writer", "work", false, false, "just now"),
            ],
            yours: "me1".into(),
            complete: true,
        });
        state
    }

    #[test]
    fn fixture_devices_without_a_list_shows_the_empty_state() {
        let mut state = fixture_state();
        state.tab = "settings".into();
        state.screen = "devices".into();
        let tree = present_devices(&state, &PresentContext::fixture());
        assert_eq!(tree.screen, "devices");
        assert_eq!(tree.topbar.title, "Devices");
        assert_eq!(tree.topbar.back.as_ref().unwrap().action.id, "back");
        let value = serde_json::to_value(&tree).unwrap();
        assert_eq!(value["body"][0]["body"][0]["title"], "No devices here.");
        assert_eq!(value["body"][0]["body"][0]["message"], "Go back to Settings and choose Devices & keys.");
        assert_eq!(value["body"][0]["body"][0]["action"]["title"], "Go back");
        assert_eq!(value["tabbar"]["selected"], "settings");
    }

    #[test]
    fn devices_tree_uses_the_shell_copy_and_semantic_ids() {
        let state = devices_state();
        let ctx = PresentContext::live(super::super::PresentConnection::ready(
            "http://127.0.0.1:4850", "larkmoor", "Ana", "manage", "just now",
        ));
        let tree = present_devices(&state, &ctx);
        let value = serde_json::to_value(&tree).unwrap();
        assert_eq!(value["body"][0]["text"], "3 keys");
        assert_eq!(value["body"][1]["title"], "This device");
        assert_eq!(value["body"][1]["body"][0]["body"][0]["title"], "Ana");
        assert_eq!(value["body"][1]["body"][0]["body"][0]["chips"][0]["text"], "This device");
        assert_eq!(value["body"][1]["body"][0]["body"][1]["text"], "Key me1");
        assert_eq!(value["body"][1]["body"][0]["body"][2]["text"], "made just now");
        assert_eq!(value["body"][1]["body"][0]["body"][2]["text"], "made just now");
        assert_eq!(value["body"][1]["body"][0]["body"][3]["text"], super::SIGN_OUT_HELPER);
        assert_eq!(value["body"][1]["body"][0]["body"][5]["id"], "devices.signOut");
        assert_eq!(value["body"][2]["title"], "Other keys (2)");
        // Active key: End trailing button; ended key: Ended chip and no button.
        let active = &value["body"][2]["body"][0];
        assert_eq!(active["body"][0]["trailing"]["kind"], "button");
        assert_eq!(active["body"][0]["trailing"]["button"]["title"], "End");
        assert_eq!(active["body"][0]["trailing"]["button"]["action"]["id"], "requestEndKey");
        assert!(active["body"][0].get("chips").is_none());
        let ended = &value["body"][2]["body"][1];
        assert_eq!(ended["body"][0]["chips"][0]["text"], "Ended");
        assert!(ended["body"][0].get("trailing").is_none());
        assert_eq!(ended["body"][0]["enabled"], false);
        assert_eq!(ended["body"][2]["text"], "made just now · ended just now");
    }

    #[test]
    fn busy_key_shows_ending_and_no_other_keys_empty_state() {
        let mut state = devices_state();
        state.devices.as_mut().unwrap().keys.truncate(2);
        let mut ctx = PresentContext::fixture();
        ctx.busy_key = Some("w1".into());
        let tree = present_devices(&state, &ctx);
        let value = serde_json::to_value(&tree).unwrap();
        let active = &value["body"][2]["body"][0];
        assert_eq!(active["body"][0]["trailing"]["button"]["title"], "Ending…");
        assert_eq!(active["body"][0]["trailing"]["button"]["busy"], true);
        assert_eq!(active["body"][0]["trailing"]["button"]["enabled"], false);
        // Only this device's key left: Other keys (0) with the empty state.
        state.devices.as_mut().unwrap().keys.truncate(1);
        let tree = present_devices(&state, &PresentContext::fixture());
        let value = serde_json::to_value(&tree).unwrap();
        assert_eq!(value["body"][2]["title"], "Other keys (0)");
        assert_eq!(value["body"][2]["body"][0]["body"][0]["title"], "No other keys.");
    }

    #[test]
    fn only_this_device_key_is_one_key() {
        let mut state = devices_state();
        state.devices.as_mut().unwrap().keys.truncate(1);
        let tree = present_devices(&state, &PresentContext::fixture());
        let value = serde_json::to_value(&tree).unwrap();
        assert_eq!(value["body"][0]["text"], "1 key");
        assert!(value["body"][1]["body"][0]["body"].to_string().contains("This device's key isn't listed.") == false);
        // Without the you flag the card falls back to the missing-key copy.
        state.devices.as_mut().unwrap().keys[0].you = false;
        let tree = present_devices(&state, &PresentContext::fixture());
        let value = serde_json::to_value(&tree).unwrap();
        assert!(value.to_string().contains("This device's key isn't listed."));
    }
}
