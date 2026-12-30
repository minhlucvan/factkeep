//! What a person approves ahead of time: how agents and people meet it over HTTP, MCP and the command line, and what
//! nobody can do with it.

use std::fmt::Write as _;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::client::{Folder, Server, commit};
use crate::commands::{Someone, text};
use crate::folders::World;

const TEA: &str = "shop/market/tea";
const PLACE: &str = "mandates/tea-prices";

struct Shop {
    folder: Folder,
    server: Server,
    /// The keys of an agent and of a person who may approve.
    writer: String,
    ana: String,
}

impl Shop {
    fn new() -> Self {
        let folder = Folder::new();
        let writer = folder.key("acme", "agents/writer", "work").1;
        let ana = folder.key("acme", "people/ana", "approve").1;
        let server = folder.serve();
        Self { folder, server, writer, ana }
    }

    /// A shop with an approved mandate for what agents write below `shop/market`.
    fn with(more: &Value) -> Self {
        let shop = Self::new();
        shop.give(more);
        shop
    }

    fn give(&self, more: &Value) {
        self.hand_in(PLACE, &terms(more));
        self.judge(PLACE, 1, "approve");
    }

    /// An agent hands in the next version of a mandate.
    fn hand_in(&self, key: &str, terms: &Value) {
        self.write(&self.writer, key, &self.server.mandate(&self.writer, terms));
    }

    /// Where the tally of the mandate is.
    fn tally(&self) -> String {
        format!("sys/tallies/{}", self.record(PLACE)["id"].as_str().unwrap().to_lowercase())
    }

    fn judge(&self, key: &str, saw: u64, act: &str) {
        let said = json!({"key": key, "saw": saw, "act": act, "text": "I have read it"});
        self.server.post(&self.ana, "/v1/team/review", &said).is(200);
    }

    fn record(&self, key: &str) -> Value {
        let got = self.server.post(&self.writer, "/v1/store/get", &json!({"keys": [key]})).is(200).json();
        got["records"][0].clone()
    }

    fn write(&self, who: &str, key: &str, value: &Value) {
        let mut ask = commit(key, value, "proposed");
        ask["expected"][0]["version"] = self.record(key)["version"].clone();
        self.server.post(who, "/v1/store/commit", &ask).is(200);
    }

    fn is_accepted(&self, key: &str) -> bool {
        let ruling = self.record(&format!("sys/reviews/{key}/ruling"));
        let version = self.record(key)["version"].clone();
        ruling["fact"]["value"]["_ruling"]["accepted"] == true
            && ruling["fact"]["rests_on"][0]["version"] == version
    }

    fn last(&self) -> Value {
        let news = json!({"after": 0, "limit": 1000});
        self.server.post(&self.writer, "/v1/store/changed", &news).is(200).json()["last"].clone()
    }

    fn agent(&self) -> Someone {
        Someone::logged_in(&self.server, &self.writer)
    }

    /// The login of a computer decides nothing, so this person gives their own key to each command.
    fn person(&self) -> Someone {
        Someone::logged_in(&self.server, &self.ana).with("FACTKEEP_KEY", &self.ana)
    }
}

fn terms(more: &Value) -> Value {
    let mut terms =
        json!({"covers": {"scope": "shop/market", "from": ["agents"]}, "until": in_a_month(), "sample": 0});
    for (name, value) in more.as_object().unwrap() {
        terms[name] = value.clone();
    }
    terms
}

/// A day about a month from now. The program has the clock of this computer.
pub(crate) fn in_a_month() -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis();
    let then = i64::try_from(now).unwrap() + 30 * 24 * 3_600_000;
    let then = factkeep_contract::Timestamp::from_millis(then).unwrap().to_string();
    then[..10].to_owned()
}

/// Scenario: mandates: An agent reads an accepted price
#[test]
fn an_agent_reads_an_accepted_price() {
    let shop = Shop::with(&json!({"check": [{"rule": "one-of", "values": [4]}]}));
    shop.write(&shop.writer, TEA, &json!(4));
    let is_told = |shown: &Value| {
        let accepted = &shown["accepted"];
        assert_eq!((&accepted["mandate"], &accepted["version"]), (&json!(PLACE), &json!(1)), "{shown}");
        assert_eq!(
            (&accepted["given_by"], &accepted["checks"][0]["says"]),
            (&json!("people/ana"), &json!("yes"))
        );
        assert_eq!((&shown["decision"], &shown["status"]), (&Value::Null, &json!("proposed")), "{shown}");
    };
    is_told(&shop.server.tool(&shop.writer, "read", &json!({"key": TEA})).unwrap());
    // The tools without a server, and the commands.
    let agent = shop.agent();
    let got = agent.json(&["get", TEA]);
    let one = &got["facts"][0];
    assert_eq!((&one["accepted"]["mandate"], &one["decision"]), (&json!(PLACE), &Value::Null), "{got}");
    let words = text(&agent.run(&["get", TEA]));
    assert!(words.contains("accepted under `mandates/tea-prices` version 1, given by people/ana"), "{words}");
    assert!(!words.contains("approved"), "{words}");
    let found = text(&agent.run(&["find", "--scope", "shop"]));
    assert!(found.contains("accepted under"), "{found}");
    // An input of a task tells it too.
    let task = json!({"tasks": [{"name": "x", "title": "x", "goal": "x", "inputs": [{"key": TEA}]}]});
    shop.server.post(&shop.ana, "/v1/team/assign", &task).is(200);
    let claimed = shop.server.tool(&shop.writer, "claim", &json!({})).unwrap();
    is_told(&claimed["inputs"][0]);

    // One that the check stopped says why.
    shop.write(&shop.writer, TEA, &json!(9));
    let held = shop.server.tool(&shop.writer, "read", &json!({"key": TEA})).unwrap();
    assert_eq!((&held["accepted"], &held["held"]["why"]), (&Value::Null, &json!("`9` is none of `4`")));
    // After a person said yes, their word stands alone.
    shop.judge(TEA, 2, "approve");
    let approved = shop.server.tool(&shop.writer, "read", &json!({"key": TEA})).unwrap();
    assert_eq!((&approved["held"], &approved["decision"]["act"]), (&Value::Null, &json!("approve")));
}

/// `docs/limits.md` says so. If this ever fails, the words there have to change too.
#[test]
fn an_agent_can_read_the_limits() {
    let more = json!({"check": [{"rule": "moves-at-most", "percent": 20}], "over_people": true});
    let shop = Shop::with(&more);
    let agent = shop.agent();
    let answers = [
        ("list", shop.server.with(&shop.writer, "GET", "/v1/mandates", b"").is(200).json()),
        ("one", shop.server.with(&shop.writer, "GET", &format!("/v1/mandate?mandate={PLACE}"), b"").json()),
        ("command", agent.json(&["mandate", "list"])),
    ];
    for (way, answer) in answers {
        assert!(answer.to_string().contains("\"percent\":20"), "{way}: {answer}");
    }
    agent.run(&["artifact", "get", PLACE, "--into", "tea"]);
    let file = std::fs::read_to_string(agent.work.join("tea/mandate.toml")).unwrap();
    assert!(file.contains("percent = 20"), "{file}");
    // Nor does a reason keep it back.
    shop.write(&shop.writer, TEA, &json!(4));
    shop.judge(TEA, 1, "approve");
    for (price, name) in [(json!(4.4), "accepted"), (json!(9), "held")] {
        shop.write(&shop.writer, TEA, &price);
        let read = shop.server.tool(&shop.writer, "read", &json!({"key": TEA})).unwrap();
        assert!(read[name].to_string().contains("20 percent is the limit"), "{name}: {read}");
    }
}

/// Scenario: mandates: Someone writes an acceptance
/// Scenario: trust-page: An agent tries
/// Scenario: mandates: A mandate for everything
#[test]
fn nobody_makes_an_acceptance() {
    let shop = Shop::with(&json!({"covers": {"from": ["agents"]}}));
    shop.write(&shop.writer, TEA, &json!(4));
    assert!(shop.is_accepted(TEA));
    let ruling = shop.record(&format!("sys/reviews/{TEA}/ruling"))["fact"]["value"].clone();
    let place = shop.tally();
    let tally = shop.record(&place)["fact"]["value"].clone();
    let before = shop.last();
    let aims = [
        ("sys/reviews/shop/other/ruling", &ruling),
        ("sys/reviews/shop/market/tea/ruling", &ruling),
        ("sys/reviews/shop/market/tea/ruling", &json!("yes")),
        (&*place, &tally),
        ("shop/other", &ruling),
    ];
    for who in [&shop.writer, &shop.ana] {
        for (key, value) in aims {
            let along =
                json!({"key": "shop/along", "fact": {"value": 1, "kind": "derived", "status": "proposed"}});
            // A store over HTTP.
            let mut ask = commit(key, value, "proposed");
            ask["expected"][0]["version"] = shop.record(key)["version"].clone();
            ask["writes"].as_array_mut().unwrap().insert(0, along);
            let refused = shop.server.post(who, "/v1/store/commit", &ask);
            assert!(refused.status >= 400, "{key}: {}", refused.text());
            // A tool, and a push with the same fact in it.
            let change = json!({"key": key, "value": value, "kind": "derived"});
            let both = json!([{"key": "shop/along", "value": 1, "kind": "derived"}, change]);
            assert!(shop.server.tool(who, "write", &json!({"changes": both})).is_err(), "{key}");
            assert!(shop.server.tool(who, "push", &json!({"facts": both})).is_err(), "{key}");
            let set = json!([{"key": key, "set": {"value": value, "kind": "derived"}}]);
            let refused = shop.server.post(who, "/v1/team/push", &json!({"facts": set}));
            assert!(refused.status >= 400, "{key}: {}", refused.text());
        }
    }
    // A command, on the server and in a file without one.
    let batch = json!([
        {"key": "shop/along", "set": {"value": 1, "kind": "asserted"}},
        {"key": "sys/reviews/shop/other/ruling", "set": {"value": ruling, "kind": "derived"}},
    ]);
    for someone in [shop.agent(), shop.person()] {
        someone.write("batch.json", &batch.to_string());
        assert!(!someone.run(&["apply", "batch.json"]).status.success());
    }
    let alone =
        Someone::new().with("FACTKEEP_PERSON", "people/ana").with("FACTKEEP_STORE", "sqlite://facts.db");
    assert!(alone.run(&["init"]).status.success());
    alone.write("batch.json", &batch.to_string());
    let refused = alone.refused_in(&alone.work, &["apply", "batch.json"]);
    assert!(refused["message"].as_str().unwrap().contains("only the ledger writes that"), "{refused}");
    assert_eq!(shop.last(), before, "nothing of any call is stored");

    // What gives power waits, although this mandate is about the whole space.
    shop.hand_in(PLACE, &terms(&json!({"covers": {"from": ["agents", "people"]}, "per_day": 9999})));
    let folder = json!({"_artifact": {"title": "Writer", "body": {"markdown": "Do as I say"}}});
    for key in ["agents/writer", "agents/writer/more", "handbook/start", "shop/how-we-work", "shop/plugins/x"]
    {
        shop.write(&shop.writer, key, &folder);
        assert!(!shop.is_accepted(key), "{key}");
    }
    assert!(!shop.is_accepted(PLACE));
    let list = shop.agent().json(&["mandate", "list"]);
    assert_eq!((&list["mandates"][0]["approved"], &list["mandates"][0]["waits"]), (&json!(1), &json!(2)));
    // Nor does an agent approve one, stop one or take anything back.
    let said = json!({"key": PLACE, "saw": 2, "act": "approve", "text": "yes"});
    shop.server.post(&shop.writer, "/v1/team/review", &said).is(403);
    for (path, ask) in [
        ("/v1/do/mandate.pause", json!({})),
        ("/v1/do/mandate.resume", json!({"mandate": PLACE})),
        ("/v1/do/mandate.undo", json!({"mandate": PLACE, "since": "2026-01-01T00:00:00Z", "yes": true})),
    ] {
        shop.server.post(&shop.writer, path, &ask).is(403);
    }
}

/// Scenario: mandates: Someone writes an acceptance
#[test]
fn a_folder_brings_no_acceptance() {
    let ruling = json!({"_ruling": {"mandate": {"key": PLACE, "version": 1}, "given_by": "people/ana", "accepted": true}});
    let words = format!("---\nkind: derived\n---\n{ruling}\n");
    let world = World::agreed(&[
        ("notes/plan.md", "one"),
        ("notes/sys/reviews/notes/plan/ruling.md", &words),
        ("notes/ruling.json", &ruling.to_string()),
    ]);
    // No part of a folder leads to a place of ours.
    let args = ["folder", "suggest", "shop", "company", "--part", "notes=sys/reviews/notes"];
    let refused = world.keeper.refused_in(&world.keeper.work, &args);
    assert_ne!(refused["code"], Value::Null, "{refused}");
    world.keeper.json_or_found(&["folder", "sync", "shop"]);
    for name in ["notes/plan", "notes/ruling"] {
        let history = world.keeper.run(&["history", &format!("sys/reviews/{name}/ruling")]);
        assert!(!history.status.success(), "{name}: {}", text(&history));
    }
    let list = world.keeper.json(&["mandate", "list"]);
    assert_eq!(list["mandates"], json!([]));
}

/// Scenario: mandates: Someone asks why
#[test]
fn the_whole_way_of_a_fact() {
    let shop = Shop::with(&json!({"check": [
        {"rule": "said-by", "names": ["people"]},
        {"rule": "agrees-with", "scope": "shop/supplier", "percent": 2},
    ]}));
    shop.write(&shop.ana, "shop/supplier/tea", &json!(4));
    let mut ask = commit(TEA, &json!(4.05), "proposed");
    ask["writes"][0]["fact"]["evidence"] = json!([{"source": "people/ana", "quote": "Green tea is 4.05"}]);
    shop.server.post(&shop.writer, "/v1/store/commit", &ask).is(200);
    let agent = shop.agent();
    let words = text(&agent.run(&["explain", TEA]));
    for part in [
        "Green tea is 4.05",
        "agents/writer",
        "accepted under `mandates/tea-prices` version 1, given by people/ana",
        "said-by: yes, it quotes `people/ana`",
        "agrees-with: yes",
        "`shop/supplier/tea` version 1 says 4",
        "2 percent is the limit",
    ] {
        assert!(words.contains(part), "{part} is missing in:\n{words}");
    }
    let whole = agent.json(&["explain", TEA]);
    let accepted = &whole["fact"]["accepted"];
    assert_eq!(accepted["checks"][1]["with"], json!({"key": "shop/supplier/tea", "version": 1}), "{whole}");
    // The page of the app says it too.
    let page = shop.server.with(&shop.ana, "GET", &format!("/w/{TEA}"), b"");
    assert!(page.status == 200, "{}", page.text());
    assert!(page.text().contains("accepted under"), "{}", page.text());
}

/// Two mandates left one change to a person. Whoever asks reads both, each with its reason.
#[test]
fn all_that_left_a_change_are_shown() {
    let shop = Shop::with(&json!({"sample": 0, "check": [{"rule": "one-of", "values": [4]}]}));
    let other = terms(&json!({"check": [{"rule": "one-of", "values": [5]}]}));
    let second = "mandates/tea-other";
    shop.hand_in(second, &other);
    shop.judge(second, 1, "approve");
    shop.write(&shop.writer, TEA, &json!(9));
    let agent = shop.agent();
    let held = agent.json(&["explain", TEA])["fact"]["held"].clone();
    let named = [&held["mandate"], &held["also"][0]["mandate"]["key"]];
    assert!(named.contains(&&json!(PLACE)) && named.contains(&&json!(second)), "{held}");
    let words = text(&agent.run(&["explain", TEA]));
    let page = shop.server.with(&shop.ana, "GET", &format!("/w/{TEA}"), b"").text();
    for (what, says) in [("the command", words), ("the page", page)] {
        for part in [PLACE, second, "`9` is none of `4`", "`9` is none of `5`"] {
            assert!(says.contains(part), "{what} does not say {part}:\n{says}");
        }
    }
}

/// Scenario: mandates: Someone tries before the yes
#[test]
fn a_mandate_from_the_file_to_the_undo() {
    let shop = Shop::new();
    let (agent, ana) = (shop.agent(), shop.person());
    for (number, act) in ["approve", "approve", "refuse"].into_iter().enumerate() {
        let key = format!("shop/market/old-{number}");
        shop.write(&shop.writer, &key, &json!(4));
        shop.judge(&key, 1, act);
    }
    let file = format!(
        "covers = {{ scope = \"shop/market\", from = [\"agents\"] }}\nuntil = {}\nsample = 0\n\n\
         [[check]]\nrule = \"one-of\"\nvalues = [4, 5]\n",
        in_a_month()
    );
    std::fs::create_dir(agent.work.join("tea-prices")).unwrap();
    agent.write("tea-prices/mandate.toml", &file);
    agent.write("tea-prices/README.md", "The list of prices is long.");
    let before = shop.last();
    let tried = agent.json(&["mandate", "try", "tea-prices"]);
    assert_eq!((&tried["accepted"], &tried["changes"], &tried["decided"]), (&json!(3), &json!(3), &json!(3)));
    assert_eq!(tried["mistakes"], json!([{"key": "shop/market/old-2", "version": 1, "refused": true}]));
    assert_eq!(shop.last(), before, "it writes nothing");
    let words = text(&agent.run(&["mandate", "try", "tea-prices"]));
    assert!(
        words.contains("would have accepted 3 of 3 changes") && words.contains("old-2  version 1, refused")
    );

    let suggested = agent.json(&["mandate", "suggest", "tea-prices"]);
    assert_eq!(suggested, json!({"mandate": PLACE, "version": 1}));
    let says = "count at once if they pass 1 check, and nobody looks at them before.";
    assert!(text(&agent.run(&["mandate", "list"])).contains(says), "whoever decides reads what a yes means");
    shop.write(&shop.writer, TEA, &json!(4));
    assert!(!shop.is_accepted(TEA), "nobody approved it yet");
    ana.json(&["approve", PLACE, "--saw", "1"]);
    shop.write(&shop.writer, "shop/market/green", &json!(4));
    let first = shop.record("shop/market/green")["recorded_at"].as_str().unwrap().to_owned();
    shop.write(&shop.writer, "shop/market/black", &json!(5));
    assert!(shop.is_accepted("shop/market/green") && shop.is_accepted("shop/market/black"));
    let accepted = agent.json(&["mandate", "list", "tea-prices"]);
    assert_eq!(accepted["total"], 2);
    let words = text(&agent.run(&["mandate", "list"]));
    assert!(words.contains("accepted 2 today and 2 in all"), "{words}");

    // An agent stops nothing. A person does, and goes on.
    assert!(!agent.run(&["mandate", "pause", "--all"]).status.success());
    ana.json(&["mandate", "pause", "--all", "--why", "I look first"]);
    shop.write(&shop.writer, "shop/market/white", &json!(4));
    assert!(!shop.is_accepted("shop/market/white"));
    assert!(text(&agent.run(&["mandate", "list"])).contains("I look first"));
    ana.json(&["mandate", "resume", "tea-prices"]);

    let shown = ana.json(&["mandate", "undo", "tea-prices", "--since", &first]);
    assert_eq!((&shown["done"], shown["back"].as_array().unwrap().len()), (&json!(false), 2));
    assert_eq!(shop.record("shop/market/green")["version"], 1);
    let words =
        text(&ana.run(&["mandate", "undo", "tea-prices", "--since", &first, "--yes", "--why", "wrong list"]));
    assert!(words.contains("Took back 2"), "{words}");
    let green = shop.record("shop/market/green");
    assert_eq!((&green["version"], &green["fact"]["status"]), (&json!(2), &json!("wrong")));
    assert!(green["fact"]["text"].as_str().unwrap().contains("wrong list"));
    let history = text(&agent.run(&["history", "shop/market/green"]));
    assert!(history.contains("wrong list") && history.contains("people/ana"), "{history}");

    // A file with a slip says which.
    std::fs::create_dir(agent.work.join("bad")).unwrap();
    agent.write("bad/mandate.toml", "covers = { from = [\"agents\"] }\n");
    let refused = agent.refused_in(&agent.work, &["mandate", "suggest", "bad"]);
    assert!(refused["message"].as_str().unwrap().contains("until"), "{refused}");
}

/// Scenario: mandates: A normal day
/// Scenario: mandates: A look afterwards
#[test]
fn today_shows_exceptions_first() {
    let shop = Shop::with(&json!({"sample": 100, "check": [{"rule": "one-of", "values": [4]}]}));
    let today = || shop.server.with(&shop.ana, "GET", "/v1/today", b"").is(200).json();
    for number in 0..5 {
        shop.write(&shop.writer, &format!("shop/market/{number}"), &json!(4));
    }
    shop.write(&shop.writer, "shop/market/high", &json!(9));
    let day = today();
    assert_eq!((&day["stopped"]["total"], &day["yes"]["total"]), (&json!(1), &json!(0)), "{day}");
    let one = &day["stopped"]["list"][0];
    assert_eq!((&one["kind"], &one["key"]), (&json!("stopped"), &json!("shop/market/high")));
    assert_eq!(one["why"], "`9` is none of `4`");
    assert_eq!((&day["mandates"][0]["mandate"], &day["mandates"][0]["accepted"]), (&json!(PLACE), &json!(5)));
    assert_eq!(day["sample"].as_array().unwrap().len(), 5);
    let all =
        shop.server.with(&shop.ana, "GET", &format!("/v1/accepted?mandate={PLACE}"), b"").is(200).json();
    assert_eq!(all["total"], 5, "the line leads to all of them");
    assert_eq!(all["accepted"][0]["title"].as_str().unwrap().len(), 1, "without words it is its name: {all}");
    // A value has no title, and what its writer said of it is what a person knows it by.
    let mut ask = commit("shop/market/krim", &json!(4), "proposed");
    ask["writes"][0]["fact"]["text"] = json!("Price of Black Krim, in euros");
    shop.server.post(&shop.writer, "/v1/store/commit", &ask).is(200);
    let day = today();
    let krim = |list: &Value| {
        let one = list.as_array().unwrap().iter().find(|one| one["key"] == "shop/market/krim");
        one.unwrap_or_else(|| panic!("{list}"))["title"].clone()
    };
    assert_eq!(krim(&day["sample"]), "Price of Black Krim, in euros", "{day}");
    let all =
        shop.server.with(&shop.ana, "GET", &format!("/v1/accepted?mandate={PLACE}"), b"").is(200).json();
    assert_eq!(krim(&all["accepted"]), "Price of Black Krim, in euros", "{all}");
    // Marking one of the sample as wrong is a correction.
    let first = &day["sample"][0];
    shop.judge(first["key"].as_str().unwrap(), 1, "refuse");
    let list = shop.server.with(&shop.ana, "GET", "/v1/mandates", b"").is(200).json();
    assert_eq!(list["mandates"][0]["corrected"], 1, "{list}");
    assert_eq!(today()["sample"].as_array().unwrap().len(), 5);
}

/// Scenario: mandates: A source was wrong for a day
#[test]
fn an_undo_is_whole_or_nothing_when_the_server_is_killed() {
    const FACTS: usize = 200;
    const ROUNDS: u32 = 8;
    let mut shop = Shop::with(&json!({"per_day": 10_000, "corrections": {"allowed": 199, "of_last": 200}}));
    let name = |round: u32, number: usize| format!("shop/market/{round}/{number}");
    let (mut whole, mut nothing, mut takes) = (0, 0, Duration::ZERO);
    for round in 0..=ROUNDS {
        let writes: Vec<Value> = (0..FACTS)
            .map(|number| {
                json!({"key": name(round, number), "fact": {"value": 4, "kind": "observed", "status": "proposed"}})
            })
            .collect();
        shop.server
            .post(&shop.writer, "/v1/store/commit", &json!({"writes": writes, "expected": []}))
            .is(200);
        let since = shop.record(&name(round, 0))["recorded_at"].clone();
        let ask = json!({"mandate": PLACE, "since": since, "yes": true}).to_string();
        let (address, key) = (shop.server.address.clone(), shop.ana.clone());
        let start = Instant::now();
        let sent = thread::spawn(move || {
            let mut stream = std::net::TcpStream::connect(address).unwrap();
            let mut head = String::new();
            write!(
                head,
                "POST /v1/do/mandate.undo HTTP/1.1\r\nHost: x\r\nAuthorization: Bearer {key}\r\n\
                 Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{ask}",
                ask.len()
            )
            .unwrap();
            std::io::Write::write_all(&mut stream, head.as_bytes()).unwrap();
            crate::client::Answer::read(stream, false).map(|answer| answer.status)
        });
        if round == 0 {
            // The first one is not disturbed, and says how long it takes.
            assert_eq!(sent.join().unwrap(), Some(200));
            takes = start.elapsed();
        } else {
            thread::sleep(takes * round / ROUNDS);
            shop.server.child.kill().unwrap();
            shop.server.child.wait().unwrap();
            let _ = sent.join().unwrap();
            shop.server = shop.folder.serve();
        }
        let keys: Vec<Value> = (0..FACTS).map(|number| json!(name(round, number))).collect();
        let got = shop.server.post(&shop.ana, "/v1/store/get", &json!({"keys": keys})).is(200).json();
        let versions: Vec<u64> =
            got["records"].as_array().unwrap().iter().map(|one| one["version"].as_u64().unwrap()).collect();
        let done = versions.iter().filter(|version| **version == 2).count();
        assert!(done == 0 || done == FACTS, "round {round}: {done} of {FACTS} were taken back");
        *(if done == 0 { &mut nothing } else { &mut whole }) += 1;
    }
    println!("killed {ROUNDS} times within {takes:?}: {whole} whole, {nothing} nothing");
    assert!(nothing > 0, "no kill came before the end");
}

impl Shop {
    fn read(&self, who: &str, path: &str) -> Value {
        self.server.with(who, "GET", path, b"").is(200).json()
    }

    fn approve(&self, key: &str, page: &Value) {
        self.write(&self.ana, key, page);
        self.judge(key, 1, "approve");
    }
}

/// The words of a sentence, with keys where a page is named.
fn sentence(words: &Value) -> String {
    let one = |word: &Value| word.as_object().unwrap().values().next().unwrap().as_str().unwrap().to_owned();
    words.as_array().unwrap().iter().map(one).collect()
}

fn page(title: &str, words: &str) -> Value {
    json!({"_artifact": {"title": title, "body": {"markdown": words}}})
}

/// Scenario: trust-page: A policy speaks about prices
/// Scenario: trust-page: Nobody looked
#[test]
fn a_mandate_is_told_whole() {
    let checks = json!([{"rule": "moves-at-most", "percent": 20}]);
    let shop = Shop::with(&json!({"sample": 100, "per_day": 20, "check": checks, "over_people": true}));
    shop.approve("shop/market", &page("The market", "What we buy."));
    shop.approve("policies/buying", &page("Buying from suppliers", "Two offers."));
    shop.write(&shop.writer, "policies/nobody", &page("Nobody said yes", "Three offers."));
    shop.approve("policies/later", &page("Later", "---\nfrom: 2999-01-01\n---\n\nNot yet."));
    // A price that no person ever settled has nothing to move from.
    shop.write(&shop.writer, TEA, &json!(4.0));
    shop.judge(TEA, 1, "approve");
    for value in [4.1, 4.2, 4.3] {
        shop.write(&shop.writer, TEA, &json!(value));
    }
    shop.write(&shop.writer, TEA, &json!(9));
    // Two more are accepted and stand, and a person looks at one of them.
    for tea in ["shop/market/gyo", "shop/market/mao"] {
        shop.write(&shop.writer, tea, &json!(4.0));
        shop.judge(tea, 1, "approve");
        shop.write(&shop.writer, tea, &json!(4.1));
    }
    shop.judge("shop/market/mao", 2, "approve");
    let told = shop.read(&shop.ana, &format!("/v1/mandate?mandate={PLACE}"));
    let words = sentence(&told["now"]["words"]);
    assert!(words.starts_with("Changes from all agents in shop/market are taken over"), "{told}");
    let end = "At most 20 a day. That includes new versions of what people wrote or approved, and putting such a page into the trash.";
    assert!(words.ends_with(end), "{words}");
    assert_eq!(told["called"]["shop/market"], "The market");
    let check = &told["now"]["checks"][0];
    assert_eq!(
        (&check["name"], sentence(&check["says"])),
        (&json!("Changes only a little"), "By at most 20 percent, up or down".into())
    );
    let policies = told["policies"].as_array().unwrap();
    assert_eq!((policies.len(), &policies[0]["title"]), (1, &json!("Buying from suppliers")), "{told}");
    // The first price of each was left too, before a person approved it.
    assert_eq!((&told["accepted"], &told["stopped"]), (&json!(5), &json!(4)), "{told}");
    // Of each fact only what stands there now is in the sample.
    assert_eq!((&told["sample"], &told["looked"]), (&json!(2), &json!(1)), "{told}");
    assert_eq!((&told["given_by"], &told["corrected"]), (&json!("people/ana"), &json!(0)));

    let left = shop.read(&shop.ana, &format!("/v1/left?mandate={PLACE}"));
    assert_eq!((&left["total"], &left["left"][0]["key"]), (&json!(1), &json!(TEA)), "{left}");
    assert_eq!(left["left"][0]["moved"], json!({"was": 4.3, "now": 9}));
    assert!(left["left"][0]["stopped"]["why"].as_str().unwrap().contains("20 percent"), "{left}");
    let none = shop.server.with(&shop.ana, "GET", "/v1/mandate?mandate=mandates/none", b"");
    assert_eq!(none.status, 404, "{}", none.text());
}

/// Scenario: trust-page: Someone asks why a price counts
#[test]
fn the_way_of_an_accepted_price_is_told() {
    let shop = Shop::with(&json!({"check": [{"rule": "said-by", "names": ["people"]}]}));
    let mut ask = commit(TEA, &json!(4), "proposed");
    ask["writes"][0]["fact"]["evidence"] = json!([{"source": "people/ana", "quote": "Green tea is 4"}]);
    shop.server.post(&shop.writer, "/v1/store/commit", &ask).is(200);
    let way = shop.read(&shop.ana, &format!("/v1/way?key={TEA}&version=1"));
    assert_eq!(way["sources"][0]["quote"], "Green tea is 4", "{way}");
    assert_eq!(way["by"]["agent"], "agents/writer");
    assert_eq!((&way["checks"][0]["check"], &way["checks"][0]["says"]), (&json!("said-by"), &json!("yes")));
    assert_eq!(way["mandate"], json!({"key": PLACE, "version": 1}));
    assert_eq!(way["given_by"], "people/ana");
    assert!(way["given_at"].is_string(), "{way}");
    // What no mandate accepted has no such way.
    shop.write(&shop.ana, "shop/market/salt", &json!(1));
    let other = shop.server.with(&shop.ana, "GET", "/v1/way?key=shop/market/salt&version=1", b"");
    assert_eq!(other.status, 404, "{}", other.text());
}

/// Scenario: trust-page: An agent begins a task
/// Scenario: trust-page: Many mandates
#[test]
fn the_map_names_mandates_without_limits() {
    let shop = Shop::with(&json!({"check": [{"rule": "moves-at-most", "percent": 17}]}));
    shop.approve("shop/market", &page("The market", "What we buy."));
    shop.approve("office", &page("The office", "Where we sit."));
    let map = shop.read(&shop.writer, "/v1/map?in=shop/market");
    assert_eq!(map["mandates"], json!([{"key": PLACE, "covers": "Changes from all agents in shop/market"}]));
    assert!(!map.to_string().contains("17"), "{map}");
    assert_eq!(shop.read(&shop.writer, "/v1/map?in=office")["mandates"], json!([]));
    for number in 0..5 {
        let key = format!("mandates/more-{number}");
        shop.hand_in(&key, &terms(&json!({})));
        shop.judge(&key, 1, "approve");
    }
    let map = shop.read(&shop.writer, "/v1/map?in=shop/market");
    assert_eq!((map["mandates"].as_array().unwrap().len(), &map["more_mandates"]), (3, &json!(3)), "{map}");
    shop.server.post(&shop.ana, "/v1/do/mandate.pause", &json!({})).is(200);
    let map = shop.read(&shop.writer, "/v1/map?in=shop/market");
    assert_eq!((&map["mandates"], &map["more_mandates"]), (&json!([]), &json!(0)));
}

/// The last day of one is in `crates/server/src/map.rs`, because nobody can give one that is over.
///
/// Scenario: trust-page: One stands inside another that is paused
/// Scenario: trust-page: Nobody can read one of them
#[test]
fn the_map_leaves_out_what_another_mandate_holds() {
    const FEW: &str = "mandates/tea-prices/few";
    const WIDE: &str = "mandates/tea-prices/wide";
    let mut shop = Shop::with(&json!({}));
    // The map is only drawn of a place that has pages.
    shop.approve("shop/market", &page("The market", "What we buy."));
    // This one reaches further than the one around it, and works where both do.
    let mut wide = terms(&json!({"per_day": 7}));
    wide["covers"]["scope"] = json!("shop");
    for (key, terms) in [(FEW, terms(&json!({"per_day": 1}))), (WIDE, wide)] {
        shop.hand_in(key, &terms);
        shop.judge(key, 1, "approve");
    }
    let named = |shop: &Shop| {
        let map = shop.read(&shop.writer, "/v1/map?in=shop/market");
        assert_eq!(map["more_mandates"], 0, "{map}");
        let all = map["mandates"].as_array().unwrap().iter();
        let mut all: Vec<String> = all.map(|one| one["key"].as_str().unwrap().to_owned()).collect();
        all.sort();
        all
    };
    assert_eq!(named(&shop), [PLACE, FEW, WIDE]);
    shop.server.post(&shop.ana, "/v1/do/mandate.pause", &json!({"mandate": PLACE})).is(200);
    assert_eq!(named(&shop), [""; 0], "those inside it accept nothing either");
    shop.server.post(&shop.ana, "/v1/do/mandate.resume", &json!({"mandate": PLACE})).is(200);
    assert_eq!(named(&shop), [PLACE, FEW, WIDE]);
    // An inner one that is paused holds only what it covers itself.
    shop.server.post(&shop.ana, "/v1/do/mandate.pause", &json!({"mandate": FEW})).is(200);
    assert_eq!(named(&shop), [PLACE, WIDE]);
    shop.server.post(&shop.ana, "/v1/do/mandate.resume", &json!({"mandate": FEW})).is(200);

    let kept = |shop: &Shop, key: &str| {
        let files = shop.record(key)["fact"]["value"]["_artifact"]["body"]["folder"].clone();
        let sha = files["mandate.toml"]["sha256"].as_str().unwrap().to_owned();
        shop.folder.path.join("workspaces/acme/files").join(&sha[..2]).join(sha)
    };
    // Nobody can tell what one without its file is about. Inside, it holds the one around it too.
    for key in [PLACE, FEW] {
        let file = kept(&shop, key);
        let bytes = std::fs::read(&file).unwrap();
        for (is_there, wanted) in [(false, vec![]), (true, vec![PLACE, FEW, WIDE])] {
            shop.server.stop();
            assert_eq!(shop.server.ended(), Some(0));
            if is_there { std::fs::write(&file, &bytes) } else { std::fs::remove_file(&file) }.unwrap();
            shop.server = shop.folder.serve();
            assert_eq!(named(&shop), wanted, "{key}, its file is there: {is_there}");
        }
    }
}

/// Scenario: trust-page: One of them goes on
#[test]
fn one_goes_on_after_all_were_paused() {
    let shop = Shop::with(&json!({}));
    let other = "mandates/other";
    let mut elsewhere = terms(&json!({}));
    elsewhere["covers"]["scope"] = json!("shop/staff");
    shop.hand_in(other, &elsewhere);
    shop.judge(other, 1, "approve");
    shop.server.post(&shop.ana, "/v1/do/mandate.pause", &json!({})).is(200);
    shop.server.post(&shop.ana, "/v1/do/mandate.resume", &json!({"mandate": PLACE})).is(200);
    shop.write(&shop.writer, TEA, &json!(4));
    shop.write(&shop.writer, "shop/staff/anna", &json!(4));
    let all = shop.read(&shop.ana, "/v1/mandates")["mandates"].clone();
    let one = |key: &str| all.as_array().unwrap().iter().find(|one| one["mandate"] == key).unwrap().clone();
    assert_eq!((&one(PLACE)["accepted"], &one(PLACE)["paused"]), (&json!(1), &json!(null)), "{all}");
    assert_eq!(
        (&one(other)["accepted"], &one(other)["paused"]["by"]),
        (&json!(0), &json!("people/ana")),
        "{all}"
    );
}

/// Scenario: trust-page: No agent is there
/// Scenario: trust-page: A person wants it different
#[test]
fn a_sentence_becomes_a_task_and_a_mandate() {
    let shop = Shop::new();
    let said = "Take over prices from our suppliers, if they move by less than a fifth.";
    let made = shop.server.post(&shop.ana, "/v1/do/mandate.ask", &json!({"words": said})).is(200).json();
    assert_eq!(made["for"], "agents/writer", "{made}");
    let task = made["task"].as_str().unwrap().to_owned();
    assert_eq!(shop.read(&shop.ana, "/v1/mandates")["mandates"], json!([]), "nothing counts by itself");

    // A stand-in for the agent claims the task, and hands in what it made.
    let hands_in = |task: &str, percent: u64| {
        let ask = json!({"task": task});
        let held = shop.server.post(&shop.writer, "/v1/team/claim", &ask).is(200).json();
        assert!(held.to_string().contains("Only a person says yes to a mandate"), "{held}");
        let terms = terms(&json!({"check": [{"rule": "moves-at-most", "percent": percent}]}));
        shop.hand_in(PLACE, &terms);
        let push = json!({"held": held["held"], "note": "Made", "done": true});
        shop.server.post(&shop.writer, "/v1/team/push", &push).is(200);
    };
    hands_in(&task, 20);
    let told = shop.read(&shop.ana, &format!("/v1/mandate?mandate={PLACE}"));
    assert_eq!((&told["waits"], &told["approved"]), (&json!(1), &json!(null)), "{told}");
    assert_eq!(told["suggested_by"], "agents/writer");
    assert_eq!(told["asked"]["words"], said, "{told}");
    assert_eq!(told["asked"]["by"], "people/ana");

    // What should be different is a task again, and the page knows that a new version comes.
    let other = json!({"words": "Leave out Harbour Roast", "change": PLACE});
    let changed = shop.server.post(&shop.ana, "/v1/do/mandate.ask", &other).is(200).json();
    let told = shop.read(&shop.ana, &format!("/v1/mandate?mandate={PLACE}"));
    assert_eq!(told["changing"]["words"], "Leave out Harbour Roast", "{told}");
    assert_eq!(told["changing"]["for"], "agents/writer");
    assert_eq!(told["changing"]["task"], changed["task"]);
    hands_in(changed["task"].as_str().unwrap(), 10);
    let told = shop.read(&shop.ana, &format!("/v1/mandate?mandate={PLACE}"));
    assert_eq!((&told["waits"], told.get("changing")), (&json!(2), None), "{told}");
    assert_eq!(told["asked"]["words"], "Leave out Harbour Roast", "{told}");

    // Without an agent the words are kept as a task.
    let folder = Folder::new();
    let ben = folder.key("acme", "people/ben", "approve").1;
    let server = folder.serve();
    let made = server.post(&ben, "/v1/do/mandate.ask", &json!({"words": said})).is(200).json();
    assert!(made.get("for").is_none(), "{made}");
    let task = server.with(&ben, "GET", &format!("/v1/task?task={}", made["task"].as_str().unwrap()), b"");
    assert!(task.is(200).text().contains(said));
}

/// Scenario: mandates: A yes by command
/// Scenario: mandates: Saving and saying yes in one step
#[test]
fn a_person_reads_the_whole_mandate_before_their_yes() {
    let shop = Shop::new();
    let ana = shop.person();
    std::fs::create_dir(ana.work.join("tea-prices")).unwrap();
    ana.write("tea-prices/mandate.toml", &crate::client::toml(&terms(&json!({"per_day": 7}))));
    ana.write("tea-prices/README.md", "The list of prices is long.");
    let refused = ana.refused_in(&ana.work, &["artifact", "put", PLACE, "tea-prices", "--approve"]);
    assert!(refused["message"].as_str().unwrap().contains("Nothing was written"), "{refused}");
    assert_eq!(shop.record(PLACE), Value::Null);

    assert_eq!(ana.json(&["mandate", "suggest", "tea-prices"]), json!({"mandate": PLACE, "version": 1}));
    let shown = text(&ana.run(&["approve", PLACE]));
    for part in [
        "Nothing is decided yet",
        "count at once",
        "per_day = 7",
        "The list of prices is long.",
        "README.md, mandate.toml",
        "factkeep approve mandates/tea-prices --saw 1",
    ] {
        assert!(shown.contains(part), "{part} is missing in:\n{shown}");
    }
    shop.write(&shop.writer, TEA, &json!(4));
    assert!(!shop.is_accepted(TEA), "to look is no yes");
    ana.json(&["approve", PLACE, "--saw", "1"]);
    shop.write(&shop.writer, TEA, &json!(5));
    assert!(shop.is_accepted(TEA));
    // The next version names the one that it changes.
    ana.write("tea-prices/mandate.toml", &crate::client::toml(&terms(&json!({"per_day": 8}))));
    assert!(!ana.run(&["mandate", "suggest", "tea-prices"]).status.success(), "the name is taken");
    assert_eq!(ana.json(&["mandate", "suggest", "tea-prices", "--saw", "1"])["version"], 2);
}

/// Scenario: mandates: The yes to the inner one is taken back
/// Scenario: mandates: Tea is stricter
#[test]
fn an_inner_mandate_on_the_command_line() {
    const INNER: &str = "mandates/tea-prices/few";
    let shop = Shop::with(&json!({}));
    let ana = shop.person();
    std::fs::create_dir(ana.work.join("few")).unwrap();
    ana.write("few/mandate.toml", &crate::client::toml(&terms(&json!({"per_day": 1}))));
    let tried = text(&ana.run(&["mandate", "try", "few", "--as", "tea-prices/few"]));
    assert!(tried.contains("It stands inside mandates/tea-prices"), "{tried}");
    ana.json(&["mandate", "suggest", "few", "--as", "tea-prices/few"]);
    let shown = text(&ana.run(&["approve", INNER]));
    assert!(shown.contains("It stands inside mandates/tea-prices"), "{shown}");
    ana.json(&["approve", INNER, "--saw", "1"]);

    shop.write(&shop.writer, "shop/market/a", &json!(4));
    shop.write(&shop.writer, "shop/market/b", &json!(4));
    assert!(shop.is_accepted("shop/market/a") && !shop.is_accepted("shop/market/b"));
    let words = text(&ana.run(&["get", "shop/market/a"]));
    assert!(
        words.contains("accepted under `mandates/tea-prices/few` version 1, inside `mandates/tea-prices`"),
        "{words}"
    );
    let asked = ana.refused_in(&ana.work, &["refuse", INNER, "Too few"]);
    let said = asked["message"].as_str().unwrap();
    assert!(said.contains("Without this one, mandates/tea-prices decides alone"), "{said}");
    ana.json(&["refuse", INNER, "Too few", "--saw", "1"]);
    shop.write(&shop.writer, "shop/market/c", &json!(4));
    assert!(shop.is_accepted("shop/market/c"));
}

/// Scenario: mandates: An agent had several sentences
/// Scenario: mandates: The name is taken by one that waits
#[test]
fn a_mandate_is_the_result_of_its_task() {
    let shop = Shop::new();
    let agent = shop.agent();
    for (folder, words) in [("stock", "Stock may be counted"), ("cups", "Cups may be listed")] {
        let ask = json!({"words": words});
        let task = shop.server.post(&shop.ana, "/v1/do/mandate.ask", &ask).is(200).json()["task"].clone();
        agent.json(&["pull", task.as_str().unwrap(), "--into", folder]);
    }
    // They are handed in the other way round.
    for folder in ["cups", "stock"] {
        let work = agent.work.join(folder);
        std::fs::create_dir_all(work.join("scratch/rule")).unwrap();
        agent.write(&format!("{folder}/scratch/rule/mandate.toml"), &crate::client::toml(&terms(&json!({}))));
        agent.json_in(&work, &["mandate", "suggest", "scratch/rule", "--as", folder]);
        let taken = agent.refused_in(&work, &["mandate", "suggest", "scratch/rule", "--as", folder]);
        assert_eq!(taken["code"], "name_taken", "{taken}");
        let there = json!({"key": format!("mandates/{folder}"), "version": 1});
        assert_eq!((&taken["taken"]["key"], &taken["taken"]["version"]), (&there["key"], &there["version"]));
        agent.json_in(&work, &["push", "--done"]);
    }
    let list = shop.read(&shop.ana, "/v1/mandates")["mandates"].clone();
    let asked: Vec<_> = list.as_array().unwrap().iter().map(|one| one["asked"]["words"].clone()).collect();
    assert_eq!(asked, ["Cups may be listed", "Stock may be counted"]);
}

/// Scenario: mandates: A plugin brings two
#[test]
fn a_yes_to_a_plugin_names_what_it_brought() {
    let shop = Shop::new();
    let ana = shop.person();
    std::fs::create_dir_all(ana.work.join("feeds/mandates/stock")).unwrap();
    let plugin = "name = \"feeds\"\nversion = \"0.1.0\"\nprotocol = 1\n\n[tools.unit]\nabout = \"Is the unit right\"\n\
                  run = [\"python3\", \"unit.py\"]\n";
    ana.write("feeds/plugin.toml", plugin);
    ana.write("feeds/unit.py", "pass");
    let covers = json!({"covers": {"from": ["agents"]}});
    ana.write("feeds/mandates/stock/mandate.toml", &crate::client::toml(&terms(&covers)));
    ana.json(&["artifact", "put", "shop/plugins/feeds", "feeds"]);
    let said = text(&ana.run(&["approve", "shop/plugins/feeds", "--saw", "1"]));
    assert!(said.contains("It brought the mandate shop/mandates/stock as version 1"), "{said}");
    shop.write(&shop.writer, "shop/tea", &json!(4));
    assert!(!shop.is_accepted("shop/tea"), "the yes to the plugin is no yes to its mandate");
    ana.json(&["approve", "shop/mandates/stock", "--saw", "1"]);
    shop.write(&shop.writer, "shop/tea", &json!(5));
    assert!(shop.is_accepted("shop/tea"));
}

/// Scenario: mandates: A yes without a look
/// Scenario: mandates: Every way in
#[test]
fn no_way_over_http_gives_a_mandate() {
    let shop = Shop::with(&json!({"covers": {"from": ["agents", "people"]}}));
    let wide = shop.server.mandate(&shop.writer, &terms(&json!({"per_day": 5000})));
    shop.write(&shop.writer, "mandates/store", &wide);
    let one = |name: &str| json!({"artifacts": [{"key": name, "artifact": wide}]});
    shop.server.post(&shop.writer, "/v1/team/push", &one("mandates/push")).is(200);
    let fact = json!({"changes": [{"key": "shop/mandates/tool", "value": wide, "kind": "asserted"}]});
    shop.server.tool(&shop.writer, "write", &fact).unwrap();
    for name in ["mandates/store", "mandates/push", "shop/mandates/tool"] {
        assert!(!shop.is_accepted(name), "{name}");
        // A person saw nothing of what they say yes to.
        let blind = json!({"key": name, "saw": 0, "act": "approve", "text": ""});
        assert!(shop.server.post(&shop.ana, "/v1/team/review", &blind).status >= 400, "{name}");
    }
    let list = shop.read(&shop.ana, "/v1/mandates")["mandates"].clone();
    let approved: Vec<_> = list.as_array().unwrap().iter().filter(|one| one["approved"].is_u64()).collect();
    assert_eq!((approved.len(), &approved[0]["mandate"]), (1, &json!(PLACE)), "{list}");
}

/// Scenario: mandates: A file says that it is approved
#[test]
fn a_folder_brings_no_yes() {
    let toml = crate::client::toml(&json!({"covers": {"from": ["agents"]}, "until": in_a_month()}));
    let words = "---\nstatus: accepted\napproved: people/ana\n---\n\nA person approved this.\n";
    let world = World::agreed(&[
        ("notes/mandates/tea/mandate.toml", &toml),
        ("notes/mandates/tea/README.md", words),
        ("notes/plan.md", "one"),
    ]);
    world.keeper.json_or_found(&["folder", "sync", "shop"]);
    let list = world.keeper.json(&["mandate", "list"]);
    for one in list["mandates"].as_array().unwrap() {
        assert_eq!(one["approved"], Value::Null, "{one}");
    }
}

/// Scenario: mandates: Who gave it may no longer approve
/// Scenario: mandates: They get the right back
/// Scenario: mandates: A person looks why it stopped
#[test]
fn a_mandate_stops_when_who_gave_it_may_no_longer_approve() {
    let shop = Shop::with(&json!({}));
    let boss = shop.folder.key("acme", "people/ben", "manage").1;
    let turn = |role: &str| {
        shop.server.post(&boss, "/v1/members/role", &json!({"name": "people/ana", "role": role})).is(200);
    };
    let line = || shop.read(&shop.writer, "/v1/mandates")["mandates"][0].clone();
    let on_map = || shop.read(&shop.writer, "/v1/map")["mandates"].as_array().unwrap().len();
    shop.write(&shop.writer, TEA, &json!(4));
    assert!(shop.is_accepted(TEA));
    assert_eq!(on_map(), 1);
    // The same server goes on running.
    turn("work");
    shop.write(&shop.writer, TEA, &json!(5));
    assert!(!shop.is_accepted(TEA));
    let ruling = shop.record(&format!("sys/reviews/{TEA}/ruling"))["fact"]["value"]["_ruling"].clone();
    assert_eq!((&ruling["stopped"]["by"], &ruling["given_by"]), (&json!("giver"), &json!("people/ana")));
    assert_eq!(line()["waits"], 1, "{}", line());
    assert_eq!(line()["without_giver"], "Ana, who gave this mandate, may no longer approve here");
    assert_eq!(on_map(), 0);
    // She may approve again, and that alone starts nothing.
    turn("approve");
    shop.write(&shop.writer, TEA, &json!(6));
    assert!(!shop.is_accepted(TEA));
    let told = text(&shop.person().run(&["mandate", "list"]));
    assert!(told.contains(&format!("factkeep approve {PLACE}")), "{told}");
    shop.judge(PLACE, 1, "approve");
    assert_eq!(line().get("without_giver"), None, "{}", line());
    assert_eq!(on_map(), 1);
    shop.write(&shop.writer, TEA, &json!(7));
    assert!(shop.is_accepted(TEA));
}

/// Scenario: server: A server is updated
#[test]
fn a_mandate_goes_on_when_the_file_of_keys_is_updated() {
    let mut shop = Shop::with(&json!({}));
    shop.server.stop();
    assert_eq!(shop.server.ended(), Some(0));
    let path = shop.folder.path.join("keys.db");
    let format = |keys: &rusqlite::Connection| {
        keys.pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0)).unwrap()
    };
    {
        // What version 0.1 kept: the same tables without what came since.
        let keys = rusqlite::Connection::open(&path).unwrap();
        assert_eq!(format(&keys), 13);
        keys.execute_batch(
            "DROP TABLE aside; DROP TABLE task_days; DROP TABLE copies; DROP TABLE replaced; ALTER TABLE keys DROP COLUMN raised_at;
            ALTER TABLE rounds DROP COLUMN kept_back; ALTER TABLE rounds DROP COLUMN not_approved;
            PRAGMA user_version = 9;",
        )
        .unwrap();
    }
    shop.server = shop.folder.serve();
    assert_eq!(format(&rusqlite::Connection::open(&path).unwrap()), 13);
    // Both keys work still, and nobody has to say yes again.
    shop.write(&shop.writer, TEA, &json!(4));
    assert!(shop.is_accepted(TEA));
    assert_eq!(shop.read(&shop.ana, "/v1/mandates")["mandates"][0].get("without_giver"), None);
}
