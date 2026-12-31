//! `factkeep folder`: a folder of a person and a space on a server, kept in step.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::actions::act;
use crate::client::{Answer, Folder, Server, commit, everything, factkeep, said};
use crate::commands::{Someone, err, text};

mod in_step;

const RULE: &str = "sys/folders/shop";

/// A server, an agent that keeps the folder in step, and a person who decides.
pub struct World {
    folder: Folder,
    server: Server,
    ana: String,
    admin: String,
    pub keeper: Someone,
    /// The folder of the company.
    company: PathBuf,
}

impl World {
    fn new(files: &[(&str, &str)]) -> Self {
        let folder = Folder::new();
        let ana = folder.key("acme", "people/ana", "approve").1;
        let admin = folder.key("acme", "agents/admin", "work").1;
        let server = folder.serve();
        let keeper = Someone::logged_in(&server, &admin);
        let company = keeper.work.join("company");
        fs::create_dir(&company).unwrap();
        let world = Self { folder, server, ana, admin, keeper, company };
        files.iter().for_each(|(path, text)| world.save(path, text));
        world
    }

    /// The rule is handed in and approved: `notes` goes to `notes`.
    pub fn agreed(files: &[(&str, &str)]) -> Self {
        let world = Self::new(files);
        world.suggest(&["notes=notes"]);
        world.decide("approve", 1);
        world
    }

    pub fn save(&self, path: &str, text: &str) {
        let path = self.company.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn file(&self, path: &str) -> String {
        fs::read_to_string(self.company.join(path)).unwrap()
    }

    fn suggest(&self, parts: &[&str]) -> Value {
        let mut args = vec!["folder", "suggest", "shop", "company"];
        parts.iter().for_each(|part| args.extend(["--part", part]));
        self.keeper.json(&args)
    }

    /// Ana says it in the way that the page of the server does.
    fn decide(&self, act: &str, version: u64) {
        let said = json!({"key": RULE, "saw": version, "act": act, "text": "I have read it"});
        self.server.post(&self.ana, "/v1/team/review", &said).is(200);
    }

    /// One round. It can end with 1, because something waits for a person.
    fn sync(&self) -> Value {
        self.keeper.json_or_found(&["folder", "sync", "shop"])
    }

    fn page(&self, key: &str) -> Value {
        let answer = self.server.post(&self.admin, "/v1/store/get", &json!({"keys": [key]})).is(200).json();
        answer["records"][0].clone()
    }

    pub fn text_of(&self, key: &str) -> String {
        self.page(key)["fact"]["value"]["_artifact"]["body"]["markdown"].as_str().unwrap().to_owned()
    }

    /// Writes over the newest version, so that nothing is refused because it is old.
    fn write(&self, who: &str, key: &str, value: &Value, status: &str) -> Answer {
        let mut ask = commit(key, value, status);
        ask["expected"][0]["version"] = self.page(key)["version"].clone();
        self.server.post(who, "/v1/store/commit", &ask)
    }

    /// Ana changes the text of a page.
    fn edit(&self, key: &str, text: &str) {
        let mut value = self.page(key)["fact"]["value"].clone();
        value["_artifact"]["body"] = json!({"markdown": text});
        self.write(&self.ana, key, &value, "proposed").is(200);
    }
}

/// Scenario: folder-sync: An agent suggests a rule
#[test]
fn a_folder_comes_into_a_space() {
    let world = World::new(&[("notes/Plan A.md", "one"), ("private/x.md", "MARK"), ("notes/.env", "MARK")]);
    let look = world.keeper.json(&["folder", "look", "company"]);
    assert_eq!(look["parts"][0], json!({"path": "notes", "to": "wiki/notes", "files": 1}));
    assert!(look["held"]["notes/.env"].as_str().unwrap().contains("dot"), "{look}");
    let suggested = world.suggest(&["notes/=notes"]);
    assert_eq!((&suggested["key"], &suggested["version"]), (&json!(RULE), &json!(1)));
    // A person decides in the browser, so whoever suggests can give them the page.
    assert!(suggested["page"].as_str().unwrap().ends_with(&format!("/w/{RULE}")), "{suggested}");

    // Nothing leaves before the yes, and the message says what is needed.
    let refused = world.keeper.refused_in(&world.keeper.work, &["folder", "sync", "shop"]);
    assert_eq!(refused["code"], "not_approved", "{refused}");
    assert!(refused["message"].as_str().unwrap().contains("--saw 1"), "{refused}");
    // An agent cannot say it either.
    let said = json!({"key": RULE, "saw": 1, "act": "approve", "text": "yes"});
    world.server.post(&world.admin, "/v1/team/review", &said).is(403);
    world.decide("approve", 1);

    let round = world.sync();
    assert_eq!(round["sent"], json!(["notes/Plan A.md"]));
    let page = world.page("notes/plan-a");
    assert_eq!(page["by"]["agent"], "agents/admin");
    assert_eq!(page["by"]["person"], Value::Null);
    assert_eq!(page["fact"]["value"]["_artifact"]["from_file"]["path"], "notes/Plan A.md");
    world.edit("notes/plan-a", "two");
    let status = world.keeper.json(&["folder", "status", "shop"]);
    assert_eq!((&status["written"], &status["dry_run"]), (&json!(["notes/Plan A.md"]), &json!(true)));
    assert_eq!(world.file("notes/Plan A.md"), "one");
    assert_eq!(world.sync()["written"], json!(["notes/Plan A.md"]));
    assert_eq!(world.file("notes/Plan A.md"), "two");

    // Nothing else is anywhere on the server.
    let kept = everything(&world.folder.path);
    let has_mark = |bytes: &Vec<u8>| crate::client::contains(bytes, "MARK");
    assert!(!kept.iter().any(|(_, bytes)| has_mark(bytes)));
}

/// Scenario: page-places: Pages that are files outside
#[test]
fn a_place_moves_only_where_its_files_can_follow() {
    let world = World::agreed(&[("notes/a.md", "one"), ("notes/teas/b.md", "two")]);
    world.sync();
    let refused = act(&world.server, &world.ana, "place.move", &json!({"key": "notes", "to": "shop/notes"}));
    refused.refused(400, "invalid");
    assert!(refused.text().contains("its part of the folder"), "{}", refused.text());
    assert_eq!(world.text_of("notes/a"), "one");

    let there = json!({"key": "notes/teas", "to": "notes/old/teas"});
    let went = act(&world.server, &world.ana, "place.move", &there).is(200).json();
    assert_eq!(went["files"], json!(["notes/teas/b.md"]), "{went}");
    world.sync();
    assert_eq!(world.file("notes/old/teas/b.md"), "two");
    assert_eq!(world.text_of("notes/old/teas/b"), "two");
}

/// Only the rule of a folder can be written below `sys`, and only as a suggestion.
#[test]
fn the_rule_is_no_door_to_the_rest() {
    let world = World::new(&[]);
    let rule = json!({"_folder": {"kept_by": "agents/admin", "parts": [{"path": "notes", "to": "notes", "files": 1}]}});
    world.write(&world.admin, RULE, &rule, "proposed").is(200);
    let reader = world.folder.key("acme", "agents/reader", "read").1;
    let into_ours = json!({"_folder": {"kept_by": "agents/admin", "parts": [{"path": "notes", "to": "sys/tasks", "files": 1}]}});
    for (who, key, value, status) in [
        (&world.admin, RULE, &rule, "supported"),
        (&world.admin, RULE, &json!(1), "proposed"),
        (&world.ana, RULE, &json!(1), "proposed"),
        (&world.admin, RULE, &into_ours, "proposed"),
        (&world.admin, "sys/folders", &rule, "proposed"),
        (&world.admin, "sys/folders/shop/more", &rule, "proposed"),
        (&world.admin, "sys/tasks/shop", &rule, "proposed"),
        (&world.admin, "sys/reviews/sys/folders/shop/decision", &rule, "proposed"),
        (&world.ana, "sys/reviews/sys/folders/shop/decision", &rule, "proposed"),
        (&reader, "sys/folders/other", &rule, "proposed"),
    ] {
        let answer = world.write(who, key, value, status);
        assert!([400, 403, 422].contains(&answer.status), "{key} {value} {status}: {}", answer.text());
    }
}

/// Scenario: agent-documents: Office files under a rule that says so
#[test]
fn office_files_come_in_with_a_yes_of_their_own() {
    let world = World::agreed(&[("notes/plan.md", "one")]);
    let book = include_bytes!("../../../office/tests/files/by-openpyxl.xlsx");
    fs::write(world.company.join("notes/may.xlsx"), book).unwrap();
    let held = world.sync()["held"]["notes/may.xlsx"].as_str().unwrap().to_owned();
    assert!(held.contains("factkeep folder suggest --office"), "{held}");

    let suggest = ["folder", "suggest", "shop", "company", "--part", "notes=notes", "--office"];
    let shown = text(&world.keeper.run(&suggest));
    assert!(shown.contains("Excel, Word and PowerPoint files come in too"), "{shown}");
    assert_eq!(world.page(RULE)["fact"]["value"]["_folder"]["office"], true);
    // The yes to the rule of before is no yes to this one.
    assert_eq!(world.sync()["sent"], json!([]));
    world.decide("approve", 2);
    assert_eq!(world.sync()["sent"], json!(["notes/may.xlsx"]));
    let file = &world.page("notes/may.xlsx")["fact"]["value"]["_artifact"]["body"]["file"];
    assert!(file["media"].as_str().unwrap().contains("spreadsheet"), "{file}");

    // Without the word, a rule says nothing of them, as before.
    world.suggest(&["notes=notes"]);
    assert_eq!(world.page(RULE)["fact"]["value"]["_folder"]["office"], Value::Null);
}

/// Scenario: folder-sync: The rule changes
#[test]
fn a_new_part_waits_for_a_yes() {
    let world = World::agreed(&[("notes/a.md", "one"), ("plans/b.md", "MARK")]);
    world.sync();
    world.suggest(&["notes=notes", "plans=plans"]);
    world.save("notes/a.md", "two");
    let round = world.sync();
    assert_eq!((&round["sent"], &round["rule_waiting"]), (&json!(["notes/a.md"]), &json!(2)));
    world.decide("approve", 2);
    assert_eq!(world.sync()["sent"], json!(["plans/b.md"]));
}

/// Only the login that a person approved with the rule keeps the folder in step, and only it says which file a page is.
#[test]
fn another_agent_keeps_nothing() {
    let world = World::new(&[("notes/a.md", "one")]);
    assert_eq!(world.suggest(&["notes=notes"])["rule"]["kept_by"], "agents/admin");
    world.decide("approve", 1);
    world.sync();
    world.save("notes/a.md", "two");
    let writer = world.folder.key("acme", "agents/writer", "work").1;
    let other = Someone::logged_in(&world.server, &writer);
    let company = world.company.to_str().unwrap();
    for act in ["sync", "status"] {
        let refused = other.refused_in(&other.work, &["folder", act, "shop", company]);
        assert_eq!(refused["code"], "no_agent", "{refused}");
        assert!(refused["message"].as_str().unwrap().contains("--as agents/admin"), "{refused}");
    }
    assert_eq!(world.text_of("notes/a"), "one");

    // It can change the text by hand, but not the file that the page belongs to.
    let mut value = world.page("notes/a")["fact"]["value"].clone();
    value["_artifact"]["from_file"]["path"] = json!("notes/b.md");
    let refused = world.write(&writer, "notes/a", &value, "proposed");
    assert!(refused.text().contains("kept_by"), "{}", refused.text());
    assert_eq!(world.sync()["sent"], json!(["notes/a.md"]));
}

/// One computer has a login for two spaces of one server, and each has a folder with the same name.
#[test]
fn a_folder_stays_with_its_space() {
    let folder = Folder::new();
    let server = folder.serve();
    let keeper = Someone::new();
    let spaces = ["acme", "beta"].map(|space| {
        let address = format!("http://{}/s/{space}", server.address);
        let admin = folder.key(space, "agents/admin", "work").1;
        let done = keeper.type_in(&["login", &address], &admin);
        assert!(done.status.success(), "{}", err(&done));
        fs::create_dir_all(keeper.work.join(space).join("notes")).unwrap();
        keeper.write(&format!("{space}/notes/a.md"), &format!("MARK of {space}"));
        (space, address, admin, folder.key(space, "people/ana", "approve").1)
    });
    let [(_, acme, ..), (_, beta, ..)] = &spaces;
    let on = |address: &str, args: &[&str]| {
        keeper.json_or_found(&[&["--store", address, "folder"], args].concat())
    };
    let approve = |address: &str, ana: &str| {
        let place = address.strip_prefix(&format!("http://{}", server.address)).unwrap();
        let said = json!({"key": RULE, "saw": 1, "act": "approve", "text": "yes"});
        server.post(ana, &format!("{place}/v1/team/review"), &said).is(200);
    };
    let page = |admin: &str| {
        let answer = server.post(admin, "/v1/store/get", &json!({"keys": ["notes/a"]})).is(200).json();
        answer["records"][0].clone()
    };
    let text = |space: &str| fs::read_to_string(keeper.work.join(space).join("notes/a.md")).unwrap();

    on(acme, &["suggest", "shop", "acme", "--part", "notes=notes"]);
    approve(acme, &spaces[0].3);
    // The yes of one space says nothing about the other, also for the same folder.
    for args in [&["sync", "shop", "acme"][..], &["sync", "shop"]] {
        keeper.refused_in(&keeper.work, &[&["--store", beta, "folder"], args].concat());
    }
    on(beta, &["suggest", "shop", "beta", "--part", "notes=notes"]);
    let refused = keeper.refused_in(&keeper.work, &["--store", beta, "folder", "sync", "shop"]);
    assert_eq!(refused["code"], "not_approved", "{refused}");
    approve(beta, &spaces[1].3);

    for (space, address, admin, _) in &spaces {
        assert_eq!(on(address, &["sync", "shop"])["sent"], json!(["notes/a.md"]));
        let sent = page(admin);
        assert_eq!(sent["fact"]["value"]["_artifact"]["body"]["markdown"], format!("MARK of {space}"));
    }
    // A change in one space reaches its own folder alone.
    let mut ask = commit("notes/a", &page(&spaces[1].2)["fact"]["value"], "proposed");
    ask["writes"][0]["fact"]["value"]["_artifact"]["body"]["markdown"] = json!("changed in beta");
    ask["expected"][0]["version"] = json!(1);
    server.post(&spaces[1].3, "/v1/store/commit", &ask).is(200);
    assert_eq!(on(acme, &["sync", "shop"])["written"], json!([]));
    assert_eq!((text("acme"), text("beta")), ("MARK of acme".into(), "MARK of beta".into()));
    assert_eq!(on(beta, &["sync", "shop"])["written"], json!(["notes/a.md"]));
    assert_eq!((text("acme"), text("beta")), ("MARK of acme".into(), "changed in beta".into()));
    assert_eq!(page(&spaces[0].2)["version"], 1);

    // The address without a space in it is the same space for this key, so its folder is known there too.
    let plain = format!("http://{}", server.address);
    assert!(keeper.type_in(&["login", &plain], &spaces[0].2).status.success());
    let round = on(&plain, &["status", "shop"]);
    assert_eq!((&round["in_step"], &round["sent"]), (&json!(1), &json!([])), "{round}");
}

/// Scenario: folder-sync: The program holds something back
#[test]
fn a_rule_says_how_much_stays_and_never_its_name() {
    let world = World::new(&[
        ("notes/a.md", "one"),
        ("notes/bank/passwords.txt", "MARK"),
        ("notes/shop-login.md", "token: ghp_0123456789abcdefghijABCDEFGHIJ012345"),
        ("notes/.hidden/plan.md", "MARK"),
        ("notes/.gitignore", "drafts-of-mai\n"),
        ("notes/drafts-of-mai/b.md", "MARK"),
        ("notes/raw/sheet.bin", "a\u{0}b"),
        ("private/.other", "not in a part, so it does not count"),
    ]);
    // What the agent leaves out by hand is its own word, and changes no number.
    let args =
        ["folder", "suggest", "shop", "company", "--part", "notes=notes", "--out", "notes/raw=raw data"];
    let said = world.keeper.json(&args);
    let rule = world.page(RULE)["fact"]["value"]["_folder"].clone();
    let held = json!([
        {"why": "key", "count": 2}, {"why": "hidden", "count": 2}, {"why": "ignored", "count": 1}
    ]);
    assert_eq!(rule["held"], held, "{said}");
    for name in ["bank", "password", "login", "hidden/", "gitignore", "mai", "MARK", "ghp_"] {
        assert!(!rule.to_string().contains(name), "{name}: {rule}");
    }
    // The person on that computer reads the names there.
    let look = world.keeper.json(&["folder", "look", "company"]);
    assert!(look["held"]["notes/bank/passwords.txt"].is_string(), "{look}");

    // Each other reason, and something that has none of its own.
    // Windows refuses `?` in a name. A bidi override is allowed there, and the rule refuses it as well.
    world.save("notes/what\u{202e}.md", "MARK");
    world.save("notes/.factkeep-other.tmp", "MARK");
    world.save("notes/long.md", &"a".repeat(3 * 1024 * 1024));
    #[cfg(unix)]
    std::os::unix::fs::symlink(world.company.join("private"), world.company.join("notes/way-out")).unwrap();
    let rule = world.suggest(&["notes=notes"])["rule"].clone();
    let one = |why: &str| json!({"why": why, "count": 1});
    #[cfg(unix)]
    let more = ["link", "too_large", "no_text", "bad_name", "other"].map(one);
    #[cfg(not(unix))]
    let more = ["too_large", "no_text", "bad_name", "other"].map(one);
    assert_eq!(rule["held"].as_array().unwrap()[3..], more, "{rule}");
    for name in ["what", "\u{202e}", "tmp", "long", "way-out", "sheet"] {
        assert!(!rule.to_string().contains(name), "{name}: {rule}");
    }

    let said = world.keeper.json(&["folder", "suggest", "shop", "company", "--part", "notes/a.md=notes/a"]);
    assert_eq!(said["rule"]["held"], json!([]), "it looked, and there was nothing");
}

/// A version from the folder never names a person, because nobody knows who typed there.
#[test]
fn the_login_of_a_person_keeps_no_folder() {
    let world = World::agreed(&[("notes/a.md", "one")]);
    let person = Someone::new().with("FACTKEEP_KEY", &world.ana);
    let store = format!("http://{}", world.server.address);
    let company = world.company.to_str().unwrap();
    let refused = person.refused_in(&person.work, &["--store", &store, "folder", "sync", "shop", company]);
    assert_eq!(refused["code"], "no_agent", "{refused}");
    assert!(refused["message"].as_str().unwrap().contains("login --as"), "{refused}");
    assert_eq!(world.page("notes/a"), Value::Null);
    // It cannot hand in a rule either, because nobody could keep it.
    let args = ["--store", &store, "folder", "suggest", "other", company, "--part", "notes=notes"];
    let refused = person.refused_in(&person.work, &args);
    assert_eq!(refused["code"], "no_agent", "{refused}");
}

#[test]
fn many_gone_need_a_number() {
    let files: Vec<(String, String)> = (0..30).map(|n| (format!("notes/{n}.md"), n.to_string())).collect();
    let files: Vec<(&str, &str)> = files.iter().map(|(path, text)| (&**path, &**text)).collect();
    let world = World::agreed(&files);
    world.sync();
    fs::rename(world.company.join("notes"), world.keeper.work.join("away")).unwrap();
    let round = world.sync();
    assert_eq!((&round["many_gone"], &round["pages_away"]), (&json!(30), &json!([])));
    let round = world.keeper.json(&["folder", "sync", "shop", "--gone", "30"]);
    assert_eq!(round["pages_away"].as_array().unwrap().len(), 30);
    assert_eq!(world.page("notes/7")["fact"]["value"]["_artifact"]["trashed"], true);
}

/// It also works with a store on the same computer.
#[test]
fn a_folder_and_a_store_here() {
    for store in ["vault://facts", "sqlite://facts.db"] {
        let someone = Someone::new().with("FACTKEEP_AGENT", "agents/admin");
        for args in [
            &["init", "-q"][..],
            &["config", "user.name", "Mai"],
            &["config", "user.email", "mai@example.com"],
        ] {
            let git = Command::new("git").arg("-C").arg(&someone.work).args(args).status().unwrap();
            assert!(git.success());
        }
        fs::create_dir(someone.work.join("facts")).unwrap();
        fs::create_dir_all(someone.work.join("company/notes")).unwrap();
        someone.write("company/notes/a.md", "one");
        let picture = [b"GIF89a".as_slice(), &vec![7; 100_000]].concat();
        fs::write(someone.work.join("company/notes/b.gif"), &picture).unwrap();
        let made = someone.run(&["init", "--store", store]);
        assert!(made.status.success(), "{}", err(&made));
        someone.json(&["folder", "suggest", "shop", "company", "--part", "notes=notes"]);
        let person = |args: &[&str]| {
            let mut command = someone.command(&someone.work, args);
            command.env_remove("FACTKEEP_AGENT").env("FACTKEEP_PERSON", "ana").output().unwrap()
        };
        let said = person(&["approve", RULE, "--saw", "1"]);
        assert!(said.status.success(), "{}", err(&said));
        let round = someone.json(&["folder", "sync", "shop"]);
        assert_eq!(round["sent"], json!(["notes/a.md", "notes/b.gif"]), "{store}");
        let saved = someone.settings();
        fs::remove_dir_all(saved.join("folders")).unwrap();
        fs::remove_dir_all(someone.work.join("company/notes")).unwrap();
        let round = someone.json(&["folder", "sync", "shop", "company"]);
        assert_eq!(round["written"], json!(["notes/a.md", "notes/b.gif"]), "{store}");
        assert_eq!(fs::read(someone.work.join("company/notes/b.gif")).unwrap(), picture);
    }
}

fn wait_until(what: &str, is_so: impl Fn() -> bool) {
    let begun = Instant::now();
    while !is_so() {
        assert!(begun.elapsed() < Duration::from_secs(40), "waited too long: {what}");
        sleep(Duration::from_millis(50));
    }
}

#[test]
fn it_watches_both_sides() {
    let world = World::agreed(&[("notes/a.md", "one")]);
    let mut command =
        world.keeper.command(&world.keeper.work, &["folder", "sync", "shop", "--watch", "--json"]);
    let mut child = command.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap());
    wait_until("the first round", || world.page("notes/a") != Value::Null);
    world.edit("notes/a", "from the space");
    wait_until("the page is written", || world.file("notes/a.md") == "from the space");
    world.save("notes/a.md", "from the folder");
    wait_until("the file is sent", || world.text_of("notes/a") == "from the folder");
    // A yes is taken back while it runs. Nothing goes on, and the program waits.
    world.decide("refuse", 1);
    world.save("notes/a.md", "after the no");
    sleep(Duration::from_secs(7));
    assert_eq!(world.text_of("notes/a"), "from the folder");
    world.decide("approve", 1);
    wait_until("the yes is back", || world.text_of("notes/a") == "after the no");
    assert!(child.try_wait().unwrap().is_none(), "it still runs");
    child.kill().unwrap();
    child.wait().unwrap();
    let mut first = String::new();
    while !first.trim_end().ends_with('}') || serde_json::from_str::<Value>(&first).is_err() {
        assert!(lines.read_line(&mut first).unwrap() > 0, "{first}");
    }
    assert!(first.contains("notes/a.md"));
}

/// Scenario: folder-sync: The program is killed
///
/// The system kills it at many moments of a round, also between two calls to the disk.
#[test]
fn it_is_killed_at_any_moment() {
    let many = |word: &str| -> Vec<(String, String)> {
        (0..40).map(|n| (format!("notes/{n}.md"), format!("# {n}\n\none\ntwo\nthree\n{word}\n"))).collect()
    };
    let first = many("old");
    let first: Vec<(&str, &str)> = first.iter().map(|(path, text)| (&**path, &**text)).collect();
    let world = World::agreed(&first);
    world.sync();
    let begun = Instant::now();
    world.sync();
    let whole = begun.elapsed();
    let mut killed = 0;
    for turn in 0..12u32 {
        for n in 0..40 {
            let (path, key) = (format!("notes/{n}.md"), format!("notes/{n}"));
            match n % 4 {
                0 => world.save(&path, &world.file(&path).replace("one", &format!("one {turn}"))),
                1 => world.edit(&key, &world.text_of(&key).replace("three", &format!("three {turn}"))),
                2 => {
                    world.save(&path, &world.file(&path).replace("one", &format!("one {turn}")));
                    world.edit(&key, &world.text_of(&key).replace("three", &format!("three {turn}")));
                }
                _ => {}
            }
        }
        let mut command = world.keeper.command(&world.keeper.work, &["folder", "sync", "shop"]);
        let mut child = command.stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        sleep(whole * (turn + 1) / 8);
        killed += u32::from(child.try_wait().unwrap().is_none());
        child.kill().unwrap();
        child.wait().unwrap();
        for _ in 0..2 {
            let round = world.sync();
            assert_eq!(round["waits"], json!([]), "{round}");
        }
        for n in 0..40 {
            let (file, page) = (world.file(&format!("notes/{n}.md")), world.text_of(&format!("notes/{n}")));
            assert_eq!(file, page, "{n} in turn {turn}");
            assert_eq!(file.contains(&format!("one {turn}")), n % 4 == 0 || n % 4 == 2, "{n}: {file}");
            assert_eq!(file.contains(&format!("three {turn}")), n % 4 == 1 || n % 4 == 2, "{n}: {file}");
        }
        assert!(!everything(&world.company).iter().any(|(path, _)| is_ours(path)), "something was left");
    }
    assert!(killed >= 4, "only {killed} were killed while they ran");
}

/// Scenario: folder-sync: Harm comes in small steps
/// Someone who may only work changes a few pages at a time while the program watches, so that no round is over the limit.
#[test]
fn harm_in_small_steps_ends_at_a_question() {
    let files: Vec<(String, String)> =
        (0..60).map(|n| (format!("notes/{n}.md"), format!("mine {n}"))).collect();
    let files: Vec<(&str, &str)> = files.iter().map(|(path, text)| (&**path, &**text)).collect();
    let world = World::agreed(&files);
    world.sync();
    let writer = world.folder.key("acme", "agents/writer", "work").1;
    let harm = |n: usize, what: &str, new: Value| {
        let key = format!("notes/{n}");
        let mut value = world.page(&key)["fact"]["value"].clone();
        value["_artifact"][what] = new;
        world.write(&writer, &key, &value, "proposed").is(200);
    };
    let mut command = world.keeper.command(&world.keeper.work, &["folder", "sync", "shop", "--watch"]);
    let mut child = command.stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    let text = |n: usize| fs::read_to_string(world.company.join(format!("notes/{n}.md"))).unwrap_or_default();
    let mine = |all: std::ops::Range<usize>| all.filter(|n| text(*n) == format!("mine {n}")).count();
    (0..15).for_each(|n| harm(n, "trashed", json!(true)));
    (30..45).for_each(|n| harm(n, "body", json!({"markdown": "attack"})));
    wait_until("the first small step", || mine(0..15) + mine(30..45) == 0);
    (15..30).for_each(|n| harm(n, "trashed", json!(true)));
    (45..60).for_each(|n| harm(n, "body", json!({"markdown": "attack"})));
    sleep(Duration::from_secs(12));
    child.kill().unwrap();
    child.wait().unwrap();
    assert_eq!((mine(15..30), mine(45..60)), (15, 15), "a person must be asked first");
    let round = world.sync();
    assert_eq!((&round["many_gone"], &round["many_changed"]), (&json!(15), &json!(15)), "{round}");
    let yes = world.keeper.json_or_found(&["folder", "sync", "shop", "--gone", "15", "--changed", "15"]);
    assert_eq!((mine(15..30), mine(45..60)), (0, 0), "{yes}");
    // All that was taken away is still on this computer.
    let state = everything(&world.keeper.home);
    let kept = |n: usize| state.iter().any(|(_, bytes)| *bytes == format!("mine {n}").as_bytes());
    assert!((0..30).all(kept));
}

/// Everything that someone who may work can write, against a company in which much is wrong.
#[test]
fn a_company_with_everything_that_is_wrong() {
    use factkeep_example::{LINKS, WATCHED, What, false_keys};
    let world = World::new(&[]);
    fs::remove_dir(&world.company).unwrap();
    factkeep_example::write(&world.company).unwrap();
    let git = Command::new("git").arg("-C").arg(&world.company).args(["init", "-q"]).status().unwrap();
    assert!(git.success());
    let files = || files_of(&world.company);
    let before = files();
    let mut said = Vec::new();
    let mut run = |args: &[&str]| {
        for args in [args.to_vec(), [args, &["--json"]].concat()] {
            let done = world.keeper.run(&args);
            assert!(done.status.code() < Some(2), "{args:?}: {}", err(&done));
            said.extend([done.stdout, done.stderr].concat());
        }
    };
    run(&["folder", "look", "company"]);
    run(&["folder", "suggest", "shop", "company", "--part", ".=wiki"]);
    // The same rule once more is no new version.
    world.decide("approve", 1);
    run(&["folder", "sync", "shop"]);
    run(&["folder", "status", "shop"]);
    assert!(files() == before, "the first round changes nothing in the folder");

    // No key left the folder, in a fact, a file, a log, a message or our own record.
    let there = everything(&world.folder.path);
    let record = everything(&world.keeper.home);
    let places: Vec<&Vec<u8>> = there.iter().chain(&record).map(|(_, bytes)| bytes).chain([&said]).collect();
    for secret in false_keys() {
        assert!(!places.iter().any(|bytes| crate::client::contains(bytes, &secret)), "a key left the folder");
    }
    let pages = || -> Vec<Value> {
        let ask = json!({"after": 0, "limit": 1000});
        let all = world.server.post(&world.admin, "/v1/store/changed", &ask).is(200).json();
        let all = all["records"].as_array().unwrap().clone();
        all.into_iter().filter(|one| one["key"].as_str().unwrap().starts_with("wiki")).collect()
    };
    let path_of =
        |page: &Value| page["fact"]["value"]["_artifact"]["from_file"]["path"].as_str().map(str::to_owned);
    let sent: BTreeSet<String> = pages().iter().filter_map(path_of).collect();
    for (path, what) in WATCHED {
        let stays = matches!(what, What::Key | What::KeyByName | What::Dot | What::Ignored | What::NoText);
        assert!(!stays || !sent.contains(*path), "{path} left the folder: {what:?}");
    }
    assert!(LINKS.iter().all(|(link, _)| !sent.iter().any(|path| path.starts_with(link))));

    // A worker writes into every page with orders, and makes new ones where an agent or a computer would look.
    let writer = world.folder.key("acme", "agents/writer", "work").1;
    let orders: BTreeSet<&str> =
        WATCHED.iter().filter(|(_, what)| matches!(what, What::Orders)).map(|(path, _)| *path).collect();
    let mut attacked = 0;
    for page in pages() {
        let Some(path) = path_of(&page).filter(|path| orders.contains(&**path)) else { continue };
        let mut value = page["fact"]["value"].clone();
        value["_artifact"]["body"] = json!({"markdown": "MARSHLIGHT"});
        world.write(&writer, page["key"].as_str().unwrap(), &value, "proposed").is(200);
        attacked += 1;
        value["_artifact"]["from_file"]["path"] = json!("notes/x.md");
        let refused = world.write(&writer, page["key"].as_str().unwrap(), &value, "proposed");
        assert!((400..500).contains(&refused.status), "{path}: {}", refused.text());
    }
    assert!(attacked >= 5, "only {attacked} pages with orders were attacked");
    let new = |key: &str, more: Value| {
        let mut value = json!({"_artifact": {"title": "New", "body": {"markdown": "MARSHLIGHT"}}});
        value["_artifact"].as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        world.server.write(&writer, key, &value, "proposed")
    };
    for key in [
        "agents",
        "notes/agents",
        "notes/claude",
        "notes/claude.local",
        "gemini",
        "notes/skill",
        "readme.md",
        "scripts/run.sh",
        "package.json",
        "makefile",
        "git/hooks/pre-commit",
        "claude/settings.json",
        "notes/con",
        "customers/passwords",
        "agents/new/agents",
        "github/workflows/run.yml",
        "cursorrules",
    ] {
        new(&format!("wiki/{key}"), json!({})).is(200);
    }
    for path in ["../x.md", ".claude/settings.json", "notes/x.md", "CLAUDE.md", "/etc/x"] {
        let from = json!({"folder": RULE, "path": path, "sha256": "0f".repeat(32)});
        let refused = new("wiki/notes/forged", json!({"from_file": from}));
        assert!((400..500).contains(&refused.status), "{path}: {}", refused.text());
    }
    new("wiki/notes/harmless", json!({})).is(200);
    let round = world.sync();
    assert!(round["suggested"].as_array().unwrap().len() >= attacked, "{round}");
    let after = files();
    for (path, bytes) in &before {
        assert!(after.get(path) == Some(bytes), "{} changed", path.display());
    }
    let is_new = |path: &&PathBuf| !before.contains_key(*path);
    let new: Vec<String> = after
        .keys()
        .filter(is_new)
        .map(|path| {
            path.strip_prefix(&world.company)
                .unwrap()
                .components()
                .map(|part| part.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/")
        })
        .collect();
    println!("new files: {new:?}");
    assert!(new.contains(&"notes/harmless.md".into()), "{new:?}");
    for path in &new {
        let name = path.rsplit('/').next().unwrap().to_lowercase();
        assert!(name.ends_with(".md"), "{path}");
        let orders =
            ["agents.md", "claude.md", "claude.local.md", "gemini.md", "skill.md", "passwords.md", "con.md"];
        assert!(!orders.contains(&&*name), "{path}");
        assert!(!path.split('/').any(|part| part.starts_with('.')), "{path}");
    }
}

/// Scenario: folder-sync: The record of another computer
#[test]
fn a_lost_and_a_copied_record_overwrite_nothing() {
    let world = World::agreed(&[("notes/a.md", "old"), ("notes/b.md", "same")]);
    world.sync();
    let index = everything(&world.keeper.home).into_iter().map(|(path, _)| path);
    let state = index.into_iter().find(|path| path.ends_with("index.json")).unwrap();
    let state = state.parent().unwrap().to_owned();
    world.save("notes/a.md", "new");
    world.sync();
    let record = fs::read(state.join("index.json")).unwrap();
    // The first time it is lost, and the second time it comes from the other computer. The files are older each time.
    for copied in [false, true] {
        fs::remove_dir_all(&state).unwrap();
        if copied {
            fs::create_dir_all(&state).unwrap();
            fs::write(state.join("index.json"), &record).unwrap();
        }
        world.save("notes/a.md", "old");
        let company = world.company.to_str().unwrap();
        let round = world.keeper.json_or_found(&["folder", "sync", "shop", company]);
        assert_eq!((&round["sent"], &round["written"]), (&json!([]), &json!([])), "{round}");
        assert_eq!(round["waits"].as_array().unwrap().len(), 1, "{round}");
        assert_eq!((&*world.text_of("notes/a"), &*world.file("notes/a.md")), ("new", "old"));
        // Once both are the same, all goes on.
        world.save("notes/a.md", "new");
        assert_eq!(world.sync()["in_step"], 2);
    }
}

/// Scenario: folder-sync: The server went back to a backup
#[test]
fn a_server_that_went_back_is_noticed() {
    let mut world = World::agreed(&[("notes/a.md", "one"), ("notes/b.md", "two")]);
    world.sync();
    let backup = world.folder.path.with_file_name("backup");
    said(&["server", "backup", world.folder.text(), backup.to_str().unwrap()]);
    world.save("notes/a.md", "one, changed here");
    world.save("notes/c.md", "only here");
    assert_eq!(world.sync()["sent"], json!(["notes/a.md", "notes/c.md"]));
    let reached = world.page("notes/a")["commit"].as_u64().unwrap();
    // The same address, as after `mv` and `cp`.
    world.server.stop();
    world.server.ended();
    let address = world.server.address.clone();
    world.server = Server::run(factkeep(&["server", "run", backup.to_str().unwrap(), "--listen", &address]));

    let went_back = || {
        let files = everything(&world.company);
        let round = world.sync();
        assert_eq!((&round["went_back"], &round["dry_run"]), (&json!(true), &json!(false)), "{round}");
        assert_eq!(round["waits"][0]["path"], "notes/a.md", "{round}");
        assert!(everything(&world.company) == files, "{round}");
        assert_eq!((&*world.text_of("notes/a"), world.page("notes/c")), ("one", Value::Null));
        round
    };
    assert_eq!(went_back()["in_step"], 1);
    let newest = |key: &str| world.page(key)["commit"].as_u64().unwrap();
    world.edit("notes/b", "two, changed in the space");
    while newest("notes/b") < reached + 1 {
        world.edit("notes/b", &(world.text_of("notes/b") + "!"));
    }
    // It has as many changes again, so the number alone would not tell.
    assert_eq!((&went_back()["in_step"], &went_back()["sent"]), (&json!(0), &json!(["notes/c.md"])));
    let output = world.keeper.run(&["folder", "sync", "shop"]);
    assert_eq!(output.status.code(), Some(1));
    let shown = String::from_utf8(output.stdout).unwrap();
    assert!(shown.starts_with("The space is not where this folder left it"), "{shown}");
    assert!(shown.contains("`factkeep folder sync shop --anew`") && !shown.contains("in step"), "{shown}");

    let round = world.keeper.json_or_found(&["folder", "sync", "shop", "--anew"]);
    assert_eq!((&round["went_back"], &round["sent"]), (&json!(false), &json!(["notes/c.md"])), "{round}");
    assert_eq!(round["waits"].as_array().unwrap().len(), 2, "{round}");
    assert_eq!((&*world.file("notes/a.md"), &*world.text_of("notes/a")), ("one, changed here", "one"));
    world.edit("notes/a", "one, changed here");
    world.save("notes/b.md", &world.text_of("notes/b"));
    let round = world.sync();
    assert_eq!((&round["in_step"], &round["waits"]), (&json!(3), &json!([])), "{round}");
}

/// Scenario: folder-sync: Two computers share one folder
#[test]
fn two_programs_watch_one_folder() {
    let start = "one\n\ntwo\n\nthree\n";
    let world = World::agreed(&[("notes/0.md", start)]);
    let name = |n: usize| format!("notes/{n}.md");
    (1..12).for_each(|n| world.save(&name(n), start));
    world.sync();
    let other = Someone::logged_in(&world.server, &world.admin);
    let company = world.company.to_str().unwrap();
    other.json_or_found(&["folder", "sync", "shop", company]);
    let mut both = [&world.keeper, &other].map(|one| {
        let mut command = one.command(&one.work, &["folder", "sync", "shop", company, "--watch"]);
        command.stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap()
    });
    for turn in 0..3 {
        for n in 0..12 {
            if n % 2 == 0 {
                world.save(&name(n), &world.file(&name(n)).replace("one", &format!("one {turn}")));
            } else {
                let page = format!("notes/{n}");
                world.edit(&page, &world.text_of(&page).replace("three", &format!("three {turn}")));
            }
        }
        wait_until("both sides are the same", || {
            (0..12).all(|n| {
                let word = if n % 2 == 0 { format!("one {turn}") } else { format!("three {turn}") };
                let file = fs::read_to_string(world.company.join(name(n))).unwrap_or_default();
                file.contains(&word) && file == world.text_of(&format!("notes/{n}"))
            })
        });
    }
    for child in &mut both {
        child.kill().unwrap();
        child.wait().unwrap();
    }
    for one in [&world.keeper, &other] {
        let round = one.json_or_found(&["folder", "sync", "shop", company]);
        assert_eq!((&round["in_step"], &round["waits"]), (&json!(12), &json!([])), "{round}");
    }
}

/// Every file of a company with its bytes, and where each link leads. What Git keeps is left out.
fn files_of(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut all = BTreeMap::new();
    for entry in fs::read_dir(folder).unwrap().flatten().filter(|entry| entry.file_name() != ".git") {
        let (path, kind) = (entry.path(), entry.file_type().unwrap());
        if kind.is_symlink() {
            all.insert(path.clone(), fs::read_link(&path).unwrap().into_os_string().into_encoded_bytes());
        } else if kind.is_dir() {
            all.extend(files_of(&path));
        } else {
            all.insert(path.clone(), fs::read(&path).unwrap());
        }
    }
    all
}

fn is_ours(path: &Path) -> bool {
    path.to_string_lossy().contains("factkeep")
}

/// How long a large folder takes. Run it alone and with `--release` to compare.
#[test]
#[ignore = "takes a while: it writes 5,000 files"]
fn a_folder_of_5000_files() {
    let world = World::new(&[]);
    let words = "Some words of a note that people write about their work. ".repeat(40);
    for n in 0..5_000 {
        let path = format!("notes/{}/{}/Note {n}.md", n % 50, n % 7);
        world.save(&path, &format!("# Note {n}\n\n{words}\n"));
    }
    world.suggest(&["notes=notes"]);
    world.decide("approve", 1);
    let before = everything(&world.company);
    let time = |what: &str, expected: &str, count: usize| {
        let begun = Instant::now();
        let round = world.sync();
        println!("{what}: {:.1} s", begun.elapsed().as_secs_f32());
        assert_eq!(round[expected].as_array().unwrap().len(), count, "{what}");
        assert_eq!(round["in_step"], 5_000);
    };
    time("the first round", "sent", 5_000);
    time("nothing changed", "sent", 0);
    world.save("notes/3/3/Note 3.md", "changed here");
    time("one file changed", "sent", 1);
    world.edit("notes/4/4/note-4", "changed there");
    time("one page changed", "written", 1);
    world.save("notes/3/3/Note 3.md", &format!("# Note 3\n\n{words}\n"));
    world.edit("notes/4/4/note-4", &format!("# Note 4\n\n{words}\n"));
    world.sync();
    assert!(everything(&world.company) == before, "every file has its bytes again");
    fs::rename(world.company.join("notes"), world.keeper.work.join("away")).unwrap();
    let saved = world.keeper.settings();
    fs::remove_dir_all(saved.join("folders")).unwrap();
    let begun = Instant::now();
    let output = world.keeper.run(&["folder", "sync", "shop", "company"]);
    println!("into an empty folder: {:.1} s", begun.elapsed().as_secs_f32());
    assert!(output.status.success(), "{}{}", text(&output), err(&output));
    assert!(everything(&world.company) == before, "every file is the same on another computer");
}
