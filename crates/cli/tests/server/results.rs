//! A task that names its results, on every way in.

use std::fs;

use serde_json::json;

use crate::client::Folder;
use crate::commands::both;

const FORM: &str = "one line, `ANSWER: ` and then the number";

/// Scenario: agent-workspace: A result has the wrong name
#[test]
fn a_folder_with_a_wrong_name() {
    for team in both() {
        let task = json!([{"name": "east", "title": "Count the east", "goal": "Count.",
                           "gives": [{"key": "results/east", "form": FORM}]}]);
        team.asks.write("tasks.json", &task.to_string());
        team.asks.json(&["assign", "tasks.json"]);
        let agent = &team.works;
        agent.json(&["pull", "--into", "job"]);
        let job = agent.work.join("job");
        let said = fs::read_to_string(job.join("TASK.md")).unwrap();
        assert!(said.contains(&format!("- `outputs/results/east.md`: {FORM}")), "{said}");

        fs::write(job.join("outputs/east.txt"), "ANSWER: 5\n").unwrap();
        let refused = agent.refused_in(&job, &["push", "--done"]);
        let message = refused["message"].as_str().unwrap();
        for part in ["`outputs/results/east.md`", "`outputs/east.txt`"] {
            assert!(message.contains(part), "{part} is not in {refused}");
        }
        fs::rename(job.join("outputs/east.txt"), job.join("outputs/results/east.txt")).unwrap_err();
        fs::create_dir(job.join("outputs/results")).unwrap();
        fs::rename(job.join("outputs/east.txt"), job.join("outputs/results/east.txt")).unwrap();
        let sent = agent.json_in(&job, &["push", "--done"]);
        assert_eq!(sent["written"], json!([{"key": "results/east", "version": 1}]));
        assert_eq!(sent["finished"], true);
    }
}

/// Scenario: agent-workspace: A result cannot be given
#[test]
fn a_note_says_why() {
    for team in both() {
        let task =
            json!([{"name": "east", "title": "T", "goal": "Count.", "gives": [{"key": "results/east"}]}]);
        team.asks.write("tasks.json", &task.to_string());
        team.asks.json(&["assign", "tasks.json"]);
        let agent = &team.works;
        agent.json(&["pull", "--into", "job"]);
        let why = "No list has results/east";
        agent.json_in(&agent.work.join("job"), &["push", "--done", "--note", why]);
        let line = team.asks.json(&["outbox"])["asked"][0].clone();
        assert_eq!((&line["missing"], &line["note"]), (&json!(["results/east"]), &json!(why)));
        let said = String::from_utf8(team.asks.run(&["outbox"]).stdout).unwrap();
        assert!(said.contains(&format!("it did not give results/east: {why}")), "{said}");
    }
}

/// Scenario: agent-workspace: An agent forgot the minutes
#[test]
fn a_pull_with_other_minutes() {
    for team in both() {
        team.asks.write("tasks.json", r#"[{"name": "a", "title": "A", "goal": "g"}]"#);
        team.asks.json(&["assign", "tasks.json"]);
        let agent = &team.works;
        let first = agent.json(&["pull", "--into", "job"]);
        let job = agent.work.join("job");
        fs::write(job.join("outputs/a.md"), "Half").unwrap();
        let second = agent.json_in(&job, &["pull", "--minutes", "5"]);
        let until = |pulled: &serde_json::Value| pulled["until"].as_str().unwrap().to_owned();
        assert!(until(&second) < until(&first), "{first} {second}");
        let said = String::from_utf8(agent.run_in(&job, &["pull", "--minutes", "5"]).stdout).unwrap();
        assert!(said.contains("You hold it until "), "{said}");
        let task = first["held"]["task"].as_str().unwrap();
        let now = agent.json(&["get", task]).to_string();
        assert!(now.contains(r#""tries":1"#), "{now}");
        assert_eq!(
            agent.json_in(&job, &["push", "--done"])["finished"],
            true,
            "the folder knows the new claim"
        );
    }
}

/// Over MCP each push has a note, so the note must name the result that it speaks of.
#[test]
fn an_agent_without_a_folder() {
    let folder = Folder::new();
    let key = folder.key("acme", "agents/writer", "work").1;
    let ana = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let task = json!({"name": "east", "title": "T", "goal": "g",
                      "gives": [{"key": "results/east", "form": FORM}]});
    server.tool(&ana, "assign", &json!({"tasks": [task]})).unwrap();
    let claimed = server.tool(&key, "claim", &json!({})).unwrap();
    assert_eq!(claimed["gives"], json!([{"key": "results/east", "form": FORM}]));
    assert!(claimed["hand_in"].as_str().unwrap().contains("`gives`"), "{claimed}");
    let document = |name: &str| json!([{"key": name, "title": "East", "markdown": "ANSWER: 5"}]);
    let push = |name: &str| json!({"held": claimed["held"], "documents": document(name), "done": true, "note": "Counted"});
    let refused = server.tool(&key, "push", &push("east")).unwrap_err().to_string();
    assert!(refused.contains("`results/east`"), "{refused}");
    server.tool(&key, "push", &push("results/east")).unwrap();
}
