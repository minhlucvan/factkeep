//! What a task that needs a yes makes: a draft that stands only with the task, until a person puts it at its place.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, after, agent, ana, at, block_on, done, key, made, new, nothing};
use factkeep_contract::{
    Act, Artifact, Dependency, Drafted, Expected, Fact, Key, Kind, Review, State, Status, Store, Version,
    Write,
};
use factkeep_team::Error;
use factkeep_team::shapes::{Decided, JournalAsk, Judge, NewTask, News, Push, SeenBy, Wants};
use serde_json::json;

over_both! {
    a_yes_puts_the_page_at_its_place
    a_draft_is_no_page
    a_person_chooses_another_place
    a_person_leaves_it_with_the_task
    nothing_that_stands_there_is_changed
    a_result_that_was_sent_back_is_one_result
    only_the_task_changes_its_draft
    a_draft_that_is_not_finished_gets_no_yes
    each_of_two_results_finds_its_place
    a_yes_past_the_team_places_it_too
    a_no_after_the_yes_is_about_the_page
    it_cannot_end_with_a_refused_draft
    a_no_past_the_team_sends_a_draft_back
    a_draft_claims_no_file_of_a_folder
}

const PAGE: &str = "reports/may";

fn judge<S: Store>(
    world: &World<S>,
    of: &Dependency,
    act: Act,
    place: Option<&str>,
    leave: bool,
) -> Result<Decided, Error> {
    let judge = Judge {
        key: of.key.clone(),
        saw: of.version,
        act,
        text: if act == Act::Refuse { "June is missing".into() } else { String::new() },
        at: None,
        unmoved: Vec::new(),
        place: place.map(key),
        leave,
    };
    block_on(world.team.review(&ana(), &judge))
}

fn yes<S: Store>(world: &World<S>, of: &Dependency) -> Result<Decided, Error> {
    judge(world, of, Act::Approve, None, false)
}

/// Two tasks, of which the first made a page and waits for a yes. Gives both and the draft.
fn given<S: Store>(world: &World<S>) -> (Vec<Key>, Dependency) {
    let tasks = world.assign(vec![NewTask { needs_yes: true, ..new("write") }, after("send", &["write"])]);
    let held = world.claim_named(&agent("writer"), &tasks[0]).unwrap().held;
    let push = Push { artifacts: vec![made(PAGE, None, "May was good")], ..done(&held) };
    let pushed = world.push(&agent("writer"), &push).unwrap();
    assert_eq!((pushed.drafts[0].place.as_str(), &pushed.drafts[0].key), (PAGE, &pushed.written[0].key));
    (tasks, pushed.written[0].clone())
}

/// Scenario: page-questions: A page goes to its place
fn a_yes_puts_the_page_at_its_place<S: Store>(world: World<S>) {
    let (tasks, draft) = given(&world);
    let before = world.get(draft.key.as_str()).unwrap();
    let decided = yes(&world, &draft).unwrap();
    assert_eq!(decided.stands, Some(at(PAGE, 1)));
    let page = world.get(PAGE).unwrap();
    assert_eq!(page.fact.value, before.fact.value, "exactly the approved words");
    assert_eq!(page.by.person.as_deref(), Some("people/ana"));
    let names: Vec<&str> = page.fact.evidence.iter().map(|one| one.source.as_str()).collect();
    assert!(names.contains(&tasks[0].as_str()) && names.contains(&"agents/writer"), "{names:?}");

    // One commit, and the approval stands for exactly this version.
    let decision = world.get("sys/reviews/reports/may/decision").unwrap();
    assert_eq!((decision.commit, &decision.fact.rests_on), (page.commit, &vec![at(PAGE, 1)]));
    assert_eq!(world.get(tasks[0].as_str()).unwrap().commit, page.commit);
    assert_eq!(world.get(Review::decision_key(&draft.key).as_str()).unwrap().commit, page.commit);

    // The next task works with the page, and the page knows who made it.
    let claimed = world.claim(&agent("sender")).unwrap();
    assert_eq!(claimed.held.task, tasks[1]);
    assert_eq!((&claimed.task.inputs[0].key, claimed.task.inputs[0].version), (&key(PAGE), Some(Version(1))));
    let origin = block_on(world.team.made_by(&ana(), &key(PAGE))).unwrap().remove(0);
    assert_eq!((origin.version, &origin.task, origin.by.as_str()), (Version(1), &tasks[0], "agents/writer"));

    let again = yes(&world, &draft).unwrap_err().to_string();
    assert!(again.contains("stands at `reports/may`"), "{again}");
    let entries = block_on(world.team.journal(&ana(), &JournalAsk::default())).unwrap().entries;
    let mine: Vec<_> = entries.iter().filter(|one| one.by == "people/ana").map(|one| &one.pages).collect();
    assert_eq!(mine, [&vec![at(PAGE, 1)]], "one yes is one act");
}

/// Scenario: page-questions: Nobody has said yes
fn a_draft_is_no_page<S: Store>(world: World<S>) {
    let (tasks, draft) = given(&world);
    assert!(world.get(PAGE).is_none());
    let line = block_on(world.team.task(&ana(), &tasks[0])).unwrap().line.line;
    assert_eq!(line.decide, std::slice::from_ref(&draft));
    let today = block_on(world.team.today(&ana(), &SeenBy::default())).unwrap();
    let [one] = today.yes.as_slice() else { panic!("{today:?}") };
    assert_eq!((one.kind, &one.what, &one.place), (Wants::Result, &draft, &Some(key(PAGE))));
    assert_eq!(today.news, [], "it is no page yet");
    yes(&world, &draft).unwrap();
    let bo = common::who("people/bo", factkeep_team::shapes::Role::Work, "page");
    let news = block_on(world.team.today(&bo, &SeenBy::default())).unwrap().news;
    assert!(matches!(news.as_slice(), [News::Page { page, .. }] if *page == at(PAGE, 1)), "{news:?}");
}

/// Scenario: page-questions: A person chooses another place
fn a_person_chooses_another_place<S: Store>(world: World<S>) {
    let (tasks, draft) = given(&world);
    for (wrong, says) in [("sys/tasks/x", "belongs to Factkeep"), ("sys", "belongs to Factkeep")] {
        let refused = judge(&world, &draft, Act::Approve, Some(wrong), false).unwrap_err().to_string();
        assert!(refused.contains(says), "{refused}");
    }
    let decided = judge(&world, &draft, Act::Approve, Some("archive/may"), false).unwrap();
    assert_eq!(decided.stands, Some(at("archive/may", 1)));
    assert!(world.get(PAGE).is_none());
    assert_eq!(world.task(&tasks[0]).outputs, [at("archive/may", 1)]);
    // A place is only for a yes to a draft.
    let page = at("archive/may", 1);
    assert!(matches!(judge(&world, &page, Act::Approve, Some("b"), false), Err(Error::Invalid(_))));
    assert!(matches!(judge(&world, &page, Act::Approve, None, true), Err(Error::Invalid(_))));
}

fn a_person_leaves_it_with_the_task<S: Store>(world: World<S>) {
    let (tasks, draft) = given(&world);
    assert_eq!(judge(&world, &draft, Act::Approve, None, true).unwrap().stands, None);
    assert!(world.get(PAGE).is_none());
    let claimed = world.claim(&agent("sender")).unwrap();
    assert_eq!((&claimed.held.task, &claimed.task.inputs[0].key), (&tasks[1], &draft.key), "it has passed");
    assert_eq!(block_on(world.team.today(&ana(), &SeenBy::default())).unwrap().yes_total, 0);
}

/// Scenario: page-questions: Something stands there already
fn nothing_that_stands_there_is_changed<S: Store>(world: World<S>) {
    let (tasks, draft) = given(&world);
    let other = Push { artifacts: vec![made(PAGE, None, "Mine")], ..nothing(None) };
    world.push(&ana(), &other).unwrap();
    let before = world.last();
    let refused = yes(&world, &draft).unwrap_err();
    assert_eq!(refused.report().code, "place_taken");
    assert!(refused.to_string().contains("choose another place"), "{refused}");
    assert_eq!((world.last(), world.state(&tasks[0])), (before, State::Done));
    judge(&world, &draft, Act::Approve, Some("reports/may-2"), false).unwrap();
    assert_eq!(world.get(PAGE).unwrap().version, Version(1));
}

/// Scenario: page-questions: It is sent back
fn a_result_that_was_sent_back_is_one_result<S: Store>(world: World<S>) {
    let (tasks, draft) = given(&world);
    assert_eq!(judge(&world, &draft, Act::Refuse, None, false).unwrap().opened_tasks, [tasks[0].clone()]);
    let other = agent("other");
    let claimed = world.claim_named(&other, &tasks[0]).unwrap();
    let input = &claimed.task.inputs[0];
    assert_eq!((&input.key, input.version), (&draft.key, Some(Version(1))));
    // It is known by the place that was suggested, and by its own key.
    let push = |name: &str, saw, text: &str| Push {
        artifacts: vec![made(name, saw, text)],
        ..nothing(Some(&claimed.held))
    };
    let blind = world.push(&other, &push(PAGE, None, "With June")).unwrap_err();
    assert!(matches!(blind, Error::Conflict(_)), "{blind}");
    let held = world.push(&other, &push(PAGE, Some(1), "With June")).unwrap().held.unwrap();
    let third =
        Push { artifacts: vec![made(draft.key.as_str(), Some(2), "With June and July")], ..done(&held) };
    world.push(&other, &third).unwrap();
    let task = world.task(&tasks[0]);
    assert_eq!(task.outputs, [Dependency { version: Version(3), ..draft.clone() }]);
    assert_eq!((task.drafts.len(), world.get(PAGE)), (1, None));
    assert!(yes(&world, &draft).is_err(), "it gave another version");
    yes(&world, &task.outputs[0]).unwrap();
    let page = Artifact::read(&world.get(PAGE).unwrap().fact).unwrap().unwrap();
    assert_eq!(page.body, factkeep_contract::Body::Markdown("With June and July".into()));
}

fn only_the_task_changes_its_draft<S: Store>(world: World<S>) {
    let (_, draft) = given(&world);
    let mine = made(draft.key.as_str(), Some(1), "Mine");
    for who in [ana(), agent("writer"), agent("other")] {
        let push = Push { artifacts: vec![mine.clone()], ..nothing(None) };
        assert!(matches!(world.push(&who, &push), Err(Error::Invalid(_))));
        let mut fact = world.get(draft.key.as_str()).unwrap().fact;
        fact.value = mine.artifact.clone();
        let write = Write { key: draft.key.clone(), fact };
        let expected = Expected { key: draft.key.clone(), version: Some(Version(1)) };
        assert!(matches!(
            block_on(world.team.write(&who, vec![write], vec![expected])),
            Err(Error::Invalid(_))
        ));
    }
    // Neither does another task that needs a yes.
    let task = world.assign(vec![NewTask { needs_yes: true, ..new("other") }]).remove(0);
    let held = world.claim_named(&agent("other"), &task).unwrap().held;
    let push = Push { artifacts: vec![mine], ..done(&held) };
    assert!(matches!(world.push(&agent("other"), &push), Err(Error::Invalid(_))));
    assert_eq!(world.get(draft.key.as_str()).unwrap().version, Version(1));
}

fn a_draft_that_is_not_finished_gets_no_yes<S: Store>(world: World<S>) {
    let task = world.assign(vec![NewTask { needs_yes: true, ..new("write") }]).remove(0);
    let held = world.claim_named(&agent("writer"), &task).unwrap().held;
    let push = Push { artifacts: vec![made(PAGE, None, "Half")], ..nothing(Some(&held)) };
    let draft = world.push(&agent("writer"), &push).unwrap().written.remove(0);
    let refused = yes(&world, &draft).unwrap_err().to_string();
    assert!(refused.contains("not finished"), "{refused}");
    assert!(world.get(PAGE).is_none());
}

fn each_of_two_results_finds_its_place<S: Store>(world: World<S>) {
    let tasks = world.assign(vec![NewTask { needs_yes: true, ..new("write") }, after("send", &["write"])]);
    let held = world.claim_named(&agent("writer"), &tasks[0]).unwrap().held;
    let artifacts = vec![made(PAGE, None, "May"), made("reports/june", None, "June")];
    let drafts = world.push(&agent("writer"), &Push { artifacts, ..done(&held) }).unwrap().written;
    assert_ne!(drafts[0].key, drafts[1].key);
    yes(&world, &drafts[1]).unwrap();
    assert!(world.get(PAGE).is_none() && world.claim(&agent("sender")).is_none(), "one of two is not enough");
    yes(&world, &drafts[0]).unwrap();
    let inputs = world.claim(&agent("sender")).unwrap().task.inputs;
    let inputs: Vec<&str> = inputs.iter().map(|input| input.key.as_str()).collect();
    assert!(inputs.contains(&PAGE) && inputs.contains(&"reports/june"), "{inputs:?}");
}

fn it_cannot_end_with_a_refused_draft<S: Store>(world: World<S>) {
    let task = world.assign(vec![NewTask { needs_yes: true, ..new("write") }]).remove(0);
    let held = world.claim_named(&agent("writer"), &task).unwrap().held;
    let push = Push { artifacts: vec![made(PAGE, None, "Half")], ..nothing(Some(&held)) };
    let pushed = world.push(&agent("writer"), &push).unwrap();
    judge(&world, &pushed.written[0], Act::Refuse, None, false).unwrap();
    let refused = world.push(&agent("writer"), &done(&pushed.held.unwrap())).unwrap_err().to_string();
    assert!(refused.contains("a person refused"), "{refused}");
}

fn a_no_past_the_team_sends_a_draft_back<S: Store>(world: World<S>) {
    let (tasks, draft) = given(&world);
    let value = Review { act: Act::Refuse, at: None, by: "people/ana".into(), seal: None }.to_value();
    let mut fact = Fact::new(value, Kind::Asserted, Status::Disputed);
    fact.text = "No".into();
    fact.rests_on = vec![draft.clone()];
    let decision = Review::decision_key(&draft.key);
    let expected = Expected { key: decision.clone(), version: None };
    block_on(world.team.write(&ana(), vec![Write { key: decision, fact }], vec![expected])).unwrap();
    assert_eq!((world.state(&tasks[0]), world.get(PAGE)), (State::Open, None));
}

/// The app on the computer of a person writes its decisions as facts.
fn a_yes_past_the_team_places_it_too<S: Store>(world: World<S>) {
    let (_, draft) = given(&world);
    let value = Review { act: Act::Approve, at: None, by: "people/ana".into(), seal: None }.to_value();
    let mut fact = Fact::new(value, Kind::Asserted, Status::Supported);
    fact.rests_on = vec![draft.clone()];
    let decision = Review::decision_key(&draft.key);
    let expected = Expected { key: decision.clone(), version: None };
    let done =
        block_on(world.team.write(&ana(), vec![Write { key: decision, fact }], vec![expected])).unwrap();
    assert_eq!(done.versions.len(), 1, "it names what was asked for");
    assert_eq!(world.get(PAGE).unwrap().commit, done.commit);
}

fn a_no_after_the_yes_is_about_the_page<S: Store>(world: World<S>) {
    let (tasks, draft) = given(&world);
    yes(&world, &draft).unwrap();
    assert!(judge(&world, &draft, Act::Refuse, None, false).is_err(), "it stands somewhere else now");
    let decided = judge(&world, &at(PAGE, 1), Act::Refuse, None, false).unwrap();
    assert_eq!(decided.opened_tasks, [tasks[0].clone()]);
    let claimed = world.claim(&agent("writer")).unwrap();
    assert_eq!(claimed.task.inputs[0].key, key(PAGE));
    let push = Push { artifacts: vec![made(PAGE, Some(1), "With June")], ..done(&claimed.held) };
    assert_eq!(world.push(&agent("writer"), &push).unwrap().written, [at(PAGE, 2)], "the page is there");
    yes(&world, &at(PAGE, 2)).unwrap();
    assert_eq!(world.claim(&agent("sender")).unwrap().held.task, tasks[1]);
}

fn a_draft_claims_no_file_of_a_folder<S: Store>(world: World<S>) {
    let task = world.assign(vec![NewTask { needs_yes: true, ..new("write") }]).remove(0);
    let held = world.claim_named(&agent("writer"), &task).unwrap().held;
    let mut page = made(PAGE, None, "Words");
    let file = json!({"folder": "sys/folders/shop", "path": "a.md", "sha256": "0f".repeat(32)});
    page.artifact["_artifact"]["from_file"] = file;
    let refused = world.push(&agent("writer"), &Push { artifacts: vec![page], ..done(&held) }).unwrap_err();
    assert!(refused.to_string().contains("only the login that keeps"), "{refused}");
    assert!(Drafted::task(&task).is_none());
}
