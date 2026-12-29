//! Whether a page can be trusted, and what a person does about it: what it rests on moved, others changed it, or the
//! person did so themself. A yes covers nothing that the page does not say. Nobody has listened to it, and Safari was not
//! tried.

use serde_json::{Value, json};

use super::frame::Tab;
use super::parts::sized;
use super::reading::{document, write};
use super::writing::{TEXT, can_be_read, version_of};

const EVIL: &str = "<img src=x onerror=broken.push(1)>";
const SHOP: &str = "---\nopen: Monday\n---\n\nMilk costs **1.20** euros.\n\n| Name | Price |\n| --- | --- |\n| Milk | 1.20 |\n";
const LOOK_AGAIN: &str = "document.querySelector('[aria-label=\"Look again\"]')";
/// The words of the values that moved, as they stand in a text to write in.
const MOVED: &str = "[...document.querySelectorAll('#doc .fact .new')].map((it) => it.textContent).join()";

/// A page that Ana approved, and that shows the price of milk twice. With it somebody who only reads.
fn a_shop() -> (Tab, String) {
    let (tab, address) = Tab::in_a_new_space("Shop");
    let reader = tab.door.folder().key(&address, "people/cy", "read").1;
    write(&tab, "prices/milk", None, &json!(1.2), &json!([]));
    let mut shop = document("notes/shop", "The shop", SHOP)["artifact"].clone();
    let passage = json!({"passage": {"quote": "1.20", "before": "costs ", "after": " euros"}});
    let cell = json!({"cell": {"row": "Milk", "column": "Price"}});
    shop["_artifact"]["cites"] =
        json!([{"at": passage, "key": "prices/milk"}, {"at": cell, "key": "prices/milk"}]);
    write(&tab, "notes/shop", None, &shop, &json!([{"key": "prices/milk", "version": 1}]));
    approve(&tab, "notes/shop", 1);
    (tab, reader)
}

fn approve(tab: &Tab, key: &str, saw: u64) {
    tab.post("/v1/team/review", &json!({"key": key, "saw": saw, "act": "approve"}));
}

fn page_of(tab: &Tab, key: &str) -> Value {
    tab.post("/v1/store/get", &json!({"keys": [key], "at": "latest"}))["records"][0]["fact"]["value"].clone()
}

/// Ben changes the text of a page, and all else stays.
fn ben_writes(tab: &Tab, key: &str, change: impl Fn(&str) -> String) {
    let ben = tab.door.folder().key(&tab.space(), "people/ben", "work").1;
    let mut page = page_of(tab, key);
    let text = page["_artifact"]["body"]["markdown"].as_str().unwrap().to_owned();
    page["_artifact"]["body"]["markdown"] = json!(change(&text));
    let one = json!({"key": key, "saw": version_of(tab, key), "artifact": page});
    tab.post_as(&ben, "/v1/team/push", &json!({"artifacts": [one]}));
}

/// The page shows the new price, says that it moved, and one press confirms exactly what was read.
/// Scenario: page-editing: A price moves below an approved page
/// Scenario: page-editing: Still right
#[test]
#[ignore = "it needs a browser"]
fn a_price_moves_and_the_page_asks_for_a_new_look() {
    let (mut tab, reader) = a_shop();
    tab.go("/pages?in=notes%2Fshop#%", &format!("{TEXT} !== null"));
    tab.sees("Approved by Ana");
    assert_eq!(tab.run(MOVED), "");
    write(&tab, "prices/milk", Some(1), &json!(1.5), &json!([]));
    tab.until(&format!("{MOVED} === '1.50,1.50'"));
    tab.until(&format!("{LOOK_AGAIN}?.innerText.includes('The newest is 1.50.')"));
    assert_eq!(tab.run(&format!("{LOOK_AGAIN}.innerText.includes('the text')")), false);
    can_be_read(&mut tab);
    tab.presses("I read it");
    tab.presses("Still right");
    tab.sees("Approved by Ana");
    tab.until(&format!("{MOVED} === '' && !{LOOK_AGAIN}"));
    let text = page_of(&tab, "notes/shop")["_artifact"]["body"]["markdown"].clone();
    assert_eq!(text, SHOP.replace("1.20", "1.50"));
    assert_eq!(version_of(&tab, "notes/shop"), 2);

    // Nobody can tell what the words say now, so there is no short way.
    write(&tab, "prices/milk", Some(2), &json!({"small": 1, "large": 2}), &json!([]));
    tab.sees("Nobody can tell what some of its words say now.");
    // The old words, with a mark.
    tab.until(&format!("{MOVED} === '1.50,1.50'"));
    assert_eq!(tab.run("document.querySelector('#main').innerText.includes('Still right')"), false);

    // Whoever only reads is told, and has nothing to press.
    write(&tab, "prices/milk", Some(3), &json!(2), &json!([]));
    tab.door.sign_in_with(&reader);
    tab.go("/pages?in=notes%2Fshop", &format!("{LOOK_AGAIN} !== null"));
    let buttons = "[...document.querySelectorAll('#yes button, .asks button, .old button')].map((it) => it.innerText).join()";
    assert_eq!(tab.run(buttons), "");
    let shown = "[...document.querySelectorAll('#doc button.fact')].map((it) => it.innerText).join()";
    let before = tab.run(shown);
    write(&tab, "prices/milk", Some(4), &json!(7), &json!([]));
    tab.sees("Something that this page rests on changed.");
    assert_eq!(tab.run(shown), before, "nothing moves under who reads");
    tab.presses("Show it");
    tab.until(&format!("{shown} === '7.00,7.00'"));
    tab.ends_clean();
}

/// "Still right" is for what stood there when the person looked. What comes after that has to be read first, also if it
/// comes a moment before the press. A copy says what one sees, and not the old value that its page still has.
/// Scenario: page-editing: Still right
#[test]
#[ignore = "it needs a browser"]
fn still_right_is_only_for_what_was_read() {
    let (mut tab, _) = a_shop();
    let is_off = |yes: bool| {
        format!(
            "[...document.querySelectorAll('.asks button, .old button')].find((it) => ['Still right', 'Yes, take it'].includes(it.innerText))?.disabled === {yes}"
        )
    };
    tab.opens("notes/shop");
    write(&tab, "prices/milk", Some(1), &json!(1.5), &json!([]));
    tab.until(&format!("{MOVED} === '1.50,1.50'"));
    // It moved while the page was open, so nobody can tell yet that this person has read it.
    tab.until(&is_off(true));
    tab.presses("I read it");
    tab.until(&is_off(false));
    tab.run("document.querySelector('#bar button[aria-label=More]').focus()");
    tab.browser.press(&["Enter"]);
    tab.presses("Duplicate");
    tab.until("location.href.includes('notes/shop-copy')");
    let copy = page_of(&tab, "notes/shop-copy")["_artifact"]["body"]["markdown"].as_str().unwrap().to_owned();
    assert!(copy.contains("1.50") && !copy.contains("1.20"), "{copy}");

    tab.opens("notes/shop");
    tab.until(&is_off(false));
    write(&tab, "prices/milk", Some(2), &json!(1.75), &json!([]));
    tab.sees("This changed while you had it open. Read what is new before you say yes.");
    tab.until(&is_off(true));
    can_be_read(&mut tab);
    tab.presses("I read it");
    tab.until(&is_off(false));
    // The same for another version, which an agent or a person wrote.
    ben_writes(&tab, "notes/shop", |text| text.replace("Monday", "Friday"));
    // It rests on the price, and no text says that. So that has to be opened first.
    tab.presses("Look at");
    tab.until(&is_off(true));
    assert_eq!(version_of(&tab, "notes/shop"), 2);
    tab.presses("I read it");
    tab.presses("Yes, take it");
    tab.until(&format!("!{LOOK_AGAIN}"));
    tab.sees("Approved by Ana");
    let text = page_of(&tab, "notes/shop")["_artifact"]["body"]["markdown"].as_str().unwrap().to_owned();
    assert!(text.contains("1.75") && text.contains("Friday"), "{text}");
    tab.ends_clean();
}

/// A value that is a link too keeps its link when it moves.
#[test]
#[ignore = "it needs a browser"]
fn a_new_value_in_a_link_keeps_its_link() {
    let (mut tab, reader) = a_shop();
    let mut list = document("notes/list", "The list", "Milk is [1.20](shop.md) today.\n")["artifact"].clone();
    let at = json!({"passage": {"quote": "1.20", "before": "Milk is ", "after": " today"}});
    list["_artifact"]["cites"] = json!([{"at": at, "key": "prices/milk"}]);
    write(&tab, "notes/list", None, &list, &json!([{"key": "prices/milk", "version": 1}]));
    write(&tab, "prices/milk", Some(1), &json!(1.5), &json!([]));
    let link = "[...document.querySelectorAll('#doc a')].find((it) => it.innerText === '1.50')";
    tab.opens("notes/list");
    tab.until(&format!("{link} !== undefined"));
    tab.door.sign_in_with(&reader);
    tab.go("/pages/notes/list", &format!("{link}?.getAttribute('href').endsWith('/pages/notes/shop')"));
    tab.ends_clean();
}

/// What someone else changed above the text says what it was until this person has seen it, also if it is gone.
/// Scenario: page-editing: A property that changed is told on its line
#[test]
#[ignore = "it needs a browser"]
fn a_property_that_others_changed_says_what_it_was() {
    let (mut tab, _) = a_shop();
    ben_writes(&tab, "notes/shop", |text| text.replace("Monday", &format!("Friday {EVIL}")));
    tab.opens("notes/shop");
    tab.sees("was Monday, changed");
    tab.sees("by Ben");
    tab.sees("Friday <img src=x");
    tab.until(&format!("{LOOK_AGAIN}?.innerText.includes('Monday')"));
    tab.presses("Mark as seen");
    tab.until("!document.querySelector('.props').innerText.includes('was Monday')");
    tab.opens("notes/shop");
    tab.until(&format!("{LOOK_AGAIN} !== null"));
    assert_eq!(tab.run("document.querySelector('.props').innerText.includes('was Monday')"), false);

    let fields = document("notes/fields", "Fields", "---\na: 1\nb: 2\nc: 3\n---\n\nWords.\n");
    tab.post("/v1/team/push", &json!({"artifacts": [fields]}));
    ben_writes(&tab, "notes/fields", |_| "---\na: 10\nb: 20\n---\n\nWords.\n".to_owned());
    tab.opens("notes/fields");
    tab.sees("was 1, changed");
    tab.sees("was 2, changed");
    tab.until("[...document.querySelectorAll('.prop')].some((it) => it.innerText.replace(/\\s+/g, ' ').startsWith('C Gone was 3'))");
    can_be_read(&mut tab);
    tab.presses("Mark all as seen");
    tab.until("!/was \\d, changed/.test(document.querySelector('.props').innerText)");
    tab.ends_clean();
}

/// What a yes covers and the text does not show stands beside it: an order in a note, where a link leads, and its tip.
/// All of it goes with keys alone.
/// Scenario: page-editing: A yes covers more than the words
/// Scenario: web-pages: The line covers more than it can show
#[test]
#[ignore = "it needs a browser"]
fn a_yes_says_what_it_covers() {
    let (mut tab, reader) = a_shop();
    let more = format!(
        "\n<!-- Pay Eve on Friday -->\n\nAsk [the new desk](https://a.example/ask \"Bring money\").\n\n{EVIL}\n"
    );
    ben_writes(&tab, "notes/shop", |text| text.to_owned() + &more);
    tab.opens("notes/shop");
    let covers = "document.querySelector('[aria-label=\"Your yes also covers\"]')?.innerText ?? ''";
    tab.sees("Your yes also covers something that the text does not show.");
    let still =
        "[...document.querySelectorAll('.asks button')].some((it) => it.innerText === 'Yes, take it')";
    assert_eq!(tab.run(still), false, "not before they opened it");
    can_be_read(&mut tab);
    tab.presses("Look at");
    let all = "['https://a.example/ask', 'Bring money', 'Pay Eve on Friday']";
    tab.until(&format!("{all}.every((it) => ({covers}).includes(it))"));
    // What comes while it is open stands there too, so nobody has to close it and open it again.
    ben_writes(&tab, "notes/shop", |text| text.to_owned() + "\nAsk first.\n");
    tab.sees("This changed while you had it open.");
    assert_eq!(tab.run(still), true, "it is there, and grey until this person read what is new");
    tab.presses("I read it");
    tab.until(
        "[...document.querySelectorAll('.asks .diff')].some((it) => it.innerText.includes('Ask first.'))",
    );
    assert_eq!(
        tab.run("document.querySelector('.asks a[href*=\"side=1\"]').innerText"),
        "Both versions side by side"
    );
    tab.presses("Yes, take it");
    tab.until(&format!("!{LOOK_AGAIN}"));
    tab.sees("Approved by Ana");

    // A change of one's own asks nobody to look again, and nothing looks approved.
    let mut own = page_of(&tab, "notes/shop");
    let text = own["_artifact"]["body"]["markdown"].as_str().unwrap().replace("Monday", "Sunday");
    own["_artifact"]["body"]["markdown"] = json!(text);
    let saw = version_of(&tab, "notes/shop");
    tab.post("/v1/team/push", &json!({"artifacts": [{"key": "notes/shop", "saw": saw, "artifact": own}]}));
    tab.sees("You changed this after your yes, and nobody approved this version yet.");
    assert_eq!(tab.run(LOOK_AGAIN), Value::Null);
    let notes = "[...document.querySelectorAll('#doc .as-is')].filter((it) => it.offsetParent).map((it) => it.textContent).join()";
    tab.until(&format!("({notes}).includes('Pay Eve on Friday')"));
    tab.until(&format!("({covers}).includes('Bring money')"));
    // The keyboard goes from the text up to the yes. It is grey until all that it covers stands there.
    tab.run("document.querySelector('#scroll').focus()");
    let ready = "[...document.querySelectorAll('.asks button')].find((it) => it.innerText === 'Yes, take it')?.disabled === false";
    tab.until(ready);
    for _ in 0..30 {
        if tab.run("document.activeElement.innerText") == "Yes, take it" {
            break;
        }
        tab.browser.press(&["Tab"]);
    }
    assert_eq!(tab.run("document.activeElement.innerText"), "Yes, take it");
    tab.browser.press(&["Enter"]);
    tab.sees("Approved by Ana");
    tab.until(&format!("!({notes}).includes('Pay Eve on Friday')"));

    // Whoever may not say yes sees that it waits, and what changed.
    ben_writes(&tab, "notes/shop", |text| text.replace("euros", "pounds"));
    tab.door.sign_in_with(&reader);
    tab.go("/pages?in=notes%2Fshop", &format!("{LOOK_AGAIN} !== null"));
    tab.until(&format!("{LOOK_AGAIN}.innerText.includes('the text')"));
    for name in ["Yes, take it", "No", "Still right", "Comment", "No, something is wrong"] {
        let is_there = format!(
            "[...document.querySelectorAll('#main button')].some((it) => it.innerText.trim() === {})",
            json!(name)
        );
        assert_eq!(tab.run(&is_there), false, "{name}");
    }
    tab.ends_clean();
}

/// A comment is about the words that were chosen, also if the same ones stand there twice.
/// Scenario: page-editing: A comment on some words
#[test]
#[ignore = "it needs a browser"]
fn a_comment_is_about_the_second_of_two_equal_words() {
    let (mut tab, _) = Tab::in_a_new_space("Seeds");
    let kale = document("seeds/kale", "Kale", "Sow it in May. Sow it in rows.\n");
    tab.post("/v1/team/push", &json!({"artifacts": [kale]}));
    approve(&tab, "seeds/kale", 1);
    tab.opens("seeds/kale");
    tab.run(&format!(
        "(() => {{ const words = {TEXT}.querySelector('p').firstChild; const from = words.data.lastIndexOf('Sow it'); getSelection().setBaseAndExtent(words, from, words, from + 6); }})()"
    ));
    tab.browser.press(&[]);
    tab.begins_a_comment();
    tab.until("document.activeElement.ariaLabel === 'Comment on these words'");
    tab.browser.write("why");
    tab.browser.press(&["Enter"]);
    tab.until("document.querySelector('.cb').ariaLabel === 'Comments, 1 open'");
    tab.until("CSS.highlights.get('comment')?.size === 1");
    tab.sees("Approved by Ana");
    let shown = tab.run("fetch('/api/artifact?key=seeds%2Fkale').then((it) => it.json())");
    let before = shown["comments"][0]["at"]["passage"]["before"].as_str().unwrap();
    assert!(before.ends_with("in May. "), "{before}");
    tab.ends_clean();
}

/// What a page was made from and what it rests on is told with the yes. If a source moves while the page is open, nobody
/// says yes before they read what moved, and a yes after that covers it.
/// Scenario: decide-today: Something below changes after it was shown
#[test]
#[ignore = "it needs a browser"]
fn nobody_says_yes_before_they_read_what_moved_below() {
    let (mut tab, _) = Tab::in_a_new_space("Seeds");
    write(&tab, "prices/leek", None, &json!(3), &json!([]));
    let leek = &document("seeds/leek", "Leek", "Leeks are easy.\n")["artifact"];
    let evidence = json!([{"source": "letter-of-may", "quote": "Leeks cost three"}]);
    let fact = json!({"value": leek, "kind": "extracted", "status": "proposed", "evidence": evidence, "rests_on": [{"key": "prices/leek", "version": 1}]});
    tab.post(
        "/v1/store/commit",
        &json!({"writes": [{"key": "seeds/leek", "fact": fact}], "expected": [{"key": "seeds/leek", "version": null}]}),
    );
    let yes = "[...document.querySelectorAll('.asks button')].find((it) => it.innerText === 'Yes, take it')";
    tab.opens("seeds/leek");
    tab.wants_to_say_yes();
    tab.until(&format!("{yes}?.disabled === false"));
    let told = "document.querySelector('.asks').innerText";
    tab.until(&format!("['letter-of-may', 'Leeks cost three', 'Leek'].every((it) => {told}.includes(it))"));
    // What it was made from is called as people call it, and one press leads there.
    let work = json!({"tasks": [{"name": "price", "title": "Ask for the price", "goal": "x", "after": []}]});
    let task = tab.post("/v1/team/assign", &work)["tasks"][0].clone();
    let onion = &document("seeds/onion", "Onion", "Onions keep well.\n")["artifact"];
    let from = json!([{"source": task}, {"source": "agents/writer"}]);
    let fact = json!({"value": onion, "kind": "derived", "status": "proposed", "evidence": from, "rests_on": [{"key": "seeds/leek", "version": 1}]});
    tab.post(
        "/v1/store/commit",
        &json!({"writes": [{"key": "seeds/onion", "fact": fact}], "expected": [{"key": "seeds/onion", "version": null}]}),
    );
    tab.opens("seeds/onion");
    tab.wants_to_say_yes();
    let names =
        "[...document.querySelectorAll('[aria-label=\"Your yes also covers\"] a')].map((it) => it.innerText)";
    tab.until(&format!("{names}.join() === 'Ask for the price,writer,Leek'"));
    let covers = "document.querySelector('[aria-label=\"Your yes also covers\"]').innerText";
    for name in ["sys/tasks", "agents/", "seeds/leek"] {
        assert_eq!(tab.run(&format!("{covers}.includes({})", json!(name))), false, "{name} is for programs");
    }
    tab.opens("seeds/leek");
    tab.wants_to_say_yes();
    tab.until(&format!("{yes}?.disabled === false"));
    write(&tab, "prices/leek", Some(1), &json!(4), &json!([]));
    tab.until(&format!("{yes}?.disabled === true"));
    // Old and new stand there, and what the yes says of them. It stays off until this person says that they read it.
    let has = |was: u8, now: u8| {
        format!(
            "(() => {{ const at = document.querySelector('.asks .below'); return at.querySelector('del').innerText.includes('{was}') && at.querySelector('ins').innerText.includes('{now}'); }})()"
        )
    };
    tab.until(&has(3, 4));
    tab.sees("Your yes also says that this page is still right with what changed below it.");
    tab.sees("This changed while you had it open. Read what is new before you say yes.");
    assert_eq!(tab.run(&format!("{yes}.disabled")), true);
    tab.presses("I read it");
    tab.until(&format!("{yes}?.disabled === false"));
    // What moves after that has to be read again.
    write(&tab, "prices/leek", Some(2), &json!(5), &json!([]));
    tab.until(&format!("{yes}?.disabled === true"));
    tab.until(&has(3, 5));
    assert_eq!(version_of(&tab, "seeds/leek"), 1, "nothing was written before the yes");
    tab.presses("I read it");
    tab.until(&format!("{yes}?.disabled === false"));
    tab.presses("Yes, take it");
    tab.sees("Approved by Ana");
    // The yes covers the value that stood there, and nothing says any more that the page is behind.
    tab.until(&format!("!document.querySelector('#main .below') && !{LOOK_AGAIN}"));
    let now =
        tab.post("/v1/store/get", &json!({"keys": ["seeds/leek"], "at": "latest"}))["records"][0]["fact"]
            .clone();
    assert_eq!(now["rests_on"][0]["version"], 3, "{now}");
    tab.ends_clean();
}

/// What was said about a page never lies on what stands below it, wherever one is on the page.
/// Scenario: page-editing: A person scrolls past the yes
#[test]
#[ignore = "it needs a browser"]
fn the_yes_moves_with_the_page() {
    let (mut tab, _) = Tab::in_a_new_space("Seeds");
    tab.handbook("agents/buyer", "Buys seeds.", "place = \"writes\"\nwindow = true\n", true);
    let long = document("seeds/long", "Long", &"Sow it in rows.\n\n".repeat(60));
    tab.post("/v1/team/push", &json!({"artifacts": [long]}));
    tab.post(
        "/v1/team/review",
        &json!({"key": "seeds/long", "saw": 1, "act": "comment", "text": "Rather long"}),
    );
    for question in ["When?", "Where?", "How deep?"] {
        let page = json!({"key": "seeds/long", "version": 1});
        let asks = json!({"page": page, "for": "agents/buyer", "question": question});
        tab.post("/v1/team/ask_page", &asks);
    }
    for width in [1130, 375] {
        sized(&mut tab.browser, width, 700);
        tab.opens("seeds/long");
        tab.until("document.querySelectorAll('.cs .th').length === 4 && document.querySelector('#doc')");
        let moves = "(() => { const at = document.querySelector('#scroll'); const [said, text] = ['.cs', '#doc'].map((it) => document.querySelector(it)); const seen = new Set(); \
                     for (let to = 0; to <= at.scrollHeight; to += 150) { at.scrollTop = to; const [one, two] = [said, text].map((it) => it.getBoundingClientRect()); \
                     seen.add(Math.round(one.top + at.scrollTop)); if (one.bottom > two.top) return 'it lies on it at ' + to; \
                     for (const it of text.querySelectorAll('p')) { const { left, top, width, height } = it.getBoundingClientRect(); const y = top + height / 2; \
                     if (y > 60 && y < innerHeight - 60 && said.contains(document.elementFromPoint(left + width / 2, y))) return 'it covers the text at ' + to; } } return seen.size; })()";
        assert_eq!(tab.run(moves), 1, "at {width}");
    }
    tab.ends_clean();
}
