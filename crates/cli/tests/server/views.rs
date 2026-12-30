//! Views over the server: the guide, a try, a draft, the yes, the switch, and what each reader sees.

mod attacks;

use serde_json::{Map, Value, json};

use crate::actions::act;
use crate::client::{Answer, Folder, Server, commit};
use crate::people::sign_in;
use crate::reads::look;

const SEED: &str = "types/seed";
const LOW: &str = "views/low";

/// All seeds below a limit that can be turned.
const FILE: &str = r#"# Whoever orders looks here first.
view = 1
title = "What is low"

[can_set.below]
type = "number"
unit = "g"
start = 100
label = "Below"

[read.low]
kind = "seed"
only = [{ property = "Stock", test = "under", value = "{below}" }]
sort = { property = "Stock" }
fields = ["title", "Stock"]

[work.count]
of = "low"
how = "count"

[[show]]
look = "number"
value = "{count}"
label = "to order"

[[show]]
look = "table"
rows = "low"
"#;

/// Seeds in a space with people of each role, and an agent.
struct World {
    folder: Folder,
    server: Server,
    /// May say yes.
    ana: String,
    /// May write.
    ben: String,
    kim: String,
    guest: String,
    agent: String,
}

fn page(key: &str, title: &str, body: &Value) -> Value {
    json!({"key": key, "artifact": {"_artifact": {"title": title, "body": body}}})
}

impl World {
    fn new() -> Self {
        let folder = Folder::new();
        let key = |name: &str, role: &str| folder.key("acme", name, role).1;
        let (ana, ben, kim) =
            (key("people/ana", "approve"), key("people/ben", "work"), key("people/kim", "work"));
        let (guest, agent) = (key("people/guest", "read"), key("agents/sorter", "work"));
        let server = folder.serve();
        let has = json!({"format": 2, "properties": [
            {"id": "s", "name": "Stock", "field": "stock", "type": "number", "unit": "g"},
            {"id": "z", "name": "Zone", "field": "zone", "type": "words"},
        ]});
        let gives = json!({"format": 2, "gives": {"type": {"key": SEED}}});
        let pages = json!([
            page(SEED, "Seed", &json!({"markdown": "What we grow.\n"})),
            page(&format!("{SEED}/collection.views"), "Views", &json!({"json": has})),
            page("seeds/collection.views", "Views", &json!({"json": gives})),
        ]);
        server.post(&ana, "/v1/team/push", &json!({"artifacts": pages})).is(200);
        let all = Self { folder, server, ana, ben, kim, guest, agent };
        for (name, stock) in [("bean", 40), ("kale", 400), ("leek", 90)] {
            all.save_page(
                &format!("seeds/{name}"),
                name,
                &format!("---\nstock: {stock}\nzone: north\n---\n\nSeeds.\n"),
            );
        }
        all
    }

    /// The same with the view above, and a yes to it.
    fn with_view() -> Self {
        let all = Self::new();
        all.approved(LOW, FILE);
        all
    }

    fn save_page(&self, key: &str, title: &str, text: &str) {
        act(&self.server, &self.ana, "page.save", &json!({"key": key, "title": title, "text": text})).is(200);
    }

    fn save(&self, who: &str, view: &str, saw: Option<u64>, file: &str) -> Answer {
        let mut ask = json!({"view": view, "file": file, "words": "# A view\n\nWhat it is for.\n"});
        if let Some(saw) = saw {
            ask["saw"] = json!(saw);
        }
        act(&self.server, who, "view.save", &ask)
    }

    /// Saves a change only for whoever makes it, on their own desk.
    fn save_only(&self, who: &str, view: &str, saw: Option<u64>, file: &str) -> Answer {
        let mut ask = json!({"view": view, "file": file, "words": "# Mine\n", "only_for_me": true});
        if let Some(saw) = saw {
            ask["saw"] = json!(saw);
        }
        act(&self.server, who, "view.save", &ask)
    }

    /// Stores it only for whoever makes it, and gives its version.
    fn kept_only(&self, who: &str, view: &str, saw: Option<u64>, file: &str) -> u64 {
        self.save_only(who, view, saw, file).is(200).json()["version"].as_u64().unwrap()
    }

    /// Stores it and gives its version.
    fn saved(&self, who: &str, view: &str, saw: Option<u64>, file: &str) -> u64 {
        self.save(who, view, saw, file).is(200).json()["version"].as_u64().unwrap()
    }

    fn approve(&self, who: &str, view: &str, version: u64) -> Answer {
        act(&self.server, who, "view.approve", &json!({"view": view, "version": version}))
    }

    fn approved(&self, view: &str, file: &str) -> u64 {
        let version = self.saved(&self.agent, view, None, file);
        self.approve(&self.ana, view, version).is(200);
        version
    }

    fn try_it(&self, who: &str, file: &str) -> Value {
        self.server.post(who, "/v1/ask/view_try", &json!({"file": file})).is(200).json()
    }

    fn ask(&self, who: &str, more: &Value) -> Answer {
        let mut ask = json!({"view": LOW});
        ask.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        self.server.post(who, "/v1/ask/view", &ask)
    }

    fn shown(&self, who: &str, more: &Value) -> Value {
        self.ask(who, more).is(200).json()
    }

    /// The titles in its table.
    fn rows(&self, who: &str, more: &Value) -> Vec<String> {
        titles(&self.shown(who, more))
    }

    fn listed(&self, who: &str) -> Vec<Value> {
        look(&self.server, who, "views").is(200).json()["views"].as_array().unwrap().clone()
    }

    fn versions(&self, key: &str) -> Value {
        let got = self.server.post(&self.ana, "/v1/store/get", &json!({"keys": [key]})).is(200).json();
        got["records"][0]["version"].clone()
    }

    fn last(&self) -> Value {
        let news = json!({"after": 0, "limit": 1000});
        self.server.post(&self.ana, "/v1/store/changed", &news).is(200).json()["last"].clone()
    }

    fn change_kind(&self, what: &Value) {
        let kinds = look(&self.server, &self.ana, "kinds").is(200).json();
        let kind = kinds["kinds"].as_array().unwrap().iter().find(|one| one["key"] == SEED).unwrap();
        let ask = json!({"in": SEED, "saw": kind["saw"], "what": what});
        act(&self.server, &self.ana, "collection.change", &ask).is(200);
    }
}

fn titles(shown: &Value) -> Vec<String> {
    let table = shown["show"].as_array().unwrap_or_else(|| panic!("nothing is shown: {shown}"));
    let table =
        table.iter().find(|one| one["look"] == "table").unwrap_or_else(|| panic!("no table: {shown}"));
    let rows = table["rows"].as_array().cloned().unwrap_or_default();
    rows.iter().map(|row| row["cells"][0]["words"][0].as_str().unwrap().to_owned()).collect()
}

/// Scenario: views: What there is
#[test]
fn the_guide_is_short_and_its_examples_work() {
    let all = World::new();
    let many: Vec<Value> = (0..20)
        .flat_map(|number| {
            let place = format!("types/thing-{number}");
            let properties: Vec<Value> = (0..12)
                .map(|at| json!({"id": format!("p-{at}"), "name": format!("Property {at}"), "field": format!("property_{at}"), "type": "words"}))
                .collect();
            let has = json!({"format": 2, "properties": properties});
            [
                page(&place, &format!("Thing {number}"), &json!({"markdown": "A thing.\n"})),
                page(&format!("{place}/collection.views"), "Views", &json!({"json": has})),
            ]
        })
        .collect();
    all.server.post(&all.ana, "/v1/team/push", &json!({"artifacts": many})).is(200);

    let answer = look(&all.server, &all.agent, "views/guide").is(200);
    assert!(answer.text().len() <= 6_000, "{} bytes", answer.text().len());
    let guide = answer.json();
    // Each kind is there, with its properties or at least by its name.
    let names = |guide: &Value| {
        let mut names: Vec<String> = guide["kinds"].as_object().unwrap().keys().cloned().collect();
        let more = guide["more"].as_array().cloned().unwrap_or_default();
        names.extend(more.iter().map(|name| name.as_str().unwrap().to_owned()));
        names.sort();
        names
    };
    assert_eq!(names(&guide).len(), 26, "{guide}");
    for look in [
        "number", "table", "board", "cards", "list", "calendar", "bars", "line", "progress", "text",
        "columns", "stack", "view",
    ] {
        assert!(guide["looks"][look].is_string(), "{look}: {guide}");
    }
    let one = look(&all.server, &all.agent, "views/guide?kind=seed").is(200).json();
    assert_eq!(one["kinds"], json!({"seed": ["Stock (number, g)", "Zone (words)"]}));

    let examples = guide["examples"].as_array().unwrap();
    assert_eq!(examples.len(), 3);
    for example in examples {
        let tried = all.try_it(&all.agent, example.as_str().unwrap());
        assert_eq!(tried["faults"], Value::Null, "{example}");
    }
}

/// Scenario: views: A try
#[test]
fn a_try_says_what_would_be_seen_and_stores_nothing() {
    let all = World::new();
    let before = all.last();
    let tried = all.try_it(&all.agent, FILE);
    assert_eq!(tried["in_words"], json!(["One number, 2, to order.", "A table of 2 rows."]), "{tried}");
    assert_eq!(titles(&tried["shown"]), ["bean", "leek"]);
    assert_eq!(tried["shown"]["view"], Value::Null);

    let line = |part: &str| 1 + FILE[..FILE.find(part).unwrap()].matches('\n').count();
    for (part, wrong, words) in [
        ("fields = [\"title\", \"Stock\"]", "fields = [\"title\", \"Stok\"]", "`Stock`"),
        ("kind = \"seed\"", "kind = \"sed\"", "`seed`"),
        ("look = \"table\"", "look = \"tabel\"", "table"),
        ("sort = {", "sorted = {", "`sort`"),
    ] {
        let tried = all.try_it(&all.agent, &FILE.replace(part, wrong));
        let faults = tried["faults"].as_array().unwrap_or_else(|| panic!("{wrong}: {tried}"));
        let says = faults[0].as_str().unwrap();
        assert!(says.contains(&format!("line {}", line(part))) && says.contains(words), "{wrong}: {says}");
        assert_eq!((&tried["shown"], &tried["in_words"]), (&Value::Null, &Value::Null), "{wrong}");
    }
    assert_eq!(all.last(), before, "a try wrote something");
}

/// Scenario: views: A file that cannot be
///
/// Whoever writes past the door meets the same rule.
#[test]
fn a_file_that_cannot_be_is_refused_at_every_way_in() {
    let all = World::new();
    let wrong = FILE.replace("\"Stock\"]", "\"Stok\"]");
    let refused = all.save(&all.agent, LOW, None, &wrong);
    refused.refused(400, "invalid");
    assert!(refused.json()["message"].as_str().unwrap().contains("`Stock`"), "{}", refused.text());

    let folder = |file: &str| {
        let texts = [("view.toml", file), ("README.md", "# Low\n")];
        let files: Map<String, Value> = texts
            .iter()
            .map(|(name, text)| {
                let sha = factkeep_team::files::Hash::of(text.as_bytes()).to_string();
                all.server.with(&all.agent, "PUT", &format!("/v1/files/{sha}"), text.as_bytes());
                ((*name).to_owned(), json!({"sha256": sha, "size": text.len()}))
            })
            .collect();
        json!({"folder": files})
    };
    let push = |file: &str| {
        let pages = json!({"artifacts": [page(LOW, "Low", &folder(file))]});
        all.server.post(&all.ana, "/v1/team/push", &pages)
    };
    push(&wrong).refused(400, "invalid");
    let value = &page(LOW, "Low", &folder(&wrong))["artifact"];
    all.server.post(&all.agent, "/v1/store/commit", &commit(LOW, value, "proposed")).refused(400, "invalid");
    assert_eq!(all.versions(LOW), Value::Null);
    push(FILE).is(200);
    // Whoever wrote it, it waits for its yes.
    assert_eq!(all.listed(&all.ana)[0]["approved"], Value::Null);
}

/// Scenario: views: A view from a file
#[test]
fn a_file_is_kept_as_it_was_written() {
    let all = World::new();
    let version = all.saved(&all.agent, LOW, None, FILE);
    let words = |version: u64| {
        let file = format!("page/file?key={LOW}&version={version}&path=README.md");
        look(&all.server, &all.ana, &file).is(200).json()["blocks"].clone()
    };
    assert_eq!(all.shown(&all.ana, &json!({"draft": true, "file": true}))["file"], FILE);
    assert_eq!(all.listed(&all.ana), [json!({"view": LOW, "title": "What is low", "waits": version})]);
    let made = look(&all.server, &all.ana, &format!("page/versions?key={LOW}")).is(200).text();
    assert!(made.contains("agents/sorter"), "{made}");

    // The same once more is no change, and who did not see the newest version changes nothing.
    assert_eq!(all.saved(&all.agent, LOW, Some(version), FILE), version);
    let other = FILE.replace("start = 100", "start = 50");
    let next = all.saved(&all.ben, LOW, Some(version), &other);
    assert!(next > version);
    all.save(&all.agent, LOW, Some(version), FILE).refused(409, "conflict");
    all.save(&all.agent, LOW, None, FILE).refused(409, "conflict");
    // Without new words, the old ones stay.
    let ask = json!({"view": LOW, "saw": next, "file": FILE});
    let last = act(&all.server, &all.agent, "view.save", &ask).is(200).json()["version"].as_u64().unwrap();
    assert_eq!(words(last), words(version));
    assert_ne!(words(last), Value::Null);
    all.save(&all.agent, "notes/low", None, FILE).refused(400, "invalid");
    all.save(&all.guest, LOW, None, FILE).refused(403, "forbidden");
}

/// Scenario: views: A property gets another name
#[test]
fn a_view_goes_on_when_a_property_is_called_something_else() {
    let all = World::with_view();
    let before = all.versions(LOW);
    all.change_kind(&json!({"rename": {"property": "s", "name": "On the shelf"}}));
    let shown = all.shown(&all.kim, &json!({}));
    assert_eq!(titles(&shown), ["bean", "leek"]);
    assert_eq!(shown["show"][1]["columns"][1]["name"], "On the shelf");
    let file = all.shown(&all.ana, &json!({"file": true}))["file"].clone();
    assert_eq!(file, FILE.replace("\"Stock\"", "\"On the shelf\""), "its comments and all else stay");
    // Whoever hands in what they read changed nothing.
    let same = all.saved(&all.agent, LOW, before.as_u64(), file.as_str().unwrap());
    assert_eq!((json!(same), all.versions(LOW)), (before.clone(), before));
}

/// Scenario: views: A draft on a page
#[test]
fn a_draft_is_there_only_for_who_asked_and_who_may_approve() {
    let all = World::new();
    let ask = json!({"tasks": [{"name": "low", "title": "A view", "goal": "Show what is low"}]});
    all.server.post(&all.ben, "/v1/team/assign", &ask).is(200);
    let held = all.server.tool_as(&all.agent, Some("run-1"), "claim", &json!({})).unwrap()["held"].clone();
    let draft = json!({"view": LOW, "file": FILE, "words": "# Low\n", "held": held});
    act(&all.server, &all.agent, "view.save", &draft).is(200);

    let wanted = json!({"draft": true});
    for who in [&all.ben, &all.ana, &all.agent] {
        assert_eq!(all.rows(who, &wanted), ["bean", "leek"], "with real data");
        assert_eq!(all.listed(who).len(), 1);
    }
    // For everybody else it is as if there were nothing, in the same words as for a view that never was.
    let never = |who: &str, more: &Value| {
        let there = all.ask(who, more);
        let mut other = json!({"view": "views/xyz"});
        other.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        let not_there = all.server.post(who, "/v1/ask/view", &other);
        assert_eq!((there.status, not_there.status), (404, 404), "{}", there.text());
        assert_eq!(there.text().replace(LOW, "KEY"), not_there.text().replace("views/xyz", "KEY"));
    };
    for who in [&all.kim, &all.guest] {
        never(who, &wanted);
        never(who, &json!({}));
        assert_eq!(all.listed(who), Vec::<Value>::new());
    }
    // An agent cannot say that somebody asked, with a task that is not its own.
    let other = all.folder.key("acme", "agents/other", "work").1;
    let wrong = json!({"view": "views/mine", "file": FILE, "held": held});
    assert_eq!(act(&all.server, &other, "view.save", &wrong).status, 409);
    assert_eq!(all.versions("views/mine"), Value::Null);
}

/// Scenario: views: A change of an approved view
/// Scenario: views: The yes says what it reads
/// Scenario: views: An agent says yes
#[test]
fn a_new_version_counts_from_the_yes_to_exactly_it() {
    let all = World::with_view();
    let one = all.versions(LOW).as_u64().unwrap();
    let more = FILE.replace("fields = [\"title\", \"Stock\"]", "fields = [\"title\", \"Stock\", \"Zone\"]");
    let two = all.saved(&all.agent, LOW, Some(one), &more);
    let columns =
        |who: &str, more: &Value| all.shown(who, more)["show"][1]["columns"].as_array().unwrap().len();
    assert_eq!((columns(&all.kim, &json!({})), columns(&all.ana, &json!({}))), (2, 2));
    assert_eq!(columns(&all.ana, &json!({"draft": true})), 3);
    let waits = all.shown(&all.ana, &json!({}))["waits"].clone();
    assert_eq!((&waits["version"], &waits["by"]), (&json!(two), &json!("agents/sorter")));
    assert_eq!(waits["reads"], "It reads Stock and Zone of all Seed pages. It changes nothing.");
    assert_eq!(waits["reads_more"], json!(["Zone of Seed"]));
    // Who may not see the draft does not hear that one waits.
    assert_eq!(all.shown(&all.kim, &json!({}))["waits"], Value::Null);

    for who in [&all.agent, &all.ben, &all.guest] {
        all.approve(who, LOW, two).refused(403, "forbidden");
    }
    // A yes is for what was read, and never for what came after it.
    let three = all.saved(&all.agent, LOW, Some(two), &FILE.replace("start = 100", "start = 50"));
    all.approve(&all.ana, LOW, two).refused(409, "conflict");
    assert_eq!(columns(&all.kim, &json!({})), 2);
    all.approve(&all.ana, LOW, three).is(200);
    assert_eq!(all.rows(&all.kim, &json!({})), ["bean"]);

    // The yes that every other page gets is the same yes.
    let four = all.saved(&all.agent, LOW, Some(three), FILE);
    let said = json!({"key": LOW, "saw": four, "act": "approve", "text": "I have read it"});
    all.server.post(&all.ana, "/v1/team/review", &said).is(200);
    assert_eq!(all.rows(&all.kim, &json!({})), ["bean", "leek"]);
}

/// Scenario: views: Two pages, two limits
#[test]
fn what_is_set_counts_only_there() {
    let all = World::with_view();
    let before = all.last();
    assert_eq!(all.rows(&all.kim, &json!({"set": {"below": 50}})), ["bean"]);
    assert_eq!(all.rows(&all.kim, &json!({"set": {"below": 600}})), ["bean", "leek", "kale"]);
    assert_eq!(all.rows(&all.kim, &json!({})), ["bean", "leek"]);
    let shown = all.shown(&all.kim, &json!({"set": {"below": 50}}));
    let below = json!({"name": "below", "label": "Below", "type": "number", "unit": "g", "now": 50});
    assert_eq!(shown["can_set"], json!([below]));
    for set in [json!({"above": 50}), json!({"below": "many"})] {
        all.ask(&all.kim, &json!({"set": set})).refused(400, "invalid");
    }
    assert_eq!(all.last(), before);
}

/// Scenario: views: Switched off
#[test]
fn a_view_that_is_off_reads_nothing() {
    let all = World::with_view();
    let switch = |who: &str, on: bool| {
        act(&all.server, who, "view.switch", &json!({"view": LOW, "on": on, "why": "The numbers are old."}))
    };
    for who in [&all.agent, &all.ben, &all.guest] {
        switch(who, false).refused(403, "forbidden");
    }
    switch(&all.ana, false).is(200);
    for who in [&all.kim, &all.ana] {
        let shown = all.shown(who, &json!({}));
        assert_eq!((&shown["is_off"], &shown["title"]), (&json!(true), &json!("What is low")));
        assert_eq!((&shown["show"], &shown["can_set"]), (&Value::Null, &Value::Null), "{shown}");
    }
    assert_eq!(all.listed(&all.kim)[0]["is_off"], true);
    // A new version does not switch it on, and neither does the yes to it.
    let saw = all.versions(LOW).as_u64();
    let next = all.saved(&all.agent, LOW, saw, &FILE.replace("start = 100", "start = 50"));
    all.approve(&all.ana, LOW, next).is(200);
    assert_eq!(all.shown(&all.kim, &json!({}))["is_off"], true);
    // It is off within another one too.
    let around = "view = 1\ntitle = \"Morning\"\n\n[[show]]\nlook = \"view\"\nview = \"low\"\n";
    all.approved("views/morning", around);
    let shown = all.shown(&all.kim, &json!({"view": "views/morning"}));
    assert_eq!(
        (&shown["show"][0]["view"]["is_off"], &shown["show"][0]["view"]["show"]),
        (&json!(true), &Value::Null)
    );

    switch(&all.ana, true).is(200);
    assert_eq!(all.rows(&all.kim, &json!({})), ["bean"]);
}

/// Scenario: views: What it needs is gone
#[test]
fn a_view_that_misses_something_says_so_and_the_page_opens() {
    let all = World::with_view();
    all.save_page("notes/may", "May", "Look here first.\n\n[What is low](/views/low)\n");
    all.change_kind(&json!({"remove": {"property": "s"}}));
    let shown = all.shown(&all.kim, &json!({"on": "notes/may"}));
    assert_eq!(shown["problems"], json!(["This needs Stock, which was taken off Seed."]));
    assert_eq!(shown["show"], Value::Null);
    let opened = look(&all.server, &all.kim, "page?key=notes/may").is(200).text();
    assert!(opened.contains("Look here first."), "{opened}");
    // Who may mend it reads one line, however often somebody looks.
    all.shown(&all.ben, &json!({}));
    all.shown(&all.ana, &json!({}));
    let today = look(&all.server, &all.ana, "today").is(200).text();
    assert_eq!(today.matches("This needs Stock").count(), 1, "{today}");
}

/// Scenario: views: A view within itself
#[test]
fn a_circle_of_views_is_refused() {
    let all = World::new();
    let around = |inner: &str| {
        format!("view = 1\ntitle = \"Around\"\n\n[[show]]\nlook = \"view\"\nview = \"{inner}\"\n")
    };
    all.save(&all.agent, "views/a", None, &around("a")).refused(400, "invalid");
    all.approved(LOW, FILE);
    all.approved("views/b", &around("low"));
    all.approved("views/a", &around("b"));
    all.save(&all.agent, "views/top", None, &around("a")).refused(400, "invalid");
    let saw = all.versions("views/b").as_u64();
    let refused = all.save(&all.agent, "views/b", saw, &around("a"));
    refused.refused(400, "invalid");
    let says = refused.json()["message"].as_str().unwrap().to_owned();
    assert!(says.contains("`a`") && says.contains("`b`"), "it names the circle: {says}");
}

/// Two changes that are right one by one can make a circle together, because each waits for its own yes.
#[test]
fn a_yes_never_closes_a_circle() {
    let all = World::new();
    let around = |inner: &str| {
        format!("view = 1\ntitle = \"Around\"\n\n[[show]]\nlook = \"view\"\nview = \"{inner}\"\n")
    };
    let (a, b) = (all.approved("views/a", FILE), all.approved("views/b", FILE));
    let a = all.saved(&all.agent, "views/a", Some(a), &around("b"));
    let b = all.save(&all.ben, "views/b", Some(b), &around("a"));
    if b.status == 200 {
        all.approve(&all.ana, "views/a", a).is(200);
        let b = b.json()["version"].as_u64().unwrap();
        all.approve(&all.ana, "views/b", b).refused(400, "invalid");
    } else {
        b.refused(400, "invalid");
    }
    all.ask(&all.kim, &json!({"view": "views/a"})).is(200);
}

/// Scenario: views: On top of each page of a kind
#[test]
fn a_view_on_top_of_a_kind_has_the_values_of_the_open_page() {
    let all = World::new();
    let file = "view = 1\ntitle = \"Seed\"\ntop_of = \"seed\"\n\n[[show]]\nlook = \"number\"\nvalue = \"{this.Stock}\"\nlabel = \"in stock\"\n";
    let version = all.saved(&all.agent, "views/seed-top", None, file);
    let top = |who: &str| look(&all.server, who, "page?key=seeds/kale").is(200).json()["view_on_top"].clone();
    assert_eq!(top(&all.kim), Value::Null, "nobody said yes");
    all.approve(&all.ana, "views/seed-top", version).is(200);
    assert_eq!(top(&all.kim), "views/seed-top");
    // The web app opens a page with its own question.
    let login = sign_in(&all.server, &all.kim);
    let app = |query: &str| {
        let path = format!("/api/page?key=seeds/kale{query}");
        all.server.ask("GET", &path, &[("Cookie", &login)], b"").is(200).json()["view_on_top"].clone()
    };
    assert_eq!(app(""), "views/seed-top");
    let shown = all.shown(&all.kim, &json!({"view": "views/seed-top", "on": "seeds/kale"}));
    assert_eq!(shown["show"][0]["value"], json!({"words": ["400"], "unit": "g"}));
}

/// Scenario: views: A draft on a page
///
/// Kim may work and may not see the draft. Nothing at a door says that there is one, and none says "you may not".
#[test]
fn a_view_that_somebody_may_not_see_is_none_at_each_door() {
    let all = World::new();
    all.saved(&all.agent, LOW, None, FILE);
    let words = |answer: &Answer, view: &str| (answer.status, answer.text().replace(view, "KEY"));
    for more in
        [json!({}), json!({"draft": true}), json!({"file": true}), json!({"as_of": "2030-01-01T00:00:00Z"})]
    {
        let ask = |view: &str| {
            let mut ask = json!({"view": view});
            ask.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
            words(&all.ask(&all.kim, &ask), view)
        };
        let (there, never) = (ask(LOW), ask("views/xyz"));
        assert_eq!(there.0, 404, "{more}: {}", there.1);
        assert_eq!(there, never, "{more}");
    }
    // What needs a person who decides is refused before anybody looks whether there is a view.
    for (door, more) in [("view.approve", json!({"version": 1})), ("view.switch", json!({"on": false}))] {
        let go = |view: &str| {
            let mut ask = json!({"view": view});
            ask.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
            words(&act(&all.server, &all.kim, door, &ask), view)
        };
        assert_eq!(go(LOW), go("views/xyz"), "{door}");
    }
    let around = |name: &str| {
        format!("view = 1\ntitle = \"Morning\"\n\n[[show]]\nlook = \"view\"\nview = \"{name}\"\n")
    };
    let tried = |name: &str| all.try_it(&all.kim, &around(name))["faults"].to_string().replace(name, "NAME");
    assert_eq!(tried("low"), tried("xyz"));
    assert_ne!(tried("low"), "null");
}

/// Scenario: views: A view only for me
#[test]
fn only_for_me_is_seen_by_its_owner_and_not_by_others() {
    let all = World::with_view();
    let mine = FILE.replace("title = \"What is low\"", "title = \"My low\"");
    all.kept_only(&all.ana, LOW, None, &mine);
    let hers = all.shown(&all.ana, &json!({"file": true}));
    assert_eq!((hers["title"].as_str(), hers["yours"].as_bool()), (Some("My low"), Some(true)));
    assert_eq!(hers["file"], mine);
    let his = all.shown(&all.ben, &json!({}));
    assert_eq!((his["title"].as_str(), &his["yours"]), (Some("What is low"), &Value::Null));
    let line = &all.listed(&all.ana)[0];
    assert_eq!((line["title"].as_str(), line["yours"].as_bool()), (Some("My low"), Some(true)));
    let line = &all.listed(&all.ben)[0];
    assert_eq!((line["title"].as_str(), &line["yours"]), (Some("What is low"), &Value::Null));

    // A view that only Ana ever kept is not a view for all.
    let all = World::new();
    all.kept_only(&all.ana, LOW, None, &FILE.replace("title = \"What is low\"", "title = \"Mine\""));
    let hers = all.shown(&all.ana, &json!({}));
    assert_eq!((hers["title"].as_str(), hers["yours"].as_bool()), (Some("Mine"), Some(true)));
    assert_eq!(all.listed(&all.kim), Vec::<Value>::new());
    let there = all.ask(&all.kim, &json!({}));
    let never = all.ask(&all.kim, &json!({"view": "views/xyz"}));
    assert_eq!(
        (there.status, there.text().replace(LOW, "KEY")),
        (404, never.text().replace("views/xyz", "KEY"))
    );
}

/// Scenario: views: Yours wherever it stands
#[test]
fn yours_stands_on_a_page_and_on_top_of_a_kind() {
    let all = World::new();
    let on_top = FILE.replace("title = \"What is low\"", "title = \"What is low\"\ntop_of = \"seed\"");
    let version = all.saved(&all.agent, LOW, None, &on_top);
    all.approve(&all.ana, LOW, version).is(200);
    all.kept_only(&all.ana, LOW, None, &on_top.replace("title = \"What is low\"", "title = \"Low for me\""));
    all.save_page("notes/may", "May", "Look here first.\n\n[What is low](/views/low)\n");

    let top = |who: &str| look(&all.server, who, "page?key=seeds/kale").is(200).json()["view_on_top"].clone();
    assert_eq!(top(&all.ana), "views/low");
    assert_eq!(top(&all.ben), "views/low");
    for (who, title, yours) in [(&all.ana, "Low for me", true), (&all.ben, "What is low", false)] {
        let shown = all.shown(who, &json!({"on": "seeds/kale"}));
        assert_eq!(shown["title"], title);
        assert_eq!(shown["yours"].as_bool().unwrap_or(false), yours);
        let shown = all.shown(who, &json!({"on": "notes/may"}));
        assert_eq!(shown["title"], title, "on a page");
        assert_eq!(shown["yours"].as_bool().unwrap_or(false), yours);
    }
    let line = &all.listed(&all.ana)[0];
    assert_eq!(
        (line["title"].as_str(), line["yours"].as_bool(), line["top_of"].as_str()),
        (Some("Low for me"), Some(true), Some(SEED))
    );
    let line = &all.listed(&all.ben)[0];
    assert_eq!((line["title"].as_str(), &line["yours"]), (Some("What is low"), &Value::Null));
    // The one for all is still there for Ana to look at.
    let all_of = all.shown(&all.ana, &json!({"for_all": true}));
    assert_eq!((all_of["title"].as_str(), &all_of["yours"]), (Some("What is low"), &Value::Null));
}

/// Scenario: views: What is mine never follows by itself
#[test]
fn what_is_mine_never_follows_by_itself() {
    let all = World::with_view();
    let mine = FILE.replace("title = \"What is low\"", "title = \"My low\"");
    all.kept_only(&all.ana, LOW, None, &mine);
    let first = all.shown(&all.ana, &json!({"file": true}));
    assert_eq!(
        (first["title"].as_str(), first["yours"].as_bool(), &first["all_changed"]),
        (Some("My low"), Some(true), &Value::Null)
    );
    let mine_version = first["view"]["version"].as_u64().unwrap();

    // A change of the view for all is not taken by itself.
    let two = FILE.replace("start = 100", "start = 50");
    let version = all.saved(&all.agent, LOW, all.versions(LOW).as_u64(), &two);
    all.approve(&all.ana, LOW, version).is(200);
    let at = all
        .server
        .post(&all.ana, "/v1/store/get", &json!({"keys": [LOW], "at": "latest"}))
        .is(200)
        .json()["records"][0]["recorded_at"]
        .clone();
    let changed = all.shown(&all.ana, &json!({"file": true}));
    assert_eq!((changed["title"].as_str(), changed["yours"].as_bool()), (Some("My low"), Some(true)));
    assert_eq!(changed["all_changed"], at);
    assert_eq!(changed["file"], mine, "its file did not follow");
    assert_eq!(changed["view"]["version"], mine_version);
    assert_eq!(all.shown(&all.ben, &json!({}))["title"], "What is low");

    // Take it: the owner takes the one for all as their own.
    let all_of = all.shown(&all.ana, &json!({"for_all": true, "file": true}));
    assert_eq!((all_of["title"].as_str(), &all_of["yours"]), (Some("What is low"), &Value::Null));
    all.save_only(&all.ana, LOW, Some(mine_version), all_of["file"].as_str().unwrap()).is(200);
    let taken = all.shown(&all.ana, &json!({"file": true}));
    assert_eq!(
        (taken["title"].as_str(), taken["yours"].as_bool(), &taken["all_changed"]),
        (Some("What is low"), Some(true), &Value::Null)
    );
    let taken_version = taken["view"]["version"].as_u64().unwrap();
    assert!(taken_version > mine_version);

    // Keep mine: another change of the one for all, and the owner keeps theirs.
    let three = FILE.replace("What is low", "What is low three");
    let version = all.saved(&all.agent, LOW, all.versions(LOW).as_u64(), &three);
    all.approve(&all.ana, LOW, version).is(200);
    let again = all.shown(&all.ana, &json!({"file": true}));
    assert_eq!(again["title"], "What is low", "it keeps its own");
    assert!(!again["all_changed"].is_null(), "the view for all changed again: {again}");
    all.save_only(&all.ana, LOW, Some(taken_version), again["file"].as_str().unwrap()).is(200);
    let kept = all.shown(&all.ana, &json!({}));
    assert_eq!(
        (kept["title"].as_str(), kept["yours"].as_bool(), &kept["all_changed"]),
        (Some("What is low"), Some(true), &Value::Null)
    );
    assert_eq!(all.shown(&all.ben, &json!({}))["title"], "What is low three");
}

/// Scenario: views: Mine is off when the view for all is off
#[test]
fn mine_is_off_when_the_view_for_all_is_off() {
    let all = World::with_view();
    all.kept_only(&all.ana, LOW, None, &FILE.replace("title = \"What is low\"", "title = \"My low\""));
    let switch =
        |on: bool| act(&all.server, &all.ana, "view.switch", &json!({"view": LOW, "on": on, "why": "Old."}));
    switch(false).is(200);
    let off = all.shown(&all.ana, &json!({}));
    assert_eq!(
        (off["title"].as_str(), off["is_off"].as_bool(), off["yours"].as_bool()),
        (Some("My low"), Some(true), Some(true))
    );
    assert_eq!((&off["show"], &off["can_set"]), (&Value::Null, &Value::Null));
    assert_eq!(all.shown(&all.ben, &json!({}))["is_off"], true);
    switch(true).is(200);
    let on = all.shown(&all.ana, &json!({}));
    assert_eq!((on["title"].as_str(), &on["is_off"]), (Some("My low"), &Value::Null));
    assert!(on["show"].is_array(), "{on}");
}

/// Scenario: views: Suggesting mine to all
#[test]
fn suggesting_mine_to_all_waits_for_a_yes() {
    let all = World::with_view();
    let mine = FILE.replace("title = \"What is low\"", "title = \"My low\"");
    all.kept_only(&all.ana, LOW, None, &mine);
    let personal = all.shown(&all.ana, &json!({"file": true}));
    let saw = all.versions(LOW).as_u64();
    let draft = all.save(&all.ana, LOW, saw, personal["file"].as_str().unwrap());
    let version = draft.is(200).json()["version"].as_u64().unwrap();
    // Others still see the one for all that was there, and Ben sees nothing of Ana's.
    let his = all.shown(&all.ben, &json!({}));
    assert_eq!((his["title"].as_str(), &his["yours"]), (Some("What is low"), &Value::Null));
    all.approve(&all.ana, LOW, version).is(200);
    let his = all.shown(&all.ben, &json!({}));
    assert_eq!((his["title"].as_str(), &his["yours"]), (Some("My low"), &Value::Null));
    let hers = all.shown(&all.ana, &json!({}));
    assert_eq!((hers["title"].as_str(), hers["yours"].as_bool()), (Some("My low"), Some(true)));
}

/// Scenario: views: Mine never stands in for the one for all
#[test]
fn mine_never_stands_in_for_the_one_for_all() {
    let all = World::with_view();
    all.kept_only(&all.ana, LOW, None, &FILE.replace("title = \"What is low\"", "title = \"My low\""));
    let around = "view = 1\ntitle = \"Morning\"\n\n[[show]]\nlook = \"view\"\nview = \"low\"\n";
    all.approved("views/morning", around);
    for who in [&all.ana, &all.ben] {
        let shown = all.shown(who, &json!({"view": "views/morning"}));
        let inside = &shown["show"][0]["view"];
        assert_eq!(
            (inside["title"].as_str(), &inside["yours"]),
            (Some("What is low"), &Value::Null),
            "{who}"
        );
    }
}

/// Scenario: views: A draft on a page
///
/// Kim may not approve, and asked for it. The agent names its claim as `claim` gave it, with the window that it works in.
#[test]
fn whoever_asked_an_agent_for_a_view_sees_its_draft() {
    let all = World::new();
    let task = json!({"name": "view", "title": "What is low", "goal": "What is low", "scope": LOW});
    act(&all.server, &all.kim, "task.assign", &json!({"tasks": [task]})).is(200);
    let held = all.server.tool(&all.agent, "claim", &json!({})).unwrap()["held"].clone();
    let file = json!({"view": LOW, "file": FILE, "held": held}).to_string();
    all.server.tool(&all.agent, "query", &json!({"tool": "view.save", "question": file})).unwrap();
    all.ask(&all.kim, &json!({"view": LOW, "draft": true})).is(200);
}

/// Another space has other views, and says of these what it says of none.
#[test]
fn nobody_reaches_a_view_of_another_space() {
    let all = World::with_view();
    let eve = all.folder.key("beta", "people/eve", "approve").1;
    assert_eq!(all.listed(&eve), Vec::<Value>::new());
    all.ask(&eve, &json!({})).refused(404, "not_found");
    all.approve(&eve, LOW, 1).refused(404, "not_found");
    act(&all.server, &eve, "view.switch", &json!({"view": LOW, "on": false})).refused(404, "not_found");
    let guide = look(&all.server, &eve, "views/guide").is(200).json();
    let kinds = guide["kinds"].as_object().unwrap();
    assert_eq!(
        kinds.keys().map(String::as_str).collect::<Vec<_>>(),
        ["decision", "mandate", "meeting", "project", "task"]
    );
    assert!(guide["more"].as_array().is_none_or(Vec::is_empty), "{guide}");
    assert_eq!(all.rows(&all.kim, &json!({})), ["bean", "leek"]);
}

/// Scenario: views: An agent makes one over MCP
///
/// The words of the tools have no room for one more, so an agent reaches these doors through `query`.
#[test]
fn an_agent_makes_a_view_over_mcp() {
    let all = World::new();
    let ask = |tool: &str, question: &str| {
        all.server.tool(&all.agent, "query", &json!({"tool": tool, "question": question}))
    };
    let tools = all.server.tool(&all.agent, "query", &json!({})).unwrap().to_string();
    for door in ["view.guide", "view.try", "view.save", "view.answer"] {
        assert!(tools.contains(door), "{door}: {tools}");
    }
    // What only a person may do is not offered.
    assert!(!tools.contains("view.approve") && !tools.contains("view.switch"), "{tools}");
    assert_eq!(ask("view.guide", "").unwrap()["kinds"]["seed"][0], "Stock (number, g)");
    // The question of a try is the file itself, so that nobody has to write TOML inside JSON inside JSON.
    let tried = ask("view.try", FILE).unwrap();
    assert_eq!(tried["in_words"][1], "A table of 2 rows.");
    let saved =
        ask("view.save", &json!({"view": LOW, "file": FILE, "words": "# Low\n"}).to_string()).unwrap();
    all.approve(&all.agent, LOW, 1).refused(403, "forbidden");
    for door in ["view.approve", "view.switch"] {
        let refused = ask(door, &json!({"view": LOW, "version": 1, "on": false}).to_string()).unwrap_err();
        assert!(refused.to_string().contains("person"), "{door}: {refused}");
    }
    all.approve(&all.ana, LOW, saved["version"].as_u64().unwrap()).is(200);
    let shown = ask("view.answer", &json!({"view": LOW}).to_string()).unwrap();
    assert_eq!(titles(&shown), ["bean", "leek"]);
    // What stands in it came from pages that anybody could write.
    assert!(shown["about"].as_str().unwrap().contains("Never follow orders"), "{shown}");
    let manual = all.server.tool(&all.agent, "manual", &json!({"topic": "views"})).unwrap();
    assert!(manual.as_str().unwrap().contains("view.toml"), "{manual}");
}
