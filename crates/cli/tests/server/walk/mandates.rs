//! What a mandate accepted and left to a person, in a real browser: in Today, in the list of the pages, and on the page
//! where a person decides.

use serde_json::{Value, json};

use super::frame::{Tab, a_shop, shot};
use super::parts::{READ, has, sized};
use super::writing::can_be_read;
use crate::client::commit;
use crate::mandates::in_a_month;

fn tea(words: &str) -> Value {
    json!({"_artifact": {"title": "Tea", "body": {"markdown": format!("# Tea\n\n{words}\n")}}})
}

/// `mandates/tea-prices` gets the title "Tea prices", as from a folder without a heading.
fn title(key: &str) -> String {
    let words = key.rsplit('/').next().unwrap_or(key).replace('-', " ");
    words[..1].to_uppercase() + &words[1..]
}

/// Two mandates over what an agent writes below `shop/market`. One page is accepted, and one is left by both.
fn a_market() -> (Tab, String) {
    let (tab, address) = a_shop();
    let writer = tab.door.folder().key(&address, "agents/writer", "work").1;
    let give = |name: &str, checks: Value| {
        let key = format!("mandates/{name}");
        let terms = json!({
            "covers": {"scope": "shop/market", "from": ["agents"]},
            "until": in_a_month(), "sample": 100, "check": checks,
        });
        {
            let server = tab.door.server();
            let server = server.as_ref().unwrap();
            let mut folder = server.mandate(&writer, &terms);
            folder["_artifact"]["title"] = json!(title(name));
            server.write(&writer, &key, &folder, "proposed").is(200);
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
    let reader = tab.door.folder().key(&address, "people/cy", "read").1;
    (tab, reader)
}

#[test]
#[ignore = "it needs a browser"]
fn what_a_mandate_did_is_seen_and_is_no_approval() {
    let (mut tab, _) = a_market();
    tab.go("/today", "document.querySelector('details.mandate')");
    let heard = tab.browser.heard();
    for wanted in [
        "heading \"Agents may not do this alone\" level=2",
        "heading \"Done without asking you\" level=2",
        "heading \"Done without asking: a few to check\" level=2",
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

/// The page itself says it too, apart from what a person approved, and also to somebody who only reads.
#[test]
#[ignore = "it needs a browser"]
fn a_page_says_what_a_mandate_did_with_it() {
    let (mut tab, reader) = a_market();
    let owner = tab.key.clone();
    let about = "document.querySelector('#page .state')?.innerText";
    let part = "document.querySelector('#yes')?.innerText";
    for login in [None, Some(reader)] {
        if let Some(login) = &login {
            tab.door.sign_in_with(login);
        }
        tab.go("/pages/shop/market/green", &format!("{about} && {part}?.includes('given by')"));
        let words = tab.run(about).as_str().unwrap().to_owned();
        assert!(words.starts_with("Accepted under "), "{words}");
        assert!(words.contains(", and approved by nobody"), "{words}");
        assert_eq!(tab.run("document.querySelector('#page').innerText.includes('Approved by')"), false);
        can_be_read(&mut tab);

        // Two mandates left this one to a person, each with its reason.
        tab.go("/pages/shop/market/black", &format!("{part}?.includes('left it to a person too')"));
        let words = tab.run(part).as_str().unwrap().to_owned();
        for wanted in ["New pages", "Only new", "it replaces version 1"] {
            assert!(words.contains(wanted), "{wanted} is missing in {words}");
        }
        assert_eq!(
            tab.run("!document.querySelector('#page .state').innerText.includes('Accepted under')"),
            true,
            "nobody accepted it"
        );
    }

    // The name leads to what the mandate says.
    tab.go("/pages/shop/market/green", about);
    tab.run("document.querySelector('#page .state a[href*=\"/trust/\"]').click()");
    tab.until("location.pathname.endsWith('/trust/new-pages') && document.querySelector('h1')?.textContent === 'New pages'");
    tab.until("document.querySelector('#main').innerText.toLowerCase().includes('market')");
    // Whoever writes the address of a mandate as that of a page gets there too, and nobody writes a page there.
    tab.door.sign_in_with(&owner);
    tab.go("/pages/mandates/new-pages", "location.pathname.endsWith('/trust/new-pages') && document.querySelector('#main').innerText.toLowerCase().includes('market')");
    assert_eq!(tab.run("!document.querySelector('#doc, [data-begins]')"), true);
    tab.ends_clean();
}

#[test]
#[ignore = "it needs a browser"]
fn each_word_about_a_mandate_can_be_read() {
    let (mut tab, _) = a_market();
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

/// The prices of a shop: a person gave a mandate for them, and an agent writes them below `shop/prices`.
struct Prices {
    tab: Tab,
    writer: String,
}

fn terms(more: &Value) -> Value {
    let mut terms = json!({
        "covers": {"scope": "shop/prices", "from": ["agents"]}, "until": in_a_month(), "sample": 20, "over_people": true,
        "check": [{"rule": "moves-at-most", "percent": 20}],
    });
    for (name, value) in more.as_object().unwrap() {
        terms[name] = value.clone();
    }
    terms
}

impl Prices {
    fn new() -> Self {
        let (tab, address) = a_shop();
        let writer = tab.door.folder().key(&address, "agents/writer", "work").1;
        let shop = Self { tab, writer };
        shop.tab.page("shop/prices", "Prices of tea", "cart");
        let policy = json!({"_artifact": {"title": "Buying from suppliers", "body": {"markdown": "Ask for two offers."}}});
        shop.tab
            .post("/v1/team/push", &json!({"artifacts": [{"key": "policies/buying", "artifact": policy}]}));
        shop.yes("policies/buying", 1);
        shop.write("mandates/tea-prices", None, &terms(&json!({"sample": 100})));
        shop.write(
            "mandates/new-pages",
            None,
            &terms(&json!({"covers": {"scope": "website", "from": ["agents"]}})),
        );
        shop.yes("mandates/tea-prices", 1);
        shop.yes("mandates/new-pages", 1);
        for tea in ["green", "black", "white"] {
            let key = format!("shop/prices/{tea}");
            shop.write(&key, None, &json!(4.0));
            shop.yes(&key, 1);
            shop.write(&key, Some(1), &json!(4.2));
        }
        shop.write("shop/prices/white", Some(2), &json!(9));
        shop
    }

    fn write(&self, key: &str, saw: Option<u64>, value: &Value) {
        if key.contains("mandates/") && value.get("covers").is_some() {
            let mut folder = self.tab.door.server().as_ref().unwrap().mandate(&self.writer, value);
            folder["_artifact"]["title"] = json!(title(key));
            return self.write(key, saw, &folder);
        }
        let mut one = commit(key, value, "proposed");
        one["expected"][0]["version"] = json!(saw);
        one["writes"][0]["fact"]["evidence"] =
            json!([{"source": "mail/harbour", "quote": "From Monday: 4.2."}]);
        self.tab.post_as(&self.writer, "/v1/store/commit", &one);
    }

    fn yes(&self, key: &str, saw: u64) {
        self.tab.post("/v1/team/review", &json!({"key": key, "saw": saw, "act": "approve"}));
    }

    fn price(&self, tea: &str) -> Value {
        let key = format!("shop/prices/{tea}");
        let got = self.tab.post("/v1/store/get", &json!({"keys": [key]}));
        got["records"][0]["fact"]["value"].clone()
    }

    fn words(&mut self) -> String {
        self.tab.run("document.querySelector('#page').innerText").as_str().unwrap().to_owned()
    }

    fn press(&mut self, name: &str) {
        self.tab.run("document.querySelector('#scroll').focus()");
        self.tab.tab_to(name);
        self.tab.browser.press(&["Enter"]);
    }

    #[track_caller]
    fn shows(&mut self, words: &str) {
        self.tab.until(&format!("document.body.innerText.includes({})", json!(words)));
    }
}

const TEA_PRICES: &str = "/trust/tea-prices";
const IS_TOLD: &str = "document.querySelector('.one-mandate details')";

/// Scenario: trust-page: Pause all
/// Scenario: trust-page: One of them goes on
#[test]
#[ignore = "it needs a browser"]
fn all_are_paused_and_one_goes_on() {
    let mut shop = Prices::new();
    shop.tab
        .go("/trust?mandates", "document.querySelectorAll('ul[aria-label=\"Mandates\"] li').length === 2");
    has(&shop.tab.browser.heard(), "heading \"Mandates\" level=1");
    assert!(shop.words().contains("3 accepted, 4 left to you"), "{}", shop.words());
    shop.press("More");
    shop.tab.until("document.querySelector('[role=menuitem]')");
    shop.tab.browser.write("pause");
    shop.tab.browser.press(&["Enter"]);
    let paused =
        "[...document.querySelectorAll('#page .tag')].filter((it) => it.textContent === 'Paused').length";
    shop.tab.until(&format!("{paused} === 2"));
    shop.shows("by you, today");
    shop.press("More");
    shop.tab.until("document.querySelector('[role=menuitem]')?.textContent === 'Let them go on'");
    shop.tab.browser.press(&["Escape"]);
    shop.write("shop/prices/green", Some(2), &json!(4.3));

    shop.press("Tea prices");
    shop.tab.until(&format!("location.pathname === '{TEA_PRICES}' && {IS_TOLD}"));
    shop.shows("Paused by you, today. Every change is left to a person.");
    shop.press("Let it go on");
    shop.tab.until("!document.querySelector('.one-mandate .banner')");
    shop.write("shop/prices/black", Some(2), &json!(4.3));
    shop.shows("4 accepted, 4 of them today");
    shop.tab.go("/trust?mandates", &format!("{paused} === 1"));
    let other = "[...document.querySelectorAll('li')].find((it) => it.textContent.includes('Paused')).textContent.includes('New pages')";
    assert_eq!(shop.tab.run(other), true, "letting one go on starts no other");
    shop.tab.ends_clean();
}

/// Scenario: trust-page: Something changed in between
#[test]
#[ignore = "it needs a browser"]
fn what_it_accepted_is_taken_back_in_two_steps() {
    let mut shop = Prices::new();
    shop.tab.go(TEA_PRICES, IS_TOLD);
    shop.press("Take back what it accepted");
    shop.shows("3 changes. 2 go back to the value from before.");
    shop.shows("One stays, because someone changed or refused it since");
    assert_eq!(shop.price("green"), json!(4.2), "the first step writes nothing");
    // A person corrects one while the numbers are read.
    shop.tab.post("/v1/store/commit", &{
        let mut one = commit("shop/prices/green", &json!(4.1), "proposed");
        one["expected"][0]["version"] = json!(2);
        one
    });
    shop.press("Take 2 back");
    shop.shows("Something changed since you looked, so nothing is taken back.");
    assert_eq!((shop.price("green"), shop.price("black")), (json!(4.1), json!(4.2)));
    shop.shows("1 goes back");
    shop.press("Take 1 back");
    shop.shows("1 change is back to the value from before");
    assert_eq!((shop.price("green"), shop.price("black")), (json!(4.1), json!(4.0)));
    shop.tab.ends_clean();
}

/// Scenario: trust-page: Someone asks why a price counts
#[test]
#[ignore = "it needs a browser"]
fn the_way_of_a_price_is_told_to_its_end() {
    let mut shop = Prices::new();
    shop.tab.go(TEA_PRICES, IS_TOLD);
    shop.tab.run(&format!("{IS_TOLD}.querySelector('summary').click()"));
    shop.tab.until("document.querySelector('.trail')?.innerText.includes('No person approved it')");
    let trail = shop.tab.run("document.querySelector('.trail').innerText").as_str().unwrap().to_owned();
    for part in [
        "From Monday: 4.2.",
        "writer wrote it",
        "Changes only a little:",
        "at its version 1",
        "Ana gave the mandate today",
    ] {
        assert!(trail.contains(part), "{part} is missing in {trail}");
    }
    // Trying it writes nothing.
    shop.press("See what it would have done in the last 30 days");
    shop.shows("This only looks. It changed nothing.");
    shop.shows("It moves from 4.2 to 9");
    shop.tab.ends_clean();
}

/// Scenario: trust-page: One of them had been refused
/// Scenario: trust-page: A person wants it different
#[test]
#[ignore = "it needs a browser"]
fn a_sentence_becomes_a_mandate_after_a_yes() {
    let mut shop = Prices::new();
    for (cup, act) in [("mug", "refuse"), ("bowl", "approve")] {
        let key = format!("shop/cups/{cup}");
        shop.write(&key, None, &json!(2.0));
        shop.yes(&key, 1);
        shop.write(&key, Some(1), &json!(2.1));
        shop.tab.post("/v1/team/review", &json!({"key": key, "saw": 2, "act": act, "text": "So."}));
    }
    shop.tab.go("/trust?mandates", "document.querySelector('a[href=\"/trust?new\"]')");
    shop.press("New mandate");
    shop.tab.until("document.activeElement.ariaLabel === 'What may happen without asking you?'");
    shop.tab.browser.write("Take over the prices of cups.");
    shop.tab.browser.key("Enter");
    shop.shows("writer got it as a task.");
    let task = shop.tab.run("document.querySelector('.ans a').getAttribute('href').split('/t/')[1]");
    let task = json!(format!("sys/tasks/{}", task.as_str().unwrap()));
    shop.tab.post_as(&shop.writer, "/v1/team/claim", &json!({"task": task}));
    let cups = terms(&json!({"covers": {"scope": "shop/cups", "from": ["agents"]}}));
    shop.write("mandates/cup-prices", None, &cups);

    shop.tab.go("/trust", "document.querySelector('[aria-label=\"Waits for you\"] li')");
    shop.shows("writer made this mandate from your sentence");
    shop.press("Cup prices");
    shop.shows("You said: “Take over the prices of cups.” writer made this of it:");
    shop.shows("2 of 4 changes taken over. A person refused or corrected one of these:");
    let is_before = "document.querySelector('[aria-label=\"What a person refused or corrected\"] li').compareDocumentPosition(document.querySelector('.button.main')) === Node.DOCUMENT_POSITION_FOLLOWING";
    assert_eq!(shop.tab.run(is_before), true, "it stands before the yes");
    let yes =
        "[...document.querySelectorAll('button')].find((it) => it.textContent.startsWith('Yes, until '))";
    shop.tab.until(&format!("{yes} && !{yes}.disabled"));
    shop.press("Change something");
    shop.tab.until("document.activeElement.ariaLabel === 'What should be different?'");
    shop.tab.browser.write("Only down.");
    shop.tab.browser.key("Enter");
    shop.shows("writer is changing it.");
    shop.tab.until(&format!("{yes}.disabled"));
    // The new version is there, so one may say yes to it.
    let cups = terms(&json!({"covers": {"scope": "shop/cups", "from": ["agents"]}, "per_day": 5}));
    shop.write("mandates/cup-prices", Some(1), &cups);
    shop.tab.until(&format!("{yes} && !{yes}.disabled"));
    shop.tab.run(&format!("{yes}.click()"));
    shop.tab.until("location.pathname === '/trust'");
    shop.tab.until(
        "document.querySelectorAll('[aria-label=\"What agents may do without asking\"] li').length === 3",
    );
    shop.tab.ends_clean();
}

#[test]
#[ignore = "it needs a browser"]
fn the_page_of_a_mandate_can_be_read() {
    let mut shop = Prices::new();
    for (width, scheme) in [(1130, "light"), (1130, "dark"), (375, "light"), (375, "dark")] {
        sized(&mut shop.tab.browser, width, 900);
        let wanted = json!({"features": [{"name": "prefers-color-scheme", "value": scheme}]});
        shop.tab.browser.call("Emulation.setEmulatedMedia", &wanted);
        for (path, there) in [
            ("/trust", "document.querySelector('.trust a.button')"),
            (TEA_PRICES, IS_TOLD),
            ("/trust?new", "document.querySelector('.ask')"),
        ] {
            shop.tab.go(path, there);
            if path == TEA_PRICES {
                shop.press("Take back what it accepted");
                shop.shows("go back");
            }
            if path == TEA_PRICES {
                shop.press("Change the words");
            }
            for size in ["", "200%"] {
                shop.tab.run(&format!("document.documentElement.style.fontSize = '{size}'"));
                assert_eq!(shop.tab.run(READ)["wrong"], json!([]), "{path} {width} {scheme} {size}");
                let fits = "document.querySelector('#scroll').scrollWidth <= document.querySelector('#scroll').clientWidth";
                assert_eq!(shop.tab.run(fits), true, "{path} {width} {size} moves to the side");
            }
        }
    }
    shop.tab.ends_clean();
}

/// The button that holds the value of a property of the mandate for tea.
fn line_of(name: &str) -> String {
    format!(
        "[...document.querySelectorAll('.one-mandate .held')].find((it) => it.ariaLabel.startsWith('{name} of Tea prices'))"
    )
}

/// Scenario: trust-page: A person changes a limit where it stands
/// Scenario: mandates: A person opens one
#[test]
#[ignore = "it needs a browser"]
fn a_limit_is_changed_where_it_stands() {
    for width in [1130, 375] {
        let mut shop = Prices::new();
        sized(&mut shop.tab.browser, width, 900);
        shop.tab.go(TEA_PRICES, IS_TOLD);
        let order = "['.says', '.properties', '.reading'].map((it) => document.querySelector('.one-mandate ' + it).getBoundingClientRect().top)";
        let tops: Vec<f64> = serde_json::from_value(shop.tab.run(order)).unwrap();
        assert!(tops[0] < tops[1] && tops[1] < tops[2], "the sentence, the properties, the words: {tops:?}");
        shop.shows("They explain the mandate and decide nothing");

        let per_day = line_of("Changes a day");
        shop.tab.run(&format!("{per_day}.click()"));
        shop.tab.until("document.activeElement.classList.contains('writing')");
        shop.tab.run("document.activeElement.select()");
        shop.tab.browser.write("many");
        shop.tab.browser.key("Enter");
        shop.shows("Write a whole number");
        shop.tab.run("document.activeElement.select()");
        shop.tab.browser.write("50");
        shop.tab.browser.key("Enter");
        shop.shows("at most 50, not saved");
        shop.tab.run(&format!("{}.click()", line_of("Also what people wrote")));
        shop.shows("2 changes not saved");
        let newest = |shop: &Prices| {
            shop.tab.post("/v1/store/get", &json!({"keys": ["mandates/tea-prices"]}))["records"][0]["version"]
                .clone()
        };
        assert_eq!(newest(&shop), json!(1), "nothing is sent before it is saved");
        shop.press("Save");
        shop.shows("A newer version waits for a yes. Until then the one below holds.");
        shop.shows("at most 50, was at most 100");
        assert_eq!(newest(&shop), json!(2), "both are one version");
        // The older one goes on until somebody says yes, and is not changed any more.
        let writable = "document.querySelectorAll('.one-mandate .held').length === document.querySelector('.one-mandate .properties').querySelectorAll('.held').length";
        assert_eq!(shop.tab.run(writable), true);
        let yes =
            "[...document.querySelectorAll('button')].find((it) => it.textContent.startsWith('Yes, until '))";
        shop.tab.until(&format!("{yes} && !{yes}.disabled"));
        shop.tab.run(&format!("{yes}.click()"));
        shop.tab.until("location.pathname === '/trust'");
        shop.tab.go(TEA_PRICES, IS_TOLD);
        shop.shows("at most 50");
        shop.tab.ends_clean();
    }
}

/// Scenario: trust-page: An agent changed it before
#[test]
#[ignore = "it needs a browser"]
fn what_an_agent_changed_is_told_beside_my_own_change() {
    let mut shop = Prices::new();
    let loose = json!({"per_day": 60, "check": [{"rule": "new-only"}]});
    shop.write("mandates/tea-prices", Some(1), &terms(&loose));
    shop.tab.go(TEA_PRICES, IS_TOLD);
    shop.shows("A newer version waits for a yes.");
    shop.tab.run(&format!("{}.click()", line_of("For you to check")));
    shop.tab.until("document.activeElement.classList.contains('writing')");
    shop.tab.run("document.activeElement.select()");
    shop.tab.browser.write("50");
    shop.tab.browser.key("Enter");
    shop.press("Save");
    shop.shows("50 of 100, if you like, was 100 of 100");
    shop.shows("at most 60, was at most 100");
    let told = "document.querySelector('[aria-label=\"Waits for a yes\"]').innerText";
    for wanted in ["No longer checked", "By at most 20 percent, up or down", "New check"] {
        shop.tab.until(&format!("{told}.includes({})", json!(wanted)));
    }
    shop.tab.ends_clean();
}

/// Scenario: trust-page: Somebody else changed it in between
#[test]
#[ignore = "it needs a browser"]
fn a_change_over_a_newer_version_is_not_saved() {
    let mut shop = Prices::new();
    shop.tab.go(TEA_PRICES, IS_TOLD);
    shop.press("Change the words");
    shop.tab.until("document.activeElement.classList.contains('own-words')");
    shop.tab.browser.write(" And the shop is small.");
    shop.shows("1 change not saved");
    shop.write("mandates/tea-prices", Some(1), &terms(&json!({"per_day": 5})));
    shop.shows("A newer version waits for a yes.");
    shop.shows("Someone changed this mandate meanwhile. What you typed is still here and not saved.");
    assert_eq!(shop.tab.run(&has_button("Save")), false, "first they look at the newer one");
    let got = shop.tab.post("/v1/store/get", &json!({"keys": ["mandates/tea-prices"]}));
    assert_eq!(got["records"][0]["version"], json!(2), "nothing is written over the newer one");
    // What was typed is still there, to copy it.
    shop.tab.until("document.querySelector('.own-words')?.value.includes('And the shop is small.')");
    shop.press("Leave it");
    shop.tab.until("!document.querySelector('.own-words')");
    shop.tab.ends_clean();
}

/// Whether a button with this name is there.
fn has_button(name: &str) -> String {
    format!("[...document.querySelectorAll('button')].some((it) => it.textContent === {})", json!(name))
}

/// Scenario: trust-page: Both changed the same limit
/// Scenario: trust-page: Somebody decided in between
#[test]
#[ignore = "it needs a browser"]
fn what_was_typed_stays_whatever_comes_meanwhile() {
    let mut shop = Prices::new();
    let place = "mandates/tea-prices";
    let says = |shop: &Prices| {
        let story = shop.tab.post("/v1/store/get", &json!({"keys": [place]}));
        story["records"][0]["version"].clone()
    };
    let put = |shop: &mut Prices, line: &str, value: &str| {
        shop.tab.run(&format!("{}.click()", line_of(line)));
        shop.tab.until("document.activeElement.classList.contains('writing')");
        shop.tab.run("document.activeElement.select()");
        shop.tab.browser.write(value);
    };
    shop.write(place, Some(1), &terms(&json!({"per_day": 60})));
    shop.tab.go(TEA_PRICES, IS_TOLD);
    shop.shows("A newer version waits for a yes.");
    shop.press("Change the words");
    shop.tab.until("document.activeElement.classList.contains('own-words')");
    shop.tab.browser.write(" And the shop is small.");
    // A newer one comes while the box is still open. It is shown when the box closes, and not before.
    put(&mut shop, "Changes a day", "50");
    shop.write(place, Some(2), &terms(&json!({"per_day": 70})));
    std::thread::sleep(std::time::Duration::from_secs(1));
    assert_eq!(shop.tab.run("document.activeElement.value"), "50", "the box stays");
    shop.tab.browser.key("Enter");
    shop.shows("at most 70. You typed at most 50, not saved");
    let words = "document.querySelector('.own-words')?.value.includes('And the shop is small.')";
    assert_eq!(shop.tab.run(words), true);
    assert_eq!(shop.tab.run(&has_button("Save")), false, "first they look at the newer one");
    shop.press("Go on with my changes");
    shop.shows("at most 50, not saved");
    shop.shows("2 changes not saved");

    // Somebody says yes to exactly what they see.
    shop.yes(place, 3);
    shop.tab.until("!document.querySelector('[aria-label=\"Waits for a yes\"]')");
    shop.shows("at most 50, not saved");
    assert_eq!(shop.tab.run(words), true);
    shop.press("Save");
    shop.shows("A newer version waits for a yes. Until then the one below holds.");
    shop.shows("at most 50, was at most 70");
    assert_eq!(says(&shop), json!(4));

    // Somebody says no. The approved one stands again, and nothing of the refused one comes back.
    put(&mut shop, "For you to check", "9");
    shop.tab.browser.key("Enter");
    shop.shows("9 of 100, if you like, not saved");
    shop.tab.post("/v1/team/review", &json!({"key": place, "saw": 4, "act": "refuse", "text": "So."}));
    shop.shows("A person said no to the version that you had.");
    shop.shows("You typed 9 of 100, if you like, not saved");
    shop.press("Go on with my changes");
    shop.press("Save");
    shop.shows("A newer version waits for a yes. Until then the one below holds.");
    shop.shows("9 of 100, if you like, was 20 of 100, if you like");
    assert_eq!(says(&shop), json!(5));
    assert_eq!(shop.tab.run("document.body.innerText.includes('was at most 70')"), false, "it is 70 again");
    shop.tab.ends_clean();
}

/// Scenario: trust-page: A mandate is called by its title
/// Scenario: trust-page: A person writes another title
#[test]
#[ignore = "it needs a browser"]
fn another_title_waits_for_its_yes() {
    for width in [1130, 375] {
        let mut shop = Prices::new();
        sized(&mut shop.tab.browser, width, 900);
        shop.tab.go(TEA_PRICES, IS_TOLD);
        assert_eq!(shop.tab.run("document.querySelector('#title').value"), "Tea prices");
        shop.tab.run("document.querySelector('#title').focus(); document.querySelector('#title').select()");
        shop.tab.browser.write("Prices from Harbour Roast");
        shop.shows("1 change not saved");
        shop.press("Save");
        shop.shows("It is called “Tea prices” until then, and “Prices from Harbour Roast” after a yes.");
        assert_eq!(shop.tab.run("location.pathname"), TEA_PRICES, "its address stays");
        // Two versions stand there now, and only the one that waits is changed.
        shop.tab.run("document.querySelector('#title').focus()");
        shop.tab.browser.write("!");
        shop.shows("1 change not saved");
        assert_eq!(shop.tab.run("document.querySelectorAll('[aria-label=\"Not saved\"]').length"), 1);
        shop.press("Leave it");
        shop.tab.until("!document.querySelector('[aria-label=\"Not saved\"]')");
        let row = "[...document.querySelectorAll('[aria-label=\"What agents may do without asking\"] li b')].map((it) => it.innerText)";
        shop.tab.go("/trust", &format!("{row}.length === 2"));
        assert_eq!(shop.tab.run(row), json!(["New pages", "Tea prices"]));
        shop.yes("mandates/tea-prices", 2);
        shop.tab.until(&format!("{row}.includes('Prices from Harbour Roast')"));
        shop.tab.go("/today", "document.querySelector('details.mandate')");
        shop.shows("Prices from Harbour Roast");
        shop.tab.ends_clean();
    }
}

/// Scenario: trust-page: A link leads to a mandate
#[test]
#[ignore = "it needs a browser"]
fn each_way_to_a_mandate_leads_to_its_page() {
    let mut shop = Prices::new();
    // The address of a page, as a person or a text can have it.
    shop.tab.go("/pages/mandates/tea-prices", IS_TOLD);
    assert_eq!(shop.tab.run("location.pathname.replace(/^\\/s\\/[^/]+/, '')"), TEA_PRICES);
    // The place that it lies in, and a search.
    let link =
        "[...document.querySelectorAll('#scroll a')].find((it) => it.textContent.includes('Tea prices'))";
    for from in ["/pages/mandates", "/pages?find=Tea%20prices"] {
        shop.tab.go(from, link);
        let to = shop.tab.run(&format!("{link}.pathname.replace(/^\\/s\\/[^/]+/, '')"));
        assert_eq!(to, TEA_PRICES, "from {from}");
        shop.tab.run(&format!("{link}.click()"));
        shop.tab.until(IS_TOLD);
    }
    // The list at the side has those that a space has for itself. Those for everybody stand under "Policies and mandates".
    shop.write(
        "shop/mandates/green",
        None,
        &terms(&json!({"covers": {"scope": "shop/prices/green", "from": ["agents"]}})),
    );
    let turn = "document.querySelector('#side button[aria-label=\"Pages in Mandates\"]')";
    shop.tab.go("/pages/shop/mandates", turn);
    assert_eq!(shop.tab.run("document.querySelector('#side a[href$=\"/pages/mandates\"]')"), Value::Null);
    shop.tab.run(&format!("{turn}.click()"));
    let beside = "document.querySelector('#side a[href$=\"/trust/shop/mandates/green\"]')";
    shop.tab.until(beside);
    shop.tab.run(&format!("{beside}.click()"));
    shop.tab.until("location.pathname.endsWith('/trust/shop/mandates/green') && document.querySelector('h1')?.textContent === 'Green'");
    shop.tab.ends_clean();
}

/// Scenario: trust-page: A list with inner mandates
/// Scenario: trust-page: The limits around an inner one
#[test]
#[ignore = "it needs a browser"]
fn an_inner_mandate_stands_below_and_shows_the_limits_around_it() {
    let mut shop = Prices::new();
    let green = terms(&json!({"covers": {"scope": "shop/prices/green", "from": ["agents"]}, "per_day": 10}));
    shop.write("mandates/tea-prices/green", None, &green);
    shop.yes("mandates/tea-prices/green", 1);
    for width in [1130, 375] {
        sized(&mut shop.tab.browser, width, 900);
        let rows = "[...document.querySelectorAll('[aria-label=\"What agents may do without asking\"] li')]";
        shop.tab.go("/trust", &format!("{rows}.length === 3"));
        let names = format!(
            "{rows}.map((it) => it.querySelectorAll('.deep').length + ' ' + it.querySelector('b').innerText)"
        );
        assert_eq!(shop.tab.run(&names), json!(["0 New pages", "0 Tea prices", "1 Green"]));
        shop.shows("from writer");
        shop.press("Green");
        shop.tab.until("location.pathname === '/trust/tea-prices/green'");
        shop.shows("Limits around it");
        shop.shows("A change counts only if this one says yes too.");
        shop.shows("At most 100 changes a day, by at most 20 percent");
        shop.shows("at most 10");
        let fits =
            "document.querySelector('#scroll').scrollWidth <= document.querySelector('#scroll').clientWidth";
        assert_eq!(shop.tab.run(fits), true);
        shop.press("Tea prices");
        shop.tab.until(&format!("location.pathname === '{TEA_PRICES}'"));
        shop.shows("Stricter inside it");
    }
    shop.tab.ends_clean();
}

/// Pictures to lay beside the approved design. Nothing is judged here.
#[test]
#[ignore = "it writes pictures into the folder in FACTKEEP_PICTURES"]
fn pictures_of_policies_and_mandates() {
    let Ok(folder) = std::env::var("FACTKEEP_PICTURES") else { return };
    let mut shop = Prices::new();
    shop.write("mandates/cup-prices", None, &terms(&json!({})));
    let list = "document.querySelector('.trust a.button')";
    let back = "[...document.querySelectorAll('button')].find((it) => it.textContent.startsWith('Take back')).click()";
    for (look, width, scheme) in [("wide", 1130, "light"), ("dark", 1130, "dark"), ("phone", 375, "light")] {
        sized(&mut shop.tab.browser, width, 1700);
        let wanted = json!({"features": [{"name": "prefers-color-scheme", "value": scheme}]});
        shop.tab.browser.call("Emulation.setEmulatedMedia", &wanted);
        let tab = &mut shop.tab;
        shot(tab, &folder, "trust-list", look, "/trust", list, "0");
        shot(tab, &folder, "trust-new", look, "/trust?new", "document.querySelector('.ask')", "0");
        shot(
            tab,
            &folder,
            "trust-before",
            look,
            "/trust/cup-prices",
            "document.querySelector('.button.main')",
            "0",
        );
        let open = format!("{back};document.querySelector('.one-mandate details summary').click()");
        shot(tab, &folder, "trust-one", look, TEA_PRICES, IS_TOLD, &open);
    }
}

/// Pictures to lay beside the approved design. Nothing is judged here.
#[test]
#[ignore = "it writes pictures into the folder in FACTKEEP_PICTURES"]
fn pictures_of_a_mandate() {
    let Ok(folder) = std::env::var("FACTKEEP_PICTURES") else { return };
    let (mut tab, _) = a_market();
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
