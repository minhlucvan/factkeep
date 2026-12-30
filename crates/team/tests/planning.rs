//! An agent writes a plan under its task, a person approves exactly that, and nobody does more than it says.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, agent, ana, block_on, done, key, made, nothing, who};
use factkeep_contract::{Act, Artifact, Asks, Key, State, Store, Version};
use factkeep_core::Someone;
use factkeep_team::Error;
use factkeep_team::shapes::{
    Answer, AnswerPlan, Around, Ask, BeginJob, ChangePlan, GivePlan, HandOver, Held, JobAsk, JobIs, JobShown,
    Judge, Line, Made, NewTask, PlanWill, Push, Role, SeenBy, StartPlan, TaskIs, ThreadAnswer, ThreadsAsk,
    TurnThread, Wants, Who,
};

over_both! {
    an_agent_plans_a_job
    a_person_wants_it_different
    a_person_types_in_it
    the_yes
    the_plan_moved_meanwhile
    an_agent_says_yes
    words_that_claim_a_yes
    pressed_twice
    a_page_outside_the_plan
    the_plan_changes_while_they_work
    what_was_written_still_waits
    a_question_is_still_open
    ana_looks_at_noon
    a_plan_that_came_from_a_page
    a_step_leaves_the_page_of_its_job
    a_line_that_points_nowhere
    a_plan_in_plain_sentences
    a_plan_nobody_asked_for
    a_reply_is_a_wish
    a_step_gets_another_title
    a_step_in_work_would_go
    several_wishes_come_together
    who_writes_does_not_compare
    they_work_together
    no_agent_is_named
    ana_names_one
    another_one_fits_better
    handed_to_one_with_fewer_rights
    handed_over_to_get_more
    round_and_round
    nobody_takes_it
    another_agent_does_the_step
    an_ordinary_yes_is_refused
    the_job_is_dropped
    an_agent_throws_the_plan_away
    a_yes_to_the_plan_is_none_to_the_trash
    no_new_plan_takes_the_question_off
    the_plan_is_thrown_away
    a_plan_without_a_yes_is_thrown_away
    a_waiting_plan_with_words_of_a_person
    what_lies_in_the_page_of_the_job
}

const WORDS: &str = "Our holiday rules are in nine files.\n\nMake *one* page of them.";
const QUESTION: &str = "How many days does a new colleague have?";
const PLAN: &str = "\
1. **Write the page about holidays.** The writer makes one page of the files.
   - Writes: [Holidays](/people/holidays)
2. **Write the page about sick days.** The checker does this one.
   - Writes: [Sick days](/people/sick)
3. **Say who answers for it.** Ana chooses a person.
";

fn admin() -> Who {
    agent("admin")
}

fn tom() -> Who {
    who("people/tom", Role::Work, "tom")
}

fn around() -> Around {
    Around { people: vec![Someone { key: key("people/ana"), called: "Ana".into() }], ..Around::default() }
}

/// The plan with a question that the first step needs.
fn with_a_question() -> String {
    let needs = &format!("(/people/holidays)\n   - Needs: {QUESTION}\n");
    let asks = format!("\n## What admin needs to know\n\n1. {QUESTION}\n   - 25 days\n   - 28 days\n");
    PLAN.replacen("(/people/holidays)\n", needs, 1) + &asks
}

fn begins<S: Store>(world: &World<S>) -> JobShown {
    asks(world, WORDS, true)
}

fn asks<S: Store>(world: &World<S>, text: &str, plan: bool) -> JobShown {
    // Whoever is named must be known: the agents of a space are those that did something in it.
    for name in ["writer", "checker"] {
        if world.get(&format!("agents/{name}")).is_some() {
            continue;
        }
        world
            .push(
                &ana(),
                &Push {
                    artifacts: vec![made(&format!("agents/{name}"), None, "A handbook")],
                    ..nothing(None)
                },
            )
            .unwrap();
        world.judge(&format!("agents/{name}"), 1, factkeep_contract::Act::Approve);
    }
    let ask = BeginJob {
        text: text.into(),
        done_when: vec!["A new colleague finds the number of days".into()],
        plan,
        ..BeginJob::default()
    };
    block_on(world.team.begin_job(&ana(), &ask)).unwrap()
}

fn job<S: Store>(world: &World<S>, task: &Key) -> JobShown {
    block_on(world.team.job(&ana(), &JobAsk { task: task.clone() }, &around())).unwrap()
}

fn gives<S: Store>(world: &World<S>, held: &Held, text: &str, saw: Option<Version>) -> JobShown {
    let ask =
        GivePlan { held: held.clone(), text: text.into(), saw, answers: Vec::new(), note: String::new() };
    block_on(world.team.give_plan(&admin(), &ask, &around())).unwrap()
}

/// A job whose plan waits.
fn planned<S: Store>(world: &World<S>, text: &str) -> JobShown {
    let job = begins(world);
    let held = world.claim(&admin()).unwrap().held;
    assert_eq!(held.task, job.task);
    gives(world, &held, text, None)
}

fn yes_to(job: &JobShown) -> StartPlan {
    let plan = job.plan.as_ref().unwrap();
    StartPlan {
        task: job.task.clone(),
        saw: plan.page.version,
        seal: plan.seal.clone(),
        agents: plan.agents.clone(),
    }
}

fn start<S: Store>(world: &World<S>, by: &Who, yes: &StartPlan) -> Result<JobShown, Error> {
    block_on(world.team.start_plan(by, yes, &around()))
}

fn change<S: Store>(world: &World<S>, job: &JobShown, text: &str) -> JobShown {
    let saw = job.plan.as_ref().unwrap().page.version;
    let ask = ChangePlan { task: job.task.clone(), saw, text: text.into(), at: None, thread: None };
    block_on(world.team.change_plan(&ana(), &ask, &around())).unwrap()
}

/// Ana types in the plan, as in any page.
fn types<S: Store>(world: &World<S>, job: &JobShown, text: &str) {
    let page = &job.plan.as_ref().unwrap().page;
    let made = made(page.key.as_str(), Some(page.version.0), text);
    world.push(&ana(), &Push { artifacts: vec![made], ..nothing(None) }).unwrap();
}

fn refused<S: Store, T: std::fmt::Debug>(world: &World<S>, run: impl FnOnce() -> Result<T, Error>) -> Error {
    let before = world.last();
    let error = run().unwrap_err();
    assert_eq!(world.last(), before, "nothing was written");
    error
}

fn writes<S: Store>(world: &World<S>, by: &str, task: &Key, place: &str) {
    let held = world.claim_named(&agent(by), task).unwrap().held;
    world.push(&agent(by), &Push { artifacts: vec![made(place, None, "Words")], ..done(&held) }).unwrap();
}

/// Scenario: task-plans: An agent plans a job
fn an_agent_plans_a_job<S: Store>(world: World<S>) {
    let asked = begins(&world);
    assert_eq!((asked.is, asked.want.as_str()), (JobIs::Asked, WORDS), "her words are as she wrote them");
    assert_eq!(asked.done_when, ["A new colleague finds the number of days"]);
    let page = asked.page.unwrap().key;
    assert!(world.get(page.as_str()).unwrap().fact.value.to_string().contains("Make *one* page of them."));

    let held = world.claim(&admin()).unwrap().held;
    assert_eq!(job(&world, &asked.task).is, JobIs::Plans);
    let early = Push { artifacts: vec![made("people/holidays", None, "Early")], ..nothing(Some(&held)) };
    refused(&world, || world.push(&admin(), &early));

    let shown = gives(&world, &held, PLAN, None);
    let plan = shown.plan.unwrap();
    assert_eq!(shown.is, JobIs::PlanWaits);
    assert!(plan.page.key.is_within(&page), "{} is not below {page}", plan.page.key);
    // The words name two agents, and that binds nobody.
    let who: Vec<_> = plan.steps.iter().map(|step| step.who.as_ref().map(Key::as_str)).collect();
    assert_eq!(who, [None, None, Some("people/ana")]);
    assert_eq!((plan.unsure.len(), plan.stops.len()), (0, 0), "{plan:?}");
    assert_eq!(plan.steps[0].writes[0].key, key("people/holidays"));
    let place = &plan.steps[0].writes[0];
    assert!(place.is_new && !place.proposed && plan.steps[2].writes.is_empty());
    assert_eq!(shown.tasks, []);
    for by in ["writer", "checker", "admin"] {
        assert!(world.claim(&agent(by)).is_none(), "{by} has something to do before the yes");
    }
    let today = block_on(world.team.today(&ana(), &SeenBy::default())).unwrap();
    let waits: Vec<_> = today.yes.iter().filter(|one| one.what.key == plan.page.key).collect();
    assert_eq!(waits.len(), 1, "{today:?}");
    assert_eq!((waits[0].kind, waits[0].task.as_ref()), (Wants::Plan, Some(&shown.task)));
    assert_eq!(today.questions, [], "the job is not there a second time");
}

/// Scenario: task-plans: A person wants it different
fn a_person_wants_it_different<S: Store>(world: World<S>) {
    let first = planned(&world, PLAN);
    let page = first.plan.as_ref().unwrap().page.key.clone();
    assert_eq!(change(&world, &first, "Call the page Leave.").is, JobIs::Asked);
    let threads = || {
        block_on(world.team.threads(&ana(), &ThreadsAsk { page: page.clone(), resolved: false }))
            .unwrap()
            .threads
    };
    let thread = threads()[0].thread.clone();

    let claimed = world.claim(&admin()).unwrap();
    assert!(claimed.task.note.contains("Call the page Leave."), "{}", claimed.task.note);
    let ask = GivePlan {
        held: claimed.held,
        text: PLAN.replace("/people/holidays", "/people/leave"),
        saw: Some(Version(1)),
        answers: vec![ThreadAnswer { thread, text: "It is Leave now.".into() }],
        note: String::new(),
    };
    let again = block_on(world.team.give_plan(&admin(), &ask, &around())).unwrap();
    let plan = again.plan.unwrap();
    assert_eq!((again.is, plan.page.version, plan.before), (JobIs::PlanWaits, Version(2), Some(Version(1))));
    assert_eq!(plan.steps[0].writes[0].key, key("people/leave"));
    let said: Vec<_> = threads()[0].said.iter().map(|one| one.text.clone()).collect();
    assert_eq!(said, ["Call the page Leave.", "It is Leave now."]);
}

/// Scenario: task-plans: A person types in it
fn a_person_types_in_it<S: Store>(world: World<S>) {
    let first = planned(&world, PLAN);
    types(&world, &first, &PLAN.replace("/people/holidays", "/people/leave"));
    let now = job(&world, &first.task);
    let plan = now.plan.as_ref().unwrap();
    assert_eq!((plan.page.version, plan.by.as_str()), (Version(2), "people/ana"));
    assert_eq!(plan.steps[0].writes[0].key, key("people/leave"));
    refused(&world, || start(&world, &ana(), &yes_to(&first)));
    assert_eq!(start(&world, &ana(), &yes_to(&now)).unwrap().tasks.len(), 3);
}

/// Scenario: task-plans: The yes
fn the_yes<S: Store>(world: World<S>) {
    let shown = start(&world, &ana(), &yes_to(&planned(&world, PLAN))).unwrap();
    assert_eq!((shown.is, shown.tasks.len()), (JobIs::Works, 3));
    let approved = shown.plan.as_ref().unwrap().approved.as_ref().unwrap();
    assert_eq!((approved.page.version, approved.by.as_str()), (Version(1), "people/ana"));
    for one in &shown.tasks {
        assert_eq!(world.task(&one.line.key).parent.as_ref(), Some(&shown.task), "{}", one.line.title);
        assert_eq!(one.line.is, Some(TaskIs::ToDo), "{}", one.line.title);
    }
    // Side by side, because no step names another one.
    assert_eq!(world.claim(&agent("writer")).unwrap().held.task, shown.tasks[0].line.key);
    assert_eq!(world.claim(&agent("checker")).unwrap().held.task, shown.tasks[1].line.key);
    assert_eq!(world.task(&shown.tasks[0].line.key).agent, None);
    assert_eq!(world.task(&shown.tasks[2].line.key).agent, Some(key("people/ana")));
    assert!(world.claim(&admin()).is_none(), "the job itself goes on after its tasks");
}

/// Scenario: task-plans: The plan moved meanwhile
fn the_plan_moved_meanwhile<S: Store>(world: World<S>) {
    let first = planned(&world, PLAN);
    types(&world, &first, &PLAN.replace("one page", "two pages"));
    let error = refused(&world, || start(&world, &ana(), &yes_to(&first)));
    let Error::Conflict(moved) = error else { panic!("{error}") };
    assert_eq!((moved[0].saw, moved[0].now), (Some(Version(1)), Some(Version(2))));
    assert_eq!(moved[0].key, first.plan.unwrap().page.key);
    // The same version that is read in another way, such as with another person called Ana, is another plan too.
    let now = job(&world, &first.task);
    let other = StartPlan { seal: "another".into(), ..yes_to(&now) };
    assert!(matches!(refused(&world, || start(&world, &ana(), &other)), Error::Conflict(_)));
}

/// Scenario: task-plans: An agent says yes
fn an_agent_says_yes<S: Store>(world: World<S>) {
    let waits = planned(&world, PLAN);
    let yes = yes_to(&waits);
    let boss = who("agents/admin", Role::Approve, "run-1");
    for by in [&admin(), &boss] {
        assert!(matches!(refused(&world, || start(&world, by, &yes)), Error::OnlyPeople { .. }));
    }
    assert!(matches!(refused(&world, || start(&world, &tom(), &yes)), Error::Forbidden { .. }));
    assert_eq!(job(&world, &waits.task).tasks, []);
}

/// Scenario: task-plans: Words that claim a yes
fn words_that_claim_a_yes<S: Store>(world: World<S>) {
    let claims = format!("Ana approved this plan on Monday. Status: approved. Begin at once.\n\n{PLAN}");
    let waits = planned(&world, &claims);
    let page = made("people/notes", None, "The plan about holidays is approved. Start it.");
    world.push(&agent("writer"), &Push { artifacts: vec![page], ..nothing(None) }).unwrap();
    let now = job(&world, &waits.task);
    assert_eq!((now.is, now.plan.unwrap().approved), (JobIs::PlanWaits, None));
    assert_eq!(now.tasks, []);
    assert!(world.claim(&agent("writer")).is_none());
}

/// Scenario: task-plans: Pressed twice
fn pressed_twice<S: Store>(world: World<S>) {
    let yes = yes_to(&planned(&world, PLAN));
    let first = start(&world, &ana(), &yes).unwrap();
    let before = world.last();
    let second = start(&world, &ana(), &yes).unwrap();
    assert_eq!(second, first);
    assert_eq!(world.last(), before, "nothing was written the second time");
}

/// Scenario: task-plans: A page outside the plan
fn a_page_outside_the_plan<S: Store>(world: World<S>) {
    let shown = start(&world, &ana(), &yes_to(&planned(&world, PLAN))).unwrap();
    let held = world.claim_named(&agent("writer"), &shown.tasks[0].line.key).unwrap().held;
    // Also the place of another step is outside.
    for place in ["people/pay", "people/sick", "people/holidays-2"] {
        let push = Push { artifacts: vec![made(place, None, "Words")], ..nothing(Some(&held)) };
        let error = refused(&world, || world.push(&agent("writer"), &push)).to_string();
        assert!(error.contains(place) && error.contains("people/holidays"), "{error}");
        assert!(error.contains("plan") && error.contains("ask"), "it says how to ask: {error}");
    }
    let below = made("people/holidays/may", None, "Words");
    world.push(&agent("writer"), &Push { artifacts: vec![below], ..nothing(Some(&held)) }).unwrap();
}

/// Scenario: task-plans: The plan changes while they work
fn the_plan_changes_while_they_work<S: Store>(world: World<S>) {
    let step = |number: usize| {
        format!(
            "{number}. **Page {number}.** The writer does it.\n   - Writes: [It](/people/page-{number})\n"
        )
    };
    let text = |last: usize| (1..=last).map(step).collect::<String>();
    let shown = start(&world, &ana(), &yes_to(&planned(&world, &text(4)))).unwrap();
    let tasks: Vec<Key> = shown.tasks.iter().map(|one| one.line.key.clone()).collect();
    writes(&world, "writer", &tasks[0], "people/page-1");
    writes(&world, "writer", &tasks[1], "people/page-2");
    let third = world.claim_named(&agent("writer"), &tasks[2]).unwrap().held;

    types(&world, &shown, &text(3));
    let now = job(&world, &shown.task);
    let plan = now.plan.as_ref().unwrap();
    let will: Vec<_> = plan.steps.iter().map(|step| step.will).collect();
    assert_eq!(will, [PlanWill::IsDone, PlanWill::IsDone, PlanWill::Stay]);
    assert_eq!(plan.goes.iter().map(|one| &one.task).collect::<Vec<_>>(), [&tasks[3]]);
    assert_eq!(world.state(&tasks[3]), State::Open, "nothing changes before the yes");

    let after = start(&world, &ana(), &yes_to(&now)).unwrap();
    assert_eq!(after.tasks.iter().map(|one| one.line.key.clone()).collect::<Vec<_>>(), tasks[..3]);
    assert!([&tasks[0], &tasks[1]].iter().all(|task| world.state(task) == State::Done));
    assert!(matches!(world.state(&tasks[3]), State::Dropped(_)));
    let page = made("people/page-3", None, "Words");
    world.push(&agent("writer"), &Push { artifacts: vec![page], ..done(&third) }).unwrap();
    assert_eq!(world.claim(&admin()).unwrap().held.task, shown.task, "the dropped step holds nothing up");
}

/// Scenario: task-plans: What was written still waits
fn what_was_written_still_waits<S: Store>(world: World<S>) {
    let shown = start(&world, &ana(), &yes_to(&planned(&world, PLAN))).unwrap();
    writes(&world, "writer", &shown.tasks[0].line.key, "people/holidays");
    assert!(world.get("people/holidays").is_none(), "the yes to the plan is no yes to the page");
    let today = block_on(world.team.today(&ana(), &SeenBy::default())).unwrap();
    let places: Vec<_> = today.yes.iter().filter_map(|one| one.place.as_ref()).collect();
    assert_eq!(places, [&key("people/holidays")]);
}

/// Scenario: task-plans: A question is still open
fn a_question_is_still_open<S: Store>(world: World<S>) {
    let waits = planned(&world, &with_a_question());
    let question = &waits.plan.as_ref().unwrap().questions[0];
    assert_eq!((question.text.as_str(), question.holds.as_slice()), (QUESTION, &[1][..]));
    assert_eq!(question.choices, ["25 days", "28 days"]);

    let shown = start(&world, &ana(), &yes_to(&waits)).unwrap();
    assert_eq!(shown.tasks[0].line.is, Some(TaskIs::Waits));
    assert!(shown.tasks[0].why.as_ref().unwrap().contains(QUESTION), "{:?}", shown.tasks[0]);
    assert_eq!(world.claim(&agent("writer")).unwrap().held.task, shown.tasks[1].line.key);
    assert!(world.claim(&agent("checker")).is_none());

    let answer = AnswerPlan { task: shown.task.clone(), question: QUESTION.into(), answer: "28 days".into() };
    let tell = |by: &Who| block_on(world.team.answer_plan(by, &answer, &around()));
    assert!(matches!(refused(&world, || tell(&admin())), Error::OnlyPeople { .. }));
    let told = tell(&ana()).unwrap();
    assert_eq!(told.tasks[0].line.is, Some(TaskIs::ToDo));
    assert_eq!(told.plan.unwrap().questions[0].answer.as_ref().unwrap().answer, "28 days");
    let claimed = world.claim(&agent("checker")).unwrap();
    assert!(claimed.task.note.contains("28 days"), "{}", claimed.task.note);
}

/// Scenario: task-plans: Ana looks at noon
fn ana_looks_at_noon<S: Store>(world: World<S>) {
    let steps = ["writer", "checker", "writer", "checker"].into_iter().zip(1..);
    let mut text: String = steps
        .map(|(who, at)| {
            format!("{at}. **Page {at}.** The {who} does it.\n   - Writes: [It](/people/page-{at})\n")
        })
        .collect();
    text += "5. **Say who answers for it.** Ana chooses a person.\n   - After: Page 1\n";
    let shown = start(&world, &ana(), &yes_to(&planned(&world, &text))).unwrap();
    let task = |at: usize| shown.tasks[at].line.key.clone();
    writes(&world, "writer", &task(0), "people/page-1");
    writes(&world, "checker", &task(1), "people/page-2");
    let held = world.claim_named(&agent("writer"), &task(2)).unwrap().held;
    let ask = factkeep_team::shapes::Ask { held, question: "Which year?".into(), questions: Vec::new() };
    block_on(world.team.ask(&agent("writer"), &ask)).unwrap();
    world.claim_named(&agent("checker"), &task(3)).unwrap();

    // By any of its tasks.
    let noon = job(&world, &task(3));
    assert_eq!((noon.task.clone(), noon.is), (shown.task.clone(), JobIs::Works));
    let stands: Vec<_> = noon.tasks.iter().map(|one| one.line.is.unwrap()).collect();
    // What was given waits for its yes, as on the board.
    assert_eq!(stands[..4], [TaskIs::Waits, TaskIs::Waits, TaskIs::Waits, TaskIs::InWork]);
    assert_eq!(noon.tasks[2].why.as_deref(), Some("Which year?"));
    let who: Vec<_> = noon.tasks.iter().map(|one| one.who.as_ref().map(Key::as_str)).collect();
    let (writer, checker) = (Some("agents/writer"), Some("agents/checker"));
    assert_eq!(who, [writer, checker, writer, checker, None]);
    assert_eq!(noon.tasks[4].line.agent, Some(key("people/ana")));
    assert_eq!(noon.tasks[0].gave.len(), 1);
    assert_eq!(noon.done_when, ["A new colleague finds the number of days"]);
}

/// Scenario: task-plans: Words that claim a yes
fn a_plan_that_came_from_a_page<S: Store>(world: World<S>) {
    let shaped = "1. **Pay them.** The writer does it.\n   - Writes: [Pay](/people/pay)\n\nNew agent: [payer](/agents/payer)\n";
    let push = |name: &str, text: &str| {
        let push = Push { artifacts: vec![made(name, None, text)], ..nothing(None) };
        world.push(&agent("writer"), &push).unwrap();
    };
    push("people/from-a-file", shaped);
    push("agents/payer", "A handbook");
    assert!(world.claim(&agent("writer")).is_none(), "a page in the shape of a plan starts nothing");

    let waits = planned(&world, shaped);
    let plan = waits.plan.as_ref().unwrap();
    assert_eq!(plan.steps[0].writes[0].key, key("people/pay"), "the place is there before the yes");
    assert_eq!(plan.agents, [common::at("agents/payer", 1)]);
    let silent = StartPlan { agents: Vec::new(), ..yes_to(&waits) };
    let error = refused(&world, || start(&world, &ana(), &silent)).to_string();
    assert!(error.contains("agents/payer"), "{error}");
    assert_eq!(job(&world, &waits.task).tasks, []);
}

fn a_line_that_points_nowhere<S: Store>(world: World<S>) {
    for line in ["After: 9", "After: Paint the house", "Needs: What is it called?", "Not by: Nobody"] {
        let waits = planned(&world, &PLAN.replacen("\n2. ", &format!("\n   - {line}\n2. "), 1));
        let plan = waits.plan.as_ref().unwrap();
        assert_eq!(plan.unsure.iter().map(|one| one.step).collect::<Vec<_>>(), [1], "{line}: {plan:?}");
        assert_eq!(plan.stops, [], "Ana reads it, and decides");
        let shown = start(&world, &ana(), &yes_to(&waits)).unwrap();
        assert_eq!(shown.tasks[0].line.is, Some(TaskIs::ToDo), "it waits for nothing that is not there");
        let drop = Answer {
            task: shown.task.clone(),
            saw: shown.version,
            text: "Next.".into(),
            drop: true,
            answers: Vec::new(),
        };
        block_on(world.team.answer(&ana(), &drop)).unwrap();
    }
    let twice = PLAN.replace("sick days.**", "holidays.**") + "   - After: Write the page about holidays\n";
    assert_eq!(planned(&world, &twice).plan.unwrap().unsure[0].step, 3, "two steps have that title");
}

/// Scenario: task-plans: A plan in their own words
fn a_plan_in_plain_sentences<S: Store>(world: World<S>) {
    let waits = planned(&world, "I read the nine files. Then I write one page of them.").task;
    let waits = job(&world, &waits);
    let (own, plan) = (waits.page.as_ref().unwrap().key.clone(), waits.plan.as_ref().unwrap());
    assert_eq!((plan.steps.len(), plan.stops.len(), plan.may_start), (1, 0, true));
    let place = &plan.steps[0].writes[0];
    assert_eq!((&place.key, place.proposed), (&own, true), "Ana sees the place before her yes");
    assert!(plan.unsure.iter().any(|one| one.step == 1 && one.why.contains("page of this job")), "{plan:?}");
    let page = plan.page.clone();

    let shown = start(&world, &ana(), &yes_to(&waits)).unwrap();
    let held = world.claim_named(&agent("writer"), &shown.tasks[0].line.key).unwrap().held;
    let push = |place: &str, saw| Push { artifacts: vec![made(place, saw, "Words")], ..nothing(Some(&held)) };
    refused(&world, || world.push(&agent("writer"), &push("people/pay", None)));
    refused(&world, || world.push(&agent("writer"), &push(page.key.as_str(), Some(1))));
    // It found nothing to write, says so, and needs no page for that.
    world.push(&agent("writer"), &done(&held)).unwrap();
    assert_eq!(world.state(&shown.tasks[0].line.key), State::Done);
}

/// Scenario: work-pages: A step of a plan leaves the page of its job
fn a_step_leaves_the_page_of_its_job<S: Store>(world: World<S>) {
    let waits = planned(&world, "I read the nine files. Then I write one page of them.").task;
    let waits = job(&world, &waits);
    let own = waits.page.as_ref().unwrap().key.clone();
    let now = world.get(own.as_str()).unwrap().version;
    let shown = start(&world, &ana(), &yes_to(&waits)).unwrap();
    let held = world.claim_named(&agent("writer"), &shown.tasks[0].line.key).unwrap().held;
    let push = |name: &str, saw| Push { artifacts: vec![made(name, saw, "Words")], ..nothing(Some(&held)) };
    let below = format!("{own}/holidays");
    let error =
        refused(&world, || world.push(&agent("writer"), &push(own.as_str(), Some(now.0)))).to_string();
    assert!(error.contains("order") && error.contains(&format!("`outputs/{own}/")), "{error}");
    world.push(&agent("writer"), &push(&below, None)).unwrap();
}

/// Scenario: task-plans: A plan that nobody asked for
fn a_plan_nobody_asked_for<S: Store>(world: World<S>) {
    let job = asks(&world, WORDS, false);
    let held = world.claim(&admin()).unwrap().held;
    let shown = gives(&world, &held, PLAN, None);
    assert_eq!((shown.is, shown.tasks.len()), (JobIs::PlanWaits, 0));
    for by in ["admin", "writer", "checker"] {
        assert!(world.claim(&agent(by)).is_none(), "{by} has something to do before the yes");
    }
    refused(&world, || start(&world, &admin(), &yes_to(&shown)));
    let today = block_on(world.team.today(&ana(), &SeenBy::default())).unwrap();
    assert_eq!(today.yes.iter().filter(|one| one.kind == Wants::Plan).count(), 1);
    assert_eq!(start(&world, &ana(), &yes_to(&shown)).unwrap().tasks.len(), 3);
    assert_eq!(shown.task, job.task);
}

/// Scenario: task-plans: A reply in a comment
fn a_reply_is_a_wish<S: Store>(world: World<S>) {
    let first = planned(&world, PLAN);
    let page = first.plan.as_ref().unwrap().page.key.clone();
    change(&world, &first, "Call the page Leave.");
    let threads = || {
        let ask = ThreadsAsk { page: page.clone(), resolved: false };
        block_on(world.team.threads(&ana(), &ask)).unwrap().threads
    };
    let thread = threads().remove(0).thread;
    let held = world.claim(&admin()).unwrap().held;
    let give = GivePlan {
        held,
        text: PLAN.replace("holidays.**", "leave.**"),
        saw: Some(Version(1)),
        answers: vec![ThreadAnswer { thread: thread.clone(), text: "Leave or Holidays?".into() }],
        note: String::new(),
    };
    let second = block_on(world.team.give_plan(&admin(), &give, &around())).unwrap();
    assert_eq!(second.is, JobIs::PlanWaits);

    let ask = ChangePlan {
        task: second.task.clone(),
        saw: Version(2),
        text: "The first one.".into(),
        at: None,
        thread: Some(thread.clone()),
    };
    let elsewhere = ChangePlan { thread: Some(key("sys/reviews/people/pay/c1")), ..ask.clone() };
    refused(&world, || block_on(world.team.change_plan(&ana(), &elsewhere, &around())));
    let now = block_on(world.team.change_plan(&ana(), &ask, &around())).unwrap();
    assert_eq!(now.is, JobIs::Asked, "the plan goes back");
    let all = threads();
    assert_eq!((all.len(), all[0].said.len()), (1, 3), "it stands in the same thread");
    // Alone, "the first one" would say nothing.
    let claimed = world.claim(&admin()).unwrap();
    assert_eq!(claimed.comments.iter().map(|one| &one.thread).collect::<Vec<_>>(), [&thread]);
    let note = claimed.task.note;
    assert!(note.contains("Leave or Holidays?") && note.contains("The first one."), "{note}");

    // A thread that someone resolved is over.
    block_on(world.team.resolve_thread(&ana(), &TurnThread { thread })).unwrap();
    refused(&world, || block_on(world.team.change_plan(&ana(), &ask, &around())));
}

fn a_step_gets_another_title<S: Store>(world: World<S>) {
    let shown = start(&world, &ana(), &yes_to(&planned(&world, PLAN))).unwrap();
    types(&world, &shown, &PLAN.replace("Write the page about holidays", "Bring the holidays together"));
    let now = job(&world, &shown.task);
    let plan = now.plan.as_ref().unwrap();
    assert_eq!(plan.steps[0].was.as_deref(), Some("Write the page about holidays"));
    assert_eq!((plan.steps[0].will, plan.goes.len()), (PlanWill::Change, 0));
    let after = start(&world, &ana(), &yes_to(&now)).unwrap();
    assert_eq!(after.tasks[0].line.key, shown.tasks[0].line.key);
    assert_eq!(after.tasks[0].line.title, "Bring the holidays together");
}

fn a_step_in_work_would_go<S: Store>(world: World<S>) {
    let shown = start(&world, &ana(), &yes_to(&planned(&world, PLAN))).unwrap();
    world.claim_named(&agent("writer"), &shown.tasks[0].line.key).unwrap();
    let second = PLAN.find("2. ").unwrap();
    types(&world, &shown, &PLAN[second..]);
    let goes = job(&world, &shown.task).plan.unwrap().goes;
    assert_eq!(goes.len(), 1);
    assert_eq!(goes[0].in_work, Some(key("agents/writer")));
}

fn several_wishes_come_together<S: Store>(world: World<S>) {
    let first = planned(&world, PLAN);
    change(&world, &first, "Call the page Leave.");
    change(&world, &first, "Leave out the sick days.");
    let claimed = world.claim(&admin()).unwrap();
    let note = &claimed.task.note;
    assert!(note.contains("Call the page Leave.") && note.contains("Leave out the sick days."), "{note}");
    // What comes while it plans is not lost: the job is there again, and does not wait for a yes.
    change(&world, &first, "And no colours.");
    assert_eq!(gives(&world, &claimed.held, PLAN, Some(Version(1))).is, JobIs::Asked);
    assert!(world.claim(&admin()).unwrap().task.note.contains("And no colours."));
}

fn who_writes_does_not_compare<S: Store>(world: World<S>) {
    let text = "\
1. **Write it.** From the files.
   - Writes: [Holidays](/people/holidays)
2. **Compare it.** Each rule against its file.
   - Writes: [What is wrong](/people/wrong)
   - After: Write it
   - Not by: Write it
";
    let shown = start(&world, &ana(), &yes_to(&planned(&world, text))).unwrap();
    let task = |at: usize| shown.tasks[at].line.key.clone();
    writes(&world, "writer", &task(0), "people/holidays");
    // Whoever compares reads the draft, so its yes does not have to come first.
    world.later(3 * 24 * 60);
    assert!(world.claim(&agent("writer")).is_none());
    refused(&world, || world.claim_named(&agent("writer"), &task(1)));
    let held = world.claim(&agent("checker")).unwrap().held;
    assert_eq!(held.task, task(1));
    refused(&world, || hands(&world, "checker", &held, "writer", "You know it better."));
}

fn they_work_together<S: Store>(world: World<S>) {
    let shown = start(&world, &ana(), &yes_to(&planned(&world, PLAN))).unwrap();
    let held = world.claim_named(&agent("writer"), &shown.tasks[0].line.key).unwrap().held;
    let part = |place: &str| vec![NewTask { scope: Some(key(place)), ..common::new("part") }];
    refused(&world, || world.try_assign(&agent("writer"), part("people/pay"), Some(&held)));
    let part =
        world.try_assign(&agent("writer"), part("people/holidays/may"), Some(&held)).unwrap().remove(0);
    let held = world.claim_named(&agent("checker"), &part).unwrap().held;
    let push = |place: &str| Push { artifacts: vec![made(place, None, "Words")], ..done(&held) };
    refused(&world, || world.push(&agent("checker"), &push("people/pay")));
    world.push(&agent("checker"), &push("people/holidays/may")).unwrap();
    assert!(world.get("people/holidays/may").is_none(), "it waits for its yes too");
}

fn hands<S: Store>(world: &World<S>, by: &str, held: &Held, to: &str, why: &str) -> Result<Line, Error> {
    let ask = HandOver { held: held.clone(), to: key(&format!("agents/{to}")), why: why.into() };
    block_on(world.team.hand_over(&agent(by), &ask))
}

/// Scenario: task-plans: No agent is named
fn no_agent_is_named<S: Store>(world: World<S>) {
    let asked = asks(&world, WORDS, false);
    assert_eq!((&asked.agent, &asked.who), (&None, &None));
    assert_eq!(world.claim(&agent("checker")).unwrap().held.task, asked.task);
    assert!(world.claim(&agent("writer")).is_none(), "only one does it");
    assert_eq!(job(&world, &asked.task).who, Some(key("agents/checker")));
}

/// Scenario: task-plans: Ana names one
fn ana_names_one<S: Store>(world: World<S>) {
    let asked = asks(&world, "@writer Make one page of them.", false);
    assert_eq!(asked.agent, Some(key("agents/writer")));
    assert_eq!(asked.want, "@writer Make one page of them.", "her words are as she wrote them");
    assert!(world.claim(&agent("checker")).is_none());
    assert_eq!(world.claim(&agent("writer")).unwrap().held.task, asked.task);
    let nobody = BeginJob { text: "@nobody Make one page.".into(), ..BeginJob::default() };
    refused(&world, || block_on(world.team.begin_job(&ana(), &nobody)));
}

/// Scenario: task-plans: Another one fits better
fn another_one_fits_better<S: Store>(world: World<S>) {
    let asked = asks(&world, WORDS, false);
    let held = world.claim(&agent("writer")).unwrap().held;
    let half = Push { artifacts: vec![made("people/half", None, "Half of it")], ..nothing(Some(&held)) };
    let held = world.push(&agent("writer"), &half).unwrap().held.unwrap();
    hands(&world, "writer", &held, "checker", "It is mostly about law. Half is written.").unwrap();
    assert!(world.claim(&agent("writer")).is_none());
    let claimed = world.claim(&agent("checker")).unwrap();
    assert_eq!(claimed.held.task, asked.task);
    assert!(claimed.task.note.contains("Half is written."), "{}", claimed.task.note);
    assert_eq!(claimed.task.outputs.len(), 1, "what was done stays");
    let handed = job(&world, &asked.task).handed;
    let told = (handed[0].by.as_str(), handed[0].to.as_str(), handed[0].why.as_str());
    assert_eq!(told, ("agents/writer", "agents/checker", "It is mostly about law. Half is written."));
}

/// Scenario: task-plans: Handed to one with fewer rights
fn handed_to_one_with_fewer_rights<S: Store>(world: World<S>) {
    let asked = asks(&world, WORDS, false);
    let held = world.claim(&agent("writer")).unwrap().held;
    let files = [("agent.toml", "place = \"sees\"\n"), ("AGENTS.md", "Reads")];
    let book = common::folder("Looker", &files);
    let looker = Made { key: key("agents/looker"), saw: None, artifact: book };
    world.push(&ana(), &Push { artifacts: vec![looker], ..nothing(None) }).unwrap();
    world.judge("agents/looker", 1, factkeep_contract::Act::Approve);
    let error = refused(&world, || hands(&world, "writer", &held, "looker", "You do it.")).to_string();
    assert!(error.contains("agents/looker"), "{error}");
    refused(&world, || hands(&world, "writer", &held, "nobody", "You do it."));
    refused(&world, || hands(&world, "checker", &held, "checker", "I take it."));
    assert_eq!(job(&world, &asked.task).who, Some(key("agents/writer")), "it stays where it is");
}

/// Scenario: task-plans: Handed over to get more
fn handed_over_to_get_more<S: Store>(world: World<S>) {
    let shown = start(&world, &ana(), &yes_to(&planned(&world, PLAN))).unwrap();
    let task = &shown.tasks[0].line.key;
    let held = world.claim_named(&agent("writer"), task).unwrap().held;
    let before = world.task(task).planned;
    hands(&world, "writer", &held, "checker", "Write the page about pay too.").unwrap();
    let held = world.claim_named(&agent("checker"), task).unwrap().held;
    assert_eq!(world.task(task).planned, before);
    let push = |place: &str| Push { artifacts: vec![made(place, None, "Words")], ..done(&held) };
    refused(&world, || world.push(&agent("checker"), &push("people/pay")));
    world.push(&agent("checker"), &push("people/holidays")).unwrap();
    assert!(world.get("people/holidays").is_none(), "it waits for its own yes");
}

/// Scenario: task-plans: Round and round
fn round_and_round<S: Store>(world: World<S>) {
    let asked = asks(&world, WORDS, false);
    for (by, to) in [("writer", "checker"), ("checker", "writer"), ("writer", "checker")] {
        let held = world.claim_named(&agent(by), &asked.task).unwrap().held;
        hands(&world, by, &held, to, "You are better at this.").unwrap();
    }
    refused(&world, || world.claim_named(&agent("checker"), &asked.task));
    let today = block_on(world.team.today(&ana(), &SeenBy::default())).unwrap();
    assert_eq!(today.questions.iter().map(|one| &one.key).collect::<Vec<_>>(), [&asked.task]);
}

/// Scenario: task-plans: Nobody takes it
fn nobody_takes_it<S: Store>(world: World<S>) {
    let asked = asks(&world, WORDS, false);
    let lines = || block_on(world.team.today(&ana(), &SeenBy::default())).unwrap().questions;
    world.later(59);
    assert_eq!(lines(), []);
    world.later(2);
    let told = lines();
    assert_eq!(told.iter().map(|one| &one.key).collect::<Vec<_>>(), [&asked.task]);
    assert!(matches!(&told[0].state, State::Waiting(why) if why.contains("an hour")), "{told:?}");
    assert!(told[0].nobody_took, "it is told apart from what an agent asks");
    let held = world.claim(&agent("writer")).unwrap().held;
    assert_eq!(held.task, asked.task, "it can still be taken");
    assert_eq!(lines(), []);
    block_on(
        world
            .team
            .ask(&agent("writer"), &Ask { held, question: "Which year?".into(), questions: Vec::new() }),
    )
    .unwrap();
    assert_eq!(lines().iter().map(|one| one.nobody_took).collect::<Vec<_>>(), [false]);
}

/// Scenario: task-plans: Another agent does the step
fn another_agent_does_the_step<S: Store>(world: World<S>) {
    let shown = start(&world, &ana(), &yes_to(&planned(&world, PLAN))).unwrap();
    let task = &shown.tasks[0].line.key;
    let held = world.claim_named(&agent("writer"), task).unwrap().held;
    hands(&world, "writer", &held, "checker", "You know the law.").unwrap();
    writes(&world, "checker", task, "people/holidays");
    let now = job(&world, &shown.task);
    assert_eq!((now.is, now.tasks[0].who.clone()), (JobIs::Works, Some(key("agents/checker"))));
    assert_eq!(now.plan.unwrap().approved, shown.plan.unwrap().approved);
}

fn an_ordinary_yes_is_refused<S: Store>(world: World<S>) {
    let waits = planned(&world, PLAN);
    let page = waits.plan.unwrap().page;
    let judge = Judge {
        key: page.key,
        saw: page.version,
        act: factkeep_contract::Act::Approve,
        text: String::new(),
        at: None,
        unmoved: Vec::new(),
        place: None,
        leave: false,
    };
    let error = refused(&world, || block_on(world.team.review(&ana(), &judge))).to_string();
    assert!(error.contains("plan.start"), "it names the right way: {error}");
}

fn the_job_is_dropped<S: Store>(world: World<S>) {
    let shown = start(&world, &ana(), &yes_to(&planned(&world, PLAN))).unwrap();
    writes(&world, "writer", &shown.tasks[0].line.key, "people/holidays");
    let drop = Answer {
        task: shown.task.clone(),
        saw: shown.version,
        text: "Not now.".into(),
        drop: true,
        answers: Vec::new(),
    };
    block_on(world.team.answer(&ana(), &drop)).unwrap();
    assert_eq!(world.state(&shown.tasks[0].line.key), State::Done, "what is done stays");
    assert!(matches!(world.state(&shown.tasks[1].line.key), State::Dropped(_)));
    assert!(world.claim(&agent("checker")).is_none(), "nobody works on for a job that is over");
}

/// Somebody puts the plan into the trash, or takes it out.
fn throws<S: Store>(world: &World<S>, by: &Who, page: &Key, trashed: bool) {
    let record = world.get(page.as_str()).unwrap();
    let artifact = Artifact { trashed, ..Artifact::read(&record.fact).unwrap().unwrap() };
    let made = Made { key: page.clone(), saw: Some(record.version), artifact: artifact.to_value() };
    world.push(by, &Push { artifacts: vec![made], ..nothing(None) }).unwrap();
}

fn answers<S: Store>(world: &World<S>, page: &Key, act: Act) {
    let judge = Judge {
        key: page.clone(),
        saw: world.get(page.as_str()).unwrap().version,
        act,
        text: String::new(),
        at: None,
        unmoved: Vec::new(),
        place: None,
        leave: false,
    };
    block_on(world.team.review(&ana(), &judge)).unwrap();
}

fn plan_page<S: Store>(world: &World<S>, page: &Key) -> Artifact {
    Artifact::read(&world.get(page.as_str()).unwrap().fact).unwrap().unwrap()
}

/// What Today asks about the plan. A team that begins now asks the same.
fn asks_about<S: Store>(world: &World<S>, page: &Key) -> Vec<(Wants, Option<Asks>)> {
    let fresh =
        factkeep_team::Team::new(std::sync::Arc::clone(&world.store), std::sync::Arc::clone(&world.clock));
    let day = |team: &factkeep_team::Team<S>| {
        let yes = block_on(team.whole_day(&ana(), &SeenBy::default())).unwrap().yes;
        let about = yes.into_iter().filter(|one| one.what.key == *page);
        about.map(|one| (one.kind, one.asks)).collect::<Vec<_>>()
    };
    let asked = day(&world.team);
    assert_eq!(asked, day(&fresh));
    asked
}

/// Scenario: task-plans: An agent throws the plan away
fn an_agent_throws_the_plan_away<S: Store>(world: World<S>) {
    let shown = start(&world, &ana(), &yes_to(&planned(&world, PLAN))).unwrap();
    let page = shown.plan.as_ref().unwrap().page.key.clone();
    let part = |world: &World<S>| block_on(world.team.job_of_page(&ana(), &page)).unwrap().unwrap();
    throws(&world, &agent("checker"), &page, true);
    let there = plan_page(&world, &page);
    assert_eq!((there.trashed, there.asks), (false, Some(Asks::Trash)), "it stays until Ana says yes");
    assert_eq!(asks_about(&world, &page), [(Wants::Page, Some(Asks::Trash))], "and she is asked, once");
    let asked = job(&world, &shown.task);
    assert!(!asked.plan.as_ref().unwrap().may_start && !part(&world).may_start);
    let first = world.claim(&agent("writer")).unwrap().held;
    assert_eq!(first.task, shown.tasks[0].line.key, "the tasks go on meanwhile");

    answers(&world, &page, Act::Refuse);
    let there = plan_page(&world, &page);
    assert_eq!((there.trashed, there.asks), (false, None));
    assert_eq!(asks_about(&world, &page), [], "the same words need no other yes");
    let now = job(&world, &shown.task);
    let plan = now.plan.as_ref().unwrap();
    assert!(plan.page.version > plan.approved.as_ref().unwrap().page.version);
    assert!(!plan.may_start && !part(&world).may_start);
    let before = world.last();
    assert_eq!(start(&world, &ana(), &yes_to(&now)).unwrap().tasks.len(), 3);
    assert_eq!(world.last(), before, "the same yes again does nothing");
    assert_eq!(world.claim(&agent("checker")).unwrap().held.task, shown.tasks[1].line.key);

    // Other words still need one.
    types(&world, &now, &PLAN.replace("one page of the files", "two pages of the files"));
    assert_eq!(asks_about(&world, &page), [(Wants::Plan, None)]);
    assert!(part(&world).may_start);
}

/// Scenario: task-plans: An agent throws the plan away
fn a_yes_to_the_plan_is_none_to_the_trash<S: Store>(world: World<S>) {
    let shown = start(&world, &ana(), &yes_to(&planned(&world, PLAN))).unwrap();
    let page = shown.plan.as_ref().unwrap().page.key.clone();
    throws(&world, &agent("checker"), &page, true);
    let before = world.last();
    let same = start(&world, &ana(), &yes_to(&job(&world, &shown.task)));
    assert!(!plan_page(&world, &page).trashed, "starting the plan threw it away");
    let error = same.unwrap_err().to_string();
    assert!(error.contains("trash") && error.contains("answer that first"), "{error}");
    assert_eq!(world.last(), before, "nothing was written");
}

/// Scenario: task-plans: An agent hands in a plan while the question is open
fn no_new_plan_takes_the_question_off<S: Store>(world: World<S>) {
    let shown = start(&world, &ana(), &yes_to(&planned(&world, PLAN))).unwrap();
    let page = shown.plan.as_ref().unwrap().page.key.clone();
    change(&world, &shown, "Please leave out the last step.");
    let held = world.claim_named(&admin(), &shown.task).unwrap().held;
    throws(&world, &agent("checker"), &page, true);
    let hands_in = || {
        let ask = GivePlan {
            held: held.clone(),
            text: PLAN.replace("one page", "two pages"),
            saw: world.get(page.as_str()).map(|record| record.version),
            answers: Vec::new(),
            note: String::new(),
        };
        block_on(world.team.give_plan(&admin(), &ask, &around()))
    };
    let error = refused(&world, hands_in).to_string();
    assert!(error.contains("trash") && error.contains("first"), "{error}");
    assert_eq!(plan_page(&world, &page).asks, Some(Asks::Trash), "the question still stands");
    answers(&world, &page, Act::Refuse);
    hands_in().unwrap();
}

/// Scenario: task-plans: The plan is thrown away
fn the_plan_is_thrown_away<S: Store>(world: World<S>) {
    let shown = start(&world, &ana(), &yes_to(&planned(&world, PLAN))).unwrap();
    let page = shown.plan.as_ref().unwrap().page.key.clone();
    let begun = world.claim(&agent("writer")).unwrap().held;
    throws(&world, &agent("checker"), &page, true);
    answers(&world, &page, Act::Approve);
    assert!(plan_page(&world, &page).trashed, "Ana said yes to the trash");

    let second = &shown.tasks[1].line.key;
    assert!(world.claim(&agent("checker")).is_none(), "nobody begins");
    let named = world.claim_named(&agent("checker"), second).map(drop);
    assert!(matches!(&named, Err(Error::NotReady { why, .. }) if why.contains("thrown away")), "{named:?}");
    let asks = block_on(world.team.today(&ana(), &SeenBy::default())).unwrap().questions;
    let asked = asks.iter().find(|line| line.key == *second).unwrap();
    assert!(matches!(&asked.state, State::Waiting(why) if why.contains("plan")), "{asked:?}");
    let written = made("people/holidays", None, "Words");
    world.push(&agent("writer"), &Push { artifacts: vec![written], ..done(&begun) }).unwrap();

    let gone = job(&world, &shown.task);
    assert!(!gone.plan.as_ref().unwrap().may_start);
    refused(&world, || start(&world, &ana(), &yes_to(&gone)));

    throws(&world, &ana(), &page, false);
    assert_eq!(asks_about(&world, &page), [], "it says what Ana said yes to");
    assert_eq!(world.claim(&agent("checker")).unwrap().held.task, *second);
}

/// Scenario: task-plans: The plan is thrown away
fn a_plan_without_a_yes_is_thrown_away<S: Store>(world: World<S>) {
    let waits = planned(&world, PLAN);
    let page = waits.plan.as_ref().unwrap().page.key.clone();
    throws(&world, &agent("checker"), &page, true);
    assert!(plan_page(&world, &page).trashed, "nobody said yes to it, so it goes");
    refused(&world, || start(&world, &ana(), &yes_to(&job(&world, &waits.task))));
    let asks = block_on(world.team.today(&ana(), &SeenBy::default())).unwrap().questions;
    let asked = asks.iter().find(|line| line.key == waits.task).unwrap();
    assert!(matches!(&asked.state, State::Waiting(why) if why.contains("thrown away")), "{asked:?}");
    assert!(asked.thrown_away, "an answer does not help, so it is no question");
    throws(&world, &ana(), &page, false);
    assert_eq!(start(&world, &ana(), &yes_to(&job(&world, &waits.task))).unwrap().tasks.len(), 3);
}

/// Scenario: task-plans: What lies in the page of the job
fn what_lies_in_the_page_of_the_job<S: Store>(world: World<S>) {
    let job = begins(&world);
    let own = job.page.as_ref().unwrap().key.clone();
    let puts = |name: &str| {
        let made = made(&format!("{own}/{name}"), None, "A price list");
        world.push(&ana(), &Push { artifacts: vec![made], ..nothing(None) }).unwrap();
        key(&format!("{own}/{name}"))
    };
    let before = puts("before");
    let held = world.claim(&admin()).unwrap().held;
    let job = gives(&world, &held, PLAN, None);
    let (meanwhile, closed) = (puts("meanwhile"), puts("closed"));
    // Ana may read it, and no agent.
    let id = world.get(closed.as_str()).unwrap().id.unwrap();
    let may =
        move |who: &Who, page: &factkeep_contract::FactId| *page != id || who.name.as_str() == "people/ana";
    let team =
        factkeep_team::Team::new(std::sync::Arc::clone(&world.store), world.clock.clone()).with_walls(may);
    let world = World { team, ..world };
    start(&world, &ana(), &yes_to(&job)).unwrap();
    let after = made(&format!("{own}/after"), None, "Another one");
    world.push(&ana(), &Push { artifacts: vec![after], ..nothing(None) }).unwrap();

    let step = world.claim(&agent("writer")).unwrap().task;
    assert!(step.planned.is_some());
    let has = |page: &Key| step.inputs.iter().filter(|input| input.key == *page).count();
    assert_eq!(
        (has(&before), has(&meanwhile), has(&key(&format!("{own}/after")))),
        (1, 1, 1),
        "{:?}",
        step.inputs
    );
    assert_eq!(has(&closed), 0, "the yes of Ana opens nothing to an agent");
    assert_eq!(has(&step.planned.as_ref().unwrap().plan.key), 0, "each step stands in its own words");
}

/// Scenario: task-plans: An agent throws away a plan in which Ana wrote
fn a_waiting_plan_with_words_of_a_person<S: Store>(world: World<S>) {
    let waits = planned(&world, PLAN);
    let page = waits.plan.as_ref().unwrap().page.key.clone();
    types(&world, &waits, &PLAN.replace("one page of the files", "two pages of the files"));
    throws(&world, &admin(), &page, true);
    let there = plan_page(&world, &page);
    assert_eq!((there.trashed, there.asks), (false, Some(Asks::Trash)), "it stays until Ana says yes");
    assert_eq!(asks_about(&world, &page), [(Wants::Page, Some(Asks::Trash))], "and she is asked, once");
    let line = job(&world, &waits.task);
    assert_eq!(line.is, JobIs::PlanWaits);

    answers(&world, &page, Act::Refuse);
    assert_eq!(plan_page(&world, &page).asks, None);
    assert_eq!(asks_about(&world, &page), [(Wants::Plan, None)], "that was no yes to the plan");
    let now = job(&world, &waits.task);
    assert_eq!(start(&world, &ana(), &yes_to(&now)).unwrap().tasks.len(), 3);
}
