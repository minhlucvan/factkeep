//! A page that a person writes in where they read it: with real keys, on a real server. What a program can hold about it
//! is held here. Nobody has listened to it with a screen reader, and Safari was not tried.

use serde_json::{Value, json};

use super::frame::Tab;
use super::parts::{READ, has, sized};
use crate::client::Server;

pub(super) const TEXT: &str = "document.querySelector('#doc [contenteditable=true]')";
const PAGE: &str =
    "---\nprice: 3.20 # euros\nicon: leaf\n---\n# Green tea\n\nMild and light.\n\nKeep it dry.\n";

pub(super) fn text_of(tab: &Tab, key: &str) -> String {
    let read = tab.post("/v1/store/get", &json!({"keys": [key], "at": "latest"}));
    read["records"][0]["fact"]["value"]["_artifact"]["body"]["markdown"].as_str().unwrap().to_owned()
}

pub(super) fn version_of(tab: &Tab, key: &str) -> u64 {
    let read = tab.post("/v1/store/get", &json!({"keys": [key], "at": "latest"}));
    read["records"][0]["version"].as_u64().unwrap()
}

/// Someone else puts another text there.
pub(super) fn others_write(tab: &Tab, key: &str, text: &str) {
    let other = tab.door.folder().key(&tab.space(), "people/ben", "work").1;
    let page = json!({"key": key, "saw": version_of(tab, key), "artifact": {"_artifact": {"title": "Green tea", "body": {"markdown": text}}}});
    tab.post_as(&other, "/v1/team/push", &json!({"artifacts": [page]}));
}

/// Letters stand out from their ground, and what one presses is large enough, on a wide window and on a phone.
#[track_caller]
pub(super) fn can_be_read(tab: &mut Tab) {
    for scheme in ["light", "dark"] {
        let wanted = json!({"features": [{"name": "prefers-color-scheme", "value": scheme}]});
        tab.browser.call("Emulation.setEmulatedMedia", &wanted);
        for width in [375, 1130] {
            sized(&mut tab.browser, width, 900);
            // A menu that is open goes to its new place a moment after the window has another size.
            tab.run("new Promise((done) => setTimeout(done, 300))");
            assert_eq!(tab.run(READ)["wrong"], json!([]), "{scheme}, {width}");
        }
    }
}

fn a_tea() -> Tab {
    let (tab, address) = Tab::in_a_new_space("Tea shop");
    let page = json!({"key": "teas/green", "artifact": {"_artifact": {"title": "Green tea", "body": {"markdown": PAGE}}}});
    tab.post("/v1/team/push", &json!({"artifacts": [page]}));
    assert_eq!(tab.space(), address);
    tab
}

impl Tab {
    pub(super) fn space(&self) -> String {
        let server = self.door.server();
        let server: &Server = server.as_ref().unwrap();
        let me = server.with(&self.key, "GET", "/v1/me", b"").is(200).json();
        me["workspace"].as_str().unwrap().to_owned()
    }

    #[track_caller]
    pub(super) fn opens(&mut self, key: &str) {
        self.go(&format!("/pages?in={}", key.replace('/', "%2F")), &format!("{TEXT} !== null"));
    }

    /// Puts the cursor behind the last letter of the part with these words, as a click does.
    #[track_caller]
    pub(super) fn cursor_behind(&mut self, words: &str) {
        let find = format!("[...{TEXT}.children].find((it) => it.textContent.trim() === {})", json!(words));
        self.until(&format!("{find} !== undefined"));
        // Once it has the keyboard, the editor puts its own cursor there a moment later. A person is never that fast.
        self.run(&format!("{TEXT}.focus(); new Promise((done) => setTimeout(done, 100))"));
        self.run(&format!(
            "(() => {{ const range = document.createRange(); range.selectNodeContents({find}); range.collapse(false); getSelection().removeAllRanges(); getSelection().addRange(range); }})()"
        ));
        self.browser.press(&[]);
    }

    #[track_caller]
    pub(super) fn saved(&mut self, key: &str, wanted: &str) {
        self.until("document.querySelector('#saved').textContent === 'Saved'");
        assert_eq!(text_of(self, key), wanted);
    }

    #[track_caller]
    pub(super) fn presses(&mut self, name: &str) {
        // The side has buttons of the same kind for each page.
        let find = format!(
            "[...document.querySelectorAll('#main button, [role=menuitem]')].find((it) => (it.ariaLabel ?? it.innerText).trim().startsWith({}))",
            json!(name)
        );
        self.until(&format!("{find} && !{find}.disabled"));
        self.run(&format!("{find}.focus()"));
        self.browser.press(&["Enter"]);
    }

    /// The page asks for nothing by itself here, or it does. In the first case the yes is one press away, in "···".
    #[track_caller]
    pub(super) fn wants_to_say_yes(&mut self) {
        // What the menu has comes with the answer about the yes.
        self.until("document.querySelector('.cs') !== null");
        for _ in 0..20 {
            if self.run("[...document.querySelectorAll('.asks button')].some((it) => it.innerText === 'Yes, take it')") == true {
                return;
            }
            self.run("document.querySelector('#bar button[aria-label=More]').focus()");
            self.browser.press(&["Enter"]);
            self.until("document.querySelector('[role=menuitem]') !== null");
            if self.run("[...document.querySelectorAll('[role=menuitem]')].some((it) => it.innerText.startsWith('Say yes to this page'))") == true {
                self.presses("Say yes to this page");
                self.sees("Yes, take it");
                return;
            }
            self.browser.press(&["Escape"]);
            self.until("document.querySelector('[role=menuitem]') === null");
        }
        panic!("nobody can say yes here");
    }

    /// The words are chosen, and the bar above them has what one can do with them.
    #[track_caller]
    pub(super) fn begins_a_comment(&mut self) {
        self.until("[...document.querySelectorAll('#bubble:not([hidden]) button')].some((it) => it.innerText === 'Comment')");
        self.run("[...document.querySelectorAll('#bubble button')].find((it) => it.innerText === 'Comment').click()");
    }

    #[track_caller]
    pub(super) fn sees(&mut self, words: &str) {
        self.until(&format!("document.querySelector('#main').innerText.includes({})", json!(words)));
    }
}

#[test]
#[ignore = "it needs a browser"]
fn a_person_writes_where_they_read() {
    let mut tab = a_tea();
    tab.opens("teas/green");
    let heard = tab.browser.heard();
    for wanted in [
        "heading \"Green tea\" level=1",
        "textbox \"Title\"",
        "textbox \"Text of the page\"",
        "region \"Properties\"",
        "button \"Price of Green tea: 3.20\"",
        "button \"Favourite\"",
        "button \"Show or hide the panel\" expanded=false",
        "button \"More\" hasPopup=\"menu\" expanded=false",
    ] {
        has(&heard, wanted);
    }
    // How the page looks is drawn, and is no row. It stays in the text.
    assert_eq!(tab.run("document.querySelectorAll('.prop').length"), 1);
    assert_eq!(
        tab.run(&format!("{TEXT}.innerText.includes('Green tea')")),
        false,
        "the title stands there once"
    );
    tab.cursor_behind("Mild and light.");
    tab.browser.write(" Good");
    let after = PAGE.replace("light.", "light. Good");
    tab.saved("teas/green", &after);
    assert_eq!(tab.run("window.broken"), json!([]));

    // The title, and with Enter on to the text. Both go in one save.
    tab.run("document.querySelector('#title').select()");
    tab.browser.write("Sencha");
    tab.browser.press(&["Enter"]);
    assert_eq!(tab.run(&format!("document.activeElement === {TEXT}")), true);
    tab.saved("teas/green", &after.replace("# Green tea", "# Sencha"));
    tab.until("document.title === 'Sencha · Factkeep'");
    let version = version_of(&tab, "teas/green");
    assert_eq!(version, 3, "each of the two is one save");
    // It is the same page after a reload.
    tab.opens("teas/green");
    assert_eq!(tab.run("document.querySelector('#title').value"), "Sencha");
    tab.ends_clean();
}

#[test]
#[ignore = "it needs a browser"]
fn what_others_write_comes_in_and_the_cursor_stays() {
    let mut tab = a_tea();
    tab.opens("teas/green");
    tab.cursor_behind("Mild and light.");
    others_write(&tab, "teas/green", &PAGE.replace("Keep it dry.", "Keep it cold."));
    tab.until(&format!("{TEXT}.innerText.includes('Keep it cold.')"));
    assert_eq!(tab.run("document.querySelector('#doc .came')?.textContent"), "Keep it cold.");
    tab.browser.write(" Yes");
    tab.saved("teas/green", &PAGE.replace("dry", "cold").replace("light.", "light. Yes"));
    // "Undo" takes back one's own words, and never those of others.
    tab.browser.press(&["Mod+z"]);
    tab.saved("teas/green", &PAGE.replace("dry", "cold"));
    tab.ends_clean();
}

#[test]
#[ignore = "it needs a browser"]
fn a_value_above_the_text_changes_with_a_press_on_it() {
    let mut tab = a_tea();
    tab.opens("teas/green");
    tab.presses("Price of Green tea");
    tab.until("document.activeElement.matches('.prop input')");
    tab.browser.press(&["Mod+a"]);
    tab.browser.write("4.10");
    tab.browser.press(&["Enter"]);
    tab.until("document.activeElement.ariaLabel === 'Price of Green tea: 4.10'");
    assert_eq!(text_of(&tab, "teas/green"), PAGE.replace("3.20", "4.10"), "every other letter stays");
    // The text is still the one that a person can go on in.
    tab.cursor_behind("Keep it dry.");
    tab.browser.write(" Really.");
    tab.saved("teas/green", &PAGE.replace("3.20", "4.10").replace("dry.", "dry. Really."));
    tab.ends_clean();
}

/// The button goes from above the title onto the picture and back, and the keyboard goes with it.
#[test]
#[ignore = "it needs a browser"]
fn a_page_gets_a_cover_and_loses_it() {
    let mut tab = a_tea();
    tab.opens("teas/green");
    tab.presses("Add a cover");
    let heard = tab.browser.heard();
    for name in ["Shelf", "Field", "Stripes", "Sea", "Dots"] {
        has(&heard, &format!("menuitem \"{name}\""));
    }
    assert!(!heard.iter().any(|line| line.contains("No cover")), "{heard:#?}");
    tab.browser.press(&["ArrowDown", "Enter"]);
    tab.until("document.activeElement.innerText === 'Change cover'");
    has(&tab.browser.heard(), "\"Green hills\"");
    assert_eq!(text_of(&tab, "teas/green"), PAGE.replace("icon: leaf\n", "icon: leaf\ncover: field\n"));
    // As high as in the design, and the sign stands half over its edge.
    let at = "(() => { const [picture, sign] = ['.cover', '#page .pic'].map((it) => document.querySelector(it).getBoundingClientRect()); return [picture.height, picture.bottom - sign.top].map(Math.round) })()";
    sized(&mut tab.browser, 1130, 900);
    assert_eq!(tab.run(at), json!([170, 32]));
    can_be_read(&mut tab);
    // Escape changes nothing, and the keyboard is back on the button.
    tab.browser.press(&["Enter"]);
    has(&tab.browser.heard(), "menuitem \"Field, chosen\"");
    tab.browser.press(&["Escape"]);
    tab.until("!document.querySelector('.menu') && document.activeElement.innerText === 'Change cover'");
    assert_eq!(version_of(&tab, "teas/green"), 2);
    tab.presses("Remove");
    tab.until("!document.querySelector('.cover') && document.activeElement.innerText === 'Add a cover'");
    assert_eq!(text_of(&tab, "teas/green"), PAGE.replace("icon: leaf\n", "icon: leaf\ncover:\n"));
    tab.ends_clean();
}

/// The same tile stands at the side, and a colour alone keeps the sign that was seen.
#[test]
#[ignore = "it needs a browser"]
fn a_page_gets_another_sign_and_a_colour() {
    let mut tab = a_tea();
    tab.opens("teas/green");
    tab.presses("Change the icon");
    let heard = tab.browser.heard();
    for one in ["group \"Icon\"", "menuitem \"Leaf, chosen\"", "group \"Colour\"", "menuitem \"Red\""] {
        has(&heard, one);
    }
    can_be_read(&mut tab);
    tab.presses("Cup");
    let sign = |tone: &str| {
        format!("document.activeElement.matches('button.pic{tone}') && !document.querySelector('.menu')")
    };
    tab.until(&sign(""));
    assert_eq!(text_of(&tab, "teas/green"), PAGE.replace("icon: leaf", "icon: cup"));
    tab.browser.press(&["Enter"]);
    tab.presses("Red");
    tab.until(&sign(".tone-red"));
    assert_eq!(text_of(&tab, "teas/green"), PAGE.replace("icon: leaf\n", "icon: cup\ncolor: red\n"));
    // Neither is a property.
    assert_eq!(tab.run("document.querySelectorAll('#main .prop').length"), 1);
    tab.browser.press(&["Enter", "Escape"]);
    tab.until(&sign(".tone-red"));
    assert_eq!(version_of(&tab, "teas/green"), 3);
    tab.ends_clean();
}

/// A part that opens and a box are written with the menu, and stand in the page as others write them. Looking changes
/// nothing.
#[test]
#[ignore = "it needs a browser"]
fn a_part_that_opens_and_a_box() {
    let mut tab = a_tea();
    tab.opens("teas/green");
    tab.run("(() => { const range = getSelection(); range.selectAllChildren(document.querySelector('#doc [contenteditable=true] p')); range.collapseToEnd() })()");
    tab.browser.press(&["Enter"]);
    tab.browser.write("/tog");
    tab.until("document.querySelector('#sug [aria-selected=true]')?.innerText.startsWith('Toggle')");
    tab.browser.press(&["Enter"]);
    tab.browser.write("Hours");
    tab.browser.press(&["Enter"]);
    tab.browser.write("9 to 5");
    tab.browser.press(&["Enter", "Enter"]);
    tab.browser.write("/call");
    tab.until("document.querySelector('#sug [aria-selected=true]')?.innerText.startsWith('Callout')");
    tab.browser.press(&["Enter"]);
    tab.browser.write("Not too hot.");
    let written = "light.\n\n> [!note]- Hours\n> 9 to 5\n\n> [!note|grey]\n> Not too hot.";
    tab.saved("teas/green", &PAGE.replace("light.", written));
    let saved = version_of(&tab, "teas/green");
    tab.run("location.reload()");
    tab.until("document.querySelector('#doc [contenteditable=true] [data-type=details]')");
    // It is closed as it is written. The button says so, and a press shows what is inside.
    let is_seen = "!!document.querySelector('#doc [data-type=details] p').offsetParent";
    assert_eq!(tab.run(is_seen), false);
    let heard = tab.browser.heard();
    has(&heard, "button \"What is inside\"");
    has(&heard, "note \"Note\"");
    tab.presses("What is inside");
    tab.until(is_seen);
    assert_eq!(tab.run("document.querySelector('#doc [data-type=details] button').ariaExpanded"), "true");
    can_be_read(&mut tab);
    assert_eq!(version_of(&tab, "teas/green"), saved);
    tab.ends_clean();
}

/// How it is shown is no part of the page, so it gets no version for it. Locked, it can only be read until it is unlocked.
#[test]
#[ignore = "it needs a browser"]
fn a_page_is_shown_another_way_and_locked() {
    let mut tab = a_tea();
    tab.opens("teas/green");
    let more = "document.querySelector('#main button[aria-label=\"More\"]').click()";
    for (name, class) in [("Serif", "serif"), ("Full width", "wide"), ("Small text", "small")] {
        tab.run(more);
        tab.presses(name);
        tab.until(&format!("document.querySelector('#page').matches('.{class}')"));
    }
    tab.run("(() => { const range = getSelection(); range.selectAllChildren(document.querySelector('#doc [contenteditable=true] p')); range.collapseToEnd() })()");
    tab.browser.write(" Good.");
    // The words that were not saved yet are not lost by the lock.
    tab.run(more);
    tab.presses("Lock the page");
    tab.until(
        "!document.querySelector('#doc [contenteditable=true]') && document.querySelector('#title').readOnly",
    );
    tab.until("document.querySelector('#doc').innerText.includes('Mild and light. Good.')");
    assert_eq!(text_of(&tab, "teas/green"), PAGE.replace("light.", "light. Good."));
    assert_eq!(version_of(&tab, "teas/green"), 2);
    let gone = "[...document.querySelectorAll('#main button')].filter((it) => /cover|property|icon/i.test(it.innerText + it.ariaLabel)).length";
    assert_eq!(tab.run(gone), 0);
    tab.run(more);
    tab.presses("Lock the page");
    tab.until(
        "document.querySelector('#doc [contenteditable=true]') && !document.querySelector('#title').readOnly",
    );
    tab.ends_clean();
}

/// The folder says that its pages have it, and no page changes until it gets a value.
#[test]
#[ignore = "it needs a browser"]
fn a_new_property_gets_a_kind_a_name_and_a_value() {
    let mut tab = a_tea();
    tab.opens("teas/green");
    tab.presses("Add a property");
    has(&tab.browser.heard(), "menuitem \"Number\"");
    tab.presses("Number");
    tab.until("document.activeElement.ariaLabel === 'Name of the new property' && document.activeElement.value === 'Number'");
    // A name that is there already is refused, and the words stay.
    tab.browser.write("price");
    tab.browser.press(&["Enter"]);
    tab.sees("This name is taken.");
    assert_eq!(tab.run("document.activeElement.value"), "price");
    tab.browser.press(&["Mod+a"]);
    tab.browser.write("Left");
    tab.browser.press(&["Enter"]);
    tab.until("document.activeElement.ariaLabel?.startsWith('Left of Green tea')");
    assert_eq!((text_of(&tab, "teas/green").as_str(), version_of(&tab, "teas/green")), (PAGE, 1));
    tab.browser.press(&["Enter"]);
    tab.until("document.activeElement.matches('.prop .value input')");
    tab.browser.write("20");
    tab.browser.press(&["Enter"]);
    tab.until("document.activeElement.ariaLabel === 'Left of Green tea: 20'");
    assert_eq!(text_of(&tab, "teas/green"), PAGE.replace("icon: leaf\n", "icon: leaf\nLeft: 20\n"));
    // Now its folder knows it too, with its kind.
    let known = |tab: &Tab| {
        let rows = tab.post("/v1/ask/rows", &json!({"in": "teas"}));
        let left = rows["columns"].as_array().unwrap().iter().find(|one| one["name"] == "Left").cloned();
        left.is_some_and(|left| {
            left["kind"] == "number" && !left["id"].as_str().unwrap().starts_with("field:")
        })
    };
    let begun = std::time::Instant::now();
    while !known(&tab) {
        assert!(begun.elapsed() < crate::client::WAIT / 4, "the folder does not know the new property");
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    // Escape makes nothing.
    tab.presses("Add a property");
    tab.presses("Text");
    tab.until("document.activeElement.ariaLabel === 'Name of the new property'");
    tab.browser.press(&["Escape"]);
    tab.until(
        "!document.querySelector('.prop input') && document.activeElement.innerText === 'Add a property'",
    );
    tab.ends_clean();
}

#[test]
#[ignore = "it needs a browser"]
fn the_first_words_make_the_page() {
    let mut tab = a_tea();
    // The place is there, because a page lies in it. Nobody has written in it yet.
    tab.opens("teas");
    tab.sees("Green tea");
    tab.run(&format!("{TEXT}.focus()"));
    tab.browser.write("All our teas");
    tab.until("document.querySelector('#saved').textContent === 'Saved'");
    // The cursor stays where it was while the page is made.
    tab.until("document.querySelector('[aria-label=Favourite]') !== null");
    tab.browser.write(" are here");
    tab.saved("teas", "All our teas are here\n");
    assert_eq!(tab.run("document.querySelector('#title').value"), "Teas");
    tab.ends_clean();
}

/// Scenario: page-editing: A person says no to a page
/// Scenario: page-editing: Nothing waits
#[test]
#[ignore = "it needs a browser"]
fn a_person_says_yes_or_no_to_what_they_read() {
    let mut tab = a_tea();
    let said = |tab: &Tab, act: &str, saw: u64| {
        tab.post("/v1/team/review", &json!({"key": "teas/green", "saw": saw, "act": act}));
    };
    said(&tab, "approve", 1);
    tab.opens("teas/green");
    tab.sees("Approved by Ana");
    others_write(&tab, "teas/green", &PAGE.replace("Mild", "Strong").replace("3.20", "9.90"));
    tab.sees("after you approved it");
    has(&tab.browser.heard(), "note \"Look again\"");
    tab.presses("See what changed");
    tab.until("document.querySelector('.asks .diff').innerText.includes('Strong')");
    let same = "document.querySelector('.asks .diff').innerText.includes('Keep it dry')";
    assert_eq!(tab.run(same), false, "only what changed stands there");
    tab.sees("was 3.20, changed");
    can_be_read(&mut tab);
    tab.presses("No");
    tab.until("document.activeElement.ariaLabel === 'What is wrong?'");
    // Without a reason nobody can mend it.
    tab.presses("Say no");
    tab.sees("Say what is wrong first");
    tab.browser.write("It is mild.");
    tab.presses("Say no");
    tab.sees("said no to this version.");
    tab.sees("It is mild.");
    assert_eq!(
        tab.run("document.querySelector('#main').innerText.includes('sys/')"),
        false,
        "no inner address"
    );

    // Now a yes, to the version that stands there. Ben wrote it while the page was open, so it has to be read first.
    // Nobody asks for one after a no, so it is in the menu.
    tab.wants_to_say_yes();
    assert_eq!(tab.run("[...document.querySelectorAll('.asks button')].find((it) => it.innerText === 'Yes, take it')?.disabled ?? true"), true);
    tab.presses("I read it");
    tab.presses("Yes, take it");
    tab.sees("Approved by Ana");
    assert_eq!(tab.run("document.querySelector('.asks')"), Value::Null);
    // A comment is about the words that were chosen.
    tab.run(&format!(
        "(() => {{ const words = [...{TEXT}.children].find((it) => it.textContent.startsWith('Strong')).firstChild; getSelection().setBaseAndExtent(words, 0, words, 6); }})()"
    ));
    tab.browser.press(&[]);
    tab.begins_a_comment();
    tab.until("document.activeElement.ariaLabel === 'Comment on these words'");
    tab.browser.write("Who says so?");
    tab.browser.press(&["Enter"]);
    // The reason of the no is one too.
    let open = |many: usize| format!("document.querySelector('.cb').ariaLabel === 'Comments, {many} open'");
    tab.until(&open(2));
    tab.until("document.querySelector('.menu .th')?.innerText.includes('Who says so?')");
    tab.until("CSS.highlights.get('comment')?.size === 1");
    // Whoever wrote it goes on in the thread, and the panel leads to resolved ones.
    tab.until("document.activeElement.ariaLabel === 'Reply'");
    tab.browser.write("Ben does");
    tab.browser.press(&["Enter"]);
    tab.until("document.querySelectorAll('.menu .cl').length === 2");
    tab.run("document.querySelector('.menu [aria-label=Resolve]').click()");
    tab.until(&open(1));
    tab.until("(CSS.highlights.get('comment')?.size ?? 0) === 0");
    tab.run("document.querySelector('.cb').click()");
    tab.until("document.querySelector('#pan .rs summary')?.innerText === '1 resolved'");
    tab.run("document.querySelector('#pan .rs').open = true");
    tab.presses("Open again");
    tab.until(&open(2));
    tab.run("document.querySelector('.cb').click()");
    tab.ends_clean();
}

/// Scenario: page-editing: A page is moved to the trash by hand
#[test]
#[ignore = "it needs a browser"]
fn an_older_version_and_a_page_in_the_trash_come_back() {
    let mut tab = a_tea();
    others_write(&tab, "teas/green", &PAGE.replace("Mild", "Strong"));
    // One press on a line of the history leads there, and the way back to the page of now.
    tab.opens("teas/green");
    tab.run("document.querySelector('#bar [aria-controls=pan]').focus()");
    tab.browser.press(&["Enter"]);
    tab.presses("History");
    tab.until("document.querySelectorAll('#pan a.v').length === 2 && document.querySelector('#pan time').title !== ''");
    tab.run("[...document.querySelectorAll('#pan a.v')].at(-1).focus()");
    tab.browser.press(&["Enter"]);
    tab.sees("This is how the page was then.");
    tab.sees("Mild and light.");
    tab.run("history.back()");
    tab.until(&format!("{TEXT}?.innerText.includes('Strong')"));
    tab.go("/pages?in=teas%2Fgreen&v=1", "document.querySelector('.old') !== null");
    tab.sees("This is how the page was then.");
    tab.sees("Mild and light.");
    assert_eq!(tab.run(TEXT), Value::Null, "nobody writes in the past");
    tab.presses("Bring this one back");
    tab.until(&format!("{TEXT}?.innerText.includes('Mild')"));
    // All of its parts are written anew, so the line between two of them is the usual one.
    let anew = PAGE.replace("---\n# ", "---\n\n# ");
    assert_eq!((text_of(&tab, "teas/green"), version_of(&tab, "teas/green")), (anew.clone(), 3));

    tab.presses("More");
    tab.presses("Move to the trash");
    tab.sees("This page is in the trash. Ana put it there,");
    assert_ne!(tab.run("document.querySelector('.banner time').title"), "", "and the whole time");
    assert_eq!(tab.run(TEXT), Value::Null);
    tab.presses("Bring it back");
    tab.until(&format!("{TEXT}?.innerText.includes('Mild')"));
    tab.presses("More");
    tab.presses("Duplicate");
    tab.until("document.querySelector('#title').value === 'Green tea copy'");
    assert_eq!(text_of(&tab, "teas/green-copy"), anew.replace("# Green tea", "# Green tea copy"));
    tab.ends_clean();
}

#[test]
#[ignore = "it needs a browser"]
fn who_only_reads_gets_the_same_page_without_a_box() {
    let mut tab = a_tea();
    let reader = tab.door.folder().key(&tab.space(), "people/cy", "read").1;
    tab.door.sign_in_with(&reader);
    tab.go("/pages?in=teas%2Fgreen", "document.querySelector('#doc') !== null");
    tab.sees("Mild and light.");
    assert_eq!(tab.run("[document.querySelectorAll('[contenteditable=true]').length, document.querySelector('#title').readOnly, document.querySelectorAll('.prop .value .held').length]"), json!([0, true, 0]));
    tab.ends_clean();
}

/// Scenario: web-pages: To name somebody asks them
#[test]
#[ignore = "it needs a browser"]
fn a_name_begun_before_the_list_is_there_is_offered_when_it_comes() {
    let mut tab = a_tea();
    tab.door.folder().key(&tab.space(), "people/ben", "work");
    tab.go("/today", "document.querySelector('#side a[href*=\"teas\"]')");
    tab.run("window.held = new Promise((done) => { window.letGo = done; }); { const old = window.fetch; window.fetch = async (to, how) => { const it = await old(to, how); if (String(to?.url ?? to).includes('/v1/members')) await window.held; return it; }; } 0");
    // In the same window, or what holds the list back is gone.
    tab.run("history.pushState(null, '', location.pathname.replace('/today', '/pages/teas/green')); dispatchEvent(new PopStateEvent('popstate')); 0");
    let line = "document.querySelector('[aria-label=\"Add a comment\"]')";
    tab.until(&format!("{line} !== null"));
    tab.run(&format!("{line}.focus()"));
    tab.browser.write("@be");
    tab.until(&format!("{line}.value === '@be'"));
    assert_eq!(tab.run("document.querySelector('.ats')"), Value::Null);
    tab.run("window.letGo(); 0");
    tab.until("document.querySelector('.ats')?.innerText.includes('Ben')");
    tab.browser.press(&["Enter"]);
    tab.until(&format!("{line}.value === '@Ben '"));
    tab.ends_clean();
}

/// The first agent that is asked is here, and answers as a real one does.
/// Scenario: page-questions: A person asks
/// Scenario: page-questions: It goes into the page
/// Scenario: page-questions: It becomes work
#[test]
#[ignore = "it needs a browser"]
fn a_person_asks_in_a_comment_and_uses_the_answer() {
    let mut tab = a_tea();
    let writer = tab.door.folder().key(&tab.space(), "agents/writer", "work").1;
    tab.handbook("agents/writer", "Writes short texts.", "place = \"writes\"\nwindow = true\n", true);
    tab.post_as(&writer, "/v1/team/inbox", &json!({}));
    tab.opens("teas/green");
    let line = "document.querySelector('[aria-label=\"Add a comment\"]')";
    tab.until(&format!("{line} !== null"));
    has(&tab.browser.heard(), "\"Add a comment\"");
    tab.run(&format!("{line}.focus()"));
    // An @ lists whom one can ask. Escape leaves it as it is written, and a choice puts the name there.
    let listed = "document.querySelector('.ats')?.innerText.includes('writer')";
    tab.browser.write("@");
    tab.until(listed);
    tab.browser.press(&["Escape"]);
    tab.until(&format!("!document.querySelector('.ats') && {line}.value === '@'"));
    tab.browser.press(&["Backspace"]);
    tab.browser.write("@wr");
    tab.until(listed);
    tab.browser.press(&["Enter"]);
    tab.until(&format!("!document.querySelector('.ats') && {line}.value === '@writer '"));
    tab.browser.write("Is it mild?");
    tab.browser.press(&["Enter"]);
    tab.sees("Nobody has answered yet. It stays here.");
    assert_eq!(tab.run(&format!("{line}.value")), "");
    let held = tab.post_as(&writer, "/v1/team/claim", &json!({}))["held"].clone();
    tab.sees("writer reads the page");
    let source = json!([{"key": "teas/green", "version": 1}]);
    tab.post_as(
        &writer,
        "/v1/team/reply",
        &json!({"held": held, "text": "Yes, it is **mild**.", "rests_on": source}),
    );
    tab.sees("Yes, it is mild.");
    can_be_read(&mut tab);
    assert_eq!(tab.run("document.querySelector('.cs .cl strong').textContent"), "mild");

    // Someone is faster, just when the answer goes out. It does not go into a page that nobody here has read.
    tab.run("{ const old = window.fetch; window.fetch = async (to, how) => { while (window.waits && String(to?.url ?? to).includes('/api/page/keep')) await new Promise((done) => setTimeout(done, 20)); return old(to, how); }; } window.waits = true");
    tab.presses("What to do with this answer");
    tab.presses("Put it in the page");
    let faster = PAGE.replace("Keep it dry", "Keep it cool");
    others_write(&tab, "teas/green", &faster);
    tab.until(&format!("{TEXT}.innerText.includes('Keep it cool')"));
    tab.run("window.waits = false");
    tab.until("document.body.innerText.includes('or this question changed since you looked at it')");
    assert_eq!(text_of(&tab, "teas/green"), faster);
    tab.presses("What to do with this answer");
    tab.presses("Put it in the page");
    tab.sees("It stands in the page now.");
    tab.until(&format!("{TEXT}.innerText.includes('Yes, it is mild.')"));
    assert!(text_of(&tab, "teas/green").starts_with(&faster), "all that stood there stays");

    tab.presses("What to do with this answer");
    tab.until("document.querySelector('[role=menuitem]') !== null");
    let put = "[...document.querySelectorAll('[role=menuitem]')].some((it) => it.innerText === 'Put it in the page')";
    assert_eq!(tab.run(put), false, "once is enough");
    tab.presses("Make it work for someone");
    tab.until("document.activeElement.ariaLabel === 'What to do'");
    tab.browser.write("Say it on the sign");
    tab.presses("Give it");
    tab.sees("Work that came of it: Say it on the sign");
    tab.run(
        "[...document.querySelectorAll('.cs a')].find((it) => it.innerText === 'Say it on the sign').focus()",
    );
    tab.browser.press(&["Enter"]);
    tab.until("document.querySelector('#main [aria-label=\"Needs your yes\"]')?.checked");
    tab.run("history.back()");
    tab.sees("Work that came of it");
    tab.presses("Resolve");
    tab.until("document.querySelector('.cs .th') === null");
    tab.ends_clean();
}

/// The file of the editor does not come. All else does.
#[test]
#[ignore = "it needs a browser"]
fn without_the_editor_the_page_is_read_and_gets_its_yes() {
    let mut tab = a_tea();
    let writer = tab.door.folder().key(&tab.space(), "agents/writer", "work").1;
    tab.post("/v1/team/review", &json!({"key": "teas/green", "saw": 1, "act": "approve"}));
    let page = json!({"key": "teas/green", "saw": 1, "artifact": {"_artifact": {"title": "Green tea", "body": {"markdown": PAGE.replace("Mild", "Strong")}}}});
    tab.post_as(&writer, "/v1/team/push", &json!({"artifacts": [page]}));
    tab.browser.call("Network.enable", &json!({}));
    tab.browser.call("Network.setBlockedURLs", &json!({"urls": ["*/built/editor-*"]}));
    tab.go("/pages?in=teas%2Fgreen", "document.querySelector('#main [role=alert]') !== null");
    tab.sees("This page can only be read now.");
    tab.sees("Strong and light.");
    tab.sees("after you approved it");
    assert_eq!(tab.run(TEXT), Value::Null);
    tab.presses("See what changed");
    tab.sees("Mild");
    tab.presses("Yes, take it");
    tab.sees("Approved by Ana");
    tab.ends_clean();
}

/// Writes pictures to lay beside the design. It judges nothing.
#[test]
#[ignore = "it writes pictures for a person"]
fn pictures_of_a_page() {
    let Ok(folder) = std::env::var("FACTKEEP_PICTURES") else { return };
    let (mut tab, address) = Tab::in_a_new_space("Tea shop");
    let writer = tab.door.folder().key(&address, "agents/buyer", "work").1;
    tab.handbook("agents/buyer", "Buys what runs out.", "place = \"writes\"\nwindow = true\n", true);
    tab.post_as(&writer, "/v1/team/inbox", &json!({}));
    let text = |price: &str, words: &str| {
        format!(
            "---\nicon: cup\nstock: Low\nprice: {price}\nleft: 20\nshelf:\n---\n\n# Milk\n\n{words}\n\n## Where it stands\n\n- The cold shelf\n- [ ] Turn the labels to the front\n\n> Ask before you order more than 40.\n"
        )
    };
    let milk = |saw: Option<u64>, text: &str| json!({"artifacts": [{"key": "products/milk", "saw": saw, "artifact": {"_artifact": {"title": "Milk", "body": {"markdown": text}}}}]});
    tab.post("/v1/team/push", &milk(None, &text("1.40", "Whole milk in bottles of one litre.")));
    let looks = [("wide", 1130, "light"), ("phone", 375, "light"), ("dark", 1130, "dark")];
    let ready = format!("{TEXT} && document.querySelector('.cs input')");
    let all = |tab: &mut Tab, name: &str, open: &str| {
        for (look, width, scheme) in looks {
            sized(&mut tab.browser, width, 1200);
            let wanted = json!({"features": [{"name": "prefers-color-scheme", "value": scheme}]});
            tab.browser.call("Emulation.setEmulatedMedia", &wanted);
            super::frame::shot(tab, &folder, name, look, "/pages?in=products%2Fmilk", &ready, open);
        }
    };
    all(&mut tab, "page-new", "0");
    tab.post("/v1/team/review", &json!({"key": "products/milk", "saw": 1, "act": "approve"}));
    all(&mut tab, "page-approved", "0");
    tab.post_as(
        &writer,
        "/v1/team/push",
        &milk(Some(1), &text("1.50", "Whole milk in bottles of half a litre.")),
    );
    let asks = json!({"page": {"key": "products/milk", "version": 2}, "for": "agents/buyer", "question": "Does it run out?"});
    tab.post("/v1/team/ask_page", &asks);
    let held = tab.post_as(&writer, "/v1/team/claim", &json!({}))["held"].clone();
    let source = json!([{"key": "products/milk", "version": 2}]);
    tab.post_as(
        &writer,
        "/v1/team/reply",
        &json!({"held": held, "text": "Yes, on Friday.", "rests_on": source}),
    );
    all(
        &mut tab,
        "page-look-again",
        "[...document.querySelectorAll('.asks button')].find((it) => it.innerText === 'See what changed')?.click()",
    );
}

/// The server cannot be reached while a person writes. The page says so, and nothing that was typed is lost or stands
/// twice, also if the server saved it and only its answer got lost.
/// Scenario: page-editing: The connection is lost
#[test]
#[ignore = "it needs a browser"]
fn words_wait_until_the_server_is_back() {
    let mut tab = a_tea();
    tab.opens("teas/green");
    tab.run("{ const old = window.fetch; window.fetch = async (to, how) => { const is = String(to?.url ?? to).includes('/api/page/save'); if (is && window.away === 'all') throw new TypeError('gone'); const it = await old(to, how); if (is && window.away === 'answer') { window.away = ''; throw new TypeError('gone'); } return it; }; } window.away = 'all'");
    tab.cursor_behind("Mild and light.");
    tab.browser.write(" Fine");
    tab.sees("Your last words are not saved yet, because no answer came.");
    can_be_read(&mut tab);
    let asked = "!window.dispatchEvent(new Event('beforeunload', { cancelable: true }))";
    assert_eq!(tab.run(asked), true, "the browser asks before the tab closes");
    tab.browser.write(" now.");
    assert_eq!(tab.run(&format!("{TEXT}.innerText.includes('Mild and light. Fine now.')")), true);
    // The next try arrives, and only its answer is lost.
    tab.run("window.away = 'answer'");
    tab.until("window.away === ''");
    tab.saved("teas/green", &PAGE.replace("Mild and light.", "Mild and light. Fine now."));
    tab.until(&format!("!{asked}"));
    tab.ends_clean();
}
