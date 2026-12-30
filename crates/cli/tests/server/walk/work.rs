//! Tasks, one task and the line that gives work in a real browser. What a program can hold about them is held here: name, role and state,
//! the order of the keyboard, and where it is afterwards. Nobody has listened to them with a screen reader, and Safari
//! was not tried.

use serde_json::{Value, json};

use super::frame::{Tab, a_shop, shot};
use super::parts::{READ, has, sized};

const ROWS: &str = "document.querySelectorAll('#main .tls > li').length";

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
        "button \"New task\"",
        "link \"By person\"",
        "link \"By page\"",
        "link \"Board\"",
        "link \"Read the price list\"",
        "button \"Done: Order beans\"",
    ] {
        has(&heard, wanted);
    }
    assert_eq!(tab.run("document.title"), "Tasks · Factkeep");
    let tick = "document.querySelector('[aria-label=\"Done: Order beans\"]').ariaPressed";
    assert_eq!(tab.run(tick), "false");
    let shown =
        "[...document.querySelectorAll('.vbar nav a[aria-current=true]')].map((it) => it.textContent)";
    assert_eq!(tab.run(shown), json!(["By person"]));
    let marks = "[...document.querySelectorAll('[aria-current=page]')].map((it) => it.textContent)";
    assert_eq!(tab.run(marks), json!(["Tasks", "Tasks"]), "the row at the side, and the end of the way");
    let signs = "[...document.querySelectorAll('svg, .glyph, .pic, .mark')].every((one) => one.closest('[aria-hidden=true]'))";
    assert_eq!(tab.run(signs), true);
    // Each stands with whoever does it, says how far it is, and what waits for a person says why.
    let groups = "[...document.querySelectorAll('#main section[aria-label]')].map((it) => it.ariaLabel)";
    assert_eq!(tab.run(groups), json!(["stock-watcher", "writer"]));
    let rows = tab.run("[...document.querySelectorAll('#main .tls > li')].map((it) => [it.closest('section').ariaLabel, it.innerText.replace(/\\s+/g, ' ')].join(': '))");
    let rows: Vec<&str> = rows.as_array().unwrap().iter().map(|row| row.as_str().unwrap()).collect();
    for (begins, ends) in [
        (
            "stock-watcher: Read the price list The price list has no date. Does it count from today? Buying",
            "Waits for an answer",
        ),
        ("stock-watcher: Order beans", "To do"),
        ("writer: One line for the poster", "Waits for a yes"),
        ("writer: Count the cups", "In work"),
        ("writer: Tell the customers begins after 2 other tasks", "To do"),
        ("writer: Answer a customer about opening hours", "Done"),
    ] {
        assert!(
            rows.iter().any(|row| row.starts_with(begins) && row.ends_with(ends)),
            "{begins}, {ends} is not in {rows:#?}"
        );
    }
    assert_eq!(rows.iter().filter(|row| row.ends_with("Waits for a yes")).count(), 1, "{rows:#?}");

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
    assert_eq!(tab.run("document.querySelector('.coll [role=status]').textContent"), "2 tasks");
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
        "button \"Ask for it again\" hasPopup=\"dialog\" expanded=false",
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
    let way = "[...document.querySelectorAll('nav[aria-label=\"Where you are\"] :is(a, [aria-current])')].map((it) => it.textContent)";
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

/// Scenario: web-pages: A person gives work from the tasks
/// Scenario: work-pages: New work
/// Scenario: work-pages: Handed over
/// What someone wants is a page of its own. An agent hears of it when it is handed over, and keys alone are enough.
#[test]
#[ignore = "it needs a browser"]
fn work_is_given_in_ones_own_words() {
    let (mut tab, address) = a_shop();
    let _ = some_work(&tab, &address);
    let key = tab.door.folder().key(&address, "agents/reporter", "work").1;
    tab.handbook("agents/reporter", "Writes the report of each week.", "", true);
    tab.go("/tasks", &format!("{ROWS} > 9"));
    let from_the_top = |tab: &mut Tab, to: &str| {
        tab.run("document.querySelector('#scroll').focus()");
        tab.tab_to(to);
        tab.browser.press(&["Enter"]);
    };
    from_the_top(&mut tab, "New task");
    // One types at once: first the title, then the text.
    tab.browser.write("Report of week 48");
    tab.browser.press(&["Enter"]);
    tab.browser.write("Say what we sold.");
    tab.until("document.querySelector('#title')?.value === 'Report of week 48'");
    tab.until("document.querySelector('#doc').innerText.includes('Say what we sold.')");
    tab.until("document.querySelector('#saved').textContent === 'Saved'");
    assert_eq!(tab.run("document.querySelector('.dialog')"), Value::Null, "no window opens");

    from_the_top(&mut tab, "Who: empty");
    tab.until("[...document.querySelectorAll('[role=menuitem]')].some((it) => it.textContent.startsWith('reporter'))");
    tab.browser.write("repo");
    tab.until("document.activeElement.textContent.startsWith('reporter')");
    tab.browser.press(&["Enter"]);
    tab.until("!document.querySelector('[role=menuitem]') && document.querySelector('[aria-label=\"Who: reporter\"]')");
    let asks_for_work = |tab: &Tab| tab.post_as(&key, "/v1/team/claim", &json!({}));
    assert_eq!(asks_for_work(&tab), Value::Null, "nobody begins before it is handed over");

    from_the_top(&mut tab, "Hand over");
    tab.until("!document.querySelector('[aria-label=\"Hand over\"]') && document.querySelector('[aria-label=Work]').innerText.includes('To do')");
    let claimed = asks_for_work(&tab);
    assert_eq!(claimed["order"]["title"], "Report of week 48", "{claimed}");
    assert!(claimed["order"]["text"].as_str().unwrap().contains("Say what we sold."), "{claimed}");
    tab.until("document.querySelector('[aria-label=Work]').innerText.includes('In work')");

    // An address of before still leads to where work is given.
    tab.go("/new?for=agents%2Freporter", &format!("{ROWS} > 9"));
    assert_eq!(tab.run("document.querySelector('h1').textContent"), "Tasks");
    tab.ends_clean();
}

/// Scenario: task-plans: The yes
/// Scenario: task-plans: An agent throws the plan away
/// Whether it may go is asked alone. After a no, the plan waits for its yes as before, and that yes makes the tasks.
#[test]
#[ignore = "it needs a browser"]
fn a_plan_is_started_on_its_page() {
    let (mut tab, address) = a_shop();
    let key = |name: &str| tab.door.folder().key(&address, name, "work").1;
    let (planner, checker) = (key("agents/planner"), key("agents/checker"));
    let ask = json!({"text": "@planner Make one page of our opening hours.", "plan": true});
    let job = tab.post("/v1/do/job.begin", &ask);
    let plan =
        "1. **Write the page.** It has the hours of each day.\n2. **Hang it up.** Ana puts it on the door.\n";
    tool(&tab, &planner, |held| json!({"held": held, "do": "plan", "text": plan}));
    let task = job["task"].as_str().unwrap().replace('/', "%2F");
    let shown = |tab: &Tab| tab.get(&format!("/v1/job?task={task}"));
    let at = shown(&tab)["plan"]["page"]["key"].as_str().unwrap().to_owned();
    let (yes, no) = (press("Approve and start"), press("No, it stays"));
    tab.go(&format!("/pages/{at}"), &format!("{yes} && !{yes}.disabled"));
    tab.run(&format!("{yes}.click()"));
    tab.until(&format!("!{yes}"));
    assert_eq!(shown(&tab)["tasks"].as_array().unwrap().len(), 2);

    tab.go(&format!("/pages/{at}"), "document.querySelector('[aria-label=\"The plan\"]')");

    // A person wants it different, and while the new plan waits, another agent wants all of it gone.
    let saw = shown(&tab)["plan"]["page"]["version"].clone();
    tab.post("/v1/do/plan.change", &json!({"task": job["task"], "saw": saw, "text": "Tom hangs it up."}));
    let other = plan.replace("Ana puts", "Tom puts");
    {
        let server = tab.door.server();
        let server = server.as_ref().unwrap();
        let held = server.tool(&planner, "claim", &json!({"task": job["task"]})).unwrap()["held"].clone();
        let give = json!({"held": held, "do": "plan", "text": other, "on": format!("{at}@{saw}")});
        server.tool(&planner, "hold", &give).unwrap();
    }
    let read = press("I read it");
    tab.until(&read);
    tab.run(&format!("{read}.click()"));
    tab.until(&format!("{yes} && !{yes}.disabled"));
    let saw = shown(&tab)["plan"]["page"]["version"].clone();
    tab.post_as(&checker, "/v1/do/page.trash", &json!({"key": at, "saw": saw}));
    tab.until(&format!("{no} && !{yes}"));
    tab.run(&format!("{no}.click()"));
    // The page has a new version with the same words, so there is nothing new to read.
    tab.until(&format!("{yes} && !{yes}.disabled && !{no}"));
    tab.run(&format!("{yes}.click()"));
    tab.until(&format!("!{yes}"));
    assert_eq!(shown(&tab)["plan"]["approved"]["by"], "people/ana");
    tab.ends_clean();
}

/// Scenario: work-pages: Ana answers
/// Scenario: work-pages: One is not true
/// An agent asks on the page of the work, a person answers there, and beside the box stands what the agent saw.
#[test]
#[ignore = "it needs a browser"]
fn an_agent_asks_and_says_what_it_saw_on_the_page() {
    let (mut tab, address) = a_shop();
    let writer = tab.door.folder().key(&address, "agents/writer", "work").1;
    let text = "Write to the customers.\n\n- [ ] It fits on one page\n";
    let job = tab.post("/v1/do/job.begin", &json!({"title": "A letter", "text": text, "writing": true}));
    let give = json!({"task": job["task"], "saw": job["page"]["version"]});
    tab.post("/v1/do/task.give", &give);
    let asks = json!([
        {"text": "Who signs it?", "answers": ["Ana", "The shop"]},
        {"text": "How long is it?", "answers": ["Half a page", "One page"]},
    ]);
    tool(&tab, &writer, |held| json!({"held": held, "do": "ask", "questions": asks}));

    let choice = "document.querySelector('.answering input[value=\"The shop\"]')";
    tab.go(&format!("/pages/{}", job["page"]["key"].as_str().unwrap()), choice);
    // With the keys alone: Enter goes on to the next question, and after the last one to the button.
    tab.run(&format!("{choice}.focus()"));
    tab.browser.press(&[" ", "Enter"]);
    tab.until("document.activeElement.closest('[role=group]')?.innerText.includes('How long is it?')");
    assert!(tab.run(&format!("{choice}.checked")) == true, "going on takes nothing back");
    tab.browser.press(&["ArrowDown", "Enter"]);
    tab.until("document.activeElement.textContent.trim() === 'Send answers'");
    tab.browser.press(&["Enter"]);
    tab.until("!document.querySelector('.answering')");
    let claimed = tab.door.server().as_ref().unwrap().tool(&writer, "claim", &json!({})).unwrap();
    let goal = claimed["goal"].as_str().unwrap();
    assert!(goal.contains("The shop") && goal.contains("One page"), "{claimed}");

    let letter = json!({"key": "shop/letter", "title": "Letter", "markdown": "Dear customers"});
    let seen = json!([{"box": "It fits on one page", "is": false, "saw": "Two pages"}]);
    let push = json!({"held": claimed["held"], "done": true, "note": "It is long", "seen": seen, "documents": [letter]});
    tab.door.server().as_ref().unwrap().tool(&writer, "push", &push).unwrap();
    tab.until("document.querySelector('#doc .seen.bad')?.textContent.includes('Two pages')");
    tab.ends_clean();
}

/// Scenario: work-pages: From the work to its result
/// Scenario: work-pages: An answer with several lines
/// Before the yes and after it, one press on the page of the work opens what came out of it, and the order stays.
#[test]
#[ignore = "it needs a browser"]
fn a_result_is_one_press_away_from_its_work() {
    let (mut tab, address) = a_shop();
    let writer = tab.door.folder().key(&address, "agents/writer", "work").1;
    let ask =
        json!({"title": "Spring letter", "text": "Write to our customers about spring.", "writing": true});
    let job = tab.post("/v1/do/job.begin", &ask);
    tab.post("/v1/do/task.give", &json!({"task": job["task"], "saw": job["page"]["version"]}));
    let own = job["page"]["key"].as_str().unwrap().to_owned();
    tool(&tab, &writer, |held| json!({"held": held, "do": "ask", "questions": [{"text": "Which plants?"}]}));

    // A list that is typed stays a list on the page.
    let line = "document.querySelector('.answering textarea')";
    tab.go(&format!("/pages/{own}"), line);
    tab.run(&format!("{line}.focus()"));
    tab.browser.write("- Hosta");
    tab.browser.press(&["Shift+Enter"]);
    tab.browser.write("- Fern");
    tab.browser.press(&["Enter"]);
    tab.until("!document.querySelector('.answering')");
    let items = "[...document.querySelectorAll('#doc li')].map((it) => it.innerText.trim()).join()";
    tab.until(&format!("{items} === 'Hosta,Fern'"));
    let order = tab.run("document.querySelector('#doc').innerText");

    let letter = json!({"key": format!("{own}/letter"), "title": "Letter to our customers", "markdown": "Dear customers"});
    {
        let server = tab.door.server();
        let server = server.as_ref().unwrap();
        let held = server.tool(&writer, "claim", &json!({})).unwrap()["held"].clone();
        let push = json!({"held": held, "done": true, "note": "It is there", "documents": [letter]});
        server.tool(&writer, "push", &push).unwrap();
    }
    let link = |within: &str| {
        format!(
            "[...document.querySelectorAll('{within} a')].find((it) => it.innerText.includes('Letter to our customers'))"
        )
    };
    let waits = link("[aria-label=\"What came out of it\"]");
    tab.until(&waits);
    tab.run(&format!("{waits}.click()"));
    let yes = press("Yes, take it");
    tab.until(&format!(
        "document.querySelector('#main').innerText.includes('Dear customers') && {yes} && !{yes}.disabled"
    ));
    tab.run(&format!("{yes}.click()"));
    tab.until(&format!("!{yes}"));

    let result = link("[aria-label=\"Work\"]");
    tab.go(&format!("/pages/{own}"), &result);
    // The rows can stand there a moment before the text. The order is as it was.
    tab.until(&format!("document.querySelector('#doc').innerText === {order}"));
    tab.run(&format!("{result}.click()"));
    tab.until(&format!("location.pathname === '/pages/{own}/letter' && document.querySelector('#main').innerText.includes('Dear customers')"));
    tab.ends_clean();
}

/// The button with these words.
fn press(words: &str) -> String {
    format!(
        "[...document.querySelectorAll('#main button')].find((it) => it.textContent.trim() === '{words}')"
    )
}

/// Takes the next task as this agent, and calls `hold` with what is made of it.
fn tool(tab: &Tab, key: &str, hold: impl FnOnce(&Value) -> Value) {
    let server = tab.door.server();
    let server = server.as_ref().unwrap();
    let claimed = server.tool(key, "claim", &json!({})).unwrap();
    server.tool(key, "hold", &hold(&claimed["held"])).unwrap();
}

/// Scenario: tasks-for-people: The own page of a task ends it
#[test]
#[ignore = "it needs a browser"]
fn a_person_ends_their_own_task_on_its_page() {
    let (mut tab, _) = Tab::in_a_new_space("Tea shop");
    let made = tab.post(
        "/v1/team/assign",
        &json!({"tasks": [{"name": "bags", "title": "Order the bags", "goal": "Order the bags", "for": "people/ana"}]}),
    );
    let task = made["tasks"][0].as_str().unwrap().trim_start_matches("sys/tasks/").to_owned();
    let done =
        "[...document.querySelectorAll('#main button')].filter((it) => it.innerText === 'Done').length";
    tab.go(&format!("/t/{task}"), &format!("{done} === 1"));
    let says = tab.run(SAYS);
    assert!(says.as_str().unwrap().contains("This task is yours."), "{says}");
    tab.tab_to("Done");
    tab.browser.press(&["Enter"]);
    tab.until(&format!(
        "document.querySelector('#main').innerText.includes('All steps are done.') && {done} === 0"
    ));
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
        .collect::<Vec<_>>();
    for (width, scheme) in [(1130, "light"), (1130, "dark"), (375, "light"), (375, "dark")] {
        sized(&mut tab.browser, width, 900);
        let wanted = json!({"features": [{"name": "prefers-color-scheme", "value": scheme}]});
        tab.browser.call("Emulation.setEmulatedMedia", &wanted);
        for (path, open) in &pages {
            tab.go(path, open);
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
        let new = "[...document.querySelectorAll('#main button')].find((it) => it.textContent.trim() === 'New task').click()";
        shot(&mut tab, &folder, "new-task", look, "/tasks", &format!("{ROWS} === 10"), new);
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
