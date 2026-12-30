//! A space that somebody hands in as files: who reads what of it, and the one yes.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::sync::Arc;

use common::{World, agent, ana, block_on, key, who};
use factkeep_app::{SpaceNow, SpaceText};
use factkeep_contract::{
    Act, Collection, CommitId, Dependency, Expected, Fact, FactId, HandInEnd, KeptView, Key, Kind, Marks,
    Record, Review, Status, Store, Version, ViewNames, Write,
};
use factkeep_team::shapes::{
    BackHandIn, DecideHandIn, HandInShown, HandInSpace, HandedIn, Role, Who, WithdrawHandIn,
};
use factkeep_team::{Error, Team};
use serde_json::{Value, json};

over_both! {
    an_unchanged_folder_stores_nothing
    nothing_counts_before_the_yes
    a_yes_writes_all_of_it_at_once
    the_yes_holds_for_new_rules_and_checks_only
    nobody_says_yes_twice
    a_yes_to_what_nobody_read
    something_changed_before_the_yes
    only_a_closed_part_changed
    who_may_say_yes
    a_no_has_words
    only_the_author_takes_it_back
    a_yes_from_someone_who_does_not_see_all
    a_title_that_could_name_something_closed
    the_news_say_nothing_of_it
    nobody_writes_one_as_a_fact
    an_address_that_is_taken
    a_taken_address_tells_nothing_more
    a_text_that_was_approved_stays_approved
    one_that_nobody_can_read
    a_view_and_a_mandate_are_handed_in_as_files
    a_mandate_asks_for_its_own_yes
    an_approved_change_is_taken_back_as_a_whole
}

const KIND: &str = "types/variety/kind.toml";
const VIEWS: &str = "types/variety/collection.views";

fn bo() -> Who {
    who("people/bo", Role::Approve, "page")
}

fn guest() -> Who {
    who("people/guest", Role::Read, "page")
}

fn sees_all(_: &Key) -> bool {
    true
}

fn fact(title: &str, body: &Value) -> Fact {
    Fact::new(json!({"_artifact": {"title": title, "body": body}}), Kind::Derived, Status::Proposed)
}

fn variety(limit: u64) -> Fact {
    let sum = json!({"kind": {"key": "types/batch"}, "through": "b-1", "how": "sum", "field": "b-2"});
    let body = json!({"format": 4, "properties": [
        {"id": "p-1", "name": "Stock", "field": "stock", "type": "number", "max": limit},
        {"id": "p-2", "name": "Weight", "field": "weight", "type": "number", "from": sum}
    ], "kind": {"does": [{"id": "s-1", "words": "Look after what is quiet", "on": true, "rule": {
        "when": {"quiet": {"days": 30}},
        "then": {"tell": {"words": "Nobody looked", "for": {"is": "people/ana"}}}}}]}});
    fact("Views", &json!({"json": body}))
}

/// Varieties, and batches that lead to them. The rule of a variety waits for its own yes.
fn nursery<S: Store>(world: &World<S>) {
    world.put("types/variety", fact("Variety", &json!({"markdown": "What we grow.\n"})));
    world.put("types/batch", fact("Batch", &json!({"markdown": ""})));
    let batch = json!({"format": 4, "properties": [
        {"id": "b-1", "name": "Variety", "field": "variety", "type": "page", "to": {"key": "types/variety"}},
        {"id": "b-2", "name": "Kept", "field": "kept", "type": "number"}
    ]});
    world.put("types/batch/collection.views", fact("Views", &json!({"json": batch})));
    world.put(VIEWS, variety(100));
}

fn got<S: Store>(world: &World<S>, closed: impl Fn(&Key) -> bool) -> SpaceText {
    block_on(SpaceNow::read_with_files(&*world.store, common::kept, closed)).unwrap().files(&SpaceText::new())
}

fn edit(files: &mut SpaceText, path: &str, from: &str, to: &str) {
    let text = files.get_mut(path).unwrap();
    assert_eq!(text.matches(from).count(), 1, "{from} in\n{text}");
    *text = text.replace(from, to);
}

const ORDER: &str = r#"title = "Order"

[[property]]
name = "Variety"
type = "page"
to = "types/variety"
"#;

const ORDER_RULES: &str = r#"[[rule]]
says = "Ask what is quiet"
when = { quiet_days = 7 }
then = { tell = "Is it still open?", for = "people/ana" }
"#;

fn hand<S: Store>(world: &World<S>, by: &Who, got: SpaceText, here: SpaceText) -> Result<HandedIn, Error> {
    let ask = HandInSpace { title: "Orders, and less stock".into(), got, here };
    block_on(world.team.hand_in(by, &ask, sees_all))
}

/// An agent hands in a new kind and another limit.
fn waits<S: Store>(world: &World<S>) -> Key {
    nursery(world);
    let files = got(world, |_| false);
    let mut here = files.clone();
    edit(&mut here, KIND, "max = 100", "max = 80");
    here.insert("types/order/kind.toml".into(), ORDER.into());
    here.insert("types/order/README.md".into(), "What people ordered.\n".into());
    hand(world, &agent("writer"), files, here).unwrap().hand_in.unwrap().key
}

fn read<S: Store>(world: &World<S>, by: &Who, of: &Key) -> HandInShown {
    block_on(world.team.one_hand_in(by, of, sees_all)).unwrap()
}

/// What a person says who has read all that is there now.
fn says<S: Store>(world: &World<S>, by: &Who, of: &Key, yes: bool) -> DecideHandIn {
    let now = read(world, by, of);
    let text = if yes { String::new() } else { "Call it a purchase".into() };
    DecideHandIn { hand_in: of.clone(), saw: now.what.version, yes, shown: Some(now.shown()), text }
}

fn decide<S: Store>(world: &World<S>, by: &Who, ask: &DecideHandIn) -> Result<Dependency, Error> {
    block_on(world.team.decide_hand_in(by, ask, sees_all))
}

fn code<T: std::fmt::Debug>(done: Result<T, Error>) -> String {
    done.unwrap_err().report().code.to_owned()
}

fn limit<S: Store>(world: &World<S>) -> Value {
    json!(Collection::read(&world.get(VIEWS).unwrap().fact).unwrap().unwrap().properties[0].max)
}

fn last<S: Store>(world: &World<S>) -> CommitId {
    block_on(world.store.changed(CommitId(0), 1)).unwrap().last
}

fn marks<S: Store>(world: &World<S>, kind: &str) -> Vec<String> {
    let kept = world.get(Marks::key(&key(kind)).as_str()).and_then(|record| Marks::read(&record.fact));
    kept.map(|marks| marks.0.into_keys().collect()).unwrap_or_default()
}

/// Nobody but Ana may read this page.
fn walled<S: Store>(world: World<S>, page: &str) -> World<S> {
    let id = world.get(page).unwrap().id.unwrap();
    let may = move |who: &Who, page: &FactId| *page != id || who.name.as_str() == "people/ana";
    let team = Team::new(Arc::clone(&world.store), world.clock.clone()).with_walls(may);
    World { team, ..world }
}

/// Scenario: space-code: There and back
fn an_unchanged_folder_stores_nothing<S: Store>(world: World<S>) {
    nursery(&world);
    let (files, before) = (got(&world, |_| false), last(&world));
    let done = hand(&world, &agent("writer"), files.clone(), files.clone()).unwrap();
    assert_eq!((done.hand_in, last(&world)), (None, before));
    // Nobody hands in a mistake either.
    let mut here = files.clone();
    edit(&mut here, KIND, "max = 100", "max = \"many\"");
    let error = hand(&world, &agent("writer"), files.clone(), here).unwrap_err();
    assert!(error.to_string().contains("kind.toml, line "), "{error}");
    let refused = hand(&world, &guest(), files.clone(), files);
    assert_eq!((code(refused), last(&world)), ("forbidden".into(), before));
}

/// Scenario: space-code: The yes
fn nothing_counts_before_the_yes<S: Store>(world: World<S>) {
    let on = waits(&world);
    assert!(on.as_str().starts_with("sys/hand-ins/") && !on.as_str().contains("writer"), "{on}");
    assert_eq!((limit(&world), world.get("types/order").is_none()), (json!(100), true));
    let all = block_on(world.team.hand_ins(&guest(), sees_all)).unwrap();
    let one = &all.hand_ins[0];
    assert_eq!((all.hand_ins.len(), one, &one.what.key), (1, &read(&world, &guest(), &on), &on));
    assert_eq!(one.title.as_deref(), Some("Orders, and less stock"));
    assert_eq!((one.by.as_ref(), one.stuck.as_ref()), (Some(&key("agents/writer")), None));
    let says: Vec<&str> = one.differs.iter().map(|one| one.says.as_str()).collect();
    assert!(says.iter().any(|one| one.contains("A new kind: Order")), "{says:?}");
    assert!(says.iter().any(|one| one.contains("80")), "{says:?}");
    // Agents go by the texts, so whoever says yes has them on the screen.
    assert_eq!(one.texts.len(), 1);
    assert_eq!((one.texts[0].now.as_str(), &one.texts[0].before), ("What people ordered.\n", &None));
}

/// Scenario: space-code: The yes
fn a_yes_writes_all_of_it_at_once<S: Store>(world: World<S>) {
    let on = waits(&world);
    let before = last(&world);
    let done = decide(&world, &ana(), &says(&world, &ana(), &on, true)).unwrap();
    assert_eq!(
        (done.key.clone(), done.version, last(&world)),
        (on.clone(), Version(2), CommitId(before.0 + 1))
    );
    let wrote = ["types/order", "types/order/collection.views", VIEWS, on.as_str()];
    let commits: Vec<CommitId> = wrote.iter().map(|name| world.get(name).unwrap().commit).collect();
    assert_eq!(commits, [last(&world); 4]);
    assert_eq!(limit(&world), json!(80));
    let ended = read(&world, &guest(), &on).ended.unwrap();
    assert_eq!((ended.how, ended.by), (HandInEnd::Yes, key("people/ana")));
    assert!(block_on(world.team.hand_ins(&ana(), sees_all)).unwrap().hand_ins.is_empty());
}

/// Scenario: space-code: The yes
/// Scenario: space-code: A rule that already waits
fn the_yes_holds_for_new_rules_and_checks_only<S: Store>(world: World<S>) {
    nursery(&world);
    let files = got(&world, |_| false);
    let mut here = files.clone();
    edit(&mut here, KIND, "max = 100", "max = 80");
    here.insert("types/order/kind.toml".into(), ORDER.into());
    here.insert("types/order/rules.toml".into(), ORDER_RULES.into());
    let on = hand(&world, &agent("writer"), files, here).unwrap().hand_in.unwrap().key;
    assert_eq!(marks(&world, "types/order"), [""; 0]);
    decide(&world, &ana(), &says(&world, &ana(), &on, true)).unwrap();
    let kinds = [key("types/order"), key("types/variety")];
    let mut counts = block_on(world.team.approved_rules(&kinds)).unwrap();
    assert_eq!(counts.remove(&kinds[0]).unwrap().len(), 1, "the rule counts with the kind");
    // The rule of a variety was there before, and the question did not name it.
    assert!(counts.remove(&kinds[1]).unwrap_or_default().is_empty());
    let same = [Marks::key(&kinds[0]).to_string(), "types/order".into()];
    let commits: Vec<CommitId> = same.iter().map(|name| world.get(name).unwrap().commit).collect();
    assert_eq!(commits, [last(&world); 2]);
}

/// Scenario: space-code: A second answer
fn nobody_says_yes_twice<S: Store>(world: World<S>) {
    let on = waits(&world);
    let (first, second) = (says(&world, &ana(), &on, true), says(&world, &bo(), &on, false));
    decide(&world, &ana(), &first).unwrap();
    let before = last(&world);
    for (who, ask) in [(ana(), first), (bo(), second)] {
        let error = decide(&world, &who, &ask).unwrap_err().to_string();
        assert!(error.contains("a person said yes to it already"), "{error}");
    }
    assert_eq!(last(&world), before);
}

/// Scenario: space-code: Not what was read
fn a_yes_to_what_nobody_read<S: Store>(world: World<S>) {
    let on = waits(&world);
    let before = last(&world);
    let good = says(&world, &ana(), &on, true);
    let none = DecideHandIn { shown: None, ..good.clone() };
    assert_eq!(code(decide(&world, &ana(), &none)), "invalid");
    let other = DecideHandIn { shown: Some("0123456789abcdef".into()), ..good.clone() };
    assert_eq!(code(decide(&world, &ana(), &other)), "out_of_date");
    let older = DecideHandIn { saw: Version(7), ..good };
    assert_eq!(code(decide(&world, &ana(), &older)), "out_of_date");
    assert_eq!(last(&world), before);
}

/// Scenario: space-code: Something changed before the yes
fn something_changed_before_the_yes<S: Store>(world: World<S>) {
    let on = waits(&world);
    let good = says(&world, &ana(), &on, true);
    world.put(VIEWS, variety(90));
    let before = last(&world);
    assert_eq!(code(decide(&world, &ana(), &good)), "out_of_date");
    let now = read(&world, &ana(), &on);
    assert!(now.stuck.as_deref().unwrap().contains("changed since it was handed in"), "{now:?}");
    assert_eq!(code(decide(&world, &ana(), &says(&world, &ana(), &on, true))), "out_of_date");
    assert_eq!((limit(&world), last(&world)), (json!(90), before));
    assert!(world.get("types/order").is_none(), "all of it, or nothing");
    // It can still be put away.
    decide(&world, &ana(), &says(&world, &ana(), &on, false)).unwrap();
}

/// Batches are closed to the agent that changes a limit of the varieties.
fn waits_without_batches<S: Store>(world: &World<S>) -> Key {
    let is_closed = |key: &Key| key.as_str().starts_with("types/batch");
    let files = got(world, is_closed);
    let mut here = files.clone();
    edit(&mut here, KIND, "max = 100", "max = 80");
    let ask = HandInSpace { title: "Less stock".into(), got: files, here };
    let done = block_on(world.team.hand_in(&agent("writer"), &ask, |key| !is_closed(key))).unwrap();
    done.hand_in.unwrap().key
}

/// Scenario: space-code: Something changed before the yes
fn only_a_closed_part_changed<S: Store>(world: World<S>) {
    nursery(&world);
    let on = waits_without_batches(&world);
    let mut other = variety(100);
    other.value["_artifact"]["body"]["json"]["properties"][1]["from"]["how"] = json!("largest");
    world.put(VIEWS, other);
    let sees = |key: &Key| !key.as_str().starts_with("types/batch");
    let now = block_on(world.team.one_hand_in(&agent("writer"), &on, sees)).unwrap();
    let stuck = now.stuck.clone().unwrap();
    assert!(stuck.contains("changed since it was handed in"), "{stuck}");
    assert!(!json!(now).to_string().to_lowercase().contains("batch"), "{now:?}");
}

/// Scenario: space-code: An agent says yes
fn who_may_say_yes<S: Store>(world: World<S>) {
    let on = waits(&world);
    let good = says(&world, &ana(), &on, true);
    let strong = Who { role: Role::Approve, ..agent("writer") };
    let worker = who("people/tom", Role::Work, "page");
    for by in [&agent("writer"), &strong, &guest(), &worker] {
        assert_eq!(code(decide(&world, by, &good)), "forbidden", "{:?}", by.name);
    }
    assert_eq!(limit(&world), json!(100));
}

/// Scenario: space-code: A no
fn a_no_has_words<S: Store>(world: World<S>) {
    let on = waits(&world);
    let no = says(&world, &ana(), &on, false);
    assert_eq!(code(decide(&world, &ana(), &DecideHandIn { text: "  ".into(), ..no.clone() })), "invalid");
    decide(&world, &ana(), &no).unwrap();
    let ended = read(&world, &agent("writer"), &on).ended.unwrap();
    assert_eq!((ended.how, ended.text.as_str()), (HandInEnd::No, "Call it a purchase"));
    assert_eq!((limit(&world), world.get("types/order").is_none()), (json!(100), true));
}

/// Scenario: space-code: A no
fn only_the_author_takes_it_back<S: Store>(world: World<S>) {
    let on = waits(&world);
    let good = says(&world, &ana(), &on, true);
    let back = WithdrawHandIn { hand_in: on.clone() };
    assert_eq!(code(block_on(world.team.withdraw_hand_in(&agent("other"), &back))), "forbidden");
    block_on(world.team.withdraw_hand_in(&agent("writer"), &back)).unwrap();
    assert_eq!(read(&world, &ana(), &on).ended.unwrap().how, HandInEnd::Withdrawn);
    assert_eq!(code(decide(&world, &ana(), &good)), "invalid");
}

/// Scenario: space-code: A yes from a person who may not read all of it
fn a_yes_from_someone_who_does_not_see_all<S: Store>(world: World<S>) {
    nursery(&world);
    let world = walled(world, "types/batch");
    // This one leaves the sum as it is, so Bo may say yes, and the sum stays.
    let on = waits_without_batches(&world);
    assert_eq!(read(&world, &bo(), &on).closed, None);
    decide(&world, &bo(), &says(&world, &bo(), &on, true)).unwrap();
    let now = json!(Collection::read(&world.get(VIEWS).unwrap().fact).unwrap().unwrap());
    assert_eq!(
        (&now["properties"][0]["max"], &now["properties"][1]["from"]["how"]),
        (&json!(80), &json!("sum"))
    );
    // This one changes the batches themselves.
    let files = got(&world, |_| false);
    let mut here = files.clone();
    edit(&mut here, "types/batch/kind.toml", "name = \"Kept\"", "name = \"Left over\"");
    let on = hand(&world, &ana(), files, here).unwrap().hand_in.unwrap().key;
    let seen = read(&world, &bo(), &on);
    assert_eq!(seen.closed.as_deref(), Some("something here is closed to you"));
    let text = json!(seen).to_string().to_lowercase();
    assert!(!["batch", "kept", "left over", "orders"].iter().any(|word| text.contains(word)), "{text}");
    let before = last(&world);
    let refused = decide(&world, &bo(), &says(&world, &bo(), &on, true)).unwrap_err();
    assert!(refused.to_string().contains("something that is closed to you"), "{refused}");
    assert_eq!(last(&world), before);
    decide(&world, &ana(), &says(&world, &ana(), &on, true)).unwrap();
}

/// Scenario: space-code: Whoever handed it in sees more
fn a_title_that_could_name_something_closed<S: Store>(world: World<S>) {
    nursery(&world);
    let world = walled(world, "types/batch");
    let files = got(&world, |_| false);
    let mut here = files.clone();
    // The kind itself is open. It leads to one that is not.
    let to = "[[property]]\nname = \"Lot\"\ntype = \"page\"\nto = \"types/batch\"\n";
    here.insert("types/order/kind.toml".into(), format!("{ORDER}\n{to}"));
    let on = hand(&world, &ana(), files, here).unwrap().hand_in.unwrap().key;
    assert!(read(&world, &ana(), &on).title.is_some());
    let seen = read(&world, &bo(), &on);
    assert_eq!((seen.title.as_ref(), seen.closed.is_some()), (None, true));
    assert!(!json!(seen).to_string().contains("types/batch"), "{seen:?}");
    // Neither does Bo hear what Ana said about it.
    decide(
        &world,
        &ana(),
        &DecideHandIn { text: "Not for batches".into(), ..says(&world, &ana(), &on, false) },
    )
    .unwrap();
    assert_eq!(read(&world, &bo(), &on).ended.unwrap().text, "");
}

/// Scenario: space-code: No way around the doors
fn the_news_say_nothing_of_it<S: Store>(world: World<S>) {
    let on = waits(&world);
    let news = block_on(world.team.changed(&ana(), CommitId(0), 1_000)).unwrap();
    assert!(news.changed.iter().any(|one| one.key == key(VIEWS)));
    assert!(news.changed.iter().all(|one| one.key != on), "{:?}", news.changed);
}

/// Scenario: space-code: No way around the doors
fn nobody_writes_one_as_a_fact<S: Store>(world: World<S>) {
    let on = waits(&world);
    let Record { fact, version, .. } = world.get(on.as_str()).unwrap();
    for by in [agent("writer"), ana()] {
        let write = Write::new(on.clone(), fact.clone());
        let expected = Expected { key: on.clone(), version: Some(version) };
        let refused = block_on(world.team.write(&by, vec![write], vec![expected])).unwrap_err();
        assert!(refused.to_string().contains("factkeep space show"), "{refused}");
    }
    world.place_of("reader", "sees");
    assert_eq!(code(hand(&world, &agent("reader"), SpaceText::new(), SpaceText::new())), "only_sees");
}

/// Scenario: space-code: An address that is taken
fn an_address_that_is_taken<S: Store>(world: World<S>) {
    let on = waits(&world);
    let good = says(&world, &ana(), &on, true);
    world.put("types/order", fact("Order", &json!({"markdown": "Another one.\n"})));
    let before = last(&world);
    assert_eq!(code(decide(&world, &ana(), &good)), "out_of_date");
    assert_eq!((limit(&world), last(&world)), (json!(100), before));
}

/// What stands there, what is in the trash and what only stood there sound the same to somebody who may not read them.
///
/// Scenario: space-code: An address that is taken
fn a_taken_address_tells_nothing_more<S: Store>(world: World<S>) {
    nursery(&world);
    for name in ["stands", "trashed", "left"] {
        world.put(&format!("types/{name}"), fact("Closed", &json!({"markdown": ""})));
    }
    let mut trashed = fact("Closed", &json!({"markdown": ""}));
    trashed.value["_artifact"]["trashed"] = json!(true);
    world.put("types/trashed", trashed);
    world.move_page("types/left", "types/elsewhere");
    let is_closed = |key: &Key| {
        ["stands", "trashed", "left", "elsewhere"].iter().any(|name| key.as_str() == format!("types/{name}"))
    };
    let files = got(&world, is_closed);
    let before = last(&world);
    // The second one has a mistake of its own, and no answer comes sooner for one of them.
    for text in
        [ORDER, "title = \"Order\"\n[[property]]\nname = \"Variety\"\ntype = \"page\"\nto = \"types/none\"\n"]
    {
        let said = ["stands", "trashed", "left"].map(|name| {
            let mut here = files.clone();
            here.insert(format!("types/{name}/kind.toml"), text.into());
            let ask = HandInSpace { title: "Orders".into(), got: files.clone(), here };
            let refused = block_on(world.team.hand_in(&agent("writer"), &ask, |key| !is_closed(key)));
            refused.unwrap_err().to_string().replace(name, "NAME")
        });
        assert!(said[0].contains("types/NAME/kind.toml: no new kind can stand at this address"), "{said:?}");
        assert_eq!((&said[1], &said[2]), (&said[0], &said[0]));
    }
    assert_eq!(last(&world), before);
}

/// Scenario: space-code: A text with a yes of its own
fn a_text_that_was_approved_stays_approved<S: Store>(world: World<S>) {
    nursery(&world);
    world.judge("types/variety", 1, Act::Approve);
    let files = got(&world, |_| false);
    let mut here = files.clone();
    edit(&mut here, "types/variety/README.md", "What we grow.", "What we grow and sell.");
    here.insert("types/batch/README.md".into(), "What we sowed.\n".into());
    let on = hand(&world, &agent("writer"), files, here).unwrap().hand_in.unwrap().key;
    decide(&world, &ana(), &says(&world, &ana(), &on, true)).unwrap();
    let decision = |page: &str| {
        let at = Review::decision_key(&key(page));
        world.get(at.as_str()).map(|record| record.fact.rests_on[0].version)
    };
    // The one for the batches waited before, and nobody was asked about it by itself.
    assert_eq!((decision("types/variety"), decision("types/batch")), (Some(Version(2)), None));
}

/// Scenario: space-code: Whoever handed it in sees more
fn one_that_nobody_can_read<S: Store>(world: World<S>) {
    let on = waits(&world);
    let newer = json!({"_hand_in": {"title": "Secret plan", "parts": [], "later": true}});
    let bad = key("sys/hand-ins/0000000000000001");
    world.put(bad.as_str(), Fact::new(newer, Kind::Derived, Status::Proposed));
    let all = block_on(world.team.hand_ins(&guest(), sees_all)).unwrap();
    assert_eq!((all.hand_ins.len(), &all.hand_ins[0].what.key), (1, &on));
    assert_eq!(all.unreadable[0].key, bad);
    assert!(!json!(all.unreadable).to_string().contains("ecret"), "{:?}", all.unreadable);
    let error = block_on(world.team.one_hand_in(&guest(), &bad, sees_all)).unwrap_err();
    assert!(!error.to_string().contains("ecret"), "{error}");
}

const VIEW: &str = r#"# What Ana looks at each morning.
view = 1
title = 'What to order'

[read.low]
kind = "variety"
only = [ { property = 'Stock', test = "under", value = 100 } ]
fields = ["title", "Stock"]   # the number that counts

[[show]]
look = "table"
rows = "low"
"#;

const MANDATE: &str = "covers = { from = [\"agents\"] }\nuntil = \"2026-06-30\"\n";

fn with_a_view<S: Store>(world: &World<S>) {
    let page = common::folder("What to order", &[("README.md", "# What to order\n"), ("view.toml", VIEW)]);
    world.put("views/to-order", Fact::new(page, Kind::Derived, Status::Proposed));
    let names: ViewNames =
        serde_json::from_value(json!({"kinds": {"variety": {"Stock": {"id": "p-1"}}}})).unwrap();
    let sha = factkeep_team::files::Hash::of(VIEW.as_bytes()).to_string();
    let at = KeptView::key(&key("views/to-order"), &sha);
    world.put(at.as_str(), KeptView { names, asked_by: Default::default() }.fact());
}

/// Scenario: space-code: There and back
fn a_view_and_a_mandate_are_handed_in_as_files<S: Store>(world: World<S>) {
    nursery(&world);
    with_a_view(&world);
    let files = got(&world, |_| false);
    assert_eq!(files["views/to-order/view.toml"], VIEW);
    let mut here = files.clone();
    edit(&mut here, "views/to-order/view.toml", "# What Ana", "# What Bo");
    let on = hand(&world, &agent("writer"), files.clone(), here).unwrap().hand_in.unwrap().key;
    let shown = read(&world, &ana(), &on);
    assert!(shown.stuck.is_none(), "{shown:?}");
    assert!(shown.differs.iter().any(|one| one.says.contains("The view What to order changes")), "{shown:?}");
    decide(&world, &ana(), &says(&world, &ana(), &on, true)).unwrap();
    // The one yes gives the view too.
    let decision = Review::decision_key(&key("views/to-order"));
    assert!(world.get(decision.as_str()).is_some());
    let files = got(&world, |_| false);
    assert!(files["views/to-order/view.toml"].contains("# What Bo"), "{}", files["views/to-order/view.toml"]);
    assert_eq!(files["views/to-order/README.md"], "# What to order\n");
}

/// Scenario: space-code: A mandate among it
fn a_mandate_asks_for_its_own_yes<S: Store>(world: World<S>) {
    nursery(&world);
    let files = got(&world, |_| false);
    let mut here = files.clone();
    here.insert("mandates/small-orders/mandate.toml".into(), MANDATE.into());
    here.insert("mandates/small-orders/README.md".into(), "# Small orders\n".into());
    let on = hand(&world, &agent("writer"), files, here).unwrap().hand_in.unwrap().key;
    let shown = read(&world, &ana(), &on);
    assert!(shown.differs.iter().any(|one| one.says.contains("asks for its own yes")), "{shown:?}");
    decide(&world, &ana(), &says(&world, &ana(), &on, true)).unwrap();
    let mandate = world.get("mandates/small-orders").unwrap();
    assert_eq!(mandate.version, Version(1));
    assert_eq!(mandate.fact.status, Status::Proposed);
    let decision = Review::decision_key(&key("mandates/small-orders"));
    assert!(world.get(decision.as_str()).is_none(), "the one yes does not give a mandate");
    world.judge("mandates/small-orders", 1, Act::Approve);
    assert_eq!(
        world.get(decision.as_str()).unwrap().fact.rests_on[0].version,
        Version(1),
        "a mandate has a yes of its own"
    );
}

/// Scenario: space-code: Back
fn an_approved_change_is_taken_back_as_a_whole<S: Store>(world: World<S>) {
    nursery(&world);
    let files = got(&world, |_| false);
    let mut here = files.clone();
    let kind = files[KIND].clone();
    here.insert(
        KIND.into(),
        format!("{kind}\n[[property]]\nname = \"Size\"\nfield = \"size\"\ntype = \"number\"\n"),
    );
    let page = |title: &str, size: u64| {
        fact(title, &json!({"markdown": format!("---\ntype: variety\nsize: {size}\n---\n")}))
    };
    world.put("varieties/a", page("A", 4));
    world.put("varieties/b", page("B", 7));
    let on = hand(&world, &agent("writer"), files, here).unwrap().hand_in.unwrap().key;
    decide(&world, &ana(), &says(&world, &ana(), &on, true)).unwrap();
    let has_size = || {
        let now = Collection::read(&world.get(VIEWS).unwrap().fact).unwrap().unwrap();
        now.properties.iter().any(|one| one.field == "size")
    };
    assert!(has_size());
    // First it says which pages use what would go, and writes nothing.
    let pages = |back: &factkeep_team::shapes::HandedBack| {
        let mut keys: Vec<String> = back.pages.iter().map(|one| one.page.to_string()).collect();
        keys.sort();
        keys
    };
    let before = last(&world);
    let look =
        block_on(world.team.take_back_hand_in(&ana(), &BackHandIn { hand_in: on.clone(), yes: false }))
            .unwrap();
    assert!(!look.done);
    assert_eq!(pages(&look), ["varieties/a", "varieties/b"]);
    assert_eq!((has_size(), last(&world)), (true, before), "nothing was written yet");
    // Then it goes back as one new version, and the pages keep what people wrote.
    let done = block_on(world.team.take_back_hand_in(&ana(), &BackHandIn { hand_in: on.clone(), yes: true }))
        .unwrap();
    assert!(done.done);
    assert_eq!(pages(&done), ["varieties/a", "varieties/b"]);
    assert!(!has_size());
    for (name, size) in [("varieties/a", 4), ("varieties/b", 7)] {
        let record = world.get(name).unwrap();
        assert_eq!(record.version, Version(1), "a page keeps its version");
        assert!(
            json!(record.fact.value).to_string().contains(&format!("size: {size}")),
            "{name} keeps its value"
        );
    }
    let again =
        block_on(world.team.take_back_hand_in(&ana(), &BackHandIn { hand_in: on, yes: true })).unwrap_err();
    assert!(again.to_string().contains("already"), "{again}");
}
