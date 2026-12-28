//! Other words that an agent tries beside a page: over the described way, over MCP and on the command line. What the rule
//! itself is, `crates/team/tests/suggesting.rs` says on each store.

use std::fs;

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Answer, Folder, Server};
use crate::commands::{Team, both, text};
use crate::keys::origin;
use crate::people::sign_in;
use crate::reads::look;

const PAGE: &str = "skills/offer";
const TEXT: &str = "Read the list.\nWrite one text.\nSend it to Ana.\n";
const OLD: &str = "Write one text.";
const NEW: &str = "Write two texts.";

struct World {
    folder: Folder,
    server: Server,
    ana: String,
    ben: String,
    /// It belongs to Ana, who logged it in.
    writer: String,
    /// Its key was made by hand, so nobody looks after it.
    sorter: String,
    reader: String,
}

impl World {
    /// An approved page that everybody works by.
    fn new() -> Self {
        let folder = Folder::new();
        let key = |name: &str, role: &str| folder.key("acme", name, role).1;
        let (ana, ben) = (key("people/ana", "approve"), key("people/ben", "approve"));
        let (sorter, reader) = (key("agents/sorter", "work"), key("people/guest", "read"));
        let server = folder.serve();
        let computer = server.post(&ana, "/v1/login/computer", &json!({})).is(200).json();
        let computer = computer["secret"].as_str().unwrap();
        let writer = server.post(computer, "/v1/login/agent", &json!({"as": "agents/writer"})).is(200).json();
        let writer = writer["secret"].as_str().unwrap().to_owned();
        let world = Self { folder, server, ana, ben, writer, sorter, reader };
        world.page(&world.ana, PAGE, TEXT);
        world.judge(PAGE, "approve");
        world
    }

    #[track_caller]
    fn done(&self, key: &str, action: &str, ask: &Value) -> Value {
        act(&self.server, key, action, ask).is(200).json()
    }

    fn page(&self, key: &str, name: &str, words: &str) {
        self.done(key, "page.save", &json!({"key": name, "title": "Offer", "text": words}));
    }

    fn judge(&self, name: &str, what: &str) {
        let ask = json!({"key": name, "saw": 1, "act": what, "text": "Too long."});
        self.done(&self.ana, "page.decide", &ask);
    }

    fn begin(&self, key: &str) -> String {
        self.done(key, "suggestion.begin", &ask(NEW))["key"].as_str().unwrap().to_owned()
    }

    /// Makes three results, which Ana judges: two are good, and the last one goes back.
    fn with_three(&self) -> String {
        let on = self.begin(&self.writer);
        for number in 1..=3 {
            let name = format!("offers/{number}");
            self.page(&self.writer, &name, &format!("Text {number}"));
            self.done(&self.writer, "suggestion.tried", &named(&on, &name));
            self.judge(&name, if number == 3 { "refuse" } else { "approve" });
        }
        on
    }

    #[track_caller]
    fn one(&self, key: &str, on: &str) -> Value {
        look(&self.server, key, &format!("suggestion?key={on}")).is(200).json()
    }

    /// What a person says who has read all that is there now.
    fn says(&self, on: &str, what: &str) -> Value {
        let now = self.one(&self.ana, on);
        let mut says = json!({
            "suggestion": on, "saw": now["version"], "act": what, "page_saw": now["page"]["version"],
            "shown": now["shown"], "text": "Two are too much to read.",
        });
        if what == "take_back" {
            says["back"] = now["said"]["wrote"]["before"].clone();
        }
        says
    }

    /// Decides as the app does.
    fn browser(&self, key: &str, ask: &Value) -> Answer {
        let cookie = sign_in(&self.server, key);
        let origin = origin(&self.server.address);
        let headers = [("Cookie", cookie.as_str()), origin[0], ("Content-Type", "application/json")];
        self.server.ask("POST", "/v1/do/suggestion.decide", &headers, ask.to_string().as_bytes())
    }

    fn stands(&self, name: &str) -> (Value, String) {
        let page = look(&self.server, &self.ana, &format!("page?key={name}")).is(200).json();
        (page["version"].clone(), page["text"]["markdown"].as_str().unwrap().to_owned())
    }

    fn last(&self) -> Value {
        let ask = json!({"after": 0, "limit": 1});
        self.server.post(&self.ana, "/v1/store/changed", &ask).is(200).json()["last"].clone()
    }

    /// Whether a suggestion waits for this person.
    fn waits(&self, key: &str) -> bool {
        let day = look(&self.server, key, "today").is(200).json();
        day["yes"]["list"].as_array().unwrap().iter().any(|one| one["kind"] == "suggestion")
    }

    /// Claims a new task for whoever holds this key.
    fn claim(&self, key: &str, name: &str) -> Value {
        let task = json!({"name": name, "title": "An offer", "goal": "Write an offer"});
        self.done(&self.ana, "task.assign", &json!({"tasks": [task]}));
        self.server.tool(key, "claim", &json!({})).unwrap()
    }
}

fn ask(new: &str) -> Value {
    json!({"page": PAGE, "saw": 1, "edits": [{"old": OLD, "new": new}], "why": "Ana often asks for a second one."})
}

fn named(on: &str, name: &str) -> Value {
    json!({"suggestion": on, "result": {"key": name, "version": 1}})
}

/// Scenario: suggestions: A person says yes
/// Scenario: suggestions: A browser does not say what it showed
/// Scenario: suggestions: A judgement changed meanwhile
#[test]
fn an_agent_tries_and_a_person_says_yes() {
    let all = World::new();
    let on = all.begin(&all.writer);
    let one = all.one(&all.ana, &on);
    assert_eq!(
        (&one["by"], &one["state"], &one["wants"]),
        (&json!("agents/writer"), &json!("open"), &json!(3))
    );
    assert_eq!(one["edits"], json!([{"old": OLD, "new": NEW, "stands": true}]));
    assert_eq!((&one["decides"], &one["can"]), (&json!("people/ana"), &json!(["no"])));
    assert_eq!(all.stands(PAGE), (json!(1), TEXT.to_owned()));
    all.browser(&all.ana, &all.says(&on, "yes")).refused(400, "invalid");
    assert!(!all.waits(&all.ana));

    let withdrawn = json!({"suggestion": on});
    all.done(&all.writer, "suggestion.withdraw", &withdrawn);
    let on = all.with_three();
    assert!(all.waits(&all.ana));
    assert!(!all.waits(&all.ben), "it waits only for the one who decides");
    let yes = all.says(&on, "yes");
    let before = all.last();
    let mut silent = yes.clone();
    silent.as_object_mut().unwrap().remove("shown");
    all.browser(&all.ana, &silent).refused(400, "invalid");
    assert_eq!(all.last(), before);

    // Someone sends a result back between the look and the yes.
    let no = json!({"key": "offers/1", "saw": 1, "act": "refuse", "text": "The price is wrong."});
    all.done(&all.ben, "page.decide", &no);
    let before = all.last();
    all.browser(&all.ana, &yes).refused(409, "conflict");
    assert_eq!(all.last(), before);

    let done = all.browser(&all.ana, &all.says(&on, "yes")).is(200).json();
    assert_eq!((&done["key"], &done["page"]), (&json!(on), &json!({"key": PAGE, "version": 2})), "{done}");
    assert_eq!(done["commit"], all.last());
    assert!(done["problem"].is_null(), "{done}");
    assert_eq!(all.stands(PAGE), (json!(2), TEXT.replace(OLD, NEW)));
    assert!(!all.waits(&all.ana));

    // And the yes can be taken back, if the person says which version comes back.
    let mut back = all.says(&on, "take_back");
    back["back"].take();
    all.browser(&all.ana, &back).refused(400, "invalid");
    let done = all.browser(&all.ana, &all.says(&on, "take_back")).is(200).json();
    assert_eq!(done["page"], json!({"key": PAGE, "version": 3}));
    assert_eq!(all.stands(PAGE), (json!(3), TEXT.to_owned()));
}

/// Scenario: suggestions: The words changed meanwhile
#[test]
fn words_that_are_gone_are_a_conflict() {
    let all = World::new();
    let on = all.with_three();
    let ask = json!({"key": PAGE, "saw": 1, "text": "Read the list.\n"});
    all.done(&all.ana, "page.save", &ask);
    let approve = json!({"key": PAGE, "saw": 2, "act": "approve"});
    all.done(&all.ana, "page.decide", &approve);
    let one = all.one(&all.ana, &on);
    assert_eq!((&one["edits"][0]["stands"], &one["can"]), (&json!(false), &json!(["longer", "no"])), "{one}");
    act(&all.server, &all.ana, "suggestion.decide", &all.says(&on, "yes")).refused(409, "words_gone");
}

/// Scenario: suggestions: The person who looks after the agent may not approve
/// Scenario: suggestions: Someone else may approve, but does not look after the agent
#[test]
fn whoever_logged_the_agent_in_decides() {
    let all = World::new();
    let boss = all.folder.key("acme", "people/eva", "manage").1;
    let on = all.begin(&all.writer);
    let no = all.says(&on, "no");
    let refused = act(&all.server, &all.ben, "suggestion.decide", &no);
    refused.refused(403, "forbidden");
    assert!(refused.text().contains("people/ana"), "{}", refused.text());
    assert_eq!(all.one(&all.ben, &on)["can"], Value::Null);
    // Nobody looks after an agent whose key was made by hand, so anyone who may approve decides.
    let other = all.begin(&all.sorter);
    assert_eq!(all.one(&all.ben, &other)["decides"], Value::Null);
    all.done(&all.ben, "suggestion.decide", &all.says(&other, "no"));

    // The person who logged it in may only work now.
    let less = json!({"name": "people/ana", "role": "work"});
    all.server.post(&boss, "/v1/members/role", &less).is(200);
    act(&all.server, &all.ana, "suggestion.decide", &no).refused(403, "forbidden");
    all.done(&all.ben, "suggestion.decide", &no);
}

/// Scenario: suggestions: The words are in the handbook of an agent
/// Scenario: suggestions: The file says what an agent may do
#[test]
fn a_yes_writes_the_file_of_a_handbook() {
    let all = World::new();
    let person = crate::commands::Someone::logged_in(&all.server, &all.ana).with("FACTKEEP_KEY", &all.ana);
    fs::create_dir(person.work.join("writer")).unwrap();
    person.write("writer/AGENTS.md", TEXT);
    person.write("writer/agent.toml", "[tools]\nEmail = \"asks\"\n");
    person.json(&["artifact", "put", "agents/writer", "writer"]);
    person.json(&["approve", "agents/writer", "--saw", "1"]);

    let with = |path: &str, old: &str, new: &str| json!({"page": "agents/writer", "saw": 1, "path": path, "edits": [{"old": old, "new": new}], "why": "Why not"});
    let before = all.last();
    let rights = with("agent.toml", "asks", "alone");
    act(&all.server, &all.writer, "suggestion.begin", &rights).refused(400, "invalid");
    assert_eq!(all.last(), before);
    let on = all.done(&all.writer, "suggestion.begin", &with("AGENTS.md", OLD, NEW))["key"].clone();
    let on = on.as_str().unwrap();
    let first = all.claim(&all.writer, "first");
    assert!(first["your_instructions"].as_str().unwrap().contains(OLD), "{first}");
    assert!(!first["your_instructions"].as_str().unwrap().contains(NEW), "{first}");
    for number in 1..=3 {
        let name = format!("offers/{number}");
        all.page(&all.writer, &name, &format!("Text {number}"));
        all.done(&all.writer, "suggestion.tried", &named(on, &name));
        all.judge(&name, "approve");
    }
    all.browser(&all.ana, &all.says(on, "yes")).is(200);
    person.json(&["agent", "pull", "writer", "--into", "now"]);
    let read = |name: &str| fs::read_to_string(person.work.join("now").join(name)).unwrap();
    assert_eq!(read("AGENTS.md"), TEXT.replace(OLD, NEW));
    assert_eq!(read("agent.toml"), "[tools]\nEmail = \"asks\"\n");
}

/// Scenario: suggestions: Two agents try something on one page
/// Scenario: one-interface: The word belongs to another question
#[test]
fn they_are_listed_part_by_part() {
    let all = World::new();
    let (one, two) = (all.begin(&all.writer), all.begin(&all.sorter));
    let list = |ask: &str| look(&all.server, &all.reader, &format!("suggestions?{ask}"));
    let keys = |said: &Value| -> Vec<Value> {
        said["suggestions"].as_array().unwrap().iter().map(|one| one["key"].clone()).collect()
    };
    let whole = list(&format!("page={PAGE}&state=open")).is(200).json();
    assert_eq!((keys(&whole), &whole["complete"]), (vec![json!(two), json!(one)], &json!(true)), "{whole}");
    let first = list("limit=1").is(200).json();
    assert_eq!((keys(&first), &first["total"]), (vec![json!(two)], &json!(2)));
    assert_eq!(first["complete"], false);
    let next = first["next"].as_str().unwrap();
    let rest = list(&format!("limit=1&cursor={next}")).is(200).json();
    assert_eq!(
        (keys(&rest), &rest["complete"], &rest["next"]),
        (vec![json!(one)], &json!(true), &Value::Null)
    );
    list(&format!("by=agents/writer&cursor={next}")).refused(400, "wrong_cursor");
    // The last one of a part leaves the list before the next part is asked for.
    let open = list("state=open&limit=1").is(200).json();
    all.done(&all.sorter, "suggestion.withdraw", &json!({"suggestion": two}));
    let gone = list(&format!("state=open&limit=1&cursor={}", open["next"].as_str().unwrap()));
    gone.refused(400, "wrong_cursor");
    assert_eq!(keys(&list("by=agents/writer").is(200).json()), [json!(one)]);
    assert_eq!(keys(&list("state=no").is(200).json()), [json!(null); 0]);
    list("limit=0").refused(400, "invalid");
    list("page=notes/none").refused(404, "not_found");
    list("page=Notes%20None").refused(400, "invalid");
}

/// Scenario: suggestions: The agent takes its next task
/// Scenario: suggestions: The agent hands in a result
#[test]
fn an_agent_does_it_all_with_its_tools() {
    let all = World::new();
    let claimed = all.claim(&all.writer, "first");
    assert!(claimed["trying"].is_null(), "{claimed}");
    // What cannot be read stops the push before anything is written.
    let push = |held: &Value, more: &Value| {
        let mut push = json!({"held": held, "note": "One offer"});
        push.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        all.server.tool(&all.writer, "push", &push)
    };
    let held = &claimed["held"];
    let before = all.last();
    let refused = push(held, &json!({"suggest": {"page": PAGE, "words": "x"}})).unwrap_err();
    assert_eq!(refused["code"], "invalid", "{refused}");
    let refused = push(held, &json!({"tried": "sys/suggestions/none/agents/writer/1"})).unwrap_err();
    assert!(refused["message"].as_str().unwrap().contains("documents"), "{refused}");
    assert_eq!(all.last(), before);

    // A wrong word in it does not lose the work.
    let document =
        |name: &str| json!([{"key": name, "title": "Offer", "markdown": format!("Text for {name}")}]);
    let mut wrong = ask(NEW);
    wrong["edits"][0]["old"] = json!("Nobody wrote this.");
    let done = push(held, &json!({"documents": document("offers/a"), "suggest": wrong})).unwrap();
    assert!(done["written"][0]["key"].is_string(), "{done}");
    let why = done["suggested"]["refused"].as_str().unwrap();
    assert!(
        why.contains("your push is written, and only `suggest` is not")
            && why.contains("the old words are not there"),
        "{why}"
    );
    let done = push(&done["held"], &json!({"suggest": ask(NEW), "done": true})).unwrap();
    let on = done["suggested"]["suggestion"].as_str().unwrap().to_owned();

    // The next task brings the words back, apart from the handbook. Another agent gets nothing of it.
    let other = all.claim(&all.sorter, "second");
    assert!(other["trying"].is_null(), "{other}");
    let claimed = all.claim(&all.writer, "third");
    let trying = &claimed["trying"];
    assert!(trying["note"].as_str().unwrap().contains("No person approved them"), "{trying}");
    let own = &trying["suggestions"][0];
    assert_eq!((&own["suggestion"], &own["page"], &own["has"]), (&json!(on), &json!(PAGE), &json!(0)));
    assert_eq!(own["edits"], json!([{"old": OLD, "new": NEW}]));

    // A document is a result, and a fact or a tip beside it is none.
    let fact = json!([{"key": "offers/price", "value": 20, "kind": "asserted"}]);
    let tip = json!([{"key": "offers/tips/short", "title": "Short", "when": "Always", "do": "Be short", "why": "Ana said so", "ends_if": "Never"}]);
    let more =
        json!({"documents": document("offers/b"), "facts": fact, "learned": tip, "tried": on, "done": true});
    let done = push(&claimed["held"], &more).unwrap();
    assert_eq!(done["tried"]["results"].as_array().unwrap().len(), 1, "{done}");
    assert!(done["tried"]["refused"].is_null(), "{done}");
    let one = all.one(&all.ana, &on);
    let results = one["results"].as_array().unwrap();
    assert_eq!(
        (results.len(), &results[0]["title"], &results[0]["good"]),
        (1, &json!("Offer"), &Value::Null)
    );
}

/// Scenario: suggestions: Someone who may not
/// Scenario: suggestions: Another agent helps
/// Scenario: suggestions: The agent judges its own result
/// Scenario: suggestions: Someone writes a suggestion as a plain fact
#[test]
fn nobody_gets_around_the_person() {
    let all = World::new();
    let on = all.with_three();
    let yes = all.says(&on, "yes");
    let id = on.rsplit_once('/').unwrap().0;
    let plain = json!({"_suggestion": {"edits": [{"old": OLD, "new": NEW}], "why": "x", "wants": 1}});
    let team = |key: &str, action: &str, ask: &Value| act(&all.server, key, action, ask);

    // Only an agent that writes suggests, and only about its own idea does it say more. A person changes the page.
    team(&all.reader, "suggestion.begin", &ask("Write three.")).refused(403, "forbidden");
    team(&all.ana, "suggestion.begin", &ask("Write three.")).refused(400, "invalid");
    all.page(&all.sorter, "offers/other", "Another text");
    let before = all.last();
    team(&all.sorter, "suggestion.tried", &named(&on, "offers/other")).refused(403, "forbidden");
    team(&all.sorter, "suggestion.withdraw", &json!({"suggestion": on})).refused(403, "forbidden");
    // No agent says yes, neither to the idea nor to a result.
    for key in [&all.writer, &all.sorter, &all.reader] {
        team(key, "suggestion.decide", &yes).refused(403, "forbidden");
        let judge = json!({"key": "offers/3", "saw": 1, "act": "approve"});
        team(key, "page.decide", &judge).refused(403, "forbidden");
    }
    // And no plain write makes a suggestion, changes one or counts a result.
    let of = on.strip_prefix("sys/suggestions/").unwrap().split('/').next().unwrap();
    for (place, saw) in
        [(on.clone(), Some(7)), (format!("{id}/9"), None), (format!("sys/suggestions/{of}"), None)]
    {
        let write = json!({
            "writes": [{"key": place, "fact": {"value": plain, "kind": "asserted", "status": "supported"}}],
            "expected": [{"key": place, "version": saw}],
        });
        for key in [&all.writer, &all.ana] {
            let refused = all.server.post(key, "/v1/store/commit", &write);
            assert!(refused.status >= 400, "{place}: {}", refused.text());
            assert!(refused.text().contains("factkeep suggestion begin"), "{place}: {}", refused.text());
        }
    }
    assert_eq!(all.last(), before, "something was written");
    assert_eq!(all.stands(PAGE).0, 1);
}

/// Scenario: server: Two teams use one server
#[test]
fn another_space_hears_nothing_of_it() {
    let all = World::new();
    let on = all.with_three();
    let boss = all.folder.key("beta", "people/eve", "manage").1;
    let agent = all.folder.key("beta", "agents/writer", "work").1;
    let yes = all.says(&on, "yes");
    let before = all.last();
    let list = look(&all.server, &boss, "suggestions").is(200).json();
    assert_eq!((&list["suggestions"], &list["total"]), (&json!([]), &json!(0)));
    let mut said = vec![look(&all.server, &boss, &format!("suggestion?key={on}"))];
    said.push(look(&all.server, &boss, &format!("suggestions?page={PAGE}")));
    said.push(act(&all.server, &boss, "suggestion.decide", &yes));
    said.push(act(&all.server, &agent, "suggestion.begin", &ask(NEW)));
    said.push(act(&all.server, &agent, "suggestion.withdraw", &json!({"suggestion": on})));
    said.push(act(&all.server, &agent, "suggestion.tried", &named(&on, "offers/1")));
    for answer in said {
        answer.refused(404, "not_found");
        for word in ["people/ana", OLD, NEW, "second one"] {
            assert!(!answer.text().contains(word), "{word}: {}", answer.text());
        }
    }
    assert_eq!(all.last(), before);
}

/// Scenario: suggestions: A person says no
/// Scenario: suggestions: A person takes the yes back
#[test]
fn the_same_is_typed_on_a_server_and_on_a_file() {
    for Team { works, person, .. } in both() {
        person.write("offer.md", TEXT);
        person.json(&["artifact", "put", PAGE, "offer.md", "--approve"]);
        let begin = |new: &str| {
            let args =
                ["suggestion", "begin", PAGE, "--saw", "1", "--old", OLD, "--new", new, "--why", "Ana asks"];
            works.json(&args)["key"].as_str().unwrap().to_owned()
        };
        let on = begin("Write three.");
        works.json(&["suggestion", "withdraw", &on]);
        let on = begin(NEW);
        for number in 1..=3 {
            let name = format!("offers/{number}");
            works.write("one.md", &format!("Text {number}\n"));
            works.json(&["artifact", "put", &name, "one.md"]);
            let open = works.refused_in(&works.work, &["suggestion", "tried", &on, &name]);
            assert!(open["message"].as_str().unwrap().contains("which version"), "{open}");
            works.json(&["suggestion", "tried", &on, &format!("{name}@1")]);
            person.json(&["approve", &name, "--saw", "1"]);
        }
        let shown = |on: &str| person.json(&["suggestion", "show", on])["shown"].as_str().unwrap().to_owned();
        let said = text(&person.run(&["suggestion", "show", &on]));
        for words in [&format!("- {OLD}"), &format!("+ {NEW}"), "3 of 3 results, 3 good", &shown(&on)] {
            assert!(said.contains(words), "{words}: {said}");
        }
        assert!(text(&person.run(&["suggestion", "list", PAGE, "--state", "open"])).contains(&on));

        // Without what they read, or with what is old, a person decides nothing.
        let silent = person.refused_in(&person.work, &["suggestion", "yes", &on]);
        assert!(silent["message"].as_str().unwrap().contains("suggestion show"), "{silent}");
        let old = shown(&on);
        person.json(&["refuse", "offers/1", "Too long.", "--saw", "1"]);
        let late = person.refused_in(&person.work, &["suggestion", "yes", &on, "--shown", &old]);
        assert_eq!(late["code"], "conflict", "{late}");
        let own = works.refused_in(&works.work, &["suggestion", "yes", &on, "--shown", &shown(&on)]);
        assert_eq!(own["code"], "forbidden", "{own}");

        let read = |version: &str| {
            let into = format!("version-{version}.md");
            person.json(&["artifact", "get", &format!("{PAGE}@{version}"), "--into", &into]);
            fs::read_to_string(person.work.join(into)).unwrap()
        };
        person.json(&["suggestion", "longer", &on, "--shown", &shown(&on)]);
        assert_eq!(person.json(&["suggestion", "show", &on])["wants"], 6);
        person.json(&["suggestion", "no", &on, "Two are too much.", "--shown", &shown(&on)]);
        assert!(!read("1").contains(NEW));
        let again = works.refused_in(
            &works.work,
            &["suggestion", "begin", PAGE, "--saw", "1", "--old", OLD, "--new", NEW, "--why", "Again"],
        );
        assert!(again["message"].as_str().unwrap().contains("Two are too much."), "{again}");

        // Another idea gets a yes, and the person takes it back.
        let on = begin("Write four.");
        for number in 4..=6 {
            let name = format!("offers/{number}");
            works.write("one.md", &format!("Text {number}\n"));
            works.json(&["artifact", "put", &name, "one.md"]);
            works.json(&["suggestion", "tried", &on, &format!("{name}@1")]);
            person.json(&["approve", &name, "--saw", "1"]);
        }
        person.json(&["suggestion", "yes", &on, "--shown", &shown(&on)]);
        assert!(read("2").contains("Write four."));
        let blind =
            person.refused_in(&person.work, &["suggestion", "take-back", &on, "--shown", &shown(&on)]);
        assert!(blind["message"].as_str().unwrap().contains("version 1"), "{blind}");
        person.json(&["suggestion", "take-back", &on, "--back", "1", "--shown", &shown(&on)]);
        assert!(read("3").contains(OLD));
    }
}
