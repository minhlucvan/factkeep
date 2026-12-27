//! Tasks, one task and a new one in a real browser. What a program can hold about them is held here: name, role and state,
//! the order of the keyboard, and where it is afterwards. Nobody has listened to them with a screen reader, and Safari
//! was not tried.

use serde_json::{Value, json};

use super::frame::{Tab, a_shop, shot};
use super::parts::{READ, has, sized};

const ROWS: &str = "document.querySelectorAll('#main li.line').length";

/// A shop with one task in each state, and four that belong together. Gives their addresses by title.
fn some_work(tab: &Tab, address: &str) -> impl Fn(&str) -> String + use<> {
    let writer = tab.door.folder().key(address, "agents/writer", "work").1;
    let watcher = tab.door.folder().key(address, "agents/stock-watcher", "work").1;
    let new = |name: &str, title: &str, agent: &str| json!({"name": name, "title": title, "goal": format!("{title}, in plain words.\n\nRun `count` first."), "for": agent});
    let claim =
        |key: &str, task: &Value| tab.post_as(key, "/v1/team/claim", &json!({"task": task}))["held"].clone();
    let assign = |tasks: Value| {
        tab.post("/v1/team/assign", &json!({"tasks": tasks}))["tasks"].as_array().unwrap().clone()
    };
    let mut poster = new("poster", "One line for the poster", "agents/writer");
    poster["needs_yes"] = json!(true);
    poster["inputs"] = json!([{"key": "shop/spring"}]);
    let mut letter = new("letter", "Answer a customer about opening hours", "agents/writer");
    letter["needs_yes"] = json!(true);
    let mut list = new("list", "Read the price list", "agents/stock-watcher");
    list["scope"] = json!("buying");
    let alone = assign(json!([
        letter,
        poster,
        list,
        new("count", "Count the cups", "agents/writer"),
        new("beans", "Order beans", "agents/stock-watcher"),
    ]));
    let letter = json!({"key": "shop/letter", "artifact": {"_artifact": {"title": "Letter about opening hours", "body": {"markdown": "We open at nine."}}}});
    let line = json!({"key": "shop/poster", "artifact": {"_artifact": {"title": "Poster", "body": {"markdown": "Spring begins here."}}}});
    for (task, page, note) in
        [(&alone[0], letter, "It says when we open."), (&alone[1], line, "One line, as you wanted.")]
    {
        let done = json!({"held": claim(&writer, task), "done": true, "note": note, "artifacts": [page]});
        let made = tab.post_as(&writer, "/v1/team/push", &done);
        if *task == alone[0] {
            let yes = json!({"key": made["written"][0]["key"], "saw": 1, "act": "approve"});
            tab.post("/v1/team/review", &yes);
        }
    }
    let question = json!({"held": claim(&watcher, &alone[2]), "question": "The price list has no date. Does it count from today?"});
    tab.post_as(&watcher, "/v1/team/ask", &question);
    claim(&writer, &alone[3]);
    let after = |name: &str, title: &str, before: Value| {
        let mut one = new(name, title, "agents/writer");
        one["after"] = before;
        one
    };
    let chain = assign(json!([
        new("menu", "Write the menu", "agents/writer"),
        after("print", "Print it", json!(["menu"])),
        after("window", "Put it in the window", json!(["menu"])),
        after("tell", "Tell the customers", json!(["print", "window"])),
    ]));
    let titles = ["letter", "poster", "list", "count", "beans", "menu", "print", "window", "tell"];
    let known: Vec<(String, String)> = titles
        .iter()
        .zip(alone.iter().chain(&chain))
        .map(|(name, key)| ((*name).to_owned(), key.as_str().unwrap().replace("sys/tasks/", "/t/")))
        .collect();
    move |name| known.iter().find(|(one, _)| one == name).unwrap().1.clone()
}

/// What the main part says, with each run of spaces as one.
const SAYS: &str = "document.querySelector('#main').innerText.replace(/\\s+/g, ' ')";

/// Role, name and state on the list, and the way through it with keys.
#[test]
#[ignore = "it needs a browser"]
fn the_tasks_say_what_each_thing_is() {
    let (mut tab, address) = a_shop();
    let at = some_work(&tab, &address);
    tab.go("/tasks", &format!("{ROWS} === 10"));
    let heard = tab.browser.heard();
    for wanted in [
        "heading \"Tasks\" level=1",
        "status \"\" live=\"polite\"",
        "button \"Filter\" hasPopup=\"menu\" expanded=false",
        "link \"New task\"",
        "list \"Tasks\"",
        "link \"Read the price list\"",
    ] {
        has(&heard, wanted);
    }
    assert_eq!(tab.run("document.title"), "Tasks · Factkeep");
    let marks = "[...document.querySelectorAll('[aria-current=page]')].map((it) => it.textContent)";
    assert_eq!(tab.run(marks), json!(["Tasks", "Tasks"]), "the row at the side, and the end of the way");
    let signs = "[...document.querySelectorAll('svg, .glyph, .pic, .mark')].every((one) => one.closest('[aria-hidden=true]'))";
    assert_eq!(tab.run(signs), true);
    // What waits for a person is the first, with its question, and stands there once.
    let rows = tab.run(
        "[...document.querySelectorAll('#main li.line')].map((it) => it.innerText.replace(/\\s+/g, ' '))",
    );
    let rows: Vec<&str> = rows.as_array().unwrap().iter().map(|row| row.as_str().unwrap()).collect();
    assert!(
        rows[0].starts_with("Read the price list Waits for a person for stock-watcher in Buying"),
        "{rows:#?}"
    );
    assert!(rows[0].ends_with("Does it count from today?"), "{rows:#?}");
    assert!(
        rows[1].starts_with("One line for the poster Needs a yes"),
        "it waits for a person too: {rows:#?}"
    );
    assert_eq!(rows.iter().filter(|row| row.contains("Needs a yes")).count(), 1, "{rows:#?}");
    for wanted in [
        "Count the cups In work writer works on it",
        "Tell the customers Comes later for writer after 2 tasks",
        "Answer a customer about opening hours Done",
    ] {
        assert!(rows.iter().any(|row| row.starts_with(wanted)), "{wanted} is not in {rows:#?}");
    }

    // A choice is said, stands in the address, and one press takes it away.
    tab.run("document.querySelector('#scroll').focus()");
    tab.tab_to("Filter");
    tab.browser.press(&["Enter"]);
    tab.until("document.querySelectorAll('[role=menuitem]').length > 9");
    let heard = tab.browser.heard();
    has(&heard, "group \"How far they are\"");
    has(&heard, "group \"May write in\"");
    has(&heard, "menuitem \"Ready (2)\"");
    // The server counts here only what is not over, and a press shows all. So no number stands there.
    has(&heard, "menuitem \"writer\"");
    has(&heard, "menuitem \"Buying\"");
    tab.browser.write("stock");
    tab.browser.press(&["Enter"]);
    tab.until(&format!("location.search === '?for=agents%2Fstock-watcher' && {ROWS} === 2 && !document.querySelector('[role=menu]')"));
    has(&tab.browser.heard(), "button \"Only for stock-watcher. Take this away\"");
    assert_eq!(tab.run("document.querySelector('#main [role=status]').textContent"), "2 tasks");
    assert_eq!(tab.run("document.activeElement !== document.body"), true, "the keyboard is somewhere");
    tab.run("[...document.querySelectorAll('#main button')].find((it) => it.ariaLabel?.startsWith('Only for')).click()");
    tab.until(&format!("location.pathname.endsWith('/tasks') && !location.search && {ROWS} === 10"));

    // What someone else does comes by itself.
    let one = json!({"name": "more", "title": "One more", "goal": "Do it."});
    tab.post("/v1/team/assign", &json!({"tasks": [one]}));
    tab.until(&format!("{ROWS} === 11"));
    tab.go("/tasks?state=done&for=agents/writer", &format!("{ROWS} === 2"));
    drop(at);
    tab.ends_clean();
}

/// One task that is over, one that asks, one that waits for a yes, and one in a chain.
#[test]
#[ignore = "it needs a browser"]
fn a_task_tells_its_story() {
    let (mut tab, address) = a_shop();
    let at = some_work(&tab, &address);
    let open = "document.querySelector('#main summary')";
    tab.go(&at("letter"), open);
    tab.until("document.querySelector('#main').innerText.includes('Letter about opening hours')");
    let heard = tab.browser.heard();
    for wanted in [
        "heading \"Answer a customer about opening hours\" level=1",
        "region \"The work\"",
        "region \"What it made\"",
        "heading \"What it made\" level=2",
        "link \"Letter about opening hours\"",
        "list \"What happened\"",
        "region \"What to do\"",
        "link \"Ask for it again\"",
    ] {
        has(&heard, wanted);
    }
    let says = tab.run(SAYS);
    let says = says.as_str().unwrap();
    for wanted in [
        "One piece of work",
        "All steps are done.",
        "started it just now",
        "writer took it",
        "writer finished it",
        "It says when we open.",
        "You said yes just now",
        "Status Done",
        "Given to writer",
        "Started by Ana",
        "Run count first.",
    ] {
        assert!(says.contains(wanted), "{wanted} is not in {says}");
    }
    assert!(!says.contains("sys/") && !says.contains("agents/") && !says.contains('`'), "{says}");
    assert_eq!(tab.run("document.querySelector('#main code').textContent"), "count");
    // Where one is.
    let way =
        "[...document.querySelectorAll('nav[aria-label=\"Where you are\"] :is(a, [aria-current])')].map((it) => it.textContent)";
    assert_eq!(tab.run(way), json!(["Tasks", "Answer a customer about opening hours"]));

    // It needs a yes, and until then it is not over.
    tab.go(&at("poster"), open);
    tab.until(&format!("{SAYS}.includes('It waits for a yes: Poster')"));
    let boxes = "[...document.querySelectorAll('.boxes li')].map((it) => [it.innerText.replace(/\\s+/g, ' '), it.ariaCurrent])";
    assert_eq!(
        tab.run(boxes),
        json!([["One line for the poster , done writer", null], ["Reads it and says yes Ana", "step"]])
    );

    // Nobody said yes yet, so the word stands as a tick, as on the page of a new task.
    has(&tab.browser.heard(), "checkbox \"Needs your yes\" checked=\"true\"");
    assert!(!tab.run(SAYS).as_str().unwrap().contains("Needs your yes Yes"));

    // It asks. The answer is one box with one button, and the words are kept when someone was faster.
    tab.go(&at("list"), "document.querySelector('#main textarea')");
    let heard = tab.browser.heard();
    has(&heard, "note \"A question\"");
    has(&heard, "textbox \"Your answer\"");
    assert!(tab.run(SAYS).as_str().unwrap().contains("stock-watcher asks: The price list has no date."));
    tab.run("document.querySelector('#main textarea').focus()");
    tab.browser.write("Yes, from today.");
    let words = tab.tab_to("Answer");
    assert!(words.is_empty(), "the button comes right after the box");
    tab.browser.press(&["Enter"]);
    tab.until("!document.querySelector('#main textarea') && document.querySelector('.toast').textContent.includes('open again')");
    assert_eq!(tab.run("document.activeElement.id"), "scroll");
    tab.until(&format!("{SAYS}.includes('You answered just now Yes, from today.')"));

    // The four that belong together, with their arrows.
    tab.go(&at("print"), "document.querySelector('.chain')");
    let heard = tab.browser.heard();
    has(&heard, "group \"The tasks before and after this one\"");
    has(&heard, "link \"Print it, writer, Comes later, this task\"");
    has(&heard, "link \"Tell the customers, writer, Comes later\"");
    assert_eq!(tab.run("document.querySelectorAll('.chain path[marker-end]').length"), 4);
    let is_whole =
        "(({ scrollWidth, clientWidth }) => scrollWidth <= clientWidth)(document.querySelector('.chain'))";
    assert_eq!(tab.run(is_whole), true, "three steps fit into the card");
    assert!(tab.run(SAYS).as_str().unwrap().contains("4 pieces of work"));
    assert!(tab.run(SAYS).as_str().unwrap().contains("It begins after Write the menu."));

    // Dropping one says why, and the box has the keyboard at once.
    tab.run("[...document.querySelectorAll('#main button')].find((it) => it.textContent === 'Drop this task').focus()");
    tab.browser.press(&["Enter"]);
    tab.until("document.activeElement.ariaLabel === 'Why it is dropped'");
    has(&tab.browser.heard(), "button \"Drop this task\" expanded=true");
    tab.browser.write("We have enough.");
    tab.tab_to("Drop the task");
    tab.browser.press(&["Enter"]);
    tab.until(&format!("{SAYS}.includes('It was dropped: We have enough.')"));
    assert_eq!(tab.run("document.activeElement.id"), "scroll");
    tab.ends_clean();
}

/// An empty page with a title and a text, and two rows. Nothing on it looks like a form.
#[test]
#[ignore = "it needs a browser"]
fn a_new_task_is_an_empty_page() {
    let (mut tab, address) = a_shop();
    let _ = some_work(&tab, &address);
    tab.handbook("agents/reporter", "Writes the report of each week.", "", true);
    tab.go("/today", "[...document.querySelectorAll('#main a')].some((it) => it.textContent === 'New task')");
    tab.run("[...document.querySelectorAll('#main a')].find((it) => it.textContent === 'New task').click()");
    tab.until(
        "location.pathname.endsWith('/new') && document.activeElement.ariaLabel === 'What should be done?'",
    );
    let heard = tab.browser.heard();
    for wanted in [
        "heading \"New task\" level=1",
        "textbox \"What should be done?\"",
        "textbox \"What you need\"",
        "\"Given to Anyone\"",
        "checkbox \"Needs your yes\"",
        "button \"Start\"",
        "button \"+ Add\" hasPopup=\"menu\" expanded=false",
    ] {
        has(&heard, wanted);
    }
    assert_eq!(tab.run("[...document.querySelectorAll('#main :is(input, textarea, select, form)')].filter((it) => !it.closest('[aria-hidden=true]')).length"), 3, "a title, a text and a tick");
    let shown = "[...document.querySelectorAll('#main textarea')].map((it) => it.placeholder)";
    assert_eq!(tab.run(shown), json!(["What should be done?", "Say what you need, in your own words."]));

    // With keys alone, from the title to the button.
    tab.browser.press(&["Tab"]);
    let before = tab.tab_to("Start");
    assert_eq!(before, ["Given to Anyone", "Needs your yes"]);
    tab.browser.press(&["Enter"]);
    tab.until("document.querySelector('#news').textContent.includes('Say in a few words')");
    assert_eq!(
        tab.run("document.activeElement.ariaLabel"),
        "What should be done?",
        "it says what is missing, and goes there"
    );
    tab.browser.write("Report of week 48");
    tab.browser.press(&["Enter"]);
    assert_eq!(tab.run("document.activeElement.ariaLabel"), "What you need");
    tab.browser.write("Three sentences, and what we still wait for.");
    tab.browser.press(&["Tab", "Enter"]);
    tab.until("document.querySelectorAll('[role=option]').length > 3");
    tab.browser.write("repo");
    tab.until("document.querySelectorAll('[role=option]').length === 1");
    has(&tab.browser.heard(), "option \"reporter Writes the report of each week.\"");
    tab.browser.press(&["Enter"]);
    tab.until("document.activeElement.ariaLabel === 'Given to reporter'");
    tab.browser.press(&["Tab"]);
    tab.browser.write(" ");
    has(&tab.browser.heard(), "checkbox \"Needs your yes\" focused=true checked=\"true\"");

    // What is typed stays while one looks elsewhere.
    tab.run("[...document.querySelectorAll('#side a')].find((it) => it.textContent === 'Journal').click()");
    tab.until("document.title.startsWith('Journal')");
    tab.run("history.back()");
    tab.until("document.querySelector('#main textarea')?.value === 'Report of week 48' && document.querySelector('#main [type=checkbox]').checked");
    tab.run(
        "[...document.querySelectorAll('#main button')].find((it) => it.textContent === 'Start').click()",
    );
    tab.until("location.pathname.includes('/t/') && document.querySelector('#main h1')?.textContent === 'Report of week 48'");
    let says = tab.run(SAYS);
    let says = says.as_str().unwrap();
    for wanted in [
        "Report of week 48 reporter",
        "Reads it and says yes Ana",
        "It waits until reporter takes it.",
        "You started it just now",
        "Three sentences, and what we still wait for.",
    ] {
        assert!(says.contains(wanted), "{wanted} is not in {says}");
    }

    // The next one is empty. More than one stands on the same page, one below the other.
    tab.go("/new", "document.querySelector('#main textarea')");
    tab.until("document.activeElement.ariaLabel === 'What should be done?'");
    tab.browser.write("Bake");
    for (title, begins) in [("Brew", true), ("Open", false)] {
        tab.run(
            "[...document.querySelectorAll('#main button')].find((it) => it.textContent === '+ Add').focus()",
        );
        tab.browser.press(&["Enter"]);
        tab.until("document.querySelectorAll('[role=menuitem]').length === 3");
        tab.browser.write("One");
        tab.browser.press(&["Enter"]);
        tab.until("document.activeElement.ariaLabel?.startsWith('What should be done?, task') && !document.activeElement.value");
        tab.browser.write(title);
        if begins {
            tab.tab_to("Begins after what stands above");
            tab.browser.press(&["Enter"]);
            tab.until("document.querySelectorAll('[role=menuitem]').length === 2");
            tab.browser.write("Tog");
            tab.browser.press(&["Enter"]);
            tab.until("document.activeElement.ariaLabel === 'Begins together with the one above'");
        }
    }
    has(&tab.browser.heard(), "region \"Task 3\"");
    has(&tab.browser.heard(), "button \"Take task 3 out\"");
    tab.run("[...document.querySelectorAll('#main button')].find((it) => it.textContent === 'Start these 3 tasks').click()");
    tab.until("document.querySelectorAll('.chain path[marker-end]').length === 2");
    let nodes = "[...document.querySelectorAll('.chain a')].map((it) => it.ariaLabel ?? it.getAttribute('aria-label')).sort()";
    assert_eq!(
        tab.run(nodes),
        json!(["Bake, anyone, Ready, this task", "Brew, anyone, Ready", "Open, anyone, Comes later"])
    );
    tab.ends_clean();
}

#[test]
#[ignore = "it needs a browser"]
fn each_word_about_work_can_be_read() {
    let cut = "[...document.querySelectorAll('#main textarea')].filter((it) => it.scrollHeight > it.clientHeight + 1).map((it) => it.placeholder)";
    let (mut tab, address) = a_shop();
    let at = some_work(&tab, &address);
    let pages = [("/tasks".to_owned(), format!("{ROWS} === 10"))]
        .into_iter()
        .chain(
            ["letter", "poster", "list", "count", "print"]
                .map(|name| (at(name), "document.querySelector('#main summary')".to_owned())),
        )
        .chain([("/new".to_owned(), "document.querySelector('#main textarea')".to_owned())])
        .collect::<Vec<_>>();
    for (width, scheme) in [(1130, "light"), (1130, "dark"), (375, "light"), (375, "dark")] {
        sized(&mut tab.browser, width, 900);
        let wanted = json!({"features": [{"name": "prefers-color-scheme", "value": scheme}]});
        tab.browser.call("Emulation.setEmulatedMedia", &wanted);
        for (path, open) in &pages {
            tab.go(path, open);
            if path == "/new" && width == 375 {
                assert_eq!(tab.run(cut), json!([]), "the hint takes two lines here");
                // Words of more than one line, in the title too. They are still there the next time.
                tab.run("document.querySelector('#main textarea').focus()");
                tab.browser.write("Tell each customer who asked about the spring offer");
            }
            for size in ["", "200%"] {
                tab.run(&format!("document.documentElement.style.fontSize = '{size}'"));
                let found = tab.run(READ);
                assert_eq!(found["wrong"], json!([]), "{path} {width} {scheme} {size}");
                assert_eq!(tab.run(cut), json!([]), "{path} {width} {size}: a box is as high as its words");
            }
        }
    }
    tab.ends_clean();
}

/// Pictures to lay beside the approved design. Nothing is judged here.
#[test]
#[ignore = "it writes pictures into the folder in FACTKEEP_PICTURES"]
fn pictures_of_work() {
    let Ok(folder) = std::env::var("FACTKEEP_PICTURES") else { return };
    let (mut tab, address) = a_shop();
    let at = some_work(&tab, &address);
    let open = "document.querySelector('#main summary')";
    for (look, width, scheme) in [("wide", 1130, "light"), ("phone", 375, "light"), ("dark", 1130, "dark")] {
        sized(&mut tab.browser, width, 900);
        let wanted = json!({"features": [{"name": "prefers-color-scheme", "value": scheme}]});
        tab.browser.call("Emulation.setEmulatedMedia", &wanted);
        shot(&mut tab, &folder, "tasks", look, "/tasks", &format!("{ROWS} === 10"), "0");
        let filter = "[...document.querySelectorAll('#main button')].find((it) => it.textContent === 'Filter').click()";
        shot(&mut tab, &folder, "tasks-filter", look, "", "", filter);
        shot(
            &mut tab,
            &folder,
            "t1",
            look,
            &at("letter"),
            "document.querySelector('#main').innerText.includes('Letter about opening hours')",
            "0",
        );
        shot(&mut tab, &folder, "new-task", look, "/new", "document.querySelector('#main textarea')", "0");
        for (name, task) in [
            ("task-asks", "list"),
            ("task-chain", "print"),
            ("task-needs-yes", "poster"),
            ("task-in-work", "count"),
        ] {
            shot(&mut tab, &folder, name, look, &at(task), open, "0");
        }
    }
}
