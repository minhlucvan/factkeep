//! Kinds of pages in a real browser, on a real server: the map, what a kind has and does, and a value it does not take.

use serde_json::{Value, json};

use super::day::picture;
use super::frame::Tab;
use super::parts::{READ, sized};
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

/// Scenario: page-parts: A table of one kind
#[test]
#[ignore = "it needs a browser"]
fn a_list_of_one_kind_in_a_page_shows_its_rows() {
    let (mut tab, _) = a_garden();
    let pages = json!([
        document("plans/lake", "Lake Bean", "---\ntype: seed\n---\n\nx\n"),
        document("plans/ford", "Ford Farm", "---\ntype: grower\n---\n\nx\n"),
        document("home", "Home", "Look.\n\n[Our seeds](/plans \"part: table; kind: seed\")\n"),
    ]);
    tab.post("/v1/team/push", &json!({"artifacts": pages}));
    let rows =
        "[...document.querySelectorAll('.part .coll tbody th a')].map((it) => it.innerText.trim()).join('|')";
    tab.go("/w/home", &format!("{rows} === 'Lake Bean'"));
    assert_eq!(tab.run("document.querySelectorAll('.part [role=alert]').length"), 0);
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

/// Scenario: computed-values: A check waits in Today
#[test]
#[ignore = "it needs a browser"]
fn a_check_waits_in_today_and_gets_its_yes_on_its_kind() {
    let (mut tab, address) = a_garden();
    let agent = tab.door.folder().key(&address, "agents/sorter", "work").1;
    let says = "Seed that is here was tested.";
    let what = json!({"check": {"words": says, "holds": "not empty(Germination)"}});
    tab.post_as(&agent, "/v1/do/kind.change", &json!({"key": "types/seed", "saw": 1, "what": what}));

    for width in [1200, 375] {
        sized(&mut tab.browser, width, 900);
        tab.go("/", "document.querySelector('[aria-label=\"What waits for you\"] li')");
        let row = "document.querySelector('[aria-label=\"What waits for you\"]').innerText";
        tab.until(&format!("{row}.includes('Seed') && {row}.includes('sorter wrote a check: “{says}”')"));
        assert_eq!(tab.run(READ)["wrong"], json!([]), "Today at {width}");
        picture(&mut tab, &format!("check-today-{width}"));
    }
    // It is read and decided on the page of the kind, where the formula stands.
    tab.run(
        "[...document.querySelectorAll('a.button')].find((it) => it.textContent === 'Look at it').click()",
    );
    let open = "[...document.querySelectorAll('.review-answers a')].find((it) => it.textContent === 'Open')";
    tab.until(open);
    assert_eq!(tab.run(&format!("{}?.textContent ?? 'none'", button("Approve"))), "none");
    tab.run(&format!("{open}.click()"));
    let line = "document.querySelector('.kind').innerText";
    tab.until(&format!("document.querySelector('.kind') && {line}.includes('“{says}” waits for a yes: ')"));
    for width in [375, 1200] {
        sized(&mut tab.browser, width, 900);
        assert_eq!(tab.run(READ)["wrong"], json!([]), "the kind at {width}");
        picture(&mut tab, &format!("check-kind-{width}"));
    }
    // Nobody approved it, so one press takes it away, and there is a way back.
    presses(&mut tab, &format!("Take away: {says}"));
    tab.until(&format!("!{line}.includes('waits for a yes')"));
    presses(&mut tab, "Take back");
    tab.until(&format!("{line}.includes('waits for a yes: not empty(Germination)')"));
    presses(&mut tab, "Yes, check this");
    tab.until(&format!("!{line}.includes('waits for a yes')"));
    assert_eq!(tab.run(&format!("{}?.textContent ?? 'gone'", button("Yes, check this"))), "gone");
    tab.go("/", "document.body.innerText.includes('Nothing waits for you')");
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

/// Scenario: computed-values: Room for what is worked out
#[test]
#[ignore = "it needs a browser"]
fn what_is_worked_out_has_its_room_on_a_page_and_in_a_table() {
    let (mut tab, _) = Tab::in_a_new_space("Garden");
    let beside = |place: &str, collection: &Value| json!({"key": format!("{place}/collection.views"), "artifact": {"_artifact": {"title": "Views", "body": {"json": collection}}}});
    let sum = json!({"kind": {"key": "types/batch"}, "through": "v", "how": "sum", "field": "w"});
    let seed = json!({"format": 4, "properties": [
        {"id": "s", "name": "Stock", "field": "stock", "type": "number", "unit": "g"},
        {"id": "g", "name": "Germination", "field": "germination", "type": "number", "unit": "%"},
        {"id": "k", "name": "Kept", "field": "kept", "type": "number", "unit": "g", "from": sum},
        {"id": "o", "name": "Good", "field": "good", "type": "number", "unit": "g", "formula": "{s} * {g} / 100"},
    ]});
    let batch = json!({"format": 2, "properties": [
        {"id": "w", "name": "Weight", "field": "weight", "type": "number", "unit": "g"},
        {"id": "v", "name": "Seed", "field": "seed", "type": "page", "to": {"key": "types/seed"}},
    ]});
    let gives = |kind: &str| json!({"format": 2, "gives": {"type": {"key": kind}}});
    let pages = json!([
        document("types/batch", "Batch", "What we keep.\n"),
        beside("types/batch", &batch),
        document("types/seed", "Seed", "What we grow.\n"),
        beside("types/seed", &seed),
        beside("seeds", &gives("types/seed")),
        beside("batches", &gives("types/batch")),
        document("seeds/bean", "Broad bean", "---\nstock: 200\ngermination: 90\n---\n\nNotes.\n"),
        document("seeds/leek", "Winter leek", "---\nstock: 40\n---\n\nNotes.\n"),
        document("batches/one", "Batch one", "---\nseed: \"[[seeds/bean]]\"\nweight: 150.5\n---\n"),
        document("batches/two", "Batch two", "---\nseed: \"[[seeds/bean]]\"\n---\n"),
    ]);
    tab.post("/v1/team/push", &json!({"artifacts": pages}));
    // For each worked-out value: its words, on how many lines they stand, and whether the rest stands below.
    let values = "[...document.querySelectorAll('.prop .value > .fits')].map(({ parentElement: it }) => {
        const words = document.createRange();
        words.selectNodeContents(it.firstElementChild);
        const lines = new Set([...words.getClientRects()].map(({ top }) => Math.round(top)));
        return [it.firstElementChild.innerText.replaceAll('\\u00a0', ' '), lines.size, it.lastElementChild.getBoundingClientRect().top >= words.getBoundingClientRect().bottom - 1];
    })";
    for width in [1200, 375] {
        sized(&mut tab.browser, width, 900);
        for (page, kept, good) in [("bean", "150.5 g", "180 g"), ("leek", "0 g", "Germination is missing")] {
            tab.go(
                &format!("/pages/seeds/{page}"),
                "document.querySelectorAll('.prop .value > .fits').length === 2",
            );
            assert_eq!(tab.run(values), json!([[kept, 1, true], [good, 1, true]]), "{page} at {width}");
            assert_eq!(tab.run(READ)["wrong"], json!([]), "{page} at {width}");
        }
        let stock = "document.querySelector('.prop button[aria-label=\"Stock of Winter leek: 40 g\"]').innerText.replace('\\u00a0', ' ')";
        assert_eq!(tab.run(stock), "40 g");

        tab.go("/pages/seeds", "document.querySelectorAll('.grid2 td.num').length === 8");
        // How far each number stands from the line beside it.
        let room = "[...new Set([...document.querySelectorAll('.grid2 td.num')].filter((it) => it.innerText.trim()).map((it) => {
            const words = document.createRange();
            words.selectNodeContents(it.querySelector('.told, button') ?? it);
            return Math.round(it.getBoundingClientRect().right - it.clientLeft - words.getBoundingClientRect().right);
        }))]";
        let room = tab.run(room);
        let room: Vec<i64> = room.as_array().unwrap().iter().map(|one| one.as_i64().unwrap()).collect();
        assert!(room.iter().all(|one| (8..=11).contains(one)), "{room:?} at {width}");
        // The numbers of a row stand on one line, typed or not.
        let level = "[...document.querySelectorAll('.grid2 tbody tr')].map((row) => new Set([...row.querySelectorAll('td.num')].filter((it) => it.innerText.trim()).map((it) => {
            const words = document.createRange();
            words.selectNodeContents(it.querySelector('.told, button') ?? it);
            return Math.round(words.getBoundingClientRect().top);
        })).size)";
        assert_eq!(tab.run(level), json!([1, 1]), "at {width}");
        let heads = "[...document.querySelectorAll('.grid2 thead th.num, .grid2 thead th')].map((it) => it.innerText.trim().replace(/\\s+/g, ' ')).filter((it) => /Kept|Germination/.test(it)).sort()";
        assert_eq!(tab.run(heads), json!(["Germination %", "Kept g"]));
        assert_eq!(tab.run(READ)["wrong"], json!([]), "the table at {width}");
        assert_eq!(
            tab.run("[innerWidth, document.documentElement.scrollWidth <= innerWidth]"),
            json!([width, true])
        );
    }
    assert_eq!(tab.run("window.broken"), json!([]));
}
