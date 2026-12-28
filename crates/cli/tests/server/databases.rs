//! `factkeep edge`, from a server that runs to a database in one file.

use std::process::Stdio;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::client::{contains, everything};
use crate::commands::{err, text};
use crate::edges::World;

/// Scenario: edge-stores: The first copy
#[test]
fn a_database_is_made_only_after_a_yes() {
    let world = World::with_a_database();
    world.write(&[("shop/spend", json!(1)), ("shop/rent", json!(2)), ("power/price", json!(3))]);
    let asked = world.copy(&[]);
    assert_eq!(asked.status.code(), Some(2));
    let said = err(&asked);
    for word in ["2 facts in `shop`", "acme", "shop.db", "do not hold there", "--yes"] {
        assert!(said.contains(word), "{word} is not in: {said}");
    }
    assert_eq!(everything(&world.place), []);

    let said = text(&world.copy(&["--yes"]));
    assert!(said.contains("Copied 1 commit of `shop`"), "{said}");
    world.assert_same();
    // The yes was given. From now on it only goes on.
    world.write(&[("shop/spend", json!(4)), ("shop/rent", json!(5))]);
    world.write(&[("shop/spend", json!(6))]);
    let copied: Value = serde_json::from_str(&text(&world.copy(&["--json"]))).unwrap();
    assert_eq!(copied["commits"], 2);
    world.assert_same();
    let check = String::from_utf8(world.at_the_edge(&["check"]).stdout).unwrap();
    assert!(check.starts_with("This is a copy of `shop` from the workspace acme"), "{check}");
}

/// Scenario: edge-stores: Only a key to read
/// Scenario: edge-stores: Keys stay out
#[test]
fn a_database_needs_and_holds_no_more_than_a_key_to_read() {
    let world = World::with_a_database();
    world.write(&[("shop/page", json!("one"))]);
    let decide = json!({"key": "shop/page", "saw": 1, "act": "approve"});
    world.server.post(&world.ana, "/v1/team/review", &decide).is(200);
    let before = world.last_commit();
    let output = world.copy(&["--yes"]);
    assert!(output.status.success(), "{}", err(&output));
    world.assert_same();
    assert_eq!(world.last_commit(), before);
    for bytes in [output.stdout, output.stderr]
        .into_iter()
        .chain(everything(&world.place).into_iter().map(|one| one.1))
    {
        assert!(!contains(&bytes, &world.reader));
    }
}

/// Scenario: edge-stores: The copy is stopped halfway
#[test]
fn a_killed_copy_into_a_database_goes_on() {
    const COMMITS: u64 = 150;
    let world = World::with_a_database();
    for turn in 0..COMMITS {
        let new = format!("shop/new/{turn}");
        world.write(&[("shop/pair", json!(turn)), ("shop/other", json!(turn)), (&new, json!(turn))]);
    }
    // How far it is, or 0 if there is nothing yet.
    let reached = || {
        let found = world.at_the_edge(&["get", "sys/edge", "--json"]);
        let found: Value = serde_json::from_slice(&found.stdout).unwrap_or_default();
        found["facts"][0]["fact"]["value"]["_edge"]["commit"].as_u64().unwrap_or(0)
    };
    let mut halfway = 0;
    for turn in 0..=200_u64 {
        assert!(turn < 200, "it does not go on: {}", reached());
        let mut copy = world.command(&["--yes"]).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        // A little longer each time, so that it comes to its end on a slow computer too.
        let end = Instant::now() + Duration::from_millis(20 + turn * 7);
        while Instant::now() < end && copy.try_wait().unwrap().is_none() {
            thread::sleep(Duration::from_millis(1));
        }
        if copy.try_wait().unwrap().is_some_and(|ended| ended.success()) {
            break;
        }
        copy.kill().ok();
        copy.wait().unwrap();
        halfway += u32::from((1..COMMITS).contains(&reached()));
    }
    assert!(halfway > 2, "it was killed only {halfway} times in the middle");
    assert!(text(&world.copy(&[])).contains(&format!("goes up to commit {COMMITS}")));
    world.assert_same();
}

/// Scenario: edge-stores: Someone writes at the edge
#[test]
fn a_write_into_the_database_stops_the_copy() {
    let world = World::with_a_database();
    world.write(&[("shop/spend", json!(1))]);
    text(&world.copy(&["--yes"]));
    text(&world.at_the_edge(&["set", "shop/spend", "--saw", "1", "--value", "7"]));
    world.write(&[("shop/spend", json!(2))]);
    let before = text(&world.at_the_edge(&["history", "shop/spend"]));
    let stopped = world.copy(&["--json"]);
    assert_eq!(stopped.status.code(), Some(2));
    let problem: Value = serde_json::from_str(&err(&stopped)).unwrap();
    assert_eq!(problem["code"], "foreign_commit");
    let said = problem["message"].as_str().unwrap();
    assert!(said.contains("commit 2") && said.contains("`shop/spend`") && !said.contains("git"), "{said}");
    assert_eq!(text(&world.at_the_edge(&["history", "shop/spend"])), before);
}

/// Scenario: edge-stores: The place already holds something else
#[test]
fn a_wrong_file_is_left_as_it_was() {
    let world = World::with_a_database();
    world.write(&[("shop/spend", json!(1))]);
    let refused = |more: &[&str], words: &[&str]| {
        let before = everything(&world.place);
        let output = world.copy(more);
        assert_eq!(output.status.code(), Some(2));
        for word in words {
            assert!(err(&output).contains(word), "{word} is not in: {}", err(&output));
        }
        assert_eq!(everything(&world.place), before);
    };
    refused(&["--yes", "--push"], &["--push", "Git", "leave it out"]);
    std::fs::write(world.place.join("shop.db"), "my own words").unwrap();
    refused(&["--yes"], &["not a Factkeep store"]);
    std::fs::remove_file(world.place.join("shop.db")).unwrap();
    text(&world.at_the_edge(&["init"]));
    text(&world.at_the_edge(&["add", "mine", "--value", "1", "--kind", "asserted"]));
    refused(&["--yes"], &["`mine`", "an empty place"]);
    std::fs::remove_dir_all(&world.place).unwrap();
    let output = world.copy(&["--yes"]);
    assert!(err(&output).contains("there is no folder"), "{}", err(&output));
}
