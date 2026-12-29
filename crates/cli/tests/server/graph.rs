//! What the graph of a space tells: its things, what ties them together, and how each one stands.

use std::collections::BTreeSet;

use serde_json::{Value, json};

use crate::client::{Folder, Server, commit};
use crate::commands::Someone;
use crate::mandates::in_a_month;

struct Space {
    _folder: Folder,
    server: Server,
    /// The keys of a person who may approve, and of an agent.
    ana: String,
    writer: String,
}

impl Space {
    fn new() -> Self {
        let folder = Folder::new();
        let ana = folder.key("acme", "people/ana", "approve").1;
        let writer = folder.key("acme", "agents/writer", "work").1;
        let server = folder.serve();
        Self { _folder: folder, server, ana, writer }
    }

    fn version(&self, at: &str) -> Value {
        let got = self.server.post(&self.writer, "/v1/store/get", &json!({"keys": [at]})).is(200).json();
        got["records"][0]["version"].clone()
    }

    /// The agent writes a value or a page, which rests on the newest version of these.
    fn write(&self, at: &str, value: &Value, rests_on: &[&str]) {
        let mut write = commit(at, value, "proposed");
        write["expected"][0]["version"] = self.version(at);
        write["writes"][0]["fact"]["rests_on"] =
            rests_on.iter().map(|on| json!({"key": on, "version": self.version(on)})).collect();
        self.server.post(&self.writer, "/v1/store/commit", &write).is(200);
    }

    fn page(&self, at: &str, text: &str, rests_on: &[&str]) {
        self.write(at, &page(at, text), rests_on);
    }

    fn decide(&self, at: &str, act: &str) {
        let said = json!({"key": at, "saw": self.version(at), "act": act, "text": "I have read it"});
        self.server.post(&self.ana, "/v1/team/review", &said).is(200);
    }

    fn rename(&self, from: &str, to: &str) {
        let mut write = commit(to, &page(from, "Words."), "proposed");
        write["writes"][0]["from"] = from.into();
        write["expected"] =
            json!([{"key": from, "version": self.version(from)}, {"key": to, "version": null}]);
        self.server.post(&self.writer, "/v1/store/commit", &write).is(200);
    }

    fn graph(&self) -> Graph {
        Graph::of(&self.server, &self.ana, "/v1/graph")
    }

    fn graph_in(&self, place: &str) -> Graph {
        Graph::of(&self.server, &self.ana, &format!("/v1/graph?in={place}"))
    }
}

fn page(title: &str, text: &str) -> Value {
    json!({"_artifact": {"title": title, "body": {"markdown": text}}})
}

struct Graph(Value);

impl Graph {
    fn of(server: &Server, key: &str, path: &str) -> Self {
        let told = Self(server.with(key, "GET", path, b"").is(200).json());
        let keys = told.keys();
        assert_eq!(keys.len(), told.things().len(), "each once: {}", told.0);
        assert_eq!(told.0["total"], told.things().len(), "{}", told.0);
        let lines: Vec<String> = told.0["lines"].as_array().unwrap().iter().map(Value::to_string).collect();
        assert_eq!(lines.iter().collect::<BTreeSet<_>>().len(), lines.len(), "each once: {}", told.0);
        told
    }

    fn things(&self) -> &Vec<Value> {
        self.0["things"].as_array().unwrap()
    }

    fn keys(&self) -> BTreeSet<&str> {
        self.things().iter().map(|thing| thing["key"].as_str().unwrap()).collect()
    }

    fn at(&self, key: &str) -> &Value {
        let found = self.things().iter().find(|thing| thing["key"] == key);
        found.unwrap_or_else(|| panic!("`{key}` is missing: {}", self.0))
    }

    /// The standing of a thing, and whether it is out of date.
    fn stands(&self, key: &str) -> (&str, bool) {
        let thing = self.at(key);
        (thing["standing"].as_str().unwrap_or("none"), thing["out_of_date"] == true)
    }

    /// Every line as `from kind to`, with a `!` if it is behind.
    fn lines(&self) -> BTreeSet<String> {
        let name = |end: &Value| {
            let at = usize::try_from(end.as_u64().unwrap()).unwrap();
            self.things()[at]["key"].as_str().unwrap()
        };
        let line = |line: &Value| {
            let behind = if line["behind"] == true { "!" } else { "" };
            let (from, to) = (name(&line["from"]), name(&line["to"]));
            format!("{from} {}{behind} {to}", line["kind"].as_str().unwrap())
        };
        self.0["lines"].as_array().unwrap().iter().map(line).collect()
    }

    fn has(&self, line: &str) -> bool {
        self.lines().contains(line)
    }
}

fn set<'a>(names: &[&'a str]) -> BTreeSet<&'a str> {
    names.iter().copied().collect()
}

fn lines(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// Scenario: space-graph: A value reaches a plan
#[test]
fn a_value_reaches_a_plan() {
    let space = Space::new();
    let task = json!({"tasks": [{"name": "ask", "title": "Ask for the price", "goal": "The price"}]});
    let made = space.server.post(&space.ana, "/v1/team/assign", &task).is(200).json();
    let claimed = space.server.post(&space.writer, "/v1/team/claim", &json!({})).is(200).json();
    let fact = json!({"key": "prices/tea", "set": {"value": 4, "kind": "observed", "status": "proposed"}});
    let push = json!({"held": claimed["held"], "facts": [fact], "done": true, "note": "Done"});
    space.server.post(&space.writer, "/v1/team/push", &push).is(200);
    space.page("notes/farms", "Words.", &[]);
    space.page("plan", "See [[notes/farms]].", &["prices/tea"]);

    let graph = space.graph();
    let task = made["tasks"][0].as_str().unwrap();
    assert_eq!(
        graph.keys(),
        set(&["agents/writer", "notes/farms", "plan", "prices/tea", task]),
        "{}",
        graph.0
    );
    let task_made = format!("prices/tea made {task}");
    let worked = format!("{task} made agents/writer");
    let all = [
        "plan rests prices/tea",
        "plan links notes/farms",
        "plan made agents/writer",
        "notes/farms made agents/writer",
        "prices/tea made agents/writer",
        &task_made,
        &worked,
    ];
    assert_eq!(graph.lines(), lines(&all), "{}", graph.0);
    let kinds = ["plan", "prices/tea", task, "agents/writer"].map(|key| graph.at(key)["kind"].clone());
    assert_eq!(kinds, ["page", "value", "task", "agent"].map(Value::from));
    assert_eq!(
        (&graph.at(task)["title"], &graph.at("prices/tea")["value"]),
        (&json!("Ask for the price"), &json!("4"))
    );
    assert_eq!((&graph.at(task)["standing"], &graph.0["complete"]), (&Value::Null, &json!(true)));
}

/// Scenario: space-graph: A link leads where the page says
#[test]
fn a_link_leads_where_the_page_says() {
    let space = Space::new();
    space.page("teas/ash", "Words.", &[]);
    space.page("one/twin", "Words.", &[]);
    space.page("two/twin", "Words.", &[]);
    space.page("plan", "[[teas/ash]] and again [[teas/ash]], [[twin]], [[nobody]], [[plan]].", &[]);
    assert!(space.graph().has("plan links teas/ash"));
    space.rename("teas/ash", "trees/ash");
    let graph = space.graph();
    let linked: Vec<String> = graph.lines().into_iter().filter(|line| line.contains(" links ")).collect();
    assert_eq!(linked, ["plan links trees/ash"], "{}", graph.0);
}

/// Scenario: page-kinds: A link in a property
#[test]
fn a_link_in_a_property_leads_too() {
    let space = Space::new();
    space.page("farms/ito", "Words.", &[]);
    space.page(
        "teas/ash",
        "---\ngrower: \"[[farms/ito]]\"\nothers:\n  - \"[[farms/ito]]\"\n---\n\nWords.\n",
        &[],
    );
    let graph = space.graph();
    assert!(graph.has("teas/ash links farms/ito"), "{}", graph.0);
    space.rename("farms/ito", "growers/ito");
    let graph = space.graph();
    assert!(graph.has("teas/ash links growers/ito"), "{}", graph.0);
}

/// Scenario: space-graph: Only one place
#[test]
fn a_place_comes_with_what_it_is_tied_to() {
    let space = Space::new();
    space.write("prices/tea", &json!(4), &[]);
    space.page("far/a", "Words.", &["prices/tea"]);
    space.page("far/b", "[[far/a]]", &[]);
    space.page("shop/plan", "[[far/a]]", &["prices/tea"]);
    let graph = space.graph_in("shop");
    assert_eq!(graph.keys(), set(&["agents/writer", "far/a", "prices/tea", "shop/plan"]), "{}", graph.0);
    let all = ["shop/plan links far/a", "shop/plan made agents/writer", "shop/plan rests prices/tea"];
    assert_eq!(graph.lines(), lines(&all), "{}", graph.0);
    assert_eq!(graph.0["complete"], true);
    space.server.with(&space.ana, "GET", "/v1/graph?in=nowhere", b"").refused(404, "not_found");
}

/// Scenario: space-graph: A value waits for a yes
/// Scenario: space-graph: Someone decides about it
/// Scenario: staleness: The new version waits for a yes
#[test]
fn a_value_waits_and_then_a_person_says_yes() {
    let space = Space::new();
    space.write("prices/tea", &json!(4), &[]);
    space.decide("prices/tea", "approve");
    space.page("plan", "Words.", &["prices/tea"]);
    space.page("order", "Words.", &["plan"]);
    let before = space.graph();
    assert_eq!(before.stands("prices/tea"), ("approved", false));
    assert_eq!([before.stands("plan"), before.stands("order")], [("nobody", false); 2]);

    space.write("prices/tea", &json!(5), &[]);
    let waits = space.graph();
    let value = waits.at("prices/tea");
    assert_eq!(waits.stands("prices/tea"), ("waits", false));
    assert_eq!(
        (&value["value"], &value["waits_value"], &value["version"]),
        (&json!("4"), &json!("5"), &json!(2))
    );
    let after_the_change = |graph: &Graph| {
        assert_eq!([graph.stands("plan"), graph.stands("order")], [("nobody", true); 2], "{}", graph.0);
        assert!(graph.has("plan rests! prices/tea") && graph.has("order rests plan"), "{}", graph.0);
    };
    after_the_change(&waits);
    assert!(!waits.has("prices/tea approved people/ana"), "{}", waits.0);

    space.decide("prices/tea", "refuse");
    let refused = space.graph();
    let value = refused.at("prices/tea");
    assert_eq!((refused.stands("prices/tea"), &value["value"]), (("refused", false), &json!("4")));
    assert!(value["waits_value"].is_null(), "{value}");
    after_the_change(&refused);

    space.decide("prices/tea", "approve");
    let approved = space.graph();
    let value = approved.at("prices/tea");
    assert_eq!((approved.stands("prices/tea"), &value["value"]), (("approved", false), &json!("5")));
    assert!(value["waits_value"].is_null(), "{value}");
    assert!(approved.has("prices/tea approved people/ana"), "{}", approved.0);
    assert_eq!(approved.at("people/ana")["kind"], "person");
    after_the_change(&approved);
}

/// Scenario: space-graph: Something approved is out of date
#[test]
fn an_approved_page_is_out_of_date() {
    let space = Space::new();
    space.write("prices/tea", &json!(4), &[]);
    space.page("plan", "Words.", &["prices/tea"]);
    space.decide("plan", "approve");
    assert_eq!(space.graph().stands("plan"), ("approved", false));
    space.write("prices/tea", &json!(5), &[]);
    let graph = space.graph();
    assert_eq!(graph.stands("plan"), ("approved", true), "{}", graph.0);
    assert!(graph.has("plan approved people/ana"), "{}", graph.0);
}

/// Scenario: space-graph: A mandate says yes
#[test]
fn a_mandate_says_yes() {
    let space = Space::new();
    let terms = json!({"covers": {"scope": "shop", "from": ["agents"]}, "until": in_a_month(), "sample": 0,
        "check": [{"rule": "one-of", "values": [4]}]});
    space.write("mandates/tea", &space.server.mandate(&space.writer, &terms), &[]);
    space.decide("mandates/tea", "approve");
    space.write("shop/tea", &json!(4), &[]);
    // It leaves this one to a person, and nobody said yes to a value before.
    space.write("shop/salt", &json!(9), &[]);
    let graph = space.graph();
    assert_eq!(
        (graph.stands("shop/tea"), &graph.at("mandates/tea")["kind"]),
        (("approved", false), &json!("mandate"))
    );
    assert!(graph.has("shop/tea approved mandates/tea"), "{}", graph.0);
    assert!(!graph.has("shop/tea approved people/ana") && graph.has("mandates/tea approved people/ana"));
    let salt = graph.at("shop/salt");
    assert_eq!(
        (graph.stands("shop/salt"), &salt["value"], &salt["waits_value"]),
        (("waits", false), &Value::Null, &json!("9"))
    );
}

/// Scenario: space-graph: Another space has its own things
#[test]
fn a_graph_tells_nothing_of_another_space() {
    let folder = Folder::new();
    let roles = ["read", "work", "approve", "manage"];
    let ours = roles.map(|role| folder.key("acme", &format!("people/{role}"), role).1);
    let bob = folder.key("beta", "people/bob", "manage").1;
    let server = folder.serve();
    let write = |key: &str, at: &str, words: &str| {
        server.post(key, "/v1/store/commit", &commit(at, &page(words, words), "proposed")).is(200);
    };
    write(&ours[3], "plan", "Ours");
    write(&bob, "plan", "Quagmire");
    write(&bob, "secret/plan", "Quagmire [[plan]]");
    server.write(&bob, "secret/price", &json!("Quagmire"), "proposed").is(200);
    for key in &ours {
        let graph = Graph::of(&server, key, "/v1/graph");
        assert_eq!(graph.keys(), set(&["people/manage", "plan"]), "{}", graph.0);
        let told = graph.0.to_string();
        assert!(!told.contains("agmire") && !told.contains("secret") && !told.contains("bob"), "{told}");
        let hidden = server.with(key, "GET", "/v1/graph?in=secret", b"");
        assert!(!hidden.text().contains("agmire"));
        hidden.refused(404, "not_found");
    }
}

/// Scenario: space-graph: A page is in the trash
#[test]
fn a_page_in_the_trash_is_not_there() {
    let space = Space::new();
    space.page("old", "Words.", &[]);
    space.page("plan", "[[old]]", &["old"]);
    assert!(space.graph().has("plan rests old") && space.graph().has("plan links old"));
    let mut thrown = page("old", "Words.");
    thrown["_artifact"]["trashed"] = true.into();
    space.write("old", &thrown, &[]);
    let graph = space.graph();
    assert_eq!(graph.keys(), set(&["agents/writer", "plan"]), "{}", graph.0);
    assert_eq!(graph.lines(), lines(&["plan made agents/writer"]), "{}", graph.0);
}

/// Every page brings the sign that somebody chose, as it is written.
#[test]
fn a_page_has_its_sign() {
    let space = Space::new();
    space.page("vans", "---\nicon: truck\n---\nWords.", &[]);
    space.page("teas", "---\nicon: 🍃\n---\nWords.", &[]);
    space.page("plain", "Words.", &[]);
    let graph = space.graph();
    let icons = ["vans", "teas", "plain"].map(|key| graph.at(key)["icon"].clone());
    assert_eq!(icons, [json!("truck"), json!("🍃"), Value::Null], "{}", graph.0);
}

/// What Factkeep keeps for itself is not in the graph, whatever was done.
#[test]
fn what_is_kept_beside_the_facts_is_not_shown() {
    let space = Space::new();
    space.page("plan", "Words.", &[]);
    space.decide("plan", "approve");
    space
        .server
        .post(
            &space.ana,
            "/v1/team/review",
            &json!({"key": "plan", "saw": 1, "act": "comment", "text": "Hm"}),
        )
        .is(200);
    let graph = space.graph();
    assert_eq!(graph.keys(), set(&["agents/writer", "people/ana", "plan"]), "{}", graph.0);
}

/// A value that turned out wrong has nothing to say, so it is not there and nothing leads to it.
#[test]
fn a_wrong_value_is_not_there() {
    let space = Space::new();
    space.write("prices/tea", &json!(4), &[]);
    space.page("plan", "Words.", &["prices/tea"]);
    assert!(space.graph().has("plan rests prices/tea"));
    space.page("other", "Words.", &["prices/tea"]);
    let mut wrong = commit("prices/tea", &json!(4), "wrong");
    wrong["expected"][0]["version"] = json!(1);
    space.server.post(&space.ana, "/v1/store/commit", &wrong).is(200);
    // Nor is the person who wrote that, who made nothing else.
    let graph = space.graph();
    assert_eq!(graph.keys(), set(&["agents/writer", "other", "plan"]), "{}", graph.0);
    assert_eq!(graph.lines(), lines(&["other made agents/writer", "plan made agents/writer"]), "{}", graph.0);
}

/// A value is cut as a page shows it, so that a long text does not fill the answer.
#[test]
fn a_long_value_is_cut() {
    let space = Space::new();
    space.write("texts/fits", &json!("ü".repeat(2_000)), &[]);
    space.write("texts/long", &json!("ü".repeat(2_001)), &[]);
    let graph = space.graph();
    let words = |key: &str| graph.at(key)["value"].as_str().unwrap().to_owned();
    assert_eq!(words("texts/fits"), "ü".repeat(2_000));
    assert_eq!(words("texts/long"), format!("{}…", "ü".repeat(2_000)));
}

/// The graph has a short way to how a thing stands, for what the newest decision tells, and a long one through all
/// versions. A page has a way of its own. All three must say the same.
#[test]
fn a_thing_stands_in_the_graph_as_on_its_page() {
    let space = Space::new();
    let accepts = |at: &str, more: &Value| {
        let mut terms = json!({"until": in_a_month(), "sample": 0, "over_people": true});
        terms.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        space.write(at, &space.server.mandate(&space.writer, &terms), &[]);
        space.decide(at, "approve");
    };
    accepts("mandates/all", &json!({"covers": {"scope": "shop", "from": ["agents"]}}));
    accepts(
        "mandates/new",
        &json!({"covers": {"scope": "stand", "from": ["agents"]}, "check": [{"rule": "new-only"}]}),
    );
    accepts(
        "mandates/said",
        &json!({"covers": {"scope": "said", "from": ["agents"]},
            "check": [{"rule": "said-by", "names": ["people/ana"]}]}),
    );
    let two = |at: &str, act: Option<&str>| {
        space.page(at, "One.", &[]);
        act.iter().for_each(|act| space.decide(at, act));
        space.page(at, "Two.", &[]);
    };
    // The last word is about an older version, so the newest decision alone does not tell.
    let on_the_first = |at: &str| {
        let said = json!({"key": at, "saw": 1, "act": "refuse", "text": "Not this one"});
        space.server.post(&space.ana, "/v1/team/review", &said).is(200);
    };
    for name in ["notes/nobody", "notes/approved", "notes/refused", "notes/moved", "shop/accepted"] {
        space.page(name, "Words.", &[]);
    }
    space.decide("notes/approved", "approve");
    space.decide("notes/refused", "refuse");
    two("notes/approved-long", None);
    space.decide("notes/approved-long", "approve");
    on_the_first("notes/approved-long");
    two("notes/newer", Some("approve"));
    two("notes/newer-refused", Some("approve"));
    space.decide("notes/newer-refused", "refuse");
    space.decide("notes/moved", "approve");
    // The command takes along what was said about it.
    let person = Someone::logged_in(&space.server, &space.ana).with("FACTKEEP_KEY", &space.ana);
    person.run(&["mv", "notes/moved", "handbook/moved"]);
    two("stand/left", None);
    space.page("said/left", "Nobody is quoted.", &[]);
    two("shop/accepted-long", None);
    on_the_first("shop/accepted-long");

    let ana = Some("people/ana");
    let graph = space.graph();
    for (key, page_says, graph_says, by) in [
        ("notes/nobody", "waiting", "nobody", None),
        ("notes/approved", "approved", "approved", ana),
        ("notes/approved-long", "approved", "approved", ana),
        ("notes/refused", "refused", "refused", None),
        ("notes/newer", "waiting", "waits", None),
        ("notes/newer-refused", "refused", "refused", None),
        ("handbook/moved", "waiting", "waits", None),
        ("shop/accepted", "accepted", "approved", Some("mandates/all")),
        ("shop/accepted-long", "accepted", "approved", Some("mandates/all")),
        ("stand/left", "waiting", "waits", None),
        ("said/left", "waiting", "waits", None),
    ] {
        let path = format!("/api/artifact?key={key}");
        let page = space.server.with(&space.ana, "GET", &path, b"").is(200).json();
        let told = graph.at(key);
        assert_eq!(
            (&page["standing"], &told["standing"]),
            (&json!(page_says), &json!(graph_says)),
            "{key}: {page}"
        );
        assert_eq!(page["version"], told["version"], "{key}");
        let own = format!("{key} approved ");
        let lines = graph.lines();
        let from_graph: Vec<&str> = lines.iter().filter_map(|line| line.strip_prefix(&own)).collect();
        assert_eq!(from_graph, by.into_iter().collect::<Vec<_>>(), "{key}");
        let from_page = match page_says {
            "approved" => &page["decision"]["by"],
            "accepted" => &page["ruling"]["mandate"]["key"],
            _ => &Value::Null,
        };
        assert_eq!(from_page, &json!(by), "{key}: {page}");
        // Of what waits, a page names the version that counts and what a mandate said. Then the graph never says that
        // nobody looked.
        let is_told = !page["before"].is_null() || !page["ruling"].is_null();
        assert!(!is_told || graph_says != "nobody", "{key}: {page}");
    }
}
