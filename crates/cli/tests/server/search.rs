//! What a search over HTTP finds, who finds it, and what still works when the index cannot be used.

use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::client::{Folder, Server, WAIT, commit};
use crate::people_first::{PROGRAMS, slow_page};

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
    let ask = |path: &str| server.get_once(&ana, path);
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

/// Holds the index of a space where it is, and saves a page that it cannot take in. Until this is dropped, each search
/// there is held for a while in the middle of its work.
fn behind(folder: &Folder, space: &str, server: &Server, key: &str) -> rusqlite::Connection {
    save(server, key, "teas/ash", &page("Ash", "leaf"));
    find(server, key, "leaf");
    let writer =
        rusqlite::Connection::open(folder.path.join(format!("workspaces/{space}/index.db"))).unwrap();
    writer.execute_batch("BEGIN IMMEDIATE").unwrap();
    save(server, key, "teas/elm", &page("Elm", "bark"));
    writer
}

/// Waits until the first of many has its answer. If each of them failed, nobody would ever end this.
fn until_one_ended(ended: &AtomicUsize) {
    let end = Instant::now() + WAIT;
    while ended.load(Ordering::SeqCst) == 0 {
        assert!(Instant::now() < end, "nobody got an answer");
        thread::sleep(Duration::from_millis(5));
    }
}

/// How many searches of agents may work at once at the most.
fn most_at_once() -> usize {
    thread::available_parallelism().unwrap().get().saturating_sub(1).max(1)
}

/// A search is held for at least this long while the index is behind. Whoever is answered so soon after the first one was
/// worked on at the same time.
const HELD: Duration = Duration::from_millis(400);
/// How long a quick request may take while searches of programs are held. A held search keeps its place for about half
/// a second, and forty of them stand in the line before a program's search: one that waited for them takes about ten
/// seconds on a four-core computer and about two and a half on a ten-core one. On a busy runner the quick requests
/// alone can take about a second (one Windows run took 1.01 s for a page, one macOS run 412 ms for four requests), so
/// allow 3 s on Windows and 1.5 s elsewhere; HELD remains the window for what is held.
const QUICK: Duration = if cfg!(windows) { Duration::from_millis(3000) } else { Duration::from_millis(1500) };

/// Two spaces ask, because each has a line of its own, and what works at once is counted for all of them together.
/// Scenario: server: Many agents search at once
#[test]
fn fewer_searches_of_agents_work_at_once_than_there_are_cores() {
    /// More than one agent may have at work, and more than the server works on at once.
    const EACH: usize = 40;
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let bob = folder.key("beta", "people/bob", "manage").1;
    let agents = ["acme", "beta"].map(|space| folder.key(space, "agents/scout", "work").1);
    let server = folder.serve();
    let writers = [behind(&folder, "acme", &server, &ana), behind(&folder, "beta", &server, &bob)];

    let search = |key: &str, at: usize| match at % 5 {
        0 => server.get_once(key, "/v1/find?words=bark"),
        1 => server.post(key, "/v1/ask/rows", &json!({"words": "bark"})),
        2 => server.get_once(key, "/api/pages/find?words=bark"),
        3 => server.post(key, "/api/collection", &json!({"words": "bark"})),
        _ => server.get_once(key, "/v1/rows"),
    };
    // Those who wait take no place from what the same agent asks for besides.
    let open = |when: &str| {
        let begun = Instant::now();
        server.with(&agents[0], "GET", "/v1/page?key=teas/ash", b"").is(200);
        assert!(begun.elapsed() < QUICK, "{when}, the page waited for the searches: {:?}", begun.elapsed());
    };
    let ended = AtomicUsize::new(0);
    thread::scope(|scope| {
        let begun = Instant::now();
        let all: Vec<_> = (0..2 * EACH)
            .map(|at| {
                let (agent, ended, search) = (&agents[at % 2], &ended, &search);
                scope.spawn(move || {
                    let answer = search(agent, at);
                    let at = Instant::now();
                    ended.fetch_add(1, Ordering::SeqCst);
                    (answer.status, at)
                })
            })
            .collect();
        thread::sleep(Duration::from_millis(500));
        open("before any search has a place");
        let person = scope.spawn(|| {
            let begun = Instant::now();
            (search(&ana, 0).status, begun.elapsed())
        });
        until_one_ended(&ended);
        open("while some search and others wait");
        // Told that the index is behind, and so before it went on. Join the person while the writers still hold the
        // index: on a slow runner the request could otherwise begin only after the rollback and see an index that
        // had caught up in the meantime.
        let (status, took) = person.join().unwrap();
        let in_time = status == 503 && took < Duration::from_secs(3);
        assert!(in_time, "a person stood in the line of the agents: {status} after {took:?}");
        // Long enough for the next ones to have had their turn.
        thread::sleep(3 * HELD);
        let stopped = Instant::now();
        for writer in writers {
            writer.execute_batch("ROLLBACK").unwrap();
        }
        let ends: Vec<(u16, Instant)> = all.into_iter().map(|one| one.join().unwrap()).collect();
        assert!(ends.iter().all(|(status, _)| [200, 503].contains(status)), "{ends:?}");
        let first = ends.iter().map(|(_, at)| *at).min().unwrap();
        // The index gets as long as for a person, and after that a search is held for a moment only. The first answer
        // cannot come before the index wait; on a slow Windows runner it took 4.7 s, so allow the runner more room
        // there. What holds at once is measured from the first answer, not from the start.
        let took = first - begun;
        let longest = if cfg!(windows) { 7_000 } else { 4_000 };
        assert!((2_000..longest).contains(&took.as_millis()), "the first one was answered after {took:?}");
        let together = ends.iter().filter(|(_, at)| *at < first + HELD).count();
        assert!(together <= most_at_once(), "{together} of {} at once", 2 * EACH);
        // Each place is free again by then, whatever it was taken for.
        let later = ends.iter().filter(|(_, at)| (first + HELD..stopped).contains(at)).count();
        assert!(
            later >= together,
            "only {later} after the first {together}, so some keep their place for long"
        );
    });
    assert_eq!(keys(&find(&server, &agents[0], "bark"), "found"), ["teas/elm"]);
}

/// The index is held, so searches over HTTP keep all places for a while. Only a tool that goes through the same line comes
/// after some of them.
/// Scenario: server: Many agents search over MCP
#[test]
fn a_tool_that_reads_a_whole_space_stands_in_the_line_of_searches() {
    const MANY: usize = 40;
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let agents = ["scout", "writer"].map(|name| folder.key("acme", &format!("agents/{name}"), "work").1);
    let server = folder.serve();
    let writer = behind(&folder, "acme", &server, &ana);
    let ended = AtomicUsize::new(0);
    // How many searches were answered while this tool was at work.
    let meanwhile = |key: &str, tool: &str, given: &Value| {
        let before = ended.load(Ordering::SeqCst);
        server.tool(key, tool, given).unwrap();
        ended.load(Ordering::SeqCst) - before
    };
    let whole =
        [("find", json!({"words": "leaf"})), ("check", json!({})), ("explain", json!({"key": "teas/ash"}))];
    thread::scope(|scope| {
        for _ in 0..MANY {
            scope.spawn(|| {
                let answer = server.get_once(&agents[0], "/v1/find?words=bark");
                assert!([200, 503].contains(&answer.status), "{}", answer.text());
                ended.fetch_add(1, Ordering::SeqCst);
            });
        }
        // Once some have an answer, the others stand in the line.
        until_one_ended(&ended);
        let tools = whole.each_ref().map(|(tool, given)| {
            let (meanwhile, agent) = (&meanwhile, &agents[1]);
            (*tool, scope.spawn(move || meanwhile(agent, tool, given)))
        });
        // What reads single facts, and whatever a person asks, waits for none of them.
        let begun = Instant::now();
        meanwhile(&agents[1], "get", &json!({"keys": ["teas/ash"]}));
        for (tool, given) in &whole {
            meanwhile(&ana, tool, given);
        }
        assert!(begun.elapsed() < QUICK, "it waited for the searches of agents: {:?}", begun.elapsed());
        let first = tools.map(|(tool, one)| (tool, one.join().unwrap()));
        writer.execute_batch("ROLLBACK").unwrap();
        assert!(first.iter().all(|(_, before)| *before > 0), "searches answered before each: {first:?}");
    });
}

/// It reads the history of every fact in a space, so it stands in the same line.
#[test]
fn a_mandate_that_agents_try_stands_in_the_line_of_searches() {
    const MANY: usize = 40;
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let agents = ["scout", "writer"].map(|name| folder.key("acme", &format!("agents/{name}"), "work").1);
    let server = folder.serve();
    let writer = behind(&folder, "acme", &server, &ana);
    let says =
        json!({"covers": {"scope": "teas", "from": ["agents"]}, "until": crate::mandates::in_a_month()});
    let ask = json!({"says": says, "days": 366});
    let ended = AtomicUsize::new(0);
    let meanwhile = |key: &str| {
        let before = ended.load(Ordering::SeqCst);
        server.post(key, "/v1/ask/mandate", &ask).is(200);
        ended.load(Ordering::SeqCst) - before
    };
    thread::scope(|scope| {
        for _ in 0..MANY {
            scope.spawn(|| {
                let answer = server.get_once(&agents[0], "/v1/find?words=bark");
                assert!([200, 503].contains(&answer.status), "{}", answer.text());
                ended.fetch_add(1, Ordering::SeqCst);
            });
        }
        until_one_ended(&ended);
        let of_an_agent = scope.spawn(|| meanwhile(&agents[1]));
        let begun = Instant::now();
        meanwhile(&ana);
        assert!(begun.elapsed() < QUICK, "a person waited for agents: {:?}", begun.elapsed());
        let before = of_an_agent.join().unwrap();
        writer.execute_batch("ROLLBACK").unwrap();
        assert!(before > 0, "it passed all that stood in the line");
    });
}

/// Scenario: server: Many agents search over MCP
#[test]
fn many_agents_over_mcp_do_not_hold_up_another_space() {
    const MANY: usize = 100;
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let bob = folder.key("beta", "people/bob", "manage").1;
    let scout = folder.key("beta", "agents/scout", "work").1;
    let agents: Vec<String> =
        (0..4).map(|at| folder.key("acme", &format!("agents/a{at}"), "work").1).collect();
    let server = folder.serve();
    save(&server, &bob, "teas/oak", &page("Oak", "leaf"));
    // Enough that finding one takes much longer than asking.
    let one = |at: usize| commit(&format!("teas/p{at:04}"), &page("Page", "bark"), "proposed");
    let all: Vec<Value> = (0..1_000).map(one).collect();
    for part in all.chunks(250) {
        let every = |list: &str| part.iter().map(|one| one[list][0].clone()).collect::<Vec<_>>();
        let batch = json!({"writes": every("writes"), "expected": every("expected")});
        server.post(&ana, "/v1/store/commit", &batch).is(200);
    }
    let ended = AtomicUsize::new(0);
    thread::scope(|scope| {
        for at in 0..MANY {
            let (agent, ended, server) = (&agents[at % agents.len()], &ended, &server);
            scope.spawn(move || {
                // One `find` is over too soon to be in the way. This stands in the same line and reads every fact.
                let found = server.tool(agent, "check", &json!({})).unwrap();
                assert_eq!(found["proposed"].as_array().map(Vec::len), Some(1_000), "{found}");
                ended.fetch_add(1, Ordering::SeqCst);
            });
        }
        until_one_ended(&ended);
        let before = ended.load(Ordering::SeqCst);
        let found = server.tool(&scout, "find", &json!({"words": "leaf"})).unwrap();
        let meanwhile = ended.load(Ordering::SeqCst) - before;
        assert_eq!(keys(&found, "facts"), ["teas/oak"]);
        // Those that had a place when it came, and a few that came to their turn while it was at work.
        let most = most_at_once() + most_at_once() / 3;
        assert!(meanwhile <= most, "{meanwhile} of {MANY} of the other space came first, and not {most}");
    });
}

/// Scenario: server: One space has many agents who search
#[test]
fn the_searches_of_one_space_do_not_hold_up_those_of_another() {
    const MANY: usize = 100;
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let bob = folder.key("beta", "people/bob", "manage").1;
    let scout = folder.key("beta", "agents/scout", "work").1;
    let agents: Vec<String> =
        (0..4).map(|at| folder.key("acme", &format!("agents/a{at}"), "work").1).collect();
    let server = folder.serve();
    save(&server, &bob, "teas/oak", &page("Oak", "leaf"));
    assert_eq!(find(&server, &scout, "leaf")["total"], 1);
    let writer = behind(&folder, "acme", &server, &ana);
    let ended = AtomicUsize::new(0);
    thread::scope(|scope| {
        for at in 0..MANY {
            let (agent, ended, server) = (&agents[at % agents.len()], &ended, &server);
            scope.spawn(move || {
                let answer = server.get_once(agent, "/v1/find?words=bark");
                assert!([200, 503].contains(&answer.status), "{}", answer.text());
                ended.fetch_add(1, Ordering::SeqCst);
            });
        }
        // Once some have an answer, the others stand in the line.
        until_one_ended(&ended);
        let before = ended.load(Ordering::SeqCst);
        assert_eq!(find(&server, &scout, "leaf")["total"], 1);
        let meanwhile = ended.load(Ordering::SeqCst) - before;
        writer.execute_batch("ROLLBACK").unwrap();
        // Those that worked when it came, and those that came to their turn beside it.
        assert!(meanwhile <= 2 * most_at_once(), "{meanwhile} of {MANY} of the other space came first");
    });
}

/// Scenario: server: Another space is full of slow requests
#[test]
fn a_search_that_waits_in_its_space_holds_up_no_other_space() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let bob = folder.key("beta", "people/bob", "manage").1;
    let scout = folder.key("beta", "agents/scout", "work").1;
    let slow: Vec<String> = (0..6).map(|at| folder.key("acme", &format!("agents/s{at}"), "work").1).collect();
    let agents: Vec<String> =
        (0..4).map(|at| folder.key("acme", &format!("agents/a{at}"), "work").1).collect();
    let server = folder.serve();
    save(&server, &bob, "teas/oak", &page("Oak", "leaf"));
    assert_eq!(find(&server, &scout, "leaf")["total"], 1);
    let page = slow_page(&server, &ana);
    let ended = AtomicUsize::new(0);
    thread::scope(|scope| {
        // Four times as many as agents may have at work in one space. Each takes a second.
        for at in 0..4 * PROGRAMS {
            let (agent, ended, server) = (&slow[at % slow.len()], &ended, &server);
            scope.spawn(move || {
                server.with(agent, "GET", page, b"").is(200);
                ended.fetch_add(1, Ordering::SeqCst);
            });
        }
        until_one_ended(&ended);
        for at in 0..most_at_once() + 4 {
            let (agent, server) = (&agents[at % agents.len()], &server);
            scope.spawn(move || server.with(agent, "GET", "/v1/find?words=steps", b"").is(200));
        }
        thread::sleep(Duration::from_millis(300));
        let before = ended.load(Ordering::SeqCst);
        assert_eq!(find(&server, &scout, "leaf")["total"], 1);
        let meanwhile = ended.load(Ordering::SeqCst) - before;
        assert!(meanwhile < PROGRAMS, "{meanwhile} slow requests of the other space came first");
    });
}
