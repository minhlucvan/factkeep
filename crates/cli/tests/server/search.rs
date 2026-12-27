//! What a search over HTTP finds, who finds it, and what still works when the index cannot be used.

use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::client::{Folder, Server, commit};

fn page(title: &str, text: &str) -> Value {
    json!({"_artifact": {"title": title, "body": {"markdown": text}}})
}

fn save(server: &Server, key: &str, name: &str, value: &Value) {
    server.post(key, "/v1/store/commit", &commit(name, value, "proposed")).is(200);
}

fn look(server: &Server, key: &str, path: &str) -> Value {
    server.ask("GET", path, &[("Authorization", &format!("Bearer {key}"))], b"").is(200).json()
}

fn find(server: &Server, key: &str, words: &str) -> Value {
    let words: String = words.bytes().map(|byte| format!("%{byte:02x}")).collect();
    look(server, key, &format!("/v1/find?words={words}"))
}

fn keys(told: &Value, list: &str) -> Vec<String> {
    told[list].as_array().unwrap().iter().map(|one| one["key"].as_str().unwrap().to_owned()).collect()
}

/// The keys of all groups of a table.
fn rows(told: &Value) -> Vec<String> {
    told["groups"].as_array().unwrap().iter().flat_map(|group| keys(group, "rows")).collect()
}

/// Scenario: saved-index: Another space uses the same words
/// Scenario: saved-index: A draft waits
#[test]
fn whoever_may_not_see_a_page_finds_neither_it_nor_its_words_nor_a_count() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let bob = folder.key("beta", "people/bob", "manage").1;
    let agent = folder.key("acme", "agents/scout", "work").1;
    let server = folder.serve();
    let hidden = page("Zebrawood", "Rarewordish text\n\n[[Oak]]");
    // The same title in both spaces, and the rare word only in the other one.
    save(&server, &ana, "teas/oak", &page("Oak", "A tree"));
    save(&server, &bob, "teas/oak", &page("Oak", "A tree"));
    save(&server, &bob, "teas/zebra", &hidden);
    // What an agent hands in waits as a draft for a yes.
    let task = json!({"name": "write", "title": "Write", "goal": "Write it", "for": "agents/scout", "needs_yes": true});
    server.tool(&ana, "assign", &json!({"tasks": [task]})).unwrap();
    let held = server.tool(&agent, "claim", &json!({})).unwrap()["held"].clone();
    let document = json!({"key": "teas/draft", "title": "Zebrawood", "markdown": "Rarewordish text"});
    let push = json!({"held": held, "note": "x", "done": true, "documents": [document]});
    let pushed = server.tool(&agent, "push", &push).unwrap();
    assert_eq!(pushed["drafts"][0]["place"], "teas/draft", "{pushed}");
    // In the trash.
    let mut thrown = hidden.clone();
    thrown["_artifact"]["trashed"] = true.into();
    save(&server, &ana, "teas/thrown", &thrown);

    for words in ["zebrawood", "rarewordish", "ewordis", "zebra", "oak rarewordish"] {
        let told = find(&server, &ana, words);
        assert_eq!(
            (&told["found"], &told["total"], &told["complete"]),
            (&json!([]), &json!(0), &json!(true))
        );
        assert!(!told.to_string().to_lowercase().contains("zebra"), "{told}");
        let table = look(&server, &ana, &format!("/v1/rows?words={}", words.replace(' ', "%20")));
        assert_eq!((rows(&table), &table["total"]), (vec![], &json!(0)), "{table}");
    }
    assert_eq!(find(&server, &ana, "oak")["total"], 1);
    let places = look(&server, &ana, "/v1/pages");
    assert_eq!(places["places"][0]["below"], 1, "{places}");
    // Whoever may see it finds it.
    assert_eq!(keys(&find(&server, &bob, "ewordis"), "found"), ["teas/zebra"]);
    assert_eq!(rows(&look(&server, &bob, "/v1/rows?words=ewordis")), ["teas/zebra"]);
}

/// Scenario: page-search: A name has signs in it
/// Scenario: page-search: A very common part
/// Scenario: page-search: There is only a sign
#[test]
fn an_answer_names_what_did_not_count() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    save(&server, &ana, "signs/plus", &page("C++", "Cats"));
    save(&server, &ana, "signs/sharp", &page("C#", "Keys"));
    let many: Vec<String> = (0..300).map(|at| format!("x{at}kost")).collect();
    save(&server, &ana, "signs/many", &page("Many", &many.join(" ")));

    let told = find(&server, &ana, "C++ #");
    assert_eq!(keys(&told, "found"), ["signs/sharp", "signs/plus"], "{told}");
    assert_eq!((&told["left_out"], &told["complete"]), (&json!("#+"), &json!(true)));
    let table = look(&server, &ana, "/v1/rows?words=C%2b%2b");
    assert_eq!((rows(&table).len(), &table["left_out"]), (2, &json!("+")), "{table}");

    let told = find(&server, &ana, "kost");
    assert_eq!((keys(&told, "found"), &told["complete"]), (vec!["signs/many".into()], &json!(false)));
    assert_eq!(told["common"], true, "{told}");
    let table = look(&server, &ana, "/v1/rows?words=kost");
    assert_eq!((&table["common"], &table["complete"]), (&json!(true), &json!(false)), "{table}");

    // Only signs are a question to which nothing fits. Without a word a table has every page.
    let table = look(&server, &ana, "/v1/rows?words=%2b");
    assert_eq!((rows(&table), &table["left_out"]), (vec![], &json!("+")), "{table}");
    assert_eq!(rows(&look(&server, &ana, "/v1/rows?words=%20")).len(), 3);
    let told = find(&server, &ana, "keys");
    assert!(told.get("left_out").is_none() && told.get("common").is_none(), "{told}");
}

/// Scenario: page-search: Someone types without accents
/// Scenario: page-search: Two signs in a sentence
/// Scenario: page-search: An approved page and a draft of an agent
#[test]
fn a_table_and_a_search_find_the_same() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    save(&server, &ana, "trips/one", &page("Đường đi", "A trip to A\u{30a}ngstrom"));
    save(&server, &ana, "trips/two", &page("Đường về", "東京都の会議室"));
    let approve = json!({"key": "trips/two", "saw": 1, "act": "approve"});
    server.post(&ana, "/v1/team/review", &approve).is(200);
    for (words, found) in [
        ("duong", &["trips/two", "trips/one"][..]),
        ("ångström", &["trips/one"]),
        ("会議", &["trips/two"]),
        ("議会", &[]),
        ("duong trip", &["trips/two", "trips/one"]),
    ] {
        assert_eq!(keys(&find(&server, &ana, words), "found"), found, "{words}");
        let ask = json!({"words": words});
        let mut table = rows(&server.post(&ana, "/v1/ask/rows", &ask).is(200).json());
        table.sort();
        let mut found = found.to_vec();
        found.sort_unstable();
        assert_eq!(table, found, "{words}");
    }
}

/// Scenario: saved-index: Someone deletes the file
#[test]
fn without_the_file_every_list_is_the_same() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    for at in 0..20 {
        save(&server, &ana, &format!("teas/t{at}"), &page(&format!("Tea {}", at % 7), "leaf"));
    }
    let all = |server: &Server| {
        ["/v1/find?words=leaf", "/v1/pages?in=teas", "/v1/trash", "/v1/rows"]
            .map(|path| look(server, &ana, path))
    };
    let before = all(&server);
    drop(server);
    let file = folder.path.join("workspaces/acme/index.db");
    assert!(file.is_file(), "no index was saved");
    let server = folder.serve();
    assert_eq!(all(&server), before, "after a start");
    assert_eq!(
        *server.log.lock().unwrap().iter().find(|line| line.contains("index")).unwrap_or(&String::new()),
        ""
    );
    drop(server);
    for end in ["", "-wal", "-shm"] {
        let _ = fs::remove_file(folder.path.join(format!("workspaces/acme/index.db{end}")));
    }
    assert_eq!(all(&folder.serve()), before, "after it was deleted");
}

/// Scenario: saved-index: The disk refuses the index
/// Scenario: saved-index: A large space is built
#[test]
fn pages_open_and_are_saved_without_an_index() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    save(&server, &ana, "teas/ash", &page("Ash", "---\nrank: 1\n---\n\nSee [[Elm]]\n"));
    drop(server);
    // Something stands in its place that the server must not take away.
    let place = folder.path.join("workspaces/acme/index.db");
    for end in ["", "-wal", "-shm"] {
        let _ = fs::remove_file(folder.path.join(format!("workspaces/acme/index.db{end}")));
    }
    fs::create_dir(&place).unwrap();
    fs::write(place.join("mine.txt"), "mine").unwrap();
    let server = folder.serve();
    let header = format!("Bearer {ana}");
    let ask = |path: &str| server.ask("GET", path, &[("Authorization", &header)], b"");
    for path in ["/v1/find?words=see", "/v1/pages", "/v1/trash", "/v1/rows"] {
        let answer = ask(path);
        answer.refused(503, "behind");
        assert!(answer.header("retry-after").is_some() && !answer.text().contains("index.db"), "{path}");
        // Also for those who do not wait, because someone waited in vain before.
        assert!(answer.text().contains("cannot be read now"), "{}", answer.text());
    }
    let opened = ask("/v1/page?key=teas/ash").is(200).json();
    assert_eq!(
        (&opened["text"]["title"], &opened["text"]["links_unknown"]),
        (&json!("Ash"), &json!(true)),
        "{opened}"
    );
    let nowhere = ask("/v1/page?key=teas/nowhere");
    nowhere.refused(404, "unknown_name");
    assert!(!nowhere.text().contains("nothing here has a name like it"), "{}", nowhere.text());
    let mark = server.post(&ana, "/v1/ask/news", &json!({})).is(200).json()["mark"].clone();
    save(&server, &ana, "teas/elm", &page("Elm", "A tree"));
    let log = server.log.lock().unwrap().join("\n");
    assert!(log.contains("workspace acme: the index cannot"), "{log}");
    // Whoever heard of the save now would look for it in vain.
    let news = |mark: &Value| server.post(&ana, "/v1/ask/news", &json!({"from": mark})).is(200).json();
    let told = news(&mark);
    assert_eq!((&told["events"], &told["mark"]), (&json!([]), &mark));
    assert!(place.join("mine.txt").is_file());

    fs::remove_dir_all(&place).unwrap();
    // Whoever asks makes it try again. By itself it does so every 15 seconds.
    let end = Instant::now() + Duration::from_secs(8);
    while ask("/v1/find?words=tree").status != 200 {
        assert!(Instant::now() < end, "it does not try again");
        thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(keys(&find(&server, &ana, "tree"), "found"), ["teas/elm"]);
    assert_eq!(news(&mark)["events"][0]["pages"][0]["key"], "teas/elm");
    let opened = ask("/v1/page?key=teas/ash").is(200).json();
    assert_eq!(opened["text"]["links"]["[[Elm]]"]["to"], "teas/elm", "{opened}");
    assert!(opened["text"].get("links_unknown").is_none(), "{opened}");
}

/// Each search is held for two seconds here, because the index cannot take in what was saved. So whoever is answered in
/// the first moment was worked on at the same time.
/// Scenario: server: Many agents search at once
#[test]
fn fewer_searches_of_agents_work_at_once_than_there_are_cores() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let agents: Vec<String> =
        (0..4).map(|at| folder.key("acme", &format!("agents/a{at}"), "work").1).collect();
    let server = folder.serve();
    save(&server, &ana, "teas/ash", &page("Ash", "leaf"));
    find(&server, &ana, "leaf");
    let writer = rusqlite::Connection::open(folder.path.join("workspaces/acme/index.db")).unwrap();
    writer.execute_batch("BEGIN IMMEDIATE").unwrap();
    save(&server, &ana, "teas/elm", &page("Elm", "bark"));

    let cores = thread::available_parallelism().unwrap().get();
    // More than the server works on at once, on any computer on which this can be seen.
    let many = (2 * cores).min(24);
    let ended = AtomicUsize::new(0);
    let search = |key: &str, at: usize| match at % 5 {
        0 => server.with(key, "GET", "/v1/find?words=bark", b""),
        1 => server.post(key, "/v1/ask/rows", &json!({"words": "bark"})),
        2 => server.with(key, "GET", "/api/pages/find?words=bark", b""),
        3 => server.post(key, "/api/collection", &json!({"words": "bark"})),
        _ => server.with(key, "GET", "/v1/rows", b""),
    };
    thread::scope(|scope| {
        let begun = Instant::now();
        let all: Vec<_> = (0..many)
            .map(|at| {
                let (agent, ended, search) = (&agents[at % agents.len()], &ended, &search);
                scope.spawn(move || {
                    let answer = search(agent, at);
                    ended.fetch_add(1, Ordering::SeqCst);
                    answer.status
                })
            })
            .collect();
        thread::sleep(Duration::from_millis(500));
        // The others still get their turn, and so does a person who searches.
        server.with(&agents[0], "GET", "/v1/page?key=teas/ash", b"").is(200);
        assert_eq!(ended.load(Ordering::SeqCst), 0, "the page came after a search");
        let person = Instant::now();
        search(&ana, 0).refused(503, "behind");
        assert!(person.elapsed() < Duration::from_millis(3_000), "a person stood in the line of the agents");
        while begun.elapsed() < Duration::from_millis(3_000) {
            thread::sleep(Duration::from_millis(10));
        }
        let first = ended.load(Ordering::SeqCst);
        assert!(first > 0 && first <= cores.saturating_sub(1).max(1), "{first} of {many} on {cores} cores");
        writer.execute_batch("ROLLBACK").unwrap();
        for one in all {
            let status = one.join().unwrap();
            assert!([200, 503].contains(&status), "{status}");
        }
    });
    assert_eq!(keys(&find(&server, &agents[0], "bark"), "found"), ["teas/elm"]);
}
