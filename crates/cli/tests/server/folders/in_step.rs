//! Whether a page of a folder outside is the same as its file, by the last round that ended.

use std::io::{BufReader, Read, Write as _};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;

use factkeep_team::files::Hash;

use super::*;
use crate::actions::act;
use crate::client::commit;
use crate::reads::look;

const HOUR: i64 = 60 * 60 * 1000;

impl World {
    /// A space with these pages of the folder, and a program from before, which tells of no round.
    fn old(names: &[&str]) -> Self {
        let world = Self::new(&[]);
        world.save("notes/some.md", "text");
        world.suggest(&["notes=notes"]);
        world.decide("approve", 1);
        names.iter().for_each(|name| world.bring(name, None, "one"));
        world
    }

    /// The program of the folder writes a page, and says which file it is.
    fn bring(&self, name: &str, saw: Option<u64>, text: &str) {
        let sha256 = Hash::of(text.as_bytes()).to_string();
        let from = json!({"folder": RULE, "path": format!("notes/{name}.md"), "sha256": sha256});
        let value = json!({"_artifact": {"title": name, "body": {"markdown": text}, "from_file": from}});
        let mut ask = commit(&format!("notes/{name}"), &value, "proposed");
        ask["expected"][0]["version"] = json!(saw);
        // Another page can have stood here before.
        ask["writes"][0]["anew"] = saw.is_none().into();
        self.server.post(&self.admin, "/v1/store/commit", &ask).is(200);
    }

    fn last(&self) -> u64 {
        let ask = json!({"after": 0, "limit": 1});
        self.server.post(&self.admin, "/v1/store/changed", &ask).is(200).json()["last"].as_u64().unwrap()
    }

    /// Tells that a round ended which had read all that there is until now.
    fn tell(&self, apart: &[&str]) -> Answer {
        self.told(&self.admin, RULE, 1, self.last(), apart)
    }

    fn told(&self, who: &str, folder: &str, rule: u64, upto: u64, apart: &[&str]) -> Answer {
        let ask = json!({"folder": folder, "rule": rule, "upto": upto, "apart": apart});
        act(&self.server, who, "folder.round", &ask)
    }

    /// The same with pages whose files have the approved text, and with those whose files have a text without a yes.
    fn tell_all(&self, apart: &[&str], kept_back: &[&str], not_approved: &[&str]) -> Answer {
        let ask = json!({
            "folder": RULE, "rule": 1, "upto": self.last(), "apart": apart, "kept_back": kept_back,
            "not_approved": not_approved,
        });
        act(&self.server, &self.admin, "folder.round", &ask)
    }

    fn says(&self, key: &str, saw: u64, act: &str) {
        let said = json!({"key": key, "saw": saw, "act": act, "text": "I have read it"});
        self.server.post(&self.ana, "/v1/team/review", &said).is(200);
    }

    /// The page of text, with what it says of the last round.
    fn open(&self, key: &str) -> Value {
        self.whole(key)["text"].clone()
    }

    /// What the server calls this page where it keeps what a round said.
    fn name(&self, key: &str) -> String {
        self.whole(key)["id"].as_str().unwrap().to_lowercase()
    }

    fn whole(&self, key: &str) -> Value {
        look(&self.server, &self.ana, &format!("page?key={key}")).is(200).json()
    }

    /// What the page says of the last round: `null`, `same`, `kept_back`, `not_approved`, `apart` or `changed`.
    fn is(&self, key: &str) -> Value {
        self.open(key)["round"]["is"].clone()
    }

    fn go(&self, from: &str, to: &str) {
        let page = self.page(from);
        let mut ask = commit(to, &page["fact"]["value"], "proposed");
        ask["writes"][0]["fact"] = page["fact"].clone();
        ask["writes"][0]["from"] = from.into();
        ask["expected"] = json!([{"key": from, "version": page["version"]}, {"key": to, "version": null}]);
        self.server.post(&self.ana, "/v1/store/commit", &ask).is(200);
    }

    fn keys(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(self.folder.path.join("keys.db")).unwrap()
    }
}

/// Scenario: folder-sync: A page is in step
/// Scenario: folder-sync: One file is not the same
/// Scenario: folder-sync: An old program
/// Scenario: folder-sync: A page of a closed place
#[test]
fn a_page_says_whether_it_is_in_step() {
    let world = World::old(&["a", "b"]);
    world
        .server
        .write(
            &world.admin,
            "notes/own",
            &json!({"_artifact": {"title": "Own", "body": {"markdown": "x"}}}),
            "proposed",
        )
        .is(200);
    // Nobody told of a round, so nothing is said.
    assert_eq!(world.open("notes/a").get("round"), None);

    let before = world.last();
    world.tell(&["notes/b"]).is(200);
    assert_eq!(world.last(), before, "a round is no fact");
    let (a, b) = (world.open("notes/a"), world.open("notes/b"));
    assert_eq!((&a["round"]["is"], &b["round"]["is"]), (&json!("same"), &json!("apart")));
    // When it was looked at stands there always, and nothing of any other page does.
    for page in [&a, &b] {
        let round = page["round"].as_object().unwrap();
        assert_eq!(round.keys().collect::<Vec<_>>(), ["at", "is"], "{round:?}");
        assert!(round["at"].is_string() || round["at"].is_i64(), "{round:?}");
    }
    let whole = world.whole("notes/a").to_string();
    assert!(!whole.contains("notes/b"), "{whole}");
    // A page that is no file has no word about it.
    assert_eq!(world.open("notes/own").get("round"), None);

    // The next round says something else, and one that names nothing that is there says nothing.
    world.tell(&["notes/a", "notes/none"]).is(200);
    assert_eq!((world.is("notes/a"), world.is("notes/b")), (json!("apart"), json!("same")));
    // An older version was not compared with anything.
    world.bring("a", Some(1), "two");
    world.tell(&[]).is(200);
    let older = look(&world.server, &world.ana, "page?key=notes/a&version=1").is(200).json()["text"].clone();
    assert_eq!((older.get("round"), world.is("notes/a")), (None, json!("same")));
}

/// Scenario: folder-sync: A change waits
/// Scenario: folder-sync: A file has a text that nobody approved
/// Scenario: folder-sync: A page of a closed place waits
#[test]
fn a_page_says_that_its_file_has_the_approved_text() {
    let world = World::old(&["a", "b", "c", "d"]);
    let all =
        [("notes/a", "apart"), ("notes/b", "kept_back"), ("notes/c", "not_approved"), ("notes/d", "same")];
    world.tell_all(&["notes/a"], &["notes/b"], &["notes/c"]).is(200);
    for (key, is) in all {
        assert_eq!(world.is(key), is, "{key}");
    }
    // Nothing on one page says that another one waits, and someone of another space hears of none.
    let whole = world.whole("notes/d").to_string();
    for word in ["notes/a", "notes/b", "notes/c", "kept_back", "not_approved"] {
        assert!(!whole.contains(word), "{word}: {whole}");
    }
    let stranger = world.folder.key("beta", "people/bo", "approve").1;
    look(&world.server, &stranger, "page?key=notes/b").refused(404, "unknown_name");
    let reader = world.folder.key("acme", "agents/reader", "read").1;
    let ask = json!({"folder": RULE, "rule": 1, "upto": world.last(), "apart": [], "kept_back": ["notes/d"]});
    act(&world.server, &reader, "folder.round", &ask).refused(404, "not_found");
    assert_eq!(world.is("notes/d"), "same");

    // An answer after the round changes what the file should have, and the page does not have to change for it.
    world.says("notes/b", 1, "approve");
    world.says("notes/c", 1, "refuse");
    assert_eq!((world.is("notes/b"), world.is("notes/c")), (json!("changed"), json!("changed")));
    assert_eq!((world.is("notes/a"), world.is("notes/d")), (json!("apart"), json!("same")));
    world.tell_all(&[], &["notes/c"], &[]).is(200);
    assert_eq!((world.is("notes/b"), world.is("notes/c")), (json!("same"), json!("kept_back")));

    // A page that moves takes it along only until the next round, as for every other word.
    world.edit("notes/c", "newer");
    assert_eq!(world.is("notes/c"), "changed");
}

/// Scenario: folder-sync: An older program tells of a round
#[test]
fn an_older_program_says_nothing_of_what_waits() {
    let world = World::old(&["a"]);
    world.says("notes/a", 1, "approve");
    world.bring("a", Some(1), "two");
    // It wrote the text that waits, so for it both are the same. That is all it can say.
    world.tell(&[]).is(200);
    assert_eq!(world.is("notes/a"), "same");
}

/// Scenario: folder-sync: A change waits
#[test]
fn all_three_lists_together_name_no_more_than_a_thousand() {
    let world = World::old(&["a"]);
    let names = |from: usize, to: usize| (from..to).map(|n| format!("notes/{n}")).collect::<Vec<_>>();
    let ask = |last: usize| {
        json!({
            "folder": RULE, "rule": 1, "upto": world.last(), "apart": names(0, 400), "kept_back": names(400, 800),
            "not_approved": names(800, last),
        })
    };
    act(&world.server, &world.admin, "folder.round", &ask(1001)).refused(400, "invalid");
    act(&world.server, &world.admin, "folder.round", &ask(1000)).is(200);
}

/// A real folder, a real program, and what a person reads in both places.
///
/// Scenario: folder-sync: A change waits
/// Scenario: folder-sync: A file has a text that nobody approved
#[test]
fn the_command_and_the_page_say_what_the_file_has() {
    let world = World::agreed(&[("notes/price.md", "91"), ("notes/other.md", "91")]);
    world.sync();
    world.says("notes/price", 1, "approve");
    world.says("notes/other", 1, "approve");
    assert_eq!(world.sync()["written"], json!([]));
    assert_eq!((world.is("notes/price"), world.is("notes/other")), (json!("same"), json!("same")));

    world.edit("notes/price", "61");
    world.save("notes/other.md", "81");
    let round = world.sync();
    assert_eq!((&round["written"], &round["sent"]), (&json!([]), &json!(["notes/other.md"])));
    assert_eq!((world.file("notes/price.md"), world.file("notes/other.md")), ("91".into(), "81".into()));
    let price = json!([{"path": "notes/price.md", "key": "notes/price"}]);
    let other = json!([{"path": "notes/other.md", "key": "notes/other"}]);
    for said in [round, world.keeper.json(&["folder", "status", "shop"])] {
        assert_eq!((&said["kept_back"], &said["not_approved"], &said["waits"]), (&price, &other, &json!([])));
    }
    let words = text(&world.keeper.run(&["folder", "status", "shop"]));
    let of = |title: &str, path: &str| words.contains(&format!("{title}:\n  {path}\n"));
    assert!(
        of(
            "These files have the approved text, and a newer one waits for a yes or got a no",
            "notes/price.md (page notes/price)"
        ),
        "{words}"
    );
    assert!(
        of("These files have a text that nobody approved", "notes/other.md (page notes/other)"),
        "{words}"
    );
    assert!(!words.contains("Look at these"), "{words}");
    assert_eq!(
        (world.is("notes/price"), world.is("notes/other")),
        (json!("kept_back"), json!("not_approved"))
    );

    world.says("notes/price", 2, "refuse");
    world.says("notes/other", 2, "approve");
    assert_eq!(world.is("notes/price"), "changed");
    world.sync();
    assert_eq!((world.is("notes/price"), world.is("notes/other")), (json!("kept_back"), json!("same")));
    assert_eq!(world.file("notes/price.md"), "91");
}

/// Scenario: folder-sync: The page changed after the round
#[test]
fn a_page_that_changed_later_says_so() {
    let world = World::old(&["a", "b"]);
    world.tell(&["notes/b"]).is(200);
    world.edit("notes/a", "from the space");
    world.edit("notes/b", "from the space");
    assert_eq!((world.is("notes/a"), world.is("notes/b")), (json!("changed"), json!("changed")));
    world.tell(&[]).is(200);
    assert_eq!((world.is("notes/a"), world.is("notes/b")), (json!("same"), json!("same")));
    // What the program wrote after the round it told of was in no round that ended.
    world.bring("a", Some(2), "half");
    assert_eq!(world.is("notes/a"), "changed");
    // A round can read up to a commit and then write itself. That one it knows.
    world.told(&world.admin, RULE, 1, world.last() - 1, &[]).is(200);
    assert_eq!(world.is("notes/a"), "same");
}

/// Scenario: folder-sync: A page that was apart moves
/// Scenario: folder-sync: Another page comes to the address
#[test]
fn a_page_that_was_apart_moves() {
    let world = World::old(&["a", "b", "c"]);
    world.tell(&["notes/a"]).is(200);
    world.go("notes/a", "notes/deep/a");
    assert_eq!(world.is("notes/deep/a"), "changed");
    // Another page takes the address. It never was in a round, and it is not told what the other one was.
    world.bring("a", None, "a new one");
    assert_eq!(world.is("notes/a"), "changed");

    // The program had read up to here, and the page moves while it tells. The address means the one that stood there.
    let upto = world.last();
    world.go("notes/b", "notes/deep/b");
    world.bring("b", None, "another");
    world.told(&world.admin, RULE, 1, upto, &["notes/b"]).is(200);
    assert_eq!(world.is("notes/deep/b"), "changed");
    let kept: String = world.keys().query_row("SELECT apart FROM rounds", [], |row| row.get(0)).unwrap();
    assert!(kept.contains(&world.name("notes/deep/b")) && !kept.contains(&world.name("notes/b")), "{kept}");
    // The next round has read the move.
    world.tell(&["notes/deep/b"]).is(200);
    assert_eq!((world.is("notes/deep/b"), world.is("notes/b")), (json!("apart"), json!("same")));
    // An address that a page has left names nothing.
    world.go("notes/c", "notes/deep/c");
    world.tell(&["notes/c"]).is(200);
    assert_eq!(world.is("notes/deep/c"), "same");
}

/// Scenario: folder-sync: A page that the round made waits already
#[test]
fn a_page_that_the_round_made_is_apart() {
    let world = World::old(&["a"]);
    let upto = world.last();
    world.bring("new", None, "one");
    // Someone else makes one at the same moment. The program never saw it.
    world
        .server
        .write(
            &world.admin,
            "notes/own",
            &json!({"_artifact": {"title": "Own", "body": {"markdown": "x"}}}),
            "proposed",
        )
        .is(200);
    world.told(&world.admin, RULE, 1, upto, &["notes/new", "notes/own"]).is(200);
    assert_eq!((world.is("notes/new"), world.is("notes/a")), (json!("apart"), json!("same")));
    let kept: String = world.keys().query_row("SELECT apart FROM rounds", [], |row| row.get(0)).unwrap();
    assert!(kept.contains(&world.name("notes/new")) && !kept.contains(&world.name("notes/own")), "{kept}");
}

/// Scenario: folder-sync: Somebody else tells of a round
#[test]
fn nobody_else_tells_of_a_round() {
    let world = World::old(&["a"]);
    let key = |space: &str, name: &str, role: &str| world.folder.key(space, name, role).1;
    let upto = world.last();
    let none = world.told(&world.admin, "sys/folders/none", 1, upto, &[]);
    none.refused(404, "not_found");
    let words = none.json()["message"].as_str().unwrap().replace("none", "shop");
    let others = [
        world.ana.clone(),
        key("acme", "people/admin", "work"),
        key("acme", "agents/other", "work"),
        key("acme", "agents/reader", "read"),
        // The same name, and a key that may write nothing.
        key("acme", "agents/admin", "read"),
        key("beta", "agents/admin", "work"),
    ];
    for who in &others {
        let answer = world.told(who, RULE, 1, 1, &[]);
        answer.refused(404, "not_found");
        assert_eq!(answer.json()["message"].as_str().unwrap(), words);
    }
    // Another version of the rule than the one that counts, and a place that is no folder.
    world.told(&world.admin, RULE, 2, upto, &[]).refused(404, "not_found");
    world.told(&world.admin, "notes/a", 1, upto, &[]).refused(404, "not_found");
    assert_eq!(world.is("notes/a"), Value::Null, "none of them changed a page");

    // It read something that is not there yet, or names more than one can.
    world.told(&world.admin, RULE, 1, upto + 1, &[]).refused(400, "invalid");
    let many: Vec<String> = (0..1001).map(|n| format!("notes/{n}")).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    world.told(&world.admin, RULE, 1, upto, &many).refused(400, "invalid");
    world.told(&world.admin, RULE, 1, upto, &many[1..]).is(200);

    // The folder goes to another login. The one from before is as good as nobody.
    world.tell(&[]).is(200);
    let mut rule = world.page(RULE)["fact"]["value"].clone();
    rule["_folder"]["kept_by"] = json!("agents/other");
    world.write(&world.admin, RULE, &rule, "proposed").is(200);
    assert_eq!(world.is("notes/a"), "same", "the new rule does not count yet");
    world.decide("approve", 2);
    assert_eq!(world.is("notes/a"), Value::Null, "nobody looked with this rule");
    let upto = world.last();
    let before = world.told(&world.admin, RULE, 2, upto, &[]);
    before.refused(404, "not_found");
    assert_eq!(before.json()["message"].as_str().unwrap(), words);
    world.told(&others[2], RULE, 2, upto, &[]).is(200);
    assert_eq!(world.is("notes/a"), "same");
}

/// Scenario: folder-sync: Nobody runs the program any more
#[test]
fn a_folder_that_was_not_heard_from_is_silent() {
    let world = World::old(&["a", "b"]);
    world.tell(&["notes/b"]).is(200);
    let earlier = |by: i64| {
        world.keys().execute("UPDATE rounds SET at = at - ?1", [by]).unwrap();
    };
    earlier(HOUR - 60_000);
    assert_eq!(world.open("notes/a")["round"].get("silent"), None);
    earlier(120_000);
    let round = world.open("notes/a")["round"].clone();
    assert_eq!((&round["silent"], &round["is"]), (&json!(true), &json!("same")), "{round}");
    world.tell(&[]).is(200);
    assert_eq!(world.open("notes/a")["round"].get("silent"), None);
}

/// Too many to name, a page outside the parts, and one in the trash.
///
/// Scenario: folder-sync: One file is not the same
#[test]
fn what_nobody_knows_is_not_said() {
    let world = World::old(&["a"]);
    let ask = json!({"folder": RULE, "rule": 1, "upto": world.last(), "apart": [], "cut": true});
    act(&world.server, &world.admin, "folder.round", &ask).is(200);
    assert_eq!(world.is("notes/a"), Value::Null);
    // The rule names this file no more, so no round looks at it.
    let from = json!({"folder": RULE, "path": "tips/x.md", "sha256": "0".repeat(64)});
    let value = json!({"_artifact": {"title": "x", "body": {"markdown": "x"}, "from_file": from}});
    world.server.write(&world.admin, "tips/x", &value, "proposed").is(200);
    world.tell(&[]).is(200);
    assert_eq!((world.is("notes/a"), world.is("tips/x")), (json!("same"), Value::Null));
    world.tell(&["tips/x"]).is(200);
    assert_eq!(world.is("tips/x"), "apart");
    act(&world.server, &world.ana, "page.trash", &json!({"key": "notes/a", "saw": 1})).is(200);
    world.tell(&[]).is(200);
    assert_eq!(world.is("notes/a"), Value::Null);
}

/// Scenario: folder-sync: A round does not end
/// Scenario: folder-sync: A page is in step
#[test]
fn only_a_round_that_ended_is_told() {
    let world = World::agreed(&[("notes/a.md", "one"), ("notes/b.md", "two")]);
    // A page that was there before, so that there is something to look at.
    world.keeper.json(&["folder", "status", "shop", world.company.to_str().unwrap()]);
    let rounds =
        || -> i64 { world.keys().query_row("SELECT count(*) FROM rounds", [], |row| row.get(0)).unwrap() };
    assert_eq!(rounds(), 0, "it only tried");
    world.keeper.json(&["folder", "sync", "shop", "--dry-run"]);
    assert_eq!(rounds(), 0, "it only tried");
    world.sync();
    assert_eq!((world.is("notes/a"), world.is("notes/b")), (json!("same"), json!("same")));

    // An idle round writes nothing into the ledger, and is told all the same.
    let (before, at) = (world.last(), world.open("notes/a")["round"]["at"].clone());
    sleep(Duration::from_millis(5));
    world.sync();
    assert_eq!(world.last(), before);
    let later = world.open("notes/a")["round"]["at"].clone();
    assert_ne!(later, at);

    // Both sides change, and the page says so. What cannot be read ends the round before its end.
    world.save("notes/a.md", "from the folder");
    world.edit("notes/a", "from the space");
    assert_eq!(world.is("notes/a"), "changed");
    world.decide("refuse", 1);
    world.keeper.refused_in(&world.keeper.work, &["folder", "sync", "shop"]);
    world.decide("approve", 1);
    assert_eq!((world.is("notes/a"), &world.open("notes/a")["round"]["at"]), (json!("changed"), &later));
    world.sync();
    assert_eq!((world.is("notes/a"), world.is("notes/b")), (json!("apart"), json!("same")));
}

/// What stands between a program and a server, and what it does to the requests that tell of a round.
struct Way {
    address: String,
    /// How many there were.
    told: Arc<Mutex<usize>>,
}

impl Way {
    fn to(server: &Server, change: fn(&str) -> String) -> Self {
        let (listener, to) = (TcpListener::bind("127.0.0.1:0").unwrap(), server.address.clone());
        let address = listener.local_addr().unwrap().to_string();
        let told = Arc::new(Mutex::new(0));
        let count = Arc::clone(&told);
        thread::spawn(move || {
            for stream in listener.incoming() {
                let mut from = BufReader::new(stream.unwrap());
                let (mut head, mut length) = (String::new(), 0);
                while !head.ends_with("\r\n\r\n") {
                    let at = head.len();
                    if from.read_line(&mut head).unwrap_or(0) == 0 {
                        break;
                    }
                    let line = head[at..].to_ascii_lowercase();
                    length = line
                        .strip_prefix("content-length:")
                        .map_or(length, |text| text.trim().parse().unwrap());
                }
                if head.is_empty() {
                    continue;
                }
                let mut body = vec![0; length];
                from.read_exact(&mut body).unwrap();
                if head.contains("/do/folder.round ") {
                    *count.lock().unwrap() += 1;
                    head = change(&head);
                }
                let head = head.replacen("\r\n", "\r\nConnection: close\r\n", 1);
                let mut there = TcpStream::connect(&to).unwrap();
                there.write_all(&[head.as_bytes(), &body].concat()).unwrap();
                std::io::copy(&mut there, from.get_mut()).ok();
            }
        });
        Self { address, told }
    }

    fn count(&self) -> usize {
        *self.told.lock().unwrap()
    }
}

/// A program that watches through this way, until it did three rounds that found something and two that did not.
fn watched(change: fn(&str) -> String) -> (usize, usize, String, Value) {
    let world = World::agreed(&[("notes/a.md", "one")]);
    let way = Way::to(&world.server, change);
    let keeper = Someone::logged_in_at(&way.address, &world.admin);
    let company = world.company.to_str().unwrap();
    let mut command = keeper.command(&keeper.work, &["folder", "sync", "shop", company, "--watch"]);
    let mut child = command.stdout(Stdio::null()).stderr(Stdio::piped()).spawn().unwrap();
    wait_until("the first round", || world.page("notes/a") != Value::Null);
    for text in ["two", "three"] {
        sleep(Duration::from_secs(1));
        world.save("notes/a.md", text);
        wait_until("the file is sent", || world.text_of("notes/a") == text);
    }
    sleep(Duration::from_secs(1));
    let busy = way.count();
    sleep(Duration::from_secs(11));
    child.kill().unwrap();
    child.wait().unwrap();
    let mut said = String::new();
    child.stderr.take().unwrap().read_to_string(&mut said).unwrap();
    (busy, way.count(), said, world.is("notes/a"))
}

/// It tells at once if something is other than before, and an idle folder is quiet.
///
/// Scenario: folder-sync: A page is in step
#[test]
fn a_program_that_watches_tells_what_is_new() {
    let (busy, idle, said, is) = watched(str::to_owned);
    assert_eq!((busy, idle, &*said, is), (3, 3, "", json!("same")));
}

/// Scenario: folder-sync: An old program
#[test]
fn an_old_server_is_asked_once() {
    let (busy, idle, said, is) = watched(|head| head.replace("folder.round", "folder.unheard"));
    assert_eq!((busy, idle, &*said, is), (1, 1, "", Value::Null));
}

/// The round is good all the same, and it is said once.
///
/// Scenario: folder-sync: A round does not end
#[test]
fn a_round_that_nobody_hears_of_is_still_good() {
    let (busy, idle, said, is) = watched(|head| head.replace("Bearer fk_", "Bearer fk-"));
    assert!(busy >= 3 && idle > busy, "it tries again: {busy} and {idle}");
    assert_eq!((said.lines().count(), is), (1, Value::Null), "{said}");
    assert!(said.contains("the round is good all the same"), "{said}");
}
