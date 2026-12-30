//! Bundles of tools: who may ask what, and who may answer.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::io::Cursor;
use std::sync::Arc;

use common::{World, agent, ana, at, block_on, key, made, new, nothing, who};
use factkeep_contract::{Act, Fact, Key, Kind, Ran, Recipe, Stands, State, Status, Store, Version};
use factkeep_team::files::Files;
use factkeep_team::shapes::{
    BoardAsk, ClaimAsk, Claimed, GiveUp, Made, NewTask, PluginLine, Push, Queried, Query, Role, SetMember,
    Stage, StoppedBy, TriggerAsk, TriggerLine, Triggered, Who,
};
use factkeep_team::{Error, Team};
use serde_json::json;

over_both! {
    a_bundle_is_checked_when_it_comes
    only_an_approved_version_answers
    one_answer_from_two_runners
    an_answer_says_what_was_asked_and_when
    only_a_runner_takes_a_question
    a_tool_writes_only_below_its_bundle
    a_bundle_that_was_refused_answers_no_more
    questions_that_ask_each_other_end
    a_reader_asks_nothing
    an_agent_comes_after_its_scripts
    a_runner_on_trial_answers_at_its_place
    one_failure_ends_the_question
    a_person_who_drops_a_part_ends_the_question
    the_agent_that_is_named_takes_its_question
    an_answer_has_its_place
    a_tool_that_two_need_runs_once
    a_change_asks_once
    a_page_that_is_still_written_asks_nothing
    what_happened_meanwhile_asks_for_the_newest
    an_approval_asks
    a_trigger_is_not_started_by_its_own_work
    bundles_that_start_each_other_end
    too_many_changes_ask_only_so_often
    a_trigger_that_fails_stops_until_it_is_approved_again
    only_an_approved_and_allowed_version_has_triggers
    an_event_from_outside_asks_once
    nobody_else_writes_how_far_a_trigger_is
    a_write_without_a_claim_follows_from_the_last_work
    nobody_takes_the_place_of_an_event
    what_lies_below_plugins_is_no_event
    a_new_approval_gives_no_second_day
    a_tool_gets_only_so_many_facts
    the_page_names_the_runner_and_what_was_refused
    behind_a_server_the_page_is_named
    a_question_outlives_the_move_of_its_bundle
    a_bundle_whose_yes_was_taken_back_is_quiet
}

const SALES: &str = r#"
name = "sales"
version = "0.1.0"
protocol = 1

[tools.lines]
about = "The sales of a month"
run = ["python3", "lines.py"]
reads = ["shop/orders"]
"#;

/// An agent that puts the answers of two scripts together.
const REPORT: &str = r#"
[tools.stock]
about = "What is left"
run = ["python3", "lines.py"]

[tools.report]
about = "What sold best, and what to order"
agent = "agents/analyst"
instructions = "report.md"
reads = ["shop/orders"]
first = ["lines", "stock"]
"#;
const ORDERS: &str = "Write one page. Name each number with its month.";

/// A world whose team has files.
struct Shop<S> {
    world: World<S>,
    files: Files,
    _folder: tempfile::TempDir,
}

fn shop<S: Store>(world: World<S>) -> Shop<S> {
    let folder = tempfile::tempdir().unwrap();
    let files = Files::open(folder.path()).unwrap();
    let (seen, read) = (files.clone(), files.clone());
    let team = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock))
        .with_files(move |_, value| seen.check(value))
        .with_reader(move |sha256| read.small(sha256));
    let world = World { team, ..world };
    for (month, sold) in [("may", 410), ("june", 380)] {
        world.put(&format!("shop/orders/{month}"), Fact::new(sold, Kind::Observed, Status::Supported));
    }
    Shop { world, files, _folder: folder }
}

impl<S: Store> Shop<S> {
    fn bundle(&self, at: &str, saw: Option<u64>, files: &[(&str, &str)]) -> Made {
        let files: serde_json::Map<String, serde_json::Value> = files
            .iter()
            .map(|(path, text)| {
                let kept = self.files.put(&mut Cursor::new(text), None, 1 << 20).unwrap();
                ((*path).to_owned(), json!({"sha256": kept.sha256, "size": kept.size}))
            })
            .collect();
        let artifact = json!({"_artifact": {"title": "Sales", "body": {"folder": files}}});
        Made { key: key(at), saw: saw.map(Version), artifact }
    }

    fn hand_in(&self, saw: Option<u64>, toml: &str) -> Result<(), String> {
        let made = self.bundle("shop/plugins/sales", saw, &[("plugin.toml", toml), ("lines.py", "print()")]);
        let push = Push { artifacts: vec![made], ..nothing(None) };
        self.world.push(&agent("writer"), &push).map(|_| ()).map_err(|error| error.to_string())
    }

    fn approved(self) -> Self {
        self.hand_in(None, SALES).unwrap();
        self.world.judge("shop/plugins/sales", 1, Act::Approve);
        self
    }

    /// The same with an agent that comes after two scripts.
    fn with_an_agent(self) -> Self {
        let toml = format!("{SALES}{REPORT}");
        let files = [("plugin.toml", &*toml), ("lines.py", "print()"), ("report.md", ORDERS)];
        let made = self.bundle("shop/plugins/sales", None, &files);
        self.world.push(&agent("writer"), &Push { artifacts: vec![made], ..nothing(None) }).unwrap();
        self.world.judge("shop/plugins/sales", 1, Act::Approve);
        self
    }

    fn ask(&self, who: &Who) -> Result<Queried, Error> {
        self.ask_for(who, "lines")
    }

    fn ask_for(&self, who: &Who, tool: &str) -> Result<Queried, Error> {
        let ask = Query {
            tool: key(&format!("shop/plugins/sales/{tool}")),
            question: "What sold best?".into(),
            event: None,
        };
        block_on(self.world.team.query(who, &ask))
    }

    /// Answers one part as a runner does.
    fn answers(&self, task: &Key, text: &str) {
        let claimed = self.take(&agent("runner"), task).unwrap();
        self.world.push(&agent("runner"), &answer(&claimed, text)).unwrap();
    }

    fn fails(&self, task: &Key, why: &str) {
        let held = self.take(&agent("runner"), task).unwrap().held;
        let give_up = GiveUp { held, note: why.into(), drop: true };
        block_on(self.world.team.give_up(&agent("runner"), &give_up)).unwrap();
    }

    /// The trigger of the only bundle, as people see it.
    fn trigger(&self) -> TriggerLine {
        let mut page = block_on(self.world.team.plugins(&ana())).unwrap().plugins.remove(0);
        page.triggers.remove("price-moved").unwrap()
    }

    fn take(&self, who: &Who, task: &Key) -> Result<Claimed, Error> {
        let ask = ClaimAsk { task: Some(task.clone()), minutes: Some(2), runner: true };
        block_on(self.world.team.claim(who, &ask)).map(Option::unwrap)
    }

    fn look(&self, task: &Key) -> Queried {
        block_on(self.world.team.queried(&ana(), task)).unwrap()
    }
}

fn answer(claimed: &Claimed, text: &str) -> Push {
    let place = claimed.task.question.as_ref().unwrap().answer(&claimed.held.task);
    Push {
        artifacts: vec![made(place.as_str(), None, text)],
        facts: vec![json!({"key": format!("{place}/best"), "set":
            {"value": 410, "kind": "derived", "rests_on": ["shop/orders/may@1"]}})],
        ..common::done(&claimed.held)
    }
}

/// The answer of a script is the result of a query: of the facts that it got, or of a source outside at a moment.
fn an_answer_says_what_was_asked_and_when<S: Store>(world: World<S>) {
    let shop = shop(world).approved();
    let made = |place: &str| shop.world.get(place).unwrap().made;
    let words = "What sold best?".to_owned();
    let asked = shop.ask(&ana()).unwrap().task;
    let claimed = shop.take(&agent("runner"), &asked).unwrap();
    let saw = shop.world.get(asked.as_str()).unwrap().commit;
    // This came after the script got its facts.
    shop.world.put("shop/orders/july", Fact::new(500, Kind::Observed, Status::Supported));
    // A longer claim gives it no newer ones.
    let claimed = block_on(shop.world.team.renew(&agent("runner"), &claimed.held, Some(9))).unwrap();
    shop.world.push(&agent("runner"), &answer(&claimed, "May")).unwrap();
    let place = claimed.task.question.as_ref().unwrap().answer(&asked);
    let recipe = Recipe::Query { words: words.clone(), ran: Ran::Commit(saw) };
    assert_eq!(made(place.as_str()), Some(recipe.clone()));
    assert_eq!(made(&format!("{place}/best")), Some(recipe));

    // The first claim ends without an answer. The second one gets what is there by then.
    let asked = shop.ask(&ana()).unwrap().task;
    shop.take(&agent("runner"), &asked).unwrap();
    shop.world.put("shop/orders/august", Fact::new(300, Kind::Observed, Status::Supported));
    shop.world.later(5);
    let claimed = shop.take(&agent("runner"), &asked).unwrap();
    let saw = shop.world.get(asked.as_str()).unwrap().commit;
    shop.world.push(&agent("runner"), &answer(&claimed, "August")).unwrap();
    let place = claimed.task.question.as_ref().unwrap().answer(&asked);
    assert_eq!(made(place.as_str()), Some(Recipe::Query { words: words.clone(), ran: Ran::Commit(saw) }));

    // One that needs a setting reads something outside.
    let outside = SALES.replace("reads = [\"shop/orders\"]", "env = [\"SHOP_DB\"]");
    shop.hand_in(Some(1), &outside).unwrap();
    shop.world.judge("shop/plugins/sales", 2, Act::Approve);
    let ask = |question: &str| {
        let ask = Query { tool: key("shop/plugins/sales/lines"), question: question.into(), event: None };
        let asked = block_on(shop.world.team.query(&ana(), &ask)).unwrap().task;
        let claimed = shop.take(&agent("runner"), &asked).unwrap();
        let answer = Push { facts: Vec::new(), ..answer(&claimed, "June") };
        shop.world.later(1);
        shop.world.push(&agent("runner"), &answer).unwrap();
        let place = claimed.task.question.as_ref().unwrap().answer(&asked);
        made(place.as_str())
    };
    let now = (shop.world.clock)();
    assert_eq!(ask(&words), Some(Recipe::Query { words, ran: Ran::Time(now) }));
    // Someone takes back the yes while it runs.
    let asked = shop.ask(&ana()).unwrap().task;
    let claimed = shop.take(&agent("runner"), &asked).unwrap();
    shop.world.judge("shop/plugins/sales", 2, Act::Refuse);
    shop.world.push(&agent("runner"), &Push { facts: Vec::new(), ..answer(&claimed, "July") }).unwrap();
    let place = claimed.task.question.as_ref().unwrap().answer(&asked);
    assert!(matches!(made(place.as_str()), Some(Recipe::Query { ran: Ran::Time(_), .. })));
    shop.world.judge("shop/plugins/sales", 2, Act::Approve);
    // The answer comes all the same if the question cannot stand in a recipe, which nobody wrote.
    assert_eq!(ask(&"tea ".repeat(1_001)), None);
    let login = ["postgres://ana:", "Tr0ub4dor-7311", "@db.shop.test/sales"].concat();
    assert_eq!(ask(&format!("Read {login}")), None);
}

/// Scenario: plugin-bundles: Someone proposes a bundle
fn a_bundle_is_checked_when_it_comes<S: Store>(world: World<S>) {
    let shop = shop(world);
    shop.hand_in(None, SALES).unwrap();
    let waits = block_on(shop.world.team.inbox(&ana())).unwrap().person.unwrap().artifacts;
    assert_eq!(waits, [at("shop/plugins/sales", 1)]);

    let tools = |first: &str, second: &str| {
        format!(
            "name = \"sales\"\nversion = \"1\"\nprotocol = 1\n[tools.lines]\nabout = \"a\"\nrun = [\"a\"]\n{first}\n\
             [tools.stock]\nabout = \"b\"\nrun = [\"b\"]\n{second}\n"
        )
    };
    let last = shop.world.last();
    for (toml, named) in [
        (tools("first = [\"stock\"]", "first = [\"lines\"]"), vec!["`lines`", "`stock`", "circle"]),
        (tools("", "agent = \"agents/a\""), vec!["`tools.stock`", "`agent`"]),
        (
            tools("", "[tools.report]\nabout = \"c\"\nagent = \"agents/a\"\ninstructions = \"gone.md\""),
            vec!["`tools.report", "`gone.md`"],
        ),
        (tools("", "[triggers.a]\non = \"rain\""), vec!["rain", "changed"]),
        (
            tools("", "[triggers.a]\non = \"time\"\nask = \"lines\"\nquestion = \"?\""),
            vec!["`triggers.a`", "`at`"],
        ),
        (tools("shell = true", ""), vec!["plugin.toml", "`shell`"]),
        (tools("reads = [\"office\"]", ""), vec!["`office`", "`shop`"]),
        ("name = ".into(), vec!["plugin.toml"]),
    ] {
        let refused = shop.hand_in(Some(1), &toml).unwrap_err();
        for word in named {
            assert!(refused.contains(word), "{word}: {refused}");
        }
        assert!(!refused.contains("send the file first"), "{refused}");
    }
    let bare = shop.bundle("shop/plugins/other", None, &[("lines.py", "print()")]);
    let push = Push { artifacts: vec![bare], ..nothing(None) };
    let refused = shop.world.push(&agent("writer"), &push).unwrap_err().to_string();
    assert!(refused.contains("`plugin.toml`"), "{refused}");
    // A plain write is no way around.
    let bad = shop.bundle("shop/plugins/other", None, &[("plugin.toml", "name = 1")]);
    let write =
        factkeep_contract::Write::new(bad.key, Fact::new(bad.artifact, Kind::Derived, Status::Proposed));
    let refused = block_on(shop.world.team.write(&agent("writer"), vec![write], vec![])).unwrap_err();
    assert!(refused.to_string().contains("plugin.toml"), "{refused}");
    assert_eq!(shop.world.last(), last, "something was written");
    // Elsewhere a folder is only a folder.
    let folder = shop.bundle("shop/notes", None, &[("plugin.toml", "name = 1")]);
    shop.world.push(&agent("writer"), &Push { artifacts: vec![folder], ..nothing(None) }).unwrap();
}

/// Scenario: plugin-bundles: A newer version waits
fn only_an_approved_version_answers<S: Store>(world: World<S>) {
    let shop = shop(world);
    shop.hand_in(None, SALES).unwrap();
    let tools = || block_on(shop.world.team.tools(&agent("planner"))).unwrap().tools;
    assert!(tools().is_empty());
    let refused = shop.ask(&agent("planner")).unwrap_err().to_string();
    assert!(refused.contains("approve") && refused.contains("--saw 1"), "{refused}");

    shop.world.judge("shop/plugins/sales", 1, Act::Approve);
    shop.hand_in(Some(1), &SALES.replace("0.1.0", "0.2.0")).unwrap();
    let asked = shop.ask(&agent("planner")).unwrap();
    assert_eq!((asked.stage, asked.bundle), (Stage::Ready, at("shop/plugins/sales", 1)));
    let [line] = tools().try_into().unwrap();
    assert_eq!((line.tool, line.bundle), (key("shop/plugins/sales/lines"), at("shop/plugins/sales", 1)));
    assert_eq!(line.about, "The sales of a month");
    // The question keeps its version when a newer one is approved.
    shop.world.judge("shop/plugins/sales", 2, Act::Approve);
    assert_eq!(shop.look(&asked.task).bundle, at("shop/plugins/sales", 1));
    assert_eq!(shop.ask(&agent("planner")).unwrap().bundle, at("shop/plugins/sales", 2));

    let ask = Query { tool: key("shop/plugins/sales/stock"), question: "What is left?".into(), event: None };
    let refused = block_on(shop.world.team.query(&agent("planner"), &ask)).unwrap_err().to_string();
    assert!(refused.contains("`stock`") && refused.contains("lines"), "{refused}");
}

/// Scenario: plugin-bundles: A runner dies
fn one_answer_from_two_runners<S: Store>(world: World<S>) {
    let shop = shop(world).approved();
    let task = shop.ask(&agent("planner")).unwrap().task;
    let (one, two) = (who("agents/runner", Role::Work, "run-1"), who("agents/runner", Role::Work, "run-2"));
    let first = shop.take(&one, &task).unwrap();
    let given: Vec<_> = first.task.inputs.iter().map(|input| (input.key.as_str(), input.version)).collect();
    assert_eq!(given, [("shop/orders/june", Some(Version(1))), ("shop/orders/may", Some(Version(1)))]);
    assert!(matches!(shop.take(&two, &task), Err(Error::Taken { .. })));
    // The first one is killed, and its claim ends.
    shop.world.later(3);
    let second = shop.take(&two, &task).unwrap();
    shop.world.push(&two, &answer(&second, "May")).unwrap();
    let late = shop.world.push(&one, &answer(&first, "June")).unwrap_err();
    assert!(matches!(late, Error::Lost { .. }), "{late}");

    let asked = shop.look(&task);
    let answered = asked.answer.unwrap();
    assert_eq!((asked.stage, answered.report.as_str(), answered.version), (Stage::Done, "May", Version(1)));
    assert_eq!(answered.rests_on, [at("shop/orders/june", 1), at("shop/orders/may", 1)]);
    assert_eq!(answered.facts.len(), 1);
    assert_eq!(shop.world.get(answered.key.as_str()).unwrap().fact.status, Status::Proposed);
}

fn only_a_runner_takes_a_question<S: Store>(world: World<S>) {
    let shop = shop(world).approved();
    let task = shop.ask(&agent("planner")).unwrap().task;
    let writer = agent("writer");
    assert!(shop.world.claim(&writer).is_none());
    assert_eq!(block_on(shop.world.team.inbox(&writer)).unwrap().ready_total, 0);
    let refused = shop.world.claim_named(&writer, &task).unwrap_err().to_string();
    assert!(refused.contains("runner"), "{refused}");
    // A runner takes no other task.
    let plain = shop.world.assign(vec![new("report")]).remove(0);
    assert!(shop.take(&agent("runner"), &plain).is_err());
    let ask = BoardAsk { questions: true, ..BoardAsk::default() };
    let board = block_on(shop.world.team.board(&writer, &ask)).unwrap();
    assert_eq!((board.total, &board.lines[0].line.key), (1, &task));
}

fn a_tool_writes_only_below_its_bundle<S: Store>(world: World<S>) {
    let shop = shop(world).approved();
    let task = shop.ask(&agent("planner")).unwrap().task;
    let runner = agent("runner");
    let claimed = shop.take(&runner, &task).unwrap();
    for other in ["shop/orders/may", "shop/plugins/sales", "shop/plugins/other/answers/a"] {
        let push = Push { artifacts: vec![made(other, None, "mine")], ..nothing(Some(&claimed.held)) };
        assert!(shop.world.push(&runner, &push).is_err(), "{other}");
    }
    shop.world.push(&runner, &answer(&claimed, "May")).unwrap();
}

fn a_bundle_that_was_refused_answers_no_more<S: Store>(world: World<S>) {
    let shop = shop(world).approved();
    let task = shop.ask(&agent("planner")).unwrap().task;
    shop.world.judge("shop/plugins/sales", 1, Act::Refuse);
    assert!(shop.ask(&agent("planner")).is_err());
    assert!(block_on(shop.world.team.tools(&ana())).unwrap().tools.is_empty());
    let refused = shop.take(&agent("runner"), &task).unwrap_err().to_string();
    assert!(refused.contains("approved"), "{refused}");
    assert_eq!(shop.world.state(&task), State::Open);
}

fn questions_that_ask_each_other_end<S: Store>(world: World<S>) {
    let shop = shop(world).approved();
    let mut asker = agent("a0");
    for depth in 0.. {
        let asked = shop.ask(&asker);
        if depth > 10 {
            assert!(asked.unwrap_err().to_string().contains("deep"));
            break;
        }
        let task = asked.unwrap().task;
        assert_eq!(shop.world.task(&task).depth, depth);
        // Whoever answers asks the next question.
        asker = agent(&format!("a{}", depth + 1));
        shop.take(&asker, &task).unwrap();
    }
}

fn a_reader_asks_nothing<S: Store>(world: World<S>) {
    let shop = shop(world).approved();
    let reader = who("people/guest", Role::Read, "one");
    assert_eq!(block_on(shop.world.team.tools(&reader)).unwrap().tools.len(), 1);
    assert!(matches!(shop.ask(&reader), Err(Error::Forbidden { .. })));
    let empty = Query { tool: key("shop/plugins/sales/lines"), question: " ".into(), event: None };
    assert!(block_on(shop.world.team.query(&agent("planner"), &empty)).is_err());
}

/// Scenario: plugin-bundles: An agent puts it together
fn an_agent_comes_after_its_scripts<S: Store>(world: World<S>) {
    let shop = shop(world).with_an_agent();
    let asked = shop.ask_for(&ana(), "report").unwrap();
    assert_eq!(
        (asked.stage, asked.agent, asked.blocked_by.len()),
        (Stage::Blocked, Some(key("agents/analyst")), 2)
    );
    let analyst = agent("analyst");
    assert!(shop.world.claim(&analyst).is_none(), "nothing starts it before");
    let waits = shop.take(&analyst, &asked.task).unwrap_err().to_string();
    assert!(waits.contains("lines"), "{waits}");
    for part in &asked.blocked_by {
        let task = shop.world.task(part);
        // The whole question has one version, also if a newer one is approved meanwhile.
        assert_eq!(
            (task.goal.as_str(), task.question.unwrap().bundle),
            ("What sold best?", at("shop/plugins/sales", 1))
        );
        shop.answers(part, "A table");
    }
    let claimed = shop.world.claim(&analyst).unwrap();
    assert_eq!((&claimed.held.task, claimed.instructions.as_deref()), (&asked.task, Some(ORDERS)));
    let given: Vec<_> = claimed.task.inputs.iter().map(|input| input.key.to_string()).collect();
    for part in ["-lines", "-lines/best", "-stock", "-stock/best", "shop/orders/may"] {
        assert!(given.iter().any(|key| key.ends_with(part)), "{part}: {given:?}");
    }
    // Asking for the same claim again brings the instructions again.
    assert_eq!(shop.world.claim_named(&analyst, &asked.task).unwrap().instructions.as_deref(), Some(ORDERS));
    shop.world.push(&analyst, &answer(&claimed, "One page")).unwrap();
    let answered = shop.look(&asked.task).answer.unwrap();
    assert_eq!(answered.report, "One page");
    let on: Vec<_> = answered.rests_on.iter().map(|one| one.key.to_string()).collect();
    assert!(
        on.iter().any(|key| key.ends_with("-lines")) && on.iter().any(|key| key.ends_with("-stock")),
        "{on:?}"
    );
}

/// Scenario: plugin-bundles: A first tool fails
fn one_failure_ends_the_question<S: Store>(world: World<S>) {
    let shop = shop(world).with_an_agent();
    let asked = shop.ask_for(&ana(), "report").unwrap();
    let [lines, stock] = <[Key; 2]>::try_from(asked.blocked_by).unwrap();
    shop.answers(&lines, "A table");
    shop.fails(&stock, "the script ended with code 3");
    let over = shop.look(&asked.task);
    let why = over.why.unwrap();
    assert_eq!(over.stage, Stage::Dropped);
    assert!(why.contains("`stock`") && why.contains("code 3"), "{why}");
    assert!(shop.world.claim(&agent("analyst")).is_none());
    assert!(matches!(shop.take(&agent("analyst"), &asked.task), Err(Error::NotReady { .. })));
    // Nobody has to clean up.
    assert!(block_on(shop.world.team.inbox(&ana())).unwrap().person.unwrap().questions.is_empty());
    // An agent that gives a question back ends it too. It would be started again and again.
    let asked = shop.ask_for(&ana(), "report").unwrap();
    asked.blocked_by.iter().for_each(|part| shop.answers(part, "A table"));
    let held = shop.world.claim(&agent("analyst")).unwrap().held;
    let give_up = GiveUp { held, note: "No month is named".into(), drop: false };
    block_on(shop.world.team.give_up(&agent("analyst"), &give_up)).unwrap();
    let over = shop.look(&asked.task);
    assert_eq!((over.stage, over.why.as_deref()), (Stage::Dropped, Some("No month is named")));
}

/// The question says where its answer belongs, and whoever asked looks there. So it is no draft, and waits for a yes.
fn a_runner_on_trial_answers_at_its_place<S: Store>(world: World<S>) {
    let shop = shop(world).approved();
    let trial =
        SetMember { agent: agent("runner").name, stands: Some(Stands::Trial { results: 5 }), undo: None };
    block_on(shop.world.team.set_member(&ana(), &trial)).unwrap();
    let task = shop.ask(&agent("writer")).unwrap().task;
    let claimed = shop.take(&agent("runner"), &task).unwrap();
    let pushed = shop.world.push(&agent("runner"), &answer(&claimed, "Tea")).unwrap();
    assert_eq!(pushed.drafts, []);
    let place = claimed.task.question.as_ref().unwrap().answer(&task);
    assert!(shop.world.get(place.as_str()).is_some() && shop.world.task(&task).needs_yes);
}

fn a_person_who_drops_a_part_ends_the_question<S: Store>(world: World<S>) {
    let shop = shop(world).with_an_agent();
    let asked = shop.ask_for(&ana(), "report").unwrap();
    let part = asked.blocked_by[0].clone();
    let saw = shop.world.get(part.as_str()).unwrap().version;
    let answer = factkeep_team::shapes::Answer {
        task: part,
        saw,
        text: "Not needed".into(),
        drop: true,
        answers: Vec::new(),
    };
    block_on(shop.world.team.answer(&ana(), &answer)).unwrap();
    let over = shop.look(&asked.task);
    assert!(over.stage == Stage::Dropped && over.why.as_ref().unwrap().contains("Not needed"), "{over:?}");
}

fn the_agent_that_is_named_takes_its_question<S: Store>(world: World<S>) {
    let shop = shop(world).with_an_agent();
    let asked = shop.ask_for(&ana(), "report").unwrap();
    asked.blocked_by.iter().for_each(|part| shop.answers(part, "A table"));
    for other in [agent("writer"), agent("runner")] {
        assert!(shop.world.claim(&other).is_none());
        assert!(shop.take(&other, &asked.task).is_err());
    }
    assert_eq!(block_on(shop.world.team.inbox(&agent("analyst"))).unwrap().ready_total, 1);
    // What a person takes back is given to nobody, also if it was asked before.
    shop.world.judge("shop/plugins/sales", 1, Act::Refuse);
    let refused = shop.take(&agent("analyst"), &asked.task).unwrap_err().to_string();
    assert!(refused.contains("approved"), "{refused}");
    assert!(shop.world.claim(&agent("analyst")).is_none());
}

fn an_answer_has_its_place<S: Store>(world: World<S>) {
    let shop = shop(world).with_an_agent();
    let asked = shop.ask_for(&ana(), "report").unwrap();
    asked.blocked_by.iter().for_each(|part| shop.answers(part, "A table"));
    let analyst = agent("analyst");
    let claimed = shop.world.claim(&analyst).unwrap();
    let place = claimed.task.question.as_ref().unwrap().answer(&claimed.held.task);
    let done = common::done(&claimed.held);
    let below = made(&format!("{place}/page"), None, "One page");
    for push in [Push { note: "Done".into(), ..done.clone() }, Push { artifacts: vec![below], ..done }] {
        let refused = shop.world.push(&analyst, &push).unwrap_err().to_string();
        assert!(refused.contains(place.as_str()), "{refused}");
    }
    assert_eq!(shop.look(&asked.task).stage, Stage::Claimed);
}

fn a_tool_that_two_need_runs_once<S: Store>(world: World<S>) {
    let shop = shop(world);
    let tool = |name: &str, first: &str| {
        format!("[tools.{name}]\nabout = \"a\"\nrun = [\"a\"]\nfirst = [{first}]\n")
    };
    let toml = format!(
        "name = \"sales\"\nversion = \"1\"\nprotocol = 1\n{}{}{}{}{}",
        tool("base", ""),
        tool("left", "\"base\""),
        tool("right", "\"base\""),
        tool("top", "\"left\", \"right\""),
        tool("alone", "")
    );
    shop.hand_in(None, &toml).unwrap();
    shop.world.judge("shop/plugins/sales", 1, Act::Approve);
    let top = shop.ask_for(&ana(), "top").unwrap();
    let ask = BoardAsk { questions: true, ..BoardAsk::default() };
    let board = block_on(shop.world.team.board(&ana(), &ask)).unwrap();
    assert_eq!(board.total, 4);
    // A failure at the bottom ends all that comes after it.
    let base = board.lines.iter().find(|one| one.stage == Stage::Ready).unwrap().line.key.clone();
    shop.fails(&base, "no table");
    let board = block_on(shop.world.team.board(&ana(), &ask)).unwrap();
    assert!(board.lines.iter().all(|one| one.stage == Stage::Dropped), "{:?}", board.lines);
    let why = shop.look(&top.task).why.unwrap();
    assert!(why.contains("`base`") && why.contains("no table"), "{why}");
}

const PRICE_MOVED: &str = r#"
[triggers.price-moved]
on = "changed"
scope = "shop/prices"
ask = "lines"
question = "What does the new price mean?"
"#;
const SALES_AT: &str = "shop/plugins/sales";

impl<S: Store> Shop<S> {
    /// The bundle with these triggers, approved.
    fn with(self, triggers: &str) -> Self {
        self.hand_in(None, &format!("{SALES}{triggers}")).unwrap();
        self.world.judge(SALES_AT, 1, Act::Approve);
        self
    }

    /// What a runner asks that may run the newest version of these bundles.
    fn allowed(&self, bundles: &[&str]) -> TriggerAsk {
        let one = |at: &&str| {
            let files = factkeep_team::folder_of(&self.world.get(at).unwrap().fact.value).unwrap();
            (key(at), factkeep_team::fingerprint(&files))
        };
        TriggerAsk { bundles: bundles.iter().map(one).collect() }
    }

    fn fire_as(&self, who: &Who, bundles: &[&str]) -> Triggered {
        block_on(self.world.team.trigger(who, &self.allowed(bundles))).unwrap()
    }

    fn fire(&self) -> Triggered {
        self.fire_as(&agent("runner"), &[SALES_AT])
    }

    fn price(&self, name: &str, value: u64) {
        let fact = Fact::new(value, Kind::Observed, Status::Supported);
        self.world.put(&format!("shop/prices/{name}"), fact);
    }

    fn event(&self, task: &Key) -> serde_json::Value {
        json!(self.world.task(task).question.unwrap().event)
    }

    fn told(&self) -> Vec<String> {
        let waits = block_on(self.world.team.inbox(&ana())).unwrap().person.unwrap().questions;
        waits.iter().map(|line| format!("{}: {:?}", line.title, line.state)).collect()
    }
}

/// Scenario: plugin-bundles: A price changes
fn a_change_asks_once<S: Store>(world: World<S>) {
    let shop = shop(world);
    shop.price("tea", 4);
    let shop = shop.with(PRICE_MOVED);
    assert_eq!(shop.fire(), Triggered::default(), "what was there before is no news");
    shop.price("tea", 5);
    let other = who("agents/other", Role::Work, "two");
    let (one, two) = (shop.fire(), shop.fire_as(&other, &[SALES_AT]));
    let [task] = <[Key; 1]>::try_from([one.asked, two.asked].concat()).unwrap();
    let event = json!({"on": "changed", "trigger": "price-moved", "key": "shop/prices/tea", "version": 2});
    assert_eq!(shop.event(&task), event);
    let asked = shop.world.task(&task);
    assert_eq!(
        (asked.goal.as_str(), asked.asked_by.as_str()),
        ("What does the new price mean?", "agents/runner")
    );
    // Another program over the same store knows it too, and a change elsewhere is no event.
    let files = shop.files.clone();
    let again = Team::new(Arc::clone(&shop.world.store), Arc::clone(&shop.world.clock))
        .with_reader(move |sha256| files.small(sha256));
    shop.world.put("shop/orders/july", Fact::new(1, Kind::Observed, Status::Supported));
    let ask = shop.allowed(&[SALES_AT]);
    assert_eq!(block_on(again.trigger(&agent("runner"), &ask)).unwrap(), Triggered::default());
    // It reads what any question reads, and its answer has a place like any other.
    shop.answers(&task, "Less will be sold");
    assert_eq!(shop.look(&task).answer.unwrap().report, "Less will be sold");
    let reader = who("agents/reader", Role::Read, "one");
    assert!(matches!(block_on(shop.world.team.trigger(&reader, &ask)), Err(Error::Forbidden { .. })));
}

/// Scenario: work-pages: Ana still writes
fn a_page_that_is_still_written_asks_nothing<S: Store>(world: World<S>) {
    use factkeep_team::shapes::{Around, BeginJob, GiveTask};
    let shop = shop(world);
    shop.price("tea", 4);
    let shop = shop.with(PRICE_MOVED);
    let page = made("shop/prices/coffee", None, "What we ask for coffee");
    shop.world.push(&ana(), &Push { artifacts: vec![page], ..nothing(None) }).unwrap();
    assert_eq!(shop.fire().asked.len(), 1);
    let (text, below) = ("What does sugar cost?".into(), Some(key("shop/prices/coffee")));
    let ask = BeginJob { text, below, writing: true, ..BeginJob::default() };
    let job = block_on(shop.world.team.begin_job(&ana(), &ask)).unwrap();
    let own = job.page.unwrap().key;
    let types = |saw: u64, words: &str| {
        let made = made(own.as_str(), Some(saw), words);
        shop.world.push(&ana(), &Push { artifacts: vec![made], ..nothing(None) }).unwrap();
    };
    types(1, "What does brown sugar cost?");
    assert_eq!(shop.fire(), Triggered::default(), "nobody hears of what she still writes");
    let give = GiveTask { task: job.task, saw: Version(2), plan: false };
    block_on(shop.world.team.give_task(&ana(), &give, &Around::default())).unwrap();
    types(2, "What does white sugar cost?");
    assert_eq!(shop.fire().asked.len(), 1, "from then on it is a page like any other");
}

/// Scenario: plugin-bundles: The runner was off
fn what_happened_meanwhile_asks_for_the_newest<S: Store>(world: World<S>) {
    let morning = "[triggers.each-morning]\non = \"time\"\nat = \"07:00\"\nask = \"lines\"\nquestion = \"What stands out?\"";
    // It is 09:00 on 1 March.
    let shop = shop(world).with(&format!("{PRICE_MOVED}{morning}"));
    assert_eq!(shop.fire(), Triggered::default(), "this morning was before the approval");
    for price in [5, 6, 7] {
        shop.price("tea", price);
        shop.world.later(16 * 60);
    }
    let asked = shop.fire().asked;
    let events: Vec<_> = asked.iter().map(|task| shop.event(task)).collect();
    let time = json!({"on": "time", "trigger": "each-morning", "day": "2026-03-03"});
    let price = json!({"on": "changed", "trigger": "price-moved", "key": "shop/prices/tea", "version": 3});
    assert!(events.len() == 2 && events.contains(&time) && events.contains(&price), "{events:?}");
    assert!(shop.fire().asked.is_empty());
    shop.world.later(24 * 60);
    assert_eq!(shop.fire().asked.len(), 1);
}

fn an_approval_asks<S: Store>(world: World<S>) {
    let shop = shop(world).with(&PRICE_MOVED.replace("changed", "approved"));
    shop.price("tea", 5);
    assert!(shop.fire().asked.is_empty(), "a change is no approval");
    shop.world.judge("shop/prices/tea", 1, Act::Refuse);
    assert!(shop.fire().asked.is_empty(), "a refusal is no approval");
    shop.world.judge("shop/prices/tea", 1, Act::Approve);
    let [task] = <[Key; 1]>::try_from(shop.fire().asked).unwrap();
    let event = json!({"on": "approved", "trigger": "price-moved", "key": "shop/prices/tea", "version": 1});
    assert_eq!(shop.event(&task), event);
    // Approving the bundle or an answer of a tool asks nothing, wherever the trigger looks.
    let own = PRICE_MOVED.replace("changed", "approved").replace("shop/prices", "shop");
    shop.hand_in(Some(1), &format!("{SALES}{own}")).unwrap();
    shop.world.judge(SALES_AT, 2, Act::Approve);
    shop.answers(&task, "A table");
    let answer = shop.look(&task).answer.unwrap();
    shop.world.judge(answer.key.as_str(), 1, Act::Approve);
    assert!(shop.fire().asked.is_empty());
}

/// Scenario: plugin-bundles: A tool changes what it watches
fn a_trigger_is_not_started_by_its_own_work<S: Store>(world: World<S>) {
    let all = PRICE_MOVED.replace("shop/prices", "shop");
    let shop = shop(world).with(&all);
    shop.price("tea", 5);
    let [task] = <[Key; 1]>::try_from(shop.fire().asked).unwrap();
    let claimed = shop.take(&agent("runner"), &task).unwrap();
    // The work of the tool asks for more work, which writes where the trigger looks.
    let next = NewTask { scope: Some(key("shop/stock")), ..new("count") };
    let pushed =
        shop.world.push(&agent("runner"), &Push { next: vec![next], ..answer(&claimed, "A table") }).unwrap();
    assert!(shop.fire().asked.is_empty(), "its answer started it");
    let writer = agent("writer");
    let held = shop.world.claim_named(&writer, &pushed.tasks[0]).unwrap().held;
    let count =
        |name: &str| json!({"key": format!("shop/stock/{name}"), "set": {"value": 3, "kind": "observed"}});
    shop.world.push(&writer, &Push { facts: vec![count("tea")], ..common::done(&held) }).unwrap();
    assert!(shop.fire().asked.is_empty(), "what it asked for started it");
    // The same agent in other work does start it.
    let [other] = <[Key; 1]>::try_from(shop.world.assign(vec![new("other")])).unwrap();
    let held = shop.world.claim_named(&writer, &other).unwrap().held;
    shop.world.push(&writer, &Push { facts: vec![count("milk")], ..common::done(&held) }).unwrap();
    assert_eq!(shop.fire().asked.len(), 1);
}

/// Scenario: plugin-bundles: Two bundles start each other
fn bundles_that_start_each_other_end<S: Store>(world: World<S>) {
    let shop = shop(world);
    let both = ["shop/plugins/left", "shop/plugins/right"];
    for (at, name, scope) in [(both[0], "left", "shop/a"), (both[1], "right", "shop/b")] {
        let toml = format!("{SALES}{PRICE_MOVED}").replace("\"sales\"", &format!("\"{name}\""));
        let made = shop.bundle(at, None, &[("plugin.toml", &toml.replace("shop/prices", scope))]);
        shop.world.push(&agent("maker"), &Push { artifacts: vec![made], ..nothing(None) }).unwrap();
        shop.world.judge(at, 1, Act::Approve);
    }
    // Each answer asks for work that writes where the other bundle looks.
    let mut task = shop.world.assign(vec![new("start")]).remove(0);
    let mut asked = 0;
    for round in 0..20 {
        let here = if round % 2 == 0 { "a" } else { "b" };
        let there = if round % 2 == 0 { "shop/b" } else { "shop/a" };
        let writer = who("agents/writer", Role::Work, &format!("run-{round}"));
        let held = shop.world.claim_named(&writer, &task).unwrap().held;
        let fact =
            json!({"key": format!("shop/{here}/{round}"), "set": {"value": round, "kind": "observed"}});
        shop.world.push(&writer, &Push { facts: vec![fact], ..common::done(&held) }).unwrap();
        let fired = shop.fire_as(&agent("runner"), &both);
        let Some(question) = fired.asked.first() else {
            assert_eq!(fired.stopped.len(), 1);
            break;
        };
        asked += 1;
        assert_eq!(shop.world.task(question).depth, 2 * round + 1);
        let claimed = shop.take(&agent("runner"), question).unwrap();
        let next = NewTask { scope: Some(key(there)), ..new("next") };
        let push = Push { next: vec![next], ..answer(&claimed, "Go on") };
        task = shop.world.push(&agent("runner"), &push).unwrap().tasks.remove(0);
    }
    assert_eq!(asked, 5, "the tenth task below another is the last");
    let page = block_on(shop.world.team.plugins(&ana())).unwrap().plugins;
    let deep = |line: &PluginLine| line.triggers["price-moved"].stopped.as_ref().map(|stopped| stopped.by);
    assert_eq!(
        page.iter().filter_map(deep).collect::<Vec<_>>(),
        [StoppedBy::Depth],
        "one of them went too deep"
    );
    let told = shop.told();
    assert!(told.len() == 1 && told[0].contains("10") && told[0].contains("price-moved"), "{told:?}");
}

/// Scenario: plugin-bundles: Too many events
fn too_many_changes_ask_only_so_often<S: Store>(world: World<S>) {
    let shop = shop(world).with(&format!("{PRICE_MOVED}per_day = 3"));
    (0..50).for_each(|number| shop.price(&format!("tea-{number}"), number));
    let fired = shop.fire();
    assert_eq!((fired.asked.len(), fired.stopped.len()), (3, 1));
    let page = shop.trigger();
    assert_eq!((page.asked, page.most, page.last.len()), (3, 3, 3));
    let stopped = page.stopped.unwrap();
    assert!(stopped.by == StoppedBy::Day && stopped.why.contains("tomorrow"), "{stopped:?}");
    shop.price("milk", 1);
    assert_eq!(shop.fire(), Triggered::default(), "one note is enough");
    let told = shop.told();
    assert!(told.len() == 1 && told[0].contains("per_day") && told[0].contains('3'), "{told:?}");
    // The next day it asks for what happens then, and not for the rest of yesterday.
    shop.world.later(24 * 60);
    assert_eq!((shop.trigger().asked, shop.trigger().stopped), (0, None));
    assert_eq!(shop.fire(), Triggered::default());
    shop.price("milk", 2);
    assert_eq!(shop.fire().asked.len(), 1);
    // A person who read the note ends it, and no agent gets it as work.
    assert!(shop.world.claim(&agent("writer")).is_none());
}

/// Scenario: plugin-bundles: It keeps failing
fn a_trigger_that_fails_stops_until_it_is_approved_again<S: Store>(world: World<S>) {
    let shop = shop(world).with(PRICE_MOVED);
    let one = |price: u64| {
        shop.price("tea", price);
        shop.fire()
    };
    for price in 1..=5 {
        let task = one(price).asked.remove(0);
        if price == 3 {
            // An answer that a person refuses counts like a failure.
            shop.answers(&task, "Nonsense");
            shop.world.judge(shop.look(&task).answer.unwrap().key.as_str(), 1, Act::Refuse);
        } else {
            shop.fails(&task, "the script ended with code 3");
        }
    }
    let stopped = one(6);
    assert_eq!((stopped.asked.len(), stopped.stopped.len()), (0, 1));
    assert_eq!(one(7), Triggered::default());
    let told = shop.told();
    assert!(
        told.len() == 1 && told[0].contains("code 3") && told[0].contains("factkeep approve"),
        "{told:?}"
    );
    // The same version again: that a person looked is what counts.
    shop.world.judge(SALES_AT, 1, Act::Approve);
    assert_eq!(shop.fire(), Triggered::default(), "what came while it had stopped is over");
    let task = one(8).asked.remove(0);
    shop.answers(&task, "A table");
    (9..=12).for_each(|price| shop.fails(&one(price).asked[0], "no table"));
    assert_eq!(one(13).asked.len(), 1, "four in a row are not five");
}

fn only_an_approved_and_allowed_version_has_triggers<S: Store>(world: World<S>) {
    let shop = shop(world);
    shop.hand_in(None, &format!("{SALES}{PRICE_MOVED}")).unwrap();
    let quiet = |word: &str| {
        shop.price("tea", shop.world.last().0);
        let fired = shop.fire();
        assert!(fired.asked.is_empty() && fired.quiet[&key(SALES_AT)].contains(word), "{fired:?}");
    };
    quiet("approved");
    shop.world.judge(SALES_AT, 1, Act::Approve);
    let first = shop.allowed(&[SALES_AT]);
    shop.price("tea", 1);
    assert_eq!(shop.fire().asked.len(), 1);
    // Taken back, and approved again: what came meanwhile is over.
    shop.world.judge(SALES_AT, 1, Act::Refuse);
    quiet("approved");
    shop.world.judge(SALES_AT, 1, Act::Approve);
    assert_eq!(shop.fire(), Triggered::default());
    // A newer version that is only proposed changes nothing.
    shop.hand_in(Some(1), &format!("{SALES}{}", PRICE_MOVED.replace("price-moved", "other"))).unwrap();
    shop.price("tea", 2);
    let fire = || block_on(shop.world.team.trigger(&agent("runner"), &first)).unwrap();
    let [task] = <[Key; 1]>::try_from(fire().asked).unwrap();
    assert_eq!(shop.event(&task)["trigger"], "price-moved");
    // Once it is approved, a computer that allows only the old files asks nothing.
    shop.world.judge(SALES_AT, 2, Act::Approve);
    shop.price("tea", 3);
    let fired = fire();
    assert!(fired.asked.is_empty() && fired.quiet[&key(SALES_AT)].contains("allow"), "{fired:?}");
    // Nothing is lost by that: the change came after the approval.
    let [task] = <[Key; 1]>::try_from(shop.fire().asked).unwrap();
    assert_eq!(shop.event(&task)["trigger"], "other");
}

/// With the login of a computer the command decides nothing, so nothing that is said behind a server names it.
fn behind_a_server_the_page_is_named<S: Store>(world: World<S>) {
    let mut shop = shop(world);
    let files = shop.files.clone();
    shop.world.team = Team::new(Arc::clone(&shop.world.store), Arc::clone(&shop.world.clock))
        .with_reader(move |sha256| files.small(sha256))
        .with_pages();
    let on_the_page = |words: &str| {
        assert!(words.contains("on the page `/w/shop/plugins/sales`"), "{words}");
        assert!(!words.contains("factkeep approve"), "{words}");
    };
    shop.hand_in(None, &format!("{SALES}{PRICE_MOVED}")).unwrap();
    on_the_page(&shop.ask(&agent("planner")).unwrap_err().to_string());
    on_the_page(&shop.fire().quiet[&key(SALES_AT)]);
    shop.world.judge(SALES_AT, 1, Act::Approve);
    for price in 1..=5 {
        shop.price("tea", price);
        shop.fails(&shop.fire().asked[0], "no table");
    }
    shop.price("tea", 6);
    assert_eq!(shop.fire().stopped.len(), 1);
    on_the_page(&shop.told()[0]);
}

/// Scenario: plugin-bundles: An event from outside
fn an_event_from_outside_asks_once<S: Store>(world: World<S>) {
    let shop = shop(world).with_an_agent();
    let ask = |who: &Who, tool: &str, event: &str| {
        let tool = key(&format!("{SALES_AT}/{tool}"));
        let ask = Query { tool, question: "What changed?".into(), event: Some(event.into()) };
        block_on(shop.world.team.query(who, &ask))
    };
    let first = ask(&ana(), "report", "change-41").unwrap();
    assert_eq!(shop.event(&first.task), json!({"on": "query", "name": "change-41"}));
    first.blocked_by.iter().for_each(|part| assert_eq!(shop.event(part), shop.event(&first.task)));
    assert_eq!(ask(&agent("planner"), "report", "change-41").unwrap().task, first.task);
    shop.answers(&first.blocked_by[0], "A table");
    assert_eq!(ask(&agent("planner"), "report", "change-41").unwrap().task, first.task);
    assert_ne!(ask(&ana(), "report", "change-42").unwrap().task, first.task);
    assert_ne!(ask(&ana(), "lines", "change-41").unwrap().task, first.task);
    for bad in ["", " ", "a\nb", &"x".repeat(201)] {
        assert!(ask(&ana(), "lines", bad).unwrap_err().to_string().contains("event"), "{bad:?}");
    }
}

fn nobody_else_writes_how_far_a_trigger_is<S: Store>(world: World<S>) {
    let shop = shop(world).with(PRICE_MOVED);
    shop.price("tea", 1);
    shop.fire();
    let at = format!("sys/triggers/{SALES_AT}");
    assert!(shop.world.get(&at).is_some());
    let fact = json!({"key": at, "set": {"value": 1, "kind": "asserted"}});
    let push = Push { facts: vec![fact], ..nothing(None) };
    assert!(shop.world.push(&agent("writer"), &push).is_err());
}

/// An agent could leave out its claim, and so hide that its write follows from a question.
fn a_write_without_a_claim_follows_from_the_last_work<S: Store>(world: World<S>) {
    let shop = shop(world).with(PRICE_MOVED);
    shop.price("tea", 5);
    let [task] = <[Key; 1]>::try_from(shop.fire().asked).unwrap();
    let claimed = shop.take(&agent("runner"), &task).unwrap();
    let push = Push { next: vec![new("count")], ..answer(&claimed, "A table") };
    let next = shop.world.push(&agent("runner"), &push).unwrap().tasks.remove(0);
    let writer = agent("writer");
    let held = shop.world.claim_named(&writer, &next).unwrap().held;
    shop.world.push(&writer, &common::done(&held)).unwrap();
    let write = |who: &Who, name: &str| {
        let fact = json!({"key": format!("shop/prices/{name}"), "set": {"value": 3, "kind": "observed"}});
        shop.world.push(who, &Push { facts: vec![fact], ..nothing(None) }).unwrap();
    };
    write(&writer, "milk");
    assert!(shop.fire().asked.is_empty(), "it hid where its work comes from");
    // Another one of that name is not lately at work, but its session is only what it says.
    write(&who("agents/writer", Role::Work, "two"), "oil");
    assert!(shop.fire().asked.is_empty(), "another name of the session hid it");
    write(&agent("other"), "salt");
    assert_eq!(shop.fire().asked.len(), 1);
    shop.world.later(25 * 60);
    write(&writer, "rice");
    assert_eq!(shop.fire().asked.len(), 1, "after a day it is other work");
}

fn nobody_takes_the_place_of_an_event<S: Store>(world: World<S>) {
    let shop = shop(world).with(PRICE_MOVED);
    shop.price("tea", 1);
    let task = shop.world.task(&shop.fire().asked[0]);
    let reason = task.reason.unwrap().replace("\"version\":1", "\"version\":2");
    let squat = NewTask { reason: Some(reason.clone()), ..new("squat") };
    let refused = shop.world.try_assign(&agent("writer"), vec![squat], None).unwrap_err();
    assert!(refused.to_string().contains("events"), "{refused}");
    shop.price("tea", 2);
    assert_eq!(shop.world.task(&shop.fire().asked[0]).reason, Some(reason));
}

/// The limit of a day is there for the cost, so an approval does not begin it again.
fn a_new_approval_gives_no_second_day<S: Store>(world: World<S>) {
    let shop = shop(world).with(&format!("{PRICE_MOVED}per_day = 2"));
    (0..5).for_each(|number| shop.price(&format!("tea-{number}"), number));
    assert_eq!(shop.fire().asked.len(), 2);
    shop.world.judge(SALES_AT, 1, Act::Approve);
    shop.price("milk", 1);
    assert_eq!(shop.fire(), Triggered::default());
}

fn what_lies_below_plugins_is_no_event<S: Store>(world: World<S>) {
    let shop = shop(world).with(&PRICE_MOVED.replace("shop/prices", "shop"));
    // The files of another bundle, its approval, and an answer of its tool.
    let toml = SALES.replace("\"sales\"", "\"other\"");
    let made = shop.bundle("shop/plugins/other", None, &[("plugin.toml", &toml)]);
    shop.world.push(&agent("maker"), &Push { artifacts: vec![made], ..nothing(None) }).unwrap();
    shop.world.judge("shop/plugins/other", 1, Act::Approve);
    let ask =
        Query { tool: key("shop/plugins/other/lines"), question: "What sold best?".into(), event: None };
    let asked = block_on(shop.world.team.query(&ana(), &ask)).unwrap();
    shop.answers(&asked.task, "A table");
    assert_eq!(shop.fire(), Triggered::default());
    shop.price("tea", 1);
    assert_eq!(shop.fire().asked.len(), 1);
}

/// An answer rests on each fact that its tool got, so their number has an end.
fn a_tool_gets_only_so_many_facts<S: Store>(world: World<S>) {
    let shop = shop(world).approved();
    let fill = |numbers: std::ops::Range<u32>| {
        let fact = |number| json!({"key": format!("shop/orders/more-{number}"), "set": {"value": number, "kind": "observed"}});
        shop.world.push(&ana(), &Push { facts: numbers.map(fact).collect(), ..nothing(None) }).unwrap();
    };
    // Two are there already.
    fill(0..500);
    fill(500..998);
    let asked = shop.ask(&ana()).unwrap();
    assert!(shop.take(&agent("runner"), &asked.task).is_ok());
    fill(998..999);
    let refused = shop.ask(&agent("planner")).unwrap_err().to_string();
    assert!(refused.contains("1001 facts") && refused.contains("smaller scopes"), "{refused}");
}

fn the_page_names_the_runner_and_what_was_refused<S: Store>(world: World<S>) {
    let shop = shop(world).with_an_agent();
    let page = || block_on(shop.world.team.plugins(&ana())).unwrap().plugins.remove(0);
    let asked = shop.ask_for(&ana(), "report").unwrap();
    assert_eq!(page().seen, None, "a question is no runner");
    asked.blocked_by.iter().for_each(|part| shop.answers(part, "A table"));
    let seen = page().seen.unwrap();
    assert_eq!(seen.by, "agents/runner");
    // An agent that works on its part is not the runner.
    shop.world.later(5);
    let claimed = shop.take(&agent("analyst"), &asked.task).unwrap();
    assert_eq!(page().seen, Some(seen));
    shop.world.push(&agent("analyst"), &answer(&claimed, "Order tea")).unwrap();
    let last = page().last.remove(0);
    assert_eq!((page().answered, last.stage, last.refused), (1, Stage::Done, false));
    shop.world.judge(shop.look(&asked.task).answer.unwrap().key.as_str(), 1, Act::Refuse);
    assert!(page().last[0].refused);
}

/// The place of its answers follows from the address that it was asked at.
fn a_question_outlives_the_move_of_its_bundle<S: Store>(world: World<S>) {
    let shop = shop(world);
    shop.hand_in(None, &SALES.replace("reads = [\"shop/orders\"]", "")).unwrap();
    shop.world.judge("shop/plugins/sales", 1, Act::Approve);
    let asked = [shop.ask(&ana()).unwrap().task, shop.ask(&ana()).unwrap().task];
    shop.answers(&asked[0], "June");
    shop.world.move_page("shop/plugins/sales", "office/plugins/sales");
    let line = || block_on(shop.world.team.plugins(&ana())).unwrap().plugins.remove(0);
    assert_eq!((line().key, line().answered, line().open), (key("office/plugins/sales"), 1, 1));
    // The yes was for another place.
    let refused = shop.take(&agent("runner"), &asked[1]).unwrap_err();
    assert!(refused.to_string().contains("office/plugins/sales"), "{refused}");
    shop.world.judge("office/plugins/sales", 1, Act::Approve);
    shop.answers(&asked[1], "May");
    let answered = shop.look(&asked[1]);
    assert_eq!(answered.answer.as_ref().unwrap().report, "May");
    // An answer can move too.
    let place = answered.answer.unwrap().key;
    shop.world.move_page(place.as_str(), "shop/what-sold");
    let answer = shop.look(&asked[1]).answer.unwrap();
    assert_eq!((answer.key, answer.report.as_str()), (key("shop/what-sold"), "May"));
    shop.world.judge("shop/what-sold", 1, Act::Refuse);
    assert_eq!(line().last.iter().filter(|asked| asked.refused).count(), 1);
    // Whoever knows only the old name asks the same tool.
    assert_eq!(shop.ask(&ana()).unwrap().bundle, at("office/plugins/sales", 1));
}

/// Scenario: decide-today: Everything that rests on a yes stops
fn a_bundle_whose_yes_was_taken_back_is_quiet<S: Store>(world: World<S>) {
    let shop = shop(world);
    shop.price("tea", 4);
    let shop = shop.with(PRICE_MOVED);
    shop.world.take_back(SALES_AT, 1).unwrap();
    shop.price("tea", 5);
    let fired = shop.fire();
    assert!(fired.asked.is_empty() && fired.quiet.contains_key(&key(SALES_AT)), "{fired:?}");
    assert!(shop.ask(&agent("planner")).is_err());
    assert!(block_on(shop.world.team.tools(&ana())).unwrap().tools.is_empty());
}
