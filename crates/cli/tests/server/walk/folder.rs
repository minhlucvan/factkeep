//! A folder as a table, a board, cards, a list and a calendar in the new app. It holds the same as the walks `collection`
//! and `many_pages` do for the page of before. The folder stands at `/pages?in=` until the pages come to this app too.

use std::time::Instant;

use serde_json::{Value, json};

use super::frame::{Tab, a_shop, shot};
use super::parts::{READ, has, sized};
use crate::client::WAIT;
use crate::index::stands_in;

const EVIL: &str = "<img src=x onerror=window.broken.push(1)>";
const NAMES: &str = "[...document.querySelectorAll('.coll :is(.grid2 tbody th a, .card b a, .lst b > a)')].map((it) => it.innerText.trim())";
const TABLE: &str = "/pages?in=teas";

fn tea(key: &str, title: &str, front: &str) -> Value {
    let text = format!("---\n{front}\n---\n\n# {title}\n\n* _mild_\n");
    json!({"key": format!("teas/{key}"), "artifact": {"_artifact": {"title": title, "body": {"markdown": text}}}})
}

fn push(tab: &Tab, pages: &[Value]) {
    tab.post("/v1/team/push", &json!({"artifacts": pages}));
}

const ZHU: &str = "kind:  green # ours\nleft: 90\ntested: 2026-02-06\nsold: true";

/// Four teas, of which one lies deeper and one tries to become markup.
fn some_teas() -> (Tab, String) {
    let (tab, address) = Tab::in_a_new_space("Tea shop");
    push(
        &tab,
        &[
            tea("zhu", "Zhu", ZHU),
            tea("assam", "Assam", "kind: black\nleft: 810\ntested: 2026-01-30\nsold: false"),
            tea("old/keemun", "Keemun", "kind: black\nleft: 1200"),
            tea(
                "evil",
                "Odd",
                &format!("kind: black\nleft: 5\nnote: {}\nconstructor: \"[[teas/zhu]]\"", json!(EVIL)),
            ),
        ],
    );
    (tab, address)
}

impl Tab {
    /// The names of the pages, in their order.
    #[track_caller]
    fn lists(&mut self, wanted: &[&str]) {
        self.until(&format!("JSON.stringify({NAMES}) === {}", json!(json!(wanted).to_string())));
    }

    #[track_caller]
    fn press_in(&mut self, what: &str, name: &str) {
        let find = format!(
            "[...document.querySelectorAll({})].find((it) => (it.ariaLabel ?? it.innerText).trim().startsWith({}))",
            json!(what),
            json!(name)
        );
        self.until(&format!("{find} && !{find}.disabled"));
        self.run(&format!("{find}.click()"));
    }

    #[track_caller]
    fn press_button(&mut self, name: &str) {
        self.press_in(".coll button, .vbar a, .dialog button, .toast button", name);
    }

    /// Opens a menu and chooses one thing after the other.
    #[track_caller]
    fn choose(&mut self, menu: &str, items: &[&str]) {
        self.press_button(menu);
        for item in items {
            self.press_in("[role=menuitem]", item);
        }
    }

    #[track_caller]
    fn closes_menu(&mut self) {
        self.browser.press(&["Escape"]);
        self.until("!document.querySelector('[role=menu]')");
    }

    /// The text of a page, to see that no other byte changed.
    fn text_of(&self, key: &str) -> String {
        let read = self.post("/v1/store/get", &json!({"keys": [key], "at": "latest"}));
        read["records"][0]["fact"]["value"]["_artifact"]["body"]["markdown"].as_str().unwrap().to_owned()
    }

    /// The page shows a change before the server has it.
    #[track_caller]
    fn comes_into(&self, key: &str, words: &str) {
        let begun = Instant::now();
        while !self.text_of(key).contains(words) {
            assert!(begun.elapsed() < WAIT / 4, "never in {key}: {words}. It says: {}", self.text_of(key));
            std::thread::sleep(std::time::Duration::from_millis(30));
        }
    }

    fn writes_into(&mut self, find: &str, words: &str) {
        self.run(&format!(
            "((it) => {{ it.focus(); Object.getOwnPropertyDescriptor(Object.getPrototypeOf(it), 'value').set.call(it, {}); it.dispatchEvent(new Event('input', {{ bubbles: true }})); }})({find})",
            json!(words)
        ));
    }
}

fn cell(title: &str, name: &str) -> String {
    format!(
        "[...document.querySelectorAll('.coll .held')].find((it) => it.ariaLabel.startsWith('{name} of {title}:'))"
    )
}

fn group(name: &str) -> String {
    format!("[...document.querySelectorAll('.board .bcol')].find((it) => it.ariaLabel === {})", json!(name))
}

/// What a person writes in, and not the box with a tick that only shows a value.
const BOX: &str = "document.querySelector('.coll td :is(input:not([type=checkbox]), textarea)')";

#[test]
#[ignore = "it needs a browser"]
fn a_folder_is_a_table_and_a_value_changes_where_it_stands() {
    let (mut tab, _) = some_teas();
    tab.go(TABLE, &format!("{NAMES}.length === 4"));
    let heard = tab.browser.heard();
    for wanted in [
        "heading \"Teas\" level=1",
        "navigation \"Views\"",
        "button \"Filter\"",
        "button \"Sort\"",
        "button \"Properties\"",
        "button \"Add a view\"",
        "region \"Teas\"",
        "columnheader \"Name\"",
        "columnheader \"Left\"",
        "button \"Left of Zhu: 90\"",
        "button \"Tested of Zhu: 6 Feb 2026\"",
        "button \"Sold of Zhu: Yes\"",
    ] {
        has(&heard, wanted);
    }
    let heads = tab.run("[...document.querySelectorAll('.coll thead th')].map((it) => it.innerText.trim())");
    assert_eq!(heads, json!(["Name", "Kind", "Left", "Tested", "Sold", "Note", "Constructor"]));
    let signs = tab.run("[document.querySelectorAll('.coll thead th svg').length, document.querySelectorAll('.coll tbody th .glyph').length]");
    assert_eq!(signs, json!([6, 4]), "each heading and each page has its sign");
    let lines = tab.run(
        "(() => {
           const edges = (row) => [...row.children].map((it) => [Math.round(it.getBoundingClientRect().right), getComputedStyle(it).borderRightWidth]);
           const [head, ...rows] = document.querySelectorAll('.coll tr');
           return rows.every((row) => JSON.stringify(edges(row)) === JSON.stringify(edges(head))) && edges(head).slice(0, -1).every(([, width]) => width === '1px');
         })()",
    );
    assert_eq!(lines, json!(true), "lines of one pixel at the same place in the heading and in each row");
    assert_eq!(tab.run("[document.querySelectorAll('#main img').length, window.broken]"), json!([0, []]));
    tab.until("document.querySelector('.coll').innerText.includes('in Old')");

    // A property can have a name that every object knows, and a link has the title of its page.
    tab.until("document.querySelector('.coll tbody tr:nth-child(2)').innerText.trim().endsWith('Zhu')");

    // With Escape it stays, and with Enter no other byte changes.
    tab.run(&format!("{}.click()", cell("Zhu", "Left")));
    tab.until(&format!("document.activeElement === {BOX} && {BOX}.value === '90'"));
    tab.browser.write("75");
    tab.browser.press(&["Escape"]);
    tab.until(&format!("!{BOX} && document.activeElement === {}", cell("Zhu", "Left")));
    assert_eq!(tab.run(&format!("{}.innerText", cell("Zhu", "Left"))), "90");
    tab.browser.press(&["Enter"]);
    tab.until(&format!("document.activeElement === {BOX}"));
    tab.browser.write("80");
    tab.browser.press(&["Enter"]);
    tab.until(&format!("{0}?.innerText === '80' && document.activeElement === {0}", cell("Zhu", "Left")));
    let wanted = format!("---\n{}\n---\n\n# Zhu\n\n* _mild_\n", ZHU.replace("90", "80"));
    assert_eq!(tab.text_of("teas/zhu"), wanted);
    tab.run(&format!("{}.click()", cell("Zhu", "Sold")));
    tab.until(&format!("{}?.innerText === 'No'", cell("Zhu", "Sold")));

    // One of a few is chosen, and a new word is written.
    tab.run(&format!("{}.click()", cell("Zhu", "Kind")));
    tab.press_in("[role=menuitem]", "black");
    tab.until(&format!("{}?.innerText === 'black'", cell("Zhu", "Kind")));
    tab.run(&format!("{}.click()", cell("Zhu", "Kind")));
    tab.press_in("[role=menuitem]", "Something else");
    tab.until(&format!("document.activeElement === {BOX}"));
    tab.browser.write("white");
    tab.browser.press(&["Enter"]);
    tab.until(&format!("{}?.innerText === 'white'", cell("Zhu", "Kind")));
    tab.comes_into("teas/zhu", "kind:  white # ours\n");

    // Someone was faster: both values are known, and what was typed stays.
    tab.run(&format!("{}.click()", cell("Assam", "Left")));
    tab.until(&format!("document.activeElement === {BOX}"));
    tab.browser.write("700");
    let mut faster = tea("assam", "Assam", "kind: black\nleft: 650\ntested: 2026-01-30\nsold: false");
    faster["saw"] = json!(1);
    push(&tab, &[faster, tea("new", "Bai", "kind: white")]);
    std::thread::sleep(std::time::Duration::from_millis(1500));
    assert_eq!(tab.run(&format!("{BOX}.value")), "700", "nothing takes the box away");
    tab.browser.press(&["Enter"]);
    tab.until("document.querySelector('#news').innerText.includes('Someone else wrote “650” here')");
    assert_eq!(tab.run(&format!("{BOX}.value")), "700");
    tab.browser.press(&["Enter"]);
    tab.until(&format!("{}?.innerText === '700'", cell("Assam", "Left")));
    // What someone else wrote comes by itself.
    tab.until(&format!("{NAMES}.includes('Bai')"));
    tab.ends_clean();
}

/// Scenario: page-editing: A view is changed
/// Scenario: page-editing: A link brings a changed view
#[test]
#[ignore = "it needs a browser"]
fn a_view_is_changed_for_oneself_and_then_for_everybody() {
    let (mut tab, _) = some_teas();
    tab.go(TABLE, &format!("{NAMES}.length === 4"));
    // The menu goes a step deeper, and the keyboard with it.
    let edge = "[...document.querySelectorAll('.coll button')].find((it) => it.innerText === 'New').getBoundingClientRect().right";
    let closed = tab.run(edge);
    let end = tab.run("document.querySelector('.vbar').getBoundingClientRect().right");
    assert_eq!(closed, end, "the buttons stand at the right");
    tab.press_button("Filter");
    tab.until("document.querySelectorAll('[role=menuitem]').length === 6");
    assert_eq!(tab.run(edge), closed, "an open menu moves no button");
    tab.closes_menu();
    tab.until("document.activeElement.innerText === 'Filter'");
    tab.browser.press(&["Enter"]);
    tab.until("document.activeElement.innerText === 'Kind'");
    tab.browser.press(&["ArrowDown"]);
    tab.until("document.activeElement.innerText === 'Left'");
    tab.browser.press(&["Enter"]);
    tab.until("document.activeElement.role === 'menuitem' && document.activeElement.innerText === 'is…'");
    tab.browser.press(&["ArrowDown", "Enter"]);
    tab.until("document.activeElement.matches('.dialog input')");
    has(&tab.browser.heard(), "textbox \"Left is more than\"");
    // The server is slow, so the second change is made while the first one, which gives the view its id, is on its way.
    tab.run(
        "{ const old = window.fetch; window.fetch = async (to, how) => { const it = await old(to, how); if (String(to?.url ?? to).includes('collection.change')) await new Promise((done) => setTimeout(done, 1500)); return it; }; window.false_words = 0; new MutationObserver(() => { if (document.querySelector('.fbar')?.innerText.includes('Only you')) window.false_words++; }).observe(document.body, { subtree: true, childList: true, characterData: true }); } 0",
    );
    tab.browser.write("100");
    tab.browser.press(&["Enter"]);
    tab.until(&format!("{NAMES}.length === 2 && !document.querySelector('.dialog')"));
    tab.choose("Sort", &["Left", "Left"]);
    tab.closes_menu();
    tab.lists(&["Keemun", "Assam"]);
    let shown = tab.run("document.querySelector('.fbar').innerText");
    for words in ["Left is more than 100", "Sorted by Left down"] {
        assert!(shown.as_str().unwrap().contains(words), "{shown}");
    }
    assert!(!shown.as_str().unwrap().contains("Only you"), "{shown}");
    assert!(shown.as_str().unwrap().contains("Everybody sees this view so."), "{shown}");
    assert_eq!(tab.run("document.querySelector('.coll [role=status]').innerText"), "2 of 4 pages");

    // It is kept for everybody at once, and the address has nothing left of it.
    tab.until("!location.search.includes('sort') && !location.search.includes('only')");
    assert_eq!(tab.run("window.false_words"), 0, "nobody was told that only they see it");
    tab.go(TABLE, &format!("{NAMES}.length === 2"));
    tab.lists(&["Keemun", "Assam"]);
    tab.press_button("Only where Left is more than 100");
    tab.lists(&["Keemun", "Assam", "Zhu", "Odd"]);
    tab.press_button("Sorted by Left down");
    tab.until("!document.querySelector('.fbar button') && !location.search.includes('sort')");
    let shown = tab.run("document.querySelector('.fbar').innerText");
    assert_eq!(shown, "Everybody sees this view so.", "who takes a condition away does that for everybody");

    // What someone else put into an address is not kept by a press on something else.
    tab.go(
        &format!("{TABLE}&sort=down:field:left"),
        "document.querySelector('.fbar')?.innerText.includes('Only you see this view.')",
    );
    tab.choose("Filter", &["Kind", "black"]);
    tab.until(&format!("{NAMES}.length === 3"));
    tab.press_button("Undo the changes");
    tab.until(&format!("!document.querySelector('.fbar') && {NAMES}.length === 4"));

    tab.choose("Filter", &["Kind", "black"]);
    tab.until(&format!("{NAMES}.length === 3"));
    tab.choose("Properties", &["Sold"]);
    tab.closes_menu();
    tab.until(
        "![...document.querySelectorAll('.coll thead th')].some((it) => it.innerText.trim() === 'Sold')",
    );
    tab.until("!location.search.includes('hide') && !location.search.includes('only')");
    tab.go(TABLE, &format!("{NAMES}.length === 3"));

    // A page that leaves the view does not take the box with it in which someone writes.
    tab.run(&format!("{}.click()", cell("Keemun", "Left")));
    tab.until(&format!("document.activeElement === {BOX}"));
    tab.browser.write("1300");
    let mut away = tea("old/keemun", "Keemun", "kind: white\nleft: 1200");
    away["saw"] = json!(1);
    push(&tab, &[away]);
    std::thread::sleep(std::time::Duration::from_millis(1500));
    assert_eq!(tab.run(&format!("{BOX}?.value")), "1300");
    tab.browser.press(&["Enter"]);
    tab.lists(&["Assam", "Odd"]);
    tab.comes_into("teas/old/keemun", "kind: white\nleft: 1300\n");

    // A new view, its name, and away and back.
    tab.press_button("Only where Kind is black");
    tab.until(&format!("{NAMES}.length === 4"));
    tab.choose("Add a view", &["Board"]);
    tab.until(&format!("{} && {} && location.search.includes('view=')", group("black"), group("green")));
    tab.choose("Board", &["Rename"]);
    tab.until("document.activeElement.matches('.dialog input')");
    tab.writes_into("document.querySelector('.dialog input')", "By kind");
    tab.browser.press(&["Enter"]);
    tab.until("[...document.querySelectorAll('.vbar nav > *')].map((it) => it.innerText.trim()).join() === 'All,By kind,'");
    let here = tab.run("location.pathname + location.search");
    tab.go(here.as_str().unwrap(), &group("black"));
    tab.choose("By kind", &["Remove this view"]);
    tab.until("document.querySelector('.vbar nav').innerText.trim() === 'All'");
    tab.press_in(".toast button", "Take back");
    tab.until("document.querySelector('.vbar nav').innerText.includes('By kind')");
    tab.ends_clean();
}

#[test]
#[ignore = "it needs a browser"]
fn a_board_cards_a_list_and_a_calendar() {
    let (mut tab, _) = some_teas();
    tab.go(TABLE, &format!("{NAMES}.length === 4"));
    // Whoever goes on while a menu still fades keeps the keyboard.
    tab.press_button("All");
    tab.until("document.querySelector('[role=menuitem]')");
    let kept = tab.run(
        "(() => {
           const side = document.querySelector('#side a');
           [...document.querySelectorAll('[role=menuitem]')].find((it) => it.innerText.trim() === 'Board').click();
           const fades = !!document.querySelector('[role=menu]');
           side.focus();
           return new Promise((done) => setTimeout(() => done([fades, document.activeElement === side, !document.querySelector('[role=menu]')]), 600));
         })()",
    );
    assert_eq!(kept, json!([true, true, true]), "it faded, the keyboard stayed, and the menu is gone");
    tab.until(&format!("{} && {}", group("black"), group("green")));
    // With the menu, and the keyboard goes along.
    tab.choose("Move Assam", &["green"]);
    tab.until(&format!("{}.innerText.includes('Assam')", group("green")));
    tab.until("document.activeElement.innerText === 'Assam'");
    tab.comes_into("teas/assam", "kind: green\nleft: 810\n");
    // Only once: whoever goes on has the keyboard, also when someone else moves the card.
    tab.run("document.querySelector('#side a').focus()");
    let mut back = tea("assam", "Assam", "kind: black\nleft: 810\ntested: 2026-01-30\nsold: false");
    back["saw"] = json!(2);
    push(&tab, &[back]);
    tab.until(&format!("{}.innerText.includes('Assam')", group("black")));
    assert_eq!(tab.run("document.activeElement === document.querySelector('#side a')"), true);
    // With the mouse.
    tab.run(&format!(
        "(() => {{
           const data = new DataTransfer();
           const drag = (it, kind) => it.dispatchEvent(new DragEvent(kind, {{ bubbles: true, cancelable: true, dataTransfer: data }}));
           drag([...document.querySelectorAll('.card')].find((it) => it.innerText.includes('Keemun')), 'dragstart');
           return new Promise((done) => setTimeout(() => {{ drag({0}, 'dragover'); drag({0}, 'drop'); done(null); }}, 50));
         }})()",
        group("green")
    ));
    tab.until(&format!("{}.innerText.includes('Keemun')", group("green")));
    tab.comes_into("teas/old/keemun", "kind: green\n");
    tab.run("window.before = location.search");

    tab.choose("All", &["Calendar"]);
    tab.until("document.querySelector('.calh h2')?.innerText === 'February 2026'");
    assert_eq!(tab.run("[...document.querySelectorAll('.cal a')].map((it) => it.innerText)"), json!(["Zhu"]));
    tab.press_button("Month before");
    tab.until("document.querySelector('.calh h2').innerText === 'January 2026' && document.querySelector('.cal').innerText.includes('Assam')");
    assert!(
        tab.run("document.querySelector('.coll section.lst').innerText")
            .as_str()
            .unwrap()
            .starts_with("Without Tested 2")
    );
    tab.choose("All", &["Cards"]);
    tab.until(&format!("document.querySelectorAll('.gal .g').length === 4 && {NAMES}.length === 4"));
    tab.choose("All", &["List"]);
    tab.until("document.querySelectorAll('.coll .lst > li').length === 4");
    tab.choose("Group", &["Kind"]);
    tab.until("document.querySelectorAll('.coll section.lst h3').length === 2");
    assert_eq!(
        tab.run("[...document.querySelectorAll('.coll section.lst h3')].map((it) => it.innerText)"),
        json!(["black 2", "green 2"])
    );
    tab.choose("All", &["Table"]);
    tab.until("document.querySelector('.coll table')");
    tab.ends_clean();
}

/// A page with pages in it is a page like any other: its text stands first, and below that what lies in it.
#[test]
#[ignore = "it needs a browser"]
fn a_page_has_its_own_text_above_what_lies_in_it() {
    let (mut tab, address) = some_teas();
    // Nobody has written here yet. Whoever only reads sees no box, and hears that there is no page.
    let owner = tab.key.clone();
    let reader = tab.door.folder().key(&address, "people/cy", "read").1;
    tab.door.sign_in_with(&reader);
    tab.go(TABLE, &format!("{NAMES}.length === 4"));
    assert_eq!(tab.run("document.querySelector('#main h1').innerText"), "Teas");
    assert_eq!(tab.run("document.querySelector('#doc')"), Value::Null);
    let says_none = "document.querySelector('#main').innerText.includes('There is no page here.')";
    assert_eq!(tab.run(says_none), true);
    let says_folder = "/\\bfolders?\\b/i.test(document.querySelector('#main').innerText)";
    assert_eq!(tab.run(says_folder), false, "a person sees a page");

    let text = format!(
        "# Our teas\n\nWe sell [[Zhu]] and [more](https://shop.example/).\n\n<!-- order Assam -->\n\n{EVIL}\n"
    );
    push(
        &tab,
        &[
            json!({"key": "teas", "artifact": {"_artifact": {"title": "Our teas", "body": {"markdown": text}}}}),
        ],
    );
    tab.until("document.querySelector('#doc')?.innerText.includes('We sell Zhu and more.')");
    let shown = tab.run("document.querySelector('#page').innerText");
    let shown = shown.as_str().unwrap();
    assert_eq!(tab.run("document.querySelector('#title').value"), "Our teas");
    assert_eq!(
        tab.run("document.querySelector('#doc').innerText.includes('Our teas')"),
        false,
        "the title stands there once"
    );
    assert!(shown.contains("1 hidden note in this text, which agents read. Show it"), "{shown}");
    assert_eq!(tab.run(says_none), false);
    assert_eq!(tab.run(says_folder), false, "a person sees a page");
    let is_above =
        "document.querySelector('#doc').compareDocumentPosition(document.querySelector('.coll')) & 4";
    assert_eq!(tab.run(is_above), 4);
    tab.lists(&["Assam", "Odd", "Keemun", "Zhu"]);
    let links = tab.run("[...document.querySelectorAll('#doc a')].map((it) => it.href)");
    assert!(links[0].as_str().unwrap().ends_with("/pages/teas/zhu"), "{links}");
    assert_eq!(links[1], "https://shop.example/");
    assert_eq!(tab.run("document.querySelectorAll('#doc img').length"), 0);

    // Whoever writes has the same page, and writes in it.
    tab.door.sign_in_with(&owner);
    tab.go(TABLE, "document.querySelector('#doc [contenteditable=true]')?.innerText.includes('We sell Zhu')");
    assert_eq!(tab.run("document.querySelector('#title').value"), "Our teas");
    assert_eq!(tab.run(is_above), 4);
    assert_eq!(tab.run("[document.querySelectorAll('#doc img').length, window.broken]"), json!([0, []]));
    tab.ends_clean();
}

#[test]
#[ignore = "it needs a browser"]
fn a_property_gets_another_name_and_what_is_gone_is_said() {
    let (mut tab, _) = some_teas();
    tab.go(TABLE, &format!("{NAMES}.length === 4"));
    tab.choose("Left", &["Rename"]);
    tab.until("document.activeElement.matches('.dialog input')");
    tab.writes_into("document.querySelector('.dialog input')", "Stock");
    tab.browser.press(&["Enter"]);
    tab.until("document.querySelector('.coll thead').innerText.includes('Stock')");
    tab.comes_into("teas/zhu", "left: 90");
    tab.choose("Stock", &["Move left"]);
    tab.until("document.querySelectorAll('.coll thead th')[1].innerText.trim() === 'Stock'");
    tab.choose("Stock", &["Sort, largest first"]);
    tab.lists(&["Keemun", "Assam", "Zhu", "Odd"]);
    tab.choose("Stock", &["Change what it holds", "Words"]);
    tab.until("document.querySelector('.toast').innerText.includes('Stock holds words now.')");
    tab.press_in(".toast button", "Take back");
    tab.lists(&["Keemun", "Assam", "Zhu", "Odd"]);
    tab.until("!location.search.includes('sort')");
    tab.choose("Stock", &["Remove"]);
    tab.press_button("Remove it");
    tab.until("document.querySelector('.coll [role=note]')?.innerText.includes('Stock')");
    assert_eq!(tab.run(&format!("{NAMES}.length")), 0, "no rows look like the answer");
    tab.press_button("Show the pages without it");
    tab.until(&format!(
        "{NAMES}.length === 4 && document.querySelector('.coll').innerText.includes('Without what is gone.')"
    ));
    tab.comes_into("teas/zhu", "left: 90");
    tab.ends_clean();
}

#[test]
#[ignore = "it needs a browser"]
fn who_only_reads_looks_in_their_own_way_and_a_phone_is_wide_enough() {
    let (mut tab, address) = some_teas();
    tab.page("teas", "Our teas", "cup");
    tab.page("skills/tasting", "Taste a tea", "cup");
    tab.go(
        "/today",
        "[...document.querySelectorAll('#side a')].some((it) => it.innerText.trim() === 'Skills')",
    );
    tab.run("[...document.querySelectorAll('#side a')].filter((it) => it.innerText.trim() === 'Skills')[0].click()");
    tab.lists(&["Taste a tea"]);
    assert_eq!(tab.run("document.querySelector('#side [aria-current=page]').innerText.trim()"), "Skills");
    // The side opens down to the folder and marks it. It can be closed again.
    tab.page("cups/blue/small", "Small cup", "cup");
    tab.go(
        "/pages?in=cups/blue",
        "document.querySelector('#side [aria-current=page]')?.innerText.trim() === 'Blue'",
    );
    tab.lists(&["Small cup"]);
    tab.run("document.querySelector('#side [aria-label=\"Pages in Cups\"]').click()");
    tab.until("!document.querySelector('#side [aria-current=page]')");
    let board = json!({"in": "teas", "what": {"views": [
        {"id": "", "name": "All", "layout": "table"},
        {"id": "", "name": "By kind", "layout": "board", "by": "field:kind"},
        {"id": "", "name": "Days", "layout": "calendar", "by": "field:tested"},
        {"id": "", "name": "Lines", "layout": "list", "by": "field:kind"},
        {"id": "", "name": "Cards", "layout": "gallery"},
    ]}});
    tab.post("/v1/do/collection.change", &board);
    for scheme in ["light", "dark"] {
        let wanted = json!({"features": [{"name": "prefers-color-scheme", "value": scheme}]});
        tab.browser.call("Emulation.setEmulatedMedia", &wanted);
        for width in [1130, 375] {
            sized(&mut tab.browser, width, 900);
            for view in ["All", "By+kind", "Days", "Lines", "Cards"] {
                tab.go(
                    &format!("/pages?in=teas&view={view}"),
                    "document.querySelector('.coll :is(table, .board, .cal, .lst > li, .gal)')",
                );
                let found = tab.run(READ);
                assert_eq!(found["wrong"], json!([]), "{view}, {scheme}, {width}");
                let wide = tab.run("document.documentElement.scrollWidth <= innerWidth");
                assert_eq!(wide, json!(true), "{view} is no wider than {width}");
            }
        }
    }
    sized(&mut tab.browser, 1130, 900);
    let who = tab.door.folder().key(&address, "people/bo", "read").1;
    tab.door.sign_in_with(&who);
    tab.go(TABLE, &format!("{NAMES}.length === 4"));
    let has_none = "!document.querySelector('.coll .held') && ![...document.querySelectorAll('.coll button')].some((it) => ['Add a view'].includes(it.ariaLabel ?? it.innerText))";
    assert_eq!(tab.run(has_none), json!(true), "nothing to change");
    tab.choose("Sort", &["Left"]);
    tab.closes_menu();
    tab.lists(&["Odd", "Zhu", "Assam", "Keemun"]);
    assert_eq!(tab.run(has_none), json!(true), "nothing to save");
    tab.until("document.querySelector('.fbar').innerText.includes('Only you see this view.')");
    tab.press_button("Undo the changes");
    tab.until("!document.querySelector('.fbar')");
    tab.ends_clean();
}

/// The words stand above the yes, and are read as well as the rest at each width and in each light. With
/// `FACTKEEP_PICTURES` they are also kept as pictures there.
/// Scenario: agent-documents: A person reads what the yes lets in
#[test]
#[ignore = "it needs a browser"]
fn a_rule_says_that_office_files_come_in() {
    let (mut tab, address) = Tab::in_a_new_space("Tea shop");
    let admin = tab.door.folder().key(&address, "agents/admin", "work").1;
    let rule = json!({"_folder": {
        "parts": [{"path": "Buying", "to": "buying", "files": 14}],
        "held": [{"why": "key", "count": 1}],
        "office": true,
        "kept_by": "agents/admin",
    }});
    let ask = crate::client::commit("sys/folders/shop", &rule, "proposed");
    tab.post_as(&admin, "/v1/store/commit", &ask);
    let line = "[...document.querySelectorAll('main p')].find((it) => it.innerText.startsWith('Excel, Word and PowerPoint files come in too. They go one way'))";
    for (look, width, scheme) in [
        ("wide-light", 1130, "light"),
        ("wide-dark", 1130, "dark"),
        ("phone-light", 375, "light"),
        ("phone-dark", 375, "dark"),
    ] {
        sized(&mut tab.browser, width, 900);
        let wanted = json!({"features": [{"name": "prefers-color-scheme", "value": scheme}]});
        tab.browser.call("Emulation.setEmulatedMedia", &wanted);
        tab.go("/w/sys/folders/shop", line);
        let yes = "[...document.querySelectorAll('button')].find((it) => it.innerText.trim() === 'Yes')";
        tab.until(yes);
        let above = format!("{line}.getBoundingClientRect().top < {yes}.getBoundingClientRect().top");
        assert_eq!(tab.run(&above), true, "{look}");
        assert_eq!(tab.run("document.documentElement.scrollWidth <= innerWidth"), true, "{look}");
        // Two links of this page are small to touch, which has nothing to do with the line.
        let wrong = tab.run(READ)["wrong"].to_string();
        assert!(!wrong.contains("Excel"), "{look}: {wrong}");
        if let Ok(folder) = std::env::var("FACTKEEP_PICTURES") {
            shot(&mut tab, &folder, "folder-office", look, "", "", "0");
        }
    }
}

/// Scenario: page-editing: A large collection
#[test]
#[ignore = "it needs a browser and some minutes"]
fn five_thousand_pages_are_there_within_a_second() {
    let (mut tab, address) = Tab::in_a_new_space("Tea shop");
    let kinds = ["black", "green", "white", "red"];
    let all: Vec<Value> = (0..5000)
        .map(|at| {
            let front =
                format!("kind: {}\nleft: {at}\ntested: 2026-0{}-1{}", kinds[at % 4], 1 + at % 9, at % 10);
            tea(&format!("p{at:04}"), &format!("Tea {at}"), &front)
        })
        .collect();
    for some in all.chunks(250) {
        push(&tab, some);
    }
    tab.go("/pages", "document.querySelector('#side')");
    // If the index goes on between these two, the page waited for it.
    let index = |tab: &Tab, when: &str| {
        println!(
            "the index {when}: {:?}, up to which commit and whether whole",
            stands_in(tab.door.folder(), &address)
        );
    };
    let within = |tab: &mut Tab, what: &str, wanted: &str| {
        let begun = Instant::now();
        tab.until(wanted);
        let took = begun.elapsed().as_millis();
        println!("{what}: {took} ms");
        // What the page waited for, so that a slow one says why.
        println!("{}", tab.run("performance.getEntriesByType('resource').filter((it) => it.name.includes('/v1/') || it.duration > 100).map((it) => [it.name.replace(/.*?\\/(s\\/[^/]*\\/)?/, '').slice(-60), Math.round(it.startTime), Math.round(it.duration)].join(' ')).join('; ')"));
        if what == "the first pages" {
            index(tab, "after");
        }
        assert!(took < 1000, "{what} took {took} ms");
    };
    index(&tab, "before");
    tab.browser.call("Page.navigate", &json!({"url": format!("http://{}{TABLE}", tab.door.address)}));
    within(
        &mut tab,
        "the first pages",
        &format!(
            "{NAMES}.includes('Tea 0') && document.querySelector('.coll [role=status]').innerText.includes('5,000 pages')"
        ),
    );
    assert_eq!(tab.run(&format!("{NAMES}.length <= 100")), json!(true), "not all at once");
    tab.presses("Search in Teas");
    let find = "document.querySelector('.find-here')";
    tab.writes_into(find, "tea 4321");
    within(
        &mut tab,
        "one page",
        &format!(
            "{NAMES}.join() === 'Tea 4321' && document.querySelector('.coll [role=status]').innerText.includes('1 of 5,000 pages')"
        ),
    );
    assert_eq!(tab.run(&format!("document.activeElement === {find}")), json!(true));
    tab.writes_into(find, "");
    tab.until(&format!("{NAMES}.length === 100"));
    tab.press_button("Show 100 more of 4,900");
    within(&mut tab, "200 rows", &format!("new Set({NAMES}).size === 200"));
    tab.choose("All", &["Board"]);
    within(&mut tab, "the board", &format!("{}?.innerText.includes('1,250')", group("black")));
    tab.ends_clean();
}

/// Pictures to lay beside the approved design. Nothing is judged here.
#[test]
#[ignore = "it writes pictures into the folder in FACTKEEP_PICTURES"]
fn pictures_of_folders() {
    let Ok(folder) = std::env::var("FACTKEEP_PICTURES") else { return };
    let (mut tab, _) = a_shop();
    let page = |key: &str, title: &str, front: &str| {
        let text = format!("---\n{front}\n---\n\n# {title}\n");
        json!({"key": key, "artifact": {"_artifact": {"title": title, "body": {"markdown": text}}}})
    };
    let product = |key: &str, title: &str, icon: &str, rest: &str| {
        page(&format!("buying/products/{key}"), title, &format!("icon: {icon}\n{rest}"))
    };
    let mut pages = vec![
        product(
            "milk",
            "Milk",
            "cup",
            "stock: Low\nprice: 1.50\nleft: 20\nsupplier: \"[[buying/suppliers/hill-farm]]\"\nordered: 2026-12-03",
        ),
        product(
            "honey",
            "Honey",
            "drop",
            "stock: In stock\nprice: 6.40\nleft: 34\nsupplier: \"[[buying/suppliers/forest-bees]]\"\nordered: 2026-12-10",
        ),
        product("bread", "Rye bread", "loaf", "stock: In stock\nprice: 3.10\nleft: 18"),
        product(
            "coffee",
            "Coffee",
            "bean",
            "stock: Ordered\nprice: 8.90\nleft: 2\nsupplier: \"[[buying/suppliers/harbour-roast]]\"\nordered: 2026-12-10",
        ),
    ];
    let [names, things, days] = [
        ["Harbour Roast", "North Bakery", "Hazel Dairy", "Lake Paper", "Bridge Mill"],
        ["Coffee", "Paper bags", "Butter", "Eggs", "Jam"],
        ["Tuesday", "Every day", "Friday", "Wednesday", "Monday"],
    ];
    for at in 0..60 {
        let state = ["Not checked yet", "Checked"][usize::from(at % 3 > 0)];
        let front = format!(
            "icon: {}\nsells: {}\ncomes: {}\nstate: {state}",
            ["bean", "box", "drop", "leaf"][at % 4],
            things[at % 5],
            days[at % 5]
        );
        let title = if at < 5 { names[at].to_owned() } else { format!("{} {}", names[at % 5], at / 5 + 1) };
        pages.push(page(&format!("buying/suppliers/s{at:02}"), &title, &front));
    }
    push(&tab, &pages);
    for (place, property) in [("buying/products", "stock"), ("buying/suppliers", "state")] {
        let choice = json!({"type": {"property": format!("field:{property}"), "type": "choice"}});
        tab.post("/v1/do/collection.change", &json!({"in": place, "what": choice}));
    }
    let views = |place: &str, all: Value| {
        tab.post("/v1/do/collection.change", &json!({"in": place, "saw": 1, "what": {"views": all}}));
    };
    views(
        "buying/products",
        json!([
            {"id": "", "name": "All", "layout": "table"},
            {"id": "", "name": "By stock", "layout": "board", "by": "field:stock"},
            {"id": "", "name": "Cards", "layout": "gallery"},
            {"id": "", "name": "Ordered", "layout": "calendar", "by": "field:ordered"},
        ]),
    );
    views(
        "buying/suppliers",
        json!([
            {"id": "", "name": "List", "layout": "list", "by": "field:state"},
            {"id": "", "name": "Table", "layout": "table"},
        ]),
    );
    for (look, width, scheme) in [("wide", 1130, "light"), ("phone", 375, "light"), ("dark", 1130, "dark")] {
        sized(&mut tab.browser, width, 900);
        let wanted = json!({"features": [{"name": "prefers-color-scheme", "value": scheme}]});
        tab.browser.call("Emulation.setEmulatedMedia", &wanted);
        for (name, at) in [
            ("products", "/pages?in=buying/products"),
            ("products-board", "/pages?in=buying/products&view=By+stock"),
            ("products-cards", "/pages?in=buying/products&view=Cards"),
            ("products-calendar", "/pages?in=buying/products&view=Ordered"),
            ("long-table", "/pages?in=buying/suppliers"),
            ("long-table-table", "/pages?in=buying/suppliers&view=Table"),
        ] {
            let ready = "document.querySelector('.coll :is(table, .board, .cal, .lst > li, .gal)')";
            shot(&mut tab, &folder, name, look, at, ready, "0");
        }
        shot(
            &mut tab,
            &folder,
            "products",
            look,
            "/pages?in=buying/products",
            "document.querySelector('.coll table')",
            "0",
        );
        for (name, menu) in [("menu-view", "All"), ("menu-filter", "Filter"), ("menu-heading", "Price")] {
            let open = format!(
                "[...document.querySelectorAll('.coll button')].find((it) => it.innerText.trim() === '{menu}').click()"
            );
            shot(&mut tab, &folder, name, look, "", "", &open);
            tab.browser.press(&["Escape"]);
        }
    }
}

/// The table stays where it is, the keyboard goes into the page and back to its row, and the way back closes it.
/// Scenario: web-pages: A row opens beside its table
#[test]
#[ignore = "it needs a browser"]
fn a_row_opens_beside_its_table() {
    let (mut tab, _) = some_teas();
    let row = |name: &str| {
        format!(
            "[...document.querySelectorAll('.coll tbody th a')].find((it) => it.innerText.trim() === '{name}')"
        )
    };
    let is_open = |name: &str| {
        format!(
            "document.querySelector('#beside h2')?.innerText === '{name}' && document.activeElement.id === 'beside'"
        )
    };
    for width in [1360, 375] {
        sized(&mut tab.browser, width, 900);
        tab.go(TABLE, &format!("{NAMES}.length === 4"));
        tab.run(&format!("{}.focus()", row("Zhu")));
        tab.browser.press(&["Enter"]);
        tab.until(&is_open("Zhu"));
        assert_eq!(tab.run(&format!("{NAMES}.length")), 4, "the table is still there");
        assert_eq!(tab.run("document.documentElement.scrollWidth <= innerWidth"), true, "at {width}");
        tab.until("document.querySelector('#beside').innerText.includes('mild')");
        let found = tab.run(READ);
        assert_eq!(found["wrong"], json!([]), "at {width}");
        tab.browser.press(&["Escape"]);
        tab.until(&format!(
            "!document.querySelector('#beside') && document.activeElement === {}",
            row("Zhu")
        ));
    }
    // One row after the other, and one way back closes the last. A load of the page keeps it open.
    sized(&mut tab.browser, 1360, 900);
    tab.go(TABLE, &format!("{NAMES}.length === 4"));
    tab.run(&format!("{}.click()", row("Zhu")));
    tab.until(&is_open("Zhu"));
    tab.run(&format!("{}.click()", row("Assam")));
    tab.until(&is_open("Assam"));
    tab.run("location.reload()");
    tab.until("document.querySelector('#beside h2')?.innerText === 'Assam'");
    tab.run("history.back()");
    tab.until(&format!("!document.querySelector('#beside') && {NAMES}.length === 4"));
    // One more press makes it large.
    tab.run(&format!("{}.click()", row("Zhu")));
    tab.until(&is_open("Zhu"));
    tab.run("document.querySelector('#beside [aria-label=\"Open as a page\"]').click()");
    tab.until("location.pathname.endsWith('/pages/teas/zhu') && !document.querySelector('#beside')");
    tab.ends_clean();
}
