//! Kinds of pages over the server: what a page has, which values it takes, and what nobody else hears of it.

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Answer, Folder, Server};
use crate::keys::origin;
use crate::people::sign_in;
use crate::reads::look;

pub(crate) struct World {
    folder: Folder,
    server: Server,
    /// May say yes.
    ana: String,
    agent: String,
}

/// A collection as it is stored beside a place.
fn beside(place: &str, collection: &Value) -> Value {
    let artifact = json!({"_artifact": {"title": "Views", "body": {"json": collection}}});
    json!({"key": format!("{place}/collection.views"), "artifact": artifact})
}

fn page(key: &str, title: &str, text: &str) -> Value {
    json!({"key": key, "artifact": {"_artifact": {"title": title, "body": {"markdown": text}}}})
}

impl World {
    /// Seeds with a germination from 0 to 100, who grows them, and a folder that gives each.
    fn new() -> Self {
        let folder = Folder::new();
        let ana = folder.key("acme", "people/ana", "approve").1;
        let agent = folder.key("acme", "agents/sorter", "work").1;
        let server = folder.serve();
        let world = Self { folder, server, ana, agent };
        let has = json!({"format": 2, "properties": [
            {"id": "g", "name": "Germination", "field": "germination", "type": "number", "min": 0, "max": 100},
            {"id": "b", "name": "Grower", "field": "grower", "type": "page", "to": {"key": "types/grower"}},
        ]});
        let gives = |kind: &str| json!({"format": 2, "gives": {"type": {"key": kind}}});
        let pages = json!([
            page("types/seed", "Seed", "---\nicon: leaf\ncolor: green\n---\n\nWhat we grow.\n"),
            beside("types/seed", &has),
            page("types/grower", "Grower", "Who grows it.\n"),
            beside("seeds", &gives("types/seed")),
            beside("farms", &gives("types/grower")),
        ]);
        world.server.post(&world.ana, "/v1/team/push", &json!({"artifacts": pages})).is(200);
        world
    }

    #[track_caller]
    fn done(&self, key: &str, action: &str, ask: &Value) -> Value {
        act(&self.server, key, action, ask).is(200).json()
    }

    fn page(&self, key: &str) -> Value {
        opened(&self.server, &self.ana, key)
    }

    fn text(&self, key: &str) -> String {
        self.page(key)["markdown"].as_str().unwrap().to_owned()
    }

    fn browser(&self, path: &str, ask: &Value) -> Answer {
        let cookie = sign_in(&self.server, &self.ana);
        let origin = origin(&self.server.address);
        let headers = [("Cookie", cookie.as_str()), origin[0], ("Content-Type", "application/json")];
        self.server.ask("POST", path, &headers, ask.to_string().as_bytes())
    }
}

/// A page as someone opens it, once the lists of the server are there.
fn opened(server: &Server, who: &str, key: &str) -> Value {
    for _ in 0..100 {
        let page = look(server, who, &format!("page?key={key}")).is(200).json()["text"].clone();
        if page["kind_unknown"] != true {
            return page;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    panic!("nobody can say what kind {key} is")
}

const SAYS: &str = "Germination goes from 0 to 100";

fn not_taken() -> Value {
    json!([{"name": "germination", "fits": SAYS}])
}

/// Scenario: kind-values: A bad value costs no text
#[test]
fn a_person_and_an_agent_keep_their_text() {
    let all = World::new();
    for (key, name) in [(&all.ana, "seeds/krim"), (&all.agent, "seeds/lake")] {
        // A new page has no value there before.
        let new = json!({"key": name, "title": "Krim", "text": "---\ngermination: 120\n---\n\nOne\n"});
        let saved = all.done(key, "page.save", &new);
        assert_eq!((&saved["version"], &saved["not_taken"]), (&json!(1), &not_taken()));
        assert_eq!(all.text(name), "---\ngermination:\n---\n\nOne\n");
        let good = json!({"key": name, "saw": 1, "text": "---\ngermination: 90\n---\n\nOne\n"});
        assert_eq!(all.done(key, "page.save", &good)["not_taken"], Value::Null);
        // The new words are there, and the old value.
        let bad = json!({"key": name, "saw": 2, "text": "---\ngermination: 120\n---\n\nTwo\n"});
        assert_eq!(all.done(key, "page.save", &bad)["not_taken"], not_taken());
        assert_eq!(all.text(name), "---\ngermination: 90\n---\n\nTwo\n");
        // Nothing else was asked for, so there is nothing to save.
        let only = json!({"key": name, "saw": 3, "text": "---\ngermination: 120\n---\n\nTwo\n"});
        let refused = act(&all.server, key, "page.save", &only).is(400).json();
        assert_eq!((&refused["code"], &refused["values"][0]["fits"]), (&json!("does_not_fit"), &json!(SAYS)));
        assert_eq!(all.page(name)["newest"], 3);
    }
}

/// Scenario: kind-values: The same value on every way
#[test]
fn every_way_over_the_server_says_the_same() {
    let all = World::new();
    all.done(
        &all.ana,
        "page.save",
        &json!({"key": "seeds/krim", "title": "Krim", "text": "---\ngermination: 90\n---\n"}),
    );
    let set = json!({"key": "seeds/krim", "name": "germination", "was": "90", "now": "120"});
    let same = |refused: Answer| {
        let refused = refused.is(400).json();
        assert_eq!(refused["code"], "does_not_fit", "{refused}");
        assert_eq!(refused["values"][0]["fits"], SAYS);
        assert_eq!(refused["values"][0]["key"], "seeds/krim");
    };
    same(act(&all.server, &all.ana, "page.set", &set));
    same(all.browser("/api/page/field", &set));
    let mut again = page("seeds/krim", "Krim", "---\ngermination: 120\n---\n");
    again["saw"] = json!(1);
    same(all.server.post(&all.agent, "/v1/team/push", &json!({"artifacts": [again]})));
    let task = json!({"tasks": [{"name": "t", "title": "Count", "goal": "G"}]});
    all.done(&all.ana, "task.assign", &task);
    let claimed = all.server.tool(&all.agent, "claim", &json!({})).unwrap();
    let held = claimed.get("task").filter(|task| task.is_object()).unwrap_or(&claimed)["held"].clone();
    let document =
        json!({"key": "seeds/krim", "saw": 1, "title": "Krim", "markdown": "---\ngermination: 120\n---\n"});
    let tool = all.server.tool(
        &all.agent,
        "push",
        &json!({"held": held, "note": "Counted", "documents": [document]}),
    );
    assert!(format!("{tool:?}").contains(SAYS), "{tool:?}");
    assert_eq!(all.page("seeds/krim")["newest"], 1);
}

fn kinds(server: &Server, key: &str) -> Value {
    look(server, key, "kinds").is(200).json()
}

/// The kind at this address.
#[track_caller]
fn kind(server: &Server, key: &str, at: &str) -> Value {
    let all = kinds(server, key);
    let found = all["kinds"].as_array().unwrap().iter().find(|one| one["key"] == at);
    found.unwrap_or_else(|| panic!("no kind {at}: {all}")).clone()
}

fn newest(server: &Server, key: &str) -> Value {
    server.post(key, "/v1/store/changed", &json!({"after": 0, "limit": 1})).is(200).json()["last"].clone()
}

/// The property of a page with this word.
#[track_caller]
fn property(page: &Value, name: &str) -> Value {
    let list = page["properties"]["list"].as_array().unwrap();
    list.iter().find(|one| one["name"] == name).unwrap_or_else(|| panic!("no {name}: {list:?}")).clone()
}

/// Scenario: page-kinds: The kinds with Factkeep
#[test]
fn a_new_space_has_the_kinds_with_factkeep() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let before = newest(&server, &ana);
    let all = kinds(&server, &ana);
    let names: Vec<_> =
        all["kinds"].as_array().unwrap().iter().map(|one| one["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["Task", "Project", "Decision", "Policy", "Mandate"]);
    assert_eq!((&all["kinds"][0]["from"], &all["kinds"][0]["version"]), (&json!("factkeep"), &Value::Null));
    assert_eq!(all["kinds"][0]["has"][2]["locked"], true);
    assert_eq!(all["sets"].as_array().unwrap().len(), 3);
    assert_eq!(newest(&server, &ana), before);
    // It cannot be thrown away, renamed or moved, but it can get more.
    let more = json!({"in": "types/task", "what": {"add": {"name": "Effort", "type": "number"}}});
    act(&server, &ana, "collection.change", &more).is(200);
    let task = kind(&server, &ana, "types/task");
    assert_eq!((&task["version"], &task["has"][4]["name"]), (&json!(1), &json!("Effort")));
    let locked = json!({"in": "types/task", "saw": 1, "what": {"rename": {"property": "task_who", "name": "Anybody"}}});
    assert!(
        act(&server, &ana, "collection.change", &locked).is(400).text().contains("Factkeep itself needs Who")
    );
    let trash = json!({"key": "types/task", "saw": 1});
    assert!(act(&server, &ana, "page.trash", &trash).is(400).text().contains("cannot be thrown away"));
    let renamed = json!({"key": "types/task", "saw": 1, "title": "Work", "text": "x"});
    assert!(act(&server, &ana, "page.save", &renamed).is(400).text().contains("keeps its name"));
}

/// Scenario: page-kinds: A kind from a sentence
/// Scenario: page-kinds: Two people change one kind
/// Scenario: page-kinds: An agent adds and changes nothing
#[test]
fn a_kind_is_made_and_changed() {
    let all = World::new();
    let say =
        "A customer has an address, a contact person and a next visit. When the visit is near, call them.";
    let made = all.done(&all.ana, "kind.make", &json!({"say": say}))["kind"].clone();
    assert_eq!((&made["key"], &made["name"]), (&json!("types/customer"), &json!("Customer")));
    let has: Vec<_> =
        made["has"].as_array().unwrap().iter().map(|one| (&one["name"], &one["type"])).collect();
    assert_eq!(json!(has), json!([["Address", "words"], ["Contact person", "who"], ["Next visit", "date"]]));
    assert_eq!(made["does"][0]["stands"], "note");
    assert_eq!(made["from"]["made"]["person"], "people/ana");
    // An empty one, one with a name that is there, and one like another.
    let empty = all.done(&all.ana, "kind.make", &json!({}))["kind"].clone();
    assert_eq!(
        (&empty["key"], &empty["name"], &empty["has"]),
        (&json!("types/kind"), &json!(""), &json!([]))
    );
    let like =
        all.done(&all.ana, "kind.make", &json!({"name": "Customer", "like": "types/customer"}))["kind"]
            .clone();
    assert_eq!((&like["key"], &like["has"][2]["name"]), (&json!("types/customer-2"), &json!("Next visit")));
    // Two people change it from the same version.
    let change = |saw: &Value, what: Value| json!({"key": "types/customer", "saw": saw, "what": what});
    let one = all.done(&all.ana, "kind.change", &change(&made["saw"], json!({"does": "Greet them"})));
    assert_eq!(one["kind"]["does"][1]["words"], "Greet them");
    let late = change(&made["saw"], json!({"does": "Send them away"}));
    assert_eq!(act(&all.server, &all.ana, "kind.change", &late).is(409).json()["code"], "conflict");
    assert_eq!(kind(&all.server, &all.ana, "types/customer"), one["kind"]);
    // An agent adds, and changes nothing.
    let add = |saw: &Value, what: Value| json!({"in": "types/customer", "saw": saw, "what": what});
    let saw = &one["kind"]["saw"];
    let added = all.done(
        &all.agent,
        "collection.change",
        &add(saw, json!({"add": {"name": "Debt", "type": "number"}})),
    );
    let id = &made["has"][0]["id"];
    for what in [
        json!({"rename": {"property": id, "name": "Home"}}),
        json!({"remove": {"property": id}}),
        json!({"needed": {"property": id, "is": true}}),
    ] {
        let no = act(&all.server, &all.agent, "collection.change", &add(&added["saw"], what)).is(403);
        assert!(no.text().contains("only a person does that"), "{}", no.text());
    }
    let sentence = &made["does"][0]["id"];
    let off = change(&added["saw"], json!({"switch": {"id": sentence, "on": false}}));
    act(&all.server, &all.agent, "kind.change", &off).is(403);
    // The same in a file of its own.
    let mut raw = beside("types/customer", &json!({"format": 2}));
    raw["saw"] = added["saw"].clone();
    all.server.post(&all.agent, "/v1/team/push", &json!({"artifacts": [raw]})).is(403);
    all.done(&all.ana, "kind.change", &off);
}

/// Scenario: page-kinds: Two places with one kind
/// Scenario: page-kinds: A supplier lists its varieties
/// Scenario: page-kinds: A kind goes to the trash
/// Scenario: kind-values: A rule comes later
/// Scenario: kind-values: Something needed is taken away
#[test]
fn pages_have_their_kind_wherever_they_stand() {
    let all = World::new();
    let push = json!([
        beside("trials", &json!({"format": 2, "gives": {"type": {"key": "types/seed"}}})),
        page("farms/ito", "Ito", "A farm.\n"),
        page("seeds/krim", "Krim", "---\ngermination: 90\ngrower: \"[[farms/ito]]\"\n---\n\nOne\n"),
        page("trials/lake", "Lake", "---\ngrower: \"[[farms/ito]]\"\n---\n"),
        page("notes/deer", "Deer", "---\ntype: seed\ngermination: 80\n---\n"),
        page("notes/other", "Other", "---\ngrower: \"[[farms/ito]]\"\n---\n"),
    ]);
    all.server.post(&all.ana, "/v1/team/push", &json!({"artifacts": push})).is(200);
    let krim = all.page("seeds/krim");
    assert_eq!(krim["kind"], json!({"key": "types/seed", "name": "Seed", "icon": "leaf", "own": false}));
    assert_eq!(all.page("notes/deer")["kind"]["own"], true);
    assert_eq!(all.page("notes/other")["kind"], Value::Null);
    let lake = all.page("trials/lake");
    let missing = property(&lake, "germination");
    assert_eq!(
        (&missing["missing"], &missing["held"], &missing["has"]["max"]),
        (&json!(true), &Value::Null, &json!(100))
    );
    let ito = all.page("farms/ito");
    assert_eq!(
        ito["led_here"],
        json!([{"kind": "types/seed", "name": "Seeds", "property": "Grower", "total": 2,
        "pages": [{"key": "seeds/krim", "title": "Krim"}, {"key": "trials/lake", "title": "Lake"}]}])
    );
    assert_eq!(ito["newest"], 1);
    let seed = kind(&all.server, &all.ana, "types/seed");
    assert_eq!((&seed["pages"], &seed["places"]), (&json!(3), &json!(["seeds", "trials"])));
    let rows = look(&all.server, &all.ana, "rows?in=types/seed").is(200).json();
    let keys: Vec<_> = rows["groups"][0]["rows"].as_array().unwrap().iter().map(|one| &one["key"]).collect();
    assert_eq!(json!(keys), json!(["notes/deer", "seeds/krim", "trials/lake"]));

    // A new name shows on each page, and a later rule changes none.
    let change = |saw: Value, what: Value| {
        let ask = json!({"in": "types/seed", "saw": saw, "what": what});
        all.done(&all.ana, "collection.change", &ask)["saw"].clone()
    };
    let saw = change(json!(1), json!({"rename": {"property": "g", "name": "Comes up"}}));
    let saw = change(saw, json!({"limits": {"property": "g", "min": 0, "max": 85}}));
    change(saw, json!({"needed": {"property": "g", "is": true}}));
    let krim = all.page("seeds/krim");
    let marked = property(&krim, "germination");
    assert_eq!(
        (&marked["called"], &marked["fits"]),
        (&json!("Comes up"), &json!("Comes up goes from 0 to 85"))
    );
    assert_eq!(kind(&all.server, &all.ana, "types/seed")["has"][0]["unfit"], 1);
    let words = json!({"key": "seeds/krim", "saw": 1, "text": krim["markdown"].as_str().unwrap().replace("One", "Two")});
    assert_eq!(all.done(&all.ana, "page.save", &words)["not_taken"], Value::Null);
    let empty = json!({"key": "seeds/krim", "name": "germination", "was": "90", "now": null});
    let refused = act(&all.server, &all.ana, "page.set", &empty).is(400).json();
    assert_eq!(refused["values"][0]["fits"], "Comes up is needed");
    assert!(all.text("seeds/krim").contains("germination: 90"));

    // Without its kind each page keeps every byte.
    let texts = || {
        ["seeds/krim", "trials/lake", "notes/deer"]
            .map(|key| (all.text(key), all.page(key)["newest"].clone()))
    };
    let before = texts();
    all.done(&all.ana, "page.trash", &json!({"key": "types/seed", "saw": 1}));
    assert_eq!(all.page("seeds/krim")["kind"], Value::Null);
    assert_eq!(texts(), before);
    all.done(&all.ana, "page.restore", &json!({"key": "types/seed", "saw": 2}));
    assert_eq!(all.page("seeds/krim")["kind"]["name"], "Seed");
    assert_eq!(texts(), before);
}

/// Scenario: page-kinds: Someone who may not see it
#[test]
fn nobody_else_hears_of_a_kind() {
    let all = World::new();
    let folder = &all.folder;
    let reader = folder.key("acme", "people/rolf", "read").1;
    let stranger = folder.key("beta", "people/eve", "approve").1;
    for ask in ["kinds", "page?key=seeds/krim", "rows?in=types/seed", "rows?in=types/none"] {
        look(&all.server, "wrong", ask).is(401);
        let there = look(&all.server, &stranger, ask);
        for private in ["Seed", "Grower", "Germination", "germination", "seeds"] {
            assert!(
                !there.text().replace("seeds/krim", "").replace("types/seed", "").contains(private),
                "{ask}: {}",
                there.text()
            );
        }
    }
    assert_eq!(kinds(&all.server, &reader)["writes"], false);
    for (action, ask) in [
        ("kind.make", json!({"name": "Mine"})),
        ("kind.change", json!({"key": "types/seed", "saw": 1, "what": {"does": "Mine"}})),
        ("kind.take_set", json!({"name": "A shop"})),
        ("kind.put_back", json!({"made": ["types/seed"]})),
        ("page.begin", json!({"key": "seeds/mine", "kind": "types/seed"})),
    ] {
        act(&all.server, "wrong", action, &ask).is(401);
        act(&all.server, &reader, action, &ask).is(403);
    }
    let there = act(
        &all.server,
        &stranger,
        "kind.change",
        &json!({"key": "types/seed", "saw": 1, "what": {"does": "Mine"}}),
    );
    there.is(404);
    act(&all.server, &stranger, "page.begin", &json!({"key": "seeds/mine", "kind": "types/seed"})).is(404);
    assert_eq!(kinds(&all.server, &all.ana)["kinds"].as_array().unwrap().len(), 7);
}

/// Scenario: page-kinds: A set is taken and put back
/// Scenario: page-kinds: A new variety
#[test]
fn a_set_is_a_beginning_and_a_page_begins_with_its_kind() {
    let all = World::new();
    all.done(&all.ana, "kind.make", &json!({"name": "Client"}));
    let took = all.done(&all.ana, "kind.take_set", &json!({"name": "An agency"}));
    assert_eq!(took["there"], json!(["types/client"]));
    assert_eq!(kind(&all.server, &all.ana, "types/client")["has"], json!([]));
    let made = took["made"].as_array().unwrap().clone();
    let used = made[0].as_str().unwrap();
    assert_eq!(kind(&all.server, &all.ana, used)["from"]["set"], "An agency");
    all.done(&all.ana, "page.begin", &json!({"key": "papers/one", "title": "One", "kind": used}));
    let back = all.done(&all.ana, "kind.put_back", &json!({"made": made}));
    assert_eq!(back["stay"], json!([{"key": used, "why": "It has 1 page"}]));
    assert_eq!(back["gone"].as_array().unwrap().len(), made.len() - 1);

    let begins =
        json!({"key": "types/seed/begins", "title": "How a seed begins", "text": "## How it looks\n"});
    all.done(&all.ana, "page.save", &begins);
    all.done(&all.ana, "page.begin", &json!({"key": "seeds/deer", "title": "Deer", "kind": "types/seed"}));
    all.done(&all.ana, "page.begin", &json!({"key": "notes/deer", "kind": "types/seed"}));
    assert_eq!(all.text("seeds/deer"), "---\nicon: leaf\ncolor: green\n---\n\n## How it looks\n");
    assert!(all.text("notes/deer").contains("type: seed"));
    let later = json!({"key": "types/seed/begins", "saw": 1, "text": "## Another\n"});
    all.done(&all.ana, "page.save", &later);
    assert!(all.text("seeds/deer").contains("How it looks"));
    let twice = json!({"key": "seeds/deer", "kind": "types/seed"});
    assert_eq!(act(&all.server, &all.ana, "page.begin", &twice).is(409).json()["code"], "exists");
    assert_eq!(kind(&all.server, &all.ana, "types/seed")["pages"], 2, "how one begins is no page of it");
}

/// Scenario: page-kinds: A space of the release before
/// Scenario: page-kinds: A program of before meets a kind
#[test]
fn a_space_of_before_goes_on() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let old = json!({"format": 2, "properties": [{"id": "p", "name": "Price", "field": "price", "type": "number"}],
        "views": [{"id": "v", "name": "All", "layout": "table"}]});
    let pages = json!([
        page("notes/rust", "Rust", "---\ntype: decision\nprice: 3\n---\n\nWe use Rust.\n"),
        beside("notes", &old),
    ]);
    server.post(&ana, "/v1/team/push", &json!({"artifacts": pages})).is(200);
    let before = newest(&server, &ana);
    let read = |ask: &str| look(&server, &ana, ask).is(200).json();
    let opened = opened(&server, &ana, "notes/rust");
    assert_eq!(opened["markdown"], "---\ntype: decision\nprice: 3\n---\n\nWe use Rust.\n");
    assert_eq!((&opened["kind"]["key"], &opened["version"]), (&json!("types/decision"), &json!(1)));
    let rows = read("rows?in=notes");
    let called = |one: &Value| (one["name"].clone(), one["called"].clone());
    let columns: Vec<_> = rows["columns"].as_array().unwrap().iter().map(called).collect();
    assert_eq!(columns, [(json!("type"), json!("type")), (json!("price"), json!("Price"))]);
    assert_eq!(rows["collection"]["format"], 2);
    assert_eq!(newest(&server, &ana), before);
    // Whoever changes the folder leaves it so that a program of before can read it.
    let change = json!({"in": "notes", "saw": 1, "what": {"rename": {"property": "p", "name": "Cost"}}});
    act(&server, &ana, "collection.change", &change).is(200);
    assert_eq!(read("rows?in=notes")["collection"]["format"], 2);
}
