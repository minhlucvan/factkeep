//! Somebody tries to learn through the doors of the server of a view that is not theirs to see.
//!
//! The server closes no place for anybody yet, so closed pages are attacked in the tests of `factkeep-team`. Here it is a
//! draft that waits, and another space. The words must be those for a view that never was, at each door.

use super::*;

const NEVER: &str = "views/xyz";

/// The seeds again, on top of each of them and with a view that reads all.
fn on_top() -> String {
    FILE.replacen("title = \"What is low\"", "title = \"What is low\"\ntop_of = \"seed\"", 1)
}

/// What this key hears of a view at each door that takes its name. The name itself is taken out.
fn each_door(all: &World, who: &str, view: &str) -> Vec<String> {
    let mut heard = Vec::new();
    let mut add = |door: &str, status: u16, text: &str| {
        heard.push(format!("{door}: {status} {}", text.replace(view, "VIEW").replace(&view[6..], "NAME")));
    };
    for more in [
        json!({}),
        json!({"draft": true}),
        json!({"file": true, "whole": true}),
        json!({"set": {"below": 5}}),
        json!({"set": {"nothing": 5}}),
        json!({"on": "seeds/kale"}),
        json!({"as_of": "2026-01-01T00:00:00Z"}),
        json!({"public_by": "2026-01-01T00:00:00Z"}),
    ] {
        let mut ask = json!({"view": view});
        ask.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        let answer = all.server.post(who, "/v1/ask/view", &ask);
        add(&format!("view {more}"), answer.status, &answer.text());
        let told =
            all.server.tool(who, "query", &json!({"tool": "view.answer", "question": ask.to_string()}));
        add(&format!("query {more}"), 0, &format!("{told:?}"));
    }
    let approve = all.approve(who, view, 1);
    add("approve", approve.status, &approve.text());
    let switch = act(&all.server, who, "view.switch", &json!({"view": view, "on": false}));
    add("switch", switch.status, &switch.text());
    let around =
        format!("view = 1\ntitle = \"Around\"\n\n[[show]]\nlook = \"view\"\nview = \"{}\"\n", &view[6..]);
    let tried = all.try_it(who, &around);
    add("try", 200, &tried.to_string());
    heard
}

fn the_same_at_each_door(all: &World, who: &str) {
    for (there, never) in each_door(all, who, LOW).iter().zip(&each_door(all, who, NEVER)) {
        assert_eq!(there, never);
    }
}

/// A draft waits. Whoever neither asked for it nor may approve hears of it at no door of views.
#[test]
fn a_draft_is_told_at_no_door() {
    let all = World::new();
    all.saved(&all.agent, LOW, None, &on_top());
    let other = all.folder.key("acme", "agents/other", "work").1;
    for who in [&all.kim, &all.guest, &other] {
        the_same_at_each_door(&all, who);
        assert_eq!(all.listed(who), Vec::<Value>::new());
        let page = look(&all.server, who, "page?key=seeds/kale").is(200).json();
        assert_eq!(page["view_on_top"], Value::Null);
        let today = look(&all.server, who, "today");
        assert!(!today.text().contains(LOW), "{}", today.text());
    }
}

/// A new version waits beside an approved one. Others get the answer, the list and the file of the approved one alone.
#[test]
fn a_new_version_is_told_at_no_door() {
    let all = World::with_view();
    let of = |who: &str| {
        let mut shown = all.shown(who, &json!({"file": true, "whole": true}));
        shown["at"] = Value::Null;
        (shown, all.listed(who), all.ask(who, &json!({"draft": true})).text())
    };
    let before = (of(&all.kim), of(&all.guest));
    let saw = all.versions(LOW).as_u64();
    all.saved(&all.agent, LOW, saw, &FILE.replace("What is low", "What nobody saw"));
    assert_eq!((of(&all.kim), of(&all.guest)), before);
}

/// Another space has the same address, or not. Its people hear the same at every door, also those who may say yes there.
#[test]
fn another_space_hears_the_same_at_each_door() {
    let all = World::with_view();
    for (name, role) in [("people/eve", "approve"), ("people/fay", "work"), ("agents/other", "work")] {
        let who = all.folder.key("beta", name, role).1;
        the_same_at_each_door(&all, &who);
    }
}
