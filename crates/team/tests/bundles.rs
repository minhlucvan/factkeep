//! Bundles of tools: who may ask what, and who may answer.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::io::Cursor;
use std::sync::Arc;

use common::{World, agent, ana, at, block_on, key, made, new, nothing, who};
use factkeep_contract::{Act, Fact, Key, Kind, State, Status, Store, Version};
use factkeep_team::files::Files;
use factkeep_team::shapes::{BoardAsk, ClaimAsk, Claimed, Made, Push, Queried, Query, Role, Stage, Who};
use factkeep_team::{Error, Team};
use serde_json::json;

over_both! {
    a_bundle_is_checked_when_it_comes
    only_an_approved_version_answers
    one_answer_from_two_runners
    only_a_runner_takes_a_question
    a_tool_writes_only_below_its_bundle
    a_bundle_that_was_refused_answers_no_more
    questions_that_ask_each_other_end
    a_reader_asks_nothing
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

    fn ask(&self, who: &Who) -> Result<Queried, Error> {
        let ask = Query { tool: key("shop/plugins/sales/lines"), question: "What sold best?".into() };
        block_on(self.world.team.query(who, &ask))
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
        (tools("", "first = [\"lines\"]"), vec!["`tools.stock.first`", "yet"]),
        (tools("", "agent = \"agents/a\""), vec!["`tools.stock`", "`agent`"]),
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
    let write = factkeep_contract::Write {
        key: bad.key,
        fact: Fact::new(bad.artifact, Kind::Derived, Status::Proposed),
    };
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

    let ask = Query { tool: key("shop/plugins/sales/stock"), question: "What is left?".into() };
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
    let empty = Query { tool: key("shop/plugins/sales/lines"), question: " ".into() };
    assert!(block_on(shop.world.team.query(&agent("planner"), &empty)).is_err());
}
