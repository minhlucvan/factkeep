//! The trial for `copy-to-edge-stores`, task 1.1: can a vault and a SQLite file take over the history of a ledger,
//! over the calls of `Store` alone? It is not a precedent: the copy itself is built in task 1.4, with its own tests.
//!
//! `cargo test --release -p factkeep-app --test edge_trial -- --ignored --nocapture --test-threads 1`
//! `EDGE_COMMITS` changes the number of commits, and `EDGE_MINUTES` the time after which a copy stops.
#![allow(clippy::unwrap_used, reason = "this is a trial: a failure should stop it")]

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{Duration, Instant};

use factkeep_contract::{
    Act, At, Author, Clock, CommitId, Dependency, Evidence, Expected, Fact, Key, Kind, Period, Record,
    Review, Status, Store, Timestamp, Value, Version, Write,
};
use factkeep_store_sqlite::SqliteStore;
use factkeep_store_vault::VaultStore;
use pollster::block_on;
use serde_json::json;

const START: i64 = 1_767_225_600_000;
/// `sys/edge` is still refused, so an ordinary key stands in for it.
const PROGRESS: &str = "edge-progress";
const LOOK_AT: [usize; 9] = [100, 200, 500, 1_000, 2_000, 4_000, 6_000, 8_000, 10_000];

fn number(name: &str, usual: u64) -> u64 {
    std::env::var(name).ok().and_then(|text| text.parse().ok()).unwrap_or(usual)
}

fn key(text: &str) -> Key {
    Key::parse(text).unwrap()
}

fn moment(millis: i64) -> Timestamp {
    Timestamp::from_millis(millis).unwrap()
}

/// The date that Git can keep: this second, or the next one.
fn whole(date: Timestamp) -> Timestamp {
    let millis = date.as_millis();
    moment((millis.div_euclid(1_000) + i64::from(millis.rem_euclid(1_000) != 0)) * 1_000)
}

#[derive(Clone)]
struct Hand(Arc<AtomicI64>);

impl Hand {
    fn new() -> Self {
        Self(Arc::new(AtomicI64::new(START)))
    }

    fn set(&self, date: Timestamp) {
        self.0.store(date.as_millis(), Ordering::SeqCst);
    }

    fn clock(&self) -> Clock {
        let hand = Arc::clone(&self.0);
        Arc::new(move || moment(hand.load(Ordering::SeqCst)))
    }
}

/// Always the same numbers, so that every run has the same ledger.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % sides
    }
}

fn invented(dice: &mut Dice, turn: usize, versions: &[(Key, u64)]) -> Fact {
    let value: Value = match dice.roll(5) {
        0 => json!(turn),
        1 => json!(format!("Text \"{turn}\", Hà Nội: 5 %\nsecond line")),
        2 => json!({"spend": turn, "parts": [1.5, null, true, {"b": 1, "a": "x"}]}),
        3 => json!([turn, "a # b", ""]),
        _ => json!(turn as f64 / 7.0),
    };
    let kind = [Kind::Observed, Kind::Extracted, Kind::Derived, Kind::Asserted][dice.roll(4) as usize];
    let status = [
        Status::Proposed,
        Status::Supported,
        Status::Stale,
        Status::Disputed,
        Status::Superseded,
        Status::Wrong,
    ][dice.roll(6) as usize];
    let mut fact = Fact::new(value, kind, status);
    fact.text = match dice.roll(4) {
        0 => String::new(),
        1 => format!("One line about {turn}"),
        2 => format!("# Head {turn}\n\n- a list with a [[link]]\n- `code`\n\nThe end.\n"),
        _ => "An invented sentence about something that was counted. ".repeat(20),
    };
    // Any version of the source, not only its newest one.
    for _ in 0..dice.roll(3) {
        if let Some((source, newest)) = versions.get(dice.roll(versions.len().max(1) as u64) as usize) {
            let version = Version(1 + dice.roll(*newest));
            if fact.rests_on.iter().all(|other| other.key != *source) {
                fact.rests_on.push(Dependency { key: source.clone(), version });
            }
        }
    }
    let day = |offset: i64| moment(START + offset * 86_400_000 + turn as i64 % 1_000);
    if dice.roll(3) == 0 {
        let quote = (dice.roll(2) == 0).then(|| format!("we spent \"{turn}\"\nin all"));
        fact.evidence.push(Evidence { source: format!("https://example.com/{turn}?a=1#b"), quote });
    }
    if dice.roll(4) == 0 {
        fact.public_at = Some(day(-10));
    }
    if dice.roll(5) == 0 {
        fact.due = Some(day(30));
    }
    if dice.roll(6) == 0 {
        fact.valid = Some(Period { from: Some(day(-30)), until: (dice.roll(2) == 0).then(|| day(60)) });
    }
    fact
}

/// A ledger with as many commits as asked: one fact in most, up to five in some, and 1 in 20 a decision.
fn ledger(path: &Path, commits: usize) -> SqliteStore {
    let hand = Hand::new();
    let store = SqliteStore::open(path, hand.clock()).unwrap();
    let mut dice = Dice(0x5eed_cafe_f00d);
    let mut now = START;
    // Each fact with its newest version. Decisions are kept apart.
    let mut facts: Vec<(Key, u64)> = Vec::new();
    let mut decided: BTreeMap<Key, u64> = BTreeMap::new();
    for turn in 0..commits {
        // Several commits of one moment or one second, half seconds, and longer waits.
        now += [0, 0, 250, 500, 500, 1_000, 60_500, 3_600_000][dice.roll(8) as usize];
        hand.set(moment(now));
        let mut writes: BTreeMap<Key, (Fact, u64)> = BTreeMap::new();
        if dice.roll(20) == 0 && !facts.is_empty() {
            let (about, newest) = facts[dice.roll(facts.len().min(50) as u64) as usize].clone();
            let act = if dice.roll(3) == 0 { Act::Refuse } else { Act::Approve };
            let review = Review { act, at: None, by: format!("Person {}", turn % 7), seal: None };
            let mut fact = Fact::new(review.to_value(), Kind::Asserted, Status::Supported);
            fact.text = format!("Because of {turn}.");
            fact.rests_on = vec![Dependency { key: about.clone(), version: Version(1 + dice.roll(newest)) }];
            let place = Review::decision_key(&about);
            let before = decided.get(&place).copied().unwrap_or_default();
            decided.insert(place.clone(), before + 1);
            writes.insert(place, (fact, before));
        } else {
            let count = if dice.roll(4) == 0 { 2 + dice.roll(4) } else { 1 };
            for part in 0..count {
                let fact = invented(&mut dice, turn * 10 + part as usize, &facts);
                let index = match dice.roll(10) {
                    0..=2 => facts.len(),
                    // Ten facts that change again and again.
                    3..=5 => dice.roll(facts.len().clamp(1, 10) as u64) as usize,
                    _ => dice.roll(facts.len().max(1) as u64) as usize,
                };
                if index >= facts.len() {
                    facts.push((key(&format!("shop/area-{}/fact.{index}", index % 40)), 0));
                }
                let (name, newest) = facts[index].clone();
                writes.entry(name).or_insert_with(|| {
                    facts[index].1 += 1;
                    (fact, newest)
                });
            }
        }
        let expected = writes.iter().map(|(key, (_, before))| Expected {
            key: key.clone(),
            version: (*before > 0).then_some(Version(*before)),
        });
        let expected = expected.collect();
        let writes = writes.into_iter().map(|(key, (fact, _))| Write { key, fact }).collect();
        let name = |what: &str, one_in: usize| (turn % one_in == 0).then(|| format!("{what} {}", turn % 11));
        let by = Author {
            agent: Some(format!("agent-{}", turn % 5)),
            model: name("Model", 2),
            session: name("s:1/2, x", 3),
            person: name("Ánh Lê", 4),
        };
        block_on(store.commit(writes, expected, by)).unwrap();
    }
    store
}

/// Every version up to now, over the calls that every store has.
fn everything(store: &impl Store) -> (Vec<Key>, BTreeMap<CommitId, Vec<Record>>) {
    let mut keys = Vec::new();
    let mut after = CommitId(0);
    loop {
        let part = block_on(store.changed(after, 500)).unwrap();
        assert_eq!(part.unreadable, []);
        keys.extend(part.records.into_iter().map(|record| record.key));
        if part.upto == after {
            break;
        }
        after = part.upto;
    }
    keys.sort();
    keys.dedup();
    let mut commits: BTreeMap<CommitId, Vec<Record>> = BTreeMap::new();
    for record in block_on(store.history(&keys, At::Commit(after))).unwrap().into_iter().flatten() {
        commits.entry(record.commit).or_default().push(record);
    }
    (keys, commits)
}

fn before(version: Version) -> Option<Version> {
    (version.0 > 1).then(|| Version(version.0 - 1))
}

/// Copies commit by commit, and gives the number of commits that it reached.
fn copy(name: &str, commits: &BTreeMap<CommitId, Vec<Record>>, edge: &impl Store, hand: &Hand) -> usize {
    let limit = Duration::from_secs(60 * number("EDGE_MINUTES", 20));
    let (mut spent, mut done) = (Duration::ZERO, 0);
    let mut last = (Duration::ZERO, 0);
    println!("{name}: commits, seconds in all, ms for each commit since the line above");
    for (number, (commit, records)) in commits.iter().enumerate() {
        let date = records[0].recorded_at;
        let mut progress = Fact::new(
            json!({"commit": commit.0, "date": date.to_string()}),
            Kind::Observed,
            Status::Supported,
        );
        progress.text = "How far this copy is.".into();
        let mut expected: Vec<_> = records
            .iter()
            .map(|record| Expected { key: record.key.clone(), version: before(record.version) })
            .collect();
        expected.push(Expected { key: key(PROGRESS), version: before(Version(number as u64 + 1)) });
        let mut writes: Vec<_> = records
            .iter()
            .map(|record| Write { key: record.key.clone(), fact: record.fact.clone() })
            .collect();
        writes.push(Write { key: key(PROGRESS), fact: progress });
        hand.set(date);
        let started = Instant::now();
        let written = block_on(edge.commit(writes, expected, records[0].by.clone()));
        spent += started.elapsed();
        let written = written.unwrap_or_else(|error| panic!("{name}: commit {}: {error}", commit.0));
        let wanted = records.iter().map(|record| record.version).chain([Version(number as u64 + 1)]);
        assert_eq!(written.versions, wanted.collect::<Vec<_>>());
        done = number + 1;
        let is_over = spent > limit;
        if LOOK_AT.contains(&done) || done == commits.len() || is_over {
            let each = (spent - last.0).as_secs_f64() * 1_000.0 / (done - last.1).max(1) as f64;
            println!("{name}: {done:>6} {:>9.1} {each:>8.1}", spent.as_secs_f64());
            last = (spent, done);
        }
        if is_over {
            println!("{name}: stopped after {done} commits, because the time was over");
            break;
        }
    }
    done
}

/// Compares every version and some past views. Gives how many of each part differ.
fn compare(
    name: &str,
    ledger: &impl Store,
    edge: &impl Store,
    commits: &BTreeMap<CommitId, Vec<Record>>,
    done: usize,
    date_of: fn(Timestamp) -> Timestamp,
) {
    let upto = *commits.keys().nth(done - 1).unwrap();
    let started = Instant::now();
    let mut keys: Vec<_> = commits.range(..=upto).flat_map(|(_, records)| records).map(|r| &r.key).collect();
    keys.sort();
    keys.dedup();
    let keys: Vec<Key> = keys.into_iter().cloned().collect();
    let here = block_on(ledger.history(&keys, At::Commit(upto))).unwrap();
    let there = block_on(edge.history(&keys, At::Latest)).unwrap();
    let mut wrong: BTreeMap<&str, usize> = BTreeMap::new();
    let mut versions = 0;
    let mut later = 0;
    for (here, there) in here.iter().zip(&there) {
        *wrong.entry("count").or_default() += usize::from(here.len() != there.len());
        for (one, other) in here.iter().zip(there) {
            versions += 1;
            later += usize::from(one.recorded_at != other.recorded_at);
            for (what, same) in [
                ("number", one.version == other.version),
                ("content", one.fact == other.fact),
                ("writer", one.by == other.by),
                ("sources", one.fact.rests_on == other.fact.rests_on),
                ("date", date_of(one.recorded_at) == other.recorded_at),
                ("order", one.commit == other.commit),
                ("never early", other.recorded_at >= one.recorded_at),
            ] {
                *wrong.entry(what).or_default() += usize::from(!same);
            }
        }
    }
    let dates: Vec<_> = commits.range(..=upto).map(|(_, records)| records[0].recorded_at).collect();
    let mut views = 0;
    for index in (0..dates.len()).step_by((dates.len() / 40).max(1)).chain([dates.len() - 1]) {
        for millis in
            [dates[index].as_millis(), whole(dates[index]).as_millis(), dates[index].as_millis() - 1]
        {
            // The ledger may have more commits than the edge, so no later date than the last one copied.
            let last = dates[dates.len() - 1].as_millis();
            let at = At::Time(moment(millis.min(last)));
            let one = block_on(ledger.get_many(&keys, at)).unwrap();
            let other = block_on(edge.get_many(&keys, at)).unwrap();
            let version = |record: &Option<Record>| record.as_ref().map(|record| record.version);
            views += 1;
            let is_early = one.iter().zip(&other).any(|(one, other)| version(other) > version(one));
            *wrong.entry("a view shows something early").or_default() += usize::from(is_early);
            let is_exact = date_of(moment(millis)) == moment(millis) && millis <= last;
            let is_same = one.iter().zip(&other).all(|(one, other)| version(one) == version(other));
            // Commits of the ledger's last moment may still be missing in a copy that stopped.
            let is_cut = millis >= last && done < commits.len();
            *wrong.entry("a view differs").or_default() += usize::from(is_exact && !is_same && !is_cut);
        }
    }
    println!(
        "{name}: {} facts with {versions} versions, {later} of them at a later date, and {views} past views \
         compared in {:.1} s",
        keys.len(),
        started.elapsed().as_secs_f64()
    );
    println!("{name}: differences {wrong:?}");
    assert!(wrong.values().all(|count| *count == 0), "{name}: {wrong:?}");
}

fn git(folder: &Path, args: &[&str]) -> String {
    let output = Command::new("git").arg("-C").arg(folder).args(args).output().unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

/// An empty repository that does not follow the settings of the person who runs the trial.
fn repository() -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    git(folder.path(), &["init", "-q", "-b", "edge"]);
    for (name, value) in [
        ("user.name", "Test"),
        ("user.email", "test@example.com"),
        ("commit.gpgsign", "false"),
        ("core.autocrlf", "false"),
        ("core.excludesFile", ""),
        ("core.hooksPath", ".git/hooks"),
    ] {
        git(folder.path(), &["config", name, value]);
    }
    folder
}

fn prepared() -> (tempfile::TempDir, SqliteStore, BTreeMap<CommitId, Vec<Record>>) {
    let folder = tempfile::tempdir().unwrap();
    let count = usize::try_from(number("EDGE_COMMITS", 10_000)).unwrap();
    let ledger = ledger(&folder.path().join("ledger.db"), count);
    let started = Instant::now();
    let (keys, commits) = everything(&ledger);
    assert_eq!(commits.len(), count);
    let most = commits.values().flatten().map(|record| record.version.0).max().unwrap();
    let several = commits.values().filter(|records| records.len() > 1).count();
    let dates: Vec<_> = commits.values().map(|records| records[0].recorded_at.as_millis()).collect();
    let decisions = commits.values().flatten().filter(|record| Review::is_review_key(&record.key)).count();
    println!(
        "ledger: {count} commits, {} facts, at most {most} versions of one, {several} commits with several facts, \
         {} in the second of the one before, {} between two seconds, {decisions} decisions, read in {:.1} s",
        keys.len(),
        dates.windows(2).filter(|pair| pair[0] / 1_000 == pair[1] / 1_000).count(),
        dates.iter().filter(|date| **date % 1_000 != 0).count(),
        started.elapsed().as_secs_f64()
    );
    (folder, ledger, commits)
}

#[test]
#[ignore = "a trial that takes many minutes, and not a precedent"]
fn sqlite_takes_over_a_ledger() {
    let (folder, ledger, commits) = prepared();
    let hand = Hand::new();
    let edge = SqliteStore::open(&folder.path().join("edge.db"), hand.clock()).unwrap();
    let done = copy("sqlite", &commits, &edge, &hand);
    compare("sqlite", &ledger, &edge, &commits, done, |date| date);
}

#[test]
#[ignore = "a trial that takes many minutes, and not a precedent"]
fn a_vault_takes_over_a_ledger() {
    let (_folder, ledger, commits) = prepared();
    let repository = repository();
    let hand = Hand::new();
    let edge = VaultStore::open(repository.path(), hand.clock()).unwrap();
    let done = copy("vault", &commits, &edge, &hand);
    for args in [&["log", "--first-parent", "-m", "--raw", "--no-renames"][..], &["status", "--porcelain"]] {
        let started = Instant::now();
        git(repository.path(), args);
        println!("vault: `git {}` alone takes {} ms", args[0], started.elapsed().as_millis());
    }
    let started = Instant::now();
    let edge_again = VaultStore::open(repository.path(), hand.clock()).unwrap();
    println!("vault: opened again in {:.1} s", started.elapsed().as_secs_f64());
    compare("vault", &ledger, &edge_again, &commits, done, whole);
    println!("vault: {}", git(repository.path(), &["count-objects", "-vH"]).replace('\n', ", "));
    assert_eq!(git(repository.path(), &["status", "--porcelain"]), "");
}

/// The time of one commit when the vault already has a long history. Git makes that history itself, which takes
/// seconds, so this also gives the end of a curve that a whole copy is too slow to reach.
#[test]
#[ignore = "a trial that measures time, and not a precedent"]
fn how_a_vault_slows_down() {
    println!("history, ms for one commit (middle of 15), ms for `git log` alone, ms to open the store");
    for length in [100_i64, 1_000, 3_000, 10_000] {
        let repository = repository();
        let mut stream = String::new();
        for turn in 0..length {
            let note =
                format!("---\nvalue: {turn}\nkind: observed\nstatus: supported\n---\nAn invented line.\n");
            // Every second commit changes a note that was there.
            let index = if turn % 2 == 0 { turn / 2 } else { (turn * 7_919) % (turn / 2 + 1) };
            let date = START / 1_000 + turn;
            stream += &format!(
                "commit refs/heads/edge\ncommitter T <t@example.com> {date} +0000\ndata 1\nx\n\
                 M 100644 inline shop/area-{}/fact.{index}.md\ndata {}\n{note}\n",
                index % 40,
                note.len()
            );
        }
        let file = repository.path().join(".git/history");
        std::fs::write(&file, stream).unwrap();
        let import = Command::new("git")
            .arg("-C")
            .arg(repository.path())
            .args(["fast-import", "--quiet"])
            .stdin(std::fs::File::open(&file).unwrap())
            .status()
            .unwrap();
        assert!(import.success());
        git(repository.path(), &["reset", "-q", "--hard"]);
        let hand = Hand::new();
        let started = Instant::now();
        let edge = VaultStore::open(repository.path(), hand.clock()).unwrap();
        let opened = started.elapsed();
        let mut each = Vec::new();
        for turn in 0..15_u64 {
            let fact = Fact::new(turn, Kind::Observed, Status::Supported);
            let writes = vec![Write { key: key("shop/new"), fact }];
            let expected =
                vec![Expected { key: key("shop/new"), version: (turn > 0).then_some(Version(turn)) }];
            let started = Instant::now();
            block_on(edge.commit(writes, expected, Author::default())).unwrap();
            each.push(started.elapsed().as_millis());
        }
        each.sort_unstable();
        let started = Instant::now();
        git(repository.path(), &["log", "--first-parent", "-m", "--raw", "--no-renames"]);
        println!("{length:>6} {:>6} {:>6} {:>6}", each[7], started.elapsed().as_millis(), opened.as_millis());
    }
}

/// What a ledger can hold and a vault may not, each alone.
#[test]
#[ignore = "a trial, and not a precedent"]
fn what_a_vault_does_with_unusual_facts() {
    let plain = || Fact::new(1, Kind::Observed, Status::Supported);
    let text = |text: &str| Fact { text: text.into(), ..plain() };
    let value = |value: Value| Fact { value, ..plain() };
    let agent = Author { agent: Some("agent".into()), ..Author::default() };
    let rests = |name: &str, version| Fact {
        rests_on: vec![Dependency { key: key(name), version: Version(version) }],
        ..plain()
    };
    let named = |name: &str| Author { person: Some(name.into()), ..Author::default() };
    let long = "a".repeat(300);
    let review = Review { act: Act::Approve, at: None, by: "Mai".into(), seal: None };
    let decision = Fact {
        value: review.to_value(),
        rests_on: vec![Dependency { key: key("a"), version: Version(2) }],
        ..plain()
    };
    let cases: Vec<(&str, &str, Fact, Author, i64)> = vec![
        ("a plain fact", "a", plain(), agent.clone(), START),
        ("no writer named", "a", plain(), Author::default(), START),
        ("a writer with strange signs", "a", plain(), named("Ánh: \"x\" <a@b>, #1 = %s"), START),
        ("a writer that starts with a colon", "a", plain(), named(": x"), START),
        ("text with Windows line ends", "a", text("one\r\ntwo\r\n"), agent.clone(), START),
        ("text with a lone carriage return", "a", text("one\rtwo"), agent.clone(), START),
        ("text that starts with a line", "a", text("---\nstatus: wrong\n---\n"), agent.clone(), START),
        ("text that starts empty", "a", text("\n\n  x  \n\n"), agent.clone(), START),
        ("text with a zero byte", "a", text("a\0b"), agent.clone(), START),
        ("text with a byte order mark", "a", text("\u{feff}x"), agent.clone(), START),
        (
            "large and small numbers",
            "a",
            value(json!([u64::MAX, i64::MIN, 1e300, 0.1, -0.0])),
            agent.clone(),
            START,
        ),
        ("a value of 5 MB", "a", value(json!("x".repeat(5_000_000))), agent.clone(), START),
        ("a value with control signs", "a", value(json!("a\u{0}\u{7}\u{2028}\u{85}")), agent.clone(), START),
        ("nothing as value", "a", value(Value::Null), agent.clone(), START),
        ("a segment of 300 letters", &long, plain(), agent.clone(), START),
        ("a key with `.md`", "a.md", plain(), agent.clone(), START),
        ("a key `con`", "con", plain(), agent.clone(), START),
        ("a source that is not here", "a", rests("power/price", 3), agent.clone(), START),
        ("a source without a version", "a", rests("power/price", 0), agent.clone(), START),
        (
            "one source twice",
            "a",
            Fact {
                rests_on: vec![rests("b", 1).rests_on.remove(0), rests("b", 2).rests_on.remove(0)],
                ..plain()
            },
            agent.clone(),
            START,
        ),
        (
            "a period without ends",
            "a",
            Fact { valid: Some(Period { from: None, until: None }), ..plain() },
            agent.clone(),
            START,
        ),
        ("a decision", "sys/reviews/a/decision", decision, agent.clone(), START),
        ("a task", "sys/tasks/2026/one", value(json!({"_task": {"title": "x"}})), agent.clone(), START),
        ("a date before 1970", "a", plain(), agent.clone(), -86_400_000),
        ("a date after 2100", "a", plain(), agent, 4_200_000_000_000),
    ];
    for (what, name, fact, by, date) in cases {
        let folder = tempfile::tempdir().unwrap();
        let repository = repository();
        let hand = Hand::new();
        hand.set(moment(date));
        let ledger = SqliteStore::open(&folder.path().join("ledger.db"), hand.clock()).unwrap();
        let told = |edge: &dyn Fn(Vec<Write>, Vec<Expected>) -> Result<Record, String>| {
            edge(
                vec![Write { key: key(name), fact: fact.clone() }],
                vec![Expected { key: key(name), version: None }],
            )
        };
        let sqlite = told(&|writes, expected| put(&ledger, writes, expected, &by));
        let vault = told(&|writes, expected| {
            let edge =
                VaultStore::open(repository.path(), hand.clock()).map_err(|error| error.to_string())?;
            put(&edge, writes, expected, &by)
        });
        let short =
            |text: &str| text.lines().next().unwrap_or_default().chars().take(200).collect::<String>();
        let said = match (&sqlite, &vault) {
            (Err(error), _) => format!("the ledger refuses it too: {}", short(error)),
            (_, Err(error)) => format!("REFUSED: {}", short(error)),
            (Ok(one), Ok(other)) if one.fact != other.fact => "DIFFERENT content".to_owned(),
            (Ok(one), Ok(other)) if one.by != other.by => format!("DIFFERENT writer: {:?}", other.by),
            (Ok(one), Ok(other)) if one.recorded_at != other.recorded_at => {
                format!("DIFFERENT date: {}", other.recorded_at)
            }
            _ => "same".to_owned(),
        };
        println!("{what}: {said}");
    }
}

fn put(
    store: &impl Store,
    writes: Vec<Write>,
    expected: Vec<Expected>,
    by: &Author,
) -> Result<Record, String> {
    let name = writes[0].key.clone();
    block_on(store.commit(writes, expected, by.clone())).map_err(|error| error.to_string())?;
    let mut found = block_on(store.history(&[name], At::Latest)).map_err(|error| error.to_string())?;
    found.remove(0).pop().ok_or_else(|| "it is not there afterwards".to_owned())
}
