//! Measures the team over one SQLite file. Run it with
//! `cargo test --release -p factkeep-team --test speed -- --ignored --nocapture`.
#![allow(clippy::unwrap_used, reason = "a failure should stop the measurement")]

mod common;

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use common::{agent, ana, block_on, done, in_a_file, key, made, new, nothing};
use factkeep_app::Fields;
use factkeep_contract::{
    Act, Author, CommitId, Expected, Kind, Stands, State, Store, Task, Tips, Version, Write,
};
use factkeep_store_sqlite::SqliteStore;
use factkeep_team::Team;
use factkeep_team::files::Files;
use factkeep_team::shapes::{
    Around, BoardAsk, ClaimAsk, DecideSteps, Follow, JournalAsk, Made, NewTask, News, Push, ReadSteps, Role,
    SeenBy, SetMember, Start, Verdict,
};
use serde_json::json;

const FINISHED: usize = 100_000;
const RUNS: usize = 200;

fn measure(name: &str, runs: usize, mut run: impl FnMut()) {
    let mut times: Vec<Duration> = (0..runs)
        .map(|_| {
            let start = Instant::now();
            run();
            start.elapsed()
        })
        .collect();
    times.sort();
    println!("{name}: median {:?}, 99% under {:?}", times[runs / 2], times[(runs * 99 / 100).min(runs - 1)]);
}

#[test]
#[ignore = "a measurement, not a check"]
fn speed() {
    let folder = tempfile::tempdir().unwrap();
    let world = in_a_file(&folder);
    let start = Instant::now();
    for part in 0..FINISHED / 1_000 {
        let task = |n: usize| {
            let task = Task {
                title: format!("Finished {part}-{n}"),
                goal: "Two sentences that say what to do. They are about as long as a real, short goal."
                    .into(),
                agent: Some(key("agents/writer")),
                asked_by: "agents/planner".into(),
                asked_at: (world.clock)(),
                number: 0,
                held_by: Vec::new(),
                parent: None,
                depth: 0,
                after: Vec::new(),
                inputs: Vec::new(),
                scope: None,
                applies: Vec::new(),
                // Every finished task used one of 20 tips.
                tips: Tips {
                    used: vec![common::at(&format!("books/tips/p{}", n % 20), 1)],
                    ..Tips::default()
                },
                question: None,
                step: None,
                page: None,
                on_no_page: false,
                own_page: None,
                until: None,
                begun: None,
                changed: None,
                by_words: None,
                brief: None,
                plan: None,
                planned: None,
                handed: Vec::new(),
                writing: false,
                order: None,
                follows: None,
                seen: Vec::new(),
                questions: Vec::new(),
                answered: Vec::new(),
                under: None,
                needs_yes: false,
                gives: Vec::new(),
                given: Vec::new(),
                earlier: Vec::new(),
                drafts: Vec::new(),
                reason: None,
                locks: Vec::new(),
                tries: 1,
                asked: 0,
                state: State::Done,
                outputs: vec![common::at(&format!("reports/{part}/{n}"), 1)],
                note: "Finished without any trouble".into(),
            };
            Write::new(key(&format!("sys/tasks/old-{part}/t{n}")), task.fact())
        };
        let writes: Vec<Write> = (0..1_000).map(task).collect();
        let expected = writes.iter().map(|one| Expected { key: one.key.clone(), version: None }).collect();
        block_on(world.store.commit(writes, expected, Author::default())).unwrap();
        world.later(1);
    }
    println!("load {FINISHED} finished tasks: {:?}", start.elapsed());
    for _ in 0..(RUNS * 3).div_ceil(200) {
        world.assign((0..200).map(|n| new(&format!("t{n}"))).collect());
    }

    let me = agent("writer");
    world
        .push(&me, &Push { artifacts: vec![made("agents/writer", None, "I write")], ..nothing(None) })
        .unwrap();
    world.judge("agents/writer", 1, Act::Approve);
    let start = Instant::now();
    block_on(world.team.inbox(&me)).unwrap();
    println!("first question after a start, which reads every task: {:?}", start.elapsed());
    let mut held = Vec::new();
    measure("claim the oldest", RUNS, || held.push(world.claim(&me).unwrap().held));
    let (mut all, mut number) = (held.into_iter(), 0);
    measure("push an artifact and finish", RUNS, || {
        number += 1;
        let artifacts = vec![made(&format!("new/{number}"), None, "A short text")];
        world.push(&me, &Push { artifacts, ..done(&all.next().unwrap()) }).unwrap();
    });
    for page in ["how-we-work", "prices/how-we-work", "prices/energy/how-we-work"] {
        for version in 0..50 {
            let saw = Some(version).filter(|version| *version > 0);
            world
                .push(
                    &ana(),
                    &Push { artifacts: vec![made(page, saw, &format!("Rule {version}"))], ..nothing(None) },
                )
                .unwrap();
        }
        world.judge(page, 25, Act::Approve);
    }
    let scoped = |n| NewTask { scope: Some(key("prices/energy")), ..new(&format!("s{n}")) };
    let mut tasks = world.assign((0..RUNS).map(scoped).collect()).into_iter();
    measure("claim one with a scope and three pages of 50 versions", RUNS, || {
        let claimed = world.claim_named(&me, &tasks.next().unwrap()).unwrap();
        assert_eq!(claimed.task.applies.len(), 3);
    });
    let mut number = 0;
    measure("a push without a claim, while 200 tasks with a scope are held", RUNS, || {
        number += 1;
        let artifacts = vec![made(&format!("prices/energy/{number}"), None, "A short text")];
        world.push(&me, &Push { artifacts, ..nothing(None) }).unwrap();
    });
    let by = Author { agent: Some("writer".into()), ..Author::default() };
    let alone = factkeep_app::Facts::new(Arc::clone(&world.store), Arc::clone(&world.clock)).by(by);
    let alone = alone.in_scope_of("one".into());
    measure("a plain write of an agent without a server, which reads every task", 10, || {
        number += 1;
        let fields = Fields { value: Some(1.into()), kind: Some(Kind::Observed), ..Fields::default() };
        block_on(alone.add(key(&format!("prices/energy/plain-{number}")), fields, false)).unwrap();
    });
    measure("inbox", RUNS, || drop(block_on(world.team.inbox(&me)).unwrap()));
    measure("board, first page", RUNS, || {
        drop(block_on(world.team.board(&ana(), &BoardAsk::default())).unwrap());
    });
    let far = BoardAsk { after: Some(key("sys/tasks/old-50/t5")), ..BoardAsk::default() };
    measure("board, a page in the middle", RUNS, || drop(block_on(world.team.board(&ana(), &far)).unwrap()));

    for n in 0..20 {
        let text = json!({"_tip": {"title": format!("Book {n}"), "when": "Always", "do": "It", "why": "So",
            "ends_if": "Never"}});
        let book = Made { key: key(&format!("books/tips/p{n}")), saw: None, artifact: text };
        world.push(&ana(), &Push { artifacts: vec![book], ..nothing(None) }).unwrap();
        world.judge(&format!("books/tips/p{n}"), 1, Act::Approve);
    }
    for part in 0..2 {
        let results =
            (0..1_000).map(|n| made(&format!("reports/{part}/{n}"), None, "A short text")).collect();
        world.push(&ana(), &Push { artifacts: results, ..nothing(None) }).unwrap();
        (0..1_000).for_each(|n| world.judge(&format!("reports/{part}/{n}"), 1, Act::Approve));
    }
    let scoped = |n| NewTask { scope: Some(key("books")), ..new(&format!("b{n}")) };
    let mut tasks = world.assign((0..RUNS).map(scoped).collect()).into_iter();
    let mut learned = || {
        let claimed = world.claim_named(&me, &tasks.next().unwrap()).unwrap();
        assert_eq!((claimed.tips.len(), claimed.tips[0].count.judged), (5, 100));
    };
    measure("the first claim with 20 tips, each used by 5,000 tasks and judged 100 times", 1, &mut learned);
    measure("the next ones", RUNS - 1, &mut learned);
    measure("inbox of a person, with these tips", RUNS, || {
        drop(block_on(world.team.inbox(&ana())).unwrap());
    });

    let other =
        Arc::new(SqliteStore::open(&folder.path().join("facts.db"), Arc::clone(&world.clock)).unwrap());
    let there = Team::new(other, Arc::clone(&world.clock));
    block_on(there.inbox(&me)).unwrap();
    measure("claim in one program, after another one wrote", RUNS, || {
        world.assign(vec![new("more")]);
        block_on(there.claim(&me, &ClaimAsk::default())).unwrap().unwrap();
    });

    // After a restart a thousand instances ask at once, over a few threads as in a server.
    world.assign((0..200).map(|n| new(&format!("u{n}"))).collect());
    for _ in 0..5 {
        world.assign((0..200).map(|n| new(&format!("v{n}"))).collect());
    }
    let cold = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
    let start = Instant::now();
    block_on(cold.catch_up()).unwrap();
    println!("catch up when a workspace opens: {:?}", start.elapsed());
    for (name, warm) in [("caught up", true), ("cold", false)] {
        let team = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
        if warm {
            block_on(team.catch_up()).unwrap();
        }
        let (next, times) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
        let start = Instant::now();
        std::thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    loop {
                        let number = next.fetch_add(1, Ordering::SeqCst);
                        if number >= 500 {
                            break;
                        }
                        let me = common::who("agents/writer", Role::Work, &format!("{name}-{number}"));
                        let before = Instant::now();
                        block_on(team.claim(&me, &ClaimAsk::default())).unwrap().unwrap();
                        times.lock().unwrap().push(before.elapsed());
                    }
                });
            }
        });
        let all = start.elapsed();
        let mut times = times.into_inner().unwrap();
        times.sort();
        println!(
            "500 instances over 8 threads, {name}: {all:?} in all, median {:?}, 99% under {:?}, longest {:?}",
            times[250], times[495], times[499]
        );
    }
}

/// So many chains of four tasks, of which the first is done and the second waits for a person.
fn chains(world: &common::World<SqliteStore>, count: usize) {
    let me = agent("writer");
    for n in 0..count {
        let four =
            [new("a"), common::after("b", &["a"]), common::after("c", &["b"]), common::after("d", &["c"])];
        let tasks = world.assign(four.into());
        for (step, task) in tasks.iter().take(2).enumerate() {
            let held = world.claim_named(&me, task).unwrap().held;
            let artifacts = vec![made(&format!("shop/c{n}/{step}"), None, "A short text")];
            let end = Push { artifacts, ..done(&held) };
            if step == 0 {
                world.push(&me, &end).unwrap();
            } else {
                let held = world.push(&me, &Push { done: false, ..end }).unwrap().held.unwrap();
                let ask = factkeep_team::shapes::Ask {
                    held,
                    question: "Is it good?".into(),
                    questions: Vec::new(),
                    answered: Vec::new(),
                };
                block_on(world.team.ask(&me, &ask)).unwrap();
            }
        }
    }
}

fn others(name: &str, world: &common::World<SqliteStore>) {
    let me = agent("reader");
    let ids = world.assign((0..RUNS).map(|n| new(&format!("t{n}"))).collect());
    assert_eq!(ids.len(), RUNS);
    measure(&format!("{name}: claim the oldest"), RUNS, || {
        assert!(world.claim(&me).unwrap().held.task.as_str().contains("/t"));
    });
    measure(&format!("{name}: claim after another task was made"), RUNS, || {
        world.assign(vec![new("more")]);
        world.claim(&me).unwrap();
    });
    measure(&format!("{name}: inbox of an agent"), RUNS, || drop(block_on(world.team.inbox(&me)).unwrap()));
    measure(&format!("{name}: inbox of a person"), RUNS, || {
        drop(block_on(world.team.inbox(&ana())).unwrap());
    });
}

/// What a person looks at first, in a workspace with 10,000 tasks and 5,000 pages.
#[test]
#[ignore = "a measurement, not a check"]
fn day() {
    let folder = tempfile::tempdir().unwrap();
    let world = in_a_file(&folder);
    let me = agent("writer");
    let start = Instant::now();
    for part in 0..50 {
        let task = |n: usize| NewTask { needs_yes: n < 2, ..new(&format!("d{part}-{n}")) };
        world.assign((0..200).map(task).collect());
        world.later(1);
    }
    for part in 0..5 {
        let pages = (0..1_000).map(|n| made(&format!("notes/{part}-{n}"), None, "A short text")).collect();
        world.push(&me, &Push { artifacts: pages, ..nothing(None) }).unwrap();
    }
    for n in 0..1_000 {
        let held = world.claim(&me).unwrap().held;
        let artifacts = vec![made(&format!("results/{n}"), None, "A short text")];
        world.push(&me, &Push { artifacts, ..done(&held) }).unwrap();
    }
    println!("load 10,000 tasks, 5,000 pages and 1,000 results: {:?}", start.elapsed());
    let seen = SeenBy::default();
    let team = &world.team;
    measure("today", RUNS, || drop(block_on(team.today(&ana(), &seen)).unwrap()));
    measure("journal, the first time", 1, || {
        drop(block_on(team.journal(&ana(), &JournalAsk::default())).unwrap());
    });
    measure("journal, the newest", RUNS, || {
        drop(block_on(team.journal(&ana(), &JournalAsk::default())).unwrap());
    });
    let mut number = 0;
    measure("journal, after someone wrote", RUNS, || {
        number += 1;
        let artifacts = vec![made(&format!("more/{number}"), None, "A short text")];
        world.push(&me, &Push { artifacts, ..nothing(None) }).unwrap();
        drop(block_on(team.journal(&ana(), &JournalAsk::default())).unwrap());
    });
    let nobody = JournalAsk { by: Some("agents/nobody".into()), ..JournalAsk::default() };
    measure("journal of someone who did nothing", RUNS, || {
        assert!(block_on(team.journal(&ana(), &nobody)).unwrap().entries.is_empty());
    });
}

/// Whether runs make a claim of anyone else slower than as many plain tasks do.
#[test]
#[ignore = "a measurement, not a check"]
fn runs() {
    for count in [100, 1_000] {
        let folder = tempfile::tempdir().unwrap();
        let world = in_a_file(&folder);
        chains(&world, count);
        others(&format!("{count} plain chains"), &world);

        let folder = tempfile::tempdir().unwrap();
        let world = in_a_file(&folder);
        let files = Files::open(&folder.path().join("files")).unwrap();
        let read = files.clone();
        let team = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock))
            .with_reader(move |sha256| read.small(sha256));
        let world = common::World { team, ..world };
        offers(&world, &files, count);
        others(&format!("{count} runs"), &world);
        let cold = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock));
        measure(&format!("{count} runs: catch up when a workspace opens"), 1, || {
            block_on(cold.catch_up()).unwrap();
        });
        let mut saw = 0;
        measure(&format!("{count} runs: a yes"), 50, || {
            world.judge(&format!("shop/c{saw}/offer"), 1, Act::Approve);
            saw += 1;
        });
    }
}

const PLAYBOOK: &str = r#"
title = "Sell"
when = "Always"
owner = "people/ana"
[works_on]
notes = "What we know"
offer = "What we offer"
[[steps]]
name = "a"
title = "Ask"
done_when = "We know"
gives = ["notes"]
[[steps]]
name = "b"
title = "Offer"
done_when = "It is there"
after = ["a"]
gives = ["offer"]
needs_yes = true
[[steps]]
name = "c"
title = "Send"
done_when = "They have it"
after = ["b"]
[[steps]]
name = "d"
title = "Look back"
done_when = "We know why"
after = ["c"]
"#;

/// So many runs of four steps, of which the second waits for a yes.
fn offers(world: &common::World<SqliteStore>, files: &Files, count: usize) {
    let kept = files.put(&mut std::io::Cursor::new(PLAYBOOK), None, 1 << 20).unwrap();
    let text = json!({"playbook.toml": {"sha256": kept.sha256, "size": kept.size}});
    let artifact = json!({"_artifact": {"title": "Sell", "body": {"folder": text}}});
    let book = Made { key: key("shop/playbooks/sell"), saw: None, artifact };
    world.push(&ana(), &Push { artifacts: vec![book], ..nothing(None) }).unwrap();
    world.judge("shop/playbooks/sell", 1, Act::Approve);
    let me = agent("writer");
    for n in 0..count {
        let scope = format!("shop/c{n}");
        let works_on = ["notes", "offer"].map(|kind| (kind.into(), key(&format!("{scope}/{kind}"))));
        let start = Start {
            playbook: key("sell"),
            scope: key(&scope),
            works_on: works_on.into(),
            why: String::new(),
        };
        let run = block_on(world.team.start(&ana(), &start)).unwrap();
        for (step, kind) in [("a", "notes"), ("b", "offer")] {
            let held = world.claim_named(&me, &run.tasks[step]).unwrap().held;
            let artifacts = vec![made(&format!("{scope}/{kind}"), None, "A short text")];
            world.push(&me, &Push { artifacts, ..done(&held) }).unwrap();
        }
    }
}

/// Works that follow a page with ten steps, all done by an agent, and a person who has seen none of it.
#[test]
#[ignore = "a measurement, not a check"]
fn news_of_works() {
    for count in [50, 100, 200] {
        let folder = tempfile::tempdir().unwrap();
        let world = in_a_file(&folder);
        let team = &world.team;
        let stands = SetMember { agent: key("agents/builder"), stands: Some(Stands::Team), undo: None };
        block_on(team.set_member(&ana(), &stands)).unwrap();
        let steps: String = (1..=10).map(|n| format!("{n}. The maker writes part {n}.\n")).collect();
        let page = made("handbook/release", None, &format!("- Maker: builder\n\n{steps}"));
        world.push(&ana(), &Push { artifacts: vec![page], ..nothing(None) }).unwrap();
        let page = key("handbook/release");
        let read = ReadSteps { key: page.clone(), saw: None, is_try: false };
        block_on(team.read_steps(&ana(), &read, &Around { people: Vec::new(), links: BTreeMap::default() }))
            .unwrap();
        let yes =
            DecideSteps { key: page.clone(), saw: Version(1), what: Verdict::Approve, text: String::new() };
        block_on(team.decide_steps(&ana(), &yes)).unwrap();
        for n in 0..count {
            let follow = Follow { key: page.clone(), line: format!("Release {n}"), list: None };
            block_on(team.follow(&ana(), &follow)).unwrap();
        }
        for _ in 0..count * 10 {
            let held = world.claim(&agent("builder")).unwrap().held;
            world.push(&agent("builder"), &done(&held)).unwrap();
        }
        let ben = common::who("people/ben", Role::Work, "page");
        let day = |upto| {
            let seen = SeenBy { upto, ..SeenBy::default() };
            block_on(team.today(&ben, &seen)).unwrap()
        };
        let now = day(CommitId::default()).upto;
        let news = day(CommitId::default()).news;
        assert!(news.iter().filter(|one| matches!(one, News::Work { .. })).count() >= count.min(98));
        assert_eq!(day(now).news.len(), 0);
        measure(&format!("Today, {count} works of 10 steps, all seen"), 50, || drop(day(now)));
        measure(&format!("Today, {count} works of 10 steps, all new"), 50, || drop(day(CommitId::default())));
    }
}
