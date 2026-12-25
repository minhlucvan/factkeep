//! Measures the team over one SQLite file. Run it with
//! `cargo test --release -p factkeep-team --test speed -- --ignored --nocapture`.
#![allow(clippy::unwrap_used, reason = "a failure should stop the measurement")]

mod common;

use std::sync::Arc;
use std::time::{Duration, Instant};

use common::{agent, ana, block_on, done, in_a_file, key, made, new};
use factkeep_contract::{Author, Expected, State, Store, Task, Write};
use factkeep_store_sqlite::SqliteStore;
use factkeep_team::Team;
use factkeep_team::shapes::{BoardAsk, ClaimAsk, Push};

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
                parent: None,
                depth: 0,
                after: Vec::new(),
                inputs: Vec::new(),
                reason: None,
                locks: Vec::new(),
                tries: 1,
                asked: 0,
                state: State::Done,
                outputs: vec![common::at(&format!("reports/{part}/{n}"), 1)],
                note: "Finished without any trouble".into(),
            };
            Write { key: key(&format!("sys/tasks/old-{part}/t{n}")), fact: task.fact() }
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
    measure("inbox", RUNS, || drop(block_on(world.team.inbox(&me)).unwrap()));
    measure("board, first page", RUNS, || {
        drop(block_on(world.team.board(&ana(), &BoardAsk::default())).unwrap());
    });
    let far = BoardAsk { after: Some(key("sys/tasks/old-50/t5")), ..BoardAsk::default() };
    measure("board, a page in the middle", RUNS, || drop(block_on(world.team.board(&ana(), &far)).unwrap()));

    let other =
        Arc::new(SqliteStore::open(&folder.path().join("facts.db"), Arc::clone(&world.clock)).unwrap());
    let there = Team::new(other, Arc::clone(&world.clock));
    block_on(there.inbox(&me)).unwrap();
    measure("claim in one program, after another one wrote", RUNS, || {
        world.assign(vec![new("more")]);
        block_on(there.claim(&me, &ClaimAsk::default())).unwrap().unwrap();
    });
}
