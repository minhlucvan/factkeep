use factkeep_contract::{Covers, Evidence, Kind, Value};
use serde_json::json;

use super::words::check_told;
use super::*;
use crate::testing::{decision, key, moved, record};

/// Agents that write below `shop/market`, with these checks.
fn mandate(checks: &Value) -> Mandate {
    let covers = Covers { scope: Some(key("shop/market")), from: vec![key("agents")] };
    let mandate = json!({"covers": covers, "until": "2026-06-30", "check": checks});
    serde_json::from_value(mandate).unwrap()
}

fn agent(name: &str) -> Author {
    Author { agent: Some(name.into()), ..Author::default() }
}

fn said(value: impl Into<Value>) -> Fact {
    Fact::new(value, Kind::Asserted, Status::Proposed)
}

/// A version of the price of tea, in a commit with the same number.
fn price(name: &str, version: u64, value: impl Into<Value>, by: Author) -> Record {
    Record {
        fact: said(value),
        by,
        commit: factkeep_contract::CommitId(version),
        ..record(name, version, &[])
    }
}

const TEA: &str = "shop/market/tea";

fn ruling(about: u64, accepted: bool, again: Option<u64>) -> Record {
    let link = |name: &str, version| Dependency::new(key(name), Version(version));
    let ruling = Ruling {
        mandate: link("mandates/tea", 1),
        given_by: "people/ana".into(),
        accepted,
        stopped: None,
        checks: Vec::new(),
        sample: false,
        again: again.map(Version),
        around: Vec::new(),
        also: Vec::new(),
    };
    let commit = factkeep_contract::CommitId(about);
    Record {
        fact: ruling.fact(link(TEA, about)),
        commit,
        key: Ruling::key(&key(TEA)),
        ..record("x", about, &[])
    }
}

/// A decision of Ana, after the version with this number.
fn ana(version: u64, act: Act, about: u64) -> Record {
    let by = Author { person: Some("people/ana".into()), ..Author::default() };
    Record { by, commit: factkeep_contract::CommitId(about), ..decision(TEA, version, act, about) }
}

/// What a check says about the next price of tea.
fn check_of(
    rule: &Value,
    past: Past<'_>,
    value: impl Into<Value>,
    other: Option<&Against<'_>>,
) -> (Says, String) {
    let mandate = mandate(&json!([rule]));
    let (at, fact, by) = (key(TEA), said(value), agent("agents/market"));
    let offered = Offered { key: &at, fact: &fact, by: &by, sources: &[], past };
    let checked = checked(&mandate.checks[0], &offered, other);
    assert_eq!(checked.with.is_some(), other.is_some());
    (checked.says, checked.why)
}

fn covered(name: &str, by: &Author, sources: &[Key], from: &str, scope: Option<&str>) -> bool {
    let mut mandate = mandate(&json!([]));
    mandate.covers = Covers { scope: scope.map(key), from: vec![key(from)] };
    let (at, fact) = (key(name), said(4));
    covers(&mandate, &Offered { key: &at, fact: &fact, by, sources, past: Past::default() })
}

#[test]
fn a_mandate_covers_its_scope_and_its_writers() {
    let reader = agent("agents/reader");
    let news = [key("sys/sources/tea-news")];
    assert!(covered(TEA, &reader, &[], "agents/reader", Some("shop/market")));
    assert!(covered(TEA, &reader, &[], "agents", None));
    assert!(covered(TEA, &reader, &news, "sys/sources/tea-news", Some("shop")));
    assert!(!covered(TEA, &reader, &[], "sys/sources/tea-news", Some("shop")));
    assert!(!covered(TEA, &reader, &[], "agents/read", Some("shop")));
    assert!(!covered(TEA, &reader, &[], "agents", Some("shop/mark")));
    assert!(!covered(TEA, &Author::default(), &[], "agents", None), "nobody knows who that is");
}

#[test]
fn what_gives_power_is_covered_by_nothing() {
    for place in [
        "sys/mandates/tea",
        "mandates/tea",
        "shop/mandates/prices/tea",
        "sys/folders/desk",
        "sys/sources/tea-news",
        "shop/plugins/feeds",
        "agents/reader",
        "agents/reader/notes",
        "handbook/start",
        "shop/how-we-work",
        "shop/playbooks/order",
        "shop/tips/round",
        "types/price",
        "agents/reader/skills/read",
        "agents/reader/tools/fetch",
        "agents/reader/places",
        "prices/collection.rules",
        "collection.rules",
    ] {
        assert!(!covered(place, &agent("agents/reader"), &[], "agents", None), "{place}");
    }
}

#[test]
fn a_number_moves_only_so_far() {
    let before = [price(TEA, 1, 4, agent("agents/market"))];
    let accepted = [ruling(1, true, None)];
    let past = Past { versions: &before, decisions: &[], rulings: &accepted };
    let rule = json!({"rule": "moves-at-most", "percent": 20});
    let (says, why) = check_of(&rule, past, 9, None);
    assert_eq!(
        (says, &*why),
        (Says::No, "it moves from 4 to 9, by 125 percent, and 20 percent is the limit")
    );
    for (value, says) in [
        (json!(4.8), Says::Yes),
        (json!(4.800_000_01), Says::No),
        (json!(3.2), Says::Yes),
        (json!("4 EUR"), Says::No),
        (json!("much"), Says::Unsure),
        (json!("1.500"), Says::Unsure),
        (json!([4]), Says::Unsure),
        (json!(1e40), Says::Unsure),
    ] {
        assert_eq!(check_of(&rule, past, value.clone(), None).0, says, "{value}");
    }
    assert_eq!(check_of(&rule, Past::default(), 4, None).0, Says::Unsure, "it moves from nothing");
}

#[test]
fn units_and_other_fields_must_stay() {
    let rule = json!({"rule": "moves-at-most", "percent": 20});
    for (old, new, says) in [
        (json!("4 EUR"), json!("4.50 EUR"), Says::Yes),
        (json!("4 EUR"), json!("4 USD"), Says::No),
        (json!("€4"), json!("€ 4,40"), Says::Yes),
        (json!({"price": 4, "in": "EUR"}), json!({"price": 4.1, "in": "EUR"}), Says::Yes),
        (json!({"price": 4, "in": "EUR"}), json!({"price": 4.1, "in": "USD"}), Says::No),
        (json!({"low": 4, "high": 5}), json!({"low": 4, "high": 5.1}), Says::Unsure),
        (json!(0), json!(1), Says::Unsure),
    ] {
        let before = [price(TEA, 1, old.clone(), agent("agents/market"))];
        let accepted = [ruling(1, true, None)];
        let past = Past { versions: &before, decisions: &[], rulings: &accepted };
        assert_eq!(check_of(&rule, past, new.clone(), None).0, says, "{old} to {new}");
    }
}

/// `by` is the check that let the second version through.
fn after_a_step(by: &str) -> Vec<Record> {
    let mut second = ruling(2, true, None);
    let mut said = Ruling::read(&second.fact).unwrap();
    said.checks = vec![Checked { check: by.into(), says: Says::Yes, why: "it fits".into(), with: None }];
    second.fact = said.fact(Dependency::new(key(TEA), Version(2)));
    vec![ruling(1, true, None), second]
}

/// Scenario: mandates: Small steps add up
#[test]
fn small_steps_do_not_add_up() {
    let market = || agent("agents/market");
    let versions = [price(TEA, 1, 4, market()), price(TEA, 2, 4.7, market())];
    let rule = json!({"rule": "moves-at-most", "percent": 20});
    let says = |rulings: &[Record], decisions: &[Record], value: f64| {
        check_of(&rule, Past { versions: &versions, decisions, rulings }, value, None)
    };
    let stepped = after_a_step("moves-at-most");
    assert_eq!(says(&stepped, &[], 4.75).0, Says::Yes);
    let (said, why) = says(&stepped, &[], 5.5);
    assert!(said == Says::No && why.contains("from 4 to 5.5") && why.contains("version 1"), "{why}");
    // Another check, or a person, sets a new start.
    assert_eq!(says(&after_a_step("one-of"), &[], 5.5).0, Says::Yes);
    assert_eq!(says(&stepped, &[ana(1, Act::Approve, 2)], 5.5).0, Says::Yes);
    // Without such a start only the step counts.
    assert_eq!(says(&stepped, &[ana(1, Act::Refuse, 1)], 5.5).0, Says::Yes);
}

/// Else 4, 9 and 10 would be two steps, of which the second is small.
#[test]
fn a_value_that_waits_is_no_step() {
    let market = || agent("agents/market");
    let versions = [price(TEA, 1, 4, market()), price(TEA, 2, 9, market())];
    let rulings = [ruling(1, true, None), ruling(2, false, None)];
    let past = Past { versions: &versions, decisions: &[], rulings: &rulings };
    let rule = json!({"rule": "moves-at-most", "percent": 20});
    let (says, why) = check_of(&rule, past, 10, None);
    assert!(says == Says::No && why.contains("from 4 to 10"), "{why}");
    let approved = [ana(1, Act::Approve, 2)];
    assert_eq!(check_of(&rule, Past { decisions: &approved, ..past }, 10, None).0, Says::Yes);
}

#[test]
fn lists_quotes_and_new_facts() {
    let one_of = json!({"rule": "one-of", "values": [4, "green"]});
    for (value, says) in [(json!(4.0), Says::Yes), (json!("green"), Says::Yes), (json!("4"), Says::No)] {
        assert_eq!(check_of(&one_of, Past::default(), value.clone(), None).0, says, "{value}");
    }
    let new_only = json!({"rule": "new-only"});
    let there = [price(TEA, 1, 4, agent("agents/market"))];
    let past = Past { versions: &there, ..Past::default() };
    assert_eq!(check_of(&new_only, Past::default(), 4, None).0, Says::Yes);
    assert_eq!(check_of(&new_only, past, 5, None).0, Says::No);

    let mandate = mandate(&json!([{"rule": "said-by", "names": ["people"]}]));
    let quoted = |source: &str, quote: Option<&str>| {
        let evidence = vec![Evidence { source: source.into(), quote: quote.map(str::to_owned) }];
        let (at, by, fact) = (key(TEA), agent("agents/market"), Fact { evidence, ..said(4) });
        let offered = Offered { key: &at, fact: &fact, by: &by, sources: &[], past: Past::default() };
        checked(&mandate.checks[0], &offered, None).says
    };
    assert_eq!(quoted("people/ana", Some("Tea is 4.")), Says::Yes);
    assert_eq!(quoted("people/ana", Some(" ")), Says::Unsure);
    assert_eq!(quoted("people/ana", None), Says::Unsure);
    assert_eq!(quoted("https://example.org", Some("Tea is 4.")), Says::No);
}

fn against(
    first: Option<&str>,
    own: impl Into<Value>,
    other: &Record,
    doubt: Option<&str>,
) -> (Says, String) {
    let mut rule = json!({"rule": "agrees-with", "scope": "shop/supplier", "percent": 2});
    if let Some(first) = first {
        rule["first"] = first.into();
    }
    check_of(
        &rule,
        Past::default(),
        own,
        Some(&Against { record: other, sources: &[], doubt, is_from_a_person: true }),
    )
}

/// Scenario: mandates: Two sources agree
#[test]
fn two_sources_agree() {
    let supplier = price("shop/supplier/tea", 3, 4.05, agent("agents/supplier"));
    let (says, why) = against(None, 4.00, &supplier, None);
    assert!(says == Says::Yes && why.contains("`shop/supplier/tea` version 3 says 4.05"), "{why}");
}

#[test]
fn two_sources_disagree() {
    let supplier = price("shop/supplier/tea", 3, 6, agent("agents/supplier"));
    let (says, why) = against(None, 4, &supplier, None);
    assert!(says == Says::No && why.contains("it says 4, and") && why.contains("says 6"), "{why}");
    assert!(why.ends_with("a person decides"), "{why}");
}

/// Scenario: mandates: The supplier ranks higher
#[test]
fn the_supplier_ranks_higher() {
    let supplier = price("shop/supplier/tea", 3, 4, agent("agents/supplier"));
    let (says, why) = against(Some("shop/supplier"), 6, &supplier, None);
    assert!(says == Says::No && why.ends_with("ranks higher, so 4 counts"), "{why}");
    let (says, why) = against(Some("shop/market"), 6, &supplier, None);
    assert!(says == Says::Yes && why.ends_with("ranks higher, so 6 counts"), "{why}");
}

#[test]
fn another_source_that_proves_nothing_is_a_doubt() {
    let supplier = |by| price("shop/supplier/tea", 3, 4, agent(by));
    let silent = json!({"rule": "agrees-with", "scope": "shop/supplier", "percent": 2});
    assert_eq!(check_of(&silent, Past::default(), 4, None).0, Says::Unsure);
    let (says, why) = against(None, 4, &supplier("agents/supplier"), Some("is stale"));
    assert_eq!((says, &*why), (Says::Unsure, "`shop/supplier/tea` version 3 is stale"));
    assert_eq!(against(None, 4, &supplier("agents/market"), None).0, Says::Unsure, "one agent, twice");
}

#[test]
fn the_other_fact_has_the_same_name() {
    let mandate = mandate(&json!([{"rule": "agrees-with", "scope": "shop/supplier", "percent": 2}]));
    let other = |at: &str| compares_with(&mandate, &mandate.checks[0], &key(at)).unwrap();
    assert_eq!(other(TEA), key("shop/supplier/tea"));
    assert_eq!(other("shop/market/green/2026"), key("shop/supplier/green/2026"), "there is one for each tea");
}

/// Scenario: mandates: A person had approved the price
#[test]
fn what_a_person_approved_is_theirs() {
    let market = || agent("agents/market");
    let versions = [price(TEA, 1, 4, market()), price(TEA, 2, 5, market())];
    let decisions = [ana(1, Act::Approve, 1)];
    let past = Past { versions: &versions, decisions: &decisions, rulings: &[] };
    let (at, fact, by) = (key(TEA), said(6), market());
    let offered = Offered { key: &at, fact: &fact, by: &by, sources: &[], past };
    let mut mandate = mandate(&json!([]));
    let why = kept_by_a_person(&mandate, &offered).unwrap();
    assert_eq!((why.by, &*why.why), (StoppedBy::Person, "people/ana approved version 1, which came before"));
    mandate.over_people = true;
    assert_eq!(kept_by_a_person(&mandate, &offered), None);

    // What a person refused does not come back, whatever the mandate says.
    let decisions = [ana(1, Act::Refuse, 1)];
    let again = said(4.0);
    let past = Past { decisions: &decisions, ..past };
    let offered = Offered { fact: &again, past, ..offered };
    assert!(kept_by_a_person(&mandate, &offered).unwrap().why.contains("refused this value in version 1"));
}

#[test]
fn what_a_person_wrote_is_theirs_unless_they_only_brought_it_back() {
    let person = Author { person: Some("people/ana".into()), ..Author::default() };
    let versions = [price(TEA, 1, 4, agent("agents/market")), price(TEA, 2, 5, person)];
    let (at, fact, by) = (key(TEA), said(6), agent("agents/market"));
    let stopped = |rulings: &[Record]| {
        let past = Past { versions: &versions, decisions: &[], rulings };
        kept_by_a_person(
            &mandate(&json!([])),
            &Offered { key: &at, fact: &fact, by: &by, sources: &[], past },
        )
    };
    assert!(stopped(&[]).unwrap().why.contains("wrote version 2"));
    assert_eq!(stopped(&[ruling(2, true, Some(1))]), None);
}

/// Scenario: mandates: An accepted page moves to where agents work by it
#[test]
fn no_ruling_counts_where_agents_work_by_it() {
    let is_accepted = |to: &str, left: &[(&str, u64, i64)], again| {
        let versions = [moved(1, price(to, 1, 4, agent("agents/market")), left)];
        let ruling = Record { key: Ruling::key(&key(to)), ..ruling(1, true, again) };
        accepted_by(Version(1), Past { versions: &versions, decisions: &[], rulings: &[ruling] }).is_some()
    };
    for again in [None, Some(1)] {
        for to in ["handbook/tea", "shop/tips/tea", "types/tea", "shop/playbooks/tea"] {
            assert!(!is_accepted(to, &[(TEA, 1, 5)], again), "{to}");
        }
        assert!(is_accepted("shop/old/tea", &[(TEA, 1, 5)], again));
        assert!(
            is_accepted("shop/old/tea", &[(TEA, 1, 5), ("handbook/tea", 1, 6)], again),
            "it came out again"
        );
    }
}

#[test]
fn a_ruling_is_about_one_version() {
    let market = || agent("agents/market");
    let versions = [price(TEA, 1, 4, market()), price(TEA, 2, 5, market())];
    let rulings = [ruling(1, true, None)];
    let past = Past { versions: &versions, decisions: &[], rulings: &rulings };
    let is_accepted = |version, past| accepted_by(Version(version), past).is_some();
    assert!(is_accepted(1, past) && !is_accepted(2, past));
    let refused = [ana(1, Act::Refuse, 1)];
    assert!(!is_accepted(1, Past { decisions: &refused, ..past }), "a person has the last word");
    assert_eq!(past.before(Version(2)).versions.len(), 1);
    assert_eq!(past.before(Version(1)).rulings.len(), 0);
}

#[test]
fn a_correction_stays_one() {
    let person = Author { person: Some("people/ana".into()), ..Author::default() };
    let market = || agent("agents/market");
    let versions = [price(TEA, 1, 4, market()), price(TEA, 2, 5, person), price(TEA, 3, 6, market())];
    assert!(is_corrected(Version(1), &versions, &[]));
    assert!(!is_corrected(Version(2), &versions, &[]) && !is_corrected(Version(3), &versions, &[]));
    let changed_mind = [ana(1, Act::Refuse, 3), ana(2, Act::Approve, 3)];
    assert!(is_corrected(Version(3), &versions, &changed_mind));
    let corrections = Corrections { allowed: 2, of_last: 50 };
    assert!(!stops(2, corrections) && stops(3, corrections));
}

/// The page of a mandate in one of its versions. What it says is in its file, and nobody asks for that here.
fn page(name: &str, version: u64, trashed: bool) -> Record {
    let folder = json!({"mandate.toml": {"sha256": "0".repeat(64), "size": version}});
    let mut artifact = json!({"title": "Tea", "body": {"folder": folder}});
    if trashed {
        artifact["trashed"] = json!(true);
    }
    price(name, version, json!({"_artifact": artifact}), agent("agents/market"))
}

fn yes(name: &str, about: u64) -> Record {
    let commit = factkeep_contract::CommitId(about + 1);
    let mut yes = Record { key: Review::decision_key(&key(name)), commit, ..ana(about, Act::Approve, about) };
    yes.fact.rests_on[0].key = key(name);
    yes
}

#[test]
fn the_approved_version_counts() {
    const AT: &str = "mandates/tea";
    let versions = [page(AT, 1, false), page(AT, 2, false)];
    assert!(mandate_that_counts(&versions, &[]).is_none());
    let at_once = Record { commit: factkeep_contract::CommitId(1), ..yes(AT, 1) };
    assert!(mandate_that_counts(&versions, &[at_once]).is_none(), "nobody was shown it before");
    let decisions = [yes(AT, 1)];
    let (record, by) = mandate_that_counts(&versions, &decisions).unwrap();
    assert_eq!((record.version, by.by.person.as_deref()), (Version(1), Some("people/ana")));
}

/// Scenario: mandates: It goes away and comes back
#[test]
fn a_mandate_from_the_trash_asks_again() {
    const AT: &str = "mandates/tea";
    let all = [page(AT, 1, false), page(AT, 2, true), page(AT, 3, false)];
    let first = [yes(AT, 1)];
    assert!(mandate_that_counts(&all[..1], &first).is_some());
    assert!(mandate_that_counts(&all[..2], &first).is_none(), "it is in the trash");
    assert!(mandate_that_counts(&all, &first).is_none(), "the yes from before does not come back");
    assert!(mandate_that_counts(&all, &[yes(AT, 1), yes(AT, 3)]).is_some());
}

/// Scenario: mandates: It is moved in
#[test]
fn a_yes_from_another_place_makes_no_mandate() {
    let mut versions = [moved(1, page("mandates/tea", 1, false), &[("notes/tea", 1, 7)])];
    assert!(mandate_that_counts(&versions, &[yes("notes/tea", 1)]).is_none());
    let later = Record { commit: factkeep_contract::CommitId(8), ..yes("mandates/tea", 1) };
    assert!(mandate_that_counts(&versions, &[yes("notes/tea", 1), later.clone()]).is_some());
    versions = [moved(1, page("notes/tea", 1, false), &[("mandates/tea", 1, 9)])];
    assert!(mandate_that_counts(&versions, &[later]).is_none(), "it left");
}

#[test]
fn a_mandate_holds_two_files() {
    let problem = |names: &[&str]| mandate_files_problem(names.iter().copied());
    assert_eq!(problem(&["README.md", "mandate.toml"]), None);
    assert_eq!(problem(&["mandate.toml"]), None);
    for (names, says) in [
        (&["README.md"][..], "no `mandate.toml`"),
        (&["mandate.toml", "scripts/check.js"][..], "runs no scripts"),
        (&["mandate.toml", "notes.md"][..], "holds only `mandate.toml` and `README.md`"),
    ] {
        assert!(problem(names).unwrap().contains(says), "{names:?}");
    }
}

#[test]
fn a_mandate_works_where_it_stands() {
    let at = |place: &str, scope: Option<&str>| {
        let mut one = mandate(&json!([]));
        one.covers.scope = scope.map(key);
        (mandate_problem(&key(place), &one), works_at(&key(place), one).covers.scope)
    };
    assert_eq!(at("mandates/all", None), (None, None));
    assert_eq!(at("money/mandates/all", None), (None, Some(key("money"))));
    assert_eq!(at("money/mandates/eu", Some("money/eu")), (None, Some(key("money/eu"))));
    for (place, scope, says) in [
        ("money/mandates/prices", "shop/market", "hand it in at `mandates/prices`"),
        ("mandates/rules", "handbook", "always needs a person"),
        ("mandates/rules", "handbook/prices", "always needs a person"),
        ("mandates/rules", "agents", "always needs a person"),
        ("mandates/rules", "shop/mandates", "always needs a person"),
        ("mandates/rules", "sys/tasks", "belongs to Factkeep"),
    ] {
        assert!(at(place, Some(scope)).0.unwrap().contains(says), "{place} for {scope}");
    }
}

/// Scenario: mandates: What a yes would mean
#[test]
fn one_sentence_says_what_counts_without_a_look() {
    let mut wide = mandate(&json!([]));
    assert_eq!(
        in_words(&wide),
        "Up to 100 changes a day from all agents below shop/market count at once, and nobody looks at them before."
    );
    wide.covers = Covers { scope: None, from: vec![key("agents/reader"), key("sys/sources/tea-news")] };
    (wide.per_day, wide.over_people) = (1, true);
    assert_eq!(
        in_words(&wide),
        "Up to 1 change a day from agents/reader and sys/sources/tea-news in all open pages counts at once, and \
         nobody looks at it before. That includes new versions of what people wrote or approved, and putting such a page into the trash. Closed \
         spaces need a mandate of their own."
    );
    let checked = mandate(&json!([{"rule": "one-of", "values": [4]}]));
    assert_eq!(
        in_words(&checked),
        "Up to 100 changes a day from all agents below shop/market count at once if they pass 1 check, and nobody \
         looks at them before."
    );
    let quoted = mandate(&json!([{"rule": "said-by", "names": ["people"]}]));
    let last = "The agent itself gives the quote, and nobody compares it with the source.";
    assert!(in_words(&quoted).ends_with(last) && !in_words(&checked).contains("quote"));
    let steps = mandate(&json!([{"rule": "moves-at-most", "percent": 20}]));
    assert!(in_words(&steps).ends_with("if nobody has ever approved the value."));
}

#[test]
fn nothing_of_our_own_is_ever_covered() {
    for name in [
        "sys/suggestions/a",
        "sys/messages/agents/a/1",
        "sys/steps/a",
        "sys/access/a",
        "sys/views/a",
        "sys/anything-new/a",
        "sys",
    ] {
        assert!(needs_a_person_always(&key(name)), "{name}");
    }
    // Neither is a draft, such as a page that came with sending work back, by a mandate for all that agents write.
    let by = agent("agents/market");
    assert!(covered(TEA, &by, &[], "agents", None) && !covered("sys/drafts/a/1", &by, &[], "agents", None));
}

/// Each kind of check has words of its own, with its limit in them.
#[test]
fn each_check_is_told_with_its_limit() {
    for (check, name, says) in [
        (
            json!({"rule": "moves-at-most", "percent": 20}),
            "Changes only a little",
            "By at most 20 percent, up or down",
        ),
        (json!({"rule": "one-of", "values": [4, "four"]}), "One of these", "4 or “four”"),
        (
            json!({"rule": "agrees-with", "scope": "shop/supplier", "percent": 2}),
            "Agrees with another place",
            "The same page in shop/supplier says the same, or at most 2 percent more or less",
        ),
        (
            json!({"rule": "agrees-with", "scope": "shop/a", "percent": 0, "first": "shop/b"}),
            "Agrees with another place",
            "The same page in shop/a says the same. If not, shop/b counts",
        ),
        (
            json!({"rule": "said-by", "names": ["people", "sys/sources/tea-news"]}),
            "Somebody said it",
            "With a quote from a person or sys/sources/tea-news",
        ),
        (json!({"rule": "new-only"}), "Only new", "It replaces nothing"),
        (json!({"tool": "shop/plugins/feeds/unit"}), "A script says yes", "shop/plugins/feeds/unit"),
        (
            json!({"judge": "agents/checker", "instructions": "if it is a price"}),
            "Another agent says yes",
            "agents/checker: “if it is a price”",
        ),
    ] {
        let told = check_told(&check);
        assert_eq!(
            (told.name.as_deref(), words::in_one_line(&told.says)),
            (Some(name), says.to_owned()),
            "{check}"
        );
    }
}

/// Scenario: trust-page: A check that the page does not know
#[test]
fn a_check_that_nobody_knows_is_told_as_it_was_written() {
    let newer = json!({"rule": "fits-the-season", "months": 3});
    let told = check_told(&newer);
    assert_eq!((told.name, words::in_one_line(&told.says)), (None, newer.to_string()));
}

#[test]
fn a_mandate_is_told_from_what_it_says() {
    let mut own = mandate(&json!([]));
    own.per_day = 20;
    let begins = "Changes from all agents in shop/market";
    assert_eq!(words::in_one_line(&words::covers_in_words(&own)), begins);
    let whole = format!("{begins} are taken over without asking you, until 2026-06-30. At most 20 a day.");
    assert_eq!(words::in_one_line(&words::told(&own)), whole);
    own.over_people = true;
    own.covers.scope = None;
    own.covers.from = vec![key("agents/reader"), key("people/ana"), key("sys/sources/tea-news")];
    let words = words::in_one_line(&words::told(&own));
    assert!(
        words
            .starts_with("Changes from agents/reader, people/ana and sys/sources/tea-news in all open pages")
    );
    assert!(words.ends_with("That includes new versions of what people wrote or approved, and putting such a page into the trash."), "{words}");
}

/// Everything that asks which version counts asks this: the page, what waits, and a file outside.
#[test]
fn one_rule_says_which_version_has_a_yes() {
    let market = || agent("agents/market");
    let versions = [price(TEA, 1, 4, market()), price(TEA, 2, 5, market()), price(TEA, 3, 6, market())];
    let is = |number| Approval::Version(Version(number));
    let (yes, no) = (Act::Approve, Act::Refuse);
    let at = |commit, record: Record| Record { commit: factkeep_contract::CommitId(commit), ..record };
    let forged = |about| Record { by: market(), ..ana(1, yes, about) };
    for (decisions, rulings, expected) in [
        (vec![], vec![], Approval::Never),
        (vec![ana(1, yes, 1)], vec![], is(1)),
        (vec![ana(1, yes, 1)], vec![ruling(2, true, None)], is(2)),
        (vec![ana(1, yes, 3)], vec![ruling(2, true, None)], is(3)),
        (vec![], vec![ruling(2, true, None)], is(2)),
        (vec![], vec![ruling(2, false, None)], Approval::Never),
        (vec![ana(1, yes, 1), at(4, ana(2, no, 2))], vec![ruling(2, true, None)], is(1)),
        (vec![at(4, ana(1, no, 2))], vec![ruling(2, true, None)], Approval::TakenBack),
        (vec![ana(1, no, 3)], vec![], Approval::Never),
        (vec![ana(1, yes, 1), ana(2, Act::LetOn, 2)], vec![], is(1)),
        // It is not as if nobody had ever said yes.
        (vec![ana(1, yes, 1), ana(2, Act::TakeBack, 1)], vec![], Approval::TakenBack),
        (vec![ana(1, yes, 1), ana(2, yes, 2), at(3, ana(3, Act::TakeBack, 2))], vec![], is(1)),
        (vec![forged(3)], vec![], Approval::Never),
        (vec![ana(1, yes, 1), forged(3)], vec![], is(1)),
    ] {
        let past = Past { versions: &versions, decisions: &decisions, rulings: &rulings };
        assert_eq!(past.approval(), expected, "{decisions:?} {rulings:?}");
        let newest = versions.iter().rev().find(|one| past.has_a_yes(one.version));
        let named = if let Approval::Version(version) = expected { Some(version) } else { None };
        assert_eq!(newest.map(|one| one.version), named);
    }
    assert_eq!(Past::default().approval(), Approval::Never);
}

/// Where agents work by a page, neither a yes from before nor a mandate counts. But it had one.
#[test]
fn an_old_yes_is_no_yes_where_a_page_came_to() {
    let at = |to: &str, by_mandate: bool| {
        let versions = [moved(1, price(to, 1, 4, agent("agents/market")), &[(TEA, 1, 5)])];
        let rulings = [Record { key: Ruling::key(&key(to)), ..ruling(1, true, None) }];
        let decisions = [ana(1, Act::Approve, 1)];
        let past = Past { versions: &versions, decisions: &[], rulings: &[] };
        if by_mandate {
            Past { rulings: &rulings, ..past }.approval()
        } else {
            Past { decisions: &decisions, ..past }.approval()
        }
    };
    for by_mandate in [false, true] {
        assert_eq!(at("shop/old/tea", by_mandate), Approval::Version(Version(1)));
        assert_eq!(at("handbook/tea", by_mandate), Approval::TakenBack);
    }
}

/// A yes to the trash is one too, and the file goes there with it.
#[test]
fn a_yes_to_the_trash_names_that_version() {
    let versions = [page("notes/tea", 1, false), page("notes/tea", 2, true), page("notes/tea", 3, false)];
    let decisions = [yes("notes/tea", 1), yes("notes/tea", 2)];
    let which = |versions, decisions| Past { versions, decisions, rulings: &[] }.approval();
    assert_eq!(which(&versions[..2], &decisions[..1]), Approval::Version(Version(1)));
    assert_eq!(which(&versions[..2], &decisions), Approval::Version(Version(2)));
    assert_eq!(which(&versions, &decisions), Approval::Version(Version(2)), "it came back and waits");
}
