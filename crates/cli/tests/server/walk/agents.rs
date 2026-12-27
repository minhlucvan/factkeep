//! The page of an agent in a real browser: what stands first on each day of its life, what a person changes there, and
//! where the keyboard is afterwards. Nobody has listened to it with a screen reader, and Safari was not tried.

use serde_json::{Value, json};

use super::frame::{Tab, a_shop, shot};
use super::parts::{READ, has, sized};
use crate::team::keep;

/// The parts of the page, from the top.
const PARTS: &str = "[...document.querySelectorAll('#main .one-agent > section, #main .one-agent > .again')].map((it) => it.ariaLabel ?? it.querySelector('h2, summary').textContent)";
const WORDS: &str = "document.querySelector('#main').innerText";
/// An agent that was at work, and of which nobody has heard for some days. A server cannot be asked to wait so long.
const QUIET: &str = "const asks = window.fetch; window.fetch = async (to, how) => { const answer = await asks(to, how); \
     if (!String(to).endsWith('/v1/team/agents')) return answer; const said = await answer.json(); \
     for (const one of said.agents) if (one.agent === 'agents/writer') Object.assign(one, { quiet: true, heard_at: '2026-01-05T09:00:00Z' }); \
     return new Response(JSON.stringify(said)); };";

const HANDBOOK: &str = "# Role\n\nWrites short texts for the window and the website.\n\n## How it works\n\nHands in a \
                        **draft** first, and asks [the shop](https://shop.example/) or runs `count`.\n\n1. Read the \
                        offer\n2. Write two lines\n\n## What it must never do\n\n- Promise a price\n- Use <img src=x \
                        onerror=alert(1)> or [this](javascript:alert(1))\n\n| Word | Instead |\n| --- | --- |\n| \
                        dairy | milk |\n\n> Short is kind.\n";
/// As in the approved design, for the pictures.
const PLAIN: &str = "## Its role\n\nWrites short texts for the window and the website.\n\n## How it works\n\nFollows \
                     the Handbook of the company.\n\nUses the skill Short shop texts. Hands in a draft on its desk \
                     first.\n\n## What it decides alone\n\n- Which words it takes.\n\n## What it asks first\n\n- A \
                     text with a price in it.\n\n## What it must never do\n\n- Promise a price that is not on a \
                     product page.\n";
const SEAT: &str = "place = \"writes\"\nwindow = true\n[tools]\nmail = \"asks\"\nshell = \"no\"\n";

#[track_caller]
fn write(tab: &Tab, agent: &str, saw: &Value, text: &str, seat: &str) {
    let files = {
        let server = tab.door.server();
        let server = server.as_ref().unwrap();
        json!({"AGENTS.md": keep(server, &tab.key, text), "agent.toml": keep(server, &tab.key, seat)})
    };
    let title = agent.trim_start_matches("agents/");
    let page = json!({"key": agent, "saw": saw, "artifact": {"_artifact": {"title": title, "body": {"folder": files}}}});
    tab.post("/v1/team/push", &json!({"artifacts": [page]}));
}

fn approve(tab: &Tab, agent: &str, saw: u64) {
    tab.post("/v1/team/review", &json!({"key": agent, "saw": saw, "act": "approve"}));
}

/// The shop, in which the writer has a longer handbook, did one task and works on the next.
fn a_team() -> (Tab, String) {
    let (tab, address) = a_shop();
    write(&tab, "agents/writer", &json!(1), HANDBOOK, SEAT);
    approve(&tab, "agents/writer", 2);
    // Ana logged it in, so she let it in.
    let login = tab.post("/v1/do/login.agent", &json!({"as": "agents/writer"}));
    let writer = login["secret"].as_str().unwrap().to_owned();
    let page = json!({"key": "shop/poster", "artifact": {"_artifact": {"title": "Poster", "body": {"markdown": "Spring begins here.\n"}}}});
    tab.post_as(&writer, "/v1/team/push", &json!({"artifacts": [page]}));
    (tab, address)
}

/// The writer hands something in, and a person says yes to it.
fn one_good_result(tab: &Tab, writer: &str) {
    let task = json!({"name": "line", "title": "A line", "goal": "Write it.", "for": "agents/writer"});
    let task = tab.post("/v1/team/assign", &json!({"tasks": [task]}))["tasks"][0].clone();
    let held = tab.post_as(writer, "/v1/team/claim", &json!({"task": task}))["held"].clone();
    let page = json!({"key": "shop/line", "artifact": {"_artifact": {"title": "Line", "body": {"markdown": "Milk.\n"}}}});
    let done = json!({"held": held, "done": true, "note": "Done", "artifacts": [page]});
    let draft = tab.post_as(writer, "/v1/team/push", &done);
    let key = draft["drafts"][0]["key"].as_str().unwrap_or_else(|| panic!("{draft}")).to_owned();
    approve(tab, &key, 1);
}

fn there(title: &str) -> String {
    format!(
        "document.querySelector('h1').textContent === '{title}' && document.querySelector('#main .handbook')"
    )
}

/// Scenario: web-pages: A new agent and one that has worked
/// Whoever never started it does that first. Later a person comes to see what it is for and what it did.
#[test]
#[ignore = "it needs a browser"]
fn the_page_of_an_agent_begins_with_what_comes_next() {
    let (mut tab, _) = a_team();
    // Nobody read its handbook yet, so all of it is open.
    tab.go("/agents/builder", &there("builder"));
    assert_eq!(tab.run(PARTS), json!(["Handbook", "What it may do"]));
    let heard = tab.browser.heard();
    for wanted in [
        "note \"\"",
        "link \"Read it and decide\"",
        "link \"People and agents\"",
        "heading \"builder\" level=1",
        "region \"Handbook\"",
        "heading \"Role\" level=2",
    ] {
        has(&heard, wanted);
    }
    let words = tab.run(WORDS).as_str().unwrap().to_owned();
    for wanted in ["Waits for a yes", "Is its handbook right?", "Builds the website and puts it live."] {
        assert!(words.contains(wanted), "{wanted} is not in {words}");
    }
    assert!(!words.contains("New task") && !words.contains("Let it go"), "{words}");
    assert_eq!(tab.run("document.title"), "builder · Factkeep");
    assert_eq!(
        tab.run("[...document.querySelectorAll('#main a')].find((it) => it.textContent === 'Read it and decide').pathname.endsWith('/w/agents/builder')"),
        true
    );

    // It has a yes and was never started.
    tab.go("/agents/planner", &format!("{} && document.querySelector('.paste')", there("planner")));
    assert_eq!(tab.run(PARTS), json!(["Start it", "Handbook", "What it may do"]));
    let text = tab.run("document.querySelector('.paste').textContent").as_str().unwrap().to_owned();
    assert!(text.contains("factkeep start agent planner") && !text.contains("fk_"), "{text}");
    has(&tab.browser.heard(), "button \"Copy the text\"");
    tab.run("document.querySelector('#scroll').focus()");
    let before = tab.tab_to("Copy the text");
    assert_eq!(before, ["The text for planner"], "what one can do stands in the order of the page");
    tab.browser.press(&["Enter"]);
    tab.until("[...document.querySelectorAll('#main [role=status]')].some((it) => /copied|selected/.test(it.textContent))");

    // It was at work.
    tab.go("/agents/writer", &format!("{} && document.querySelector('#main .lst')", there("writer")));
    let parts =
        ["Handbook", "Works on now", "What it did last", "What it may do", "Start it in another window"];
    assert_eq!(tab.run(PARTS), json!(parts));
    let words = tab.run(WORDS).as_str().unwrap().to_owned();
    for wanted in [
        "works now",
        "Works on now\nText for the spring offer",
        "Writes short texts for the window and the website.",
        "Promise a price",
        "writer wrote Poster",
        "Let in by\nAna",
        "asks a person first",
        "an instruction and no lock",
    ] {
        assert!(words.contains(wanted), "{wanted} is not in {words}");
    }
    assert!(!words.contains("agents/writer"), "a name for programs is not for people: {words}");
    assert_eq!(tab.run("document.querySelector('#main details').open"), false);
    let to = |name: &str| {
        format!(
            "[...document.querySelectorAll('#main a')].find((it) => it.textContent === '{name}').getAttribute('href')"
        )
    };
    assert!(
        tab.run(&to("All of it in the journal")).as_str().unwrap().ends_with("/journal?by=agents%2Fwriter")
    );
    // Work for it is in the menu of its page.
    tab.run("document.querySelector('[aria-label=More]').focus()");
    tab.browser.press(&["Enter"]);
    tab.until("document.activeElement.matches('[role=menuitem]')");
    has(&tab.browser.heard(), "menuitem \"Give work To writer\"");
    tab.browser.press(&["Enter"]);
    tab.until("location.search === '?for=agents%2Fwriter' && document.title.startsWith('New task')");
    tab.ends_clean();
}

/// All of the handbook is the text of the page, and whatever is in it stays words.
#[test]
#[ignore = "it needs a browser"]
fn a_handbook_is_the_text_of_its_page() {
    let (mut tab, _) = a_team();
    tab.go("/agents/writer", &there("writer"));
    let heard = tab.browser.heard();
    for wanted in [
        "region \"Handbook\"",
        "heading \"Role\" level=2",
        "heading \"How it works\" level=3",
        "link \"the shop\"",
        "table \"\"",
        "columnheader \"Instead\"",
        "link \"All files of its folder\"",
    ] {
        has(&heard, wanted);
    }
    let text = "document.querySelector('.handbook')";
    assert_eq!(
        tab.run(&format!("[...{text}.querySelectorAll('strong, code, blockquote, ol > li, ul > li, td')].map((it) => it.textContent.trim())")),
        json!(["draft", "count", "Read the offer", "Write two lines", "Promise a price", "Use <img src=x onerror=alert(1)> or this", "dairy", "milk", "Short is kind."])
    );
    assert_eq!(tab.run(&format!("{text}.querySelectorAll('img, [href^=javascript]').length")), 0);
    let link = tab.run(&format!(
        "(() => {{ const it = {text}.querySelector('a[target]'); return [it.href, it.rel]; }})()"
    ));
    assert_eq!(link, json!(["https://shop.example/", "noopener noreferrer"]));
    // A better version waits, and the one with a yes goes on to count.
    write(&tab, "agents/writer", &json!(2), "# Role\n\nWrites everything.\n", SEAT);
    tab.until("document.querySelector('#main .yellow[role=note]')");
    let words = tab.run(WORDS).as_str().unwrap().to_owned();
    assert!(
        words.contains("A new version of its handbook waits for a yes. Until then the old one counts."),
        "{words}"
    );
    assert!(words.contains("Writes short texts") && !words.contains("Writes everything"), "{words}");
    tab.ends_clean();
}

/// A trial, its end, letting go and taking back. Letting go asks once more. The keyboard is never lost.
#[test]
#[ignore = "it needs a browser"]
fn a_person_puts_an_agent_on_trial_and_lets_it_go() {
    let (mut tab, address) = a_team();
    let stands = |tab: &Tab| {
        let all = tab.post("/v1/team/agents", &json!({}));
        let all = all["agents"].as_array().unwrap().clone();
        all.into_iter().find(|one| one["agent"] == "agents/writer").unwrap()["stands"].clone()
    };
    tab.go("/agents/writer", &there("writer"));
    tab.run("document.querySelector('#scroll').focus()");
    tab.tab_to("Put it on trial");
    tab.browser.press(&["Enter"]);
    tab.until("document.querySelector('.trial') && document.querySelector('.trial').innerText.includes('0 of 5 good')");
    assert_eq!(stands(&tab), json!({"trial": {"results": 5}}));
    assert_eq!(tab.run("document.activeElement.id"), "scroll", "the button is gone, and the keyboard is not");
    assert_eq!(tab.run("document.querySelector('.trial').open"), false);
    has(&tab.browser.heard(), "status \"\" live=\"polite\"");
    assert_eq!(
        tab.run("document.querySelector('.toast').textContent"),
        "Its next five results wait for a yes."
    );
    assert_eq!(tab.run("[...document.querySelectorAll('#main button')].some((it) => it.textContent === 'Put it on trial')"), false);

    // Enough of its results are read, so the page asks for the decision by itself.
    let one = json!({"agent": "agents/writer", "stands": {"trial": {"results": 1}}});
    tab.post("/v1/do/member.place", &one);
    let writer = tab.door.folder().key(&address, "agents/writer", "work").1;
    one_good_result(&tab, &writer);
    tab.go("/agents/writer", "document.querySelector('.trial')?.open");
    let heard = tab.browser.heard();
    for wanted in
        ["button \"Take it into the team\"", "button \"Read five more\"", "button \"Do not take it in\""]
    {
        has(&heard, wanted);
    }
    tab.run("document.querySelector('#scroll').focus()");
    tab.tab_to("Read five more");
    tab.browser.press(&["Enter"]);
    tab.until("document.querySelector('.trial').innerText.includes('0 of 5 good')");

    tab.run("document.querySelector('.trial').open = true; document.querySelector('.trial summary').focus()");
    tab.tab_to("Take it into the team");
    tab.browser.press(&["Enter"]);
    tab.until("!document.querySelector('.trial')");
    assert_eq!(stands(&tab), json!("team"));

    // It asks once more, and Escape changes nothing.
    tab.tab_to("Let it go");
    tab.browser.press(&["Enter"]);
    tab.until("document.querySelector('[role=dialog]')");
    has(&tab.browser.heard(), "dialog \"Let writer go?\"");
    tab.browser.press(&["Escape"]);
    tab.until("!document.querySelector('[role=dialog]')");
    assert_eq!((tab.here().as_str(), stands(&tab)), ("Let it go", json!("team")));
    tab.browser.press(&["Enter"]);
    tab.until("document.querySelector('[role=dialog]')");
    tab.run("[...document.querySelectorAll('[role=dialog] button')].find((it) => it.textContent === 'Let it go').focus()");
    tab.browser.press(&["Enter"]);
    tab.until("!document.querySelector('[role=dialog]') && [...document.querySelectorAll('#main .tag')].some((it) => it.textContent === 'Let go')");
    assert_eq!(stands(&tab), json!("out"));
    assert_eq!(tab.run("document.activeElement.id"), "scroll");
    let words = tab.run(WORDS).as_str().unwrap().to_owned();
    assert!(!words.contains("New task") && !words.contains("Start it"), "{words}");
    assert!(words.contains("Still holds") && !words.contains("Works on now"), "{words}");
    tab.tab_to("Take it back into the team");
    tab.browser.press(&["Enter"]);
    tab.until(&format!("{WORDS}.includes('Let it go')"));
    assert_eq!(stands(&tab), json!("team"));
    tab.ends_clean();
}

/// Whoever only reads sees all of it and changes nothing. One that is quiet says how to start it again.
#[test]
#[ignore = "it needs a browser"]
fn who_only_reads_and_an_agent_that_is_quiet() {
    let (mut tab, address) = a_team();
    tab.browser.call("Page.addScriptToEvaluateOnNewDocument", &json!({"source": QUIET}));
    tab.go("/agents/writer", &format!("{} && document.querySelector('.paste')", there("writer")));
    let words = tab.run(WORDS).as_str().unwrap().to_owned();
    assert!(
        words.contains(
            "Start it again. The text for it is below, and it goes on with the work that waits for it."
        ),
        "{words}"
    );
    assert!(
        words.contains("Away since") && !words.contains("works now"),
        "nobody has heard from it: {words}"
    );
    let parts = tab.run(PARTS);
    assert_eq!(parts[0], "Handbook", "how to start it comes first only while nobody ever did: {parts}");
    assert_eq!(tab.run("document.querySelector('.again').open"), true);

    let guest = tab.door.folder().key(&address, "people/guest", "read").1;
    tab.door.sign_in_with(&guest);
    tab.go("/agents/builder", &there("builder"));
    let words = tab.run(WORDS).as_str().unwrap().to_owned();
    assert!(words.contains("Read it") && !words.contains("Read it and decide"), "{words}");
    tab.go("/agents/planner", &there("planner"));
    assert_eq!(tab.run("document.querySelectorAll('#page button.line, #page button.main').length"), 0);
    let words = tab.run(WORDS).as_str().unwrap().to_owned();
    assert_eq!(tab.run("Boolean(document.querySelector('[aria-label=More]'))"), false);
    for hidden in ["New task", "Start it", "Let it go", "Put it on trial"] {
        assert!(!words.contains(hidden), "{hidden} is in {words}");
    }
    tab.go("/agents/nobody", "document.querySelector('#main [role=alert]')");
    assert!(tab.run(WORDS).as_str().unwrap().contains("There is no agent with the name nobody."));
}

/// A new agent is work for admin, and a new person gets a key. Who may do neither has no button for it.
#[test]
#[ignore = "it needs a browser"]
fn someone_new_comes_in() {
    let (mut tab, address) = a_team();
    let list = "document.querySelectorAll('#main .lst > li').length > 4";
    tab.go("/people", list);
    has(&tab.browser.heard(), "button \"New\" hasPopup=\"menu\" expanded=false");
    tab.run("document.querySelector('#scroll').focus()");
    assert!(tab.tab_to("New").is_empty(), "it stands before the list");

    // An agent: a person says what for, and admin writes its handbook. Nobody comes in by this.
    let choose = |tab: &mut Tab, name: &str| {
        tab.browser.press(&["Enter"]);
        tab.until("document.querySelectorAll('[role=menuitem]').length === 2");
        tab.run(&format!("[...document.querySelectorAll('[role=menuitem]')].find((it) => it.textContent.startsWith('{name}')).click()"));
        tab.until("document.querySelector('[role=dialog] input') === document.activeElement");
    };
    let say = |tab: &mut Tab, words: &str| {
        tab.browser.call("Input.insertText", &json!({"text": words}));
        tab.browser.press(&["Enter"]);
    };
    choose(&mut tab, "Let admin prepare an agent");
    has(&tab.browser.heard(), "textbox \"What should it take care of?\"");
    say(&mut tab, "Our releases");
    tab.until("!document.querySelector('[role=dialog]') && document.querySelector('.toast')");
    assert!(tab.run("document.querySelector('.toast').textContent").as_str().unwrap().contains("admin"));
    assert_eq!(tab.here(), "New");
    let board = tab.post("/v1/team/board", &json!({})).to_string();
    assert!(board.contains("Prepare an agent: Our releases") && board.contains("agents/admin"), "{board}");

    // A person: a name, and a key that is shown once. They only see, until someone says more in the list.
    choose(&mut tab, "Add a person");
    say(&mut tab, "Ana");
    tab.until("document.querySelector('[role=dialog] [role=alert]')");
    tab.run("document.querySelector('[role=dialog] input').select()");
    say(&mut tab, "Zoë Long");
    tab.until("document.querySelector('[role=dialog] input')?.value.startsWith('fk_')");
    let key = tab.run("document.querySelector('[role=dialog] input').value").as_str().unwrap().to_owned();
    tab.browser.press(&["Escape"]);
    assert_eq!(tab.run("document.querySelector('[role=dialog]') !== null"), true, "nobody can see it again");
    tab.run("[...document.querySelectorAll('[role=dialog] button')].find((it) => it.textContent === 'I have it').click()");
    tab.until("!document.querySelector('[role=dialog]') && [...document.querySelectorAll('#main .lst > li')].some((it) => it.textContent.includes('Zoe long') && it.textContent.includes('sees'))");
    assert_eq!(tab.here(), "New");
    assert_eq!(tab.run(&format!("document.documentElement.outerHTML.includes('{key}')")), false);
    choose(&mut tab, "Add a person");
    let box_ = "document.querySelector('[role=dialog] input').value";
    assert_eq!(tab.run(box_), "", "the key of the one before is gone");
    tab.browser.press(&["Escape"]);
    tab.until("!document.querySelector('[role=dialog]')");
    // The key works, and it is not one to manage with.
    assert!(tab.post_as(&key, "/v1/team/agents", &json!({}))["agents"].is_array());

    let guest = tab.door.folder().key(&address, "people/guest", "read").1;
    tab.door.sign_in_with(&guest);
    tab.go("/people", list);
    assert!(!tab.browser.heard().iter().any(|it| it.starts_with("button \"New\"")));
}

#[test]
#[ignore = "it needs a browser"]
fn each_word_about_an_agent_can_be_read() {
    let (mut tab, _) = a_team();
    let trial = json!({"agent": "agents/planner", "stands": {"trial": {"results": 5}}});
    tab.post("/v1/do/member.place", &trial);
    for (width, scheme) in [(1130, "light"), (1130, "dark"), (375, "light"), (375, "dark")] {
        sized(&mut tab.browser, width, 900);
        let wanted = json!({"features": [{"name": "prefers-color-scheme", "value": scheme}]});
        tab.browser.call("Emulation.setEmulatedMedia", &wanted);
        for name in ["writer", "builder", "planner"] {
            tab.go(&format!("/agents/{name}"), &there(name));
            tab.run("for (const it of document.querySelectorAll('#main details')) it.open = true;");
            for size in ["", "200%"] {
                tab.run(&format!("document.documentElement.style.fontSize = '{size}'"));
                let found = tab.run(READ);
                assert_eq!(found["wrong"], json!([]), "{name} {width} {scheme} {size}");
            }
        }
    }
    tab.ends_clean();
}

/// Pictures to lay beside the approved design. Nothing is judged here.
#[test]
#[ignore = "it writes pictures into the folder in FACTKEEP_PICTURES"]
fn pictures_of_an_agent() {
    let Ok(folder) = std::env::var("FACTKEEP_PICTURES") else { return };
    let (mut tab, address) = a_team();
    let writer = tab.door.folder().key(&address, "agents/writer", "work").1;
    write(&tab, "agents/writer", &json!(2), PLAIN, SEAT);
    approve(&tab, "agents/writer", 3);
    let taken = |tab: &mut Tab, name: &str, agent: &str, ready: &str, run: &str| {
        for (look, width, scheme) in
            [("wide", 1130, "light"), ("phone", 375, "light"), ("dark", 1130, "dark")]
        {
            sized(&mut tab.browser, width, 1300);
            let wanted = json!({"features": [{"name": "prefers-color-scheme", "value": scheme}]});
            tab.browser.call("Emulation.setEmulatedMedia", &wanted);
            let ready = format!("{} && ({ready})", there(agent));
            shot(tab, &folder, name, look, &format!("/agents/{agent}"), &ready, run);
        }
    };
    let place = |tab: &Tab, stands: Value| {
        tab.post("/v1/do/member.place", &json!({"agent": "agents/writer", "stands": stands}));
    };
    taken(&mut tab, "agent", "writer", "true", "0");
    for (look, width, scheme) in [("wide", 1130, "light"), ("phone", 375, "light"), ("dark", 1130, "dark")] {
        sized(&mut tab.browser, width, 1300);
        let wanted = json!({"features": [{"name": "prefers-color-scheme", "value": scheme}]});
        tab.browser.call("Emulation.setEmulatedMedia", &wanted);
        let ready = "document.querySelector('.list-bar button')";
        shot(&mut tab, &folder, "people-new", look, "/people", ready, &format!("{ready}.click()"));
        for (name, row) in [("people-new-agent", 0), ("people-new-person", 1)] {
            let press = format!(
                "(async () => {{ {ready}.click(); await new Promise((done) => setTimeout(done, 300)); document.querySelectorAll('[role=menuitem]')[{row}].click(); }})()"
            );
            shot(&mut tab, &folder, name, look, "/people", ready, &press);
        }
        tab.browser.call("Input.insertText", &json!({"text": format!("Eva {look}")}));
        tab.browser.press(&["Enter"]);
        tab.until("document.querySelector('[role=dialog] input')?.value.startsWith('fk_')");
        let made_up = "document.querySelector('[role=dialog] input').value = 'fk_made_up_for_this_picture'";
        shot(&mut tab, &folder, "people-new-key", look, "", "", made_up);
    }
    taken(&mut tab, "agent-new", "builder", "true", "0");
    taken(&mut tab, "agent-start", "planner", "document.querySelector('.paste')", "0");
    write(&tab, "agents/writer", &json!(3), "# Role\n\nWrites everything.\n", SEAT);
    taken(&mut tab, "agent-waits", "writer", "true", "0");
    place(&tab, json!({"trial": {"results": 1}}));
    let open = "document.querySelector('.trial').open = true";
    taken(&mut tab, "agent-trial", "writer", "true", open);
    one_good_result(&tab, &writer);
    taken(&mut tab, "agent-decide", "writer", "document.querySelector('.trial')?.open", "0");
    place(&tab, json!("out"));
    taken(&mut tab, "agent-out", "writer", "true", "0");
    place(&tab, json!("team"));
    tab.browser.call("Page.addScriptToEvaluateOnNewDocument", &json!({"source": QUIET}));
    taken(&mut tab, "agent-quiet", "writer", "document.querySelector('.paste')", "0");
}
