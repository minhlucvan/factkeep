//! The page that a plugin brings, with its agents, in a real browser. No runner is here: the test tells the server what
//! one would tell it, with the logins that a runner has.

use serde_json::{Value, json};

use super::frame::Tab;
use super::parts::{READ, has, sized};
use crate::team::keep;

const PAGE: &str = "/plugins/dsh/agents";
const WORDS: &str = "document.querySelector('#main').innerText";
const HARNESS: &str = "name = \"dsh\"\nversion = \"0.1.0\"\nprotocol = 1\n\n[harness]\nabout = \"Runs agents\"\nlock = \
                       \"package-lock.json\"\nrun = [\"dsh\"]\n\n[pages.agents]\ntitle = \"DeepAgent \
                       <script>window.ran=1</script>\"\nshows = \"agents\"\n";
/// Nobody can wait here until a computer counts as off.
const AWAY: &str = "const asks = window.fetch; window.fetch = async (to, how) => { const answer = await asks(to, how); \
     if (!String(to).includes('/v1/bundle/agents')) return answer; const said = await answer.json(); \
     for (const one of said.agents) if (one.agent === 'agents/courier') one.work.told_at = '2026-01-05T09:00:00Z'; \
     return new Response(JSON.stringify(said)); };";

#[track_caller]
fn put(tab: &Tab, key: &str, saw: &Value, files: &[(&str, &str)]) {
    let folder: Value = {
        let server = tab.door.server();
        let server = server.as_ref().unwrap();
        files.iter().map(|(path, text)| ((*path).to_owned(), keep(server, &tab.key, text))).collect()
    };
    let title = key.rsplit('/').next();
    let one = json!({"key": key, "saw": saw, "artifact": {"_artifact": {"title": title, "body": {"folder": folder}}}});
    tab.post("/v1/team/push", &json!({"artifacts": [one]}));
}

fn judge(tab: &Tab, key: &str, saw: u64, act: &str) {
    tab.post("/v1/team/review", &json!({"key": key, "saw": saw, "act": act, "text": "Read"}));
}

/// A space with the harness, and agents that it runs.
fn with_agents(agents: &[&str]) -> Tab {
    let (tab, _) = Tab::in_a_new_space("Corner shop");
    put(&tab, "plugins/dsh", &Value::Null, &[("plugin.toml", HARNESS), ("package-lock.json", "{}\n")]);
    judge(&tab, "plugins/dsh", 1, "approve");
    for agent in agents {
        let skill =
            "---\nname: count\ndescription: Counts what is on the shelf.\n---\n\n# Count\n\nCount twice.\n";
        let files = [
            ("AGENTS.md", "# Role\n\nLooks after the shelf.\n"),
            ("agent.toml", "runs = \"plugins/dsh\"\n"),
            ("skills/count/SKILL.md", skill),
        ];
        put(&tab, agent, &Value::Null, &files);
        judge(&tab, agent, 1, "approve");
    }
    tab
}

/// The login of an agent on a computer with this name.
fn login(tab: &Tab, agent: &str, computer: &str) -> String {
    let computer = tab.post("/v1/login/computer", &json!({"computer": computer}));
    let login = tab.post_as(computer["secret"].as_str().unwrap(), "/v1/login/agent", &json!({"as": agent}));
    login["secret"].as_str().unwrap().to_owned()
}

fn tells(tab: &Tab, login: &str, runs: bool, tokens: u64) {
    let uses = json!({"tokens": tokens, "tokens_per_day": 1_000_000, "minutes": 240, "starts_per_day": 50,
        "memory_mb": 2048, "disk_mb": 10_240, "hosts": []});
    tab.post_as(login, "/v1/do/work.tell", &json!({"runs": runs, "steps": [], "uses": uses}));
}

/// Scenario: bundle-pages: No agent yet
/// Scenario: bundle-pages: A title with a script
/// Scenario: bundle-pages: The bundle is approved
/// Scenario: bundle-pages: The bundle is taken back
#[test]
#[ignore = "it needs a browser"]
fn a_plugin_brings_its_page_and_takes_it_along() {
    let mut tab = with_agents(&[]);
    tab.go(PAGE, "document.querySelector('#main .paste')");
    let title = "DeepAgent <script>window.ran=1</script>";
    assert_eq!(tab.run("document.querySelector('h1').textContent"), title);
    assert_eq!(tab.run("window.ran === undefined"), true, "a title ran as a script");
    // Members leads there, and the list at the side has no line of its own for a plugin.
    let way = format!(
        "[...document.querySelectorAll('#main a')].filter((it) => it.pathname.endsWith('{PAGE}')).map((it) => it.textContent)"
    );
    let side = way.replace("#main", "#side");
    assert_eq!(tab.run(&side), json!([]));
    let words = tab.run(WORDS).as_str().unwrap().to_owned();
    assert!(words.contains("factkeep runner allow plugins/dsh"), "{words}");
    let there = format!("All computers of {title}");
    tab.go("/people", &format!("{way}.length === 1"));
    assert_eq!(tab.run(&way), json!([there]));
    // No other space has it.
    let (mut other, _) = Tab::in_a_new_space("Bakery");
    other.go(PAGE, &format!("{WORDS}.includes('No approved plugin brings this page.')"));
    other.go("/people", "document.querySelector('.coll li')");
    assert_eq!(other.run(&way), json!([]));

    judge(&tab, "plugins/dsh", 1, "refuse");
    tab.go(PAGE, &format!("{WORDS}.includes('No approved plugin brings this page.')"));
    tab.go("/people", &format!("document.querySelector('.coll li') && {way}.length === 0"));
    tab.ends_clean();
}

/// Scenario: bundle-pages: Three agents
/// Scenario: bundle-pages: Whose computer it is
/// Scenario: bundle-pages: An agent stopped by itself
/// Scenario: bundle-pages: Inbox and Outbox
/// Scenario: built-in-agents: No runner allows it
/// Scenario: agents-as-pages: A built-in agent that cannot run here
#[test]
#[ignore = "it needs a browser"]
fn an_agent_that_no_computer_runs_says_what_is_missing() {
    let mut tab = with_agents(&["agents/baker"]);
    let task =
        json!({"tasks": [{"name": "count", "title": "Count", "goal": "Count.", "for": "agents/baker"}]});
    tab.post("/v1/team/assign", &task);
    tab.go("/agents/baker", &format!("{WORDS}.includes('baker needs a Mac that is on')"));
    let words = tab.run(WORDS).as_str().unwrap().to_owned();
    assert!(words.contains("baker needs a Mac that is on"), "{words}");
    // No desktop app of this server is here to start a built-in agent, so the page says so plainly and offers Claude.
    assert!(words.contains("Cannot run here"), "{words}");
    assert!(words.contains("A built-in agent works by itself in the Factkeep app on a Mac."), "{words}");
    assert!(words.contains("open Claude Code instead"), "{words}");
    for old in ["Set up its Mac", "Let it work in a window of my own", "factkeep runner setup"] {
        assert!(!words.contains(old), "{old} is in {words}");
    }
    has(&tab.browser.heard(), "button \"Open Claude Code\"");
    assert_eq!(tab.run(READ)["wrong"], json!([]));
    // The press offers the window: the agent becomes a window agent and its prompt comes with no key.
    tab.tab_to("Open Claude Code");
    tab.browser.press(&["Enter"]);
    tab.until("document.querySelector('[role=dialog] .paste')");
    let prompt =
        tab.run("document.querySelector('[role=dialog] .paste').textContent").as_str().unwrap().to_owned();
    for wanted in
        ["factkeep login", "--as agents/baker", "factkeep start agent baker", "Read your handbook first"]
    {
        assert!(prompt.contains(wanted), "{wanted} is not in {prompt}");
    }
    assert!(!prompt.contains("fk_") && !prompt.contains("agents/writer"), "{prompt}");
    has(&tab.browser.heard(), "button \"Copy prompt\"");
    let shown = tab.get("/v1/agent/setup?agent=agents/baker");
    assert_eq!((&shown["builtin"], &shown["runs"]), (&json!(false), &json!(false)));
    let all = tab.post("/v1/team/agents", &json!({}));
    let baker = all["agents"].as_array().unwrap().iter().find(|one| one["agent"] == "agents/baker").unwrap();
    assert_eq!(&baker["program"], &json!("claude-code"));
    tab.browser.press(&["Escape"]);
    tab.ends_clean();
}

#[test]
#[ignore = "it needs a browser"]
fn each_agent_says_how_it_is() {
    let mut tab = with_agents(&["agents/baker", "agents/clerk", "agents/courier", "agents/scale"]);
    let logins = ["agents/baker", "agents/clerk", "agents/courier", "agents/scale"]
        .map(|one| login(&tab, one, "Office"));
    tells(&tab, &logins[0], true, 250_000);
    tells(&tab, &logins[1], false, 900);
    tells(&tab, &logins[2], false, 0);
    tells(&tab, &logins[3], false, 1_000_000);
    let why = "five sessions in a row brought nothing";
    let stop = json!({"agent": "agents/scale", "says": {"stop": {"why": why}}});
    let stop = tab.post_as(&logins[3], "/v1/do/message.write", &stop).clone();
    let hear = json!({"message": stop["key"], "saw": stop["version"], "became": "done"});
    tab.post_as(&logins[3], "/v1/do/message.hear", &hear);
    tab.browser.call("Page.addScriptToEvaluateOnNewDocument", &json!({"source": AWAY}));
    tab.go(PAGE, "document.querySelectorAll('#main tbody tr').length === 4");
    let rows =
        "[...document.querySelectorAll('#main tbody tr')].map((it) => it.innerText.replace(/\\s+/g, ' '))";
    let rows = tab.run(rows).to_string();
    for wanted in [
        "baker At work",
        "clerk Ready",
        "courier Its computer is off",
        "250 k of 1 M",
        "900 of 1 M",
        "Five sessions in a row brought nothing.",
        "Office",
    ] {
        assert!(rows.contains(wanted), "{wanted} is not in {rows}");
    }
    tab.go("/today", "document.querySelector('[aria-label=\"Stopped by itself\"]')");
    let words = tab.run(WORDS).as_str().unwrap().to_owned();
    for wanted in ["scale", "Five sessions in a row brought nothing.", "on “Office”", "Open scale"] {
        assert!(words.contains(wanted), "{wanted} is not in {words}");
    }

    // Without tokens it stops as well, and nobody has to say that it goes on.
    tells(&tab, &logins[1], false, 1_000_000);
    tab.go("/today", &format!("{WORDS}.includes('It used its tokens of today, and goes on tomorrow.')"));
    tells(&tab, &logins[1], false, 900);

    // A message that a person writes stands in Inbox and nowhere among the tasks.
    tab.go("/agents/clerk?at=inbox", "document.querySelector('#main textarea')");
    tab.run("document.querySelector('#main textarea').focus()");
    tab.browser.write("How many are left?");
    tab.run("[...document.querySelectorAll('#main button')].find((it) => it.textContent === 'Send').click()");
    tab.until(&format!(
        "{WORDS}.includes('How many are left?') && document.querySelector('#main textarea').value === ''"
    ));
    has(&tab.browser.heard(), "link \"Inbox 1");
    let told = tab.get("/v1/messages?agent=agents/clerk");
    let one = &told["messages"][0];
    assert_eq!(one["says"]["words"]["text"], "How many are left?");
    for (became, text) in [("given", ""), ("done", "Twelve.")] {
        let newest = tab.get("/v1/messages?agent=agents/clerk")["messages"][0].clone();
        let ask = json!({"message": newest["key"], "saw": newest["version"], "became": became, "text": text});
        tab.post_as(&logins[1], "/v1/do/message.hear", &ask);
    }
    tab.go("/agents/clerk?at=outbox", &format!("{WORDS}.includes('Twelve.')"));
    let words = tab.run(WORDS).as_str().unwrap().to_owned();
    assert!(words.contains("To you") && words.contains("How many are left?"), "{words}");
    tab.go("/tasks", "document.querySelector('h1')?.textContent === 'Tasks'");
    assert!(!tab.run(WORDS).as_str().unwrap().contains("How many are left?"));
    for (width, height) in [(1130, 900), (375, 812)] {
        sized(&mut tab.browser, width, height);
        for path in
            [PAGE, "/agents/baker", "/agents/baker?at=settings", "/agents/scale", "/agents/baker?at=handbook"]
        {
            tab.go(path, "document.querySelector('#main .of-agent') && !document.querySelector('#main [aria-busy=true]')");
            assert_eq!(tab.run(READ)["wrong"], json!([]), "{path}, {width} wide");
        }
    }
    tab.ends_clean();
}

/// Scenario: bundle-pages: What lies in the folder
/// Scenario: bundle-pages: A skill that waits
/// Scenario: bundle-pages: Knowledge from a person
#[test]
#[ignore = "it needs a browser"]
fn the_space_of_an_agent_is_its_folder() {
    let mut tab = with_agents(&["agents/baker", "agents/clerk"]);
    for (agent, title) in [("agents/baker", "Bake the rolls"), ("agents/clerk", "Count the till")] {
        let task = json!({"name": "one", "title": title, "goal": "Do it.", "for": agent});
        tab.post("/v1/team/assign", &json!({"tasks": [task]}));
    }
    let newer = [
        ("AGENTS.md", "# Role\n\nLooks after the shelf.\n"),
        ("agent.toml", "runs = \"plugins/dsh\"\n"),
        ("skills/count/SKILL.md", "---\nname: count\ndescription: Guesses.\n---\n\n# Count\n\nGuess.\n"),
    ];
    put(&tab, "agents/baker", &json!(1), &newer);
    // An address of before leads to the handbook, and the newest words stand there to be changed.
    tab.go(
        "/agents/baker?at=space",
        &format!(
            "{WORDS}.includes('Looks after the shelf.') && {WORDS}.includes('Until then the old one counts.')"
        ),
    );
    // Whoever only reads sees the words that count.
    tab.go("/agents/baker?at=skills&skill=count", &format!("{WORDS}.includes('Guess.')"));
    tab.go("/agents/baker?at=tasks", &format!("{WORDS}.includes('Bake the rolls')"));
    assert!(!tab.run(WORDS).as_str().unwrap().contains("Count the till"));

    tab.go("/agents/baker?at=knowledge", &format!("{WORDS}.includes('Nothing yet.')"));
    tab.run("[...document.querySelectorAll('#main button')].find((it) => it.textContent === 'New').click()");
    tab.until("document.activeElement.matches('#main textarea')");
    tab.browser.write("Flour is in kilos.");
    tab.run("[...document.querySelectorAll('#main button')].find((it) => it.textContent === 'Save').click()");
    tab.until("[...document.querySelectorAll('#main tbody th')].some((it) => it.textContent.includes('Flour is in kilos.'))");
    tab.go("/agents/clerk?at=knowledge", &format!("{WORDS}.includes('Nothing yet.')"));
    tab.ends_clean();
}
