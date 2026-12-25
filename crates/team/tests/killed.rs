//! Several programs work on one file, and some are killed in the middle.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::path::Path;
use std::process::{Child, Command};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use common::{after, ana, block_on, done, key, made, new, who};
use factkeep_contract::{At, Clock, Dependency, State, Store, Task, Timestamp, Version};
use factkeep_store_sqlite::SqliteStore;
use factkeep_team::shapes::{Assign, ClaimAsk, Push, Role};
use factkeep_team::{Error, Team};
use serde_json::json;

const CHAINS: usize = 20;
const PROGRAMS: usize = 6;

fn open(folder: &Path, minutes_ahead: i64) -> (Arc<SqliteStore>, Team<SqliteStore>) {
    let clock: Clock = Arc::new(move || {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis();
        Timestamp::from_millis(i64::try_from(now).unwrap() + minutes_ahead * 60_000).unwrap()
    });
    let store = Arc::new(SqliteStore::open(&folder.join("facts.db"), Arc::clone(&clock)).unwrap());
    (Arc::clone(&store), Team::new(store, clock))
}

fn start(folder: &Path, number: usize, minutes_ahead: i64) -> Child {
    Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "one_program", "--ignored", "--quiet"])
        .env("TEAM_FOLDER", folder)
        .env("TEAM_INSTANCE", format!("{minutes_ahead}-{number}"))
        .env("TEAM_AHEAD", minutes_ahead.to_string())
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap()
}

/// What each program does: it claims, adds one to a count that all share, writes a part, and finishes.
#[test]
#[ignore = "started by the other test"]
fn one_program() {
    let Ok(folder) = std::env::var("TEAM_FOLDER") else { return };
    let ahead = std::env::var("TEAM_AHEAD").unwrap().parse().unwrap();
    let (store, team) = open(Path::new(&folder), ahead);
    let me = who("agents/worker", Role::Work, &std::env::var("TEAM_INSTANCE").unwrap());
    let mut quiet = 0;
    while quiet < 20 {
        let Some(claimed) = block_on(team.claim(&me, &ClaimAsk::default())).unwrap() else {
            quiet += 1;
            std::thread::sleep(Duration::from_millis(20));
            continue;
        };
        quiet = 0;
        loop {
            let count = block_on(store.get_many(&[key("count")], At::Latest)).unwrap().remove(0).unwrap();
            let next = count.fact.value.as_u64().unwrap() + 1;
            std::thread::sleep(Duration::from_millis(3));
            let name = claimed.held.task.as_str().replace("sys/tasks/", "parts/");
            let push = Push {
                artifacts: vec![made(&name, None, "part")],
                facts: vec![json!({"key": "count", "saw": count.version, "set": {"value": next}})],
                ..done(&claimed.held)
            };
            match block_on(team.push(&me, &push)) {
                Err(Error::Conflict(_)) => {}
                pushed => break drop(pushed.unwrap()),
            }
        }
    }
}

/// Scenario: agent-tasks: Programs are killed
#[test]
fn nothing_is_lost_or_done_twice() {
    let folder = tempfile::tempdir().unwrap();
    let (store, team) = open(folder.path(), 0);
    let zero = json!({"key": "count", "set": {"value": 0, "kind": "asserted"}});
    block_on(team.push(&ana(), &Push { facts: vec![zero], ..common::nothing(None) })).unwrap();
    let mut tasks = Vec::new();
    for chain in 0..CHAINS {
        let names = [format!("a{chain}"), format!("b{chain}"), format!("c{chain}")];
        tasks.extend([new(&names[0]), after(&names[1], &[&names[0]]), after(&names[2], &[&names[1]])]);
    }
    let tasks = block_on(team.assign(&ana(), &Assign { tasks, from: None })).unwrap().tasks;
    let read = || -> Vec<Task> {
        let found = block_on(store.get_many(&tasks, At::Latest)).unwrap();
        found.into_iter().map(|record| Task::read(&record.unwrap().fact).unwrap()).collect()
    };

    let mut programs: Vec<Child> = (0..PROGRAMS).map(|number| start(folder.path(), number, 0)).collect();
    let mut killed = programs.split_off(PROGRAMS / 2);
    // Each is killed while it holds a task, or this would prove nothing.
    for (number, child) in killed.iter_mut().enumerate() {
        let instance = format!("0-{}", number + PROGRAMS / 2);
        let holds = |task: &Task| matches!(&task.state, State::Claimed(claim) if claim.instance == instance);
        for _ in 0..10_000 {
            if read().iter().any(holds) {
                break;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        child.kill().unwrap();
        child.wait().unwrap();
    }
    for mut child in programs {
        assert!(child.wait().unwrap().success());
    }
    let left = read().iter().filter(|task| task.state != State::Done).count();
    println!("{left} of {} tasks were left by the {} that were killed", tasks.len(), killed.len());

    // Half an hour later, the claims of the dead have ended.
    for mut child in (0..PROGRAMS).map(|number| start(folder.path(), number, 31)).collect::<Vec<_>>() {
        assert!(child.wait().unwrap().success());
    }
    let all = read();
    assert!(all.iter().all(|task| task.state == State::Done), "a task was lost");
    let counts = block_on(store.history(&[key("count")], At::Latest)).unwrap().remove(0);
    assert_eq!(
        counts.last().unwrap().fact.value,
        json!(tasks.len()),
        "a task was done twice, or a change was lost"
    );
    for (place, task) in all.iter().enumerate() {
        let part = Dependency {
            key: key(&tasks[place].as_str().replace("sys/tasks/", "parts/")),
            version: Version(1),
        };
        assert!(task.outputs.contains(&part));
        assert_eq!(place % 3 > 0, !task.inputs.is_empty(), "each later task got what came before it");
    }
}
