//! What an agent finds over MCP: the same with the index and without it, and all of it from one moment.

use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::client::{Folder, Server, WAIT, commit};

/// Writes facts in one commit. Each has its key, the version that is there now, and what it says.
fn write(server: &Server, key: &str, all: &[(&str, Option<u64>, Value)]) {
    let writes: Vec<Value> = all.iter().map(|(name, _, fact)| json!({"key": name, "fact": fact})).collect();
    let expected: Vec<Value> =
        all.iter().map(|(name, version, _)| json!({"key": name, "version": version})).collect();
    server.post(key, "/v1/store/commit", &json!({"writes": writes, "expected": expected})).is(200);
}

fn fact(value: &Value) -> Value {
    json!({"value": value, "kind": "observed", "status": "supported"})
}

fn page(title: &str, text: &str) -> Value {
    fact(&json!({"_artifact": {"title": title, "body": {"markdown": text}}}))
}

fn keys(found: &Value) -> Vec<&str> {
    found["facts"].as_array().unwrap().iter().map(|one| one["key"].as_str().unwrap()).collect()
}

fn find(server: &Server, key: &str, words: &str) -> Value {
    server.tool(key, "find", &json!({"words": words})).unwrap()
}

/// A space with a little of everything that can change a row.
fn fill(server: &Server, ana: &str) {
    let mut cost = fact(&json!({"monthly_cost": 20, "share": "20%"}));
    cost["evidence"] = json!([{"source": "invoice-7.pdf", "quote": "Total 20"}]);
    let mut total = fact(&json!(40));
    total["rests_on"] = json!([{"key": "costs/tea", "version": 1}]);
    write(
        server,
        ana,
        &[
            ("costs/tea", None, cost.clone()),
            ("costs/total", None, total),
            ("teas/oak", None, page("Oak", "Steep the leaf")),
            ("teas/ash", None, page("Ash", "Café, leaf by leaf")),
            ("notes", None, page("Notes", "leaf")),
        ],
    );
    cost["value"]["monthly_cost"] = json!(25);
    write(server, ana, &[("costs/tea", Some(1), cost)]);
    let yes = json!({"act": "approve", "key": "teas/oak", "saw": 1});
    server.post(ana, "/v1/team/review", &yes).is(200);
    let no = json!({"act": "refuse", "key": "teas/ash", "saw": 1, "text": "The time is wrong."});
    server.post(ana, "/v1/team/review", &no).is(200);
    let mut thrown = page("Notes", "leaf");
    thrown["value"]["_artifact"]["trashed"] = json!(true);
    write(server, ana, &[("notes", Some(1), thrown)]);
}

/// Scenario: saved-index: Any question is asked twice
/// Scenario: saved-index: Words that the page search does not know
/// Scenario: saved-index: A source changes, and not the fact
/// Scenario: saved-index: An agent finds while the index is built
#[test]
fn an_agent_finds_the_same_with_the_index_and_without() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let scout = folder.key("acme", "agents/scout", "work").1;
    let server = folder.serve();
    fill(&server, &ana);
    let mut questions = Vec::new();
    for words in ["", "leaf", "20%", "y_c", "7.p", "e", "cafe leaf", "costs/", "nothing here"] {
        for more in [
            json!({}),
            json!({"scope": "teas"}),
            json!({"scope": "sys"}),
            json!({"by": "ANA", "limit": 1}),
            json!({"after": "costs/total", "limit": 2}),
        ] {
            let mut question = more;
            question["words"] = json!(words);
            questions.push(question);
        }
    }
    let ask = |server: &Server| -> Vec<Value> {
        questions.iter().map(|question| server.tool(&scout, "find", question).unwrap()).collect()
    };
    let with = ask(&server);
    for words in ["20%", "y_c", "7.p"] {
        assert!(keys(&find(&server, &scout, words)).contains(&"costs/tea"), "{words}");
    }
    let total = find(&server, &scout, "costs/total");
    assert!(total["facts"][0].to_string().contains("costs/tea"), "the row names what moved: {total}");
    assert_eq!(keys(&find(&server, &scout, "leaf")), ["teas/ash", "teas/oak"], "the trash is not in it");
    drop(server);

    // A folder where the file should be: this server never has an index.
    let file = folder.path.join("workspaces/acme/index.db");
    for end in ["", "-wal", "-shm"] {
        let _ = fs::remove_file(file.with_file_name(format!("index.db{end}")));
    }
    fs::create_dir(&file).unwrap();
    let server = folder.serve();
    let without = ask(&server);
    server.get_once(&scout, "/v1/find?words=leaf").refused(503, "behind");
    for ((question, with), without) in questions.iter().zip(&with).zip(&without) {
        assert_eq!(with, without, "{question}");
    }
}

/// Scenario: saved-index: Any question is asked twice
#[test]
fn the_index_says_which_facts_fit() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    fill(&server, &ana);
    assert_eq!(keys(&find(&server, &ana, "steep")), ["teas/oak"]);
    // Nobody but this server writes there. A line that says something else shows who answered.
    // A server that has much to do answers the first question before its index is there, and puts it there as one file.
    let file = folder.path.join("workspaces/acme/index.db");
    let change = || {
        let index =
            rusqlite::Connection::open_with_flags(&file, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)?;
        index.busy_timeout(Duration::from_secs(5))?;
        index.execute("UPDATE says SET says = 'zebra' WHERE says LIKE '%steep%'", [])
    };
    let end = Instant::now() + WAIT;
    let changed = loop {
        match change() {
            Ok(changed) if changed > 0 => break changed,
            other => assert!(Instant::now() < end, "the index never came: {other:?}"),
        }
        thread::sleep(Duration::from_millis(20));
    };
    assert_eq!(changed, 1);
    assert_eq!(keys(&find(&server, &ana, "zebra")), ["teas/oak"]);
}

/// Scenario: saved-index: A commit lands during the question
#[test]
fn an_answer_is_of_one_moment_while_others_write() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let scout = folder.key("acme", "agents/scout", "work").1;
    let server = folder.serve();
    // Each commit changes both, and the two words change places.
    let one = |at: u64, turn: u64| {
        let word = if (at + turn).is_multiple_of(2) { "walnut" } else { "birch" };
        (
            ["pair/a", "pair/b"][turn as usize],
            (at > 1).then(|| at - 1),
            fact(&json!({"at": at, "wood": word})),
        )
    };
    let both = |at: u64| [one(at, 0), one(at, 1)];
    write(&server, &ana, &both(1));
    let done = AtomicBool::new(false);
    let mut seen = Vec::new();
    thread::scope(|scope| {
        scope.spawn(|| {
            for at in 2..400 {
                write(&server, &ana, &both(at));
            }
            done.store(true, Ordering::SeqCst);
        });
        let end = Instant::now() + WAIT;
        while !done.load(Ordering::SeqCst) {
            let found = server.tool(&scout, "find", &json!({"scope": "pair"})).unwrap();
            assert_eq!(keys(&found), ["pair/a", "pair/b"], "{found}");
            let at = |place: usize| found["facts"][place]["value"]["at"].as_u64().unwrap();
            assert_eq!(at(0), at(1), "two moments: {found}");
            seen.push(at(0));
            // Whatever says which facts fit must know them as of the same moment as their rows.
            let found = find(&server, &scout, "walnut");
            assert_eq!(keys(&found).len(), 1, "{found}");
            assert_eq!(found["facts"][0]["value"]["wood"], "walnut", "two moments: {found}");
            assert!(Instant::now() < end, "the writer is stuck");
        }
    });
    assert!(seen.is_sorted(), "an answer went back: {seen:?}");
    assert!(seen.first() < seen.last(), "nobody wrote meanwhile: {seen:?}");
    // What was saved before is there.
    server.post(&ana, "/v1/store/commit", &commit("pair/c", &json!("maple"), "proposed")).is(200);
    assert_eq!(keys(&find(&server, &scout, "maple")), ["pair/c"]);
}
