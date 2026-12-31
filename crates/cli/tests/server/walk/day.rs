//! Today and the journal in a real browser. What a program can hold about them is held here: name, role and state, the
//! order of the keyboard, and where it is afterwards. Nobody has listened to them with a screen reader, and Safari was
//! not tried.

use serde_json::{Value, json};

use super::frame::{Tab, a_shop, shot};
use super::parts::{READ, has, sized};

const ROWS: &str = "document.querySelectorAll('#main :is(.lst > li, .rows > li, .news li)').length";

fn page(title: &str, icon: &str, words: &str) -> Value {
    json!({"_artifact": {"title": title, "body": {"markdown": format!("---\nicon: {icon}\n---\n\n{words}\n")}}})
}

/// A shop on a day with something in each part of Today, as far as this program knows such things. Gives the key of Ben.
fn a_day(tab: &Tab, address: &str) -> String {
    let ben = tab.door.folder().key(address, "people/ben", "approve").1;
    let writer = tab.door.folder().key(address, "agents/writer", "work").1;
    let watcher = tab.door.folder().key(address, "agents/stock-watcher", "work").1;
    let push = |key: &str, name: &str, saw: Value, artifact: Value| {
        let one = json!({"key": name, "saw": saw, "artifact": artifact});
        tab.post_as(key, "/v1/team/push", &json!({"artifacts": [one]}));
    };
    let assign = |body: Value| tab.post("/v1/team/assign", &json!({"tasks": [body]}))["tasks"][0].clone();
    let claim =
        |key: &str, task: &Value| tab.post_as(key, "/v1/team/claim", &json!({"task": task}))["held"].clone();
    // Something that a person approved, and that an agent changed after that.
    tab.post("/v1/team/review", &json!({"key": "shop/spring", "saw": 1, "act": "approve"}));
    push(&writer, "shop/spring", json!(1), page("Spring offer", "leaf", "Coffee and a slice of cake."));
    // A result that waits.
    let line = json!({"name": "line", "title": "One line for the poster", "goal": "Write it.", "for": "agents/writer", "needs_yes": true});
    let held = claim(&writer, &assign(line));
    let poster = json!({"key": "shop/poster", "artifact": page("Poster", "pen", "Spring begins here.")});
    let done = json!({"held": held, "done": true, "note": "One line, as you wanted.", "artifacts": [poster]});
    tab.post_as(&writer, "/v1/team/push", &done);
    // A question.
    let ask = json!({"name": "list", "title": "Read the price list", "goal": "Do it.", "for": "agents/stock-watcher"});
    let held = claim(&watcher, &assign(ask));
    let question = json!({"held": held, "question": "The price list has no date. Does it count from today?"});
    tab.post_as(&watcher, "/v1/team/ask", &question);
    // And news.
    push(&watcher, "buying/milk", Value::Null, page("Milk", "cup", "26 left."));
    push(&ben, "buying/harbour", Value::Null, page("Harbour Roast", "bean", "They come on Tuesday."));
    push(&ben, "buying/milk", json!(1), page("Milk", "cup", "20 left."));
    push(
        &writer,
        "shop/sundays",
        Value::Null,
        page("Open on Sundays?", "bulb", "Twelve customers were asked."),
    );
    ben
}

/// Scenario: web-frame: Small changes with a tick each
/// Scenario: web-frame: What waits for an answer
/// Scenario: web-frame: A task for today
/// The writer counts three teas and names Ana in a comment. Ana says yes to two of the three, and takes it back.
#[test]
#[ignore = "it needs a browser"]
fn small_changes_come_with_a_tick_each() {
    let (mut tab, address) = a_shop();
    let writer = tab.door.folder().key(&address, "agents/writer", "work").1;
    let tea = |stock: u32| json!({"markdown": format!("---\nStock: {stock}\n---\n\nTea.\n")});
    let push = |tab: &Tab, key: &str, saw: Value, stock: u32| {
        let all = ["Assam", "Oolong", "Sencha"].map(|name| {
            let artifact = json!({"_artifact": {"title": name, "body": tea(stock)}});
            json!({"key": format!("buying/{}", name.to_lowercase()), "saw": saw, "artifact": artifact})
        });
        tab.post_as(key, "/v1/team/push", &json!({"artifacts": all}));
    };
    let ana = tab.key.clone();
    push(&tab, &ana, Value::Null, 42);
    for name in ["assam", "oolong", "sencha"] {
        tab.post("/v1/team/review", &json!({"key": format!("buying/{name}"), "saw": 1, "act": "approve"}));
    }
    push(&tab, &writer, json!(1), 40);
    let words = json!({"key": "buying/assam", "saw": 2, "text": "@Ana is this the new harvest?", "mentions": ["people/ana"]});
    tab.post_as(&writer, "/v1/do/thread.begin", &words);
    let task = json!({"name": "shelf", "title": "Clean the shelf", "goal": "Clean it.", "for": "people/ana"});
    tab.post("/v1/team/assign", &json!({"tasks": [task]}));

    // They are one row, and in the number each of them counts.
    let row = "[...document.querySelectorAll('[aria-label=\"What waits for you\"] li')].find((it) => it.innerText.includes('3 changes of Stock'))";
    tab.go("/today", row);
    let says = tab.run(&format!("{row}.innerText")).as_str().unwrap().to_owned();
    assert!(says.contains("writer, in Assam, Oolong and Sencha"), "{says}");
    let day = tab.run("document.querySelector('#main').innerText").as_str().unwrap().to_owned();
    // The handbook of the builder waits too, and the proposed page of the handbook.
    assert!(day.contains("6 things wait for you"), "{day}");
    assert!(day.contains("writer wrote to you: \u{201c}@Ana is this the new harvest?\u{201d}"), "{day}");

    // Ana takes her task for this day, and puts it back.
    let press = |name: &str| {
        format!(
            "[...document.querySelectorAll('#main button')].find((it) => it.textContent.startsWith('{name}') && !it.disabled)"
        )
    };
    tab.until(&press("Do it today"));
    tab.run(&format!("{}.click()", press("Do it today")));
    tab.until(&press("Not today"));
    tab.run(&format!("{}.click()", press("Not today")));
    tab.until(&press("Do it today"));

    // All three stand there with what changes, and one of them is left out.
    tab.run(&format!("{row}.querySelector('a').click()"));
    tab.until("document.querySelectorAll('.alike li').length === 3");
    let heard = tab.browser.heard();
    has(&heard, "checkbox \"Oolong\"");
    let each = tab
        .run("[...document.querySelectorAll('.alike li')].map((it) => it.innerText.split(/\\s+/).join(' '))");
    assert_eq!(each, json!(["Assam 42 \u{2192} 40", "Oolong 42 \u{2192} 40", "Sencha 42 \u{2192} 40"]));
    tab.until(&press("Yes, all 3"));
    tab.run("document.querySelector('.alike [aria-label=Oolong]').click()");
    tab.until(&press("Yes, these 2"));
    tab.run("document.activeElement.blur()");
    tab.browser.press(&["y"]);
    tab.until("document.querySelector('.toast')?.innerText.includes('Yes to')");
    let left = |tab: &Tab| {
        let day = tab.post_as(&ana, "/v1/team/today", &json!({}));
        let yes = day["yes"].as_array().unwrap().iter();
        let mut keys: Vec<String> = yes.map(|one| one["key"].as_str().unwrap().to_owned()).collect();
        keys.retain(|key| key.starts_with("buying/"));
        keys.sort();
        keys
    };
    let counted = std::time::Instant::now();
    while left(&tab) != ["buying/oolong"] {
        assert!(
            counted.elapsed() < std::time::Duration::from_secs(10),
            "the yes did not count: {:?}",
            left(&tab)
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert_eq!(left(&tab), ["buying/oolong"], "the yes counts for those with a tick and for no other");
    tab.run(
        "[...document.querySelectorAll('.toast button')].find((it) => it.textContent.includes('Take back')).click()",
    );
    tab.until("document.querySelectorAll('.alike li').length === 3");
    let returned = std::time::Instant::now();
    while left(&tab) != ["buying/assam", "buying/oolong", "buying/sencha"] {
        assert!(
            returned.elapsed() < std::time::Duration::from_secs(10),
            "the take back did not count: {:?}",
            left(&tab)
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert_eq!(left(&tab), ["buying/assam", "buying/oolong", "buying/sencha"]);

    // On a phone nothing is cut off.
    sized(&mut tab.browser, 375, 812);
    assert_eq!(tab.run("document.documentElement.scrollWidth <= document.documentElement.clientWidth"), true);
    tab.ends_clean();
}

/// Scenario: web-frame: All that is counted is gone through
/// Scenario: web-frame: What waits for an answer
/// The writer names Ana at some words. Ana resolves it, takes that back, looks at the words on the page, and answers.
#[test]
#[ignore = "it needs a browser"]
fn a_comment_is_gone_through_and_opens_at_its_words() {
    let (mut tab, address) = a_shop();
    let writer = tab.door.folder().key(&address, "agents/writer", "work").1;
    let tea = json!({"_artifact": {"title": "Assam", "body": {"markdown": "Tea of the first harvest.\n"}}});
    tab.post("/v1/team/push", &json!({"artifacts": [{"key": "buying/assam", "saw": null, "artifact": tea}]}));
    let at = json!({"passage": {"quote": "first harvest", "before": "", "after": ""}});
    let words = json!({"key": "buying/assam", "saw": 1, "text": "@Ana is this still so?", "mentions": ["people/ana"], "at": at});
    tab.post_as(&writer, "/v1/do/thread.begin", &words);

    // There are as many steps as Today counts, and the comment is one of them.
    let waits = "Number.parseInt(document.querySelector('.today h2')?.textContent)";
    tab.go("/today", &format!("{waits} > 0"));
    let counted = tab.run(waits);
    tab.run("document.querySelector('.today .part a.main').click()");
    tab.until("document.querySelectorAll('.review nav li').length > 0");
    assert_eq!(tab.run("document.querySelectorAll('.review nav li').length"), counted);
    let row =
        "[...document.querySelectorAll('.review nav button')].find((it) => it.innerText.includes('Assam'))";
    tab.run(&format!("{row}.click()"));
    let step = "document.querySelector('.review-main')?.innerText";
    tab.until(&format!(
        "{step}.includes('is this still so?') && !!document.querySelector('.review [aria-label=Reply]')"
    ));
    let says = tab.run(step).as_str().unwrap().to_owned();
    assert!(says.contains("first harvest") && !says.contains("no longer in the text"), "{says}");

    // Resolved, and open again.
    let left = |tab: &Tab| tab.post("/v1/team/today", &json!({}))["mentions"].as_array().map_or(0, Vec::len);
    tab.run("document.querySelector('.review [aria-label=Resolve]').click()");
    tab.until(&format!("{row}.innerText.includes('You resolved it')"));
    assert_eq!(left(&tab), 0);
    tab.run(
        "[...document.querySelectorAll('.toast button')].find((it) => it.textContent.includes('Take back')).click()",
    );
    tab.until(&format!("{step}.includes('is this still so?') && !{row}.innerText.includes('resolved')"));
    assert_eq!(left(&tab), 1);

    // Its page opens at the words, with what was said there, and the keyboard is where the answer goes.
    tab.run("[...document.querySelectorAll('.review-answers a')].find((it) => it.textContent === 'Open its page').click()");
    tab.until("document.querySelector('[aria-label=\"Comments on these words\"]')?.innerText.includes('is this still so?')");
    tab.until("document.activeElement.ariaLabel === 'Reply'");
    tab.browser.write("Yes, until May.");
    tab.browser.press(&["Enter"]);
    tab.until("document.querySelector('[aria-label=\"Comments on these words\"]')?.innerText.includes('Yes, until May.')");
    assert_eq!(left(&tab), 0);
    tab.ends_clean();
}

/// Scenario: web-pages: A step of work is theirs
/// Scenario: web-pages: Steps were read from a page
/// Scenario: web-pages: A step of work made a draft
/// Ben lets the steps be read, Ana says yes, and the work comes to her.
#[test]
#[ignore = "it needs a browser"]
fn today_shows_the_work_that_waits_for_a_person() {
    let (mut tab, address) = a_shop();
    let ben = tab.door.folder().key(&address, "people/ben", "approve").1;
    let writer = tab.door.folder().key(&address, "agents/writer", "work").1;
    let text = "- Maker: writer\n- Owner: Ana\n\n1. The maker writes what is new.\n2. The owner reads all of it and signs it.\n";
    let words = json!({"key": "handbook/release", "title": "How we release", "text": text});
    tab.post_as(&ben, "/v1/do/page.save", &words);
    let read = tab.post_as(&ben, "/v1/do/steps.read", &json!({"key": "handbook/release"}));

    // The row leads to the page, and not to where the steps are kept.
    let row = |name: &str| {
        format!(
            "[...document.querySelectorAll('[aria-label=\"What waits for you\"] li')].find((it) => it.querySelector('a')?.textContent === '{name}')"
        )
    };
    let release = row("How we release");
    tab.go("/today", &format!("{release}?.querySelector('a').href"));
    let says = tab.run(&format!("{release}.innerText"));
    assert!(says.as_str().unwrap().contains("New steps were read from the text. Are they right?"), "{says}");
    // A press shows it among all that waits, and from there a link leads to the page.
    let one = |name: &str| format!("document.querySelector('.review-main h1')?.textContent === '{name}'");
    let open = "document.querySelector('.review-main .review-answers a, .review-main p a')";
    tab.run(&format!("{release}.querySelector('a').click()"));
    tab.until(&format!("{} && {open}", one("How we release")));
    tab.run(&format!("{open}.click()"));
    tab.until("location.pathname.endsWith('/pages/handbook/release') && document.querySelector('h1')?.textContent === 'How we release'");

    let yes = json!({"key": "handbook/release", "saw": read["version"], "what": "approve"});
    tab.post("/v1/do/steps.decide", &yes);
    let work =
        tab.post_as(&ben, "/v1/do/run.follow", &json!({"key": "handbook/release", "line": "Release 14"}));
    let task = &work["tasks"]["step-1"];
    let held = tab.post_as(&writer, "/v1/team/claim", &json!({"task": task}))["held"].clone();
    let news = json!({"key": "handbook/news-14", "artifact": page("What is new", "leaf", "Coffee.")});
    let done = json!({"held": held, "done": true, "note": "Done", "artifacts": [news]});
    tab.post_as(&writer, "/v1/team/push", &done);

    let release = row("Release 14");
    tab.go("/today", &release);
    let says = tab.run(&format!("{release}.querySelector('small').innerText"));
    assert!(says.as_str().unwrap().starts_with("Waits for you: "), "{says}");
    assert_eq!(tab.run("document.body.innerText.includes('Nothing waits for you')"), false);
    // On a phone the row is as wide as the page, and nothing stands beside it.
    sized(&mut tab.browser, 375, 812);
    let is_whole = "document.documentElement.scrollWidth <= document.documentElement.clientWidth";
    assert_eq!(tab.run(is_whole), true);
    sized(&mut tab.browser, 1440, 900);
    tab.run(&format!("{release}.querySelector('a').click()"));
    tab.until(&format!("{} && {open}", one("Release 14")));
    tab.run(&format!("{open}.click()"));
    let at = work["page"]["key"].as_str().unwrap();
    tab.until(&format!("location.pathname.endsWith('/pages/{at}')"));

    // The agent wished for a place in the handbook, and it is not the one who decides.
    let name = task.as_str().unwrap().strip_prefix("sys/tasks/").unwrap();
    tab.go(&format!("/t/{name}"), "document.querySelector('.made li')");
    let made = tab.run("document.querySelector('.made').innerText");
    let made = made.as_str().unwrap();
    assert!(made.contains("The steps or a person decide where it goes"), "{made}");
    assert!(!made.contains("Handbook"), "{made}");
    tab.ends_clean();
}

/// Writes what stands there now, for whoever wants to look at it.
pub(super) fn picture(tab: &mut Tab, name: &str) {
    if let Ok(folder) = std::env::var("FACTKEEP_PICTURES") {
        shot(tab, &folder, name, "light", "", "", "0");
    }
}

/// Nobody waits for a new page: they press and go on typing. The line below a heading takes the words, and stays a line.
/// Scenario: web-pages: Typing at once in a new page
/// Scenario: web-pages: A line under each heading
/// Scenario: web-pages: A press beside the text
#[test]
#[ignore = "it needs a browser"]
fn what_one_types_at_once_is_the_title_and_then_the_text() {
    let (mut tab, _) = a_shop();
    let opens =
        "[...document.querySelectorAll('#side .nav')].find((it) => it.innerText.trim() === 'New page')";
    let kind =
        "[...document.querySelectorAll('.dialog button')].find((it) => it.innerText.startsWith('Meeting'))";
    let lines = "[...document.querySelectorAll('#doc [contenteditable=true] > *')].filter((it) => !it.hidden).map((it) => it.textContent.trim()).join('|')";
    tab.go("/pages/shop", opens);
    tab.run(&format!("{opens}.focus()"));
    tab.browser.press(&["Enter"]);
    tab.until(kind);
    tab.run(&format!("{kind}.focus()"));
    tab.browser.press(&["Enter"]);
    tab.browser.write("Open day");
    tab.browser.press(&["Enter"]);
    tab.browser.write("We met");
    tab.until("document.querySelector('#title')?.value === 'Open day'");
    tab.until(&format!("{lines} === 'What we talked about|We met|What we decided|'"));
    assert_eq!(tab.run("document.querySelector('.dialog')"), Value::Null, "the space opened no window");
    tab.until("document.querySelector('#saved').textContent === 'Saved'");

    // A press just above the next heading, and one far below the text.
    let press = |tab: &mut Tab, at: &str| {
        let at = tab.run(&format!("(() => {{ const all = [...document.querySelectorAll('#doc h2')]; const [first, last] = [all[0].getBoundingClientRect(), all.at(-1).getBoundingClientRect()]; return {at}; }})()"));
        for kind in ["mousePressed", "mouseReleased"] {
            let one = json!({"type": kind, "x": at[0], "y": at[1], "button": "left", "clickCount": 1});
            tab.browser.call("Input.dispatchMouseEvent", &one);
            // What stands above the text can grow while the button is down. The press still belongs to its gap.
            tab.run("document.querySelector('#doc').style.marginTop = '34px'");
        }
        tab.browser.press(&[]);
    };
    press(&mut tab, "[last.left + 200, last.top - 3]");
    tab.browser.write(" all");
    tab.until(&format!("{lines} === 'What we talked about|We met all|What we decided|'"));
    press(
        &mut tab,
        "[last.left + 200, document.querySelector('#scroll').getBoundingClientRect().bottom - 20]",
    );
    tab.browser.write("Yes");
    tab.until(&format!("{lines} === 'What we talked about|We met all|What we decided|Yes'"));
    tab.until("document.querySelector('#saved').textContent === 'Saved'");
    tab.ends_clean();
}

/// Scenario: web-pages: Work starts from its page
/// Scenario: web-pages: Work starts from the box to find
/// Scenario: web-pages: Work starts in the list of its kind
/// Scenario: web-pages: A list of work has other pages too
/// Scenario: web-pages: An empty page opens at once
/// Scenario: web-pages: The menu for a new page
/// Scenario: web-pages: An empty table
/// Scenario: web-pages: The box to find makes a page
/// Scenario: web-pages: The list says how work stands
/// Scenario: web-pages: An agent is at a step
/// Ana starts three times, on the page, in the box to find and in the list, and looks at what goes on.
#[test]
#[ignore = "it needs a browser"]
fn work_that_follows_a_page_starts_from_three_places() {
    let (mut tab, address) = a_shop();
    let ben = tab.door.folder().key(&address, "people/ben", "approve").1;
    let text = "- Lead: planner\n- Maker: writer\n- Owner: Ana\n\n1. The maker writes what is new.\n2. The owner reads all of it and signs it.\n";
    let words = json!({"key": "handbook/release", "title": "How we release", "text": text});
    tab.post_as(&ben, "/v1/do/page.save", &words);

    // Without steps that have a yes, nothing offers to start work.
    let opens =
        "[...document.querySelectorAll('#side .nav')].find((it) => it.innerText.trim() === 'New page')";
    let window = "document.querySelector('.dialog')?.innerText ?? ''";
    let press = |name: &str| {
        format!(
            "[...document.querySelectorAll('.dialog button')].find((it) => it.innerText.startsWith('{name}')).click()"
        )
    };
    let starts = "[...document.querySelectorAll('#main button.main')].find((it) => it.innerText === 'Start')";
    let at = |name: &str| format!("document.querySelector('h1')?.textContent === '{name}'");
    tab.go("/pages/handbook/release", &at("How we release"));
    assert_eq!(tab.run(&format!("Boolean({starts})")), false);

    let read = tab.post_as(&ben, "/v1/do/steps.read", &json!({"key": "handbook/release"}));
    let yes = json!({"key": "handbook/release", "saw": read["version"], "what": "approve"});
    tab.post("/v1/do/steps.decide", &yes);

    tab.go("/pages/handbook/release", starts);
    tab.run(&format!("{starts}.click()"));
    tab.until("document.activeElement.placeholder === 'What is it? For example: Release 14'");
    let title = "document.querySelector('.menu h3').innerText";
    assert_eq!(tab.run(title), "It follows How we release");
    tab.browser.write("Release 14");
    tab.browser.press(&["Enter"]);
    tab.until(&at("Release 14"));
    // The box is gone, and the keyboard is on the new page.
    let is_on_page = "!document.querySelector('.menu') && document.activeElement.id === 'scroll'";
    tab.until("!document.querySelector('.menu')");
    tab.run("new Promise((done) => setTimeout(done, 300))");
    assert_eq!(tab.run(is_on_page), true, "the keyboard is at {}", tab.here());
    let list = tab.run("decodeURIComponent(location.pathname).replace(/^.*\\/pages\\//, '').split('/').slice(0, -1).join('/')");
    let list = list.as_str().unwrap().to_owned();
    assert!(!list.is_empty());

    // With the alt key an empty page is there at once, and what one types is its title.
    tab.go("/pages/shop", &format!("{opens} && {}", at("Shop")));
    tab.run(&format!("{opens}.dispatchEvent(new MouseEvent('click', {{ bubbles: true, altKey: true }}))"));
    let is_in_title = "document.activeElement.id === 'title' && !document.querySelector('.dialog')";
    tab.until(is_in_title);
    assert_eq!(tab.run("document.activeElement.value"), "", "nobody gave it a title yet");
    picture(&mut tab, "empty");
    tab.browser.write("Coffee list");
    tab.until(&at("Coffee list"));
    let made = tab.run("location.pathname");
    tab.until("!document.querySelector('.finder') && document.querySelector('#side').innerText.includes('Coffee list')");
    tab.go("/pages/shop", &at("Shop"));
    tab.go(made.as_str().unwrap(), &at("Coffee list"));

    // The others begin with something in them.
    for (name, wanted) in [
        ("Meeting", "What we talked about"),
        ("Decision", "What would change our mind"),
        ("Project", "Done means"),
    ] {
        tab.go("/pages/shop", &format!("{opens} && {}", at("Shop")));
        tab.run(&format!("{opens}.click()"));
        // The kinds come a moment after the window.
        tab.until(&format!("({window}).includes('begin with') && ({window}).includes('{name}')"));
        picture(&mut tab, "new-page");
        tab.run(&press(name));
        tab.until(&format!(
            "{is_in_title} && document.querySelector('#doc')?.innerText.includes('{wanted}')"
        ));
        picture(&mut tab, name);
    }
    tab.go("/pages/shop", &format!("{opens} && {}", at("Shop")));
    tab.run(&format!("{opens}.click()"));
    tab.until(&format!("({window}).includes('Tasks')"));
    // It knows the place, and a person can choose another one. Escape closes only the menu.
    tab.run("document.querySelector('.goes .chip').click()");
    tab.until("(document.querySelector('.menu')?.innerText ?? '').includes('Spaces, on its own')");
    tab.until("document.activeElement.closest('.menu')");
    tab.browser.press(&["Escape"]);
    tab.until("!document.querySelector('.menu') && document.querySelector('.dialog')");
    // Nothing is offered that does nothing yet: the app cannot take a file.
    assert_eq!(tab.run(&format!("({window}).includes('A file')")), false);
    // The kinds of the space take the place of the templates of before.
    assert_eq!(tab.run(&format!("({window}).includes('Collection')")), false);
    tab.run(&press("Tasks"));
    tab.until(&format!("{is_in_title} && document.querySelector('#doc')?.innerText.includes('Tasks')"));
    picture(&mut tab, "Tasks");

    // An empty page takes an empty table, as the template "Collection" of before did.
    tab.go("/pages/shop", &format!("{opens} && {}", at("Shop")));
    tab.run(&format!("{opens}.click()"));
    tab.until(&format!("({window}).includes('Empty page')"));
    tab.run(&press("Empty page"));
    tab.until(&format!("{is_in_title} && document.querySelector('.add-here')"));
    tab.run("document.querySelector('.add-here').click()");
    for line in ["A list of", "All pages in here"] {
        let find = format!(
            "[...document.querySelectorAll('[role=menuitem], [role=option]')].find((it) => it.innerText.startsWith('{line}'))"
        );
        tab.until(&find);
        tab.run(&format!("{find}.click()"));
    }
    tab.until(
        "/All pages[^]*Table[^]*0 pages[^]*Nothing here yet/.test(document.querySelector('#main').innerText)",
    );
    picture(&mut tab, "empty-table");

    // In the box to find, where it stands first. Enter there goes to it, and only the next one starts it.
    tab.browser.press(&["Mod+k"]);
    tab.browser.write("release 15");
    let first = "document.querySelector('.finder .inside > button:first-child')?.innerText ?? ''";
    tab.until(&format!("({first}).startsWith('Start “release 15”')"));
    let says = tab.run(first);
    assert!(says.as_str().unwrap().contains("It follows How we release"), "{says}");
    picture(&mut tab, "finder");
    tab.browser.press(&["Enter"]);
    tab.until("document.activeElement.innerText.startsWith('Start “release 15”')");
    tab.run("new Promise((done) => setTimeout(done, 300))");
    assert_eq!(tab.run("Boolean(document.querySelector('.finder'))"), true, "one Enter starts nothing");
    tab.browser.press(&["Enter"]);
    tab.until(&at("release 15"));

    // Words that no page has make a page, also with the second Enter only.
    tab.browser.press(&["Mod+k"]);
    tab.browser.write("Oat biscuits");
    // Here a line that nothing was found stands above it.
    let first = "document.querySelector('.finder .inside button')?.innerText ?? ''";
    tab.until(&format!("({first}).includes('New page “Oat biscuits”')"));
    tab.browser.press(&["Enter"]);
    tab.until("document.activeElement.innerText.startsWith('New page “Oat biscuits”')");
    tab.run("new Promise((done) => setTimeout(done, 300))");
    assert_eq!(tab.run("Boolean(document.querySelector('.finder'))"), true, "one Enter makes nothing");
    tab.browser.press(&["Enter"]);
    tab.until(&at("Oat biscuits"));

    // In the list of its kind.
    let rows = "[...document.querySelectorAll('.coll > div > .lst > li')].map((it) => it.innerText.replaceAll('\\n', ' '))";
    tab.go(&format!("/pages/{list}"), &format!("({rows}).length === 2"));
    let all = tab.run(rows);
    let is_in_order = all[0].as_str().unwrap().starts_with("Release 14")
        && all[1].as_str().unwrap().starts_with("release 15");
    assert!(is_in_order, "the first one stands first: {all}");
    for one in all.as_array().unwrap() {
        let one = one.as_str().unwrap();
        assert!(one.contains("Running") && one.to_lowercase().contains("ana"), "{all}");
    }
    tab.run("document.querySelector('.vbar button.new').click()");
    tab.until("document.activeElement.placeholder === 'What is it? For example: Release 14'");
    tab.browser.write("Release 16");
    tab.browser.press(&["Enter"]);
    tab.until(&at("Release 16"));

    // What is no work is still found there: a page that Ana made while she read a work, and one of Ben.
    let words = json!({"key": format!("{list}/house"), "title": "The house", "text": "Old and warm."});
    tab.post_as(&ben, "/v1/do/page.save", &words);
    let others = "[...document.querySelectorAll('.coll section[aria-label^=\"Other pages\"] a')].map((it) => it.innerText).sort()";
    tab.go(&format!("/pages/{list}"), &format!("({others}).length === 2"));
    assert_eq!(tab.run(others), json!(["Oat biscuits", "The house"]));
    picture(&mut tab, "others");

    // The board has all four columns, and shows the same on a phone.
    let board = "[...document.querySelectorAll('.bcol')].map((it) => [it.querySelector('h3').textContent, it.querySelectorAll('.card').length].join(' '))";
    for (wide, high) in [(1440, 900), (375, 812)] {
        sized(&mut tab.browser, wide, high);
        tab.go(&format!("/pages/{list}"), &format!("({rows}).length === 3"));
        picture(&mut tab, &format!("list-{wide}"));
        tab.run("[...document.querySelectorAll('.vbar nav a')].find((it) => it.innerText.trim() === 'Board').click()");
        tab.until("document.querySelectorAll('.bcol').length === 4");
        picture(&mut tab, &format!("board-{wide}"));
        assert_eq!(
            tab.run(board),
            json!(["Running 3 3", "Waits for a person 0 0", "Done 0 0", "Stopped 0 0"])
        );
        assert_eq!(
            tab.run("document.querySelectorAll('.bcol [draggable=true]').length"),
            0,
            "steps move work"
        );
        let is_whole = "document.documentElement.scrollWidth <= document.documentElement.clientWidth";
        assert_eq!(tab.run(is_whole), true);
    }
    sized(&mut tab.browser, 1440, 900);

    // Who is at a step, and who leads.
    let part = "[...document.querySelectorAll('#main section')].find((it) => it.ariaLabel === 'Now')?.innerText ?? ''";
    tab.go("/agents/writer", &format!("({part}).includes('step 1 of 2')"));
    let says = tab.run(part);
    assert_eq!(says.as_str().unwrap().matches("step 1 of 2").count(), 3, "{says}");
    tab.go("/agents/planner", &format!("({part}).includes('step 1 of 2')"));
    let says = tab.run(part);
    assert_eq!(says.as_str().unwrap().matches("leads it, now with writer").count(), 3, "{says}");
    picture(&mut tab, "agent");
    tab.ends_clean();
}

/// Role, name and state of what stands on both pages, as a screen reader is told, and the way through them with keys.
#[test]
#[ignore = "it needs a browser"]
fn today_and_the_journal_say_what_each_thing_is() {
    let (mut tab, address) = a_shop();
    let ben = a_day(&tab, &address);
    tab.go("/today", &format!("{ROWS} > 5"));
    let heard = tab.browser.heard();
    for wanted in [
        "main \"\"",
        "heading \"5 things wait for you\" level=2",
        "region \"5 things wait for you\"",
        "list \"What waits for you\"",
        "link \"Go through them\"",
        "link \"Spring offer\"",
        "link \"Poster\"",
        "link \"Read the price list\"",
        "group \"Days\"",
        "heading \"Went without you\" level=2",
        "heading \"New since you last looked\" level=3",
        "link \"Milk\"",
        "button \"I have seen these\"",
        "status \"\" live=\"polite\"",
    ] {
        has(&heard, wanted);
    }
    assert_eq!(tab.run("document.title"), "Today · Factkeep");
    let hello = tab.run("document.querySelector('h1').textContent");
    let hello = hello.as_str().unwrap();
    assert!(hello.starts_with("Good ") && hello.ends_with(", Ana"), "{hello}");
    let marks = "[...document.querySelectorAll('[aria-current=page]')].map((it) => it.textContent)";
    let own = "the row at the side with how much waits, and the end of the way";
    assert_eq!(tab.run(marks), json!(["Today5 wait for you", "Today"]), "{own}");
    let signs = "[...document.querySelectorAll('svg, .glyph, .pic, .mark')].every((one) => one.closest('[aria-hidden=true]'))";
    assert_eq!(tab.run(signs), true);
    // Who asks stands beside the question, and not on a line of its own.
    let beside = "(() => { const at = (it) => it.getBoundingClientRect(); const row = [...document.querySelectorAll('#main .rows > li')].find((it) => it.innerText.includes('Read the price list')); return at(row.querySelector('.r')).top < at(row.querySelector('a')).bottom; })()";
    assert_eq!(tab.run(beside), true);
    // The sign of a page is the one that it has at the side, and a draft has that of its page.
    let same = "[...document.querySelectorAll('#main .rows > li')].find((it) => it.innerText.includes('Spring offer')).querySelector('.glyph').className";
    let colour = tab.run(same);
    tab.until(
        "[...document.querySelectorAll('#side li .go')].some((it) => it.textContent === 'Spring offer')",
    );
    assert_eq!(
        tab.run("[...document.querySelectorAll('#side li .go')].find((it) => it.textContent === 'Spring offer').querySelector('.glyph').className"),
        colour
    );

    // What others do comes by itself, and what someone has seen goes, but never the keyboard.
    let words = json!({"artifacts": [{"key": "shop/hours", "artifact": page("Opening hours", "clock", "From nine.")}]});
    tab.post_as(&ben, "/v1/team/push", &words);
    tab.until("document.querySelector('#main').innerText.includes('Opening hours')");
    tab.run("document.querySelector('#scroll').focus()");
    let before = tab.tab_to("I have seen these");
    let at = |name: &str| {
        before.iter().position(|one| one == name).unwrap_or_else(|| panic!("{name} is not in {before:#?}"))
    };
    assert!(at("Spring offer") < at("Opening hours"), "{before:#?}");
    // What waits says who changed it in its line, and what is new says it beside the time.
    let mut row = |name: &str| {
        tab.run(&format!("(() => {{ const row = [...document.querySelectorAll('#main :is(.rows, .news) li')].find((it) => it.querySelector('a').textContent === '{name}'); return [row.querySelector('small')?.textContent.split(/[ ,]/)[0] ?? null, row.querySelector('.r').textContent.split(',')[0]]; }})()"))
    };
    assert_eq!(row("Spring offer"), json!(["writer", "just now"]));
    assert_eq!(row("Harbour Roast"), json!([null, "Ben"]));
    tab.browser.press(&["Enter"]);
    tab.until("!document.body.innerText.includes('New since you last looked')");
    assert_eq!(tab.run("document.activeElement.id"), "scroll");
    assert_eq!(tab.run("document.querySelector('#main').innerText.includes('5 things wait for you')"), true);

    tab.go("/journal", &format!("{ROWS} > 5"));
    let heard = tab.browser.heard();
    for wanted in [
        "heading \"Journal\" level=1",
        "button \"Filter. Choose whose acts are shown\" hasPopup=\"menu\" expanded=false",
        "list \"What everyone did, Today\"",
        "link \"stock-watcher is not sure: The price list has no date. Does it count from today?\"",
    ] {
        has(&heard, wanted);
    }
    tab.run("document.querySelector('#scroll').focus()");
    tab.tab_to("Filter. Choose whose acts are shown");
    tab.browser.press(&["Enter"]);
    tab.until("document.querySelectorAll('[role=menuitem]').length > 3");
    has(&tab.browser.heard(), "menuitem \"Everyone , chosen\"");
    tab.browser.write("stock");
    tab.browser.press(&["Enter"]);
    tab.until("location.search === '?by=agents%2Fstock-watcher' && !document.querySelector('[role=menu]')");
    tab.until("[...document.querySelectorAll('#main .lst > li')].length > 0 && [...document.querySelectorAll('#main .lst b > a')].every((it) => it.textContent.startsWith('stock-watcher'))");
    has(&tab.browser.heard(), "button \"Only stock-watcher (agent). Choose whose acts are shown\"");
    assert_eq!(tab.run("document.activeElement !== document.body"), true, "the keyboard is somewhere");
    tab.ends_clean();
}

/// A person reads which value is another, without opening the page.
#[test]
#[ignore = "it needs a browser"]
fn a_line_says_what_changed_in_a_page() {
    let (mut tab, address) = a_shop();
    let watcher = tab.door.folder().key(&address, "agents/stock-watcher", "work").1;
    let write = |tab: &Tab, saw: Value, front: &str| {
        let page =
            json!({"_artifact": {"title": "Oat milk", "body": {"markdown": format!("---\n{front}\n---\n")}}});
        let one = json!({"key": "buying/oat-milk", "saw": saw, "artifact": page});
        tab.post_as(&watcher, "/v1/team/push", &json!({"artifacts": [one]}));
    };
    write(&tab, Value::Null, "price: 1.20\nleft: 4");
    tab.go(
        "/today",
        "[...document.querySelectorAll('button')].some((it) => it.innerText === 'I have seen these')",
    );
    tab.run(
        "[...document.querySelectorAll('button')].find((it) => it.innerText === 'I have seen these').click()",
    );
    tab.until("!document.querySelector('#main .news .acts button')");
    write(&tab, json!(1), "price: 1.50\nleft: 4\nnote: <img src=x onerror=window.broken.push(1)>");
    let says = "Note <img src=x onerror=window.broken.push(1)>\nPrice 1.50, was 1.20";
    tab.until(&format!("document.querySelector('#main').innerText.includes({})", json!(says)));
    tab.go("/journal", "document.querySelector('#main .lst > li')");
    tab.until("document.querySelector('#main').innerText.includes('; changed Price to 1.50, it was 1.20')");
    assert_eq!(tab.run("document.querySelectorAll('#main img').length"), 0);
    tab.ends_clean();
}

#[test]
#[ignore = "it needs a browser"]
fn each_word_of_a_day_can_be_read() {
    let (mut tab, address) = a_shop();
    a_day(&tab, &address);
    for (width, scheme) in [(1130, "light"), (1130, "dark"), (375, "light"), (375, "dark")] {
        sized(&mut tab.browser, width, 900);
        let wanted = json!({"features": [{"name": "prefers-color-scheme", "value": scheme}]});
        tab.browser.call("Emulation.setEmulatedMedia", &wanted);
        for path in ["/today", "/journal"] {
            tab.go(path, &format!("{ROWS} > 5"));
            for size in ["", "200%"] {
                tab.run(&format!("document.documentElement.style.fontSize = '{size}'"));
                let found = tab.run(READ);
                assert_eq!(found["wrong"], json!([]), "{path} {width} {scheme} {size}");
            }
        }
    }
    tab.ends_clean();
}

/// The distances of the approved design that a person sees at once.
#[test]
#[ignore = "it needs a browser"]
fn both_pages_have_the_distances_of_the_design() {
    let (mut tab, address) = a_shop();
    a_day(&tab, &address);
    let at = "const at = (it) => document.querySelector(it).getBoundingClientRect();";
    for width in [1130, 375] {
        sized(&mut tab.browser, width, 900);
        tab.go("/today", &format!("{ROWS} > 5"));
        let date = tab.run(&format!(
            "(() => {{ {at} return Math.round(at('.today > p').top) - Math.round(at('#title').bottom); }})()"
        ));
        assert_eq!(date.as_f64(), Some(7.0), "from the title to the date, at {width}");
        tab.go("/journal", &format!("{ROWS} > 5"));
        let bar = tab.run(&format!("(() => {{ {at} const bar = at('.vbar'); return [bar.height, at('.acts-done').top - bar.bottom]; }})()"));
        assert_eq!(bar, json!([37, 24]), "the bar with its line, and what is below it, at {width}");
    }
    tab.ends_clean();
}

/// Pictures to lay beside the approved design. Nothing is judged here.
#[test]
#[ignore = "it writes pictures into the folder in FACTKEEP_PICTURES"]
fn pictures_of_a_day() {
    let Ok(folder) = std::env::var("FACTKEEP_PICTURES") else { return };
    let (mut tab, address) = a_shop();
    a_day(&tab, &address);
    for (look, width, scheme) in [("wide", 1130, "light"), ("phone", 375, "light"), ("dark", 1130, "dark")] {
        sized(&mut tab.browser, width, 900);
        let wanted = json!({"features": [{"name": "prefers-color-scheme", "value": scheme}]});
        tab.browser.call("Emulation.setEmulatedMedia", &wanted);
        for name in ["today", "journal"] {
            shot(&mut tab, &folder, name, look, &format!("/{name}"), &format!("{ROWS} > 5"), "0");
        }
    }
    // More news than stand there at once, and something that an agent learned.
    let writer = tab.door.folder().key(&address, "agents/writer", "work").1;
    let tip = json!({"title": "Ana takes out exclamation marks, so I leave them out", "when": "A text for the shop", "do": "End each sentence with a full stop", "why": "She took them out twice", "not_when": "Someone is quoted", "ends_if": "She writes one herself"});
    let news = [
        json!({"key": "shop/tips/marks", "artifact": {"_tip": tip}}),
        json!({"key": "buying/beans", "artifact": page("Beans", "bean", "Four bags.")}),
        json!({"key": "buying/cups", "artifact": page("Cups", "cup", "Two hundred.")}),
        json!({"key": "shop/hours", "artifact": page("Opening hours", "clock", "From nine.")}),
    ];
    tab.post_as(&writer, "/v1/team/push", &json!({"artifacts": news}));
    for (look, width) in [("wide", 1130), ("phone", 375)] {
        sized(&mut tab.browser, width, 1400);
        let light = json!({"features": [{"name": "prefers-color-scheme", "value": "light"}]});
        tab.browser.call("Emulation.setEmulatedMedia", &light);
        let more =
            "[...document.querySelectorAll('button')].some((it) => /^Show \\d+ more$/.test(it.textContent))";
        shot(&mut tab, &folder, "today-more", look, "/today", more, "0");
        let learned = "[...document.querySelectorAll('.tag')].some((it) => it.textContent === 'Learned')";
        shot(&mut tab, &folder, "journal-learned", look, "/journal", learned, "0");
    }
}
