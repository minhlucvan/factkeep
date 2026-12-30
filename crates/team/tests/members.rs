//! What an agent may do here, and its first results.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, agent, ana, at, block_on, done, key, made, new, nothing};
use factkeep_contract::{Act, Fact, Key, Kind, Stands, State, Status, Store, Version, Write};
use factkeep_team::shapes::{
    AgentLine, Answer, AskPage, Assign, BoardAsk, ClaimAsk, GiveUp, Judge, Made, NewTask, Push, Reply,
    SeenBy, SetMember, Stage, TrialCount, Who,
};
use factkeep_team::{Error, Team};
use serde_json::json;

over_both! {
    one_that_only_sees_changes_nothing
    one_that_only_sees_answers
    one_that_only_sees_gets_no_work_that_it_may_never_do
    a_task_from_before_waits_for_a_person
    a_task_for_one_that_left_waits_for_a_person
    the_place_counts_once_a_person_approved_it
    a_place_that_nobody_can_read_is_refused
    each_first_result_waits_for_a_yes
    a_person_reads_five_results
    a_result_that_was_sent_back_does_not_count
    one_that_is_out_does_nothing
    a_server_can_ask_who_reads_nothing
    only_a_person_who_may_approve_decides
    the_handbook_says_what_it_is_for
    an_undone_decision_leaves_the_count_where_it_was
    the_first_decision_is_undone
    a_decision_that_nobody_can_read_is_not_the_first
    an_undo_that_does_not_fit_changes_nothing
}

const PAGE: &str = "notes/weekly";
/// A handbook as an agent writes one.
const JOB: &str = "---\nname: reader\n---\n# reader\n\n## Role\n\n- Reads the *weekly* numbers, and\n  answers questions. It is careful.\n";

/// The same world, where a file with a hash of `a` says that an agent only sees, `b` that it writes, and `c` nonsense.
fn with_seats<S: Store>(world: World<S>) -> World<S> {
    let read = |sha256: &str| {
        let text = match &sha256[..1] {
            "a" => "place = \"sees\"\n",
            "b" => "place = \"writes\"\nwindow = false\n",
            "d" => JOB,
            "e" => "# reader\n\n## Role\n",
            _ => "place = \"everywhere\"\n",
        };
        Ok(text.as_bytes().to_vec())
    };
    let team = Team::new(world.store.clone(), world.clock.clone()).with_reader(read);
    World { team, ..world }
}

fn folder(name: &str, saw: Option<u64>, seat: &str) -> Made {
    let files = json!({
        "AGENTS.md": {"sha256": "d".repeat(64), "size": 9},
        "agent.toml": {"sha256": seat.repeat(64), "size": 9},
    });
    let artifact = json!({"_artifact": {"title": name, "body": {"folder": files}}});
    Made { key: key(name), saw: saw.map(Version), artifact }
}

/// The same with other words in the handbook.
fn hand_in_words<S: Store>(world: &World<S>, saw: Option<u64>, words: &str) {
    let mut made = folder("agents/reader", saw, "a");
    made.artifact["_artifact"]["body"]["folder"]["AGENTS.md"]["sha256"] = words.repeat(64).into();
    world.push(&agent("admin"), &Push { artifacts: vec![made], ..nothing(None) }).unwrap();
}

/// Scenario: agent-onboarding: The list of people and agents
fn the_handbook_says_what_it_is_for<S: Store>(world: World<S>) {
    let world = with_seats(world);
    let job = |world: &World<S>| line(world, "agents/reader").job;
    let words = Some("Reads the weekly numbers, and answers questions.".to_owned());
    hand_in_words(&world, None, "d");
    assert_eq!(job(&world), words, "whoever has to decide wants to know it too");
    world.judge("agents/reader", 1, Act::Approve);
    // Nobody approved the next one, so the old words count.
    hand_in_words(&world, Some(1), "e");
    assert_eq!(job(&world), words);
    world.judge("agents/reader", 2, Act::Approve);
    assert_eq!(job(&world), None, "a title is no job");
}

/// Hands in the folder of an agent, as someone else.
fn hand_in<S: Store>(world: &World<S>, saw: Option<u64>, seat: &str) -> Result<(), Error> {
    let push = Push { artifacts: vec![folder("agents/reader", saw, seat)], ..nothing(None) };
    world.push(&agent("admin"), &push).map(drop)
}

/// A world with an approved agent that only sees, and a page.
fn sees<S: Store>(world: World<S>) -> World<S> {
    let world = with_seats(world);
    hand_in(&world, None, "a").unwrap();
    world.judge("agents/reader", 1, Act::Approve);
    let page = Push { artifacts: vec![made(PAGE, None, "Sales fell.")], ..nothing(None) };
    world.push(&ana(), &page).unwrap();
    world
}

fn code<T: std::fmt::Debug>(done: Result<T, Error>) -> &'static str {
    done.unwrap_err().report().code
}

fn line<S: Store>(world: &World<S>, name: &str) -> AgentLine {
    let all = block_on(world.team.agents(&ana(), &std::collections::BTreeSet::new())).unwrap().agents;
    all.into_iter().find(|line| line.agent.as_str() == name).unwrap()
}

fn set<S: Store>(world: &World<S>, name: &str, stands: Stands) {
    block_on(
        world.team.set_member(&ana(), &SetMember { agent: key(name), stands: Some(stands), undo: None }),
    )
    .unwrap();
}

/// Scenario: agent-onboarding: One that only sees writes
fn one_that_only_sees_changes_nothing<S: Store>(world: World<S>) {
    let world = sees(world);
    let (reader, team) = (agent("reader"), &world.team);
    let plain = world.assign(vec![new("write")]).remove(0);
    let before = world.last();
    let page = Push { artifacts: vec![made("notes/mine", None, "Hello")], ..nothing(None) };
    let refused = world.push(&reader, &page).unwrap_err();
    assert_eq!(refused.report().code, "only_sees");
    assert!(refused.to_string().contains("answer questions"), "{refused}");
    assert_eq!(code(world.claim_named(&reader, &plain)), "only_sees");
    assert_eq!(code(world.try_assign(&reader, vec![new("more")], None)), "only_sees");
    let fact = Fact::new(json!(1), Kind::Asserted, Status::Proposed);
    let write = Write::new(key("notes/number"), fact);
    assert_eq!(code(block_on(team.write(&reader, vec![write], Vec::new()))), "only_sees");
    let says = Judge {
        key: key(PAGE),
        saw: Version(1),
        act: Act::Comment,
        text: "Hm".into(),
        at: None,
        unmoved: Vec::new(),
        place: None,
        leave: false,
    };
    assert_eq!(code(block_on(team.review(&reader, &says))), "only_sees");
    assert_eq!(code(block_on(team.may_send(&reader))), "only_sees");
    assert_eq!(world.last(), before, "something was stored");
    // It is offered nothing that it may not take, and it still reads.
    assert!(world.claim(&reader).is_none());
    assert_eq!(block_on(team.inbox(&reader)).unwrap().ready_total, 0);
    assert_eq!(block_on(team.inbox(&agent("writer"))).unwrap().ready_total, 1);
}

/// Scenario: agent-onboarding: One that only sees writes
fn one_that_only_sees_answers<S: Store>(world: World<S>) {
    let world = sees(world);
    let (reader, team) = (agent("reader"), &world.team);
    let ask = AskPage { page: at(PAGE, 1), agent: key("agents/reader"), question: "Why?".into() };
    let question = block_on(team.ask_page(&ana(), &ask)).unwrap().question;
    let claimed = world.claim(&reader).unwrap();
    let note = "I read it later".into();
    block_on(team.give_up(&reader, &GiveUp { held: claimed.held, note, drop: false })).unwrap();
    let claimed = world.claim_named(&reader, &question).unwrap();
    let held = block_on(team.renew(&reader, &claimed.held, None)).unwrap().held;
    let reply = Reply { held, text: "The shop was closed.".into(), rests_on: vec![at(PAGE, 1)] };
    block_on(team.reply(&reader, &reply)).unwrap();
    assert_eq!(world.state(&question), State::Done);
}

fn for_reader(name: &str) -> NewTask {
    NewTask { agent: Some(key("agents/reader")), ..new(name) }
}

/// Scenario: agent-onboarding: Work for one that only sees
fn one_that_only_sees_gets_no_work_that_it_may_never_do<S: Store>(world: World<S>) {
    let world = sees(world);
    let plain = world.assign(vec![new("write")]).remove(0);
    let held = world.claim_named(&agent("writer"), &plain).unwrap().held;
    let before = world.last();
    let next = Push { next: vec![for_reader("next")], ..done(&held) };
    for refused in [
        world.try_assign(&ana(), vec![new("one"), for_reader("two")], None).unwrap_err(),
        world.push(&agent("writer"), &next).unwrap_err(),
    ] {
        let refused = refused.to_string();
        assert!(refused.contains("`agents/reader` may only read"), "{refused}");
        assert!(refused.contains("name another agent"), "it says no way out: {refused}");
    }
    assert_eq!(world.last(), before, "something was stored");
    // Its place counts only once a person approved it, and so does the next one.
    hand_in(&world, Some(1), "b").unwrap();
    assert!(world.try_assign(&ana(), vec![for_reader("two")], None).is_err());
    world.judge("agents/reader", 2, Act::Approve);
    world.try_assign(&ana(), vec![for_reader("two")], None).unwrap();
    assert!(world.claim(&agent("reader")).is_some());
}

/// How a task stands on the board, and why it waits.
fn stands<S: Store>(world: &World<S>, task: &Key) -> (Stage, Option<String>) {
    let board = block_on(world.team.board(&ana(), &BoardAsk::default())).unwrap();
    let line = board.lines.into_iter().find(|line| line.line.key == *task).unwrap();
    let why = if let State::Waiting(why) = line.line.state { Some(why) } else { None };
    (line.stage, why)
}

/// Scenario: agent-onboarding: Its place is lowered later
fn a_task_from_before_waits_for_a_person<S: Store>(world: World<S>) {
    let world = with_seats(world);
    let reader = agent("reader");
    hand_in(&world, None, "b").unwrap();
    world.judge("agents/reader", 1, Act::Approve);
    let task = world.assign(vec![for_reader("sort")]).remove(0);
    assert_eq!(stands(&world, &task).0, Stage::Ready);
    hand_in(&world, Some(1), "a").unwrap();
    assert_eq!(stands(&world, &task).0, Stage::Ready, "nobody approved the new place");
    world.judge("agents/reader", 2, Act::Approve);
    let (stage, why) = stands(&world, &task);
    assert_eq!(stage, Stage::Waiting);
    assert!(why.unwrap().starts_with("reader may only read"));
    let today = block_on(world.team.today(&ana(), &SeenBy::default())).unwrap();
    assert_eq!(today.questions.iter().map(|line| &line.key).collect::<Vec<_>>(), [&task]);
    // Words give it no other place, and the refusal says what does.
    let version = world.get(task.as_str()).unwrap().version;
    let answer =
        |drop| Answer { task: task.clone(), saw: version, text: "Go on".into(), drop, answers: Vec::new() };
    let refused = block_on(world.team.answer(&ana(), &answer(false))).unwrap_err().to_string();
    assert!(refused.contains("may only read"), "{refused}");
    assert_eq!(code(world.claim_named(&reader, &task)), "only_sees");
    // What it holds already ends by itself, and a question is still its work.
    let ask = AskPage { page: at("agents/reader", 2), agent: key("agents/reader"), question: "Why?".into() };
    let question = block_on(world.team.ask_page(&ana(), &ask)).unwrap().question;
    assert_eq!(stands(&world, &question).0, Stage::Ready);
    // Once it may write again, it goes on by itself.
    hand_in(&world, Some(2), "b").unwrap();
    world.judge("agents/reader", 3, Act::Approve);
    assert_eq!(stands(&world, &task).0, Stage::Ready);
    block_on(world.team.answer(&ana(), &answer(true))).unwrap();
}

/// Scenario: agent-onboarding: Its place is lowered later
fn a_task_for_one_that_left_waits_for_a_person<S: Store>(world: World<S>) {
    let world = with_seats(world);
    let task = world.assign(vec![for_reader("sort")]).remove(0);
    set(&world, "agents/reader", Stands::Out);
    let (stage, why) = stands(&world, &task);
    assert_eq!(stage, Stage::Waiting);
    assert!(why.unwrap().starts_with("reader has left the team"));
    set(&world, "agents/reader", Stands::Team);
    assert_eq!(stands(&world, &task).0, Stage::Ready);
}

/// Scenario: agent-onboarding: An agent changes itself
fn the_place_counts_once_a_person_approved_it<S: Store>(world: World<S>) {
    let world = with_seats(world);
    let reader = agent("reader");
    let write = |name: &str| {
        world.push(&reader, &Push { artifacts: vec![made(name, None, "Hello")], ..nothing(None) }).map(drop)
    };
    hand_in(&world, None, "a").unwrap();
    write("notes/one").unwrap();
    assert_eq!(
        (line(&world, "agents/reader").approved, line(&world, "agents/reader").waits),
        (None, Some(Version(1)))
    );
    world.judge("agents/reader", 1, Act::Approve);
    assert_eq!(code(write("notes/two")), "only_sees");
    hand_in(&world, Some(1), "b").unwrap();
    assert_eq!(code(write("notes/two")), "only_sees", "nobody approved the new place");
    let shown = line(&world, "agents/reader");
    assert_eq!((shown.approved, shown.waits), (Some(Version(1)), Some(Version(2))));
    // Whoever loses every approval does not gain by it.
    world.judge("agents/reader", 1, Act::Refuse);
    assert_eq!(code(write("notes/two")), "only_sees");
    world.judge("agents/reader", 2, Act::Approve);
    write("notes/two").unwrap();
    let shown = line(&world, "agents/reader");
    assert_eq!((shown.approved, shown.waits, shown.seat.window), (Some(Version(2)), None, false));
}

fn a_place_that_nobody_can_read_is_refused<S: Store>(world: World<S>) {
    let world = with_seats(world);
    let refused = hand_in(&world, None, "c").unwrap_err().to_string();
    assert!(refused.contains("agent.toml") && refused.contains("everywhere"), "{refused}");
    // Someone wrote it past the team, and a person approved it. Then it is held to the least.
    let Made { key: name, artifact, .. } = folder("agents/reader", None, "c");
    world.put(name.as_str(), Fact::new(artifact, Kind::Derived, Status::Proposed));
    world.judge("agents/reader", 1, Act::Approve);
    let page = Push { artifacts: vec![made("notes/mine", None, "Hello")], ..nothing(None) };
    let refused = world.push(&agent("reader"), &page).unwrap_err().to_string();
    assert!(refused.contains("agent.toml"), "{refused}");
}

/// The writer does a new task and gives a page. Gives the task.
fn gives<S: Store>(world: &World<S>, name: &str) -> Key {
    let task = world.assign(vec![new(name)]).remove(0);
    let claimed = world.claim_named(&agent("writer"), &task).unwrap();
    let push = Push { artifacts: vec![made(&format!("notes/{name}"), None, "Hello")], ..done(&claimed.held) };
    world.push(&agent("writer"), &push).unwrap();
    task
}

const ON_TRIAL: Stands = Stands::Trial { results: 5 };

/// Scenario: agent-onboarding: Five results
fn each_first_result_waits_for_a_yes<S: Store>(world: World<S>) {
    set(&world, "agents/writer", ON_TRIAL);
    let tasks = world.assign(vec![new("write"), common::after("send", &["write"])]);
    let claimed = world.claim_named(&agent("writer"), &tasks[0]).unwrap();
    assert!(claimed.on_trial);
    let push = Push { artifacts: vec![made("notes/offer", None, "Buy")], ..done(&claimed.held) };
    let draft = world.push(&agent("writer"), &push).unwrap().written.remove(0);
    assert!(world.claim(&agent("sender")).is_none(), "nobody has read it");
    let board = block_on(world.team.task(&ana(), &tasks[0])).unwrap();
    assert_eq!(board.line.line.decide, std::slice::from_ref(&draft));
    world.judge(draft.key.as_str(), 1, Act::Approve);
    assert!(world.claim(&agent("sender")).is_some());
    // One that gives nothing ends as before.
    let told = world.assign(vec![new("tell")]).remove(0);
    world.finish(&agent("writer"), &told);
    assert_eq!(world.state(&told), State::Done);

    set(&world, "agents/writer", Stands::Team);
    let task = gives(&world, "later");
    assert!(!world.task(&task).needs_yes, "it is in the team now");
}

/// Scenario: agent-onboarding: Five results
fn a_person_reads_five_results<S: Store>(world: World<S>) {
    gives(&world, "before");
    world.judge("notes/before", 1, Act::Approve);
    world.later(1);
    set(&world, "agents/writer", ON_TRIAL);
    let count = |good, decide| Some(TrialCount { results: 5, good, sent_back: 0, decide });
    assert_eq!(line(&world, "agents/writer").trial, count(0, false), "what it did before does not count");
    for number in 0..5 {
        world.later(1);
        let name = format!("page-{number}");
        let draft = world.task(&gives(&world, &name)).outputs.remove(0);
        assert_eq!(line(&world, "agents/writer").trial, count(number, false), "nobody has read this one");
        world.judge(draft.key.as_str(), 1, Act::Approve);
    }
    assert_eq!(line(&world, "agents/writer").trial, count(5, true));
    // Until the person decides, the next one waits too.
    assert!(world.task(&gives(&world, "sixth")).needs_yes);
    world.later(1);
    set(&world, "agents/writer", ON_TRIAL);
    assert_eq!(line(&world, "agents/writer").trial, count(0, false), "five more");
    set(&world, "agents/writer", Stands::Team);
    assert_eq!(line(&world, "agents/writer").trial, None);
}

/// Scenario: agent-onboarding: It is sent back
fn a_result_that_was_sent_back_does_not_count<S: Store>(world: World<S>) {
    set(&world, "agents/writer", ON_TRIAL);
    let task = gives(&world, "offer");
    let draft = world.task(&task).outputs.remove(0).key;
    world.judge(draft.as_str(), 1, Act::Refuse);
    let trial = |good, sent_back| Some(TrialCount { results: 5, good, sent_back, decide: false });
    assert_eq!(line(&world, "agents/writer").trial, trial(0, 1));
    let claimed = world.claim_named(&agent("writer"), &task).unwrap();
    assert!(claimed.task.note.contains("Not yet"), "{}", claimed.task.note);
    let push = Push { artifacts: vec![made("notes/offer", Some(1), "Better")], ..done(&claimed.held) };
    world.push(&agent("writer"), &push).unwrap();
    assert_eq!(line(&world, "agents/writer").trial, trial(0, 1));
    world.judge(draft.as_str(), 2, Act::Approve);
    assert_eq!(line(&world, "agents/writer").trial, trial(1, 0));
}

/// Scenario: agent-onboarding: Five results
fn one_that_is_out_does_nothing<S: Store>(world: World<S>) {
    let task = world.assign(vec![new("write")]).remove(0);
    let claimed = world.claim_named(&agent("writer"), &task).unwrap();
    set(&world, "agents/writer", Stands::Out);
    let before = world.last();
    assert_eq!(code(world.push(&agent("writer"), &done(&claimed.held))), "out");
    let claim = ClaimAsk::default();
    assert_eq!(code(block_on(world.team.claim(&agent("writer"), &claim))), "out");
    let more = Assign { tasks: vec![NewTask { needs_yes: true, ..new("more") }], from: None };
    assert_eq!(code(block_on(world.team.assign(&agent("writer"), &more))), "out");
    assert_eq!(world.last(), before);
    set(&world, "agents/writer", Stands::Team);
    world.push(&agent("writer"), &done(&claimed.held)).unwrap();
}

/// Scenario: agent-page: It reads after it was taken out
fn a_server_can_ask_who_reads_nothing<S: Store>(world: World<S>) {
    let names = ["agents/writer", "agents/reader", "people/ana", "agents"];
    let ask = |team: &Team<S>| names.map(|name| block_on(team.reads_nothing(&key(name))).unwrap());
    assert_eq!(ask(&world.team), [false; 4]);
    // The decision comes from another program, and the next question knows it already.
    let other = Team::new(world.store.clone(), world.clock.clone());
    let place = |stands| {
        let ask = SetMember { agent: key("agents/writer"), stands: Some(stands), undo: None };
        block_on(other.set_member(&ana(), &ask)).unwrap();
    };
    let undo = |decided| {
        let ask = SetMember { agent: key("agents/writer"), stands: None, undo: Some(Version(decided)) };
        block_on(other.set_member(&ana(), &ask)).unwrap();
    };
    place(Stands::Out);
    assert_eq!(ask(&world.team), [true, false, false, false]);
    undo(1);
    assert_eq!(ask(&world.team), [false; 4], "the first decision is taken back");
    place(Stands::Out);
    assert_eq!(ask(&world.team), [true, false, false, false]);
    for stands in [Stands::Trial { results: 1 }, Stands::Team] {
        place(stands);
        assert_eq!(ask(&world.team), [false; 4], "{stands:?}");
    }
    place(Stands::Out);
    assert_eq!(ask(&world.team), [true, false, false, false]);
    undo(6);
    assert_eq!(ask(&world.team), [false; 4], "a later one is taken back");
}

fn only_a_person_who_may_approve_decides<S: Store>(world: World<S>) {
    let set = |who: &Who, name: &str, stands| {
        let ask = SetMember { agent: key(name), stands: Some(stands), undo: None };
        code(block_on(world.team.set_member(who, &ask)))
    };
    let bo = common::who("people/bo", factkeep_team::shapes::Role::Work, "page");
    assert_eq!(set(&agent("writer"), "agents/writer", Stands::Team), "forbidden");
    assert_eq!(set(&bo, "agents/writer", Stands::Team), "forbidden");
    assert_eq!(set(&ana(), "people/bo", Stands::Out), "invalid");
    assert_eq!(set(&ana(), "agents/writer", Stands::Trial { results: 0 }), "invalid");
    let member = Write::new(key("sys/agents/writer"), Fact::new(json!(1), Kind::Asserted, Status::Supported));
    assert!(block_on(world.team.write(&ana(), vec![member], Vec::new())).is_err());
}

fn undo<S: Store>(world: &World<S>, who: &Who, version: u64) -> Result<AgentLine, Error> {
    let ask = SetMember { agent: key("agents/writer"), stands: None, undo: Some(Version(version)) };
    block_on(world.team.set_member(who, &ask))
}

/// Scenario: agent-onboarding: A decision about an agent is undone
fn an_undone_decision_leaves_the_count_where_it_was<S: Store>(world: World<S>) {
    let count = |good| Some(TrialCount { results: 5, good, sent_back: 0, decide: false });
    let writer = || line(&world, "agents/writer");
    set(&world, "agents/writer", ON_TRIAL);
    for number in 0..3 {
        world.later(1);
        let name = format!("page-{number}");
        let draft = world.task(&gives(&world, &name)).outputs.remove(0);
        world.judge(draft.key.as_str(), 1, Act::Approve);
    }
    let bo = common::who("people/bo", factkeep_team::shapes::Role::Approve, "page");
    for (stands, version) in [(Stands::Team, 2), (Stands::Out, 4)] {
        world.later(1);
        set(&world, "agents/writer", stands);
        let now = writer();
        assert_eq!((now.stands, now.decided, now.trial), (stands, Some(Version(version)), None));
        world.later(1);
        let back = undo(&world, &bo, version).unwrap();
        assert_eq!((back.stands, back.decided, back.trial), (ON_TRIAL, Some(Version(version + 1)), count(3)));
        assert_eq!(writer(), back);
        let decision = world.get("sys/agents/writer").unwrap();
        assert_eq!(decision.by.person.as_deref(), Some("people/bo"), "the version says who took it back");
        assert_eq!(factkeep_contract::Member::read(&decision.fact).unwrap().by, "people/bo");
    }
    // The next good one counts on.
    world.later(1);
    let draft = world.task(&gives(&world, "next")).outputs.remove(0);
    world.judge(draft.key.as_str(), 1, Act::Approve);
    assert_eq!(writer().trial, count(4));
    // An undo is a decision too, so it can be taken back.
    assert_eq!(undo(&world, &ana(), 5).unwrap().stands, Stands::Out);
    assert_eq!(undo(&world, &ana(), 6).unwrap().trial, count(4));
    // On purpose, it begins anew. That can be undone as well.
    world.later(1);
    set(&world, "agents/writer", ON_TRIAL);
    assert_eq!(writer().trial, count(0));
    assert_eq!(undo(&world, &ana(), 8).unwrap().trial, count(4));
}

/// Scenario: agent-onboarding: The first decision about an agent is undone
fn the_first_decision_is_undone<S: Store>(world: World<S>) {
    let stands = || line(&world, "agents/writer").stands;
    set(&world, "agents/writer", Stands::Out);
    world.later(1);
    let bo = common::who("people/bo", factkeep_team::shapes::Role::Approve, "page");
    let back = undo(&world, &bo, 1).unwrap();
    assert_eq!((back.stands, back.decided, back.trial), (Stands::Team, Some(Version(2)), None));
    assert_eq!(line(&world, "agents/writer"), back);
    let decision = world.get("sys/agents/writer").unwrap();
    let kept = factkeep_contract::Member::read(&decision.fact).unwrap();
    assert_eq!((kept.stands, kept.by.as_str()), (Stands::Team, "people/bo"));
    assert_eq!(kept.at, decision.recorded_at, "it is a decision of this moment");
    // It is one like every other, so it can be taken back too.
    assert_eq!(undo(&world, &ana(), 2).unwrap().stands, Stands::Out);

    // Someone else was faster: theirs stays.
    let ask = |stands, undo| SetMember { agent: key("agents/reader"), stands, undo };
    let set = |ask: &SetMember| block_on(world.team.set_member(&ana(), ask));
    set(&ask(Some(ON_TRIAL), None)).unwrap();
    set(&ask(Some(Stands::Out), None)).unwrap();
    assert_eq!(code(set(&ask(None, Some(Version(1))))), "conflict");
    assert_eq!(line(&world, "agents/reader").stands, Stands::Out);
    assert_eq!(stands(), Stands::Out);
}

/// Scenario: agent-onboarding: The first decision about an agent is undone
fn a_decision_that_nobody_can_read_is_not_the_first<S: Store>(world: World<S>) {
    for stands in ["somewhere", "out"] {
        let member = json!({"_member": {"stands": stands, "by": "people/ana", "at": "2026-01-05T09:00:00Z"}});
        world.put("sys/agents/writer", Fact::new(member, Kind::Asserted, Status::Supported));
    }
    let no = undo(&world, &ana(), 2).unwrap_err();
    assert_eq!(no.report().code, "invalid");
    assert!(no.to_string().contains("cannot be read"), "{no}");
    assert_eq!(line(&world, "agents/writer").stands, Stands::Out);
}

/// Scenario: agent-onboarding: An undo that does not fit
fn an_undo_that_does_not_fit_changes_nothing<S: Store>(world: World<S>) {
    assert_eq!(code(undo(&world, &ana(), 1)), "conflict", "nobody decided yet");
    set(&world, "agents/writer", ON_TRIAL);
    set(&world, "agents/writer", Stands::Team);
    let before = (world.last(), line(&world, "agents/writer"));
    for version in [0, 1, 3] {
        assert_eq!(code(undo(&world, &ana(), version)), "conflict", "{version} is not the newest one");
    }
    let bo = common::who("people/bo", factkeep_team::shapes::Role::Work, "page");
    // The key of this agent says more than an agent may.
    let agent = common::who("agents/writer", factkeep_team::shapes::Role::Manage, "one");
    for who in [&bo, &agent] {
        assert_eq!(code(undo(&world, who, 2)), "forbidden");
    }
    for (stands, version) in [(None, None), (Some(Stands::Out), Some(Version(2)))] {
        let ask = SetMember { agent: key("agents/writer"), stands, undo: version };
        assert_eq!(code(block_on(world.team.set_member(&ana(), &ask))), "invalid");
    }
    // Nobody can send a number of good results, or a day.
    for (word, value) in
        [("good", json!(3)), ("at", json!("2020-01-01T00:00:00Z")), ("by", json!("people/bo"))]
    {
        let mut ask = json!({"agent": "agents/writer", "undo": 2});
        ask[word] = value;
        assert!(serde_json::from_value::<SetMember>(ask).is_err(), "{word}");
    }
    assert_eq!((world.last(), line(&world, "agents/writer")), before);
}
