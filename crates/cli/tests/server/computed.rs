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

    /// Lets the kind make a task when this happens, with the yes of Ana.
    fn rule(&self, when: &Value) {
        let now = self.does(&self.ana, &json!({"does": "When little is kept, sow again"})).is(200).json();
        let id = now["kind"]["does"].as_array().unwrap().last().unwrap()["id"].clone();
        let rule = json!({"when": when, "then": {"task": {"words": "Sow again"}}});
        let now = self.does(&self.agent, &json!({"rule": {"id": id, "rule": rule}})).is(200).json();
        let yes = json!({"key": SEED, "saw": now["kind"]["saw"], "id": id});
        act(&self.server, &self.ana, "kind.approve_rule", &yes).is(200);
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

/// Scenario: computed-values: A formula
/// Scenario: computed-values: Over a relation
/// Scenario: computed-values: Something is missing
/// Scenario: computed-values: Some pages say nothing
/// Scenario: computed-values: Shown where it stands
#[test]
fn the_values_stand_on_the_page_and_in_the_table() {
    let all = World::new();
    all.save("bean", "stock: 200\ngermination: 90");
    all.save("pea", "stock: 10");
    let add = |name: &str, how: &Value| json!({"add_worked_out": {"name": name, "how": how}});
    all.change(&all.ana, SEED, &add("Kept", &kept("sum", &json!("w")))).is(200);
    all.change(&all.ana, SEED, &formula("Good", "Stock * Germination / 100")).is(200);
    let batch = |name: &str, fields: &str| {
        let text = format!("---\ntype: batch\n{fields}\n---\n");
        let ask = json!({"key": format!("in/{name}"), "title": name, "text": text});
        act(&all.server, &all.agent, "page.save", &ask).is(200);
    };
    batch("one", "seed: \"[[seeds/bean]]\"\nweight: 100");
    batch("two", "seed: \"[[seeds/bean]]\"");
    let read = |ask: &str| look(&all.server, &all.agent, ask).is(200).json();
    let value = |page: &str, name: &str| {
        let page = read(&format!("page?key=seeds/{page}"));
        let list = &page["text"]["properties"]["list"];
        let list = list.as_array().unwrap_or_else(|| panic!("{page}"));
        list.iter().find(|one| one["name"] == name).unwrap_or_else(|| panic!("no {name}: {page}")).clone()
    };
    let bean = value("bean", "kept");
    let left = json!([{"name": "Weight", "empty": 1, "unread": 0}]);
    assert_eq!(
        bean["worked"],
        json!({"value": "100", "unit": "g", "left_out": left}),
        "not the 5 of the page"
    );
    assert_eq!(value("bean", "good")["worked"], json!({"value": "180", "unit": "g"}));
    assert_eq!(value("pea", "good")["worked"], json!({"why": "Germination is missing"}));
    assert_eq!(value("pea", "kept")["worked"], json!({"value": "0", "unit": "g"}));

    // One more batch, and the page of the seed has no new version.
    let version = read("page?key=seeds/bean")["version"].clone();
    batch("three", "seed: \"[[seeds/bean]]\"\nweight: 50.5");
    assert_eq!(value("bean", "kept")["worked"]["value"], "150.5");
    assert_eq!(read("page?key=seeds/bean")["version"], version);

    let table = read("rows?in=seeds");
    let column = |name: &str| {
        let all = table["columns"].as_array().unwrap();
        all.iter().find(|one| one["name"] == name).unwrap_or_else(|| panic!("no {name}: {table}")).clone()
    };
    assert_eq!((&column("kept")["worked_out"], &column("stock")["worked_out"]), (&json!(true), &Value::Null));
    let rows = table["groups"][0]["rows"].as_array().unwrap();
    assert_eq!((&column("kept")["unit"], &column("germination")["unit"]), (&json!("g"), &json!("%")));
    let of = |at: usize| (&rows[at]["fields"]["kept"], &rows[at]["fields"]["good"]);
    assert_eq!((of(0), of(1)), ((&json!("150.5"), &json!("180")), (&json!("0"), &Value::Null)));
}

/// Scenario: computed-values: Sorted and filtered
#[test]
fn a_table_is_sorted_and_filtered_by_what_is_worked_out() {
    let all = World::new();
    // In the order of their names the values go up, down and up again. As words, 9 would come after 100.
    for (name, weight) in [("ash", "100"), ("bean", "9"), ("corn", "20")] {
        all.save(name, "stock: 1");
        let text = format!("---\ntype: batch\nseed: \"[[seeds/{name}]]\"\nweight: {weight}\n---\n");
        let ask = json!({"key": format!("in/{name}"), "title": name, "text": text});
        act(&all.server, &all.agent, "page.save", &ask).is(200);
    }
    let how = json!({"add_worked_out": {"name": "Kept", "how": kept("sum", &json!("w"))}});
    all.change(&all.ana, SEED, &how).is(200);
    let rows = |view: Value| -> Vec<String> {
        let answer = all.server.post(&all.agent, "/v1/ask/rows", &json!({"in": "seeds", "view": view}));
        let answer = answer.is(200).json();
        let rows = answer["groups"][0]["rows"].as_array().cloned().unwrap_or_default();
        rows.iter().map(|row| row["title"].as_str().unwrap().to_owned()).collect()
    };
    let view = |more: Value| {
        let mut view = json!({"name": "All", "layout": "table"});
        view.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        view
    };
    assert_eq!(rows(view(json!({"sort": {"field": "kept"}}))), ["bean", "corn", "ash"]);
    assert_eq!(rows(view(json!({"sort": {"field": "kept", "down": true}}))), ["ash", "corn", "bean"]);
    let more = json!({"only": [{"field": "kept", "test": "over", "value": "15"}]});
    assert_eq!(rows(view(more)), ["ash", "corn"]);
}

/// Scenario: computed-values: A check waits in Today
#[test]
fn a_check_waits_in_today_until_a_yes() {
    let all = World::new();
    let kim = all.folder.key("acme", "people/kim", "work").1;
    let eve = all.folder.key("beta", "people/eve", "approve").1;
    let day = |who: &str| look(&all.server, who, "today").is(200).json();
    let waits = |who: &str| -> Vec<Value> {
        let day = day(who);
        let found = day["yes"]["list"].as_array().cloned().unwrap_or_default();
        found.into_iter().filter(|one| one["kind"] == "check").collect()
    };
    let total = || day(&all.ana)["yes"]["total"].as_u64().unwrap();
    let before = total();
    assert_eq!(waits(&all.ana), Vec::<Value>::new());

    let says = "A harvest comes after the sowing.";
    let now = all.does(&all.agent, &json!({"check": {"words": says, "holds": "Harvest > Sown"}}));
    let now = now.is(200).json()["kind"].clone();
    let id = now["checks"][0]["id"].clone();
    // Something else of the kind changes. It is still the agent who wrote the check.
    all.does(&all.ana, &json!({"at": [3, 4]})).is(200);
    let found = waits(&all.ana);
    assert_eq!(found.len(), 1, "{found:?}");
    let one = &found[0];
    assert_eq!((&one["title"], &one["by"]), (&json!("Seed"), &json!("agents/sorter")), "{one}");
    assert_eq!(one["checks"], json!([says]));
    assert_eq!(one["key"], format!("{SEED}/collection.views"));
    assert_eq!(total(), before + 1);
    // Only who may say yes is asked, and nobody of another space hears of it.
    assert_eq!(waits(&kim), Vec::<Value>::new());
    assert_eq!(waits(&eve), Vec::<Value>::new());

    let approve = || {
        let ask = json!({"key": SEED, "saw": all.kind(SEED)["saw"], "id": id});
        act(&all.server, &all.ana, "kind.approve_check", &ask)
    };
    approve().is(200);
    assert_eq!((waits(&all.ana), total()), (Vec::new(), before));

    // A changed one waits again, until it is as it was.
    let change = |holds: &str| json!({"check": {"id": id, "words": says, "holds": holds}});
    all.does(&kim, &change("Harvest >= Sown")).is(200);
    assert_eq!(waits(&all.ana)[0]["by"], "people/kim");
    all.does(&kim, &change("Harvest > Sown")).is(200);
    assert_eq!(waits(&all.ana), Vec::<Value>::new());

    // It can always be worked out: nobody takes away what it asks.
    all.does(&kim, &change("Harvest >= Sown")).is(200);
    all.change(&all.ana, SEED, &json!({"remove": {"property": "t"}})).refused(400, "invalid");
    // Two that two people wrote are one line, and nobody is named for both.
    let other = json!({"check": {"words": "Some is there.", "holds": "Stock > 0"}});
    let now = all.does(&all.agent, &other).is(200).json()["kind"].clone();
    let found = waits(&all.ana);
    assert_eq!((found.len(), &found[0]["by"]), (1, &Value::Null), "{found:?}");
    assert_eq!(found[0]["checks"], json!([says, "Some is there."]));
    // Put aside for now, it stays so when something else of the kind changes.
    let ask = json!({"key": found[0]["key"], "version": found[0]["version"], "until": "2999-01-04"});
    act(&all.server, &all.ana, "today.later", &ask).is(200);
    all.does(&all.ana, &json!({"at": [5, 6]})).is(200);
    assert_eq!((waits(&all.ana), total()), (Vec::new(), before));
    // Who asks what a yes would change is told where to say it.
    let help = look(&all.server, &all.ana, &format!("today/one?key={SEED}/collection.views"));
    help.refused(400, "invalid");
    assert!(help.text().contains("on the page of the kind"), "{}", help.text());
    all.does(&all.ana, &json!({"take_check": {"id": now["checks"][1]["id"]}})).is(200);
    all.does(&all.ana, &json!({"take_check": {"id": id}})).is(200);
    assert_eq!(waits(&all.ana), Vec::<Value>::new());
}

/// What a sum over 10,000 pages costs, and one save in a kind with three approved checks and a long history.
#[test]
#[ignore = "it only measures, and takes minutes"]
fn worked_out_among_10000_pages() {
    let all = World::new();
    let push = |pages: &[Value]| {
        all.server.post(&all.ana, "/v1/team/push", &json!({"artifacts": pages})).is(200);
    };
    let seeds: Vec<Value> = (0..100)
        .map(|at| {
            page(&format!("seeds/s{at}"), &format!("Seed {at}"), "---\nstock: 5\ngermination: 90\n---\n")
        })
        .collect();
    push(&seeds);
    let batches: Vec<Value> = (0..10_000)
        .map(|at| {
            let text = format!("---\ntype: batch\nweight: {at}.5\nseed: \"[[seeds/s{}]]\"\n---\n", at % 100);
            page(&format!("in/b{at}"), &format!("Batch {at}"), &text)
        })
        .collect();
    batches.chunks(250).for_each(push);
    let measure = |what: &str, ask: &dyn Fn(usize)| {
        ask(0);
        let mut took: Vec<u128> = (1..=9)
            .map(|at| {
                let start = std::time::Instant::now();
                ask(at);
                start.elapsed().as_millis()
            })
            .collect();
        took.sort_unstable();
        println!("{what}: {} ms", took[4]);
    };
    let (many, before) = (std::cell::Cell::new(0), std::cell::Cell::new("before"));
    let looks = || {
        let when = before.get();
        measure(&format!("{when}: open a seed"), &|_| {
            drop(look(&all.server, &all.ana, "page?key=seeds/s3").is(200));
        });
        measure(&format!("{when}: the table of 100 seeds"), &|_| {
            drop(look(&all.server, &all.ana, "rows?in=seeds").is(200));
        });
        measure(&format!("{when}: Today"), &|_| {
            drop(look(&all.server, &all.ana, "today").is(200));
        });
        measure(&format!("{when}: save a seed"), &|_| {
            many.set(many.get() + 1);
            drop(all.save(&format!("new{}", many.get()), "sown: 2026-04-01\nharvest: 2026-07-01\nstock: 5"));
        });
    };
    looks();
    let add = |name: &str, how: &Value| json!({"add_worked_out": {"name": name, "how": how}});
    all.change(&all.ana, SEED, &add("Kept", &kept("sum", &json!("w")))).is(200);
    all.change(&all.ana, SEED, &formula("Good", "Stock * Germination / 100")).is(200);
    before.set("with a sum and a formula");
    looks();
    for (words, holds) in [
        ("A harvest comes later.", "Harvest > Sown"),
        ("Some is there.", "Stock > 0"),
        ("It is no wonder.", "Germination <= 100"),
    ] {
        let now = all.does(&all.ana, &json!({"check": {"words": words, "holds": holds}})).is(200).json();
        let id = now["kind"]["checks"].as_array().unwrap().last().unwrap()["id"].clone();
        let yes = json!({"key": SEED, "saw": now["kind"]["saw"], "id": id});
        act(&all.server, &all.ana, "kind.approve_check", &yes).is(200);
    }
    before.set("with three checks");
    looks();
    let id = all.has(SEED, "Kept")["id"].clone();
    all.rule(&json!({"becomes": {"property": id, "test": "under", "value": "100"}}));
    before.set("with three checks and a rule that waits for the sum");
    looks();
    for at in 0..1_000 {
        all.does(&all.ana, &json!({"at": [at, 1]})).is(200);
    }
    before.set("with all that and 1,000 more versions of the kind");
    looks();
}

/// Scenario: computed-values: Below a limit
/// Scenario: computed-values: Another page changes what a sum counts
///
/// The page and the rule work the value out in two places, so each step holds one against the other.
#[test]
fn a_rule_goes_by_what_the_page_shows() {
    let all = World::new();
    let add = json!({"add_worked_out": {"name": "Kept", "how": kept("sum", &json!("w"))}});
    all.change(&all.ana, SEED, &add).is(200);
    let id = all.has(SEED, "Kept")["id"].clone();
    all.save("bean", "stock: 1");
    let done = |name: &str, ask: &Value| act(&all.server, &all.ana, name, ask).is(200).json();
    let saw = std::cell::Cell::new(None);
    let batch = |link: &str, weight: u32| {
        let text = format!("---\ntype: batch\nseed: \"{link}\"\nweight: {weight}\n---\n");
        let mut ask = json!({"key": "in/one", "title": "One", "text": text});
        if let Some(saw) = saw.get() {
            ask["saw"] = json!(saw);
        }
        done("page.save", &ask);
        saw.set(Some(saw.get().unwrap_or(0) + 1));
    };
    batch("[[seeds/bean]]", 150);
    all.rule(&json!({"becomes": {"property": id, "test": "under", "value": "100"}}));
    let tasks =
        || look(&all.server, &all.ana, "tasks?limit=50").is(200).json()["lines"].as_array().unwrap().len();
    let shown = |at: &str| {
        let page = look(&all.server, &all.ana, &format!("page?key={at}")).is(200).json();
        let list = page["text"]["properties"]["list"].as_array().unwrap().clone();
        list.iter().find(|one| one["name"] == "kept").unwrap()["worked"]["value"].clone()
    };
    let is_told = |many: usize, why: &str| {
        let until = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while tasks() < many && std::time::Instant::now() < until {
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        assert_eq!(tasks(), many, "{why}");
    };
    batch("[[seeds/bean]]", 90);
    assert_eq!(shown("seeds/bean"), "90");
    is_told(1, "it fell");
    // By its title, and then by the address that it left.
    batch("[[Bean]]", 150);
    assert_eq!(shown("seeds/bean"), "150");
    batch("[[Bean]]", 80);
    assert_eq!(shown("seeds/bean"), "80");
    is_told(2, "a title leads there too");
    batch("[[seeds/bean]]", 150);
    done("place.move", &json!({"key": "seeds/bean", "to": "seeds/broad"}));
    assert_eq!(shown("seeds/broad"), "150");
    batch("[[seeds/bean]]", 70);
    assert_eq!(shown("seeds/broad"), "70");
    is_told(3, "a page that moved is the same page");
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
