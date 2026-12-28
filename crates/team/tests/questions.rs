//! Questions of a person under a page, and what becomes of the answers.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, agent, ana, at, block_on, done, key, made, nothing};
use factkeep_contract::{Dependency, Key, State, Store, Version};
use factkeep_team::Error;
use factkeep_team::shapes::{
    AskPage, Claimed, CloseQuestion, Keep, MakeWork, Push, Reply, Stage, Under, UnderAsk, Who,
};

over_both! {
    a_person_asks_under_a_page
    only_a_person_asks
    the_page_moved_on
    an_answer_rests_on_something_that_is_not_there
    an_answer_changes_no_page
    a_question_gives_no_way_out_of_a_scope
    an_answer_goes_into_the_page
    an_answer_goes_into_a_page_that_moved
    an_answer_becomes_work
    a_person_closes_a_question
}

const PAGE: &str = "notes/weekly";

fn write<S: Store>(world: &World<S>, who: &Who, name: &str, saw: Option<u64>, text: &str) {
    world.push(who, &Push { artifacts: vec![made(name, saw, text)], ..nothing(None) }).unwrap();
}

fn ask<S: Store>(world: &World<S>, page: Dependency) -> Key {
    let ask = AskPage { page, agent: key("agents/reader"), question: "Why did sales fall?".into() };
    block_on(world.team.ask_page(&ana(), &ask)).unwrap().question
}

fn under<S: Store>(world: &World<S>) -> Under {
    block_on(world.team.under(&ana(), &UnderAsk { page: key(PAGE) })).unwrap()
}

fn reply<S: Store>(world: &World<S>, claimed: &Claimed, rests_on: Vec<Dependency>) -> Result<(), Error> {
    let text = "The shop was closed for a week.".into();
    let reply = Reply { held: claimed.held.clone(), text, rests_on };
    block_on(world.team.reply(&agent("reader"), &reply)).map(|_| ())
}

/// Two pages, a question under the first one, and an answer that rests on the second.
fn answered<S: Store>(world: &World<S>) -> (Key, Version) {
    write(world, &ana(), PAGE, None, "Sales fell.");
    write(world, &ana(), "notes/shop", None, "Closed from Monday to Friday.");
    let question = ask(world, at(PAGE, 1));
    let claimed = world.claim(&agent("reader")).unwrap();
    reply(world, &claimed, vec![at("notes/shop", 1), at(PAGE, 1)]).unwrap();
    let version = under(world).questions[0].version;
    (question, version)
}

/// Scenario: page-questions: A person asks
fn a_person_asks_under_a_page<S: Store>(world: World<S>) {
    write(&world, &ana(), PAGE, None, "Sales fell.");
    write(&world, &ana(), "notes/shop", None, "Closed from Monday to Friday.");
    let question = ask(&world, at(PAGE, 1));
    let waits = &under(&world).questions[0];
    assert_eq!((waits.stage, waits.about, waits.answer.as_ref()), (Stage::Ready, Version(1), None));
    assert_eq!((waits.text.as_str(), waits.asked_by.as_str()), ("Why did sales fall?", "people/ana"));

    assert!(world.claim(&agent("writer")).is_none(), "only the agent that was asked gets it");
    assert!(matches!(world.claim_named(&agent("writer"), &question), Err(Error::NotReady { .. })));
    let claimed = world.claim(&agent("reader")).unwrap();
    assert_eq!((&claimed.held.task, claimed.task.goal.as_str()), (&question, "Why did sales fall?"));
    let input = &claimed.task.inputs[0];
    assert_eq!((input.key.as_str(), input.version), (PAGE, Some(Version(1))));

    reply(&world, &claimed, vec![at("notes/shop", 1)]).unwrap();
    let all = under(&world);
    let answer = all.questions[0].answer.as_ref().unwrap();
    assert_eq!((all.total, all.questions[0].stage), (1, Stage::Done));
    assert_eq!((answer.by.as_str(), &answer.rests_on), ("agents/reader", &vec![at("notes/shop", 1)]));
    assert_eq!(answer.text, "The shop was closed for a week.");
}

fn only_a_person_asks<S: Store>(world: World<S>) {
    write(&world, &ana(), PAGE, None, "Sales fell.");
    let good = AskPage { page: at(PAGE, 1), agent: key("agents/reader"), question: "Why?".into() };
    let asked = |who: &Who, ask: &AskPage| block_on(world.team.ask_page(who, ask));
    assert!(matches!(asked(&agent("writer"), &good), Err(Error::Invalid(_))));
    for wrong in [
        AskPage { page: at(PAGE, 2), ..good.clone() },
        AskPage { page: at(PAGE, 0), ..good.clone() },
        AskPage { page: at("notes/none", 1), ..good.clone() },
        AskPage { agent: key("people/ben"), ..good.clone() },
        AskPage { question: "  ".into(), ..good.clone() },
    ] {
        let refused = asked(&ana(), &wrong);
        assert!(matches!(refused, Err(Error::Invalid(_))), "{wrong:?}: {refused:?}");
    }
    assert_eq!(under(&world).total, 0);
}

/// Scenario: page-questions: The page moved on
fn the_page_moved_on<S: Store>(world: World<S>) {
    answered(&world);
    write(&world, &ana(), PAGE, Some(1), "Sales fell by a tenth.");
    let all = under(&world);
    assert_eq!((all.questions[0].about, all.newest), (Version(1), Some(Version(2))));
}

/// Scenario: page-questions: An answer rests on something that is not there
fn an_answer_rests_on_something_that_is_not_there<S: Store>(world: World<S>) {
    write(&world, &ana(), PAGE, None, "Sales fell.");
    ask(&world, at(PAGE, 1));
    let claimed = world.claim(&agent("reader")).unwrap();
    for (wrong, says) in
        [(at("notes/none", 1), "`notes/none`"), (at(PAGE, 2), "notes/weekly@2"), (at(PAGE, 0), "@0")]
    {
        let refused = reply(&world, &claimed, vec![wrong]).unwrap_err().to_string();
        assert!(refused.contains(says), "{refused}");
    }
    assert_eq!(under(&world).questions[0].answer, None);
    reply(&world, &claimed, vec![at(PAGE, 1)]).unwrap();
}

fn an_answer_changes_no_page<S: Store>(world: World<S>) {
    write(&world, &ana(), PAGE, None, "Sales fell.");
    ask(&world, at(PAGE, 1));
    let reader = agent("reader");
    let claimed = world.claim(&reader).unwrap();
    let push = Push { artifacts: vec![made(PAGE, Some(1), "All is well.")], ..done(&claimed.held) };
    for push in [push, done(&claimed.held)] {
        let refused = world.push(&reader, &push).unwrap_err().to_string();
        assert!(refused.contains("reply"), "{refused}");
    }
    assert_eq!(world.get(PAGE).unwrap().version, Version(1));
    let other = world.assign(vec![common::new("plain")]).remove(0);
    let plain = world.claim_named(&reader, &other).unwrap();
    assert!(matches!(reply(&world, &plain, Vec::new()), Err(Error::Invalid(_))));
}

/// Whoever holds a task with a scope and a question beside it must not write outside that scope.
fn a_question_gives_no_way_out_of_a_scope<S: Store>(world: World<S>) {
    write(&world, &ana(), PAGE, None, "Sales fell.");
    let scoped = factkeep_team::shapes::NewTask { scope: Some(key("prices")), ..common::new("scoped") };
    let task = world.assign(vec![scoped]).remove(0);
    let reader = agent("reader");
    world.claim_named(&reader, &task).unwrap();
    let question = ask(&world, at(PAGE, 1));
    world.claim_named(&reader, &question).unwrap();
    let outside = Push { artifacts: vec![made("notes/other", None, "Mine")], ..nothing(None) };
    assert!(world.push(&reader, &outside).is_err());
}

/// Scenario: page-questions: It goes into the page
fn an_answer_goes_into_the_page<S: Store>(world: World<S>) {
    let (question, saw) = answered(&world);
    let text = "Sales fell, because the shop was closed.".to_owned();
    let keep = Keep { question: question.clone(), saw, page: Version(1), text: text.clone() };
    assert!(matches!(block_on(world.team.keep(&agent("reader"), &keep)), Err(Error::Invalid(_))));
    assert_eq!(block_on(world.team.keep(&ana(), &keep)).unwrap(), at(PAGE, 2));
    let page = world.get(PAGE).unwrap();
    assert_eq!(page.by.person.as_deref(), Some("people/ana"));
    assert_eq!(page.fact.value["_artifact"]["body"]["markdown"], text);
    assert_eq!(page.fact.value["_artifact"]["title"], PAGE);
    assert_eq!(page.fact.rests_on, [at("notes/shop", 1)], "a page cannot rest on itself");
    let named: Vec<_> = page.fact.evidence.iter().map(|one| one.source.as_str()).collect();
    assert_eq!(named, [question.as_str(), "agents/reader"]);
}

fn an_answer_goes_into_a_page_that_moved<S: Store>(world: World<S>) {
    let (question, saw) = answered(&world);
    write(&world, &ana(), PAGE, Some(1), "Someone else was first.");
    let mut keep = Keep { question, saw, page: Version(1), text: "Mine".into() };
    assert!(matches!(block_on(world.team.keep(&ana(), &keep)), Err(Error::Conflict(_))));
    keep.page = Version(2);
    keep.saw = Version(1);
    assert!(matches!(block_on(world.team.keep(&ana(), &keep)), Err(Error::Conflict(_))));
    assert_eq!(world.get(PAGE).unwrap().version, Version(2));
}

/// Scenario: page-questions: It becomes work
fn an_answer_becomes_work<S: Store>(world: World<S>) {
    let (question, saw) = answered(&world);
    let work = MakeWork {
        question: question.clone(),
        saw,
        agent: Some(key("agents/writer")),
        title: "Say why sales fell".into(),
        goal: "Write it into the weekly page".into(),
        needs_yes: true,
    };
    assert!(matches!(block_on(world.team.make_work(&agent("reader"), &work)), Err(Error::Invalid(_))));
    world.place_of("reader", "sees");
    let for_reader = MakeWork { agent: Some(key("agents/reader")), ..work.clone() };
    let refused = block_on(world.team.make_work(&ana(), &for_reader)).unwrap_err().to_string();
    assert!(refused.contains("may only read"), "{refused}");
    let task = block_on(world.team.make_work(&ana(), &work)).unwrap().key;
    assert_eq!(under(&world).questions[0].work, std::slice::from_ref(&task));

    let writer = agent("writer");
    let claimed = world.claim(&writer).unwrap();
    assert_eq!(claimed.held.task, task);
    let inputs = claimed.task.inputs.iter().map(|one| (one.key.clone(), one.version.unwrap()));
    assert_eq!(inputs.collect::<Vec<_>>(), [(key(PAGE), Version(1)), (question.clone(), saw)]);
    let push = Push { artifacts: vec![made("notes/why", None, "Closed.")], ..done(&claimed.held) };
    let draft = world.push(&writer, &push).unwrap().written.remove(0);
    // Else the page would look out of date as soon as someone closes the question.
    assert_eq!(world.get(draft.key.as_str()).unwrap().fact.rests_on, [at(PAGE, 1)]);
    world.judge(draft.key.as_str(), 1, factkeep_contract::Act::Approve);
    assert_eq!(world.get("notes/why").unwrap().fact.rests_on, [at(PAGE, 1)]);
}

fn a_person_closes_a_question<S: Store>(world: World<S>) {
    let (question, saw) = answered(&world);
    let close = |question: &Key, saw| {
        block_on(world.team.close(&ana(), &CloseQuestion { question: question.clone(), saw }))
    };
    assert!(matches!(close(&question, Version(1)), Err(Error::Conflict(_))));
    close(&question, saw).unwrap();
    assert_eq!(under(&world).total, 0);
    assert!(world.task(&question).under.unwrap().answer.is_some(), "the history keeps it");

    let open = ask(&world, at(PAGE, 1));
    let claimed = world.claim(&agent("reader")).unwrap();
    close(&open, claimed.held.claim).unwrap();
    assert!(matches!(world.state(&open), State::Dropped(_)));
    assert!(matches!(reply(&world, &claimed, Vec::new()), Err(Error::Lost { .. })));
}
