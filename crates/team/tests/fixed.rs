//! What always needs a person, tried by an agent. A rule that no code applies may not stand on the list.

#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, agent, block_on, key, made, new, nothing, who};
use factkeep_contract::{
    Act, At, Dependency, Fact, Kind, Review, Stands, Status, Store, TryAct, Version, Write,
};
use factkeep_core::{OnlyPeople, Power};
use factkeep_team::Error;
use factkeep_team::shapes::{
    Answer, Around, AskBrief, BeginJob, DecideTry, GiveStep, Judge, MoveTask, PauseMandate, PlaceResult,
    Push, ResumeMandate, Role, SetMember, Skip, StartPlan, StepDone, Stop, TaskIs, TurnThread, UndoMandate,
    Who,
};
use serde_json::json;

over_both! {
    an_agent_is_refused_with_the_words_of_the_rule
    an_agent_moves_nothing_that_agents_work_by
    a_newer_version_of_an_agent_counts_only_after_a_yes
}

/// An agent whose key says more than it may. The rules hold all the same.
fn scout() -> Who {
    who("agents/scout", Role::Manage, "one")
}

fn page(text: &str) -> Fact {
    let value = json!({"_artifact": {"title": "Tea", "body": {"markdown": text}}});
    Fact::new(value, Kind::Asserted, Status::Proposed)
}

/// Lets the agent try it. Nothing if another crate applies this rule, and its tests try it there.
fn tries<S: Store>(world: &World<S>, act: OnlyPeople) -> Option<Result<(), Error>> {
    let (team, me) = (&world.team, &scout());
    let (task, why) = (key("sys/tasks/a"), "I want to".to_owned());
    Some(match act {
        OnlyPeople::Decide => {
            let judge = Judge {
                key: key("yes"),
                saw: Version(1),
                act: Act::Refuse,
                text: why,
                at: None,
                unmoved: Vec::new(),
                place: None,
                leave: false,
            };
            block_on(team.review(me, &judge)).map(drop)
        }
        OnlyPeople::WriteDecided => {
            let write = Write::new(key("new"), Fact { status: Status::Supported, ..page("Mine") });
            block_on(team.write(me, vec![write], Vec::new())).map(drop)
        }
        OnlyPeople::MoveApproved => {
            let (writes, expected) = world.plan("yes", "no");
            block_on(team.write(me, writes, expected)).map(drop)
        }
        OnlyPeople::Settle => block_on(team.settle(me, &key("sys/reviews/yes/comments/a"))).map(drop),
        OnlyPeople::DecideTry => {
            let ask = DecideTry {
                suggestion: key("sys/suggestions/yes/agents/scout/1"),
                saw: Version(1),
                act: TryAct::Yes,
                page_saw: Some(Version(1)),
                back: None,
                text: why,
                unmoved: Vec::new(),
            };
            block_on(team.decide_try(me, &ask)).map(drop)
        }
        OnlyPeople::Answer => {
            let answer = Answer { task, saw: Version(1), text: why, drop: false };
            block_on(team.answer(me, &answer)).map(drop)
        }
        OnlyPeople::ResolveThread => {
            let thread = TurnThread { thread: key("sys/reviews/report/c1") };
            block_on(team.resolve_thread(me, &thread)).map(drop)
        }
        OnlyPeople::GiveBrief => {
            let ask = AskBrief { text: why, place: Some(key("yes")), agent: key("agents/scout") };
            block_on(team.ask_brief(me, &ask)).map(drop)
        }
        OnlyPeople::GiveJob => {
            let ask = BeginJob {
                text: why,
                agent: key("agents/scout"),
                done_when: Vec::new(),
                below: None,
                inputs: Vec::new(),
                plan: true,
            };
            block_on(team.begin_job(me, &ask)).map(drop)
        }
        OnlyPeople::StartPlan => {
            let ask = StartPlan { task, saw: Version(1), seal: why, agents: Vec::new() };
            block_on(team.start_plan(me, &ask, &Around::default())).map(drop)
        }
        OnlyPeople::MoveTask => {
            block_on(team.move_task(me, &MoveTask::to(&task, Version(1), TaskIs::Done))).map(drop)
        }
        OnlyPeople::SkipStep => {
            block_on(team.skip(me, &Skip { run: key("sys/runs/a"), step: "b".into(), why })).map(drop)
        }
        OnlyPeople::StopRun => block_on(team.stop(me, &Stop { run: key("sys/runs/a"), why })).map(drop),
        OnlyPeople::ChooseWho => {
            let ask = GiveStep { run: key("sys/runs/a"), step: "b".into(), to: key("agents/scout") };
            block_on(team.give_step(me, &ask)).map(drop)
        }
        OnlyPeople::HandIn => {
            let ask = StepDone { run: key("sys/runs/a"), step: "b".into(), note: why };
            block_on(team.step_done(me, &ask)).map(drop)
        }
        OnlyPeople::PlaceResult => {
            let (run, result) = (key("sys/runs/a"), key("sys/drafts/a/1"));
            let ask = PlaceResult { run, result, saw: Version(1), place: Some(key("new")) };
            block_on(team.place_result(me, &ask)).map(drop)
        }
        // These need work that is at that step: `following.rs` tries them there.
        OnlyPeople::Sign | OnlyPeople::SendBack => return None,
        OnlyPeople::PlaceAgent => {
            let ask = SetMember { agent: key("agents/scout"), stands: Some(Stands::Team), undo: None };
            block_on(team.set_member(me, &ask)).map(drop)
        }
        OnlyPeople::GiveMandate => {
            let judge = Judge {
                key: key("mandates/tea"),
                saw: Version(1),
                act: Act::Approve,
                text: String::new(),
                at: None,
                unmoved: Vec::new(),
                place: None,
                leave: false,
            };
            block_on(team.review(me, &judge)).map(drop)
        }
        OnlyPeople::TrashMandate => {
            let terms = json!({"covers": {"from": ["agents"]}, "until": "2026-06-30"});
            let mut folder = common::mandate(&terms);
            folder["_artifact"]["trashed"] = json!(true);
            let write = Write::new(key("mandates/tea"), Fact::new(folder, Kind::Asserted, Status::Proposed));
            block_on(team.write(me, vec![write], Vec::new())).map(drop)
        }
        OnlyPeople::PauseMandate => {
            block_on(team.pause_mandates(me, &PauseMandate { mandate: None, why })).map(drop)
        }
        OnlyPeople::ResumeMandate => {
            block_on(team.resume_mandate(me, &ResumeMandate { mandate: key("mandates/tea") })).map(drop)
        }
        OnlyPeople::UndoMandate => {
            let about = Dependency::new(key("yes"), Version(1));
            let ask = UndoMandate {
                mandate: key("mandates/tea"),
                since: None,
                only: Some(about),
                why,
                yes: true,
                saw: None,
            };
            block_on(team.undo(me, &ask)).map(drop)
        }
        // `placing.rs` shows that what it hands in is a draft.
        OnlyPeople::PassTrial => return None,
        // The server applies these: see `crates/cli/tests/server/trust.rs`.
        OnlyPeople::LetAgentIn | OnlyPeople::LetComputerIn | OnlyPeople::GiveKeys | OnlyPeople::MakeSpace => {
            return None;
        }
    })
}

/// Scenario: trust-page: A rule that is no place
fn an_agent_is_refused_with_the_words_of_the_rule<S: Store>(world: World<S>) {
    world.put("yes", page("One"));
    world.judge("yes", 1, Act::Approve);
    let before = world.last();
    for act in OnlyPeople::ALL {
        let Some(tried) = tries(&world, *act) else { continue };
        let refused = tried.expect_err(act.words()).to_string();
        assert!(refused.contains(act.words()), "{act:?} is refused in other words: {refused}");
    }
    assert_eq!(world.last(), before, "nothing changed");
}

/// Scenario: trust-page: A place gets power
fn an_agent_moves_nothing_that_agents_work_by<S: Store>(world: World<S>) {
    world.put("free", page("One"));
    let before = world.last();
    for power in Power::ALL {
        let place = match power {
            Power::Handbook => "handbook/a",
            Power::Policies => "policies/a",
            Power::HowWeWork => "shop/how-we-work",
            Power::Playbooks => "shop/playbooks/a",
            Power::Tips => "shop/tips/a",
            Power::Types => "types/a",
            Power::Agents => "agents/seller/notes",
            Power::Plugins => "shop/plugins/a",
            Power::Mandates => "shop/mandates/a",
            // No page can stand there, so nobody can move one there either.
            Power::Rules => continue,
        };
        let (writes, expected) = world.plan("free", place);
        let refused = block_on(world.team.write(&scout(), writes, expected)).unwrap_err().to_string();
        assert!(refused.contains(power.words()), "{power:?} is refused in other words: {refused}");
        assert!(
            refused.contains(&format!("factkeep mv free {place}")),
            "it says what a person can do: {refused}"
        );
    }
    assert_eq!(world.last(), before, "nothing moved");
}

/// What the list says of a page that a person wrote or approved, and no more than that.
fn a_newer_version_of_an_agent_counts_only_after_a_yes<S: Store>(world: World<S>) {
    world.put("policies/travel", page("By train"));
    world.judge("policies/travel", 1, Act::Approve);
    world.assign(vec![new("write")]);
    let held = world.claim(&agent("writer")).unwrap().held;
    let push = Push { artifacts: vec![made("policies/travel", Some(1), "By plane")], ..nothing(Some(&held)) };
    world.push(&agent("writer"), &push).unwrap();
    let approved = || {
        let both = [key("policies/travel"), Review::decision_key(&key("policies/travel"))];
        let mut all = block_on(world.store.history(&both, At::Latest)).unwrap();
        let decisions = all.pop().unwrap();
        factkeep_team::approved_version(&all.pop().unwrap(), &decisions)
    };
    assert_eq!(world.get("policies/travel").unwrap().version, Version(2), "it may suggest one");
    assert_eq!(approved(), Some(Version(1)));
    world.judge("policies/travel", 2, Act::Approve);
    assert_eq!(approved(), Some(Version(2)));
}
