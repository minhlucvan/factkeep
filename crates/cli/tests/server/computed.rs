//! Values of a kind that are worked out, and checks over several values, over the server.

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Answer, Folder, Server};
use crate::reads::look;

/// Seeds, and batches that lead to them.
struct World {
    folder: Folder,
    server: Server,
    /// May say yes.
    ana: String,
    agent: String,
}

const SEED: &str = "types/seed";
const BATCH: &str = "types/batch";

fn page(key: &str, title: &str, text: &str) -> Value {
    json!({"key": key, "artifact": {"_artifact": {"title": title, "body": {"markdown": text}}}})
}

fn beside(place: &str, collection: &Value) -> Value {
    let artifact = json!({"_artifact": {"title": "Views", "body": {"json": collection}}});
    json!({"key": format!("{place}/collection.views"), "artifact": artifact})
}

impl World {
    fn new() -> Self {
        let folder = Folder::new();
        let ana = folder.key("acme", "people/ana", "approve").1;
        let agent = folder.key("acme", "agents/sorter", "work").1;
        let server = folder.serve();
        let has = json!({"format": 2, "properties": [
            {"id": "s", "name": "Stock", "field": "stock", "type": "number", "unit": "g"},
            {"id": "g", "name": "Germination", "field": "germination", "type": "number", "unit": "%"},
            {"id": "f", "name": "Sown", "field": "sown", "type": "date"},
            {"id": "t", "name": "Harvest", "field": "harvest", "type": "date"},
        ]});
        let of_batch = json!({"format": 2, "properties": [
            {"id": "w", "name": "Weight", "field": "weight", "type": "number", "unit": "g"},
            {"id": "v", "name": "Seed", "field": "seed", "type": "page", "to": {"key": SEED}},
        ]});
        let gives = |kind: &str| json!({"format": 2, "gives": {"type": {"key": kind}}});
        let pages = json!([
            page(SEED, "Seed", "What we grow.\n"),
            beside(SEED, &has),
            page(BATCH, "Batch", "What came in.\n"),
            beside(BATCH, &of_batch),
            beside("seeds", &gives(SEED)),
        ]);
        server.post(&ana, "/v1/team/push", &json!({"artifacts": pages})).is(200);
        Self { folder, server, ana, agent }
    }

    fn kind(&self, at: &str) -> Value {
        let all = look(&self.server, &self.ana, "kinds").is(200).json();
        let found = all["kinds"].as_array().unwrap().iter().find(|one| one["key"] == at);
        found.unwrap_or_else(|| panic!("no kind {at}")).clone()
    }

    fn has(&self, at: &str, name: &str) -> Value {
        let kind = self.kind(at);
        let has = kind["has"].as_array().unwrap();
        has.iter().find(|one| one["name"] == name).unwrap_or_else(|| panic!("no {name}: {has:?}")).clone()
    }

    /// Changes what a kind has.
    fn change(&self, who: &str, at: &str, what: &Value) -> Answer {
        let ask = json!({"in": at, "saw": self.kind(at)["saw"], "what": what});
        act(&self.server, who, "collection.change", &ask)
    }

    /// Changes what it does and checks.
    fn does(&self, who: &str, what: &Value) -> Answer {
        let ask = json!({"key": SEED, "saw": self.kind(SEED)["saw"], "what": what});
        act(&self.server, who, "kind.change", &ask)
    }

    fn save(&self, name: &str, fields: &str) -> Value {
        let text = format!("---\n{fields}\n---\n\nBeans.\n");
        let ask = json!({"key": format!("seeds/{name}"), "title": name, "text": text});
        act(&self.server, &self.agent, "page.save", &ask).is(200).json()
    }
}

fn formula(name: &str, text: &str) -> Value {
    json!({"add_worked_out": {"name": name, "how": {"formula": text}}})
}

fn kept(how: &str, field: &Value) -> Value {
    let from = json!({"kind": {"key": BATCH}, "through": "v", "how": how, "field": field});
    json!({"from": from})
}

/// Scenario: computed-values: A formula and the unit of its property
/// Scenario: computed-values: A circle
/// Scenario: computed-values: A formula that cannot be
/// Scenario: computed-values: Two units
/// Scenario: computed-values: A property gets another name
#[test]
fn a_formula_is_made_and_changed() {
    let all = World::new();
    all.change(&all.agent, SEED, &formula("Good", "Stock * Germination")).is(200);
    let good = all.has(SEED, "Good");
    assert_eq!((&good["type"], &good["unit"]), (&json!("number"), &json!("g")));
    assert_eq!(good["formula"], "{s} * {g}", "programs read ids");
    assert_eq!(good["says"], "Stock * Germination", "people read names");

    // People read the name of now.
    all.change(&all.ana, SEED, &json!({"rename": {"property": "s", "name": "In store"}})).is(200);
    assert_eq!(all.has(SEED, "Good")["says"], "In store * Germination");

    for (text, names) in
        [("Stok * 2", "Stok"), ("In store + Germination", "%"), ("Sown * 2", "Sown"), ("Good + 1", "Good")]
    {
        let what = json!({"work_out": {"property": good["id"], "how": {"formula": text}}});
        let refused = all.change(&all.ana, SEED, &what).is(400).json();
        assert!(refused["message"].as_str().unwrap().contains(names), "{text}: {refused}");
    }
    // A formula with another unit is another value, so its unit goes along. That of what people write stays.
    let days = json!({"work_out": {"property": good["id"], "how": {"formula": "Harvest - Sown"}}});
    all.change(&all.ana, SEED, &days).is(200);
    assert_eq!(all.has(SEED, "Good")["unit"], "days");
    let stock = json!({"work_out": {"property": "s", "how": {"formula": "Germination"}}});
    all.change(&all.ana, SEED, &stock).refused(400, "invalid");
    // Its type comes from the formula, and it is never needed.
    for what in [
        json!({"type": {"property": good["id"], "type": "date"}}),
        json!({"needed": {"property": good["id"], "is": true}}),
        json!({"limits": {"property": good["id"], "min": 1}}),
        json!({"unit": {"property": good["id"], "unit": "kg"}}),
        json!({"unit": {"property": "f", "unit": "kg"}}),
    ] {
        all.change(&all.ana, SEED, &what).refused(400, "invalid");
    }
    // People write it by hand again.
    all.change(&all.ana, SEED, &json!({"work_out": {"property": good["id"]}})).is(200);
    let good = all.has(SEED, "Good");
    assert_eq!(
        (&good["formula"], &good["says"], &good["type"]),
        (&Value::Null, &Value::Null, &json!("number"))
    );
}

/// Scenario: computed-values: What others are added up from
#[test]
fn a_sum_over_other_pages_is_made() {
    let all = World::new();
    let add = |name: &str, how: &Value| json!({"add_worked_out": {"name": name, "how": how}});
    all.change(&all.ana, SEED, &add("Kept", &kept("sum", &json!("w")))).is(200);
    all.change(&all.ana, SEED, &add("Batches", &kept("count", &Value::Null))).is(200);
    let sum = all.has(SEED, "Kept");
    assert_eq!((&sum["type"], &sum["unit"]), (&json!("number"), &json!("g")));
    assert_eq!(sum["from"]["how"], "sum");
    assert_eq!(sum["says"], "the sum of Weight of each Batch that leads here in Seed");
    assert_eq!(all.has(SEED, "Batches")["says"], "how many Batch pages lead here in Seed");

    for what in [json!({"unit": {"property": "w", "unit": "kg"}}), json!({"remove": {"property": "w"}})] {
        let refused = all.change(&all.ana, BATCH, &what).is(400).json();
        assert!(refused["message"].as_str().unwrap().contains("Kept of Seed"), "{refused}");
    }
    // A kind like this one has its own pages, and none leads to it yet. So people write there what is a sum here.
    let make = json!({"name": "Bulb", "like": SEED});
    let made = act(&all.server, &all.ana, "kind.make", &make).is(200).json()["kind"]["key"].clone();
    let kept = all.has(made.as_str().unwrap(), "Kept");
    assert_eq!((&kept["says"], &kept["type"], &kept["unit"]), (&Value::Null, &json!("number"), &json!("g")));

    // Only a kind has such values.
    all.change_place(&formula("Good", "1 + 1")).refused(400, "invalid");
    // A try says the same, and writes nothing.
    let saw = all.kind(SEED)["saw"].clone();
    for (text, status) in [("Stock * 2", 200), ("Stok * 2", 400)] {
        let ask = json!({"in": SEED, "saw": saw, "try": true, "what": formula("More", text)});
        act(&all.server, &all.ana, "collection.change", &ask).is(status);
    }
    assert_eq!(all.kind(SEED)["saw"], saw);
}

impl World {
    fn change_place(&self, what: &Value) -> Answer {
        let saw = look(&self.server, &self.ana, "collection?in=seeds").json()["saw"].clone();
        let saw = if saw.is_null() { json!(1) } else { saw };
        act(&self.server, &self.ana, "collection.change", &json!({"in": "seeds", "saw": saw, "what": what}))
    }
}

/// Scenario: computed-values: A check that nobody approved
/// Scenario: computed-values: The end before the beginning
/// Scenario: computed-values: A check over other pages
/// Scenario: computed-values: A check that is changed after its yes
/// Scenario: computed-values: Somebody without the right takes a check away
/// Scenario: computed-values: What a check asks is gone
#[test]
fn a_check_counts_after_a_yes() {
    let all = World::new();
    let reader = all.folder.key("acme", "people/bo", "read").1;
    let stranger = all.folder.key("beta", "people/eve", "approve").1;
    let says = "A harvest comes after the sowing.";
    let add = json!({"check": {"words": says, "holds": "Harvest > Sown"}});
    act(&all.server, &reader, "kind.change", &json!({"key": SEED, "saw": 1, "what": add}))
        .refused(403, "forbidden");
    let now = all.does(&all.agent, &add).is(200).json()["kind"].clone();
    let check = &now["checks"][0];
    assert_eq!((&check["words"], &check["holds"]), (&json!(says), &json!("{t} > {f}")));
    assert_eq!((&check["says"], &check["stands"]), (&json!("Harvest > Sown"), &json!("waits")));
    let wrong = "sown: 2026-04-01\nharvest: 2026-03-01";
    assert_eq!(all.save("one", wrong)["not_taken"], Value::Null, "nobody said yes");

    let yes = json!({"key": SEED, "saw": now["saw"], "id": check["id"]});
    for who in [&reader, &all.agent] {
        act(&all.server, who, "kind.approve_check", &yes).refused(403, "forbidden");
    }
    act(&all.server, &stranger, "kind.approve_check", &yes).refused(404, "not_found");
    let old = json!({"key": SEED, "saw": 1, "id": check["id"]});
    act(&all.server, &all.ana, "kind.approve_check", &old).refused(409, "conflict");
    // A yes to a rule is another one.
    act(&all.server, &all.ana, "kind.approve_rule", &yes).refused(400, "invalid");
    let now = act(&all.server, &all.ana, "kind.approve_check", &yes).is(200).json()["kind"].clone();
    assert_eq!(now["checks"][0]["stands"], "counts");
    let saved = all.save("two", wrong);
    assert!(saved["not_taken"].to_string().contains(says), "{saved}");
    all.save("three", "sown: 2026-04-01\nharvest: 2026-07-01");

    // Whoever changes it asks for another yes, and an agent cannot take away what counts.
    let id = &check["id"];
    let gone = json!({"take_check": {"id": id}});
    all.does(&all.agent, &gone).refused(403, "forbidden");
    let softer = json!({"check": {"id": id, "words": says, "holds": "Harvest != Sown"}});
    all.does(&all.agent, &softer).refused(403, "forbidden");
    // Nor by the ways of other programs: with a push, and with a commit to the store.
    let at = format!("{SEED}/collection.views");
    let ask = json!({"keys": [at]});
    let mut views = all.server.post(&all.ana, "/v1/store/get", &ask).is(200).json()["records"][0].clone();
    let saw = views["version"].clone();
    let checks = views.pointer_mut("/fact/value/_artifact/body/json/kind/checks");
    *checks.expect("the check stands there") = json!([]);
    let artifact = views["fact"]["value"].clone();
    let push = json!({"artifacts": [{"key": at, "saw": saw, "artifact": artifact}]});
    assert!(all.server.post(&all.agent, "/v1/team/push", &push).status >= 400);
    let write = json!({"key": at, "fact": views["fact"]});
    let commit = json!({"writes": [write], "expected": [{"key": at, "version": saw}], "by": {}});
    assert!(all.server.post(&all.agent, "/v1/store/commit", &commit).status >= 400);
    assert_eq!(all.kind(SEED)["checks"][0]["stands"], "counts");
    let other = json!({"check": {"id": id, "words": says, "holds": "Harvest >= Sown"}});
    let now = all.does(&all.ana, &other).is(200).json()["kind"].clone();
    assert_eq!(now["checks"].as_array().unwrap().len(), 1, "it is the same one");
    assert_eq!(now["checks"][0]["stands"], "waits");
    // The approved one goes on until then, also when the formula or its words are others.
    assert_eq!(now["checks"][0]["meanwhile"], json!({"words": says, "says": "Harvest > Sown"}));
    assert!(all.save("four", wrong)["not_taken"].to_string().contains(says));
    let bo = all.folder.key("acme", "people/kim", "work").1;
    let says_who = |refused: &Answer| {
        refused.refused(403, "forbidden");
        let text = refused.text();
        assert!(text.contains("person who may"), "{text}");
    };
    says_who(&all.does(&bo, &gone));
    // The changed one no longer asks Harvest, but the approved one does.
    let another = json!({"check": {"id": id, "words": "Some is there.", "holds": "Stock > 0"}});
    all.does(&bo, &another).is(200);
    for what in [json!({"remove": {"property": "t"}}), json!({"type": {"property": "t", "type": "words"}})] {
        says_who(&all.change(&bo, SEED, &what));
    }
    // Nor by taking the kind away: without its page, or not below Kinds, it holds no page.
    let saw = all.server.post(&bo, "/v1/store/get", &json!({"keys": [SEED]})).json()["records"][0]["version"]
        .clone();
    says_who(&act(&all.server, &bo, "page.trash", &json!({"key": SEED, "saw": saw})));
    says_who(&act(&all.server, &bo, "place.move", &json!({"key": SEED, "to": "notes/seed"})));
    // Who may approve takes the property off. The check rests and says why, until the property is back.
    all.change(&all.ana, SEED, &json!({"remove": {"property": "t"}})).is(200);
    let rests = &all.kind(SEED)["checks"][0];
    assert_eq!(rests["rests"], json!({"words": says, "misses": "Harvest"}));
    assert_eq!((&rests["stands"], &rests["meanwhile"]), (&json!("waits"), &Value::Null));
    assert_eq!(all.save("five", wrong)["not_taken"], Value::Null, "it refuses nothing");
    says_who(&all.does(&bo, &gone));
    all.change(&bo, SEED, &json!({"bring_back": {"property": "t"}})).is(200);
    assert_eq!(all.kind(SEED)["checks"][0]["rests"], Value::Null);
    assert!(all.save("six", wrong)["not_taken"].to_string().contains(says));

    // What nobody approved can be taken away by whoever may write.
    let more = json!({"check": {"words": "Some is there.", "holds": "Stock > 0"}});
    let made = all.does(&bo, &more).is(200).json()["kind"]["checks"][1]["id"].clone();
    all.does(&bo, &json!({"take_check": {"id": made}})).is(200);
    all.does(&all.ana, &gone).is(200);
    assert_eq!(all.kind(SEED)["checks"], Value::Null);
    all.does(&all.ana, &gone).refused(404, "not_found");

    // It asks only what its own page says.
    let sum = json!({"add_worked_out": {"name": "Kept", "how": kept("sum", &json!("w"))}});
    all.change(&all.ana, SEED, &sum).is(200);
    for holds in ["Kept > 0 g", "Harvst > Sown", "Stock"] {
        all.does(&all.ana, &json!({"check": {"words": says, "holds": holds}})).refused(400, "invalid");
    }
}
