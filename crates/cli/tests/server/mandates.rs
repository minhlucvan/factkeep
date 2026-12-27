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
const PLACE: &str = "sys/mandates/tea-prices";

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
        self.server.write(&self.writer, PLACE, &terms(more), "proposed").is(200);
        self.judge(PLACE, 1, "approve");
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
    json!({"_mandate": terms})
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
    assert!(
        words.contains("accepted under `sys/mandates/tea-prices` version 1, given by people/ana"),
        "{words}"
    );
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
        ("get", agent.json(&["get", PLACE])),
        ("find", agent.json(&["find", "--scope", "sys/mandates"])),
        ("list", shop.server.with(&shop.writer, "GET", "/v1/mandates", b"").is(200).json()),
        ("store", shop.record(PLACE)),
        ("read", shop.server.tool(&shop.writer, "read", &json!({"key": PLACE})).unwrap()),
    ];
    for (way, answer) in answers {
        assert!(answer.to_string().contains("\"percent\":20"), "{way}: {answer}");
    }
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
/// Scenario: mandates: A mandate for everything
#[test]
fn nobody_makes_an_acceptance() {
    let shop = Shop::with(&json!({"covers": {"from": ["agents"]}}));
    shop.write(&shop.writer, TEA, &json!(4));
    assert!(shop.is_accepted(TEA));
    let ruling = shop.record(&format!("sys/reviews/{TEA}/ruling"))["fact"]["value"].clone();
    let tally = shop.record("sys/tallies/tea-prices")["fact"]["value"].clone();
    let before = shop.last();
    let aims = [
        ("sys/reviews/shop/other/ruling", &ruling),
        ("sys/reviews/shop/market/tea/ruling", &ruling),
        ("sys/reviews/shop/market/tea/ruling", &json!("yes")),
        ("sys/tallies/tea-prices", &tally),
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
    shop.write(
        &shop.writer,
        PLACE,
        &terms(&json!({"covers": {"from": ["agents", "people"]}, "per_day": 9999})),
    );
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
        "accepted under `sys/mandates/tea-prices` version 1, given by people/ana",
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
    let other = json!({"_mandate": {
        "covers": {"scope": "shop/market", "from": ["agents"]},
        "until": in_a_month(), "sample": 0, "check": [{"rule": "one-of", "values": [5]}],
    }});
    let second = "sys/mandates/tea-other";
    shop.write(&shop.writer, second, &other);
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
        "name = \"tea-prices\"\ncovers = {{ scope = \"shop/market\", from = [\"agents\"] }}\nuntil = {}\nsample = 0\n\n\
         [[check]]\nrule = \"one-of\"\nvalues = [4, 5]\n",
        in_a_month()
    );
    agent.write("tea.toml", &file);
    let before = shop.last();
    let tried = agent.json(&["mandate", "try", "tea.toml"]);
    assert_eq!((&tried["accepted"], &tried["changes"], &tried["decided"]), (&json!(3), &json!(3), &json!(3)));
    assert_eq!(tried["mistakes"], json!([{"key": "shop/market/old-2", "version": 1, "refused": true}]));
    assert_eq!(shop.last(), before, "it writes nothing");
    let words = text(&agent.run(&["mandate", "try", "tea.toml"]));
    assert!(
        words.contains("would have accepted 3 of 3 changes") && words.contains("old-2  version 1, refused")
    );

    let suggested = agent.json(&["mandate", "suggest", "tea.toml"]);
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
    agent.write("bad.toml", "name = \"x\"\ncovers = { from = [\"agents\"] }\n");
    let refused = agent.refused_in(&agent.work, &["mandate", "suggest", "bad.toml"]);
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
    // Marking one of the sample as wrong is a correction.
    let first = &day["sample"][0];
    shop.judge(first["key"].as_str().unwrap(), 1, "refuse");
    let list = shop.server.with(&shop.ana, "GET", "/v1/mandates", b"").is(200).json();
    assert_eq!(list["mandates"][0]["corrected"], 1, "{list}");
    assert_eq!(today()["sample"].as_array().unwrap().len(), 4);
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
