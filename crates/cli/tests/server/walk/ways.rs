//! Work that follows a page, in a real browser: from the words of the page to the signature. What a program can hold
//! about it is held here. Nobody has listened to it with a screen reader, and Safari was not tried.

use serde_json::{Value, json};

use super::frame::Tab;
use super::parts::has;
use super::writing::{TEXT, can_be_read};
use crate::mandates::in_a_month;

const PAGE: &str = "handbook/release";
const HOW: &str = "\
We do it when enough is ready.

- Maker: builder
- Tester: checker

1. The maker puts everything together.
2. The tester tries it, and goes through [What we check](what-we-check.md).
3. The maker writes what is new, and puts it into [News](../news.md).
4. Ana reads all of it and signs it.
";
/// What stands between the title and the text, with each run of spaces as one.
const WAY: &str = "(document.querySelector('#way')?.innerText ?? '').replace(/\\s+/g, ' ')";
/// The buttons there that are no step.
const ACTS: &str =
    "[...document.querySelectorAll('#way button:not(.stp)')].map((it) => it.ariaLabel ?? it.innerText)";
const HERE: &str = "(document.activeElement.ariaLabel ?? document.activeElement.innerText)";

const PRESSED: &str = "[...document.querySelectorAll('.stp')].map((it) => it.ariaPressed)";

struct Shop {
    tab: Tab,
    builder: String,
    checker: String,
}

impl Shop {
    /// A shop with two agents, and a page that says how a release goes.
    fn new() -> Self {
        let (tab, address) = Tab::in_a_new_space("Tea shop");
        let agent = |name: &str| {
            let key = tab.door.folder().key(&address, name, "work").1;
            tab.post("/v1/do/member.place", &json!({"agent": name, "stands": "team"}));
            key
        };
        let (builder, checker) = (agent("agents/builder"), agent("agents/checker"));
        for (key, title, text) in [
            ("handbook/what-we-check", "What we check", "- The prices are right."),
            ("news", "News", "What is new."),
            (PAGE, "How we release", HOW),
        ] {
            tab.post("/v1/do/page.save", &json!({"key": key, "title": title, "text": text}));
        }
        Self { tab, builder, checker }
    }

    /// The page of a work here says who signed it, with its steps, and asks for nothing.
    fn is_signed(&mut self, part: &str) {
        self.tab.until(&format!(
            "document.querySelector('{part} .state')?.innerText.startsWith('Signed by Ana') && document.querySelector('{part}').innerText.includes('All steps are done.')"
        ));
        let approve = format!(
            "[...document.querySelectorAll('{part} button')].some((it) => it.innerText === 'Approve') || document.querySelector('{part}').innerText.includes('Draft, only')"
        );
        assert_eq!(self.tab.run(&approve), false, "{part}");
    }

    /// The same, and Ana said yes to the steps.
    fn ready() -> Self {
        let shop = Self::new();
        shop.tab.post("/v1/do/steps.read", &json!({"key": PAGE}));
        shop.tab.post("/v1/do/steps.decide", &json!({"key": PAGE, "saw": 1, "what": "approve"}));
        shop
    }

    #[track_caller]
    fn tool(&self, key: &str, name: &str, given: &Value) -> Value {
        let server = self.tab.door.server();
        server.as_ref().unwrap().tool(key, name, given).unwrap()
    }

    /// The agent takes the step that waits for it, and hands in this page.
    #[track_caller]
    fn hands_in(&self, key: &str, page: Option<(&str, &str)>) {
        let held = self.tool(key, "claim", &json!({}))["held"].clone();
        let pages: Vec<Value> = page
            .iter()
            .map(|(key, title)| json!({"key": key, "title": title, "markdown": "Words"}))
            .collect();
        self.tool(key, "push", &json!({"held": held, "documents": pages, "note": "x", "done": true}));
    }

    /// The agent takes the step that waits for it, over HTTP. Only the program that took it goes on with it.
    #[track_caller]
    fn takes(&self, key: &str) -> Value {
        self.tab.post_as(key, "/v1/do/task.claim", &json!({}))["held"].clone()
    }

    #[track_caller]
    fn way_says(&mut self, words: &str) {
        self.tab.until(&format!("{WAY}.includes({})", json!(words)));
    }

    /// Writes into the one line that is open, and sends it.
    #[track_caller]
    fn answers(&mut self, asked: &str, words: &str) {
        self.tab.until(&format!("document.activeElement.matches('input') && {HERE} === {}", json!(asked)));
        self.tab.browser.write(words);
        self.tab.browser.press(&["Enter"]);
    }

    #[track_caller]
    fn has_acts(&mut self, wanted: &Value) {
        assert_eq!(&self.tab.run(ACTS), wanted);
    }
}

/// The whole way: make steps, yes, start, agents work, send back, sign, and stop another one.
#[test]
#[ignore = "it needs a browser"]
fn a_page_becomes_steps_and_work_follows_them() {
    let mut shop = Shop::new();
    shop.tab.opens(PAGE);
    shop.tab.presses("More");
    shop.tab.until("document.querySelectorAll('[role=menuitem]').length > 0");
    has(&shop.tab.browser.heard(), "menuitem \"Make steps out of it");
    shop.tab.presses("Make steps out of it");
    shop.way_says("These steps were read from the text. Are they right?");
    // Whoever cannot see the box hears that it came.
    shop.tab
        .until("document.querySelector('#way [role=status]').textContent.includes('The steps were read')");
    let heard = shop.tab.browser.heard();
    for wanted in [
        "group \"Steps of How we release\"",
        "button \"1. Puts everything together Maker: builder\"",
        "button \"Yes, work like this\"",
        "button \"Read again\"",
        "button \"No\"",
    ] {
        has(&heard, wanted);
    }
    // A step says the sentence that it came from, and where its links lead.
    shop.tab.run("document.querySelectorAll('.stp')[1].focus()");
    assert_eq!(shop.tab.run(PRESSED), json!(["false", "false", "false", "false"]));
    shop.tab.browser.press(&["Enter"]);
    shop.way_says("In the text: “The tester tries it, and goes through What we check.” With What we check");
    assert_eq!(
        shop.tab.run("document.querySelector('#way a.nm').getAttribute('href').endsWith('what-we-check')"),
        true
    );
    assert_eq!(shop.tab.run(PRESSED), json!(["false", "true", "false", "false"]));
    can_be_read(&mut shop.tab);
    shop.tab.presses("Yes, work like this");
    shop.way_says("How it runs");
    shop.tab.until("document.body.innerText.includes('New work follows these steps.')");
    assert!(!shop.tab.run(WAY).as_str().unwrap().contains("Are they right?"));

    // One line starts it. Escape leaves it, and the keyboard is where it was.
    shop.tab.presses("Start");
    shop.tab.until("document.activeElement.matches('input')");
    shop.tab.browser.press(&["Escape"]);
    shop.tab.until(&format!("{HERE} === 'Start'"));
    shop.tab.browser.press(&["Enter"]);
    shop.answers("It follows How we release", "Release 14");
    shop.tab.until(&format!("document.title.startsWith('Release 14') && {TEXT} !== null"));
    shop.way_says("Waits for builder. It takes this up when it works, wherever it runs.");
    shop.has_acts(&json!(["Stop", "Done by hand"]));

    // The page goes on by itself while agents work.
    shop.hands_in(&shop.builder, Some(("release/all", "All of it")));
    shop.way_says("Waits for checker.");
    let held = shop.tool(&shop.checker, "claim", &json!({}))["held"].clone();
    shop.way_says("checker works on it…");
    shop.has_acts(&json!(["Stop", "All of it: Stays with this work"]));
    shop.tool(&shop.checker, "push", &json!({"held": held, "documents": [], "note": "x", "done": true}));
    shop.hands_in(&shop.builder, Some(("release/news-14", "What is new in 14")));

    // Now it is Ana's turn, and what a yes covers stands before the button.
    shop.way_says("Your yes is needed. Read what was made:");
    let heard = shop.tab.browser.heard();
    for wanted in [
        "group \"What it made\"",
        "link \"All of it\"",
        "button \"All of it: Stays with this work\" hasPopup=\"dialog\" expanded=false",
        "button \"What is new in 14: Goes to News\"",
        "button \"Yes, sign it\"",
        "button \"Send back\" hasPopup=\"menu\" expanded=false",
    ] {
        has(&heard, wanted);
    }
    let order = "[...document.querySelectorAll('#way .out a, #way button.main')].map((it) => it.innerText)";
    assert_eq!(shop.tab.run(order), json!(["All of it", "What is new in 14", "Yes, sign it"]));
    can_be_read(&mut shop.tab);

    // Back to the third step, with what is wrong. The agent does it again.
    shop.tab.presses("Send back");
    shop.tab.until("document.querySelectorAll('[role=menuitem]').length === 3");
    shop.tab.presses("3. ");
    shop.answers("What is wrong?", "Milk costs 1.50");
    shop.way_says("Waits for builder.");
    shop.way_says("Milk costs 1.50");
    let again = shop.tool(&shop.builder, "claim", &json!({}));
    assert!(again.to_string().contains("Milk costs 1.50"), "{again}");
    let page = json!({"key": "release/news-14", "saw": 1, "title": "What is new in 14", "markdown": "Milk costs 1.50"});
    let push = json!({"held": again["held"], "documents": [page], "note": "x", "done": true});
    shop.tool(&shop.builder, "push", &push);
    shop.way_says("Your yes is needed.");

    // A place for the first result, found by its name.
    shop.tab.presses("All of it: Stays with this work");
    shop.tab.until("document.activeElement.matches('input')");
    shop.tab.browser.write("What we");
    // It takes the first one that is found, and the words can be in others too.
    shop.tab.until("document.querySelector('.menu button').innerText.startsWith('What we check')");
    shop.tab.browser.press(&["Enter"]);
    shop.tab.until(&format!("{HERE} === 'All of it: Goes to What we check'"));

    // Somebody else changes a place while Ana reads. There is no yes to press before she took the new list.
    let sign = "[...document.querySelectorAll('#way button')].filter((it) => it.innerText === 'Yes, sign it' && !it.disabled).length";
    shop.tab.until(&format!("{sign} === 1"));
    let ben = shop.tab.door.folder().key(&shop.tab.space(), "people/ben", "work").1;
    let run = shop.tab.get("/v1/runs?of=handbook/release")["runs"][0]["run"].clone();
    let story = shop.tab.get(&format!("/v1/run?run={}", run.as_str().unwrap()));
    let news =
        story["sign"].as_array().unwrap().iter().find(|one| one["title"] == "What is new in 14").unwrap();
    let place = json!({"run": run, "result": news["what"]["key"], "saw": news["what"]["version"], "place": "handbook/news-14"});
    shop.tab.post_as(&ben, "/v1/do/run.place", &place);
    shop.way_says("“What is new in 14” goes to another place now.");
    assert_eq!(shop.tab.run(sign), 0);
    shop.tab.presses("I have read it");
    shop.tab.until(&format!("{sign} === 1"));
    assert_eq!(shop.tab.run("document.activeElement.innerText.startsWith('Your yes is needed.')"), true);

    shop.tab.presses("Yes, sign it");
    shop.way_says("All steps are done.");
    shop.tab.until("document.body.innerText.includes('2 results are in their places now.')");
    shop.way_says("In Handbook");
    shop.has_acts(&json!([]));

    // The page of the work says who signed it, and so does the same page beside another one, with its steps.
    shop.is_signed("#main");
    let own = story["work"]["page"]["key"].as_str().unwrap().to_owned();
    shop.tab.go(
        &format!("/pages/news?beside={}", own.replace('/', "%2F")),
        "document.querySelector('#beside .state')",
    );
    shop.is_signed("#beside");

    // The page shows how much went this way, and the next one is stopped.
    shop.tab.opens(PAGE);
    shop.way_says("1 done");
    shop.tab.presses("Start");
    shop.answers("It follows How we release", "Release 15");
    shop.tab.until("document.title.startsWith('Release 15')");
    shop.tab.presses("Stop");
    shop.answers("Why? What was made stays.", "We wait for the tea");
    shop.way_says("Stopped by Ana: We wait for the tea");
    shop.has_acts(&json!([]));
    shop.tab.ends_clean();
}

/// A no needs no words, and the words of the page can be read again.
#[test]
#[ignore = "it needs a browser"]
fn steps_get_a_no_and_a_changed_text_says_so() {
    let mut shop = Shop::ready();
    shop.tab.opens(PAGE);
    shop.way_says("How it runs");
    shop.has_acts(&json!(["Start"]));
    let text = HOW.replace("puts everything together", "collects what is finished");
    let version = super::writing::version_of(&shop.tab, PAGE);
    let page = json!({"key": PAGE, "saw": version, "title": "How we release", "text": text});
    shop.tab.post("/v1/do/page.save", &page);
    shop.way_says("The text changed. New work still follows the steps above.");
    shop.tab.presses("Read the steps again");
    shop.way_says("Are they right?");
    shop.way_says("Collects what is finished");
    // The same words again give nothing new, and the page says so.
    shop.tab.presses("Read again");
    shop.tab.until("document.body.innerText.includes('The text says the same as before.')");
    shop.tab.presses("No");
    shop.tab.until(&format!("!{WAY}.includes('Are they right?')"));
    // What was approved before goes on.
    shop.way_says("Puts everything together");
    shop.tab.ends_clean();
}

/// Whoever says yes is told if the steps are not those of the text, and what a signature does not cover.
#[test]
#[ignore = "it needs a browser"]
fn a_yes_says_what_it_is_not_about() {
    let mut shop = Shop::new();
    shop.tab.post("/v1/do/steps.read", &json!({"key": PAGE}));
    shop.tab.opens(PAGE);
    shop.way_says("These steps were read from the text. Are they right?");
    let text = HOW.replace("puts everything together", "collects what is finished");
    let version = super::writing::version_of(&shop.tab, PAGE);
    let page = json!({"key": PAGE, "saw": version, "title": "How we release", "text": text});
    shop.tab.post("/v1/do/page.save", &page);
    shop.way_says("The text changed after these steps were read.");
    assert_eq!(shop.tab.run("document.querySelector('#way button.main').innerText"), "Read again");
    assert!(!shop.tab.run(WAY).as_str().unwrap().contains("Are they right?"));
    shop.tab.presses("Read again");
    shop.way_says("These steps were read from the text. Are they right?");
    shop.way_says("Collects what is finished");
    shop.tab.presses("Yes, work like this");
    shop.way_says("How it runs");

    // The builder makes a mandate too. It waits where it stands, and the signature is no yes to it.
    let work = shop.tab.post("/v1/do/run.follow", &json!({"key": PAGE, "line": "Release 14"}));
    let held = shop.takes(&shop.builder);
    let terms = json!({"covers": {"from": ["agents"]}, "until": in_a_month(), "sample": 0});
    let mandate = shop.tab.door.server().as_ref().unwrap().mandate(&shop.builder, &terms);
    let all = json!({"_artifact": {"title": "All of it", "body": {"markdown": "Words"}}});
    let made =
        json!([{"key": "release/all", "artifact": all}, {"key": "shop/mandates/tea", "artifact": mandate}]);
    let push = json!({"held": held, "artifacts": made, "note": "x", "done": true});
    shop.tab.post_as(&shop.builder, "/v1/team/push", &push);
    shop.hands_in(&shop.checker, None);
    shop.hands_in(&shop.builder, None);
    shop.tab.opens(work["page"]["key"].as_str().unwrap());
    shop.way_says("Your yes is needed. Read what was made:");
    let not_in_it = "document.querySelector('#way [aria-label=\"Not part of this yes\"]')";
    shop.tab.until(&format!("{not_in_it}?.innerText.includes('A mandate needs a yes of its own')"));
    assert_eq!(shop.tab.run(&format!("{not_in_it}.querySelector('a').innerText")), "A mandate");
    let covered = "document.querySelector('#way [aria-label=\"What it made\"]').innerText";
    assert!(!shop.tab.run(covered).as_str().unwrap().contains("A mandate"));
    can_be_read(&mut shop.tab);
    shop.tab.presses("Yes, sign it");
    shop.way_says("All steps are done.");
    let left = shop.tab.get("/v1/mandates")["mandates"].clone();
    assert!(left.as_array().unwrap().iter().all(|one| !one["approved"].is_u64()), "{left}");
    shop.tab.ends_clean();
}

/// An agent asks, and the person answers where the work stands.
#[test]
#[ignore = "it needs a browser"]
fn a_question_is_answered_in_the_box_of_the_work() {
    let mut shop = Shop::ready();
    let work = shop.tab.post("/v1/do/run.follow", &json!({"key": PAGE, "line": "Release 14"}));
    let held = shop.takes(&shop.builder);
    shop.tab.post_as(&shop.builder, "/v1/do/task.ask", &json!({"held": held, "question": "Which milk?"}));
    shop.tab.opens(work["page"]["key"].as_str().unwrap());
    shop.way_says("builder asks: “Which milk?”");
    shop.tab.presses("Answer");
    shop.answers("Your answer", "The one from the farm");
    shop.way_says("Waits for builder.");
    let again = shop.tool(&shop.builder, "claim", &json!({}));
    assert!(again.to_string().contains("The one from the farm"), "{again}");
    shop.tab.ends_clean();
}

/// The page of the space shows each way of working, and starts one.
#[test]
#[ignore = "it needs a browser"]
fn the_space_says_how_the_work_runs() {
    let mut shop = Shop::new();
    let panel = "document.querySelector('[aria-labelledby=ways]')?.innerText ?? ''";
    shop.tab.go("/pages", "document.querySelector('.pages-here')?.innerText === 'Pages'");
    assert_eq!(shop.tab.run(panel), "", "without a way of working nothing is said of one");
    shop.tab.post("/v1/do/steps.read", &json!({"key": PAGE}));
    shop.tab.post("/v1/do/steps.decide", &json!({"key": PAGE, "saw": 1, "what": "approve"}));
    shop.tab.until(&format!("({panel}).includes('How we release')"));
    let heard = shop.tab.browser.heard();
    has(&heard, "heading \"How the work runs\" level=2");
    has(&heard, "button \"Start How we release\"");
    shop.tab.presses("Start How we release");
    shop.answers("It follows How we release", "Release 14");
    shop.tab.until("document.title.startsWith('Release 14')");
    shop.way_says("Follows How we release");
    shop.tab.ends_clean();
}

/// Nobody writes a page where a program stored a single fact.
#[test]
#[ignore = "it needs a browser"]
fn the_address_of_a_fact_leads_to_the_fact() {
    let mut tab = Tab::new();
    let fact = json!({"value": 3, "kind": "asserted", "status": "proposed", "rests_on": []});
    let write = json!({"writes": [{"key": "shop/price", "fact": fact}], "expected": [{"key": "shop/price", "version": null}]});
    tab.post("/v1/store/commit", &write);
    let link =
        "[...document.querySelectorAll('#main a')].find((it) => it.innerText === 'Open what stands here')";
    tab.go("/pages/shop/price", &format!("{link}?.getAttribute('href').endsWith('/w/shop/price')"));
    assert_eq!(
        tab.run("document.querySelector('#title[contenteditable], textarea#title, input#title')"),
        json!(null)
    );
    // Where nothing stands, the page is empty and can be written.
    tab.go("/pages/shop/nothing", &format!("{TEXT} !== null"));
    tab.ends_clean();
}
