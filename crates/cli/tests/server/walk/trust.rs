//! The policies in a real browser: with real keys, on a real server.

use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::frame::Tab;
use super::parts::{has, sized};
use crate::client::WAIT;

const NAMES: &str = "[...document.querySelectorAll('#main tbody th')].map((it) => it.textContent)";

fn page(title: &str, words: &str) -> Value {
    json!({"_artifact": {"title": title, "body": {"markdown": words}}})
}

/// Scenario: trust-page: Someone begins a policy
/// Scenario: trust-page: No mandate yet
#[test]
#[ignore = "it needs a browser"]
fn policies_are_narrowed_sorted_and_begun() {
    let (mut tab, _) = Tab::in_a_new_space("Corner shop");
    let all = [
        (
            "policies/travel",
            page("Travel", "---\nholds_for: sales\nuntil: 2999-06-30\n---\n\nUp to 80 a night."),
            "approve",
        ),
        ("policies/gifts", page("Gifts", "Nothing above 20."), "approve"),
        (
            "policies/buying",
            page("Buying", "---\nholds_for: [sales, stock]\nuntil: 2999-01-31\n---\n\nTwo offers."),
            "approve",
        ),
        ("policies/naps", page("Naps", "Two each day."), "refuse"),
    ];
    for (key, artifact, act) in all {
        tab.post("/v1/team/push", &json!({"artifacts": [{"key": key, "saw": null, "artifact": artifact}]}));
        tab.post("/v1/team/review", &json!({"key": key, "saw": 1, "act": act, "text": "So."}));
    }
    tab.go("/trust", &format!("{NAMES}.length === 3"));
    let heard = tab.browser.heard();
    for wanted in [
        "heading \"Policies and mandates\" level=1",
        "heading \"Our policies\" level=2",
        "link \"1 more page in policies\"",
        "heading \"What agents may do without asking\" level=2",
        "link \"Let something happen without asking\"",
    ] {
        has(&heard, wanted);
    }
    let words = tab.run("document.body.innerText").as_str().unwrap().to_owned();
    assert!(words.contains("Nothing yet. Every change waits for a person."), "{words}");
    // It has one place at the side, below "Company".
    let side = "[...document.querySelectorAll('#side a')].filter((it) => it.textContent === 'Policies and mandates').map((it) => [it.getAttribute('href'), it.getAttribute('aria-current')])";
    assert_eq!(tab.run(side), json!([["/trust", "page"]]));
    let rest = "[...document.querySelectorAll('#main a')].find((it) => it.textContent === '1 more page in policies').getAttribute('href')";
    assert_eq!(tab.run(rest), "/pages/policies");

    tab.run("document.querySelector('#scroll').focus()");
    tab.tab_to("Filter");
    tab.browser.press(&["Enter"]);
    tab.until("document.querySelectorAll('[role=menuitem]').length === 4");
    tab.browser.write("stock");
    tab.browser.press(&["Enter"]);
    tab.until("location.search === '?for=stock' && !document.querySelector('[role=menu]')");
    tab.until(&format!("String({NAMES}) === 'Buying'"));
    has(&tab.browser.heard(), "button \"Only for stock. Take this away\"");
    tab.go("/trust?for=sales&sort=until", &format!("String({NAMES}) === 'Buying,Travel'"));
    tab.go("/trust?sort=until&down=", &format!("String({NAMES}) === 'Travel,Buying,Gifts'"));

    // As narrow as a phone, only the table moves.
    sized(&mut tab.browser, 375, 812);
    tab.until(
        "document.querySelector('#scroll').scrollWidth <= document.querySelector('#scroll').clientWidth",
    );
    sized(&mut tab.browser, 1130, 900);

    tab.go("/trust", &format!("{NAMES}.length === 3"));
    tab.run("document.querySelector('#scroll').focus()");
    tab.tab_to("New policy");
    tab.browser.press(&["Enter"]);
    tab.until("document.activeElement.ariaLabel === 'What is the policy about?'");
    // The address of this name is taken.
    tab.browser.write("Travel");
    tab.browser.key("Enter");
    // The browser loads that page anew, and has no page to ask meanwhile.
    let begun = Instant::now();
    while !tab.browser.address().is_some_and(|now| now.ends_with("/pages/policies/travel-2")) {
        assert!(begun.elapsed() < WAIT / 4, "the new page never came: {:?}", tab.browser.address());
        thread::sleep(Duration::from_millis(30));
    }
    tab.go("/trust", "document.querySelectorAll('#main .news section > ul > li').length === 1");
    let heard = tab.browser.heard();
    has(&heard, "region \"Waits for you\"");
    has(&heard, "list \"Policies that wait for you\"");
    assert_eq!(tab.run(&format!("{NAMES}.length")), 3, "nobody said yes to it");
    tab.ends_clean();
}
