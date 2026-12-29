//! Someone wants to throw away what a person approved, or to bring back what a person threw away: they ask, and a person
//! answers.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, agent, ana, at, block_on, done, key, made, new, nothing, who};
use factkeep_contract::{
    Act, Artifact, Asks, Dependency, Expected, Fact, Kind, Review, Status, Store, StoreError, Version, Write,
};
use factkeep_team::shapes::{
    AcceptedAsk, Decided, Did, Journal, JournalAsk, Judge, Judged, Made, NeedsYes, Push, Pushed, Role,
    SeenBy, UndoMandate, Wants, Who,
};
use factkeep_team::{Error, Team};
use serde_json::json;

over_both! {
    an_agent_asks_and_the_page_stays
    a_plain_write_asks_too
    an_agent_that_asks_twice_asks_once
    who_may_not_approve_asks_like_an_agent
    a_yes_puts_it_into_the_trash
    a_no_leaves_it_as_it_was
    a_no_lets_wait_what_waited
    a_change_ends_the_question
    nobody_answers_beside_the_question
    what_a_person_threw_away_comes_back_with_a_yes
    a_no_leaves_it_in_the_trash
    an_agent_brings_back_its_own
    no_other_words_over_the_trash
    nobody_writes_the_mark
    the_journal_tells_both_apart
    the_signature_of_a_step_answers_too
    a_mandate_leaves_what_people_approved
    a_mandate_over_people_lets_it_go
    it_comes_back_with_its_yes
    a_full_mandate_leaves_the_rest_to_a_person
    what_a_person_kept_is_asked_again
}

fn bo() -> Who {
    who("people/bo", Role::Work, "page")
}

fn writer() -> Who {
    agent("writer")
}

fn artifact<S: Store>(world: &World<S>, name: &str) -> Artifact {
    Artifact::read(&world.get(name).unwrap().fact).unwrap().unwrap()
}

fn words<S: Store>(world: &World<S>, name: &str) -> String {
    let factkeep_contract::Body::Markdown(words) = artifact(world, name).body else { panic!("{name}") };
    words
}

fn write<S: Store>(world: &World<S>, who: &Who, name: &str, text: &str) -> Pushed {
    let saw = world.get(name).map(|record| record.version.0);
    world.push(who, &Push { artifacts: vec![made(name, saw, text)], ..nothing(None) }).unwrap()
}

/// The page as someone sends it to put it into the trash, or to take it out.
fn turned<S: Store>(world: &World<S>, name: &str, trashed: bool) -> Made {
    let record = world.get(name).unwrap();
    let artifact = Artifact { trashed, ..artifact(world, name) }.to_value();
    Made { key: key(name), saw: Some(record.version), artifact }
}

fn turn<S: Store>(world: &World<S>, who: &Who, name: &str, trashed: bool) -> Pushed {
    world.push(who, &Push { artifacts: vec![turned(world, name, trashed)], ..nothing(None) }).unwrap()
}

/// What Today asks. A team that begins now asks the same.
fn asked<S: Store>(world: &World<S>) -> Vec<NeedsYes> {
    let fresh = Team::new(std::sync::Arc::clone(&world.store), std::sync::Arc::clone(&world.clock));
    let day = |team: &Team<S>| block_on(team.whole_day(&ana(), &SeenBy::default())).unwrap().yes;
    let yes = day(&world.team);
    assert_eq!(yes, day(&fresh));
    yes
}

fn waits<S: Store>(world: &World<S>) -> Vec<(Dependency, Option<Asks>)> {
    asked(world).into_iter().map(|one| (one.what, one.asks)).collect()
}

fn say<S: Store>(world: &World<S>, who: &Who, what: Dependency, act: Act) -> Result<Decided, Error> {
    let judge = Judge {
        key: what.key,
        saw: what.version,
        act,
        text: String::new(),
        at: None,
        unmoved: Vec::new(),
        place: None,
        leave: false,
    };
    block_on(world.team.review(who, &judge))
}

/// Whether the yes to the newest version counts.
fn is_approved<S: Store>(world: &World<S>, name: &str) -> bool {
    let record = world.get(name).unwrap();
    let said = block_on(world.team.decisions(&ana(), &[record])).unwrap().remove(0);
    said.is_some_and(|said| said.act == Act::Approve)
}

/// `teas/green` has a yes, and `teas/new` has none.
fn a_shop<S: Store>(world: &World<S>) {
    for name in ["teas/green", "teas/new"] {
        write(world, &writer(), name, "Mild");
    }
    world.judge("teas/green", 1, Act::Approve);
    assert_eq!(waits(world), []);
}

/// Scenario: approved-trash: An agent throws away an approved page
fn an_agent_asks_and_the_page_stays<S: Store>(world: World<S>) {
    a_shop(&world);
    let artifacts = vec![turned(&world, "teas/green", true), turned(&world, "teas/new", true)];
    let done = world.push(&writer(), &Push { artifacts, ..nothing(None) }).unwrap();
    assert_eq!(done.written, [at("teas/green", 2), at("teas/new", 2)]);
    assert_eq!(done.waits, [key("teas/green")], "the answer says which one stays");
    let (green, new) = (artifact(&world, "teas/green"), artifact(&world, "teas/new"));
    assert_eq!((green.trashed, green.asks), (false, Some(Asks::Trash)));
    assert_eq!((new.trashed, new.asks), (true, None), "nobody said yes to it, so it goes");
    assert_eq!(words(&world, "teas/green"), "Mild");

    let yes = asked(&world);
    let [one] = yes.as_slice() else { panic!("{yes:?}") };
    assert_eq!((one.kind, &one.what), (Wants::Page, &at("teas/green", 2)));
    assert_eq!((one.asks, one.trashed), (Some(Asks::Trash), true));
    assert_eq!(one.by.as_deref(), Some("agents/writer"));
}

/// Scenario: approved-trash: An agent throws away an approved page
fn a_plain_write_asks_too<S: Store>(world: World<S>) {
    a_shop(&world);
    for name in ["teas/green", "teas/new"] {
        let Made { key, saw, artifact } = turned(&world, name, true);
        let fact = Fact::new(artifact, Kind::Derived, Status::Proposed);
        let expected = vec![Expected { key: key.clone(), version: saw }];
        let done = block_on(world.team.write(&writer(), vec![Write::new(key, fact)], expected)).unwrap();
        assert_eq!(done.versions, [Version(2)]);
    }
    assert_eq!(artifact(&world, "teas/green").asks, Some(Asks::Trash));
    assert!(!artifact(&world, "teas/green").trashed && artifact(&world, "teas/new").trashed);
    assert_eq!(waits(&world), [(at("teas/green", 2), Some(Asks::Trash))]);
}

/// Scenario: approved-trash: An agent asks twice
fn an_agent_that_asks_twice_asks_once<S: Store>(world: World<S>) {
    a_shop(&world);
    turn(&world, &writer(), "teas/green", true);
    let before = world.last();
    let again = turn(&world, &writer(), "teas/green", true);
    assert_eq!((again.written, again.waits), (vec![at("teas/green", 2)], vec![key("teas/green")]));
    assert_eq!(world.last(), before);
    assert_eq!(waits(&world).len(), 1);
}

/// Scenario: approved-trash: A person who may not approve
fn who_may_not_approve_asks_like_an_agent<S: Store>(world: World<S>) {
    a_shop(&world);
    turn(&world, &bo(), "teas/green", true);
    assert!(!artifact(&world, "teas/green").trashed);
    assert_eq!(waits(&world), [(at("teas/green", 2), Some(Asks::Trash))]);
    let done = turn(&world, &ana(), "teas/green", true);
    assert!(done.waits.is_empty());
    let gone = artifact(&world, "teas/green");
    assert_eq!((gone.trashed, gone.asks), (true, None));
    // A page that nobody approved goes at once for the first one too.
    turn(&world, &bo(), "teas/new", true);
    assert!(artifact(&world, "teas/new").trashed);
}

/// Scenario: approved-trash: A person says yes
fn a_yes_puts_it_into_the_trash<S: Store>(world: World<S>) {
    a_shop(&world);
    turn(&world, &writer(), "teas/green", true);
    let before = world.last();
    for nobody in [writer(), bo(), who("agents/boss", Role::Approve, "one")] {
        let refused = say(&world, &nobody, at("teas/green", 2), Act::Approve);
        assert!(matches!(refused, Err(Error::Forbidden { .. })), "{refused:?}");
    }
    assert_eq!(world.last(), before);
    let said = say(&world, &ana(), at("teas/green", 2), Act::Approve).unwrap();
    assert_eq!(said.at.key, Review::decision_key(&key("teas/green")));
    assert_eq!(said.stands, Some(at("teas/green", 3)));
    assert_eq!(world.last().0, before.0 + 1, "the answer and the trash are one commit");
    let gone = artifact(&world, "teas/green");
    assert_eq!((gone.trashed, gone.asks), (true, None));
    assert_eq!(words(&world, "teas/green"), "Mild");
    assert_eq!(waits(&world), []);
    let both = [key("teas/green"), Review::decision_key(&key("teas/green"))];
    let histories = block_on(world.store.history(&both, factkeep_contract::At::Latest)).unwrap();
    assert_eq!(factkeep_team::approved_version(&histories[0], &histories[1]), None, "nothing older works");
}

/// Scenario: approved-trash: A person says no
fn a_no_leaves_it_as_it_was<S: Store>(world: World<S>) {
    a_shop(&world);
    turn(&world, &writer(), "teas/green", true);
    say(&world, &ana(), at("teas/green", 2), Act::Refuse).unwrap();
    let stays = artifact(&world, "teas/green");
    assert_eq!((stays.trashed, stays.asks), (false, None));
    assert_eq!(words(&world, "teas/green"), "Mild");
    assert!(is_approved(&world, "teas/green"));
    assert_eq!(waits(&world), []);
    // It is asked about anew if the agent asks anew, and a no does not hide a later change.
    turn(&world, &writer(), "teas/green", true);
    assert_eq!(waits(&world), [(at("teas/green", 4), Some(Asks::Trash))]);
    say(&world, &ana(), at("teas/green", 4), Act::Refuse).unwrap();
    write(&world, &writer(), "teas/green", "Strong");
    assert_eq!(waits(&world), [(at("teas/green", 6), None)]);
}

/// Scenario: approved-trash: Something waited already
fn a_no_lets_wait_what_waited<S: Store>(world: World<S>) {
    a_shop(&world);
    write(&world, &bo(), "teas/green", "Strong");
    assert_eq!(waits(&world), [(at("teas/green", 2), None)]);
    turn(&world, &writer(), "teas/green", true);
    assert_eq!(waits(&world), [(at("teas/green", 3), Some(Asks::Trash))]);
    say(&world, &ana(), at("teas/green", 3), Act::Refuse).unwrap();
    assert_eq!(words(&world, "teas/green"), "Strong");
    assert!(!is_approved(&world, "teas/green"), "a no to the trash is no yes to other words");
    assert_eq!(waits(&world), [(at("teas/green", 4), None)]);
}

/// Scenario: approved-trash: Someone changes the page meanwhile
fn a_change_ends_the_question<S: Store>(world: World<S>) {
    a_shop(&world);
    turn(&world, &writer(), "teas/green", true);
    // As the editor saves it: with all that stood there.
    let mut page = turned(&world, "teas/green", false);
    page.artifact["_artifact"]["body"]["markdown"] = json!("Strong");
    world.push(&bo(), &Push { artifacts: vec![page], ..nothing(None) }).unwrap();
    assert_eq!(artifact(&world, "teas/green").asks, None);
    assert_eq!(waits(&world), [(at("teas/green", 3), None)]);
    for act in [Act::Approve, Act::Refuse] {
        let late = say(&world, &ana(), at("teas/green", 2), act);
        assert!(matches!(late, Err(Error::Conflict(_))), "{late:?}");
    }
    assert!(!artifact(&world, "teas/green").trashed);
}

/// Scenario: approved-trash: Someone says yes beside the question
fn nobody_answers_beside_the_question<S: Store>(world: World<S>) {
    a_shop(&world);
    turn(&world, &writer(), "teas/green", true);
    let before = world.last();
    let decision = Review::decision_key(&key("teas/green"));
    let saw = world.get(decision.as_str()).map(|record| record.version);
    for act in [Act::Approve, Act::Refuse] {
        let said = Review::new(act, "people/ana".into()).to_value();
        let mut fact = Fact::new(said, Kind::Asserted, Status::Supported);
        fact.rests_on = vec![at("teas/green", 2)];
        let expected = vec![Expected { key: decision.clone(), version: saw }];
        let write = vec![Write::new(decision.clone(), fact)];
        let refused = block_on(world.team.write(&ana(), write, expected)).unwrap_err();
        assert!(refused.to_string().contains("Today"), "{refused}");
    }
    assert_eq!(world.last(), before);
}

/// Scenario: approved-trash: An agent brings back what a person threw away
fn what_a_person_threw_away_comes_back_with_a_yes<S: Store>(world: World<S>) {
    a_shop(&world);
    for name in ["teas/green", "teas/new"] {
        turn(&world, &ana(), name, true);
        let saw = world.get(name).unwrap().version;
        let done = turn(&world, &writer(), name, false);
        assert_eq!(done.waits, [key(name)]);
        let waiting = artifact(&world, name);
        assert_eq!((waiting.trashed, waiting.asks), (true, Some(Asks::Back)), "{name}");
        let here = Dependency::new(key(name), Version(saw.0 + 1));
        assert_eq!(waits(&world), [(here.clone(), Some(Asks::Back))], "{name}");
        assert!(!asked(&world)[0].trashed, "it does not ask for the trash");
        say(&world, &ana(), here, Act::Approve).unwrap();
        let back = artifact(&world, name);
        assert_eq!((back.trashed, back.asks), (false, None), "{name}");
        assert_eq!(words(&world, name), "Mild");
        assert_eq!(waits(&world), [], "{name}");
    }
    assert!(is_approved(&world, "teas/green"), "it was approved before");
    assert!(!is_approved(&world, "teas/new"));
}

/// Scenario: approved-trash: An agent brings back what a person threw away
fn a_no_leaves_it_in_the_trash<S: Store>(world: World<S>) {
    a_shop(&world);
    // The second time, the person had only agreed that it goes.
    turn(&world, &ana(), "teas/new", true);
    turn(&world, &writer(), "teas/green", true);
    say(&world, &ana(), at("teas/green", 2), Act::Approve).unwrap();
    for name in ["teas/new", "teas/green"] {
        turn(&world, &writer(), name, false);
        let here = Dependency::new(key(name), world.get(name).unwrap().version);
        assert_eq!(waits(&world), [(here.clone(), Some(Asks::Back))], "{name}");
        say(&world, &ana(), here, Act::Refuse).unwrap();
        let stays = artifact(&world, name);
        assert_eq!((stays.trashed, stays.asks), (true, None), "{name}");
        assert_eq!(waits(&world), [], "{name}");
    }
}

/// Scenario: approved-trash: An agent brings back its own
fn an_agent_brings_back_its_own<S: Store>(world: World<S>) {
    a_shop(&world);
    turn(&world, &writer(), "teas/new", true);
    let done = turn(&world, &writer(), "teas/new", false);
    assert!(done.waits.is_empty());
    assert_eq!(done.written, [at("teas/new", 3)]);
    let back = artifact(&world, "teas/new");
    assert_eq!((back.trashed, back.asks), (false, None));
    assert_eq!(waits(&world), []);
    // Any person who may write brings back what another person threw away, as before.
    turn(&world, &ana(), "teas/new", true);
    turn(&world, &bo(), "teas/new", false);
    assert!(!artifact(&world, "teas/new").trashed);
}

/// Scenario: approved-trash: An agent writes other words over the trash
fn no_other_words_over_the_trash<S: Store>(world: World<S>) {
    a_shop(&world);
    turn(&world, &ana(), "teas/new", true);
    let before = world.last();
    let push = Push { artifacts: vec![made("teas/new", Some(2), "Strong")], ..nothing(None) };
    let refused = world.push(&writer(), &push).unwrap_err();
    assert!(matches!(&refused, Error::Invalid(words) if words.contains("bring it back")), "{refused:?}");
    assert_eq!(world.last(), before);
}

/// Scenario: approved-trash: A program sends the mark
fn nobody_writes_the_mark<S: Store>(world: World<S>) {
    a_shop(&world);
    for who in [writer(), bo(), ana()] {
        for (name, asks) in [("teas/green", "trash"), ("teas/new", "back")] {
            let mut page = turned(&world, name, false);
            page.artifact["_artifact"]["asks"] = json!(asks);
            page.artifact["_artifact"]["body"]["markdown"] = json!(format!("Words of {}", who.name));
            world.push(&who, &Push { artifacts: vec![page], ..nothing(None) }).unwrap();
            assert_eq!(artifact(&world, name).asks, None);
            assert!(!artifact(&world, name).trashed);
        }
    }
    assert!(waits(&world).iter().all(|(_, asks)| asks.is_none()));
}

/// Scenario: approved-trash: One went and one waits
fn the_journal_tells_both_apart<S: Store>(world: World<S>) {
    let journal = |world: &World<S>| -> Journal {
        block_on(world.team.journal(&ana(), &JournalAsk::default())).unwrap()
    };
    a_shop(&world);
    let artifacts = vec![turned(&world, "teas/green", true), turned(&world, "teas/new", true)];
    world.push(&writer(), &Push { artifacts, ..nothing(None) }).unwrap();
    let told: Vec<_> = journal(&world).entries.into_iter().take(2).collect();
    let went = told.iter().find(|one| one.trashed).unwrap();
    assert_eq!((went.pages.as_slice(), went.asks), ([at("teas/new", 2)].as_slice(), None));
    let waits = told.iter().find(|one| !one.trashed).unwrap();
    assert_eq!((waits.pages.as_slice(), waits.asks), ([at("teas/green", 2)].as_slice(), Some(Asks::Trash)));

    say(&world, &ana(), at("teas/green", 2), Act::Refuse).unwrap();
    let said = journal(&world).entries.remove(0);
    assert_eq!((said.act, said.by.as_str(), said.judged), (Did::Did, "people/ana", Some(Judged::Approved)));
    assert_eq!((said.pages, said.trashed), (vec![at("teas/green", 3)], false));
    assert!(said.words.contains("it stays"), "{}", said.words);

    turn(&world, &writer(), "teas/green", true);
    say(&world, &ana(), at("teas/green", 4), Act::Approve).unwrap();
    let entries = journal(&world).entries;
    assert_eq!((entries[0].trashed, entries[0].by.as_str()), (true, "people/ana"));
    assert_eq!(entries[0].pages, [at("teas/green", 5)]);
    assert_eq!(entries[1].asks, Some(Asks::Trash), "the yes is one entry and not two");
}

/// Scenario: approved-trash: A person says yes
fn the_signature_of_a_step_answers_too<S: Store>(world: World<S>) {
    a_shop(&world);
    let task =
        world.assign(vec![factkeep_team::shapes::NewTask { needs_yes: true, ..new("tidy") }]).remove(0);
    let held = world.claim_named(&writer(), &task).unwrap().held;
    let artifacts = vec![turned(&world, "teas/green", true)];
    world.push(&writer(), &Push { artifacts, ..done(&held) }).unwrap();
    let yes = asked(&world);
    let [one] = yes.as_slice() else { panic!("{yes:?}") };
    assert_eq!((one.kind, one.asks, one.trashed), (Wants::Result, Some(Asks::Trash), true));
    say(&world, &ana(), one.what.clone(), Act::Approve).unwrap();
    assert!(artifact(&world, "teas/green").trashed);
    assert_eq!(waits(&world), []);
}

/// A move says nothing new, so a page that waits takes its question along.
#[test]
fn a_question_goes_along_with_its_page() {
    let world = common::in_memory();
    a_shop(&world);
    turn(&world, &writer(), "teas/green", true);
    world.move_page("teas/green", "old/green");
    assert_eq!(waits(&world), [(at("old/green", 2), Some(Asks::Trash))]);
    say(&world, &ana(), at("old/green", 2), Act::Approve).unwrap();
    assert!(artifact(&world, "old/green").trashed);
}

/// An agent takes neither a mandate nor a kind away, also not by asking.
#[test]
fn what_an_agent_cannot_throw_away_it_cannot_ask_for() {
    let world = common::in_memory();
    write(&world, &ana(), "types/tea", "A tea");
    world.judge("types/tea", 1, Act::Approve);
    let before = world.last();
    let push = Push { artifacts: vec![turned(&world, "types/tea", true)], ..nothing(None) };
    let refused = world.push(&writer(), &push).unwrap_err();
    assert!(matches!(refused, Error::Store(StoreError::NotAllowed(_))), "{refused:?}");
    assert_eq!(world.last(), before);
}

/// Ana lets agents change what is below `teas`, with these limits beside.
fn give<S: Store>(world: &World<S>, more: &serde_json::Value) {
    let mut terms =
        json!({"covers": {"scope": "teas", "from": ["agents"]}, "until": "2026-06-30", "sample": 0});
    for (name, value) in more.as_object().unwrap() {
        terms[name] = value.clone();
    }
    let fact = Fact::new(common::mandate(&terms), Kind::Asserted, Status::Proposed);
    let expected = vec![Expected { key: key("mandates/teas"), version: None }];
    block_on(world.team.write(&writer(), vec![Write::new(key("mandates/teas"), fact)], expected)).unwrap();
    world.judge("mandates/teas", 1, Act::Approve);
}

fn accepted<S: Store>(world: &World<S>) -> Vec<Dependency> {
    let ask = AcceptedAsk { mandate: key("mandates/teas"), since: None };
    let list = block_on(world.team.accepted(&ana(), &ask)).unwrap();
    list.accepted.into_iter().map(|one| one.what).collect()
}

/// Scenario: approved-trash: A mandate leaves approved pages to a person
fn a_mandate_leaves_what_people_approved<S: Store>(world: World<S>) {
    a_shop(&world);
    give(&world, &json!({}));
    let done = turn(&world, &writer(), "teas/green", true);
    assert_eq!(done.waits, [key("teas/green")]);
    assert_eq!(waits(&world), [(at("teas/green", 2), Some(Asks::Trash))]);
    assert_eq!(accepted(&world), []);
}

/// Scenario: approved-trash: A mandate lets approved pages go
fn a_mandate_over_people_lets_it_go<S: Store>(world: World<S>) {
    // By both doors.
    a_shop(&world);
    write(&world, &writer(), "teas/black", "Strong");
    world.judge("teas/black", 1, Act::Approve);
    give(&world, &json!({"over_people": true}));
    let done = turn(&world, &writer(), "teas/green", true);
    assert_eq!((done.written, done.waits), (vec![at("teas/green", 2)], vec![]));
    let Made { key: black, saw, artifact: page } = turned(&world, "teas/black", true);
    let fact = Fact::new(page, Kind::Derived, Status::Proposed);
    let expected = vec![Expected { key: black.clone(), version: saw }];
    block_on(world.team.write(&writer(), vec![Write::new(black, fact)], expected)).unwrap();
    for name in ["teas/green", "teas/black"] {
        let page = artifact(&world, name);
        assert_eq!((page.trashed, page.asks), (true, None), "{name}");
    }
    assert_eq!(waits(&world), []);
    let mut went = accepted(&world);
    went.sort_by(|one, other| one.key.cmp(&other.key));
    assert_eq!(went, [at("teas/black", 2), at("teas/green", 2)]);
}

/// Scenario: approved-trash: A person takes it back
fn it_comes_back_with_its_yes<S: Store>(world: World<S>) {
    a_shop(&world);
    give(&world, &json!({"over_people": true}));
    turn(&world, &writer(), "teas/green", true);
    let ask = |saw, yes| UndoMandate {
        mandate: key("mandates/teas"),
        since: None,
        only: Some(at("teas/green", 2)),
        why: "We sell it".into(),
        yes,
        saw,
    };
    let upto = block_on(world.team.undo(&ana(), &ask(None, false))).unwrap().upto;
    assert!(block_on(world.team.undo(&ana(), &ask(Some(upto), true))).unwrap().done);
    assert!(!artifact(&world, "teas/green").trashed);
    assert_eq!(words(&world, "teas/green"), "Mild");
    assert!(is_approved(&world, "teas/green"));
    assert_eq!(waits(&world), []);
}

/// Scenario: approved-trash: The mandate has no room left
fn a_full_mandate_leaves_the_rest_to_a_person<S: Store>(world: World<S>) {
    a_shop(&world);
    world.judge("teas/new", 1, Act::Approve);
    give(&world, &json!({"over_people": true, "per_day": 1}));
    let artifacts = vec![turned(&world, "teas/green", true), turned(&world, "teas/new", true)];
    let done = world.push(&writer(), &Push { artifacts, ..nothing(None) }).unwrap();
    assert_eq!(done.waits, [key("teas/new")]);
    assert!(artifact(&world, "teas/green").trashed && !artifact(&world, "teas/new").trashed);
    assert_eq!(waits(&world), [(at("teas/new", 2), Some(Asks::Trash))]);
}

/// Scenario: approved-trash: A person said no before
fn what_a_person_kept_is_asked_again<S: Store>(world: World<S>) {
    a_shop(&world);
    turn(&world, &writer(), "teas/green", true);
    say(&world, &ana(), at("teas/green", 2), Act::Refuse).unwrap();
    give(&world, &json!({"over_people": true}));
    let done = turn(&world, &writer(), "teas/green", true);
    assert_eq!(done.waits, [key("teas/green")]);
    assert_eq!(waits(&world), [(at("teas/green", 4), Some(Asks::Trash))]);
}
