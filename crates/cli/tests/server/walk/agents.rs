//! The page of an agent in a real browser: what stands first on each day of its life, what a person changes there, and
//! where the keyboard is afterwards. Nobody has listened to it with a screen reader, and Safari was not tried.

use serde_json::{Value, json};

use super::frame::{Tab, a_shop, line, shot};
use super::parts::{READ, has, sized};
use crate::team::keep;

/// The parts of the page, from the top.
const PARTS: &str = "[...document.querySelectorAll('#main .one-agent section')].map((it) => it.ariaLabel)";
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

/// Opens "···", goes to what begins so with the first letters, and chooses it. All of it with keys.
fn from_the_menu(tab: &mut Tab, name: &str) {
    tab.run("document.querySelector('[aria-label=More]').focus()");
    tab.browser.press(&["Enter"]);
    tab.until("document.activeElement.matches('[role=menuitem]')");
    tab.browser.write(name);
    tab.until(&format!("document.activeElement.textContent.startsWith('{name}')"));
    tab.browser.press(&["Enter"]);
}

const TOAST: &str = "document.querySelector('.toast')?.textContent";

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

/// The front page of an agent is there, with all that it asks for.
fn there(title: &str) -> String {
    format!(
        "document.querySelector('h1')?.textContent === '{title}' && document.querySelector('#main .one-agent') && !document.querySelector('#main [aria-busy=true]')"
    )
}

/// The names of its tabs, in their order.
const TABS: &str = "[...document.querySelectorAll('#main .deep-tabs a')].map((it) => it.innerText.trim())";

/// Scenario: web-pages: A new agent and one that has worked
/// Scenario: agents-as-pages: The handbook is on the page before the yes
/// Scenario: agents-as-pages: Open with the yes first
/// Scenario: agents-as-pages: The prompt is copied in a browser
/// Whoever never started it does that first. Later a person comes to see what it is for and what it did.
#[test]
#[ignore = "it needs a browser"]
fn the_page_of_an_agent_begins_with_what_comes_next() {
    let (mut tab, address) = a_team();
    // Nobody said yes to it yet: its whole handbook stands on its page with the one button that is its yes.
    tab.go(
        "/agents/builder",
        &format!(
            "{} && document.querySelector('#main .one-agent section[aria-label=\"Its handbook\"] .handbook')",
            there("builder")
        ),
    );
    assert_eq!(tab.run(PARTS), json!(["Its handbook"]));
    assert_eq!(tab.run(TABS), json!(["Overview", "Inbox", "Outbox", "Tasks", "Journal", "Settings"]));
    let heard = tab.browser.heard();
    for wanted in [
        "note \"\"",
        "button \"Open its program — you agree to this handbook\"",
        "link \"Members\"",
        "heading \"builder\" level=1",
        "region \"Its handbook\"",
    ] {
        has(&heard, wanted);
    }
    let words = tab.run(WORDS).as_str().unwrap().to_owned();
    for wanted in [
        "Nobody has said yes to this agent yet",
        "Builds the website and puts it live.",
        "With",
        "Another",
        "Open its program — you agree to this handbook",
    ] {
        assert!(words.contains(wanted), "{wanted} is not in {words}");
    }
    assert!(
        !words.contains("Give work") && tab.run("!document.querySelector('[aria-label=More]')") == true,
        "{words}"
    );
    assert_eq!(tab.run("document.title"), "builder · Factkeep");
    assert_eq!(
        tab.run(
            "[...document.querySelectorAll('#main .one-agent .deep-head button')].map((it) => it.textContent)"
        ),
        json!(["Open its program — you agree to this handbook"])
    );

    // It has a yes and was never started: the one thing to do next is to open its program, and the prompt holds no key.
    tab.go("/agents/planner", &there("planner"));
    assert_eq!(tab.run(TABS), json!(["Overview", "Inbox", "Outbox", "Tasks", "Journal", "Settings"]));
    tab.tab_to("Open its program");
    tab.browser.press(&["Enter"]);
    tab.until("document.querySelector('[role=dialog] .paste')");
    let text =
        tab.run("document.querySelector('[role=dialog] .paste').textContent").as_str().unwrap().to_owned();
    assert!(
        text.contains("factkeep login")
            && text.contains("--as agents/planner")
            && text.contains("factkeep start agent planner")
            && text.contains("Read your handbook first")
            && !text.contains("fk_"),
        "{text}"
    );
    has(&tab.browser.heard(), "button \"Copy prompt\"");
    tab.run("document.querySelector('[role=dialog] button.main').focus()");
    tab.browser.press(&["Enter"]);
    tab.until("document.querySelector('[role=dialog] [role=status]')?.textContent.match(/copied|selected/)");
    tab.browser.press(&["Escape"]);
    tab.until("!document.querySelector('[role=dialog]')");

    // It was at work.
    tab.go(
        "/agents/writer",
        &format!("{} && document.querySelector('[aria-label=Lately] a')", there("writer")),
    );
    assert_eq!(tab.run(PARTS), json!(["Now", "Lately", "Its pages"]));
    let words = tab.run(WORDS).as_str().unwrap().to_owned();
    for wanted in [
        "Now\nText for the spring offer",
        "Writes short texts for the window and the website.",
        "Poster",
        "Handbook",
    ] {
        assert!(words.contains(wanted), "{wanted} is not in {words}");
    }
    assert!(!words.contains("agents/writer"), "a name for programs is not for people: {words}");
    tab.go("/agents/writer?at=settings", &format!("{WORDS}.includes('Looked after by')"));
    let words = tab.run(WORDS).as_str().unwrap().to_owned();
    for wanted in ["Ana", "mail: asks first", "shell: no"] {
        assert!(words.contains(wanted), "{wanted} is not in {words}");
    }
    // Work for it is one line, from the button beside its name. The menu of its page has what a window agent can do.
    tab.run("document.querySelector('[aria-label=More]').focus()");
    tab.browser.press(&["Enter"]);
    tab.until("document.activeElement.matches('[role=menuitem]')");
    has(&tab.browser.heard(), "menuitem \"Put it on trial");
    tab.browser.press(&["Escape"]);
    let begun = "document.querySelector('[aria-label=Work] [aria-label=\"Who: writer\"]')";
    tab.go("/agents/writer", &there("writer"));
    tab.tab_to("Give work");
    tab.browser.press(&["Enter"]);
    tab.until(begun);
    tab.go("/agents/writer?at=journal", &there("writer"));

    // Its page has its last acts, and all of them are in the journal.
    let writer = tab.door.folder().key(&address, "agents/writer", "work").1;
    for at in 1..=6 {
        let page = json!({"key": format!("shop/line-{at}"), "artifact": {"_artifact": {"title": format!("Line {at}"), "body": {"markdown": "Milk.\n"}}}});
        tab.post_as(&writer, "/v1/team/push", &json!({"artifacts": [page]}));
    }
    let all = "document.querySelector('#main').innerText";
    tab.go("/agents/writer?at=journal", &format!("{all}.includes('Line 6')"));
    for at in 1..=6 {
        tab.until(&format!("{all}.includes('Line {at}')"));
    }
    tab.go("/journal?by=agents%2Fwriter", &format!("{all}.includes('Line 6')"));
    for at in 1..=6 {
        tab.until(&format!("{all}.includes('Line {at}')"));
    }
    tab.ends_clean();
}

/// All of the handbook is the text of its page, and whatever is in it stays words.
#[test]
#[ignore = "it needs a browser"]
fn a_handbook_is_the_text_of_its_page() {
    let (mut tab, address) = a_team();
    // Whoever only reads sees the words that have a yes, and all of them are the text of its page.
    let guest = tab.door.folder().key(&address, "people/guest", "read").1;
    tab.door.sign_in_with(&guest);
    tab.go("/agents/writer?at=handbook", "document.querySelector('#main .handbook table')");
    let heard = tab.browser.heard();
    for wanted in ["region \"Handbook\"", "link \"the shop\"", "table \"\"", "columnheader \"Instead\""] {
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
    let words = tab.run(WORDS).as_str().unwrap().to_owned();
    assert!(words.contains("Writes short texts") && !words.contains("Writes everything"), "{words}");
    // When a better version waits, the words that the new yes would approve stand on the page, and it says that the
    // old one counts until then.
    write(&tab, "agents/writer", &json!(2), "# Role\n\nWrites everything.\n", SEAT);
    tab.go("/agents/writer?at=handbook", &format!("{WORDS}.includes('Writes everything')"));
    let words = tab.run(WORDS).as_str().unwrap().to_owned();
    assert!(words.contains("Until then the old one counts."), "{words}");
    assert!(!words.contains("Writes short texts"), "{words}");
    tab.ends_clean();
}

/// Scenario: agents-as-pages: A person changes the handbook
/// Scenario: agents-as-pages: A person looks for a skill
#[test]
#[ignore = "it needs a browser"]
fn a_person_writes_in_a_handbook_as_in_each_page() {
    let (mut tab, _) = a_team();
    tab.go("/agents/writer?at=handbook", "document.querySelector('#main .handbook [role=textbox]')");
    tab.run("{ const it = document.querySelector('#main .handbook [role=textbox]'); it.focus(); getSelection().selectAllChildren(it); getSelection().collapseToEnd(); }");
    tab.browser.write(" Milk comes first.");
    let line = |tab: &Tab| {
        let all = tab.post("/v1/team/agents", &json!({}));
        let all = all["agents"].as_array().unwrap().clone();
        all.into_iter().find(|one| one["agent"] == "agents/writer").unwrap()
    };
    // It is saved by itself, and waits.
    tab.until(&format!("{WORDS}.includes('waits for a yes')"));
    assert_eq!((&line(&tab)["approved"], &line(&tab)["waits"]), (&json!(2), &json!(3)));
    assert!(tab.run(WORDS).as_str().unwrap().contains("Milk comes first."));
    assert_eq!(
        tab.run("[...document.querySelectorAll('#main .its-space a')].at(-1).innerText.trim()"),
        "What I learned"
    );
    tab.ends_clean();
}

/// Scenario: web-pages: An agent is let go by mistake
/// Scenario: web-pages: An undo keeps good results
/// A trial, its end, letting go and taking back. All of it counts at once, and has "Take back". The keyboard is never lost.
#[test]
#[ignore = "it needs a browser"]
fn a_person_puts_an_agent_on_trial_and_lets_it_go() {
    let (mut tab, address) = a_team();
    let stands = |tab: &Tab| {
        let all = tab.post("/v1/team/agents", &json!({}));
        let all = all["agents"].as_array().unwrap().clone();
        all.into_iter().find(|one| one["agent"] == "agents/writer").unwrap()["stands"].clone()
    };
    tab.go("/agents/writer?at=settings", &there("writer"));
    from_the_menu(&mut tab, "Put it on trial");
    tab.until("document.querySelector('#try')?.innerText.includes('0 of 5 good')");
    assert_eq!(stands(&tab), json!({"trial": {"results": 5}}));
    tab.until("document.activeElement.id === 'scroll'");
    assert_eq!(tab.run("document.querySelector('#try details').open"), false);
    has(&tab.browser.heard(), "status \"\" live=\"polite\"");
    tab.until(&format!("{TOAST}?.startsWith('writer is on trial. Its next 5 results wait for a yes.')"));
    tab.run("document.querySelector('[aria-label=More]').click()");
    tab.until("document.querySelector('[role=menuitem]')");
    let menu = "[...document.querySelectorAll('[role=menuitem]')].map((it) => it.firstChild.nextSibling?.textContent ?? it.textContent).join('|')";
    assert!(!tab.run(menu).as_str().unwrap().contains("Put it on trial"), "it is on trial already");
    tab.browser.press(&["Escape"]);
    tab.until("!document.querySelector('[role=menuitem]')");

    // Enough of its results are read, so the page asks for the decision by itself.
    let one = json!({"agent": "agents/writer", "stands": {"trial": {"results": 1}}});
    tab.post("/v1/do/member.place", &one);
    let writer = tab.door.folder().key(&address, "agents/writer", "work").1;
    one_good_result(&tab, &writer);
    tab.go("/agents/writer", "document.querySelector('#try details')?.open");
    let heard = tab.browser.heard();
    for wanted in
        ["button \"Take it into the team\"", "button \"Read five more\"", "button \"Do not take it in\""]
    {
        has(&heard, wanted);
    }
    tab.run("document.querySelector('#scroll').focus()");
    tab.tab_to("Read five more");
    tab.browser.press(&["Enter"]);
    tab.until(&format!("{TOAST}?.startsWith('writer is on trial. Its next 5 results')"));
    assert_eq!(stands(&tab), json!({"trial": {"results": 5}}));
    // One was good, and it still counts after an undo.
    tab.run("document.querySelector('.toast button').focus()");
    tab.browser.press(&["Enter"]);
    tab.until(&format!("{TOAST}?.startsWith('writer is on trial. Its next 1 result')"));
    assert_eq!(tab.run("document.querySelector('.toast button')"), Value::Null);
    tab.go("/agents/writer", "document.querySelector('#try details')?.open");
    tab.until("document.querySelector('#try').innerText.includes('1 of 1 good')");
    assert_eq!(stands(&tab), json!({"trial": {"results": 1}}));
    // While it is open for more results, the trial panel waits in the settings.
    tab.run("document.querySelector('#scroll').focus()");
    tab.tab_to("Read five more");
    tab.browser.press(&["Enter"]);
    tab.until(&format!("{TOAST}?.startsWith('writer is on trial. Its next 5 results')"));
    assert_eq!(stands(&tab), json!({"trial": {"results": 5}}));
    tab.go("/agents/writer?at=settings", "document.querySelector('#try')");

    tab.run(
        "document.querySelector('#try details').open = true; document.querySelector('#try summary').focus()",
    );
    tab.tab_to("Take it into the team");
    tab.browser.press(&["Enter"]);
    tab.until("!document.querySelector('#try')");
    assert_eq!(stands(&tab), json!("team"));
    tab.until(&format!("{TOAST}?.startsWith('writer is in the team.')"));

    // Letting it go counts at once, and "Take back" takes it back. Until then it reads nothing here.
    let reads = |tab: &Tab| {
        let server = tab.door.server();
        server.as_ref().unwrap().post(&writer, "/v1/team/agents", &json!({}))
    };
    reads(&tab).is(200);
    from_the_menu(&mut tab, "Let it go");
    tab.until("location.pathname.endsWith('/people') && document.querySelector('.toast button')");
    assert_eq!(stands(&tab), json!("out"));
    reads(&tab).refused(403, "out");
    assert_eq!(tab.run("document.activeElement.id"), "scroll");
    tab.run("document.querySelector('.toast button').focus()");
    tab.browser.press(&["Enter"]);
    tab.until(&there("writer"));
    tab.until(&format!("{TOAST}?.startsWith('writer is in the team.')"));
    assert_eq!(stands(&tab), json!("team"));
    reads(&tab).is(200);

    from_the_menu(&mut tab, "Let it go");
    tab.until("location.pathname.endsWith('/people') && document.querySelector('.toast button')");
    tab.go("/agents/writer", &there("writer"));
    let words = tab.run(WORDS).as_str().unwrap().to_owned();
    assert!(!words.contains("Give work") && !words.contains("Start it"), "{words}");
    assert!(words.contains("Still holds") && words.contains("Take it back"), "{words}");
    // Whoever only opens the page did not decide just now.
    assert_eq!(tab.run("document.querySelector('.toast button')"), Value::Null);
    tab.run("[...document.querySelectorAll('#main button')].find((it) => it.textContent.trim() === 'Take it back').click()");
    tab.until(&format!("{WORDS}.includes('Give work')"));
    assert_eq!(stands(&tab), json!("team"));
    tab.ends_clean();
}

/// Scenario: web-pages: Someone else was faster
#[test]
#[ignore = "it needs a browser"]
fn undo_changes_nothing_that_someone_else_decided() {
    let (mut tab, _) = a_team();
    // The first decision has none before it, and the server says no all the same.
    for is_first in [true, false] {
        else_was_faster(&mut tab, is_first);
    }
    tab.ends_clean();
}

#[track_caller]
fn else_was_faster(tab: &mut Tab, is_first: bool) {
    let all = tab.post("/v1/team/agents", &json!({}));
    let writer =
        all["agents"].as_array().unwrap().iter().find(|one| one["agent"] == "agents/writer").unwrap();
    assert_eq!(writer.get("decided").is_none(), is_first);
    tab.go("/agents/writer", &there("writer"));
    from_the_menu(tab, "Let it go");
    tab.until("location.pathname.endsWith('/people') && document.querySelector('.toast button')");
    let trial = json!({"agent": "agents/writer", "stands": {"trial": {"results": 3}}});
    tab.post("/v1/do/member.place", &trial);
    tab.run("document.querySelector('.toast button').click()");
    tab.until(
        "document.body.innerText.includes('Someone decided about writer meanwhile. Nothing was undone.')",
    );
    let all = tab.post("/v1/team/agents", &json!({}));
    let writer =
        all["agents"].as_array().unwrap().iter().find(|one| one["agent"] == "agents/writer").unwrap();
    assert_eq!(writer["stands"], trial["stands"]);
    assert_eq!(tab.run("location.pathname.endsWith('/people')"), true);
}

/// Scenario: agents-as-pages: An agent in a window
/// Scenario: agents-as-pages: Read and not answered
#[test]
#[ignore = "it needs a browser"]
fn a_person_writes_to_an_agent_in_a_window() {
    let (mut tab, _) = a_team();
    let login = tab.post("/v1/do/login.agent", &json!({"as": "agents/writer"}));
    let writer = login["secret"].as_str().unwrap().to_owned();
    tab.go("/agents/writer?at=inbox", "document.querySelector('#main textarea')");
    assert_eq!(tab.run(&format!("{TABS}.length")), 6);
    tab.run("document.querySelector('#main textarea').focus()");
    tab.browser.write("Is the poster ready?");
    tab.run("[...document.querySelectorAll('#main button')].find((it) => it.textContent === 'Send').click()");
    tab.until(&format!("{WORDS}.includes('Not read yet')"));
    let hears = |tab: &Tab, became: &str, text: &str| {
        let newest = tab.get("/v1/messages?agent=agents/writer")["messages"][0].clone();
        let ask = json!({"message": newest["key"], "saw": newest["version"], "became": became, "text": text});
        tab.post_as(&writer, "/v1/do/message.hear", &ask);
    };
    hears(&tab, "given", "");
    tab.go("/agents/writer?at=inbox", &format!("/Read \\d\\d:\\d\\d/.test({WORDS})"));
    let words = tab.run(WORDS).as_str().unwrap().to_owned();
    assert!(!words.contains("Answered"), "it only read it: {words}");
    for never in ["Stop", "Turn it off"] {
        assert!(!words.contains(never), "nobody can stop a window from here: {words}");
    }
    hears(&tab, "done", "It is on your desk.");
    tab.go("/agents/writer?at=outbox", &format!("{WORDS}.includes('It is on your desk.')"));
}

/// Whoever only reads sees all of it and changes nothing. One that is quiet can be brought back.
#[test]
#[ignore = "it needs a browser"]
fn who_only_reads_and_an_agent_that_is_quiet() {
    let (mut tab, address) = a_team();
    tab.browser.call("Page.addScriptToEvaluateOnNewDocument", &json!({"source": QUIET}));
    tab.go("/agents/writer", &there("writer"));
    let back = "[...document.querySelectorAll('#main .deep-head button')].find((it) => it.textContent === 'Bring it back')";
    tab.until(back);
    let words = tab.run(WORDS).as_str().unwrap().to_owned();
    assert!(words.contains("Away") && !words.contains("works now"), "nobody has heard from it: {words}");
    has(&tab.browser.heard(), "button \"Bring it back\"");
    assert!(!words.contains("Start it") && !words.contains("Give work"), "one thing comes next: {words}");
    // What it began is still held, and the list of people and agents says when it was last heard.
    let listed = "document.querySelectorAll('#main .lst > li').length > 4";
    tab.go("/people", listed);
    let writer_row = line("writer");
    tab.until(&format!("Boolean({writer_row}) && {writer_row}.innerText.includes('Last heard')"));
    let row = tab.run(&format!("{writer_row}.innerText")).as_str().unwrap().to_owned();
    assert!(
        row.contains("Last heard")
            && row.contains("in the middle of")
            && row.contains("Text for the spring offer"),
        "{row}"
    );
    tab.go("/agents/writer", &there("writer"));
    tab.until(back);
    tab.run(&format!("{back}.click()"));
    tab.until("document.querySelector('.back .paste')");
    let back_text = tab.run("document.querySelector('.back').innerText").as_str().unwrap().to_owned();
    for wanted in
        ["start agent writer --back ", "Waits for it", "What it did not save here stays in the old window"]
    {
        assert!(back_text.contains(wanted), "{wanted} is not in {back_text}");
    }
    assert!(!back_text.contains("fk_"), "{back_text}");
    tab.run(
        "[...document.querySelectorAll('.back button')].find((it) => it.textContent === 'Not now').click()",
    );
    tab.until(&format!("!document.querySelector('.back') && {back}"));

    let guest = tab.door.folder().key(&address, "people/guest", "read").1;
    tab.door.sign_in_with(&guest);
    tab.go("/agents/builder", &there("builder"));
    let words = tab.run(WORDS).as_str().unwrap().to_owned();
    assert!(
        words.contains("Nobody has said yes to this agent yet") && !words.contains("Read it and decide"),
        "{words}"
    );
    assert_eq!(
        tab.run("document.querySelectorAll('#main .deep-head button, #main .deep-head a.button').length"),
        0,
        "a reader sees no button to start it"
    );
    tab.go("/agents/planner", &there("planner"));
    assert_eq!(
        tab.run("document.querySelectorAll('#main .deep-head button, #main .deep-head a.button').length"),
        0
    );
    let words = tab.run(WORDS).as_str().unwrap().to_owned();
    assert_eq!(tab.run("Boolean(document.querySelector('[aria-label=More]'))"), false);
    for hidden in ["Give work", "Start it", "Let it go", "Put it on trial"] {
        assert!(!words.contains(hidden), "{hidden} is in {words}");
    }
    tab.go("/agents/nobody", "document.querySelector('#main [role=alert]')");
    assert!(tab.run(WORDS).as_str().unwrap().contains("There is no agent with the name nobody."));
}

/// Scenario: agents-as-pages: A person makes a page there
/// Scenario: agents-as-pages: A person opens a page of an agent
#[test]
#[ignore = "it needs a browser"]
fn an_agent_has_pages_of_its_own() {
    let (mut tab, _) = a_team();
    tab.go("/agents/writer", "document.querySelector('.its-space button')");
    let press = "document.querySelector('.its-space button').dispatchEvent(new MouseEvent('click', {bubbles: true, altKey: true}))";
    tab.run(press);
    tab.until(
        "location.pathname.includes('/pages/agents/writer/') && document.activeElement?.id === 'title'",
    );
    tab.browser.write("What I learned");
    let row = "document.querySelector('#side [aria-current=page]')";
    tab.until(&format!("{row}?.textContent === 'What I learned'"));
    let way = "[...document.querySelectorAll('.crumbs a')].map((one) => one.textContent)";
    assert_eq!(tab.run(way), json!(["Members", "writer"]));
    tab.run("[...document.querySelectorAll('.crumbs a')].at(-1).click()");
    tab.until("location.pathname.endsWith('/agents/writer') && [...document.querySelectorAll('.its-space a')].some((it) => it.textContent.includes('What I learned'))");
}

/// A new agent begins as an empty page, and a new person gets a sign-in link. Who may do neither has no button for it.
/// Scenario: agents-as-pages: A person writes what it should do
#[test]
#[ignore = "it needs a browser"]
fn someone_new_comes_in() {
    let (mut tab, address) = a_team();
    let list = "document.querySelectorAll('#main .lst > li').length > 4";
    tab.go("/people", list);
    has(&tab.browser.heard(), "button \"Invite a person\"");
    tab.run("document.querySelector('#scroll').focus()");
    assert_eq!(tab.tab_to("New agent"), ["All", "Table", "Invite a person"], "and then the list");

    // An agent: a person says what for. Nothing works by this, and the yes is on its page.
    tab.browser.press(&["Enter"]);
    tab.until("location.pathname.endsWith('/people') && location.search.includes('new') && document.querySelector('.new-agent input')");
    tab.until("document.activeElement?.id === 'title' && document.title.startsWith('Add an agent')");
    tab.run("document.querySelector('.new-agent input').focus()");
    tab.browser.write("Shop Keeper");
    tab.run("document.querySelector('.new-agent textarea').focus()");
    tab.browser.write("Our orders");
    // A desktop app of this space is there, so its Start is the one click, with no questions.
    tab.get("/v1/desktop/next");
    let press = |tab: &mut Tab, name: &str| {
        let button = format!(
            "[...document.querySelectorAll('#main button')].find((it) => it.textContent === '{name}' && !it.disabled)"
        );
        tab.until(&button);
        tab.run(&format!("{button}.click()"));
    };
    press(&mut tab, "Add agent");
    tab.until(
        "location.pathname.endsWith('/agents/shop-keeper') && document.querySelector('#main .one-agent .handbook') && document.querySelector('#main').innerText.includes('Our orders')",
    );
    tab.until("[...document.querySelectorAll('#main .deep-head button')].some((it) => it.textContent === 'Start shop-keeper — you agree to this handbook')");
    let words = tab.run(WORDS).as_str().unwrap().to_owned();
    assert!(words.contains("With") && words.contains("Built-in"), "{words}");
    assert!(!words.contains("Read it and decide") && !words.contains("Bring it in"), "{words}");
    has(&tab.browser.heard(), "button \"Start shop-keeper — you agree to this handbook\"");
    let agents = tab.post("/v1/team/agents", &json!({}));
    let keeper = |one: &&Value| one["agent"] == "agents/shop-keeper";
    let keeper = agents["agents"].as_array().unwrap().iter().find(keeper).unwrap().clone();
    assert_eq!((&keeper["approved"], &keeper["program"]), (&Value::Null, &Value::Null));
    assert_eq!(
        (&keeper["seat"]["window"], &keeper["seat"]["runs"]),
        (&json!(false), &json!("plugins/dsh")),
        "Built-in is the one that works by itself"
    );

    tab.go("/people", list);
    let choose = |tab: &mut Tab| {
        tab.tab_to("Invite a person");
        tab.browser.press(&["Enter"]);
        tab.until("document.querySelector('[role=dialog] input') === document.activeElement");
    };
    let say = |tab: &mut Tab, words: &str| {
        tab.browser.call("Input.insertText", &json!({"text": words}));
        tab.browser.press(&["Enter"]);
    };

    // A person: a name, and a sign-in link that is shown once. They only see, until someone says more in the list.
    choose(&mut tab);
    say(&mut tab, "Ana");
    tab.until("document.querySelector('[role=dialog] [role=alert]')");
    tab.run("document.querySelector('[role=dialog] input').select()");
    say(&mut tab, "Zoë Long");
    tab.until("document.querySelector('[role=dialog] input')?.value.includes('/sign-in#fk_')");
    let link = tab.run("document.querySelector('[role=dialog] input').value").as_str().unwrap().to_owned();
    let key = link.split_once("/sign-in#").expect("the secret stands behind #").1.to_owned();
    let shown = tab.run("document.querySelector('[role=dialog]').innerText").as_str().unwrap().to_owned();
    assert!(
        shown.contains("sign-in link") && shown.contains("private") && !shown.contains("Copy the key"),
        "{shown}"
    );
    assert_eq!(
        tab.run("[...document.querySelectorAll('[role=dialog] button')].some((it) => it.textContent === 'Copy link')"),
        true
    );
    tab.browser.press(&["Escape"]);
    assert_eq!(tab.run("document.querySelector('[role=dialog]') !== null"), true, "nobody can see it again");
    tab.run("[...document.querySelectorAll('[role=dialog] button')].find((it) => it.textContent === 'Done').click()");
    tab.until("!document.querySelector('[role=dialog]') && [...document.querySelectorAll('#main .lst > li')].some((it) => it.textContent.includes('Zoe Long') && it.textContent.includes('sees'))");
    assert_eq!(tab.here(), "Invite a person");
    assert_eq!(tab.run(&format!("document.documentElement.outerHTML.includes('{key}')")), false);
    choose(&mut tab);
    let box_ = "document.querySelector('[role=dialog] input').value";
    assert_eq!(tab.run(box_), "", "the link of the one before is gone");
    tab.browser.press(&["Escape"]);
    tab.until("!document.querySelector('[role=dialog]')");
    // The secret of the link works, and it is not one to manage with.
    assert!(tab.post_as(&key, "/v1/team/agents", &json!({}))["agents"].is_array());

    let guest = tab.door.folder().key(&address, "people/guest", "read").1;
    tab.door.sign_in_with(&guest);
    tab.go("/people", list);
    let heard = tab.browser.heard();
    assert!(
        !heard.iter().any(|it| it.starts_with("button \"Invite") || it.starts_with("button \"New agent"))
    );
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
            tab.go(&format!("/agents/{name}?at=handbook"), "document.querySelector('#main .handbook')");
            tab.run("for (const it of document.querySelectorAll('#main details')) it.open = true;");
            tab.until("document.querySelector('#main .handbook')?.innerText.trim().length > 20");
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
        let ready = "document.querySelector('.come-in .button.main')";
        shot(&mut tab, &folder, "people-new", look, "/people", ready, "0");
        // The small form for a new agent, and the dialog that invites a person.
        shot(
            &mut tab,
            &folder,
            "people-new-agent",
            look,
            "/people?new",
            "document.querySelector('.new-agent')",
            "0",
        );
        let invite = "document.querySelector('.come-in button')";
        shot(&mut tab, &folder, "people-new-person", look, "/people", invite, &format!("{invite}.click()"));
        tab.browser.call("Input.insertText", &json!({"text": format!("Eva {look}")}));
        tab.browser.press(&["Enter"]);
        tab.until("document.querySelector('[role=dialog] input')?.value.includes('/sign-in#fk_')");
        let made_up = "document.querySelector('[role=dialog] input').value = 'fk_made_up_for_this_picture'";
        shot(&mut tab, &folder, "people-new-key", look, "", "", made_up);
    }
    taken(&mut tab, "agent-new", "builder", "true", "0");
    taken(
        &mut tab,
        "agent-start",
        "planner",
        "document.querySelector('#main .deep-head button.main')",
        "document.querySelector('#main .deep-head button.main').click()",
    );
    write(&tab, "agents/writer", &json!(3), "# Role\n\nWrites everything.\n", SEAT);
    taken(&mut tab, "agent-waits", "writer", "true", "0");
    place(&tab, json!({"trial": {"results": 1}}));
    let open = "document.querySelector('#try details').open = true";
    taken(&mut tab, "agent-trial", "writer?at=settings", "document.querySelector('#try')", open);
    one_good_result(&tab, &writer);
    taken(&mut tab, "agent-decide", "writer", "document.querySelector('#try details')?.open", "0");
    place(&tab, json!("out"));
    taken(&mut tab, "agent-out", "writer", "true", "0");
    place(&tab, json!("team"));
    tab.browser.call("Page.addScriptToEvaluateOnNewDocument", &json!({"source": QUIET}));
    taken(&mut tab, "agent-quiet", "writer", "true", "0");
}
