//! The graph of a space in a real browser, with real keys and clicks, on a real server.

use serde_json::{Value, json};

use super::frame::Tab;
use super::parts::has;
use super::writing::can_be_read;

const ALL: &str = "document.querySelector('.graph-sum')?.textContent";
const CHOSEN: &str = "document.querySelector('.graph-panel h2')?.textContent";
const PANEL: &str = "document.querySelector('.graph-panel').innerText";

fn write(tab: &Tab, who: &str, key: &str, saw: Option<u64>, value: &Value, rests_on: &Value) {
    let fact = json!({"value": value, "kind": "observed", "status": "proposed", "rests_on": rests_on});
    let write = json!({"writes": [{"key": key, "fact": fact}], "expected": [{"key": key, "version": saw}]});
    tab.post_as(who, "/v1/store/commit", &write);
}

fn page(title: &str, icon: &str, words: &str) -> Value {
    json!({"_artifact": {"title": title, "body": {"markdown": format!("---\nicon: {icon}\n---\n\n{words}\n")}}})
}

/// `plan` rests on a number that Ana approved, `order` rests on `plan`, and an agent wrote another number after that.
/// With the key of that agent.
fn a_garden() -> (Tab, String) {
    let (tab, address) = Tab::in_a_new_space("Garden");
    let writer = tab.door.folder().key(&address, "agents/writer", "work").1;
    let ana = tab.key.clone();
    write(&tab, &writer, "seeds/germination", None, &json!(88), &json!([]));
    let yes = |key: &str| tab.post("/v1/team/review", &json!({"key": key, "saw": 1, "act": "approve"}));
    yes("seeds/germination");
    let on = |key: &str| json!([{"key": key, "version": 1}]);
    let plan = page("Plan", "leaf", "We sow on Tuesday. See [Tools](tools).");
    write(&tab, &ana, "beds/plan", None, &plan, &on("seeds/germination"));
    yes("beds/plan");
    write(&tab, &ana, "beds/order", None, &page("Order", "cart", "Ten bags."), &on("beds/plan"));
    write(&tab, &ana, "beds/tools", None, &page("Tools", "box", "A spade."), &json!([]));
    write(&tab, &ana, "beds/alone", None, &page("Alone", "sun", "Nothing leads here."), &json!([]));
    write(&tab, &writer, "seeds/germination", Some(1), &json!(61), &json!([]));
    (tab, writer)
}

/// Scenario: web-graph: Opening the graph
/// Scenario: web-graph: Looking for one thing
/// Scenario: web-graph: Someone without a mouse or without the picture
/// Scenario: web-graph: The address of the graph
#[test]
#[ignore = "it needs a browser"]
fn a_person_goes_through_the_graph_with_keys_only() {
    let (mut tab, _) = a_garden();
    tab.go("/today", "document.querySelector('#side a[href$=\"/graph\"]')");
    let loaded = "performance.getEntriesByType('resource').some(({ name }) => name.includes('/graph-'))";
    assert_eq!(tab.run(loaded), false, "it comes only when somebody opens it");
    tab.tab_to("Graph");
    tab.browser.press(&["Enter"]);
    // The three handbook pages and Start here are in each new space.
    tab.until(&format!("{ALL}?.startsWith('9 things, 3 lines')"));
    assert_eq!(tab.run(loaded), true);

    tab.browser.press(&["/"]);
    assert_eq!(tab.here(), "Search in the graph");
    tab.browser.write("pla");
    tab.until("document.querySelectorAll('.graph-hits button').length === 1");
    tab.browser.press(&["Enter"]);
    tab.until(&format!("{CHOSEN} === 'Plan' && document.activeElement.matches('.graph-panel')"));
    let heard = tab.browser.heard();
    for wanted in ["button \"Order", "button \"Tools", "link \"Open the page\"", "button \"Trace it\""] {
        has(&heard, wanted);
    }
    tab.tab_to("Trace it");
    tab.browser.press(&["Enter"]);
    tab.until("location.search.includes('look=trace')");
    tab.until(&format!("{ALL} === '2 below it, 1 that follow'"));

    // To the page and back: the same thing, looked at in the same way.
    tab.run("document.querySelector('.graph-acts a').click()");
    tab.until("document.querySelector('h1')?.textContent === 'Plan'");
    tab.run("history.back()");
    tab.until(&format!("{CHOSEN} === 'Plan' && location.search.includes('look=trace')"));
    tab.browser.press(&["Escape"]);
    tab.until("!location.search.includes('look=trace')");
    tab.browser.press(&["Escape"]);
    tab.until("!document.querySelector('.graph-panel')");
    tab.ends_clean();
}

/// Scenario: web-graph: What waits and what is out of date
/// Scenario: web-graph: The graph and Today say the same
/// Scenario: web-graph: A value that nobody is asked about
/// Scenario: web-graph: What a value that waits has done already
/// Scenario: web-graph: Yes to a value
#[test]
#[ignore = "it needs a browser"]
fn a_person_says_yes_to_a_value_in_the_graph() {
    let (mut tab, writer) = a_garden();
    // A page that somebody changes after a yes is asked about, and a value alone is not. Both are told.
    tab.post("/v1/team/review", &json!({"key": "beds/tools", "saw": 1, "act": "approve"}));
    write(&tab, &writer, "beds/tools", Some(1), &page("Tools", "box", "A spade and a rake."), &json!([]));
    tab.go("/today", "document.querySelector('.today h2')?.textContent === '1 thing waits for you'");
    tab.until("document.querySelector('.own-changes')?.textContent === 'This value changed after a yes, and nobody approved the new one: Germination 88 → 61'");
    tab.go("/graph", ALL);
    tab.until("[...document.querySelectorAll('.graph-views button')].some((it) => it.textContent === 'Out of date 2')");
    tab.run("[...document.querySelectorAll('.graph-views button')].find((it) => it.textContent === 'Waits for you 1').click()");
    tab.until(&format!("{CHOSEN} === 'Tools' && {PANEL}.includes('Waits for you')"));
    tab.run("document.querySelector('.graph-panel .closes').click()");
    tab.run("[...document.querySelectorAll('.graph-views button')].find((it) => it.textContent.startsWith('Not approved yet')).click()");
    tab.browser.press(&["/"]);
    tab.browser.write("germination");
    tab.until("document.querySelectorAll('.graph-hits button').length === 1");
    tab.browser.press(&["Enter"]);
    tab.until("[...document.querySelectorAll('.graph-acts button')].some((it) => it.textContent === 'Yes, take 61')");
    let says = tab.run(PANEL).as_str().unwrap().to_owned();
    assert!(!says.contains("Waits for you"), "Today does not ask about it: {says}");
    for wanted in ["Nobody approved this version", "88", "These rest on the version before", "Order", "Plan"]
    {
        assert!(says.contains(wanted), "{wanted} is not in {says}");
    }
    can_be_read(&mut tab);

    tab.run("[...document.querySelectorAll('.graph-acts button')].find((it) => it.textContent === 'Yes, take 61').click()");
    tab.until(&format!("{PANEL}.includes('Approved') && !{PANEL}.includes('Nobody approved')"));
    let held = tab.get("/v1/graph");
    let things = held["things"].as_array().unwrap();
    let value = things.iter().find(|one| one["key"] == "seeds/germination").unwrap();
    assert_eq!((&value["standing"], &value["value"]), (&json!("approved"), &json!("61")));
    tab.until("[...document.querySelectorAll('.graph-views button')].some((it) => it.textContent === 'Waits for you 1')");
    // The yes changed nothing for what rests on it.
    tab.until("[...document.querySelectorAll('.graph-views button')].some((it) => it.textContent === 'Out of date 2')");
    tab.ends_clean();
}

/// Scenario: web-graph: No to a value
#[test]
#[ignore = "it needs a browser"]
fn a_person_says_no_to_a_value_in_the_graph_and_takes_it_back_on_its_page() {
    let (mut tab, _) = a_garden();
    tab.go(
        "/graph?view=none&of=seeds/germination",
        &format!("{CHOSEN} && document.querySelectorAll('.graph-acts button').length === 3"),
    );
    // Whoever chooses a page has the keyboard in its part. The list of pages lies before that, and it can be long.
    tab.run("document.querySelector('.graph-panel').focus()");
    tab.tab_to("No");
    tab.browser.press(&["Enter"]);
    tab.until("document.activeElement.ariaLabel === 'What is wrong?'");
    can_be_read(&mut tab);
    tab.browser.write("The scale was wet");
    // Whoever leaves the box finds the words again.
    tab.browser.press(&["Escape"]);
    tab.until("!document.querySelector('.graph-no') && document.activeElement.matches('.graph-panel')");
    tab.tab_to("No");
    tab.browser.press(&["Enter"]);
    tab.until("document.activeElement.value === 'The scale was wet'");
    tab.browser.press(&["Enter"]);
    tab.until(&format!("!document.querySelector('.graph-no') && {PANEL}.includes('Open the page')"));
    let standing = |tab: &Tab| {
        let held = tab.get("/v1/graph");
        let things = held["things"].as_array().unwrap();
        things.iter().find(|one| one["key"] == "seeds/germination").unwrap()["standing"].clone()
    };
    assert_eq!(standing(&tab), "refused");

    tab.run("document.querySelector('.graph-acts a').click()");
    tab.until("location.pathname.endsWith('/w/seeds/germination')");
    tab.sees("The scale was wet");
    tab.presses("Yes");
    tab.sees("You said yes");
    assert_eq!(standing(&tab), "approved");
    // The side of the older pages leads back to the graph too.
    tab.run(
        "[...document.querySelectorAll('#side a')].find((it) => it.textContent.trim() === 'Graph').click()",
    );
    tab.until("[...document.querySelectorAll('.graph-views button')].some((it) => it.textContent === 'Out of date 2')");
    tab.ends_clean();
}
