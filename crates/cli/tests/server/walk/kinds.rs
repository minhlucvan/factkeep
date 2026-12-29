//! Kinds of pages in a real browser, on a real server: the map, what a kind has and does, and a value it does not take.

use serde_json::{Value, json};

use super::frame::Tab;
use super::reading::document;
use super::writing::can_be_read;

const WORDS: &str = "document.querySelector('#news p')?.innerText ?? ''";
/// The box of the value that is written now.
const BOX: &str = "document.querySelector('#main input[aria-label=\"Germination\"]')";

/// Seeds with a germination from 0 to 100, who grows them, and a rule that nobody approved.
fn a_garden() -> (Tab, String) {
    let (tab, address) = Tab::in_a_new_space("Garden");
    let beside = |place: &str, collection: &Value| json!({"key": format!("{place}/collection.views"), "artifact": {"_artifact": {"title": "Views", "body": {"json": collection}}}});
    let has = json!({"format": 2, "properties": [
        {"id": "g", "name": "Germination", "field": "germination", "type": "number", "min": 0, "max": 100},
        {"id": "b", "name": "Grower", "field": "grower", "type": "page", "to": {"key": "types/grower"}},
        {"id": "k", "name": "Keeper", "field": "keeper", "type": "who"},
    ]});
    let pages = json!([
        document("types/seed", "Seed", "What we grow.\n"),
        beside("types/seed", &has),
        document("types/grower", "Grower", "Who grows it.\n"),
        beside("seeds", &json!({"format": 2, "gives": {"type": {"key": "types/seed"}}})),
        beside("growers", &json!({"format": 2, "gives": {"type": {"key": "types/grower"}}})),
        document("growers/hill", "Hillfoot Farm", "On the hill.\n"),
        document("growers/mill", "Mill End", "At the river.\n"),
        document("seeds/krim", "Black Krim", "---\ngermination: 94\n---\n\nA dark tomato.\n"),
    ]);
    tab.post("/v1/team/push", &json!({"artifacts": pages}));
    (tab, address)
}

/// Finds a button by its words or its name.
fn button(words: &str) -> String {
    format!(
        "[...document.querySelectorAll('button')].find((it) => it.checkVisibility() && (it.textContent.trim() === '{words}' || it.ariaLabel === '{words}'))"
    )
}

#[track_caller]
fn presses(tab: &mut Tab, words: &str) {
    let find = button(words);
    tab.until(&format!("{find} && !{find}.disabled"));
    tab.run(&format!("{find}.click()"));
}

/// Scenario: page-kinds: A supplier lists its varieties
/// Scenario: web-kinds: What is allowed stands beside each property
/// Scenario: web-kinds: A new kind in the app
#[test]
#[ignore = "it needs a browser"]
fn a_person_goes_from_the_map_into_a_kind_and_makes_one() {
    let (mut tab, _) = a_garden();
    tab.go("/kinds", "document.querySelector('article[aria-label=\"Seed\"] a[aria-label=\"Seed\"], article[aria-label=\"Seed\"] a')");
    assert_eq!(tab.run("document.querySelectorAll('.km article[aria-label=\"Grower\"]').length"), 1);
    can_be_read(&mut tab);
    tab.run("document.querySelector('article[aria-label=\"Seed\"] a').click()");
    tab.until("document.querySelector('[aria-label=\"The kind Seed\"]')");
    let limits = "document.querySelector('[aria-label=\"What Germination may be: 0 to 100\"]')";
    let leads = "document.querySelector('[aria-label=\"What Grower may be: leads to Grower\"]')";
    tab.until(&format!("{limits} && {leads}"));
    can_be_read(&mut tab);

    tab.go("/kinds", &button("New kind"));
    presses(&mut tab, "New kind");
    tab.until("location.pathname.includes('types/') && document.querySelector('.kind')");
    assert_eq!(tab.run("window.broken"), json!([]));
}

/// Scenario: web-kinds: A new page in a table
#[test]
#[ignore = "it needs a browser"]
fn a_new_page_in_a_table_is_of_its_kind_and_gets_what_is_typed_at_once() {
    let (mut tab, _) = a_garden();
    tab.go("/pages/seeds", &button("New"));
    presses(&mut tab, "New");
    tab.browser.write("Open day");
    tab.until(
        "document.activeElement.matches('#beside textarea') && document.activeElement.value === 'Open day'",
    );
    // The list has it while the page is still open beside it.
    tab.until(
        "[...document.querySelectorAll('.coll tbody th a')].some((it) => it.innerText.trim() === 'Open day')",
    );
    tab.until("document.querySelector('#beside').innerText.includes('Seed')");
    presses(&mut tab, "Close");
    tab.until("!document.querySelector('#beside') && document.activeElement.innerText === 'New'");
    presses(&mut tab, "+ New");
    tab.until("document.activeElement.matches('#beside textarea') && document.activeElement.value === ''");
    assert_eq!(tab.run("window.broken"), json!([]));
}

/// Scenario: web-kinds: Text in a new page beside its table
#[test]
#[ignore = "it needs a browser"]
fn what_one_types_after_the_title_beside_a_table_is_the_text() {
    let (mut tab, _) = a_garden();
    // The first page writes without a pause, before the editor is there. The second one waits for each step.
    for (title, waits) in [("Open day", false), ("Seed fair", true)] {
        tab.go("/pages/seeds", &button("New"));
        presses(&mut tab, "New");
        if waits {
            tab.until("document.activeElement.matches('#beside textarea')");
        }
        tab.browser.write(title);
        tab.browser.press(&["Enter"]);
        if waits {
            tab.until("document.activeElement.matches('#beside [contenteditable=true]')");
        }
        tab.browser.write("Bring the long table");
        tab.browser.press(&["Enter"]);
        tab.browser.write("and two chairs.");
        let text = "[...document.querySelectorAll('#beside #doc p')].map((it) => it.innerText.trim()).filter(Boolean).join('|')";
        tab.until(&format!("{text} === 'Bring the long table|and two chairs.'"));
        assert_eq!(tab.run("document.querySelector('#beside textarea').value"), title);
        // No space pressed a button on the way.
        assert_eq!(tab.run(&format!("!!{}", button("Show 3 empty ones"))), true);
        presses(&mut tab, "Close");
        tab.until("!document.querySelector('#beside')");
        // It is stored, and whoever opens the row goes on writing there.
        let row = format!(
            "[...document.querySelectorAll('.coll tbody th a')].find((it) => it.innerText.trim() === '{title}')"
        );
        tab.until(&row);
        tab.run(&format!("{row}.click()"));
        tab.until(&format!("document.querySelector('#beside [contenteditable=true]') && {text} === 'Bring the long table|and two chairs.'"));
    }
    assert_eq!(tab.run("window.broken"), json!([]));
}

/// Scenario: web-kinds: A page is picked and not typed
/// Scenario: web-kinds: Several people
#[test]
#[ignore = "it needs a browser"]
fn a_page_and_a_person_are_picked_by_their_names() {
    let (mut tab, _) = a_garden();
    let held =
        |name: &str| format!("document.querySelector('button[aria-label^=\"{name} of Black Krim: \"]')");
    let list =
        "[...document.querySelectorAll('[role=dialog] button')].map((it) => it.innerText.trim()).join('|')";
    let opens = |tab: &mut Tab, name: &str| {
        tab.until(&held(name));
        tab.run(&format!("{}.click()", held(name)));
        tab.until("document.activeElement.matches('[role=dialog] input')");
    };
    // In the table, by what one types. Only the pages of its kind are there.
    // A property that is empty on every page is not in the table until somebody asks for it.
    tab.go("/pages/seeds", &button("Show Grower, Keeper"));
    presses(&mut tab, "Show Grower, Keeper");
    opens(&mut tab, "Grower");
    tab.until(&format!("{list} === 'Hillfoot Farm|Mill End|Choose several'"));
    can_be_read(&mut tab);
    tab.browser.write("hill");
    tab.browser.press(&["Enter"]);
    tab.until(&format!(
        "!document.querySelector('[role=dialog]') && {}?.innerText === 'Hillfoot Farm'",
        held("Grower")
    ));
    tab.until(&format!("document.activeElement === {}", held("Grower")));
    // With the arrows, and Escape changes nothing.
    opens(&mut tab, "Grower");
    tab.browser.press(&["ArrowDown", "ArrowDown", "Enter"]);
    tab.until(&format!("{}?.innerText === 'Mill End'", held("Grower")));
    opens(&mut tab, "Grower");
    tab.browser.write("nobody");
    tab.until("document.querySelector('[role=dialog]').innerText.includes('No page here has this name.')");
    tab.browser.press(&["Enter", "Escape"]);
    tab.until(&format!(
        "!document.querySelector('[role=dialog]') && {}?.innerText === 'Mill End'",
        held("Grower")
    ));

    // Two people on the page itself.
    tab.go("/pages/seeds/krim", &held("Keeper"));
    opens(&mut tab, "Keeper");
    tab.until("[...document.querySelectorAll('[role=dialog] button')].length > 1");
    presses(&mut tab, "Choose several");
    let first = "document.querySelector('[role=dialog] button')";
    tab.run(&format!("{first}.click()"));
    tab.until(&format!("{first}?.ariaPressed === 'true'"));
    tab.browser.press(&["Escape"]);
    tab.until(&format!("!document.querySelector('[role=dialog]') && {}", held("Keeper")));
    let shown = tab.run("document.querySelector('.props').innerText").as_str().unwrap().to_owned();
    assert!(!shown.contains("[[") && !shown.contains("people/"), "{shown}");
    assert_eq!(tab.run("window.broken"), json!([]));
}

/// Scenario: kind-actions: A rule that nobody approved
/// Scenario: kind-actions: A rule in plain words
#[test]
#[ignore = "it needs a browser"]
fn a_rule_waits_on_its_kind_until_a_person_says_yes() {
    let (mut tab, address) = a_garden();
    let agent = tab.door.folder().key(&address, "agents/sorter", "work").1;
    let change = |who: &str, saw: &Value, what: &Value| {
        let ask = json!({"key": "types/seed", "saw": saw, "what": what});
        tab.post_as(who, "/v1/do/kind.change", &ask)["kind"].clone()
    };
    let now = change(&tab.key, &json!(1), &json!({"does": "When germination is low, test it again"}));
    let when = json!({"becomes": {"property": "g", "test": "under", "value": "60"}});
    let rule = json!({"when": when, "then": {"task": {"words": "Test it again"}}});
    change(&agent, &now["saw"], &json!({"rule": {"id": now["does"][0]["id"], "rule": rule}}));

    tab.go("/kinds", "document.querySelector('article[aria-label=\"Seed\"] a')");
    tab.run("document.querySelector('article[aria-label=\"Seed\"] a').click()");
    let tabs =
        "[...document.querySelectorAll('[role=tab]')].find((it) => it.textContent.trim() === 'What it does')";
    tab.until(tabs);
    tab.run(&format!("{tabs}.click()"));
    let says = "document.querySelector('.kind-lines[aria-label=\"What it does\"]').innerText";
    tab.until(&format!("{says}.includes('Waits for a yes: ') && {says}.includes('Test it again')"));
    assert_eq!(tab.run("document.querySelectorAll('.kind [role=switch]').length"), 0, "it does nothing yet");
    can_be_read(&mut tab);
    presses(&mut tab, "Yes, do this");
    tab.until(&format!("{says}.includes('Works: ') && document.querySelector('.kind [role=switch]')"));
    assert_eq!(tab.run(&format!("{}?.textContent ?? 'gone'", button("Yes, do this"))), "gone");
    assert_eq!(tab.run("window.broken"), json!([]));
}

/// Scenario: kind-values: A number that is too large
#[test]
#[ignore = "it needs a browser"]
fn a_value_that_a_kind_does_not_take_says_why_and_can_be_closed() {
    let (mut tab, _) = a_garden();
    tab.opens("seeds/krim");
    let held = "document.querySelector('button[aria-label=\"Germination of Black Krim: 94\"]')";
    tab.until(held);
    tab.run(&format!("{held}.click()"));
    tab.until(&format!("{BOX} !== null"));
    tab.run(&format!("{BOX}.focus(), {BOX}.select()"));
    tab.browser.write("960");
    tab.browser.press(&["Enter"]);
    tab.until(&format!("({WORDS}).includes('Germination goes from 0 to 100. Change it, or press Escape.')"));
    assert_eq!(tab.run(&format!("({WORDS}).includes('seeds/krim')")), false);
    can_be_read(&mut tab);

    presses(&mut tab, "Close");
    tab.until(&format!("({WORDS}) === ''"));
    // Leaving the box sends the same value no second time, and Enter does.
    tab.run(&format!("{BOX}.focus(), {BOX}.blur(), new Promise((done) => setTimeout(done, 600))"));
    assert_eq!(tab.run(WORDS), "");
    tab.run(&format!("{BOX}.focus(), {BOX}.select()"));
    tab.browser.press(&["Enter"]);
    tab.until(&format!("({WORDS}).includes('Germination goes from 0 to 100.')"));
    tab.run(&format!("{BOX}.select()"));
    tab.browser.write("96");
    tab.browser.press(&["Enter"]);
    tab.until("document.querySelector('button[aria-label=\"Germination of Black Krim: 96\"]')");
    tab.until(&format!("({WORDS}) === ''"));
    let page = tab.get("/v1/page?key=seeds/krim");
    assert!(page["text"]["markdown"].as_str().unwrap().contains("germination: 96\n"), "{page}");
    assert_eq!(page["text"]["newest"], 2, "the refused ones left no version: {page}");
    assert_eq!(tab.run("window.broken"), json!([]));
}
