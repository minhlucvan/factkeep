//! What a mandate accepted and left to a person, in a real browser: in Today, in the list of the pages, and on the page
//! where a person decides.

use serde_json::{Value, json};

use super::frame::{Tab, a_shop, shot};
use super::parts::{READ, has, sized};
use crate::mandates::in_a_month;

fn tea(words: &str) -> Value {
    json!({"_artifact": {"title": "Tea", "body": {"markdown": format!("# Tea\n\n{words}\n")}}})
}

/// Two mandates over what an agent writes below `shop/market`. One page is accepted, and one is left by both.
fn a_market() -> Tab {
    let (tab, address) = a_shop();
    let writer = tab.door.folder().key(&address, "agents/writer", "work").1;
    let give = |name: &str, checks: Value| {
        let key = format!("sys/mandates/{name}");
        let terms = json!({
            "covers": {"scope": "shop/market", "from": ["agents"]},
            "until": in_a_month(), "sample": 100, "check": checks,
        });
        {
            let server = tab.door.server();
            let server = server.as_ref().unwrap();
            server.write(&writer, &key, &json!({"_mandate": terms}), "proposed").is(200);
        }
        tab.post("/v1/team/review", &json!({"key": key, "saw": 1, "act": "approve"}));
    };
    give("new-pages", json!([{"rule": "new-only"}]));
    give("only-new", json!([{"rule": "new-only"}]));
    let push = |key: &str, saw: Value, words: &str| {
        let one = json!({"key": key, "saw": saw, "artifact": tea(words)});
        tab.post_as(&writer, "/v1/team/push", &json!({"artifacts": [one]}));
    };
    push("shop/market/green", Value::Null, "Four euros.");
    push("shop/market/black", Value::Null, "Five euros.");
    push("shop/market/black", json!(1), "Nine euros.");
    tab
}

#[test]
#[ignore = "it needs a browser"]
fn what_a_mandate_did_is_seen_and_is_no_approval() {
    let mut tab = a_market();
    tab.go("/today", "document.querySelector('details.mandate')");
    let heard = tab.browser.heard();
    for wanted in [
        "heading \"Left to you by a mandate\" level=2",
        "heading \"Accepted by mandates\" level=2",
        "heading \"Accepted, to look at if you like\" level=2",
    ] {
        has(&heard, wanted);
    }
    tab.run("document.querySelector('details.mandate summary').click()");
    tab.until("document.querySelector('details.mandate ul a')");

    // The list opens although one of its pages is accepted, and so does the page itself.
    tab.go("/artifacts", "document.querySelectorAll('.rows li').length > 1");
    let words = tab.run("document.body.innerText").as_str().unwrap().to_owned();
    assert!(words.contains("Accepted under a mandate"), "{words}");
    tab.go("/w/shop/market/green", "document.querySelector('.decide .state')");
    let words = tab.run("document.querySelector('.decide').innerText").as_str().unwrap().to_owned();
    assert!(words.contains("Accepted under a mandate, and approved by nobody"), "{words}");
    assert!(words.contains("given by"), "{words}");

    // What was left to a person names both mandates.
    tab.go("/w/shop/market/black", "document.querySelector('.decide .state')");
    let words = tab.run("document.querySelector('.decide').innerText").as_str().unwrap().to_owned();
    for part in ["new-pages", "only-new", "it replaces version 1"] {
        assert!(words.contains(part), "{part} is missing in {words}");
    }
    tab.ends_clean();
}

#[test]
#[ignore = "it needs a browser"]
fn each_word_about_a_mandate_can_be_read() {
    let mut tab = a_market();
    for (width, scheme) in [(1130, "light"), (1130, "dark"), (375, "light"), (375, "dark")] {
        sized(&mut tab.browser, width, 900);
        let wanted = json!({"features": [{"name": "prefers-color-scheme", "value": scheme}]});
        tab.browser.call("Emulation.setEmulatedMedia", &wanted);
        tab.go("/today", "document.querySelector('details.mandate')");
        tab.run("document.querySelector('details.mandate summary').click()");
        tab.until("document.querySelector('details.mandate ul a')");
        for size in ["", "200%"] {
            tab.run(&format!("document.documentElement.style.fontSize = '{size}'"));
            assert_eq!(tab.run(READ)["wrong"], json!([]), "{width} {scheme} {size}");
        }
    }
    tab.ends_clean();
}

/// Pictures to lay beside the approved design. Nothing is judged here.
#[test]
#[ignore = "it writes pictures into the folder in FACTKEEP_PICTURES"]
fn pictures_of_a_mandate() {
    let Ok(folder) = std::env::var("FACTKEEP_PICTURES") else { return };
    let mut tab = a_market();
    for (look, width) in [("wide", 1130), ("phone", 375)] {
        sized(&mut tab.browser, width, 1200);
        shot(
            &mut tab,
            &folder,
            "mandates-today",
            look,
            "/today",
            "document.querySelector('details.mandate')",
            "0",
        );
        let there = "document.querySelector('.decide .state')";
        shot(&mut tab, &folder, "mandates-page", look, "/w/shop/market/black", there, "0");
    }
}
