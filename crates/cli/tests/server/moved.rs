//! A space whose pages all moved, beside one with the same pages that never did. Every read must say the same, and every
//! action must do the same. So a place that takes the old address for the new one is found without a test of its own.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Folder, Server};
use crate::people::sign_in;
use crate::reads::look;

/// Where everything begins in the space that moves.
const FIRST: &str = "first/";

struct Space {
    _folder: Folder,
    server: Server,
    ana: String,
    bo: String,
    reader: String,
    /// What stands before each address.
    before: &'static str,
}

fn page(title: &str, text: &str) -> Value {
    json!({"_artifact": {"title": title, "body": {"markdown": text}}})
}

/// Gives every address in it the place where things begin.
fn placed(value: &Value, before: &str) -> Value {
    serde_json::from_str(&value.to_string().replace("@/", before)).unwrap()
}

impl Space {
    fn new(before: &'static str) -> Self {
        let folder = Folder::new();
        let key = |name: &str, role: &str| folder.key("acme", name, role).1;
        let (ana, bo, reader) =
            (key("people/ana", "approve"), key("people/bo", "work"), key("agents/reader", "work"));
        let server = folder.serve();
        Self { _folder: folder, server, ana, bo, reader, before }
    }

    #[track_caller]
    fn act(&self, who: &str, action: &str, ask: &Value) -> Value {
        act(&self.server, who, action, &placed(ask, self.before)).is(200).json()
    }

    #[track_caller]
    fn write(&self, key: &str, saw: Option<u64>, value: &Value, rests_on: &Value) {
        let fact = json!({"value": value, "kind": "asserted", "status": "proposed", "rests_on": rests_on});
        let ask = json!({"writes": [{"key": key, "fact": fact}], "expected": [{"key": key, "version": saw}]});
        self.server.post(&self.bo, "/v1/store/commit", &placed(&ask, self.before)).is(200);
    }

    /// Everything that can stand with a page: sources, a yes, a no, comments, views, a question, a task and its result.
    fn fill(&self) {
        self.write("@/prices/milk", None, &json!(1.2), &json!([]));
        let text = "---\nopen: Monday\nkind: food\nnear: '[[@/shops/north]]'\n---\n# Shop\n\nMilk costs **1.20** euros, as \
                    in [[@/shops/north]].\n";
        let at = json!({"passage": {"quote": "1.20", "before": "costs ", "after": " euros"}});
        let mut shop = page("The shop", text);
        shop["_artifact"]["cites"] = json!([{"at": at, "key": "@/prices/milk"}]);
        self.write("@/shops/main", None, &shop, &json!([{"key": "@/prices/milk", "version": 1}]));
        for (name, day, kind) in [
            ("north", "Monday", "food"),
            ("south", "Friday", "tools"),
            ("west", "Friday", "tools"),
            ("east", "Friday", "food"),
        ] {
            let text =
                format!("---\nopen: {day}\nkind: {kind}\n---\nWords of {name}, and [main](@/shops/main)\n");
            self.write(&format!("@/shops/{name}"), None, &page(name, &text), &json!([]));
        }
        let report = json!([{"key": "@/shops/main", "version": 1}, {"key": "@/shops/north", "version": 1}]);
        self.write("@/reports/week", None, &page("The week", "Sales fell.\n"), &report);
        self.write("@/shops/how-we-work", None, &page("How we work", "Ask first.\n"), &json!([]));
        self.act(&self.ana, "page.decide", &json!({"key": "@/shops/main", "saw": 1, "act": "approve"}));
        let no = json!({"key": "@/shops/south", "saw": 1, "act": "refuse", "text": "Not there any more"});
        self.act(&self.ana, "page.decide", &no);
        self.act(
            &self.ana,
            "page.comment",
            &json!({"key": "@/reports/week", "saw": 1, "text": "Since when?"}),
        );
        let what = json!({"rename": {"property": "field:open", "name": "Opens"}});
        let change = json!({"in": "@/shops", "what": what});
        act(&self.server, &self.ana, "collection.change", &placed(&change, self.before)).is(200);
        self.act(&self.ana, "favourite.keep", &json!({"key": "@/shops/north", "keep": true}));
        self.act(&self.bo, "page.trash", &json!({"key": "@/shops/east", "saw": 1}));

        let why = json!({"page": {"key": "@/reports/week", "version": 1}, "for": "agents/reader", "question": "Why?"});
        self.act(&self.ana, "question.ask", &why);
        let claimed = self.server.tool(&self.reader, "claim", &json!({})).unwrap();
        let answer = json!({
            "held": claimed["held"], "do": "reply", "text": "It was closed.", "rests_on": ["@/shops/north@1"],
        });
        self.server.tool(&self.reader, "hold", &placed(&answer, self.before)).unwrap();
        let task = json!({"name": "count", "title": "Count", "goal": "Count it", "inputs": [{"key": "@/shops/main", "version": null}],
                          "scope": "@/reports"});
        self.act(&self.ana, "task.assign", &json!({"tasks": [task]}));
        let held = self.server.tool(&self.reader, "claim", &json!({})).unwrap()["held"].clone();
        let made = json!({"key": "@/reports/count", "title": "The count", "markdown": "Four shops.\n"});
        let push = json!({"held": held, "note": "Counted", "done": true, "documents": [made]});
        self.server.tool(&self.reader, "push", &placed(&push, self.before)).unwrap();
        self.act(&self.ana, "task.assign", &json!({"tasks": [
            {"name": "next", "title": "Next", "goal": "Go on", "inputs": [{"key": "@/reports/count", "version": null}], "scope": "@/shops"},
        ]}));
    }

    /// Does with each of these pages what people and agents do.
    fn work(&self) {
        let (ana, bo) = (&self.ana, &self.bo);
        let week = json!([{"key": "reports/week", "version": 1}]);
        self.act(
            bo,
            "page.set",
            &json!({"key": "shops/west", "name": "kind", "was": "tools", "now": "food"}),
        );
        let edits = json!([{"old": "Sales fell.", "new": "Sales fell a little."}]);
        self.act(bo, "page.save", &json!({"key": "reports/week", "saw": 1, "edits": edits}));
        self.write("prices/milk", Some(1), &json!(1.5), &json!([]));
        let moved = json!([{"key": "prices/milk", "version": 2}]);
        self.act(ana, "page.still_right", &json!({"key": "shops/main", "saw": 1, "moved": moved}));
        self.act(ana, "page.decide", &json!({"key": "shops/south", "saw": 1, "act": "approve"}));
        self.act(ana, "page.decide", &json!({"key": "shops/how-we-work", "saw": 1, "act": "approve"}));
        self.act(ana, "page.comment", &json!({"key": "reports/week", "saw": 2, "text": "Better"}));
        self.act(ana, "page.settle", &json!({"comment": "sys/reviews/reports/week/c1"}));
        self.act(bo, "page.restore", &json!({"key": "shops/east", "saw": 2}));
        self.act(bo, "page.trash", &json!({"key": "shops/north", "saw": 1}));
        self.act(ana, "favourite.keep", &json!({"key": "shops/north", "keep": false}));
        self.act(ana, "favourite.keep", &json!({"key": "reports", "keep": true}));
        let what = json!({"rename": {"property": "field:kind", "name": "Kind of shop"}});
        let saw =
            look(&self.server, ana, "page?key=shops/collection.views").is(200).json()["version"].clone();
        self.act(ana, "collection.change", &json!({"in": "shops", "saw": saw, "what": what}));
        let under = look(&self.server, ana, "page/questions?page=reports/week").is(200).json();
        let asked = &under["questions"][0];
        let keep = json!({"page": 2, "question": asked["question"],
                          "saw": asked["version"]});
        self.act(ana, "question.keep", &keep);
        let again = json!({"page": {"key": "shops/main", "version": 2}, "for": "agents/reader", "question": "And now?"});
        self.act(ana, "question.ask", &again);
        let held = self.server.tool(&self.reader, "claim", &json!({})).unwrap();
        assert!(held["held"].is_object() || held["held"].is_string(), "{held}");
        self.write("reports/month", None, &page("The month", "All weeks.\n"), &week);
    }

    fn names(&self) -> Vec<String> {
        let ask = json!({"page": {"limit": 1000}});
        let found = self.server.post(&self.ana, "/v1/store/scan", &ask).is(200).json();
        let keys = found["keys"].as_array().unwrap();
        keys.iter().map(|key| key.as_str().unwrap().to_owned()).collect()
    }

    /// Moves all that is not at home yet in one commit, with all that belongs to it.
    fn go(&self) {
        let away: Vec<String> = self.names().into_iter().filter(|key| key.contains(FIRST)).collect();
        assert!(away.len() > 10, "{away:?}");
        let found = self.server.post(&self.ana, "/v1/store/get", &json!({"keys": away})).is(200).json();
        let (mut writes, mut expected) = (Vec::new(), Vec::new());
        for (from, record) in away.iter().zip(found["records"].as_array().unwrap()) {
            let to = from.replace(FIRST, "");
            writes.push(json!({"key": to, "from": from, "fact": record["fact"]}));
            expected.push(json!({"key": from, "version": record["version"]}));
            expected.push(json!({"key": to}));
        }
        let ask = json!({"writes": writes, "expected": expected});
        self.server.post(&self.ana, "/v1/store/commit", &ask).is(200);
    }

    /// All that both ways to look say, by what was asked.
    fn told(&self) -> BTreeMap<String, Value> {
        let cookie = sign_in(&self.server, &self.ana);
        let pages: Vec<String> = self
            .names()
            .into_iter()
            .filter(|key| !key.starts_with("sys/") && !key.ends_with("/collection.views"))
            .collect();
        let mut asks: Vec<String> = [
            "pages",
            "pages?in=shops",
            "rows?in=shops",
            "rows?in=reports",
            "rows",
            "find?words=shop",
            "favourites",
            "today",
            "trash",
            "waiting",
            "tasks",
            "inbox",
            "task?task=sys/tasks/count",
            "task?task=sys/tasks/next",
            "journal",
            "tips",
            "playbooks",
            "agents",
        ]
        .map(|what| format!("/v1/{what}"))
        .into();
        for what in ["pages", "pages/find?words=shop", "favourites", "trash", "doubts", "activity", "inbox"] {
            asks.push(format!("/api/{what}"));
        }
        for key in &pages {
            for what in ["page", "page/made", "page/versions", "page/questions"] {
                let name = if what == "page/questions" { "page" } else { "key" };
                asks.push(format!("/v1/{what}?{name}={key}"));
            }
            for what in ["page", "artifact", "made"] {
                asks.push(format!("/api/{what}?key={key}"));
            }
        }
        let mut told = BTreeMap::new();
        for ask in asks {
            let bearer = format!("Bearer {}", if ask.contains("inbox") { &self.reader } else { &self.ana });
            let headers: &[(&str, &str)] = if ask.starts_with("/v1/") {
                &[("Authorization", &bearer), ("X-Factkeep-Instance", "run-1")]
            } else {
                &[("Cookie", &cookie)]
            };
            let answer = self.server.ask("GET", &ask, headers, b"");
            let mut says = plain(answer.json());
            // What changed comes in the order of the commits, and a move is one.
            if let Some(changed) = says.get_mut("changed").and_then(Value::as_array_mut) {
                changed.sort_by_key(ToString::to_string);
            }
            told.insert(ask, json!({"status": answer.status, "says": says}));
        }
        told
    }
}

/// Without what differs between any two spaces, and with the address of now for that of before.
///
/// Not asked: the tasks of a scope, which is a place and stays when its pages leave, and the views as if they were a
/// page, because their title names the place where they were written.
fn plain(value: Value) -> Value {
    const OF_ONE_SPACE: &[&str] = &[
        "at",
        "recorded_at",
        "since",
        "until",
        "id",
        "shown",
        "cursor",
        "next",
        "seal",
        "changed_at",
        "made_at",
        "asked_at",
        "moved_at",
        "last_seen",
        "seconds",
        "minutes",
        "session",
        "mark",
        "instance",
        "heard_at",
        "latest_recorded_at",
    ];
    // Lists that hold only such things. `left_out` has the words of a page as they are stored, and nobody rewrites a text
    // because of a move.
    const LISTS: &[&str] = &["addresses", "wrote", "left_out"];
    match value {
        Value::Object(all) => {
            let is_chance = |name: &str, value: &Value| {
                LISTS.contains(&name)
                    || (OF_ONE_SPACE.contains(&name) && value.is_string())
                    || ["commit", "upto"].contains(&name)
            };
            let kept = all.into_iter().filter(|(name, value)| !is_chance(name, value));
            Value::Object(kept.map(|(name, value)| (name.replace(FIRST, ""), plain(value))).collect())
        }
        Value::Array(all) => Value::Array(all.into_iter().map(plain).collect()),
        Value::String(text) => Value::String(without_chance(&text.replace(FIRST, ""))),
        other => other,
    }
}

/// The name of a task without the part that no two spaces share: `sys/tasks/2026-12-27-42f6f28406ff/next`.
fn without_chance(text: &str) -> String {
    // The id of a property.
    let is_id = |(chance, number): (&str, &str)| {
        chance.len() == 12
            && chance.bytes().all(|one| one.is_ascii_hexdigit())
            && number.bytes().all(|one| one.is_ascii_digit())
    };
    if text.split_once('-').is_some_and(is_id) {
        return "an id".into();
    }
    if text.len() == 8 && text.bytes().all(|one| one.is_ascii_hexdigit()) {
        return "a run".into();
    }
    let mut parts = text.split("sys/tasks/");
    let mut plain = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        plain += "sys/tasks/";
        plain += part.split_once('/').map_or(part, |(_, name)| name);
    }
    plain
}

/// Each place where two answers differ.
fn differ(at: &str, one: &Value, two: &Value, found: &mut Vec<String>) {
    match (one, two) {
        (Value::Object(a), Value::Object(b)) => {
            let names: std::collections::BTreeSet<&String> = a.keys().chain(b.keys()).collect();
            for name in names {
                let of = |all: &serde_json::Map<String, Value>| {
                    all.get(name).cloned().unwrap_or(json!("(nothing)"))
                };
                differ(&format!("{at}.{name}"), &of(a), &of(b), found);
            }
        }
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => {
            for (number, (a, b)) in a.iter().zip(b).enumerate() {
                differ(&format!("{at}[{number}]"), a, b, found);
            }
        }
        _ if one != two => found.push(format!("{at}\n    never moved: {one}\n    moved: {two}")),
        _ => {}
    }
}

#[track_caller]
fn same(home: &Space, away: &Space, when: &str) {
    let (one, two) = (home.told(), away.told());
    let mut found = Vec::new();
    for ask in one.keys().chain(two.keys().filter(|ask| !one.contains_key(*ask))) {
        differ(ask, one.get(ask).unwrap_or(&Value::Null), two.get(ask).unwrap_or(&Value::Null), &mut found);
    }
    assert!(found.is_empty(), "{when}, {} places:\n{}", found.len(), found.join("\n"));
}

#[test]
fn a_space_whose_pages_all_moved_says_the_same() {
    let (home, mut away) = (Space::new(""), Space::new(FIRST));
    home.fill();
    away.fill();
    away.go();
    same(&home, &away, "after the move");
    away.before = "";
    home.work();
    away.work();
    same(&home, &away, "after more work");
}

/// Scenario: identity: Two people move one page
#[test]
fn of_many_who_move_one_page_at_once_one_wins() {
    let folder = Folder::new();
    let keys: Vec<String> =
        (0..6).map(|one| folder.key("acme", &format!("people/p{one}"), "approve").1).collect();
    let server = folder.serve();
    server.write(&keys[0], "plan", &page("Plan", "One\n"), "proposed").is(200);
    let fact = json!({"value": page("Plan", "One\n"), "kind": "observed", "status": "proposed"});
    let start = std::sync::Barrier::new(keys.len());
    let answers: Vec<_> = std::thread::scope(|scope| {
        let movers: Vec<_> = keys
            .iter()
            .enumerate()
            .map(|(one, key)| {
                let (server, start, fact) = (&server, &start, &fact);
                scope.spawn(move || {
                    let to = format!("moved/{one}");
                    let ask = json!({"writes": [{"key": to, "from": "plan", "fact": fact}],
                                     "expected": [{"key": "plan", "version": 1}, {"key": to}]});
                    start.wait();
                    (to, server.post(key, "/v1/store/commit", &ask))
                })
            })
            .collect();
        movers.into_iter().map(|mover| mover.join().unwrap()).collect()
    });
    let won: Vec<_> = answers.iter().filter(|(_, answer)| answer.status == 200).collect();
    assert_eq!(won.len(), 1, "{answers:?}");
    let home = &won[0].0;
    for (_, answer) in answers.iter().filter(|(_, answer)| answer.status != 200) {
        assert!(answer.status == 409 && answer.text().contains(home.as_str()), "{}", answer.text());
    }
    let all = server.post(&keys[0], "/v1/store/scan", &json!({"page": {"limit": 100}})).is(200).json();
    assert_eq!(all, json!({"keys": [home]}));
}

/// A page that comes to the address of an approved one has nothing of its yes, by whatever way it comes.
#[test]
fn a_page_in_the_place_of_an_approved_one_is_not_approved() {
    let space = Space::new("");
    let commit = |who: &str, writes: Value, expected: Value| {
        space.server.post(who, "/v1/store/commit", &json!({"writes": writes, "expected": expected}))
    };
    let fact = |text: &str| json!({"value": page("Plan", text), "kind": "asserted", "status": "proposed"});
    for (name, text) in [("plan", "Good\n"), ("mine", "Bad\n")] {
        space.write(name, None, &page("Plan", text), &json!([]));
    }
    space.act(&space.ana, "page.decide", &json!({"key": "plan", "saw": 1, "act": "approve"}));
    let stands = |key: &str| {
        let page = look(&space.server, &space.ana, &format!("page?key={key}")).is(200).json();
        (page["key"].clone(), page["review"]["standing"].clone())
    };
    let yes = ("sys/reviews/plan/decision", "sys/reviews/old/plan/decision");
    let of = json!({"keys": [yes.0]});
    let said =
        space.server.post(&space.ana, "/v1/store/get", &of).is(200).json()["records"][0]["fact"].clone();
    let away = json!([{"key": "old/plan", "from": "plan", "fact": fact("Good\n")},
                      {"key": yes.1, "from": yes.0, "fact": said}]);
    let seen = json!([{"key": "plan", "version": 1}, {"key": "old/plan"}, {"key": yes.0, "version": 1},
                      {"key": yes.1}]);
    let into = json!({"key": "plan", "from": "mine", "fact": fact("Bad\n")});

    // Not while it stands there, not in the commit that takes it away, and not after that.
    let there = json!([{"key": "mine", "version": 1}, {"key": "plan"}]);
    assert!(commit(&space.ana, json!([into]), there.clone()).status >= 400);
    let mut both = away.as_array().unwrap().clone();
    both.push(into.clone());
    let mut all = seen.as_array().unwrap().clone();
    all.push(json!({"key": "mine", "version": 1}));
    assert!(commit(&space.ana, json!(both), json!(all)).status >= 400);
    assert_eq!(stands("plan"), (json!("plan"), json!("approved")));
    commit(&space.ana, away, seen).is(200);
    assert!(commit(&space.ana, json!([into]), there).status >= 400);
    assert_eq!(stands("plan"), (json!("old/plan"), json!("approved")));

    // A new page can come there, if someone says so. It waits for its own yes, and the old yes is no way to give it one.
    let new = json!([{"key": "plan", "anew": true, "fact": fact("Bad\n")}]);
    commit(&space.bo, new, json!([{"key": "plan"}])).is(200);
    assert_eq!(stands("plan"), (json!("plan"), json!("waiting")));
    assert_eq!(stands("old/plan"), (json!("old/plan"), json!("approved")));
    let late = json!({"key": "plan", "saw": 1, "act": "approve"});
    let answer = act(&space.server, &space.ana, "page.decide", &late);
    assert!(answer.status >= 400, "{}", answer.text());
    assert_eq!(stands("plan"), (json!("plan"), json!("waiting")));
}
