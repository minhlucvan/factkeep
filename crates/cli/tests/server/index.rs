//! The saved index under a real server that is killed, has no room, or finds the index of another space.

use std::collections::BTreeSet;
use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use serde_json::{Value, json};

use crate::client::{Answer, Folder, Server, WAIT, commit, factkeep, said};

fn page(title: &str, text: &str) -> Value {
    json!({"_artifact": {"title": title, "body": {"markdown": text}}})
}

/// The first answer, also if the lists are behind.
fn ask(server: &Server, key: &str, path: &str) -> Answer {
    server.get_once(key, path)
}

/// What a list says, once it is not prepared any more.
fn soon(server: &Server, key: &str, path: &str) -> Value {
    server.with(key, "GET", path, b"").is(200).json()
}

/// Holds the index of a space where it is, until this is dropped, and saves a page that it cannot take in.
fn held(folder: &Folder, server: &Server, key: &str) -> rusqlite::Connection {
    server.post(key, "/v1/store/commit", &commit("teas/ash", &page("Ash", "leaf"), "proposed")).is(200);
    assert_eq!(soon(server, key, "/v1/find?words=leaf")["total"], 1);
    let writer = rusqlite::Connection::open(file(folder, "acme")).unwrap();
    writer.execute_batch("BEGIN IMMEDIATE").unwrap();
    server.post(key, "/v1/store/commit", &commit("teas/elm", &page("Elm", "leaf"), "proposed")).is(200);
    writer
}

/// The client of these tests does what the answer says, and so does every test that only wants the list.
#[test]
fn a_list_that_is_behind_is_asked_for_again() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    let writer = held(&folder, &server, &ana);
    ask(&server, &ana, "/v1/find?words=leaf").refused(503, "behind");
    // Nothing else is asked again: no other way to ask, and no other answer.
    server.post(&ana, "/v1/ask/rows", &json!({"words": "leaf"})).refused(503, "behind");
    server.with(&ana, "GET", "/v1/page?key=teas/none", b"").is(404);
    thread::scope(|scope| {
        let list = scope.spawn(|| server.with(&ana, "GET", "/v1/find?words=leaf", b""));
        // The server waits for two seconds before it says so.
        thread::sleep(Duration::from_secs(3));
        drop(writer);
        assert_eq!(list.join().unwrap().is(200).json()["total"], 2);
    });
}

/// It must not hide a server whose lists never come.
#[test]
fn a_list_that_never_comes_is_a_failure() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    let _writer = held(&folder, &server, &ana);
    let headers = [("Authorization", &*format!("Bearer {ana}"))];
    let asked = AssertUnwindSafe(|| {
        server.ask_for(Duration::from_secs(1), "GET", "/v1/find?words=leaf", &headers, b"");
    });
    let why = catch_unwind(asked).expect_err("it gave an answer although the list never came");
    let why = why.downcast_ref::<String>().unwrap();
    assert!(
        why.contains("GET /v1/find?words=leaf was behind") && why.contains(r#""code":"behind""#),
        "{why}"
    );
}

/// All that the lists say about these words.
fn all(server: &Server, key: &str) -> Vec<Value> {
    let paths = ["/v1/find?words=leaf", "/v1/pages?in=teas", "/v1/trash", "/v1/rows?limit=200"];
    paths.iter().map(|path| soon(server, key, path)).collect()
}

fn file(folder: &Folder, space: &str) -> PathBuf {
    folder.path.join(format!("workspaces/{space}/index.db"))
}

fn forget(folder: &Folder, space: &str) {
    for end in ["", "-wal", "-shm"] {
        let _ = fs::remove_file(file(folder, space).with_file_name(format!("index.db{end}")));
    }
}

/// Up to which commit the file is, and whether that is all.
fn stands(folder: &Folder) -> Option<(i64, bool)> {
    stands_in(folder, "acme")
}

/// The same for any space. It reads the file, because the server waits for the index before it answers.
pub fn stands_in(folder: &Folder, space: &str) -> Option<(i64, bool)> {
    let index = rusqlite::Connection::open_with_flags(
        file(folder, space),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .ok()?;
    index.query_row("SELECT upto, whole FROM about", [], |row| Ok((row.get(0)?, row.get(1)?))).ok()
}

/// Saves many pages with many different words, a hundred in each commit.
fn fill(server: &Server, key: &str, many: usize, words: usize) {
    let all: Vec<usize> = (0..many).collect();
    for part in all.chunks(100) {
        let one = |at: &usize| {
            let text: String = (0..words).map(|word| format!("w{at}x{word}y ")).collect();
            commit(&format!("teas/p{at}"), &page(&format!("Page {at}"), &format!("leaf {text}")), "proposed")
        };
        let mut whole = json!({"writes": [], "expected": []});
        for one in part.iter().map(one) {
            for list in ["writes", "expected"] {
                whole[list].as_array_mut().unwrap().push(one[list][0].clone());
            }
        }
        server.post(key, "/v1/store/commit", &whole).is(200);
    }
}

fn log(server: &Server) -> String {
    server.log.lock().unwrap().join("\n")
}

/// Sees whether an index is still being written, however long a busy computer takes for that.
struct Goes {
    files: [PathBuf; 2],
    was: Vec<Option<(u64, SystemTime)>>,
    since: Instant,
}

impl Goes {
    fn new(folder: &Folder, space: &str) -> Self {
        // A part is one transaction, and what it has so far stands in the log beside the file.
        let files = ["index.db", "index.db-wal"].map(|name| file(folder, space).with_file_name(name));
        Self { files, was: Vec::new(), since: Instant::now() }
    }

    /// Fails if nothing was written for a long time. What a server writes that failed once is no progress.
    fn look(&mut self, server: &Server) {
        let said = log(server);
        let one = |path: &PathBuf| fs::metadata(path).ok().map(|it| (it.len(), it.modified().unwrap()));
        let now: Vec<_> = self.files.iter().map(one).collect();
        if now != self.was && !said.contains("the index cannot follow") {
            (self.was, self.since) = (now, Instant::now());
        }
        assert!(self.since.elapsed() < WAIT, "nothing was written to the index for {WAIT:?}: {said}");
    }
}

/// Scenario: saved-index: The server is killed while it builds
/// Scenario: saved-index: A large space is built
#[test]
fn a_building_that_was_stopped_goes_on() {
    const MANY: usize = 3_000;
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    fill(&server, &ana, MANY, 60);
    drop(server);
    forget(&folder, "acme");

    let (mut was, mut halves) = (0, 0);
    // Each round takes in one part more, so it ends.
    loop {
        let server = folder.serve();
        // The first one who asks opens the space. A page opens and is saved, however far the lists are.
        ask(&server, &ana, "/v1/page?key=teas/p7").is(200);
        // Beginning with the first, each second round asks nothing more, so that it is not done before anyone looks. The
        // others ask for all else while it builds.
        if halves % 2 == 1 {
            server
                .post(
                    &ana,
                    "/v1/store/commit",
                    &commit(&format!("new/n{was}x{halves}"), &page("New", "bark"), "proposed"),
                )
                .is(200);
            let list = ask(&server, &ana, "/v1/find?words=leaf&limit=1");
            if list.status == 200 {
                assert_eq!(list.json()["total"], MANY, "a list came before all pages were in it");
            } else {
                list.refused(503, "behind");
            }
            // A table comes from the lines in memory, and those are not there before the end either.
            let table = ask(&server, &ana, "/v1/rows?in=teas&limit=1");
            if table.status == 200 {
                assert_eq!(table.json()["total"], MANY, "a table came before all pages were in it");
            } else {
                table.refused(503, "behind");
            }
        }
        // It is killed as soon as it is a little further.
        let mut goes = Goes::new(&folder, "acme");
        let now = loop {
            let now = stands(&folder).unwrap_or((0, false));
            assert!(now.0 >= was, "it began anew: {now:?} after {was}");
            if now.0 > was || now.1 {
                break now;
            }
            goes.look(&server);
            thread::sleep(Duration::from_millis(1));
        };
        let said = log(&server);
        drop(server);
        assert!(!said.contains("built anew"), "{said}");
        if now.1 {
            break;
        }
        (was, halves) = (now.0, halves + 1);
    }
    let server = folder.serve();
    assert_eq!(soon(&server, &ana, "/v1/find?words=leaf&limit=1")["total"], MANY);
    assert!(halves > 0, "it was never stopped halfway");
}

/// Scenario: saved-index: The server is killed while it follows
#[test]
fn whoever_is_killed_again_and_again_says_the_same_as_a_new_one() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let next = AtomicU64::new(0);
    let mut sure = BTreeSet::new();
    for round in 0..6 {
        let mut server = folder.serve();
        let stop = AtomicBool::new(false);
        let (address, saved) = (server.address.clone(), std::sync::Mutex::new(Vec::new()));
        thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    while !stop.load(Ordering::SeqCst) {
                        let at = next.fetch_add(1, Ordering::SeqCst);
                        let mut value = page(&format!("Tea {}", at % 9), "leaf [[Tea 1]]");
                        value["_artifact"]["trashed"] = at.is_multiple_of(5).into();
                        let key = format!("teas/k{at}");
                        // Once it is killed there is no answer, and nobody knows whether the page was saved.
                        let told = saves(&address, &ana, &commit(&key, &value, "proposed"));
                        if told && !at.is_multiple_of(5) {
                            saved.lock().unwrap().push(key);
                        }
                    }
                });
            }
            thread::sleep(Duration::from_millis(250 + 70 * round));
            // A busy computer has saved hardly anything by then, and nothing can get lost that is not there.
            let end = Instant::now() + WAIT;
            while saved.lock().unwrap().len() < 4 && Instant::now() < end {
                thread::sleep(Duration::from_millis(1));
            }
            server.child.kill().unwrap();
            stop.store(true, Ordering::SeqCst);
        });
        drop(server);
        sure.extend(saved.into_inner().unwrap());
        let server = folder.serve();
        let followed = all(&server, &ana);
        let said = log(&server);
        drop(server);
        assert!(!said.contains("built anew"), "{said}");
        forget(&folder, "acme");
        let server = folder.serve();
        assert_eq!(followed, all(&server, &ana), "round {round}");
        let total = usize::try_from(followed[0]["total"].as_u64().unwrap()).unwrap();
        // Four requests may have been under way in each round.
        assert!(
            (sure.len()..=sure.len() + 4 * (round as usize + 1)).contains(&total),
            "{total} of {}",
            sure.len()
        );
    }
    assert!(sure.len() > 20, "hardly anything was saved: {}", sure.len());
}

/// Saves on a server that may be killed meanwhile, and says whether it was done.
fn saves(address: &str, key: &str, body: &Value) -> bool {
    use std::io::{Read as _, Write as _};
    let body = body.to_string();
    let send = || -> std::io::Result<String> {
        let mut stream = std::net::TcpStream::connect(address)?;
        stream.set_read_timeout(Some(WAIT))?;
        write!(
            stream,
            "POST /v1/store/commit HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\nAuthorization: Bearer {key}\r\n\
             Content-Length: {}\r\n\r\n{body}",
            body.len()
        )?;
        let mut told = String::new();
        stream.read_to_string(&mut told)?;
        Ok(told)
    };
    send().is_ok_and(|told| told.starts_with("HTTP/1.1 200"))
}

/// A file may not grow over 8 MB here. The facts stay below that, and the index with all its words does not. For the
/// server it is the same as a disk that takes no more for this file.
/// Scenario: saved-index: The disk refuses the index
#[cfg(unix)]
#[test]
fn without_room_for_the_index_the_rest_goes_on() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    fill(&server, &ana, 1_000, 300);
    drop(server);
    forget(&folder, "acme");
    let whole = factkeep(&["server", "run", folder.text(), "--listen", "127.0.0.1:0"]);
    let mut small = Command::new("bash");
    small
        .args(["-c", r#"trap "" XFSZ; ulimit -f 8192 && exec "$0" "$@""#])
        .arg(whole.get_program())
        .args(whole.get_args());
    let server = Server::run(small);
    ask(&server, &ana, "/v1/page?key=teas/p7").is(200);
    let end = Instant::now() + WAIT;
    while !log(&server).contains("workspace acme: the index cannot") {
        ask(&server, &ana, "/v1/find?words=leaf").refused(503, "behind");
        assert!(Instant::now() < end, "it had room for all: {}", log(&server));
        thread::sleep(Duration::from_millis(50));
    }
    ask(&server, &ana, "/v1/find?words=leaf").refused(503, "behind");
    let new = commit("teas/new", &page("New", "leaf"), "proposed");
    server.post(&ana, "/v1/store/commit", &new).is(200);
    ask(&server, &ana, "/v1/page?key=teas/new").is(200);
    ask(&server, &ana, "/v1/page?key=teas/p7").is(200);
    drop(server);
    // With room again it needs nobody.
    let server = folder.serve();
    let mut goes = Goes::new(&folder, "acme");
    let found = loop {
        let found = ask(&server, &ana, "/v1/find?words=leaf&limit=1");
        if !found.is_behind() {
            break found;
        }
        goes.look(&server);
        thread::sleep(Duration::from_millis(50));
    };
    assert_eq!(found.is(200).json()["total"], 1_001);
}

/// Scenario: saved-index: Two spaces are mixed up
/// Scenario: saved-index: A backup is started
#[test]
fn the_index_of_another_space_says_nothing_here() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let bob = folder.key("beta", "people/bob", "manage").1;
    let server = folder.serve();
    for (key, title) in [(&ana, "Zebrawood"), (&bob, "Oak")] {
        server.post(key, "/v1/store/commit", &commit("teas/one", &page(title, "leaf"), "proposed")).is(200);
        soon(&server, key, "/v1/pages");
    }
    let acme = all(&server, &ana);
    let copy = folder.path.with_file_name("copy");
    said(&["server", "backup", folder.text(), copy.to_str().unwrap()]);
    assert!(!copy.join("workspaces/acme/index.db").exists());
    assert_eq!(all(&Server::start(&copy, &[]), &ana), acme, "the lists of the backup");
    drop(server);

    forget(&folder, "beta");
    // All that a copy of the folder would bring.
    for end in ["", "-wal", "-shm"] {
        let name = format!("index.db{end}");
        let from = file(&folder, "acme").with_file_name(&name);
        if from.exists() {
            fs::copy(from, file(&folder, "beta").with_file_name(&name)).unwrap();
        }
    }
    let server = folder.serve();
    let told = json!(all(&server, &bob)).to_string();
    assert!(told.contains("Oak") && !told.contains("Zebrawood"), "{told}");
    assert_eq!(soon(&server, &bob, "/v1/find?words=zebra")["total"], 0);
    let said = log(&server);
    assert!(said.contains("workspace beta: the index was thrown away"), "{said}");
    assert_eq!(all(&server, &ana), acme);
}

/// Scenario: saved-index: A later fact is in the index
#[test]
fn a_past_view_is_not_asked_of_the_index() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    let new = commit("teas/july", &page("July", "leaf"), "proposed");
    server.post(&ana, "/v1/store/commit", &new).is(200);
    assert_eq!(soon(&server, &ana, "/v1/find?words=july")["total"], 1);
    let june = json!({"time": "2026-06-30T00:00:00Z"});
    let scan = json!({"scope": null, "page": {"after": null, "limit": 10}, "at": june});
    assert_eq!(server.post(&ana, "/v1/store/scan", &scan).is(200).json()["keys"], json!([]));
    let get = json!({"keys": ["teas/july"], "at": june});
    assert_eq!(server.post(&ana, "/v1/store/get", &get).is(200).json()["records"], json!([null]));
    // No list takes a date in silence and answers for today.
    for path in ["/v1/find?words=july", "/v1/pages?in=teas", "/v1/trash?limit=9", "/v1/rows?in=teas"] {
        for date in ["as_of", "public_by", "at"] {
            let answer = ask(&server, &ana, &format!("{path}&{date}=2026-06-30"));
            assert!(
                answer.status == 400 && !answer.text().contains("July"),
                "{path} {date}: {}",
                answer.text()
            );
        }
    }
}
