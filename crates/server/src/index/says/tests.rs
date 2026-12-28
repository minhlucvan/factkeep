use std::cell::Cell;
use std::sync::Arc;

use factkeep_app::Facts;
use factkeep_contract::{Act, Evidence, Fact, Kind, Review, Status};

use super::*;
use crate::index::take::tests::{Shelf, fill, key, on, open, page};
use crate::keys::random;

fn facts(shelf: &Shelf) -> Facts<Shelf> {
    Facts::new(shelf.clone(), Arc::new(|| "2027-01-01T09:30:00Z".parse().unwrap()))
}

fn value(says: impl Into<serde_json::Value>) -> Fact {
    Fact::new(says, Kind::Asserted, Status::Proposed)
}

fn words(words: &str) -> Search {
    Search { words: words.into(), ..Search::default() }
}

fn trashed(mut fact: Fact) -> Fact {
    fact.value["_artifact"]["trashed"] = true.into();
    fact
}

/// The answer from the index for someone who may see all.
fn ask(index: &Index, shelf: &Shelf, search: &Search, limit: usize) -> Found {
    let fitting = index.fitting(search, limit, |_| true).unwrap();
    found(&facts(shelf), fitting, index.stands().unwrap().upto).unwrap()
}

fn finds(index: &Index, shelf: &Shelf, asked: &str) -> Vec<String> {
    let found = ask(index, shelf, &words(asked), 100);
    assert_eq!(found.total, found.facts.len());
    found.facts.iter().map(|seen| seen.record.key.to_string()).collect()
}

/// Scenario: saved-index: Words that the page search does not know
#[test]
fn a_fact_that_is_no_page_is_found_by_signs_and_parts() {
    let shelf = Shelf::new();
    let mut cost = value(serde_json::json!({"monthly_cost": "20%"}));
    cost.evidence = vec![Evidence { source: "invoice-7.pdf".into(), quote: None }];
    shelf.save("costs/tea", cost);
    shelf.save("teas/ash", page("Ash", "x"));
    let (index, _) = shelf.fresh(500);
    for asked in ["20%", "y_c", "7.p", "v", "MONTHLY 7", "sts/t", ""] {
        assert_eq!(finds(&index, &shelf, asked)[0], "costs/tea", "{asked}");
    }
    assert_eq!(finds(&index, &shelf, "2%"), Vec::<String>::new());
}

/// Scenario: saved-index: A page goes into the trash and comes back
#[test]
fn what_is_in_the_trash_is_not_found() {
    let shelf = Shelf::new();
    shelf.save("teas/ash", page("Ash", "walnut"));
    let (mut index, _) = shelf.fresh(500);
    assert_eq!(finds(&index, &shelf, "walnut"), ["teas/ash"]);
    shelf.save("teas/ash", trashed(page("Ash", "walnut")));
    fill(&mut index, &shelf, 500);
    assert_eq!(finds(&index, &shelf, "walnut"), Vec::<String>::new());
    assert_eq!(finds(&index, &shelf, ""), Vec::<String>::new(), "it is not counted either");
    let lines = "SELECT count(*) FROM says";
    let lines: i64 = index.connection.query_row(lines, [], |row| row.get(0)).unwrap();
    assert_eq!(lines, 0, "its words are gone from the file");
    shelf.save("teas/ash", page("Ash", "walnut"));
    fill(&mut index, &shelf, 500);
    assert_eq!(finds(&index, &shelf, "walnut"), ["teas/ash"]);
}

/// Scenario: saved-index: A reader may not see a place
#[test]
fn what_a_reader_may_not_see_is_in_no_part_of_an_answer() {
    let shelf = Shelf::new();
    for name in ["open/a", "open/c", "shut/b", "shut/d"] {
        shelf.save(name, value("walnut"));
    }
    shelf.save("shut/torn", value("walnut"));
    *shelf.torn.lock().unwrap() = Some(key("shut/torn"));
    let (index, _) = shelf.fresh(500);
    let look = |search: &Search, limit| {
        let may_see = |one: &Key| !one.is_within(&key("shut"));
        let fitting = index.fitting(search, limit, may_see).unwrap();
        found(&facts(&shelf), fitting, index.stands().unwrap().upto).unwrap()
    };
    let all = look(&words("walnut"), 100);
    assert_eq!(all.total, 2);
    assert_eq!(all.unreadable, []);
    assert!(!serde_json::to_string(&all).unwrap().contains("shut"));
    let first = look(&words("walnut"), 1);
    assert_eq!((first.total, first.next), (2, Some(key("open/a"))));
    let last = look(&Search { after: Some(key("open/a")), ..words("walnut") }, 1);
    assert_eq!((last.total, last.next), (1, None), "nothing tells that more comes");
    let shut = look(&Search { scope: Some(key("shut")), ..words("") }, 100);
    assert_eq!((shut.total, shut.facts.len(), shut.unreadable.len()), (0, 0, 0));
    // Whoever may see all is told of all.
    let all = ask(&index, &shelf, &words("walnut"), 100);
    assert_eq!((all.total, all.unreadable.len()), (4, 1));
}

/// Scenario: saved-index: Any question is asked twice
#[test]
fn a_row_that_the_store_cannot_show_is_no_answer() {
    let shelf = Shelf::new();
    shelf.save("teas/ash", value("walnut"));
    shelf.save("teas/oak", value("walnut"));
    let (index, _) = shelf.fresh(500);
    // It breaks after the index took it in, and no commit says so.
    *shelf.torn.lock().unwrap() = Some(key("teas/oak"));
    let fitting = index.fitting(&words("walnut"), 100, |_| true).unwrap();
    assert_eq!(found(&facts(&shelf), fitting, shelf.last()), None);
}

/// Scenario: saved-index: Any question is asked twice
#[test]
fn the_index_finds_what_a_look_at_every_fact_finds() {
    let seed = u64::from_str_radix(&random().unwrap()[..15], 16).unwrap();
    let state = Cell::new(seed);
    let below = |most: usize| {
        let next =
            state.get().wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        state.set(next);
        usize::try_from(next >> 33).unwrap() % most
    };
    let names = ["a", "a/b", "teas/a", "teas/b", "teas/old/c", "costs/20", "costs/d", "notes", "notes/e"];
    let asked = ["", "", "20", "20%", "cafe 20", "y_c", "7.p", "e", "da nang", "tea", "teas/", "true", "zz"];
    let scopes = [None, None, None, Some("teas"), Some("costs"), Some("a"), Some("nowhere")];
    let (mut rows, mut decided, mut stale, mut torn, mut more) = (0, 0, 0, 0, 0);
    let enough = |seen: [usize; 5]| seen.iter().all(|seen| *seen > 20);
    // Six rounds are nearly always enough of everything. If chance gave too little of one, it goes on.
    for round in 0..30 {
        if round >= 6 && enough([rows, decided, stale, torn, more]) {
            break;
        }
        let shelf = Shelf::new();
        let mut index = open(&shelf.folder, &shelf);
        for step in 0..80 {
            let name = names[below(names.len())];
            match (below(9), shelf.version(name)) {
                (0..=3, _) | (_, None) => {
                    let mut fact = match below(4) {
                        0 => value("20% Café"),
                        1 => value(serde_json::json!({"monthly_cost": step, "in": ["Đà Nẵng", true]})),
                        _ => page("Green tea", &format!("Steep {step} min")),
                    };
                    fact.status = [Status::Proposed, Status::Supported, Status::Wrong][below(3)];
                    if below(2) == 0 {
                        fact.evidence =
                            vec![Evidence { source: "invoice-7.pdf".into(), quote: Some("20".into()) }];
                    }
                    let source = names[below(names.len())];
                    if let Some(now) = shelf.version(source).filter(|_| below(2) == 0 && source != name) {
                        fact = on(fact, &[(source, now.saturating_sub(below(2) as u64).max(1))]);
                    }
                    shelf.save(name, fact);
                }
                (4, Some(_)) => {
                    let to = names[below(names.len())];
                    let decision = Review::decision_key(&key(to));
                    // Where another one stood before, no page can move to.
                    let there = [key(to), decision];
                    let there = block_on(shelf.get_many(&there, factkeep_contract::At::Latest)).unwrap();
                    if there.iter().all(Option::is_none) {
                        if below(2) == 0 { shelf.go(name, to) } else { shelf.rename(name, to) }
                    }
                }
                (5, Some(_)) => shelf.save(name, trashed(page("Green tea", "Steep 20 min"))),
                (_, Some(_)) => {
                    let act = if below(3) == 0 { Act::Refuse } else { Act::Approve };
                    shelf.decide(name, act);
                }
            }
            if below(5) > 0 {
                continue;
            }
            *shelf.torn.lock().unwrap() = None;
            // Sometimes one cannot be read from the commit on that says so.
            if below(6) == 0 {
                let last = names.iter().find(|name| shelf.version(name).is_some());
                *shelf.torn.lock().unwrap() = last.map(|name| key(name));
            }
            if shelf.torn.lock().unwrap().is_some() {
                // What was read before stays in a file that follows, so this one begins anew.
                index = shelf.fresh(1 + below(9)).0;
            } else {
                fill(&mut index, &shelf, 1 + below(9));
            }
            for _ in 0..8 {
                let search = Search {
                    words: asked[below(asked.len())].into(),
                    scope: scopes[below(scopes.len())].map(key),
                    by: [None, None, Some("ANA".into()), Some("zoe".into())][below(4)].clone(),
                    after: (below(4) == 0).then(|| key(names[below(names.len())])),
                    ..Search::default()
                };
                let limit = 1 + below(5);
                let before = block_on(facts(&shelf).find(&search, limit)).unwrap();
                let now = ask(&index, &shelf, &search, limit);
                assert_eq!(now, before, "seed {seed}, round {round}, step {step}: {search:?}, {limit}");
                rows += now.facts.len();
                decided += now.facts.iter().filter(|one| one.decision.is_some()).count();
                stale += now.facts.iter().filter(|one| !one.reasons.is_empty()).count();
                torn += now.unreadable.len();
                more += usize::from(now.next.is_some());
            }
            if shelf.torn.lock().unwrap().take().is_some() {
                index = shelf.fresh(500).0;
            }
        }
    }
    let seen = [rows, decided, stale, torn, more];
    assert!(enough(seen), "seed {seed}: too little came up: {seen:?}");
}
