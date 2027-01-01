//! The frame of the app, the page of a space, and the people and agents in it: with real keys, on a real server. What a
//! program can hold about them is held here: name, role and state, what is said when something changes, the order of the
//! keyboard, and where it is afterwards. Nobody has listened to it with a screen reader, and Safari was not tried.

use std::sync::mpsc;
use std::time::Instant;

use serde_json::{Value, json};

use super::browser::Browser;
use super::door::Door;
use super::parts::{READ, has, sized};
use crate::client::WAIT;
use crate::team::keep;

/// The words of what has the keyboard.
const HERE: &str = "document.activeElement.ariaLabel || document.activeElement.textContent.trim() || document.activeElement.placeholder || ''";
/// It stands before everything else, so it hears of each broken rule of the page and of each error that nobody caught.
const COUNT: &str = "window.broken = []; for (const [on, name] of [[document, 'securitypolicyviolation'], [window, 'error'], [window, 'unhandledrejection']]) \
                     on.addEventListener(name, (event) => window.broken.push(`${name}: ${event.effectiveDirective ?? event.message ?? event.reason}`));";

/// A browser on the pages of a space, and the server behind it.
pub(super) struct Tab {
    pub(super) browser: Browser,
    pub(super) door: Door,
    /// Of the one who looks after the space.
    pub(super) key: String,
}

impl Tab {
    pub(super) fn new() -> Self {
        let door = Door::open(mpsc::channel().0);
        let key = door.key_of("people/ana").to_owned();
        let mut browser = Browser::open("about:blank", true);
        browser.call("Page.enable", &json!({}));
        // As on a phone and on most computers: they take no room.
        browser.call("Emulation.setScrollbarsHidden", &json!({"hidden": true}));
        browser.call("Page.addScriptToEvaluateOnNewDocument", &json!({"source": COUNT}));
        sized(&mut browser, 1130, 900);
        Self { browser, door, key }
    }

    /// In a new space with this name, made by Ana.
    pub(super) fn in_a_new_space(name: &str) -> (Self, String) {
        let mut tab = Self::new();
        let made = tab.post("/v1/spaces", &json!({"name": name}));
        made["secret"].as_str().unwrap().clone_into(&mut tab.key);
        tab.door.sign_in_with(&tab.key);
        let address = {
            let server = tab.door.server();
            let me = server.as_ref().unwrap().with(&tab.key, "GET", "/v1/me", b"").is(200).json();
            me["workspace"].as_str().unwrap().to_owned()
        };
        (tab, address)
    }

    #[track_caller]
    pub(super) fn post(&self, path: &str, body: &Value) -> Value {
        self.post_as(&self.key, path, body)
    }

    #[track_caller]
    pub(super) fn post_as(&self, key: &str, path: &str, body: &Value) -> Value {
        let server = self.door.server();
        let server = server.as_ref().unwrap();
        server.post(key, path, body).is(200).json()
    }

    #[track_caller]
    pub(super) fn get(&self, path: &str) -> Value {
        let server = self.door.server();
        server.as_ref().unwrap().with(&self.key, "GET", path, b"").is(200).json()
    }

    #[track_caller]
    pub(super) fn page(&self, key: &str, title: &str, icon: &str) {
        let text = format!("---\nicon: {icon}\n---\n\n# {title}\n\nWords about {title}.\n");
        let page =
            json!({"key": key, "artifact": {"_artifact": {"title": title, "body": {"markdown": text}}}});
        self.post("/v1/team/push", &json!({"artifacts": [page]}));
    }

    #[track_caller]
    pub(super) fn handbook(&self, agent: &str, job: &str, seat: &str, is_approved: bool) {
        let files = {
            let server = self.door.server();
            let server = server.as_ref().unwrap();
            let role = format!("# Role\n\n{job}\n");
            json!({"AGENTS.md": keep(server, &self.key, &role), "agent.toml": keep(server, &self.key, seat)})
        };
        let page = json!({"key": agent, "artifact": {"_artifact": {"title": agent.trim_start_matches("agents/"), "body": {"folder": files}}}});
        self.post("/v1/team/push", &json!({"artifacts": [page]}));
        if is_approved {
            self.post("/v1/team/review", &json!({"key": agent, "saw": 1, "act": "approve"}));
        }
    }

    /// What admin suggests from the folder of the shop, and after a yes its pages.
    #[track_caller]
    pub(super) fn folder(&self, address: &str, is_approved: bool) -> String {
        let admin = self.door.folder().key(address, "agents/admin", "work").1;
        let parts = json!([{"path": "buying", "to": "buying", "files": 1}]);
        let rule = json!({"_folder": {"kept_by": "agents/admin", "parts": parts}});
        let server = self.door.server();
        let server = server.as_ref().unwrap();
        server.write(&admin, "sys/folders/shop", &rule, "proposed").is(200);
        if is_approved {
            let yes = json!({"key": "sys/folders/shop", "saw": 1, "act": "approve"});
            server.post(&self.key, "/v1/team/review", &yes).is(200);
            let text = "# Tea\n\nGreen.\n";
            // Only the very bytes of the file count as brought by the folder.
            let sha = crate::running::sha256(text.as_bytes());
            let from = json!({"folder": "sys/folders/shop", "path": "buying/Tea.md", "sha256": sha});
            let page = json!({"title": "Tea", "body": {"markdown": text}, "from_file": from});
            let push = json!({"artifacts": [{"key": "buying/tea", "artifact": {"_artifact": page}}]});
            server.post(&admin, "/v1/team/push", &push).is(200);
        }
        admin
    }

    #[track_caller]
    fn work(&self, agent: &str, key: &str, title: &str) {
        let task = json!({"name": "work", "title": title, "goal": "Do it.", "for": agent});
        let made = self.post("/v1/team/assign", &json!({"tasks": [task]}));
        self.post_as(key, "/v1/team/claim", &json!({"task": made["tasks"][0]}));
    }

    #[track_caller]
    pub(super) fn go(&mut self, path: &str, wanted: &str) {
        let address = format!("http://{}{path}", self.door.address);
        self.browser.call("Page.navigate", &json!({"url": address}));
        self.until(wanted);
    }

    /// The same with words that are not saved.
    #[track_caller]
    pub(super) fn leaves(&mut self, path: &str, wanted: &str) {
        let address = format!("http://{}{path}", self.door.address);
        self.browser.leaves(&address);
        self.until(wanted);
    }

    /// Waits until this is true in the page.
    #[track_caller]
    pub(super) fn until(&mut self, wanted: &str) {
        let begun = Instant::now();
        // While one page goes and the next one comes, neither can be asked.
        let script = format!("Boolean((() => {{ try {{ return {wanted}; }} catch {{ return false; }} }})())");
        while self.browser.run(&script) != true {
            if begun.elapsed() > WAIT / 4 {
                let words = self.browser.run("document.body.innerText");
                let broken = self.browser.run("window.broken");
                panic!("this never came: {wanted}. The page says: {words}. What broke: {broken}");
            }
            std::thread::sleep(std::time::Duration::from_millis(30));
        }
    }

    pub(super) fn run(&mut self, script: &str) -> Value {
        self.browser.run(script)
    }

    pub(super) fn here(&mut self) -> String {
        self.run(HERE).as_str().unwrap().to_owned()
    }

    /// Goes on with Tab until this has the keyboard, and gives what came before.
    #[track_caller]
    pub(super) fn tab_to(&mut self, wanted: &str) -> Vec<String> {
        let mut before = Vec::new();
        for _ in 0..150 {
            self.browser.press(&["Tab"]);
            let here = self.here();
            if here == wanted {
                return before;
            }
            before.push(here);
        }
        panic!("the keyboard never came to {wanted}, only to {before:#?}");
    }

    #[track_caller]
    pub(super) fn ends_clean(mut self) {
        assert_eq!(self.run("window.broken"), json!([]));
    }
}

/// A list row whose name begins so.
pub(super) fn line(name: &str) -> String {
    format!(
        "[...document.querySelectorAll('#main :is(.lst > li, .news li)')].find((it) => it.innerText.startsWith('{name}'))"
    )
}

const LISTED: &str = "document.querySelectorAll('#side li .go').length > 0";

/// Role, name and state of what stands on each page, as a screen reader is told.
#[test]
#[ignore = "it needs a browser"]
fn the_frame_says_what_each_thing_is() {
    let mut tab = Tab::new();
    tab.page("teas/zhu", "Zhu", "leaf");
    tab.page("shop", "Shop", "cup");
    tab.handbook("agents/writer", "Writes short texts.", "place = \"writes\"\nwindow = true\n", true);
    tab.go("/pages", &format!("{LISTED} && document.querySelector('.people')"));
    let heard = tab.browser.heard();
    for wanted in [
        "navigation \"This space\"",
        "button \"acme\" hasPopup=\"menu\" expanded=false",
        "button \"Search\"",
        "button \"New page\" hasPopup=\"dialog\"",
        "link \"Today\"",
        "link \"Graph\"",
        "heading \"Spaces\" level=2",
        "button \"Pages in Teas\" expanded=true",
        "button \"New page in Pages\"",
        "heading \"Company\" level=2",
        "heading \"Team\" level=2",
        "link \"Members\"",
        "button \"Trash\" hasPopup=\"menu\" expanded=false",
        "button \"Settings\"",
        "button \"Show or hide the list of pages\" expanded=true",
        "navigation \"Where you are\"",
        "main \"\"",
        "heading \"acme\" level=1",
        "list \"Who is here\"",
        "link \"Ana looks after\"",
        "link \"writer , agent, writes\"",
        "link \"Members\"",
        "list \"Pages\"",
        "status \"\" live=\"polite\"",
    ] {
        has(&heard, wanted);
    }
    let marks = "[...document.querySelectorAll('[aria-current=page]')].map((it) => it.textContent)";
    assert_eq!(tab.run(marks), json!(["acme"]), "the end of the way");
    assert_eq!(tab.run("document.title"), "acme · Factkeep");
    let signs = "[...document.querySelectorAll('svg, .glyph, .pic, .mark')].every((one) => one.closest('[aria-hidden=true]'))";
    assert_eq!(tab.run(signs), true);

    tab.go("/people", "document.querySelectorAll('#main .lst > li').length === 6");
    let heard = tab.browser.heard();
    for wanted in [
        "list \"Members\"",
        "link \"Bo\"",
        "button \"Bo sees. Choose what they may do\" hasPopup=\"menu\" expanded=false",
        "link \"writer\"",
        "button \"Invite a person\"",
        "button \"New agent\"",
    ] {
        has(&heard, wanted);
    }
    assert_eq!(
        tab.run(&format!("{}.innerText.split(/\\s*\\n\\s*/)", line("writer"))),
        json!(["writer", "Agent", "Not started yet", "Another", "Writes short texts."])
    );
    let names =
        "[...document.querySelectorAll('#main .lst > li')].map((it) => it.querySelector('a').textContent)";
    assert_eq!(tab.run(names), json!(["Ana", "Bo", "Cy", "Di", "checker", "writer"]));
    tab.ends_clean();
}

/// Scenario: keyboard: The list of keys is right
/// Scenario: keyboard: The panel changes
/// Scenario: keyboard: Nothing is behind the panel
#[test]
#[ignore = "it needs a browser"]
fn the_panel_of_keys_opens_with_the_side_hidden_too() {
    let mut tab = Tab::new();
    tab.page("teas/zhu", "Zhu", "leaf");
    tab.go("/pages", LISTED);
    let keys = "document.querySelector('#keys')?.innerText.includes('Go to') === true";
    // First with the side list, then without it.
    tab.browser.key("?");
    tab.until(keys);
    tab.browser.key("?");
    tab.until(&format!("!({keys})"));
    tab.browser.key("Mod+\\");
    tab.until("!document.getElementById('side')");
    tab.browser.key("?");
    tab.until(keys);
    // Whoever writes only writes.
    tab.browser.key("Mod+k");
    tab.until("document.activeElement?.matches('input')");
    tab.browser.key("?");
    assert_eq!(tab.run("document.activeElement.value"), "?");
    assert_eq!(tab.run(keys), true);
    tab.browser.key("Escape");
    // On a page it has the keys of that page, and all of the page can be scrolled above it.
    tab.go("/pages?in=teas/zhu", "document.querySelector('#title')");
    tab.until("document.querySelector('#keys')?.innerText.includes('Rename')");
    for width in [1200, 375] {
        sized(&mut tab.browser, width, 700);
        let above = "document.querySelector('#scroll').getBoundingClientRect().bottom <= document.querySelector('#keys').getBoundingClientRect().top + 1";
        tab.until(above);
    }
    tab.ends_clean();
}

/// The keyboard goes through the page in the order in which one sees it, and is back where it was after each thing that
/// opened. On another page it begins at the top.
#[test]
#[ignore = "it needs a browser"]
fn the_keyboard_never_gets_lost() {
    let mut tab = Tab::new();
    tab.page("teas/zhu", "Zhu", "leaf");
    tab.go("/pages", &format!("{LISTED} && document.querySelector('.people')"));
    let order = tab.tab_to("Ana looks after");
    let wanted = [
        "acme",
        "Search⌘K",
        "New page",
        "Today",
        "Graph",
        "New page in Pages",
        "Pages in Teas",
        "Teas",
        "More for Teas",
        "New page in Teas",
        "Zhu",
        "More for Zhu",
        "New page in Zhu",
        "Policies",
        "More for Policies",
        "New page in Policies",
        "Mandates",
        "More for Mandates",
        "New mandate",
        "Pages in Kinds",
        "Kinds",
        "Members",
        "Tasks",
        "Journal",
        "Trash",
        "AAna",
        "Settings",
        "Show or hide the list of pages",
        "Back",
        "Forward",
        "Keys",
    ];
    assert_eq!(order, wanted);

    // The menu of the space: it opens, Escape closes it, and the last thing in it is to make a new space.
    tab.run("document.querySelector('#side .space').focus()");
    tab.browser.press(&["Enter"]);
    tab.until("document.querySelectorAll('[role=menuitem]').length >= 4");
    assert_eq!(
        tab.run("[...document.querySelectorAll('[role=menuitem]')].some((it) => it.textContent === 'Add one with a key')"),
        false,
        "a person is not handed a key from the menu"
    );
    has(&tab.browser.heard(), "menuitem \"acme looks after it , chosen\"");
    tab.browser.press(&["ArrowUp"]);
    assert_eq!(tab.here(), "New space");
    tab.browser.press(&["Escape"]);
    assert_eq!(tab.here(), "acme");

    // At the foot is who one is, and there the last thing is to sign out.
    tab.run("document.querySelector('#side .me .go').focus()");
    tab.browser.press(&["Enter"]);
    tab.until("document.querySelectorAll('[role=menuitem]').length === 4");
    tab.browser.press(&["ArrowUp"]);
    assert_eq!(tab.here(), "Sign out");
    tab.browser.press(&["Escape"]);
    assert_eq!(tab.run("document.activeElement.matches('#side .me .go')"), true);
    tab.run("document.querySelector('#side .space').focus()");

    // A branch closes and opens with one key and the keyboard stays there.
    tab.tab_to("Pages in Teas");
    tab.browser.press(&["Enter"]);
    tab.until("![...document.querySelectorAll('#side li .go')].some((it) => it.textContent === 'Zhu')");
    has(&tab.browser.heard(), "button \"Pages in Teas\" focused=true expanded=false");
    tab.browser.press(&["Enter"]);
    tab.until("[...document.querySelectorAll('#side li .go')].some((it) => it.textContent === 'Zhu')");
    has(&tab.browser.heard(), "button \"Pages in Teas\" focused=true expanded=true");
    tab.tab_to("Zhu");

    // Hidden and shown again.
    tab.tab_to("Show or hide the list of pages");
    has(&tab.browser.heard(), "button \"Show or hide the list of pages\" focused=true expanded=true");
    tab.browser.press(&["Enter"]);
    tab.until("document.activeElement.ariaLabel === 'Show or hide the list of pages' && !document.getElementById('side')");
    has(&tab.browser.heard(), "button \"Show or hide the list of pages\" focused=true expanded=false");
    tab.browser.press(&["Enter"]);
    tab.until("document.getElementById('side')");

    // Another page of this app comes without a load, and one hears where one is.
    tab.run("window.isSame = true");
    tab.run("[...document.querySelectorAll('#side a')].find((it) => it.textContent === 'Members').focus()");
    tab.browser.press(&["Enter"]);
    tab.until("document.querySelectorAll('#main .lst > li').length === 6");
    assert_eq!(
        tab.run("[window.isSame, location.pathname, document.title, document.activeElement.id, document.activeElement.scrollTop]"),
        json!([true, "/people", "Members · Factkeep", "scroll", 0])
    );
    tab.run("history.back()");
    tab.until("document.title === 'acme · Factkeep' && document.querySelector('.people')");
    assert_eq!(tab.run("window.isSame"), true);
    tab.ends_clean();
}

/// Scenario: web-build: From a new page to an old one and back
/// Between two pages of this app the height comes back too.
#[test]
#[ignore = "it needs a browser"]
fn the_way_back_leads_to_the_same_place() {
    let (mut tab, address) = Tab::in_a_new_space("Corner shop");
    for at in 10..60 {
        tab.page(&format!("tea-{at}"), &format!("Tea {at}"), "leaf");
    }
    let space = format!("/s/{address}");
    let there = "document.querySelectorAll('#main .lst > li').length === 50";
    tab.go(&format!("{space}/pages"), there);
    let press = |name: &str| {
        format!(
            "[...document.querySelectorAll('#side a')].find((it) => it.textContent.trim() === '{name}').click()"
        )
    };
    // What comes in above the list later would move the page, so that the same rows stay in sight.
    tab.until("document.querySelector('#main .steps')?.textContent.includes('Start admin')");
    tab.run("document.querySelector('#scroll').scrollTop = 900");
    tab.run(&press("Members"));
    tab.until("document.title.startsWith('Members') && document.querySelector('#scroll').scrollTop === 0");
    tab.run("history.back()");
    tab.until(&format!("{there} && document.querySelector('#scroll').scrollTop === 900"));

    // Something changed meanwhile, so all is asked again, and the card above the list comes after the list.
    tab.run(&press("Members"));
    tab.until("document.title.startsWith('Members')");
    // It comes only once the test lets it, so that a slow computer changes nothing.
    let hold = "window.held = new Promise((done) => { window.letGo = done; }); 0";
    tab.run(hold);
    tab.run(
        "{ const old = window.fetch; window.fetch = async (to, how) => { const isLate = String(to?.url ?? to).includes('/v1/team/agents'); const it = await old(to, how); if (isLate) await window.held; return it; }; } 0",
    );
    tab.page("tea-10/one", "One", "leaf");
    tab.until("document.querySelector('#side [aria-label=\"Pages in Tea 10\"]')");
    tab.run("history.back()");
    tab.until(
        "!document.querySelector('#main .steps') && document.querySelector('#scroll').scrollTop === 900",
    );
    tab.run("window.letGo(); 0");
    tab.until("document.querySelector('#main .steps')");
    std::thread::sleep(std::time::Duration::from_millis(200));
    assert_eq!(tab.run("document.querySelector('#scroll').scrollTop"), 900, "what comes late moves nobody");

    // Whoever presses a key goes on alone, and is not taken back when the card comes.
    tab.run(hold);
    tab.run(&press("Members"));
    tab.until("document.title.startsWith('Members')");
    tab.page("tea-11/one", "One", "leaf");
    tab.until("document.querySelector('#side [aria-label=\"Pages in Tea 11\"]')");
    tab.run("history.back()");
    tab.until(
        "!document.querySelector('#main .steps') && document.querySelector('#scroll').scrollTop === 900",
    );
    tab.browser.press(&["ArrowDown"]);
    tab.run("document.querySelector('#scroll').scrollTop = 300");
    tab.run("window.letGo(); 0");
    tab.until("document.querySelector('#main .steps')");
    std::thread::sleep(std::time::Duration::from_millis(200));
    assert_ne!(tab.run("document.querySelector('#scroll').scrollTop"), 900, "nobody is taken back");

    // The address of the trash of before opens the small window, and the way back leads over it.
    tab.run(&format!("location.assign('{space}/trash')"));
    tab.until(&format!("location.pathname === '{space}/today' && document.querySelector('[role=menu]')?.innerText.includes('The trash is empty')"));
    tab.browser.press(&["Escape"]);
    tab.until("!document.querySelector('[role=menu]')");
    tab.run("history.back()");
    tab.until(&format!("{there} && location.pathname === '{space}/pages'"));
    tab.ends_clean();
}

/// Words that were typed lead to pages, with keys alone.
#[test]
#[ignore = "it needs a browser"]
fn a_page_is_found_from_anywhere() {
    let mut tab = Tab::new();
    for at in 0..12 {
        tab.page(&format!("teas/tea-{at}"), &format!("Tea {at}"), "leaf");
    }
    tab.go("/people", "document.querySelectorAll('#main .lst > li').length === 6");
    tab.tab_to("Search⌘K");
    tab.browser.press(&["Mod+k"]);
    has(&tab.browser.heard(), "dialog \"Find a page, do something, or ask\"");
    has(&tab.browser.heard(), "searchbox \"Find a page, do something, or ask\" focused=true");
    tab.browser.write("tea");
    tab.until("document.querySelector('.finder [role=status]').textContent === '12 pages'");
    assert_eq!(tab.run("document.querySelectorAll('.finder ul > li').length"), 7);
    has(&tab.browser.heard(), "status \"\" live=\"polite\"");
    tab.browser.press(&["ArrowDown", "ArrowDown", "ArrowUp"]);
    let first = tab.run("document.querySelector('.finder ul > li a').textContent");
    assert_eq!(json!(tab.here()), first);
    tab.browser.press(&["ArrowUp", "ArrowUp"]);
    assert!(tab.here().starts_with("Ask “tea” on this page"), "from the box the way up leads to the end");
    tab.browser.press(&["ArrowUp"]);
    assert_eq!(tab.here(), "New page “tea”");
    tab.browser.press(&["ArrowUp"]);
    assert_eq!(tab.here(), "Show all 12", "all that was found stands above it");
    assert_eq!(tab.run("document.activeElement.offsetHeight >= 34"), true, "who comes to it sees it");
    tab.browser.press(&["Escape"]);
    assert_eq!(tab.here(), "Search⌘K", "the keyboard is back");
    tab.browser.press(&["Enter"]);
    tab.browser.write("nothing-has-this");
    tab.until(
        "document.querySelector('.finder [role=status]').textContent.startsWith('No page has these words')",
    );
    tab.browser.press(&["Escape", "Enter"]);
    tab.browser.write("tea");
    tab.until("document.querySelector('.finder [role=status]').textContent === '12 pages'");
    tab.browser.press(&["ArrowUp", "ArrowUp", "ArrowUp", "Enter"]);
    tab.until("document.querySelectorAll('#main .lst > li').length === 12");
    assert_eq!(
        tab.run("[location.search, !!document.querySelector('.finder'), document.activeElement.id]"),
        json!(["?find=tea", false, "scroll"])
    );
    tab.ends_clean();
}

/// What a person may do changes after a second press, and it is said. If it did not work, the reason stays.
#[test]
#[ignore = "it needs a browser"]
fn a_right_changes_only_after_a_second_press() {
    let mut tab = Tab::new();
    tab.go("/people", "document.querySelectorAll('#main .lst > li').length === 6");
    let role = |tab: &Tab, who: &str| {
        let all = tab.post("/v1/members", &json!({}));
        all["members"].as_array().unwrap().iter().find(|one| one["name"] == who).unwrap()["role"].clone()
    };
    tab.tab_to("Bo sees. Choose what they may do");
    tab.browser.press(&["Enter"]);
    has(&tab.browser.heard(), "menuitem \"sees , chosen\"");
    tab.browser.press(&["ArrowDown", "ArrowDown", "Enter"]);
    // The button says the old right until the server has the new one.
    tab.until(&format!("({HERE}) === 'Bo says yes. Choose what they may do'"));
    tab.until("document.querySelector('.toast').innerText.includes('Bo now says yes.')");
    assert_eq!(role(&tab, "people/bo"), "approve");
    assert_eq!(tab.here(), "Bo says yes. Choose what they may do", "the keyboard stays where it was");
    tab.run("document.querySelector('.toast button').click()");
    tab.until("document.querySelector('.toast').innerText.includes('Bo now sees.')");
    assert_eq!(role(&tab, "people/bo"), "read", "it is as it was");

    // Someone else was faster, so nothing is undone.
    tab.run(&format!("{}.querySelector('.right button').focus()", line("Bo")));
    tab.browser.press(&["Enter", "ArrowDown", "ArrowDown", "Enter"]);
    tab.until("document.querySelector('.toast').innerText.includes('Bo now says yes.')");
    tab.post("/v1/members/role", &json!({"name": "people/bo", "role": "work"}));
    tab.run("document.querySelector('.toast button').click()");
    tab.until("document.getElementById('news').innerText.includes('Nothing was undone.')");
    assert_eq!(role(&tab, "people/bo"), "work");

    tab.run(&format!("{}.querySelector('.right button').focus()", line("Ana")));
    tab.browser.press(&["Enter", "ArrowUp", "ArrowUp", "ArrowUp", "Enter", "Tab", "Enter"]);
    tab.until("document.getElementById('news').innerText.includes('obody else looks after this space')");
    has(&tab.browser.heard(), "status \"\" live=\"polite\"");
    assert_eq!(role(&tab, "people/ana"), "manage");
    tab.ends_clean();
}

/// What others do comes by itself. A server that is away is said, and so is that it is back. Whoever is signed out reads
/// nothing of the space.
#[test]
#[ignore = "it needs a browser"]
fn the_page_keeps_up_with_the_server() {
    let mut tab = Tab::new();
    tab.page("teas/zhu", "Zhu", "leaf");
    tab.go("/pages", &format!("{LISTED} && document.querySelector('.people')"));
    tab.page("coffee", "Coffee", "cup");
    tab.until("[...document.querySelectorAll('#side li .go')].some((it) => it.textContent === 'Coffee') && document.querySelector('#main .lst').innerText.includes('Coffee')");
    tab.door.set(&json!({"away": true}));
    tab.until("document.getElementById('news').innerText.includes('The server does not answer')");
    assert_eq!(tab.run("document.querySelector('h1').textContent"), "acme", "what was read stays");
    tab.door.set(&json!({"away": false}));
    tab.until("document.getElementById('news').innerText === ''");

    tab.door.sign_out();
    tab.page("coffee/milk", "Milk", "cup");
    tab.until("document.querySelector('h1').textContent === 'You are signed out'");
    assert_eq!(tab.run("document.body.innerText.includes('Coffee')"), false);
    has(&tab.browser.heard(), "link \"Sign in, in a new tab\"");
    assert_eq!(tab.run("document.title"), "You are signed out · Factkeep");
    let key = tab.key.clone();
    tab.door.sign_in_with(&key);
    tab.run("dispatchEvent(new Event('focus')); document.dispatchEvent(new Event('visibilitychange'))");
    tab.until("document.querySelector('h1').textContent === 'acme' && document.querySelector('.people')");
    tab.ends_clean();
}

/// A browser opens at most six lines to one server without TLS. One tab asks for the news, and tells the others.
#[test]
#[ignore = "it needs a browser"]
fn eight_pages_are_open_at_once() {
    let mut tab = Tab::new();
    tab.page("teas/zhu", "Zhu", "leaf");
    tab.go("/walk", "document.title === 'A walk'");
    tab.run("for (let at = 0; at < 8; at++) document.body.append(Object.assign(document.createElement('iframe'), { src: '/pages' }))");
    let all = |words: &str| {
        format!(
            "Array.from(frames, (it) => it).filter((it) => [...it.document.querySelectorAll('#main .lst > li a')].some((one) => one.textContent === '{words}')).length === 8"
        )
    };
    tab.until(&all("Teas"));
    tab.page("coffee", "Coffee", "cup");
    let begun = Instant::now();
    tab.until(&all("Coffee"));
    assert!(begun.elapsed().as_secs() < 5, "it took {:?}", begun.elapsed());
    tab.run("frames[0].document.querySelector('.people .all').click()");
    tab.until("frames[0].document.querySelectorAll('#main .lst > li').length === 6");
    tab.ends_clean();
}

/// Between the name of the space and who one is, all of the side moves together, and what has the keyboard is always in sight and covered by nothing.
/// Scenario: page-editing: Someone looks for a page far down at the side
#[test]
#[ignore = "it needs a browser"]
fn the_keyboard_is_never_out_of_sight_at_the_side() {
    let seen = "(() => { const at = document.activeElement.getBoundingClientRect(); return at.top >= 0 && at.bottom < innerHeight + 1 && document.activeElement.contains(document.elementFromPoint(at.left + 20, (at.top + at.bottom) / 2)); })()";
    let mut tab = Tab::new();
    for at in 10..50 {
        tab.page(&format!("tea-{at}"), &format!("Tea {at}"), "leaf");
    }
    tab.go("/pages", "document.querySelectorAll('#side li .go').length >= 40");
    for (width, height) in [(1130, 900), (1130, 500)] {
        sized(&mut tab.browser, width, height);
        let inside = "[...document.querySelectorAll('#side *')].every((it) => it.closest('svg') || it.matches('.mid') || !/auto|scroll/.test(getComputedStyle(it).overflowY))";
        assert_eq!(tab.run(inside), true, "no part of it moves on its own");
        tab.run("document.querySelector('#side .space').focus()");
        let rows = tab.run("document.querySelectorAll('#side :is(a, button)').length").as_i64().unwrap();
        for _ in 1..rows {
            tab.browser.press(&["Tab"]);
            let here = tab.here();
            let at = "JSON.stringify(document.activeElement.getBoundingClientRect())";
            assert_eq!(tab.run(seen), true, "{here} at {width} by {height}: {}", tab.run(at));
        }
        assert_eq!(tab.here(), "Settings", "the last of the list");
        assert!(tab.run("document.querySelector('#side .mid').scrollTop").as_i64().unwrap() > 0);
    }
    tab.ends_clean();
}

/// On a phone the list lies above the page. Then nothing below it can be reached, and Escape or a press beside closes it.
#[test]
#[ignore = "it needs a browser"]
fn a_phone_is_wide_enough() {
    let long = "A corner shop with a name that is far too long for any phone";
    let (mut tab, _) = Tab::in_a_new_space(long);
    tab.page("teas/zhu", "Zhu", "leaf");
    sized(&mut tab.browser, 375, 700);
    tab.go("/pages?find=zhu", "document.querySelector('#main .lst > li')");
    // The part that does not fit ends in "…", and all of it is there for a screen reader. The page itself is whole.
    let way = "[...document.querySelectorAll('.crumbs :is(a, [aria-current])')].map((it) => [it.scrollWidth > it.clientWidth, getComputedStyle(it).textOverflow, it.getBoundingClientRect().right <= innerWidth])";
    assert_eq!(tab.run(way), json!([[true, "ellipsis", true], [true, "ellipsis", true]]));
    has(&tab.browser.heard(), &format!("link \"{long}\""));
    assert_eq!(tab.run("!!document.getElementById('side')"), false);

    for how in ["Escape", "beside"] {
        tab.run("document.querySelector('#bar button').focus()");
        tab.browser.press(&["Enter"]);
        tab.until("document.getElementById('side')?.contains(document.activeElement)");
        let before = tab.tab_to(long);
        assert!(
            !before
                .iter()
                .any(|it| it == "Show or hide the list of pages" || it == "Look for something else"),
            "{before:#?}"
        );
        assert_eq!(tab.run("[...document.querySelectorAll('#bar, #scroll')].every((it) => it.inert)"), true);
        if how == "Escape" {
            tab.browser.press(&["Escape"]);
        } else {
            tab.run("document.querySelector('.beside').click()");
        }
        tab.until("document.activeElement.ariaLabel === 'Show or hide the list of pages' && !document.getElementById('side')");
    }
    // Whoever goes somewhere from the list sees it at once.
    tab.browser.press(&["Enter"]);
    tab.run("[...document.querySelectorAll('#side a')].find((it) => it.textContent === 'Members').click()");
    tab.until("document.querySelector('h1').textContent === 'Members' && !document.getElementById('side')");
    assert_eq!(tab.run("document.activeElement.id"), "scroll");
    tab.ends_clean();
}

/// Another space is made in the one form over Home, and no key is shown or kept.
#[test]
#[ignore = "it needs a browser"]
fn a_new_space_is_made_in_one_form_and_no_key_is_shown() {
    let mut tab = Tab::new();
    tab.go("/pages", "document.querySelector('.people')");
    tab.run("document.querySelector('#side .space').focus()");
    tab.browser.press(&["Enter"]);
    tab.until(
        "[...document.querySelectorAll('[role=menuitem]')].some((it) => it.textContent === 'New space')",
    );
    tab.browser.write("New s");
    assert_eq!(tab.here(), "New space");
    tab.browser.press(&["Enter"]);
    // The one form stands in a dialog over Home, and its name has the keyboard.
    tab.until("location.pathname.endsWith('/home') && location.search.includes('create-space') && document.querySelector('[role=dialog] [data-create-space]')");
    tab.until("document.activeElement?.getAttribute('aria-label') === 'Name of the new space'");
    has(&tab.browser.heard(), "dialog \"Create a space\"");
    has(&tab.browser.heard(), "textbox \"Name of the new space\" focused=true");
    assert_eq!(
        tab.run("document.querySelector('[aria-label=\"Name of the new space\"]').placeholder"),
        "Tea shop"
    );
    tab.browser.write("The garden");
    let create = "[...document.querySelectorAll('[role=dialog] button')].find((it) => it.textContent === 'Create space')";
    tab.until(&format!("Boolean({create}) && !{create}.disabled"));
    tab.run(&format!("{create}.click()"));
    tab.until("document.querySelector('[data-create-done]')");
    let done = tab.run("document.querySelector('[data-create-done]').innerText").as_str().unwrap().to_owned();
    assert!(done.contains("Made “The garden”"), "{done}");
    for never in ["fk_", "Your key", "signs in"] {
        assert!(!done.contains(never), "{never} is in {done}");
    }
    let open = "[...document.querySelectorAll('[data-create-done] a')].find((it) => it.textContent.trim() === 'Open The garden')";
    assert_eq!(tab.run(&format!("Boolean({open}) && {open}.getAttribute('href').endsWith('/home')")), true);
    assert_eq!(
        tab.run("document.documentElement.outerHTML.includes('fk_')"),
        false,
        "no key is shown or kept"
    );
    tab.run(&format!("{open}.click()"));
    // The new space opens at its own address, with no dialog and no key.
    tab.until("location.pathname.startsWith('/s/') && location.pathname.endsWith('/home') && !document.querySelector('[role=dialog]') && document.querySelector('#side .space')");
    let address = tab.run("location.pathname.split('/')[2]").as_str().unwrap().to_owned();
    assert!(!address.is_empty() && address != "acme", "{address}");
    tab.until("document.body.innerText.includes('The garden')");
    // With two spaces each address names its own.
    tab.until(&format!("[...document.querySelectorAll('#side a')].length > 0 && [...document.querySelectorAll('#side a')].every((it) => it.getAttribute('href').startsWith('/s/{address}/'))"));
    assert_eq!(
        tab.run(&format!("[...document.querySelectorAll('#side a')].every((it) => it.getAttribute('href').startsWith('/s/{address}/'))")),
        true
    );
    tab.ends_clean();
}

/// Scenario: web-pages: Admin starts on a new computer
/// Scenario: web-pages: The first steps point at admin's page
#[test]
#[ignore = "it needs a browser"]
fn admin_starts_where_the_steps_are() {
    let (mut tab, address) = Tab::in_a_new_space("Corner shop");
    let page_words = "document.querySelector('#main').innerText";
    let ask = |tab: &Tab, path: &str, body: &Value| {
        let server = tab.door.server();
        let path = format!("/s/{address}/v1/{path}");
        let headers = [("Content-Type", "application/json")];
        server.as_ref().unwrap().ask("POST", &path, &headers, body.to_string().as_bytes()).is(200).json()
    };
    let (one, two) = (
        ask(&tab, "join", &json!({"computer": "a stranger"})),
        ask(&tab, "join", &json!({"computer": "ana-laptop"})),
    );
    let state = |tab: &Tab, which: &Value| {
        ask(tab, "join/wait", &json!({"secret": which["secret"]}))["state"].clone()
    };
    tab.go("/pages", "document.querySelector('.steps a.button.main')");
    tab.until("document.querySelector('.pages-here')");
    // The handbook stands under Company at the side, and is no page of this space; the page of one's own, Start here, is.
    let below = "[...document.querySelector('.pages-here').parentElement.children].slice(-2).map((it) => it.innerText)";
    assert_eq!(tab.run(below), json!(["Pages", "Start here"]));
    let words = tab.run("document.body.innerText").to_string();
    assert!(!words.contains("stranger") && !words.contains(one["code"].as_str().unwrap()), "{words}");

    // The first step leads to the page of admin for its Start; no separate setup page stands there.
    has(&tab.browser.heard(), "link \"Start admin\"");
    assert_eq!(
        tab.run("[...document.querySelectorAll('#main .steps a.button')].map((it) => [it.textContent, it.getAttribute('href').endsWith('/agents/admin')])"),
        json!([["Start admin", true]])
    );
    let steps = tab.run("document.querySelector('#main .steps').innerText").as_str().unwrap().to_owned();
    for old in ["Set up admin", "Let it work in a window of my own", "factkeep runner setup"] {
        assert!(!steps.contains(old), "{old} is in {steps}");
    }

    // The code of a computer is typed on /start; a wrong code is said beside the box, and what was typed stays.
    tab.go("/start", "document.querySelector('.let-in input')");
    tab.run("document.querySelector('.let-in input').focus()");
    has(&tab.browser.heard(), "textbox \"The code that it shows\" focused=true");
    tab.browser.write("BBBBBBBB");
    tab.browser.press(&["Enter"]);
    tab.until("document.querySelector('.let-in [role=alert]').innerText.includes('No computer waits')");
    assert_eq!(tab.run("document.activeElement.value"), "BBBBBBBB");

    // A no lets nobody in.
    let types = |tab: &mut Tab, which: &Value, name: &str| {
        tab.run("document.activeElement.select()");
        tab.browser.write(which["code"].as_str().unwrap());
        tab.browser.press(&["Enter"]);
        tab.until(&format!("document.activeElement.innerText.includes('{name}')"));
        assert_eq!(state(tab, which), "waiting", "a code alone lets nobody in");
    };
    types(&mut tab, &one, "a stranger");
    tab.tab_to("No");
    tab.browser.press(&["Enter"]);
    tab.until("document.activeElement.tagName === 'INPUT' && document.activeElement.value === ''");
    tab.until("document.querySelector('.let-in [role=status]').innerText.includes('It got nothing')");
    assert_eq!(state(&tab, &one), "refused");

    types(&mut tab, &two, "ana-laptop");
    tab.tab_to("Yes, let it in");
    tab.browser.press(&["Enter"]);
    tab.until("document.activeElement.innerText.includes('The computer is in')");
    assert_eq!(state(&tab, &two), "allowed");

    // The first step leads to the page of admin, where its handbook stands and its Start is one click.
    tab.go("/pages", "document.querySelector('.steps a.button.main')");
    assert_eq!(tab.run("!!document.querySelector('.steps li.done')"), false, "admin has said nothing yet");
    // A desktop app of this space is there, so the Start is offered; no key is saved yet, which the page says once.
    tab.get("/v1/desktop/next");
    tab.run("document.querySelector('#main .steps a.button.main').click()");
    tab.until("location.pathname.endsWith('/agents/admin') && document.querySelector('#main .one-agent section[aria-label=\"Its handbook\"] .handbook')");
    tab.until(&format!("{page_words}.includes('Start admin — you agree to this handbook')"));
    let page = tab.run(page_words).as_str().unwrap().to_owned();
    for wanted in [
        "With",
        "Built-in",
        "Its handbook",
        "Starting admin lets it read all pages of this space.",
        "Needs a DeepSeek key",
    ] {
        assert!(page.contains(wanted), "{wanted} is not in {page}");
    }
    for old in [
        "Set up admin",
        "Let it work in a window of my own",
        "factkeep runner setup",
        "Choose the Mac",
        "Answer there",
    ] {
        assert!(!page.contains(old), "{old} is in {page}");
    }
    has(&tab.browser.heard(), "button \"Start admin — you agree to this handbook\"");
    for width in [375, 1130] {
        sized(&mut tab.browser, width, 900);
        tab.until(&format!("Boolean(document.querySelector('#side')) === {}", width > 800));
        assert_eq!(tab.run(READ)["wrong"], json!([]), "{width}");
    }
    sized(&mut tab.browser, 1130, 900);

    // The tick comes by itself, and the keyboard does not go with what it replaces.
    tab.go("/pages", "document.querySelector('.steps a.button.main')");
    tab.tab_to("Start admin");
    let admin = tab.door.folder().key(&address, "agents/admin", "work").1;
    tab.post_as(&admin, "/v1/team/inbox", &json!({}));
    tab.until("document.querySelector('.steps li.done h3').innerText.includes('Start admin')");
    tab.until("document.querySelector('.toast').innerText.includes('admin is in.')");
    assert_eq!(tab.run("document.activeElement.id"), "scroll");
    tab.ends_clean();
}

#[test]
#[ignore = "it needs a browser"]
fn each_word_can_be_read() {
    let (mut tab, _) = a_shop();
    for (width, scheme) in [(1130, "light"), (1130, "dark"), (375, "light"), (375, "dark")] {
        sized(&mut tab.browser, width, 900);
        let wanted = json!({"features": [{"name": "prefers-color-scheme", "value": scheme}]});
        tab.browser.call("Emulation.setEmulatedMedia", &wanted);
        for (path, wanted) in [
            ("/pages", "document.querySelector('.steps a.button.main')"),
            (
                "/agents/admin",
                "document.querySelector('#main .one-agent section[aria-label=\"Its handbook\"] .handbook')",
            ),
            (
                "/agents/admin?setup=window",
                "document.querySelector('#main .one-agent section[aria-label=\"Its handbook\"] .handbook')",
            ),
            ("/agents/admin?setup=read", "document.querySelector('#main .handbook')"),
            ("/marketplace", "document.querySelectorAll('.wares > li').length === 6"),
            ("/marketplace?see=agents/researcher", "document.querySelector('.ware .button.main')"),
            ("/people", "document.querySelectorAll('#main .lst > li').length > 5"),
            ("/pages?find=shop", "document.querySelectorAll('#main .lst > li').length > 2"),
        ] {
            tab.go(path, wanted);
            for size in ["", "200%"] {
                tab.run(&format!("document.documentElement.style.fontSize = '{size}'"));
                let found = tab.run(READ);
                assert_eq!(found["wrong"], json!([]), "{path} {width} {scheme} {size}");
            }
        }
    }
    tab.ends_clean();
}

/// The names of the pages in Buying, as they stand at the side.
const BUYING: &str = "[...[...document.querySelectorAll('#side li')].find((it) => it.querySelector('.go > span[title]').title === 'Buying').querySelectorAll(':scope li .go > span[title]')].map((it) => it.title).join()";

/// Scenario: web-pages: A page is put first with the keyboard
/// Scenario: web-pages: A page is dragged
#[test]
#[ignore = "it needs a browser"]
fn people_put_the_pages_at_the_side_in_order() {
    let (mut tab, address) = Tab::in_a_new_space("Corner shop");
    for name in ["Ash", "Elm", "Oak"] {
        let page = json!({"title": name, "body": {"markdown": format!("# {name}\n\nWords of {name}.\n")}});
        let key = format!("buying/{}", name.to_lowercase());
        tab.post("/v1/team/push", &json!({"artifacts": [{"key": key, "artifact": {"_artifact": page}}]}));
    }
    tab.go("/pages/buying/oak", &format!("{BUYING} === 'Ash,Elm,Oak'"));
    let oak = "[...document.querySelectorAll('#side .go')].find((it) => it.innerText === 'Oak')";
    tab.run(&format!("{oak}.focus()"));
    let up = "document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowUp', altKey: true, bubbles: true, cancelable: true }))";
    // The second press does not wait for the first.
    tab.run(up);
    tab.run(up);
    tab.until(&format!("{BUYING} === 'Oak,Ash,Elm'"));
    assert_eq!(tab.run("document.activeElement.innerText"), "Oak", "the keyboard went with it");
    tab.until(
        "document.querySelector('.toast')?.textContent.startsWith('Oak stands first now, for everybody.')",
    );
    // It is out of the order of the names now, and is still a page with a text.
    tab.go("/pages/buying/oak", "document.querySelector('#page').innerText.includes('Words of Oak.')");
    tab.until(&format!("{BUYING} === 'Oak,Ash,Elm'"));

    tab.run(&format!("{oak}.focus()"));
    tab.run(&up.replace("ArrowUp", "ArrowDown"));
    tab.until(&format!("{BUYING} === 'Ash,Oak,Elm' && document.querySelector('.toast button')"));
    tab.run("document.querySelector('.toast button').click()");
    tab.until(&format!("{BUYING} === 'Oak,Ash,Elm'"));

    // Elm goes over the upper half of Oak: first a line, and nothing has moved.
    let drag = |kind: &str, name: &str| {
        format!(
            "(() => {{ const it = [...document.querySelectorAll('#side .go')].find((one) => one.innerText === '{name}'); const {{ top, left }} = it.getBoundingClientRect(); it.dispatchEvent(new DragEvent('{kind}', {{ bubbles: true, cancelable: true, clientX: left + 5, clientY: top + 3, dataTransfer: new DataTransfer() }})); }})()"
        )
    };
    tab.run(&drag("dragstart", "Elm"));
    tab.until("true");
    tab.run(&drag("dragover", "Oak"));
    tab.until("document.querySelectorAll('.drop-line').length === 1");
    assert_eq!(tab.run(BUYING), "Oak,Ash,Elm");
    tab.run(&drag("drop", "Oak"));
    tab.until(&format!("{BUYING} === 'Elm,Oak,Ash' && !document.querySelector('.drop-line')"));

    let guest = tab.door.folder().key(&address, "people/guest", "read").1;
    tab.door.sign_in_with(&guest);
    tab.go("/pages/buying/ash", &format!("{BUYING} === 'Elm,Oak,Ash'"));
    assert_eq!(tab.run("document.querySelectorAll('#side a[aria-keyshortcuts]').length"), 0);
    tab.run(&drag("dragstart", "Ash"));
    tab.run(&drag("dragover", "Elm"));
    assert_eq!(tab.run("document.querySelectorAll('.drop-line').length"), 0);
    tab.ends_clean();
}

/// Scenario: web-pages: The page that is read stands far down
/// Scenario: page-editing: Two places would be called the same
/// Scenario: page-editing: A folder with many pages is open
#[test]
#[ignore = "it needs a browser"]
fn the_side_shows_where_one_is() {
    let mut tab = Tab::new();
    let all: Vec<_> = (10..89)
        .map(|at| {
            let words = json!({"markdown": format!("# Plant {at}\n\nWords about plant {at}.\n")});
            json!({"key": format!("plants/p{at}"), "artifact": {"_artifact": {"title": format!("Plant {at}"), "body": words}}})
        })
        .collect();
    for some in all.chunks(40) {
        tab.post("/v1/team/push", &json!({"artifacts": some}));
    }
    tab.page("tools/spade", "Spade", "leaf");
    for at in 1..8 {
        tab.page(&format!("beds/b{at}"), &format!("Bed {at}"), "leaf");
        tab.page(&format!("cups/c{at}"), &format!("Cup {at}"), "leaf");
    }
    tab.page("prices", "Price lists", "leaf");
    tab.page("price-lists", "Price lists", "leaf");
    let plants = "[...document.querySelectorAll('#side .go')].map((it) => it.textContent).filter((it) => it.startsWith('Plant '))";
    let in_sight = "(() => { const [own, side] = [document.querySelector('#side [aria-current=\"page\"]'), document.querySelector('#side .mid')].map((it) => it.getBoundingClientRect()); return own.top >= side.top && own.bottom <= side.bottom; })()";

    sized(&mut tab.browser, 1130, 420);
    tab.go("/pages/plants/p80", &format!("{plants}.length === 9"));
    let first = "Plant 10,Plant 11,Plant 12,Plant 13,Plant 14,Plant 15,Plant 16,Plant 17,Plant 80";
    assert_eq!(tab.run(&format!("{plants}.join()")), first);
    assert_eq!(tab.run("document.querySelector('#side [aria-current=\"page\"]').textContent"), "Plant 80");
    tab.until(in_sight);
    assert!(
        tab.run("document.querySelector('#side .mid').scrollTop").as_i64().unwrap() > 0,
        "the side moved"
    );
    assert_eq!(tab.run("scrollY"), 0, "and not the window");

    let more = "[...document.querySelectorAll('#side button')].find((it) => it.textContent === '70 more')";
    tab.run(&format!("{more}.focus()"));
    tab.browser.press(&["Enter"]);
    tab.until("document.activeElement.textContent === 'Plant 18'");
    tab.until(&format!("{plants}.length === 49 && {plants}.at(-1) === 'Plant 80'"));
    tab.run(
        "[...document.querySelectorAll('#side button')].find((it) => it.textContent === '30 more').click()",
    );
    tab.until(&format!("{plants}.length === 79 && new Set({plants}).size === 79"));

    // The lists above it come late. It stays in sight, and whoever moves the side themself is not taken back.
    let late = "{ const old = window.fetch; window.fetch = async (to, how) => { const it = await old(to, how); const asked = String(to?.url ?? to); await new Promise((done) => setTimeout(done, asked.includes('in=beds') ? 600 : asked.includes('in=cups') ? 2000 : 0)); return it; }; }";
    tab.browser.call("Page.addScriptToEvaluateOnNewDocument", &json!({"source": late}));
    let has = |name: &str| {
        format!("[...document.querySelectorAll('#side .go')].some((it) => it.textContent === '{name}')")
    };
    tab.go("/pages/plants/p80", &format!("{plants}.length === 9 && !{}", has("Bed 1")));
    tab.until(&has("Bed 1"));
    tab.until(in_sight);
    assert_eq!(tab.run(&has("Cup 1")), false, "one list is still on its way");
    tab.run("{ const side = document.querySelector('#side'); side.dispatchEvent(new WheelEvent('wheel', { bubbles: true })); side.scrollTop = 0; } 0");
    tab.until(&has("Cup 1"));
    std::thread::sleep(std::time::Duration::from_millis(200));
    assert_eq!(tab.run("document.querySelector('#side').scrollTop"), 0, "nobody is taken back");

    // Two that look the same say more, and what a person opened stays open on the next page.
    sized(&mut tab.browser, 1130, 900);
    tab.go("/pages/plants/p10", &format!("{plants}.length === 8"));
    let names = "[...document.querySelectorAll('#side .go')].map((it) => it.textContent).filter((it) => it.startsWith('Price')).sort().join()";
    assert_eq!(tab.run(names), "Price lists (price-lists),Price lists (prices)");
    let tools = "document.querySelector('#side [aria-label=\"Pages in Tools\"]')";
    let is_open = format!(
        "{tools}.ariaExpanded === 'true' && [...document.querySelectorAll('#side .go')].some((it) => it.textContent === 'Spade')"
    );
    tab.run(&format!("{tools}.ariaExpanded === 'true' || {tools}.click()"));
    tab.until(&is_open);
    tab.run(
        "[...document.querySelectorAll('#side a')].find((it) => it.textContent.trim() === 'Members').click()",
    );
    tab.until("document.title.startsWith('Members')");
    assert_eq!(tab.run(&is_open), true, "still open");
    tab.run(&format!("{tools}.click()"));
    tab.until(&format!("{tools}.ariaExpanded === 'false'"));

    // A place that opened on the way to a page stays open behind the reader too, as in the design.
    let turn = "document.querySelector('#side [aria-label=\"Pages in Plants\"]')";
    tab.run(&format!("{turn}.click()"));
    tab.until(&format!("{turn}.ariaExpanded === 'false' && {plants}.length === 0"));
    tab.run("history.back()");
    tab.until(&format!("document.title.startsWith('Plant 10') && {plants}.length === 8"));
    tab.run(
        "[...document.querySelectorAll('#side a')].find((it) => it.textContent.trim() === 'Members').click()",
    );
    tab.until("document.title.startsWith('Members')");
    assert_eq!(tab.run(&format!("{turn}.ariaExpanded === 'true' && {plants}.length === 8")), true);
    tab.ends_clean();
}

/// A page has the same sign at the side and above its title. What is no sign is not shown as one, and runs nothing.
/// Scenario: page-editing: A page has a face
#[test]
#[ignore = "it needs a browser"]
fn the_side_has_the_sign_of_each_page() {
    let mut tab = Tab::new();
    tab.page("plants/red", "Red", "\"🍅\"");
    tab.page("plants/evil", "Evil", &json!("<img src=x onerror=window.broken.push(1)>").to_string());
    tab.page("plants/letter", "Letter", "A");
    tab.page("plants/someone", "Someone", "person");
    let table =
        json!({"_artifact": {"title": "Prices", "body": {"table": {"columns": ["a"], "rows": [["1"]]}}}});
    let plain = json!({"_artifact": {"title": "North", "body": {"markdown": "# North\n\nWords.\n"}}});
    tab.post(
        "/v1/team/push",
        &json!({"artifacts": [{"key": "plants/prices", "artifact": table}, {"key": "plants/north", "artifact": plain}]}),
    );
    let drawn = "(it) => it.querySelector('path')?.getAttribute('d') ?? it.textContent";
    let at_the_side = |name: &str| {
        format!(
            "({drawn})([...document.querySelectorAll('#side li .go')].find((it) => it.textContent.endsWith('{name}')).querySelector('.glyph'))"
        )
    };
    tab.go(
        "/pages/plants",
        "[...document.querySelectorAll('#side li .go')].some((it) => it.textContent.endsWith('North'))",
    );
    let [red, evil, letter, someone, prices, north, folder] =
        ["Red", "Evil", "Letter", "Someone", "Prices", "North", "Plants"]
            .map(|name| tab.run(&at_the_side(name)));
    assert_eq!(red, "🍅");
    assert_eq!((&evil, &letter), (&north, &north), "words are no sign");
    let kinds: std::collections::BTreeSet<_> =
        [&someone, &prices, &north, &folder].map(|sign| sign.as_str().unwrap().to_owned()).into();
    assert_eq!(kinds.len(), 4, "a person, a table, a page and a folder look different");
    for (key, name, sign) in
        [("red", "Red", &red), ("evil", "Evil", &north), ("someone", "Someone", &someone)]
    {
        tab.go(
            &format!("/pages/plants/{key}"),
            &format!("document.querySelector('h1')?.textContent === '{name}' && document.querySelector('#main .pic')"),
        );
        assert_eq!(
            &tab.run(&format!("({drawn})(document.querySelector('#main .pic'))")),
            sign,
            "above {name}"
        );
        tab.until(&format!(
            "document.querySelector('#side [aria-current=\"page\"]')?.textContent.endsWith('{name}')"
        ));
        assert_eq!(&tab.run(&at_the_side(name)), sign, "beside {name}");
    }
    tab.ends_clean();
}

/// Safari refuses the 101st change of the history within 10 seconds. The page goes on then, and is never blank.
/// No scenario: a fault of 0.2.0, and no new promise.
#[test]
#[ignore = "it needs a browser"]
fn a_browser_that_refuses_the_history_still_opens_pages() {
    let mut tab = Tab::new();
    for name in ["Ash", "Elm", "Oak", "Yew"] {
        tab.page(&format!("plants/{}", name.to_lowercase()), name, "leaf");
    }
    let link = |name: &str| {
        format!(
            "[...document.querySelectorAll('#side li .go')].find((it) => it.textContent.endsWith('{name}'))"
        )
    };
    let is_open = |name: &str| {
        format!(
            "document.querySelector('h1')?.textContent === '{name}' && document.querySelector('#main').innerText.includes('Words about {name}.')"
        )
    };
    let refuses = |names: &str| {
        format!(
            "for (const name of {names}) history[name] = () => {{ throw new DOMException('more than 100 times per 10 seconds', 'SecurityError'); }}"
        )
    };
    tab.go("/pages/plants/ash", &format!("{} && {}", is_open("Ash"), link("Oak")));
    // Opening a page costs little: its address, and once the tabs.
    tab.run("window.changes = 0; for (const name of ['pushState', 'replaceState']) { const was = history[name]; history[name] = function (...given) { window.changes += 1; return was.apply(this, given); }; }");
    tab.run(&format!("{}.click()", link("Elm")));
    tab.until(&is_open("Elm"));
    std::thread::sleep(std::time::Duration::from_millis(600));
    let changes = tab.run("window.changes").as_i64().unwrap();
    assert!(changes <= 2, "{changes} changes of the history for one page");
    // What is only kept for a reload may be refused.
    tab.run(&refuses("['replaceState']"));
    tab.run(&format!("{}.click()", link("Oak")));
    tab.until(&is_open("Oak"));
    std::thread::sleep(std::time::Duration::from_millis(600));
    assert_eq!(tab.run(&is_open("Oak")), true, "the page is still there");
    // Without a new address the page is loaded anew, and comes all the same.
    tab.run(&refuses("['pushState', 'replaceState']"));
    tab.run(&format!("{}.click()", link("Yew")));
    tab.until(&format!("location.pathname.endsWith('/pages/plants/yew') && {}", is_open("Yew")));
    tab.ends_clean();
}

/// The page of a file says below its title in which folder it is saved, on a phone too, and a press says which file it is.
/// A page that was written here says nothing of that.
/// Scenario: web-pages: One line says where a page is saved
#[test]
#[ignore = "it needs a browser"]
fn a_page_says_which_file_it_is() {
    let (mut tab, address) = Tab::in_a_new_space("Corner shop");
    tab.folder(&address, true);
    let page = json!({"title": "Coffee", "body": {"markdown": "# Coffee\n\nBlack.\n"}});
    tab.post(
        "/v1/team/push",
        &json!({"artifacts": [{"key": "buying/coffee", "artifact": {"_artifact": page}}]}),
    );
    tab.go("/pages/buying/tea", "document.querySelector('.state .kept')");
    assert_eq!(tab.run("document.querySelector('.kept').textContent"), "Saved in the folder shop");
    tab.run("document.querySelector('.kept').click()");
    tab.until("document.querySelector('#strip') !== null");
    assert_eq!(tab.run("document.querySelector('#strip bdi').textContent"), "shop/buying/Tea.md");
    assert_eq!(tab.run("document.querySelector('#title').nextElementSibling.className"), "state");
    let heard = tab.run("document.querySelector('#strip').textContent");
    assert_eq!(heard, "Its file: shop/buying/Tea.md", "nobody knows whether it is in step");
    tab.browser.press(&["Escape"]);
    // Nobody knows who changed a file on a computer, so its versions name the folder and nobody as the writer.
    let versions = "document.querySelector('#pan .v')?.textContent";
    tab.run("document.querySelector('#bar [aria-controls=pan]').click()");
    tab.presses("History");
    tab.until(&format!("/^NewestCame from the folder shopbrought by the program of /.test({versions})"));
    sized(&mut tab.browser, 375, 900);
    assert_eq!(tab.run("document.querySelector('#scroll').scrollWidth"), 375);
    tab.go("/pages/buying/coffee", "document.querySelector('#page').innerText.includes('Black.')");
    assert_eq!(tab.run("document.querySelector('.kept')"), Value::Null);
    tab.run("document.querySelector('#bar [aria-controls=pan]').click()");
    tab.presses("History");
    tab.until(&format!("/ made the page/.test({versions}) && !/folder/.test({versions})"));
    tab.ends_clean();
}

/// The rows of the agents in the steps: the name, and what stands at the end.
const MATES: &str = "[...document.querySelectorAll('.steps .mates li')].map((it) => [it.querySelector('strong').innerText, it.lastElementChild.innerText])";
const WINDOW: &str = "place = \"writes\"\nwindow = true\n";

/// Each agent stands once, and its row says what comes next for it. When all is done, one line is left.
#[test]
#[ignore = "it needs a browser"]
fn an_agent_goes_on_in_its_own_row() {
    let (mut tab, address) = Tab::in_a_new_space("Corner shop");
    tab.folder(&address, true);
    tab.handbook("agents/stock", "Watches the stock.", WINDOW, false);
    tab.handbook("agents/writer", "Writes the shop texts.", WINDOW, true);
    tab.handbook("agents/helper", "Answers questions.", "place = \"writes\"\nwindow = false\n", true);
    tab.go("/pages", "document.querySelectorAll('.steps .mates li').length === 3");
    assert_eq!(tab.run("document.querySelectorAll('.steps ol > li').length"), 4);
    let rows = |first: &str, second: &str| {
        json!([["stock", first], ["writer", second], ["helper", "admin starts it when needed"]])
    };
    assert_eq!(tab.run(MATES), rows("Start it", "Start it"));
    has(&tab.browser.heard(), "link \"Start it, stock\"");

    let buttons = "[...document.querySelectorAll('.steps .mates a.button')].map((it) => [Math.floor(it.getBoundingClientRect().height), getComputedStyle(it).textDecorationLine])";
    assert_eq!(
        tab.run(buttons),
        json!([[34, "none"], [35, "none"]]),
        "a link that looks like a button, and one of them has a line around it"
    );

    tab.post("/v1/team/review", &json!({"key": "agents/stock", "saw": 1, "act": "approve"}));
    let writer = tab.door.folder().key(&address, "agents/writer", "work").1;
    tab.work("agents/writer", &writer, "Text for spring");
    let begun = json!([
        ["stock", "Start it"],
        ["helper", "admin starts it when needed"],
        ["writer", "Works on Text for spring"]
    ]);
    tab.until(&format!("JSON.stringify({MATES}) === JSON.stringify({begun})"));

    let stock = tab.door.folder().key(&address, "agents/stock", "work").1;
    tab.post_as(&stock, "/v1/team/inbox", &json!({}));
    tab.until("document.querySelector('.set-up') && !document.querySelector('.steps')");
    let line = tab.run("document.querySelector('.set-up').innerText").to_string();
    assert!(line.contains("In step with the folder shop, 1 page."), "{line}");
    // On a phone the sign of the folder stands before the first word, and not above it.
    sized(&mut tab.browser, 375, 900);
    let ends = "(() => { const words = document.createRange(); words.selectNodeContents(document.querySelector('.set-up strong').parentElement); \
                const first = [...words.getClientRects()].find((it) => it.width > 40), sign = document.querySelector('.set-up .i').getBoundingClientRect(); \
                return [sign.right <= first.left, sign.bottom > first.top && sign.top < first.bottom]; })()";
    assert_eq!(tab.run(ends), json!([true, true]));
    sized(&mut tab.browser, 1130, 900);
    tab.tab_to("How it was set up");
    tab.browser.press(&["Enter"]);
    assert_eq!(tab.run("document.querySelectorAll('.steps ol > li.done').length"), 4);
    assert_eq!(tab.here(), "Hide this", "the keyboard goes where the card can be closed again");
    tab.browser.press(&["Enter"]);
    assert_eq!(tab.here(), "How it was set up");
    tab.ends_clean();
}

/// Agents are no pages of the team: their handbooks stand under Members, and finding still finds them. And many
/// of them push nothing else away.
#[test]
#[ignore = "it needs a browser"]
fn forty_agents_push_nothing_away() {
    let (mut tab, address) = Tab::in_a_new_space("Corner shop");
    tab.folder(&address, true);
    for at in 10..50 {
        tab.handbook(&format!("agents/helper-{at}"), "Helps.", WINDOW, at != 49);
    }
    for (width, most) in [(1130, 120), (375, 200)] {
        sized(&mut tab.browser, width, 900);
        tab.go("/pages", "document.querySelector('.steps .mates') && document.querySelector('.lst')");
        let people = "[...document.querySelectorAll('.people > li')]";
        assert_eq!(tab.run(&format!("[{people}.length, {people}.at(-1).innerText]")), json!([9, "All 42"]));
        let tall = tab.run("document.querySelector('.people').offsetHeight").as_i64().unwrap();
        assert!(tall <= most, "{tall} at {width}");
        // Who waits for a person stands first.
        assert_eq!(tab.run(&format!("[{MATES}.length, {MATES}[0]]")), json!([8, ["helper-49", "Start it"]]));
        assert_eq!(tab.run("document.querySelector('.steps .more-mates').innerText"), "All 40");
        assert_eq!(tab.run(READ)["wrong"], json!([]), "{width}");
    }
    let named = "[...document.querySelectorAll('.lst b > a')].map((it) => it.innerText)";
    assert_eq!(tab.run(named), json!(["Buying"]));
    // The signs stand on one line with the heading.
    let lefts = "['.pages-here', '.pages-here + .lst .glyph'].map((it) => document.querySelector(it).getBoundingClientRect().left)";
    let lefts = tab.run(lefts);
    assert_eq!(lefts[0], lefts[1]);
    has(&tab.browser.heard(), "heading \"Pages\"");
    sized(&mut tab.browser, 1130, 900);
    // The first places stand directly below "Pages", as in the design. A few of them begin open, and can be closed.
    let first =
        "[...document.querySelectorAll('#side li > .row:not(:has(.deep)) a')].map((it) => it.innerText)";
    tab.go("/pages", &format!("{first}.length === 5 && document.querySelector('#side .deep')"));
    assert_eq!(tab.run(first), json!(["Buying", "Handbook", "Policies", "Mandates", "Kinds"]));
    tab.tab_to("Pages in Buying");
    has(&tab.browser.heard(), "button \"Pages in Buying\" focused=true expanded=true");
    let rows = tab.run("document.querySelectorAll('#side li .row').length").as_u64().unwrap();
    tab.browser.press(&["Enter"]);
    tab.until(&format!("document.querySelectorAll('#side li .row').length < {rows}"));
    has(&tab.browser.heard(), "button \"Pages in Buying\" focused=true expanded=false");

    // One row is marked in the menu of the space, and it is the first.
    tab.run("document.querySelector('#side .space').focus()");
    tab.browser.press(&["Enter"]);
    tab.until("document.activeElement.role === 'menuitem'");
    let marked = "[...document.querySelectorAll('[role=menuitem]')].map((it) => [it.hasAttribute('data-highlighted'), it === document.activeElement]).flatMap(([marked, here], at) => marked || here ? [[at, marked, here]] : [])";
    assert_eq!(tab.run(marked), json!([[0, true, true]]));
    assert!(tab.here().starts_with("Corner shop"), "{}", tab.here());
    tab.browser.press(&["Escape"]);

    // Enter opens the first that is found, so that one looks chosen.
    tab.browser.press(&["Mod+k"]);
    tab.browser.write("helper");
    tab.until("document.querySelectorAll('.finder .inside > a').length > 1");
    let grounds = "new Set([...document.querySelectorAll('.finder .inside > a')].slice(0, 2).map((it) => getComputedStyle(it).backgroundColor)).size";
    assert_eq!(tab.run(grounds), 2);
    assert!(
        tab.run("document.querySelector('.finder .inside > a').innerText")
            .as_str()
            .unwrap()
            .contains("helper")
    );
    tab.ends_clean();
}

/// A shop as the approved design shows it, as far as these pages know such things.
pub(super) fn a_shop() -> (Tab, String) {
    let (tab, address) = Tab::in_a_new_space("Corner shop");
    for (key, title, icon) in [
        ("shop", "Shop", "cup"),
        ("shop/spring", "Spring offer", "leaf"),
        ("shop/decisions", "Decisions", "bulb"),
        ("website", "Website", "sheet"),
        ("website/releases", "Releases", "list"),
        ("buying", "Buying", "cart"),
        ("buying/products", "Products", "cart"),
        ("buying/suppliers", "Suppliers", "truck"),
        ("money", "Money", "sheet"),
        ("handbook/opening", "Opening the shop", "key"),
    ] {
        tab.page(key, title, icon);
    }
    tab.door.folder().key(&address, "people/ben", "approve");
    for (agent, job) in [
        ("agents/writer", "Writes short texts for the window and the website."),
        ("agents/stock-watcher", "Watches the stock and the price lists."),
        ("agents/planner", "Leads work that follows a page of the handbook."),
        ("agents/builder", "Builds the website and puts it live."),
    ] {
        tab.handbook(agent, job, "place = \"writes\"\nwindow = true\n", agent != "agents/builder");
        if agent.len() > 14 {
            continue;
        }
        let key = tab.door.folder().key(&address, agent, "work").1;
        if agent == "agents/writer" {
            tab.work(agent, &key, "Text for the spring offer");
        }
    }
    (tab, address)
}

/// Pictures to lay beside the approved design. Nothing is judged here.
#[test]
#[ignore = "it writes pictures into the folder in FACTKEEP_PICTURES"]
fn pictures_of_the_frame() {
    let Ok(folder) = std::env::var("FACTKEEP_PICTURES") else { return };
    let (mut tab, _) = a_shop();
    let (mut begun, address) = Tab::in_a_new_space("Corner shop");
    let later =
        [("choose", false, 0), ("agents", true, 3), ("all-done", true, 2)].map(|(name, is_in, most)| {
            let (tab, address) = Tab::in_a_new_space("Corner shop");
            tab.folder(&address, is_in);
            let all = [
                ("agents/writer", "Writes the shop texts"),
                ("agents/helper", "Answers questions"),
                ("agents/stock-watcher", "Watches the stock"),
            ];
            for (agent, job) in &all[..most] {
                let is_read = *agent != "agents/stock-watcher";
                tab.handbook(agent, &format!("{job}."), WINDOW, is_read);
                if is_read && (most == 2 || *agent == "agents/writer") {
                    let key = tab.door.folder().key(&address, agent, "work").1;
                    tab.work(agent, &key, "Text for spring");
                }
            }
            (name, tab)
        });
    let (many, full) = Tab::in_a_new_space("Corner shop");
    many.folder(&full, true);
    for at in 10..50 {
        many.handbook(&format!("agents/helper-{at}"), "Helps.", WINDOW, at != 49);
    }
    let mut later: Vec<_> = later.into_iter().chain([("forty", many)]).collect();
    for (look, width, scheme) in [("wide", 1130, "light"), ("phone", 375, "light"), ("dark", 1130, "dark")] {
        for tab in [&mut tab, &mut begun] {
            sized(&mut tab.browser, width, 900);
            let wanted = json!({"features": [{"name": "prefers-color-scheme", "value": scheme}]});
            tab.browser.call("Emulation.setEmulatedMedia", &wanted);
        }
        shot(
            &mut begun,
            &folder,
            "first-steps",
            look,
            "/pages",
            "document.querySelector('.steps a.button.main')",
            "0",
        );
        let ready =
            "document.querySelector('#main .one-agent section[aria-label=\"Its handbook\"] .handbook')";
        shot(&mut begun, &folder, "admin-start", look, "/agents/admin", ready, "0");
        shot(
            &mut begun,
            &folder,
            "admin-handbook",
            look,
            "/agents/admin?at=handbook",
            "document.querySelector('#main .handbook')",
            "0",
        );
        begun.go("/start", "document.querySelector('.let-in input')");
        let code = {
            let server = begun.door.server();
            let path = format!("/s/{address}/v1/join");
            let ask = br#"{"computer": "ana-laptop"}"#;
            server.as_ref().unwrap().ask("POST", &path, &[], ask).is(200).json()["code"].clone()
        };
        begun.run("document.querySelector('.let-in input').focus()");
        begun.browser.write(code.as_str().unwrap());
        begun.browser.press(&["Enter"]);
        begun.until("document.activeElement.innerText.includes('ana-laptop')");
        shot(&mut begun, &folder, "let-in", look, "", "true", "0");
        begun.tab_to("Yes, let it in");
        begun.browser.press(&["Enter"]);
        begun.until("document.activeElement.innerText.includes('The computer is in')");
        shot(&mut begun, &folder, "came-in", look, "", "true", "0");
        for (name, tab) in &mut later {
            sized(&mut tab.browser, width, 900);
            let wanted = json!({"features": [{"name": "prefers-color-scheme", "value": scheme}]});
            tab.browser.call("Emulation.setEmulatedMedia", &wanted);
            let wanted =
                "document.querySelector('.steps li.done, .set-up') && document.querySelector('.people')";
            shot(tab, &folder, name, look, "/pages", wanted, "0");
        }
        for (name, path, wanted, open) in [
            ("space", "/pages", "document.querySelector('.people') && document.querySelector('.steps')", "0"),
            ("people", "/people", "document.querySelectorAll('#main .lst > li').length > 5", "0"),
            (
                "side",
                "/people",
                "document.querySelectorAll('#main .lst > li').length > 5",
                "document.querySelector('#side') || document.querySelector('#bar button').click(); for (const it of document.querySelectorAll('#side li .tw[aria-expanded=false]')) it.click(); 0",
            ),
            (
                "account",
                "/pages",
                "document.querySelector('.people')",
                "document.querySelector('#side') || document.querySelector('#bar button').click(); new Promise((done) => setTimeout(done, 100)).then(() => document.querySelector('#side .space').click())",
            ),
            (
                "right",
                "/people",
                "document.querySelectorAll('#main .lst > li').length > 5",
                "document.querySelectorAll('#main .right button')[1].click()",
            ),
            ("found", "/pages?find=offer", "document.querySelector('#main .lst > li')", "0"),
        ] {
            shot(&mut tab, &folder, name, look, path, wanted, open);
        }
        tab.go("/people", "document.querySelectorAll('#main .lst > li').length > 5");
        tab.browser.press(&["Mod+k"]);
        tab.browser.write("shop");
        tab.until("document.querySelector('.finder ul > li')");
        shot(&mut tab, &folder, "find", look, "", "true", "0");
        assert_eq!(tab.run("window.broken"), json!([]));
    }
}

pub(super) fn shot(
    tab: &mut Tab,
    folder: &str,
    name: &str,
    look: &str,
    path: &str,
    wanted: &str,
    open: &str,
) {
    if !path.is_empty() {
        tab.go(path, wanted);
    }
    tab.run(open);
    tab.run("new Promise((done) => setTimeout(done, 400))");
    let shot = tab.browser.call("Page.captureScreenshot", &json!({"format": "png"}));
    std::fs::write(format!("{folder}/{name}-{look}.png.base64"), shot["data"].as_str().unwrap()).unwrap();
}

/// What this person keeps at hand, at the side.
const KEPT: &str = "[...document.querySelectorAll('#side h2')].find((it) => it.textContent === 'Favourites')?.nextElementSibling";

/// Each part does what it says, or says why it cannot.
#[test]
#[ignore = "it needs a browser"]
fn the_bar_keeps_a_page_at_hand_and_shows_its_versions() {
    let mut tab = Tab::new();
    tab.page("tea", "Tea", "leaf");
    // The bar is drawn anew when the text comes, and a press belongs to the one that stays.
    tab.go(
        "/pages/tea",
        "document.querySelector('#doc') && document.querySelector('#bar [aria-label=Favourite]')",
    );
    let star = "document.querySelector('#bar [aria-label=Favourite]')";
    tab.until(&format!("{star}.ariaDisabled !== 'true'"));
    tab.run(&format!("{star}.focus()"));
    tab.browser.press(&["Enter"]);
    tab.until(&format!("{star}.ariaPressed === 'true' && {KEPT}?.textContent.includes('Tea')"));
    // It is still there on another page, and after the way back.
    tab.go(
        "/people",
        &format!("document.querySelector('#main .lst') && {KEPT}?.textContent.includes('Tea')"),
    );
    tab.go("/pages/tea", &format!("document.querySelector('#doc') && {star}?.ariaPressed === 'true' && {star}.ariaDisabled !== 'true'"));
    tab.run(&format!("{star}.focus()"));
    tab.browser.press(&["Enter"]);
    tab.until(&format!("{star}.ariaPressed === 'false' && !{KEPT}?.textContent.includes('Tea')"));
    // Who changed it stands in the panel beside the page.
    let panel = "document.querySelector('#bar [aria-label=\"Show or hide the panel\"]')";
    tab.run(&format!("{panel}.focus()"));
    tab.browser.press(&["Enter"]);
    tab.until("[...document.querySelectorAll('#pan [role=tab]')].some((it) => it.innerText === 'History')");
    tab.run(
        "[...document.querySelectorAll('#pan [role=tab]')].find((it) => it.innerText === 'History').click()",
    );
    tab.until("document.querySelector('#pan')?.innerText.includes('just now')");
    tab.run("document.querySelector('#pan [role=tab]').focus()");
    tab.browser.press(&["Escape"]);
    tab.until(&format!("!document.querySelector('#pan') && document.activeElement === {panel}"));
    // Today stands at the side anyway, so it has no star that does nothing.
    tab.go("/today", "document.querySelector('#main .part')");
    assert_eq!(tab.run(&format!("Boolean({star})")), false);
    tab.ends_clean();
}

/// The menu of a row at the side has what one can do with that page, wherever one is.
/// Scenario: page-editing: A page goes to the trash from the side
#[test]
#[ignore = "it needs a browser"]
fn a_page_goes_to_the_trash_from_the_side_and_comes_back() {
    let mut tab = Tab::new();
    tab.page("tea", "Tea", "leaf");
    tab.page("cake", "Cake", "star");
    tab.go("/pages/tea", "document.querySelector('#side [aria-label=\"More for Tea\"]')");
    let dots = "document.querySelector('#side [aria-label=\"More for Tea\"]')";
    let is_there = "Boolean(document.querySelector('#side [aria-label=\"More for Tea\"]'))";
    let throws = |tab: &mut Tab| {
        // The dots come with the keyboard, so that they take no room from the names.
        tab.run(&format!("{dots}.closest('.row').querySelector('a').focus()"));
        tab.run(&format!("{dots}.focus()"));
        tab.browser.press(&["Enter"]);
        let bin = "[...document.querySelectorAll('[role=menuitem]')].find((it) => it.innerText.includes('Move to the trash'))";
        tab.until(&format!("({bin}) && {bin}.ariaDisabled !== 'true'"));
        tab.run(&format!("{bin}.click()"));
        tab.until(&format!(
            "!{is_there} && document.querySelector('.toast').innerText.includes('is in the trash')"
        ));
    };
    throws(&mut tab);
    assert_eq!(tab.run("location.pathname"), "/today", "the page that was open is gone");
    tab.run("document.querySelector('.toast button').click()");
    tab.until(&format!("{is_there} && location.pathname.endsWith('/pages/tea')"));

    // Someone else was faster, so nothing is undone.
    tab.go("/today", is_there);
    throws(&mut tab);
    tab.post("/v1/do/page.restore", &json!({"key": "tea", "saw": 4}));
    tab.run("document.querySelector('.toast button').click()");
    tab.until(
        "document.getElementById('news').innerText.includes('changed since you looked, so nothing was done')",
    );
    tab.ends_clean();
}

/// The trash at the side is a button with a menu, and what one presses there comes back and opens.
#[test]
#[ignore = "it needs a browser"]
fn the_trash_says_how_much_is_in_it_and_gives_it_back() {
    let mut tab = Tab::new();
    let button = "document.querySelector('#side .ft > button')";
    tab.go("/today", &format!("{button}?.textContent === 'Trash'"));
    let opens = |tab: &mut Tab, there: &str| {
        tab.run(&format!("{button}.focus()"));
        tab.browser.press(&["Enter"]);
        tab.until(&format!("document.querySelector('[role=menu]')?.innerText.includes('{there}')"));
    };
    opens(&mut tab, "The trash is empty");
    tab.browser.press(&["Escape"]);
    tab.until(&format!("document.activeElement === {button} && !document.querySelector('[role=menu]')"));

    for (key, title) in [("tea", "Tea"), ("cake", "Cake")] {
        tab.page(key, title, "leaf");
        tab.post("/v1/do/page.trash", &json!({"key": key, "saw": 1}));
    }
    tab.until(&format!("{button}.textContent === 'Trash (2)'"));
    opens(&mut tab, "Click to bring back");
    let heard = tab.browser.heard();
    for one in ["menuitem \"Cake\"", "menuitem \"Tea\""] {
        assert!(heard.iter().any(|line| line.contains(one)), "{one} in {heard:#?}");
    }
    // The newest is the first one.
    tab.until("document.activeElement?.innerText === 'Cake'");
    tab.browser.press(&["ArrowDown", "Enter"]);
    tab.until(
        "location.pathname.endsWith('/pages/tea') && document.querySelector('h1')?.textContent === 'Tea'",
    );
    tab.until(&format!("{button}.textContent === 'Trash (1)'"));
    tab.until("document.querySelector('#side [aria-label=\"More for Tea\"]')");

    // Tags of others are only words there.
    tab.page("odd", "<img src=x onerror=broken.push(1)>", "leaf");
    tab.post("/v1/do/page.trash", &json!({"key": "odd", "saw": 1}));
    tab.until(&format!("{button}.textContent === 'Trash (2)'"));
    opens(&mut tab, "<img src=x onerror=broken.push(1)>");
    assert_eq!(tab.run("document.querySelectorAll('[role=menu] img').length"), 0);
    tab.ends_clean();
}

/// Who only reads sees what is in the trash and brings nothing back, and on a phone nothing of it is cut off.
#[test]
#[ignore = "it needs a browser"]
fn the_trash_on_a_phone_and_for_who_only_reads() {
    let (mut tab, address) = Tab::in_a_new_space("Shop");
    tab.page("tea", "A tea with a name that is far too long for the small window of a phone", "leaf");
    tab.post("/v1/do/page.trash", &json!({"key": "tea", "saw": 1}));
    let reader = tab.door.folder().key(&address, "people/cy", "read").1;
    tab.door.sign_in_with(&reader);
    let button = "document.querySelector('#side .ft > button')";
    tab.go("/today", &format!("{button}?.textContent === 'Trash (1)'"));
    tab.run(&format!("{button}.focus()"));
    tab.browser.press(&["Enter"]);
    tab.until("document.querySelector('[role=menu]')?.innerText.includes('A tea with a name')");
    assert_eq!(
        tab.run("document.querySelector('[role=menu]').innerText.includes('Click to bring back')"),
        false
    );
    tab.browser.press(&["Escape"]);

    sized(&mut tab.browser, 375, 700);
    tab.go("/today", "document.querySelector('#bar button')");
    tab.run("document.querySelector('#bar button').click()");
    tab.until(&format!("{button}?.getBoundingClientRect().left >= 0"));
    tab.run(&format!("{button}.focus()"));
    tab.browser.press(&["Enter"]);
    tab.until("document.querySelector('[role=menu]')?.innerText.includes('A tea with a name')");
    let cut = "(({ left, right }) => left < 0 || right > innerWidth)(document.querySelector('[role=menu]').getBoundingClientRect()) || document.documentElement.scrollWidth > innerWidth";
    assert_eq!(tab.run(cut), false, "nothing is cut off");
    tab.ends_clean();
}

/// Each of the three lists has a second way to look at it, and it holds the same.
#[test]
#[ignore = "it needs a browser"]
fn a_list_can_be_looked_at_in_another_way() {
    let (mut tab, _) = a_shop();
    let shown = "document.querySelector('.vbar [aria-current]').textContent.trim()";
    for (path, other, address, there) in [
        ("/people", "Table", "/people?view=table", ".grid2 tbody th a"),
        ("/journal", "By kind", "/journal?view=kind", ".board .card a"),
        ("/tasks", "Board", "/tasks?view=board", ".board"),
        ("/tasks", "By page", "/tasks?view=page", "section[aria-label=\"On no page\"] li"),
    ] {
        tab.go(path, "document.querySelector('.vbar')");
        assert_eq!(tab.run(shown), if path == "/tasks" { "By person" } else { "All" });
        tab.run(&format!(
            "[...document.querySelectorAll('.vbar a')].find((it) => it.textContent.trim() === '{other}').click()"
        ));
        tab.until(&format!(
            "location.pathname + location.search === '{address}' && document.querySelector('{there}')"
        ));
        assert_eq!(tab.run(shown), other);
    }
    tab.ends_clean();
}
