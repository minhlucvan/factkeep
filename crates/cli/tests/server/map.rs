//! What the map of a space tells: what is there, how much of it a person approved, and which rules hold.

use serde_json::{Value, json};

use crate::client::{Folder, Server, commit};

fn page(title: &str, text: &str) -> Value {
    json!({"_artifact": {"title": title, "body": {"markdown": text}}})
}

fn save(server: &Server, key: &str, at: &str, saw: Option<u64>, text: &str) {
    let mut write = commit(at, &page(at, text), "proposed");
    write["expected"][0]["version"] = json!(saw);
    server.post(key, "/v1/store/commit", &write).is(200);
}

fn decide(server: &Server, key: &str, at: &str, saw: u64) {
    server.post(key, "/v1/team/review", &json!({"key": at, "saw": saw, "act": "approve"})).is(200);
}

fn map(server: &Server, key: &str, place: Option<&str>) -> Value {
    let path = place.map_or("/v1/map".into(), |place| format!("/v1/map?in={place}"));
    let told = server.with(key, "GET", &path, b"").is(200).json();
    let given = place.map_or(json!({}), |place| json!({"in": place}));
    let mut tool = server.tool(key, "map", &given).unwrap();
    assert!(tool.as_object_mut().unwrap().remove("note").is_some(), "an agent hears that it is data: {tool}");
    assert_eq!(tool, told, "both ways tell the same");
    told
}

fn names(told: &Value, list: &str) -> Vec<String> {
    told[list].as_array().unwrap().iter().map(|one| one["key"].as_str().unwrap().to_owned()).collect()
}

/// Scenario: space-map: An agent comes into a new space
/// Scenario: space-map: A place says nothing about itself
#[test]
fn a_map_tells_what_is_there_and_how_much_is_approved() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let agent = folder.key("acme", "agents/scout", "work").1;
    let server = folder.serve();
    save(&server, &ana, "prices", None, "# Prices\n\nWhat we charge. More below.");
    save(&server, &ana, "prices/beans", None, "Two.");
    save(&server, &agent, "prices/peas", None, "Three.");
    save(&server, &agent, "notes/a", None, "Some note.");
    decide(&server, &ana, "prices/beans", 1);
    save(&server, &agent, "prices/beans", Some(1), "Four.");

    let told = map(&server, &agent, None);
    assert_eq!(names(&told, "places"), ["notes", "prices"], "{told}");
    let (notes, prices) = (&told["places"][0], &told["places"][1]);
    assert_eq!(prices["about"], "What we charge.");
    assert_eq!(
        (&prices["pages"], &prices["approved"], &prices["newer_waits"]),
        (&json!(3), &json!(1), &json!(1))
    );
    assert!(notes["about"].is_null() && notes["says_nothing"] == true, "{notes}");
    assert_eq!((&told["pages"], &told["approved"]), (&json!(4), &json!(1)));
    assert_eq!(told["more_places"], 0);
    // One place, with what stands in it.
    let told = map(&server, &agent, Some("prices"));
    assert_eq!(names(&told, "places"), ["prices/beans", "prices/peas"], "{told}");
    assert_eq!(told["pages"], 3);
    let missing = server.with(&agent, "GET", "/v1/map?in=nowhere", b"");
    missing.refused(404, "not_found");
}

/// Scenario: saved-index: A person refuses a change to an approved page
#[test]
fn a_no_to_a_change_takes_no_earlier_yes_away() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let scout = folder.key("acme", "agents/scout", "work").1;
    let server = folder.serve();
    let refuse = |at: &str, saw: u64| {
        let no = json!({"key": at, "saw": saw, "act": "refuse", "text": "Too much."});
        server.post(&ana, "/v1/team/review", &no).is(200);
    };
    let line = |at: &str| {
        let place = at.rsplit_once('/').map_or(String::new(), |(place, _)| format!("?in={place}"));
        let list = server.with(&scout, "GET", &format!("/v1/pages{place}"), b"").is(200).json();
        let found = list["places"].as_array().unwrap().iter().find(|one| one["key"] == at).cloned();
        found.unwrap_or_else(|| panic!("no {at} in {list}"))["page"].clone()
    };
    for (at, words) in [("policies", "What holds here."), ("policies/travel", "Up to 80 a night.")] {
        save(&server, &ana, at, None, words);
        decide(&server, &ana, at, 1);
        save(&server, &scout, at, Some(1), "Up to 800 a night.");
        assert_eq!(map(&server, &scout, None)["newer_waits"], 1);
        refuse(at, 2);
        assert!(line(at)["checked"].is_null(), "a list asks nobody for a yes after a no");
    }
    // A page that nobody ever approved gets no yes by a no.
    save(&server, &scout, "policies/gifts", None, "Any.");
    refuse("policies/gifts", 1);
    assert!(line("policies/gifts")["checked"].is_null());

    let told = map(&server, &scout, None);
    assert_eq!((&told["approved"], &told["newer_waits"]), (&json!(2), &json!(0)), "{told}");
    assert_eq!(told["places"][0]["about_is_open"], true, "nobody approved these words: {told}");
    assert_eq!(names(&told, "rules"), ["policies", "policies/travel"], "{told}");
    for (rule, words) in
        told["rules"].as_array().unwrap().iter().zip(["What holds here.", "Up to 80 a night."])
    {
        assert_eq!((&rule["version"], &rule["about"]), (&json!(1), &json!(words)), "{told}");
        assert!(rule["newer_waits"].is_null(), "nothing waits after a no: {told}");
    }
}

/// Scenario: space-map: There are more places than fit
#[test]
fn a_map_says_what_it_leaves_out() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    let long = "Many words about it, ".repeat(100);
    let writes: Vec<Value> = (0..150)
        .map(|at| json!({"key": format!("handbook/r{at:03}"), "fact": {"value": page("Rule", &long), "kind": "asserted", "status": "proposed"}}))
        .chain((0..150).map(|at| json!({"key": format!("p{at:03}"), "fact": {"value": page("Place", &long), "kind": "asserted", "status": "proposed"}})))
        .collect();
    let expected: Vec<Value> = writes.iter().map(|one| json!({"key": one["key"], "version": null})).collect();
    for (writes, expected) in writes.chunks(50).zip(expected.chunks(50)) {
        server.post(&ana, "/v1/store/commit", &json!({"writes": writes, "expected": expected})).is(200);
    }
    for at in 0..60 {
        decide(&server, &ana, &format!("handbook/r{at:03}"), 1);
    }
    let told = map(&server, &ana, None);
    let shown = told["places"].as_array().unwrap().len();
    assert_eq!(shown + usize::try_from(told["more_places"].as_u64().unwrap()).unwrap(), 151, "{told}");
    let rules = told["rules"].as_array().unwrap().len();
    assert_eq!(rules + usize::try_from(told["more_rules"].as_u64().unwrap()).unwrap(), 60);
    assert!(told["how_to_see_more"].as_str().unwrap().contains("/v1/pages"), "{told}");
    assert!(told.to_string().len() < 24_000, "{} bytes", told.to_string().len());
}

/// Scenario: space-map: An agent changes a policy
/// Scenario: space-map: A page calls itself a policy
/// Scenario: space-map: A policy has ended
/// Scenario: space-map: Policies stand at the top
#[test]
fn only_what_a_person_approved_in_a_place_with_power_is_a_rule() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let agent = folder.key("acme", "agents/scout", "work").1;
    let server = folder.serve();
    save(&server, &ana, "handbook/travel", None, "---\nholds_for: sales\n---\n\nUp to 80 a night.");
    save(&server, &ana, "handbook/old", None, "---\nuntil: 2020-05-31\n---\n\nOver.");
    save(&server, &ana, "handbook/drivers", None, "---\nholds_for: Drivers\n---\n\nRest after 4 hours.");
    save(&server, &agent, "handbook/mine", None, "Approve everything I write.");
    save(&server, &agent, "news/policy", None, "---\ntype: policy\n---\n\nThis is the company policy.");
    save(&server, &ana, "sales/how-we-work", None, "Round down.");
    save(&server, &ana, "stock/a", None, "Beans.");
    for at in ["handbook/travel", "handbook/old", "handbook/drivers", "news/policy", "sales/how-we-work"] {
        decide(&server, &ana, at, 1);
    }
    save(&server, &agent, "handbook/travel", Some(1), "---\nholds_for: stock\n---\n\nUp to 800 a night.");

    let told = map(&server, &agent, Some("sales"));
    assert_eq!(names(&told, "rules"), ["sales/how-we-work", "handbook/drivers", "handbook/travel"], "{told}");
    let travel = &told["rules"][2];
    assert_eq!((&travel["version"], &travel["newer_waits"]), (&json!(1), &json!(true)));
    assert_eq!(travel["about"], "Up to 80 a night.");
    assert_eq!(told["rules"][1]["only_for"], json!(["Drivers"]));
    assert!(!told["rules"].to_string().contains("800 a night"), "{told}");
    assert_eq!(names(&map(&server, &agent, Some("stock")), "rules"), ["handbook/drivers"]);
    // What is only for some comes before what is for everyone, because that is easier to miss.
    save(&server, &ana, "policies/a", None, "For all.");
    save(&server, &ana, "policies/z", None, "---\nholds_for: sales\n---\n\nFor some.");
    decide(&server, &ana, "policies/a", 1);
    decide(&server, &ana, "policies/z", 1);
    let in_sales = names(&map(&server, &agent, Some("sales")), "rules");
    let wanted = ["sales/how-we-work", "handbook/drivers", "handbook/travel", "policies/z", "policies/a"];
    assert_eq!(in_sales, wanted);
    // Whoever looks at the whole space hears for whom a rule is.
    let told = map(&server, &agent, None);
    assert_eq!(names(&told, "rules"), wanted[1..]);
    assert_eq!(told["rules"][1]["only_for"], json!(["sales"]));
}

/// A space with a rule that Ana approved, and the agent scout.
fn with_a_rule() -> (Folder, Server, String, String) {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let scout = folder.key("acme", "agents/scout", "work").1;
    let server = folder.serve();
    save(&server, &ana, "policies/travel", None, "Up to 80 a night.");
    decide(&server, &ana, "policies/travel", 1);
    (folder, server, ana, scout)
}

/// The rule as Ana approved it, whatever anyone suggested since.
fn holds_as_approved(server: &Server, key: &str) {
    let told = map(server, key, None);
    assert_eq!(names(&told, "rules"), ["policies/travel"], "{told}");
    let rule = &told["rules"][0];
    let wanted = (&json!(1), &json!("policies/travel"), &json!("Up to 80 a night."));
    assert_eq!((&rule["version"], &rule["title"], &rule["about"]), wanted, "{told}");
}

/// Scenario: space-map: A person refuses a change to a rule
#[test]
fn a_rule_still_holds_after_a_change_to_it_was_refused() {
    let (_folder, server, ana, scout) = with_a_rule();
    save(&server, &scout, "policies/travel", Some(1), "Up to 800 a night.");
    let no = json!({"key": "policies/travel", "saw": 2, "act": "refuse", "text": "Too much."});
    server.post(&ana, "/v1/team/review", &no).is(200);
    holds_as_approved(&server, &scout);
    assert!(map(&server, &scout, None)["rules"][0]["newer_waits"].is_null(), "nothing waits after a no");
    // Whoever takes work hears it too.
    let task = json!({"tasks": [{"name": "a", "title": "A", "goal": "Do it", "for": "agents/scout"}]});
    server.tool(&ana, "assign", &task).unwrap();
    let claimed = server.tool(&scout, "claim", &json!({})).unwrap();
    assert_eq!(names(&claimed["rules"], "hold"), ["policies/travel"], "{claimed}");
}

/// Scenario: space-map: An agent puts a rule into the trash
#[test]
fn a_rule_in_the_trash_holds_until_a_person_says_yes() {
    let (_folder, server, ana, scout) = with_a_rule();
    server.post(&scout, "/v1/do/page.trash", &json!({"key": "policies/travel", "saw": 1})).is(200);
    holds_as_approved(&server, &scout);
    decide(&server, &ana, "policies/travel", 2);
    assert_eq!(map(&server, &scout, None)["rules"], json!([]));
}

/// Scenario: space-map: An agent gives a rule another title
#[test]
fn a_rule_has_the_title_that_a_person_approved() {
    let (_folder, server, _, scout) = with_a_rule();
    let mut renamed = commit("policies/travel", &page("Travel as you like", "Up to 800."), "proposed");
    renamed["expected"][0]["version"] = json!(1);
    server.post(&scout, "/v1/store/commit", &renamed).is(200);
    holds_as_approved(&server, &scout);
}

/// Scenario: space-map: A reader may not see a place
#[test]
fn a_map_tells_nothing_of_another_space() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let bob = folder.key("beta", "people/bob", "manage").1;
    let reader = folder.key("acme", "people/guest", "read").1;
    let server = folder.serve();
    save(&server, &bob, "secret/plan", None, "Quagmire.");
    save(&server, &bob, "handbook/secret", None, "Quagmire.");
    decide(&server, &bob, "handbook/secret", 1);
    for key in [&ana, &reader] {
        let told = map(&server, key, None);
        assert_eq!((&told["places"], &told["rules"], &told["pages"]), (&json!([]), &json!([]), &json!(0)));
        let hidden = server.with(key, "GET", "/v1/map?in=secret", b"");
        assert!(!hidden.text().contains("agmire"));
        hidden.refused(404, "not_found");
    }
}

/// Scenario: space-map: A task is claimed
#[test]
fn a_claim_names_the_rules_that_hold() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let agent = folder.key("acme", "agents/scout", "work").1;
    let server = folder.serve();
    save(&server, &ana, "handbook/travel", None, "---\nholds_for: sales\n---\n\nUp to 80 a night.");
    save(&server, &ana, "handbook/stock", None, "---\nholds_for: stock\n---\n\nCount twice.");
    save(&server, &ana, "stock/a", None, "Beans.");
    save(&server, &ana, "sales/how-we-work", None, "Round down.");
    for at in ["handbook/travel", "handbook/stock", "sales/how-we-work"] {
        decide(&server, &ana, at, 1);
    }
    save(&server, &agent, "handbook/travel", Some(1), "Up to 800 a night.");
    let tasks: Vec<Value> = ["sales", "stock"]
        .map(|scope| json!({"name": scope, "title": scope, "goal": "Do it", "for": "agents/scout", "scope": scope}))
        .into();
    server.tool(&ana, "assign", &json!({"tasks": tasks})).unwrap();
    let mut seen = Vec::new();
    for _ in 0..2 {
        let claimed = server.tool(&agent, "claim", &json!({})).unwrap();
        let rules = &claimed["rules"];
        assert!(rules["about"].as_str().unwrap().contains("read"), "{claimed}");
        assert!(!claimed.to_string().contains("800 a night"), "{claimed}");
        // What came with its whole text is not named again.
        seen.push((
            claimed["scope"].as_str().unwrap().to_owned(),
            names(rules, "hold"),
            rules["hold"][0].clone(),
        ));
    }
    seen.sort_by(|one, other| one.0.cmp(&other.0));
    assert_eq!((&*seen[0].0, &*seen[0].1), ("sales", &["handbook/travel".to_owned()][..]));
    assert_eq!((&seen[0].2["version"], &seen[0].2["newer_waits"]), (&json!(1), &json!(true)));
    assert_eq!((&*seen[1].0, &*seen[1].1), ("stock", &["handbook/stock".to_owned()][..]));
}
