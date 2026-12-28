//! Several commands on one store in memory, which the real program would forget between commands.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::path::Path;
use std::sync::Arc;

use clap::Parser;
use factkeep_app::{Address, AnyStore, Facts, View};
use factkeep_contract::{Clock, Timestamp};
use serde_json::{Value, json};

use crate::args::Cli;
use crate::problem::Problem;
use crate::{Said, run, show};

const HANOI: i32 = 7 * 60;

fn moment(text: &str) -> Timestamp {
    text.parse().unwrap()
}

fn facts() -> Facts {
    let clock: Clock = Arc::new(|| "2026-03-01T12:00:00Z".parse().unwrap());
    let address = Address::parse("memory://", Path::new(".")).unwrap();
    Facts::new(AnyStore::open(&address, clock.clone()).unwrap(), clock)
}

/// Types a command, with `'` around words that belong together.
fn typed(facts: &Facts, line: &str) -> Result<Said, factkeep_app::Error> {
    let mut words = vec!["factkeep".to_owned()];
    for (index, part) in line.split('\'').enumerate() {
        if index % 2 == 1 {
            words.push(part.to_owned());
        } else {
            words.extend(part.split_whitespace().map(str::to_owned));
        }
    }
    run::execute(facts, Cli::try_parse_from(words).unwrap().command, HANOI, None)
}

fn said(facts: &Facts, line: &str) -> Said {
    typed(facts, line).unwrap_or_else(|error| panic!("{line}: {error}"))
}

fn fact(facts: &Facts, key: &str) -> Value {
    said(facts, &format!("get {key}")).json["facts"][0].clone()
}

#[test]
fn a_whole_day_of_work() {
    let facts = facts();
    said(
        &facts,
        "add spend --value 100 --kind observed --status supported --source ledger --quote 'EUR 100'",
    );
    said(&facts, "add pace --value 50 --kind derived --status supported --rests-on spend");
    assert!(typed(&facts, "set spend --saw 1 --value 120").is_err(), "its quote says 100");
    said(&facts, "set spend --saw 1 --value 120 --text '- first line' --source ledger --quote 'EUR 120'");
    let spend = fact(&facts, "spend");
    assert_eq!((&spend["version"], &spend["fact"]["value"]), (&json!(2), &json!(120)));
    assert_eq!(spend["fact"]["evidence"], json!([{"source": "ledger", "quote": "EUR 120"}]));
    assert_eq!(spend["fact"]["text"], "- first line");

    let checked = said(&facts, "check");
    assert!(checked.found_problems);
    assert!(checked.text.contains("pace") && checked.text.contains("spend"), "{}", checked.text);
    let explained = said(&facts, "explain pace").text;
    assert!(explained.contains("100") && explained.contains("ledger"), "{explained}");

    said(&facts, "link pace spend");
    assert!(!said(&facts, "check").found_problems);
    said(&facts, "mv spend costs/spend");
    assert!(!said(&facts, "check").found_problems);
    let pace = fact(&facts, "pace");
    assert_eq!(
        (&pace["version"], &pace["fact"]["rests_on"]),
        (&json!(2), &json!([{"key": "spend", "version": 2}]))
    );
    let found = said(&facts, "find LEDGER --scope costs");
    assert_eq!(found.json["total"], 1);
    assert_eq!(said(&facts, "history spend").json["versions"].as_array().unwrap().len(), 2);
    said(&facts, "set pace --saw 2 --due 2026-03-10 --clear rests-on --source counted");
    assert_eq!(said(&facts, "due").json["findings"], json!([]));
    assert_eq!(said(&facts, "due --within 14").json["findings"][0]["key"], "pace");
    assert!(typed(&facts, "set pace --saw 3").is_err(), "a set without fields is a mistake");
    assert!(typed(&facts, "set pace --saw 3 --due 2026-03-10 --clear due").is_err());
    assert!(typed(&facts, "set pace --saw 3 --quote words").is_err());
    assert!(typed(&facts, "build").is_err());
}

/// Scenario: command-line: A set is refused
#[test]
fn a_refused_set_shows_the_current_fact() {
    let facts = facts();
    said(&facts, "add spend --value 100 --kind observed");
    said(&facts, "set spend --saw 1 --value 125");
    let report = Problem::from(typed(&facts, "set spend --saw 1 --value 130").unwrap_err());
    let text = show::failure(&report);
    assert!(text.contains("version 2") && text.contains("125"), "{text}");
    let json: Value = serde_json::from_str(&show::json(&json!(report))).unwrap();
    assert_eq!((&json["code"], &json["current"]["version"]), (&json!("conflict"), &json!(2)));
}

/// Scenario: command-line: A script checks the facts
#[test]
fn a_check_finds_only_what_needs_attention() {
    let facts = facts();
    said(&facts, "add spend --value 1 --kind asserted --status supported");
    assert!(!said(&facts, "check").found_problems);
    said(&facts, "add open --value 1 --kind asserted");
    assert!(said(&facts, "check").found_problems);
    assert!(!said(&facts, "check spend").found_problems);
}

/// Scenario: command-line: Stored text holds control characters
#[test]
fn stored_text_cannot_command_a_terminal() {
    let nasty = "red\u{1b}[31m\u{9b}2J \u{202e}back\u{7}\r\nerror: fake";
    let facts = facts();
    let batch = json!([{"key": "note", "set": {
        "value": nasty, "kind": "asserted", "text": nasty, "evidence": [{"source": nasty, "quote": nasty}],
    }}]);
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), batch.to_string()).unwrap();
    said(&facts, &format!("apply '{}'", file.path().display()));

    let safe = |text: &str| {
        !text.chars().any(|c| (c.is_control() && c != '\n') || ('\u{202a}'..='\u{202e}').contains(&c))
    };
    for line in ["get note", "find", "history note", "explain note"] {
        let answer = said(&facts, line);
        assert!(safe(&answer.text), "{:?}", answer.text);
        assert!(!answer.text.lines().any(|line| line.starts_with("error")), "{}", answer.text);
        let printed = show::json(&answer.json);
        assert!(safe(&printed), "{printed:?}");
        assert_eq!(serde_json::from_str::<Value>(&printed).unwrap(), answer.json);
    }
    let taken = Problem::from(typed(&facts, "add note --value 1 --kind asserted").unwrap_err());
    assert!(safe(&show::failure(&taken)));
}

/// Scenario: command-line: A day is given
#[test]
fn a_day_counts_in_the_offset_of_the_project() {
    let facts = facts();
    said(
        &facts,
        "add spend --value 1 --kind observed --public 2026-12-25 --due 2026-12-25T09:30:00+07:00 \
         --valid-from 2026-12-25 --valid-until 2026-12-25",
    );
    let fact = &fact(&facts, "spend")["fact"];
    assert_eq!(fact["public_at"], "2026-12-25T16:59:59.999Z");
    assert_eq!(fact["due"], "2026-12-25T02:30:00Z");
    assert_eq!(fact["valid"], json!({"from": "2026-12-24T17:00:00Z", "until": "2026-12-25T16:59:59.999Z"}));
    assert!(typed(&facts, "set spend --saw 1 --due tomorrow").is_err());
}

#[test]
fn past_views_answer_and_refuse_to_write() {
    let facts = facts();
    said(&facts, "add spend --value 1 --kind observed");
    let past = facts.at(View::AsOf(moment("2026-02-01T00:00:00Z"))).unwrap();
    assert_eq!(said(&past, "find").json["total"], 0);
    assert!(typed(&past, "get spend").is_err());
    for line in ["add new --value 1 --kind observed", "mv spend costs", "build", "link spend new"] {
        assert_eq!(typed(&past, line).unwrap_err().report().code, "past_view", "{line}");
    }
}

#[test]
fn a_part_of_a_long_answer_says_how_to_go_on() {
    let facts = facts();
    for name in ["a", "b", "c"] {
        said(&facts, &format!("add {name} --value 1 --kind asserted"));
    }
    let part = said(&facts, "find --limit 2");
    assert_eq!(part.json["next"], "b");
    assert!(part.text.contains("--after b"), "{}", part.text);
    assert_eq!(said(&facts, "find --limit 2 --after b").json["facts"][0]["key"], "c");
}
