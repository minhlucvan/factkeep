//! Other words for a page, which an agent tries beside the old ones.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use common::{World, agent, ana, at, block_on, done, key, made, new, nothing, who};
use factkeep_contract::{
    Act, Artifact, Body, Dependency, Expected, Fact, FactId, FieldKind, Key, Kind, Property, Stands, Status,
    Store, Suggestion, Tried, TryAct, TryState, Version, Write,
};
use factkeep_core::FieldValue;
use factkeep_team::files::Hash;
use factkeep_team::shapes::{
    BeginTry, Claimed, DecideTry, JournalAsk, JournalEntry, Judge, Made, NameResult, NewTask, Push, Role,
    SeenBy, SetMember, TakeValue, Today, Tries, TriesAsk, TryDid, TryShown, Wants, Who, WithdrawTry,
};
use factkeep_team::{Error, Team, WaitingValue};
use serde_json::json;

over_both! {
    an_agent_begins_beside_the_page
    the_words_can_be_in_a_handbook
    words_that_cannot_be_found
    only_words_can_be_tried
    one_idea_at_a_time_for_a_page
    nobody_writes_one_as_a_fact
    whoever_may_not_write_tries_nothing
    the_agent_takes_its_idea_back
    results_are_its_own_work
    only_the_agent_itself_names_results
    only_a_person_judges
    the_first_judgement_counts
    a_yes_changes_the_page
    a_page_without_a_yes_gets_none
    a_yes_to_what_nobody_read_is_refused
    a_yes_after_the_page_changed
    a_page_that_moved_is_locked_or_went
    two_people_decide_at_once
    a_no_is_kept
    trying_longer
    a_yes_is_taken_back
    who_decides
    a_page_that_someone_may_not_read
    the_agent_gets_its_words_with_a_task
    words_that_give_a_freedom_give_none
    the_agent_hears_what_a_person_said
    it_waits_for_a_person_once
    a_draft_still_waits_for_its_own_yes
    the_journal_tells_each_step_once
    nothing_is_lost_when_the_team_starts_again
    the_walls_hold_everywhere
    one_that_nobody_can_read_is_named
    a_result_that_someone_may_not_read
    a_person_takes_one_value
    a_no_to_one_value_leaves_the_page
    a_value_that_nobody_may_take
    a_value_that_belongs_to_another_change
}

const PAGE: &str = "skills/offer";
const TEXT: &str = "Read the list.\nWrite one text.\nSend it to Ana.\n";
const OLD: &str = "Write one text.";
const NEW: &str = "Write two texts.";

/// Files that are kept in memory, by their SHA-256.
type Kept = Arc<Mutex<HashMap<String, Vec<u8>>>>;

fn keep(kept: &Kept, text: &str) -> serde_json::Value {
    let sha = Hash::of(text.as_bytes()).to_string();
    kept.lock().unwrap().insert(sha.clone(), text.as_bytes().to_vec());
    json!({"sha256": sha, "size": text.len()})
}

/// The same world, where files are kept.
fn with_files<S: Store>(world: World<S>) -> (World<S>, Kept) {
    let kept = Kept::default();
    let (read, write) = (Arc::clone(&kept), Arc::clone(&kept));
    let team = Team::new(world.store.clone(), world.clock.clone())
        .with_reader(move |sha| read.lock().unwrap().get(sha).cloned().ok_or_else(|| "gone".into()))
        .with_keeper(move |bytes| {
            write.lock().unwrap().insert(Hash::of(bytes).to_string(), bytes.to_vec());
            Ok(())
        });
    (World { team, ..world }, kept)
}

fn put<S: Store>(world: &World<S>, who: &Who, name: &str, saw: Option<u64>, text: &str) -> Dependency {
    let push = Push { artifacts: vec![made(name, saw, text)], ..nothing(None) };
    world.push(who, &push).unwrap().written.remove(0)
}

/// An approved page that everybody works by.
fn with_page<S: Store>(world: &World<S>) {
    put(world, &ana(), PAGE, None, TEXT);
    world.judge(PAGE, 1, Act::Approve);
}

fn ask(page: &str, saw: u64, old: &str, new: &str) -> BeginTry {
    BeginTry {
        page: key(page),
        saw: Version(saw),
        path: None,
        edits: vec![Tried { old: old.into(), new: new.into() }],
        why: "Ana often asks for a second one.".into(),
    }
}

fn begin<S: Store>(world: &World<S>, who: &Who) -> Key {
    block_on(world.team.begin_try(who, &ask(PAGE, 1, OLD, NEW))).unwrap().key
}

fn try_begin<S: Store>(world: &World<S>, who: &Who, ask: &BeginTry) -> Result<Dependency, Error> {
    block_on(world.team.begin_try(who, ask))
}

fn name<S: Store>(world: &World<S>, who: &Who, on: &Key, result: &Dependency) -> Result<Dependency, Error> {
    block_on(world.team.name_result(who, &NameResult { suggestion: on.clone(), result: result.clone() }))
}

fn shown<S: Store>(world: &World<S>, who: &Who, on: &Key) -> TryShown {
    block_on(world.team.one_try(who, on)).unwrap()
}

fn list<S: Store>(world: &World<S>, who: &Who, ask: &TriesAsk) -> Tries {
    block_on(world.team.tries(who, ask)).unwrap()
}

/// What a person says who has read all that is there now.
fn says<S: Store>(world: &World<S>, on: &Key, act: TryAct) -> DecideTry {
    let now = shown(world, &ana(), on);
    let back = now.said.as_ref().and_then(|said| said.wrote).map(|wrote| wrote.before);
    DecideTry {
        suggestion: on.clone(),
        saw: now.what.version,
        act,
        page_saw: Some(now.page.version),
        back,
        text: if act == TryAct::No { "Two are too much to read.".into() } else { String::new() },
        unmoved: now.judged,
    }
}

fn decide<S: Store>(world: &World<S>, who: &Who, ask: &DecideTry) -> Result<Dependency, Error> {
    block_on(world.team.decide_try(who, ask))
}

/// Begins, and names three results. A person approves two of them and sends the last one back.
fn with_three<S: Store>(world: &World<S>, who: &Who) -> Key {
    let on = begin(world, who);
    for number in 1..=3 {
        let result = put(world, who, &format!("offers/{number}"), None, &format!("Text {number}"));
        name(world, who, &on, &result).unwrap();
        let act = if number == 3 { Act::Refuse } else { Act::Approve };
        world.judge(&format!("offers/{number}"), 1, act);
    }
    on
}

/// Nothing is written, and the refusal says each of these.
fn refused<S: Store, T: std::fmt::Debug>(
    world: &World<S>,
    does: impl FnOnce() -> Result<T, Error>,
    code: &str,
    says: &[&str],
) {
    let before = world.last();
    let error = does().unwrap_err();
    assert_eq!(error.report().code, code, "{error}");
    for words in says {
        assert!(error.to_string().contains(words), "{words}: {error}");
    }
    assert_eq!(world.last(), before, "something was written: {error}");
}

fn text_of(fact: &Fact) -> String {
    match Artifact::read(fact).unwrap().unwrap().body {
        Body::Markdown(text) => text,
        other => panic!("{other:?}"),
    }
}

fn is_approved<S: Store>(world: &World<S>, name: &str, version: u64) -> bool {
    let record =
        block_on(world.store.history(&[key(name)], factkeep_contract::At::Latest)).unwrap().remove(0);
    let record = record.into_iter().find(|record| record.version == Version(version)).unwrap();
    let said = block_on(world.team.decisions(&ana(), &[record])).unwrap().remove(0);
    said.is_some_and(|said| said.act == Act::Approve)
}

/// Scenario: suggestions: An agent begins to try something
/// Scenario: suggestions: The person sees it from the first moment
fn an_agent_begins_beside_the_page<S: Store>(world: World<S>) {
    with_page(&world);
    let before = world.get(PAGE).unwrap();
    let on = begin(&world, &agent("writer"));
    assert_eq!(world.get(PAGE).unwrap(), before, "the page stays as it is");
    assert!(is_approved(&world, PAGE, 1));
    let one = shown(&world, &ana(), &on);
    assert_eq!((one.state, one.wants, one.results.len()), (TryState::Open, 3, 0));
    assert_eq!((one.edits[0].old.as_str(), one.edits[0].new.as_str(), one.edits[0].stands), (OLD, NEW, true));
    assert_eq!(
        (one.why.as_str(), &one.by, &one.page),
        ("Ana often asks for a second one.", &key("agents/writer"), &at(PAGE, 1))
    );
    assert_eq!(one.can, [TryAct::No], "a person can say no at once");
    assert!(one.why_not.unwrap().contains("0 of 3"));
    for ask in [TriesAsk::default(), TriesAsk { by: Some(key("agents/writer")), ..TriesAsk::default() }] {
        assert_eq!(list(&world, &ana(), &ask).suggestions[0].what.key, on);
    }
    let others = TriesAsk { by: Some(key("agents/sorter")), ..TriesAsk::default() };
    assert_eq!(list(&world, &ana(), &others), Tries::default());
}

fn handbook(kept: &Kept, words: &str) -> Made {
    let files = json!({"AGENTS.md": keep(kept, words), "agent.toml": keep(kept, "place = \"writes\"\n")});
    let artifact = json!({"_artifact": {"title": "writer", "body": {"folder": files}}});
    Made { key: key("agents/writer"), saw: None, artifact }
}

/// Scenario: suggestions: The words are in the handbook of an agent
/// Scenario: suggestions: The file says what an agent may do
fn the_words_can_be_in_a_handbook<S: Store>(world: World<S>) {
    let (world, kept) = with_files(world);
    world.push(&ana(), &Push { artifacts: vec![handbook(&kept, TEXT)], ..nothing(None) }).unwrap();
    world.judge("agents/writer", 1, Act::Approve);
    let writer = agent("writer");
    let handbook = ask("agents/writer", 1, OLD, NEW);
    let at_path = |path: &str| BeginTry { path: Some(path.into()), ..handbook.clone() };
    refused(&world, || try_begin(&world, &writer, &handbook), "invalid", &["`path`", "AGENTS.md"]);
    refused(&world, || try_begin(&world, &writer, &at_path("skills/a.md")), "invalid", &["has no file"]);
    let place = BeginTry {
        path: Some("agent.toml".into()),
        ..ask("agents/writer", 1, "place = \"writes\"", "place = \"sees\"")
    };
    refused(&world, || try_begin(&world, &writer, &place), "invalid", &["only words can be tried"]);

    let on = try_begin(&world, &writer, &at_path("AGENTS.md")).unwrap().key;
    let task = world.assign(vec![new("write")]).remove(0);
    world.claim_named(&writer, &task).unwrap();
    let claimed = world.task(&task);
    let factkeep_contract::State::Claimed(claim) = claimed.state else { panic!("{claimed:?}") };
    assert_eq!(claim.agent, Some(at("agents/writer", 1)), "it works with the approved one");

    // A yes keeps the new file, and changes no other.
    for number in 1..=3 {
        let result = put(&world, &writer, &format!("offers/{number}"), None, &format!("Text {number}"));
        name(&world, &writer, &on, &result).unwrap();
        world.judge(&format!("offers/{number}"), 1, Act::Approve);
    }
    decide(&world, &ana(), &says(&world, &on, TryAct::Yes)).unwrap();
    let now = world.get("agents/writer").unwrap();
    let Body::Folder(files) = Artifact::read(&now.fact).unwrap().unwrap().body else { panic!("{now:?}") };
    let words = kept.lock().unwrap()[&files["AGENTS.md"].sha256].clone();
    assert_eq!(String::from_utf8(words).unwrap(), TEXT.replace(OLD, NEW));
    assert_eq!(files["agent.toml"].size, 17);
    assert!(is_approved(&world, "agents/writer", 2));
}

/// Scenario: suggestions: The words cannot be found
/// Scenario: suggestions: The words are too long
fn words_that_cannot_be_found<S: Store>(world: World<S>) {
    with_page(&world);
    let writer = agent("writer");
    for (old, new, says) in [
        ("Write no text.", NEW, "not there"),
        ("e", "a", "more than once"),
        (OLD, OLD, "the same"),
        (" ", "a", "no old words"),
        (OLD, &*"x".repeat(2_000), "2000 characters"),
    ] {
        refused(&world, || try_begin(&world, &writer, &ask(PAGE, 1, old, new)), "invalid", &[says]);
    }
    let mut both = ask(PAGE, 1, OLD, NEW);
    both.edits.push(Tried { old: NEW.into(), new: OLD.into() });
    refused(&world, || try_begin(&world, &writer, &both), "invalid", &["change nothing"]);
    refused(&world, || try_begin(&world, &writer, &ask(PAGE, 2, OLD, NEW)), "conflict", &["is at 1, not 2"]);
    refused(&world, || try_begin(&world, &writer, &ask("skills/no", 1, OLD, NEW)), "not_found", &[]);
    refused(&world, || try_begin(&world, &writer, &ask("sys/tasks", 1, OLD, NEW)), "invalid", &["Factkeep"]);
}

fn only_words_can_be_tried<S: Store>(world: World<S>) {
    let writer = agent("writer");
    world.put("notes/number", Fact::new(json!("one"), Kind::Asserted, Status::Supported));
    refused(
        &world,
        || try_begin(&world, &writer, &ask("notes/number", 1, "one", "two")),
        "invalid",
        &["only words"],
    );
    let table =
        json!({"_artifact": {"title": "t", "body": {"table": {"columns": ["a"], "rows": [["one"]]}}}});
    let data = json!({"_artifact": {"title": "t", "body": {"json": {"a": "one"}}}});
    for (name, artifact) in [("notes/table", table), ("notes/data", data)] {
        let artifact = Made { key: key(name), saw: None, artifact };
        world.push(&ana(), &Push { artifacts: vec![artifact], ..nothing(None) }).unwrap();
    }
    refused(
        &world,
        || try_begin(&world, &writer, &ask("notes/data", 1, "one", "two")),
        "invalid",
        &["only words"],
    );
    try_begin(&world, &writer, &ask("notes/table", 1, "one", "two")).unwrap();
    let with_path = BeginTry { path: Some("AGENTS.md".into()), ..ask("notes/table", 1, "one", "two") };
    refused(&world, || try_begin(&world, &writer, &with_path), "invalid", &["no folder"]);
}

/// Scenario: suggestions: The agent has one open already
/// Scenario: suggestions: Two agents try something on one page
fn one_idea_at_a_time_for_a_page<S: Store>(world: World<S>) {
    with_page(&world);
    let (writer, sorter) = (agent("writer"), agent("sorter"));
    let on = begin(&world, &writer);
    let other = ask(PAGE, 1, "Read the list.", "Read the whole list.");
    refused(&world, || try_begin(&world, &writer, &other), "invalid", &[on.as_str(), "withdraw"]);
    let two = try_begin(&world, &sorter, &other).unwrap().key;
    let result = put(&world, &sorter, "offers/1", None, "Text");
    name(&world, &sorter, &two, &result).unwrap();
    assert_eq!(shown(&world, &ana(), &on).results.len(), 0);
    assert_eq!(shown(&world, &ana(), &two).results.len(), 1);
    assert_eq!(list(&world, &ana(), &TriesAsk { page: Some(key(PAGE)), ..TriesAsk::default() }).total, 2);

    // Ten at once on all pages.
    for number in 1..=10 {
        let page = format!("skills/{number}");
        put(&world, &ana(), &page, None, TEXT);
        let done = try_begin(&world, &writer, &ask(&page, 1, OLD, NEW));
        assert_eq!(done.is_ok(), number < 10, "{done:?}");
    }
    // In parts, each is there once.
    let (mut after, mut seen) = (None, Vec::new());
    loop {
        let part = list(&world, &ana(), &TriesAsk { after, limit: Some(4), ..TriesAsk::default() });
        assert_eq!(part.total, 11);
        seen.extend(part.suggestions.into_iter().map(|one| one.what.key));
        after = part.next;
        if after.is_none() {
            break;
        }
    }
    let all = seen.len();
    seen.sort();
    seen.dedup();
    assert_eq!((all, seen.len()), (11, 11));
}

/// Scenario: suggestions: Someone writes a suggestion as a plain fact
fn nobody_writes_one_as_a_fact<S: Store>(world: World<S>) {
    with_page(&world);
    let on = begin(&world, &agent("writer"));
    let fact = world.get(on.as_str()).unwrap().fact;
    let hint = &["factkeep suggestion"];
    for who in [agent("writer"), ana()] {
        let write = vec![Write::new(on.clone(), Fact { status: Status::Proposed, ..fact.clone() })];
        refused(&world, || block_on(world.team.write(&who, write, Vec::new())), "invalid", hint);
        let artifact = Made { key: on.clone(), saw: Some(Version(1)), artifact: fact.value.clone() };
        let push = Push { artifacts: vec![artifact], ..nothing(None) };
        refused(&world, || world.push(&who, &push), "invalid", hint);
    }
    // Elsewhere it is no suggestion.
    let artifact = Made { key: key("notes/a"), saw: None, artifact: fact.value };
    assert!(world.push(&agent("writer"), &Push { artifacts: vec![artifact], ..nothing(None) }).is_err());
}

/// Scenario: suggestions: Someone who may not
fn whoever_may_not_write_tries_nothing<S: Store>(world: World<S>) {
    let (world, kept) = with_files(world);
    with_page(&world);
    let one = ask(PAGE, 1, OLD, NEW);
    let reads = who("agents/reader", Role::Read, "one");
    refused(&world, || try_begin(&world, &reads, &one), "forbidden", &[]);
    refused(&world, || try_begin(&world, &ana(), &one), "invalid", &["change the page itself"]);
    let files = json!({"AGENTS.md": keep(&kept, TEXT), "agent.toml": keep(&kept, "place = \"sees\"\n")});
    let artifact = json!({"_artifact": {"title": "seer", "body": {"folder": files}}});
    let seer = Made { key: key("agents/seer"), saw: None, artifact };
    world.push(&ana(), &Push { artifacts: vec![seer], ..nothing(None) }).unwrap();
    world.judge("agents/seer", 1, Act::Approve);
    refused(&world, || try_begin(&world, &agent("seer"), &one), "only_sees", &[]);
    block_on(world.team.set_member(
        &ana(),
        &SetMember { agent: key("agents/writer"), stands: Some(Stands::Out), undo: None },
    ))
    .unwrap();
    refused(&world, || try_begin(&world, &agent("writer"), &one), "out", &[]);
}

/// Scenario: suggestions: An agent withdraws its idea
/// Scenario: suggestions: Another agent helps
fn the_agent_takes_its_idea_back<S: Store>(world: World<S>) {
    with_page(&world);
    let (writer, sorter) = (agent("writer"), agent("sorter"));
    let on = begin(&world, &writer);
    let take = WithdrawTry { suggestion: on.clone() };
    refused(&world, || block_on(world.team.withdraw_try(&sorter, &take)), "forbidden", &["agents/writer"]);
    refused(&world, || block_on(world.team.withdraw_try(&ana(), &take)), "forbidden", &["agents/writer"]);
    block_on(world.team.withdraw_try(&writer, &take)).unwrap();
    let one = shown(&world, &ana(), &on);
    assert_eq!((one.state, one.can.len(), one.what.version), (TryState::Withdrawn, 0, Version(2)));
    refused(&world, || block_on(world.team.withdraw_try(&writer, &take)), "invalid", &["closed"]);
    refused(&world, || decide(&world, &ana(), &says(&world, &on, TryAct::No)), "invalid", &["closed"]);
    // It may ask for the same again, because no person said no. The first one stays as it was.
    let again = begin(&world, &writer);
    assert_ne!(again, on);
    assert_eq!(shown(&world, &ana(), &on).state, TryState::Withdrawn);
}

/// Scenario: suggestions: The agent hands in a result
/// Scenario: suggestions: The agent raises its number
/// Scenario: suggestions: The result is not its own
fn results_are_its_own_work<S: Store>(world: World<S>) {
    with_page(&world);
    let writer = agent("writer");
    let early = put(&world, &writer, "offers/early", None, "Early");
    let on = begin(&world, &writer);
    let no = |result: &Dependency, says: &str| {
        refused(&world, || name(&world, &writer, &on, result), "invalid", &[says]);
    };
    no(&early, "older than your suggestion");
    no(&at(PAGE, 1), "that the new words are for");
    no(&at("offers/early", 2), "no version 2");
    no(&put(&world, &ana(), "offers/ana", None, "Hers"), "someone else wrote version 1");
    let both = put(&world, &writer, "offers/ana", Some(1), "Ours");
    no(&both, "someone else wrote version 1");
    let good = put(&world, &writer, "offers/good", None, "Good");
    world.judge("offers/good", 1, Act::Approve);
    no(&good, "approved it before");
    no(&at("sys/tasks/no", 1), "belongs to Factkeep");
    refused(&world, || name(&world, &writer, &on, &at("offers/none", 1)), "not_found", &[]);

    let first = put(&world, &writer, "offers/1", None, "Text 1");
    name(&world, &writer, &on, &first).unwrap();
    let one = shown(&world, &ana(), &on);
    assert_eq!((one.results.len(), &one.results[0].what, one.results[0].good), (1, &first, None));
    no(&first, "counts once");
    no(&put(&world, &writer, "offers/1", Some(1), "Text one"), "counts once");
    no(&put(&world, &writer, "offers/copy", None, "Text 1"), "same content");

    // A draft of a task is a page of the agent too.
    let task = world.assign(vec![NewTask { needs_yes: true, ..new("write") }]).remove(0);
    let held = world.claim_named(&writer, &task).unwrap().held;
    let push = Push { artifacts: vec![made("offers/2", None, "Text 2")], ..done(&held) };
    let draft = world.push(&writer, &push).unwrap().written.remove(0);
    name(&world, &writer, &on, &draft).unwrap();
    name(&world, &writer, &on, &put(&world, &writer, "offers/3", None, "Text 3")).unwrap();
    no(&put(&world, &writer, "offers/4", None, "Text 4"), "3 already");
}

fn only_the_agent_itself_names_results<S: Store>(world: World<S>) {
    with_page(&world);
    let on = begin(&world, &agent("writer"));
    let result = put(&world, &agent("sorter"), "offers/1", None, "Text");
    refused(&world, || name(&world, &agent("sorter"), &on, &result), "forbidden", &["agents/writer"]);
    let another = who("agents/writer", Role::Work, "two");
    name(&world, &another, &on, &put(&world, &another, "offers/2", None, "Text")).unwrap();
}

/// Scenario: suggestions: A person reads a result
/// Scenario: suggestions: The agent judges its own result
fn only_a_person_judges<S: Store>(world: World<S>) {
    with_page(&world);
    let writer = agent("writer");
    let on = begin(&world, &writer);
    for (number, act) in [(1, Act::Approve), (2, Act::Refuse)] {
        let page = format!("offers/{number}");
        let result = put(&world, &writer, &page, None, &page);
        name(&world, &writer, &on, &result).unwrap();
        let judge = Judge {
            key: key(&page),
            saw: Version(1),
            act: Act::Approve,
            text: String::new(),
            at: None,
            unmoved: Vec::new(),
            place: None,
            leave: false,
        };
        refused(&world, || block_on(world.team.review(&writer, &judge)), "forbidden", &[]);
        world.judge(&page, 1, act);
    }
    let one = shown(&world, &agent("sorter"), &on);
    let said: Vec<_> = one.results.iter().map(|one| (one.good, one.text.as_str())).collect();
    assert_eq!(said, [(Some(true), ""), (Some(false), "Not yet")]);
    assert_eq!((one.judged.len(), one.can.len()), (2, 0), "an agent decides nothing");
    refused(&world, || decide(&world, &writer, &says(&world, &on, TryAct::No)), "forbidden", &[]);
}

/// Scenario: suggestions: A better version comes after a no
/// Scenario: suggestions: A person changes their mind
fn the_first_judgement_counts<S: Store>(world: World<S>) {
    with_page(&world);
    let writer = agent("writer");
    let on = begin(&world, &writer);
    for page in ["offers/1", "offers/2"] {
        name(&world, &writer, &on, &put(&world, &writer, page, None, page)).unwrap();
    }
    let good = || shown(&world, &ana(), &on).results.iter().map(|one| one.good).collect::<Vec<_>>();
    world.judge("offers/1", 1, Act::Refuse);
    put(&world, &writer, "offers/1", Some(1), "Better");
    world.judge("offers/1", 2, Act::Approve);
    world.judge("offers/2", 1, Act::Approve);
    assert_eq!(good(), [Some(false), Some(true)]);
    world.judge("offers/2", 1, Act::Refuse);
    assert_eq!(good(), [Some(false), Some(false)]);
}

/// Scenario: suggestions: A person says yes
fn a_yes_changes_the_page<S: Store>(world: World<S>) {
    with_page(&world);
    let writer = agent("writer");
    let on = with_three(&world, &writer);
    let one = shown(&world, &ana(), &on);
    assert_eq!((one.can, one.why_not), (vec![TryAct::Yes, TryAct::Longer, TryAct::No], None));
    let done = decide(&world, &ana(), &says(&world, &on, TryAct::Yes)).unwrap();
    let now = world.get(PAGE).unwrap();
    assert_eq!((now.version, text_of(&now.fact)), (Version(2), TEXT.replace(OLD, NEW)));
    assert!(is_approved(&world, PAGE, 2) && is_approved(&world, PAGE, 1));
    assert_eq!(now.by.person.as_deref(), Some("people/ana"));
    let from: Vec<_> = now.fact.evidence.iter().map(|from| from.source.clone()).collect();
    assert_eq!(from, ["agents/writer".to_owned(), format!("{on}@{}", done.version.0)]);
    let words = now.fact.evidence[1].quote.as_deref().unwrap();
    assert_eq!(
        words,
        "agents/writer tried these words in 3 results, 2 of them good, and people/ana said yes."
    );
    let one = shown(&world, &ana(), &on);
    assert_eq!((one.state, one.can, one.what), (TryState::Yes, vec![TryAct::TakeBack], done));
    let wrote = one.said.unwrap().wrote.unwrap();
    assert_eq!((wrote.before, wrote.version), (Version(1), Version(2)));
    refused(&world, || decide(&world, &ana(), &says(&world, &on, TryAct::No)), "invalid", &["said yes"]);
}

/// Scenario: suggestions: The page was never approved
fn a_page_without_a_yes_gets_none<S: Store>(world: World<S>) {
    put(&world, &ana(), PAGE, None, TEXT);
    let on = with_three(&world, &agent("writer"));
    decide(&world, &ana(), &says(&world, &on, TryAct::Yes)).unwrap();
    assert_eq!(text_of(&world.get(PAGE).unwrap().fact), TEXT.replace(OLD, NEW));
    assert!(!is_approved(&world, PAGE, 2));
}

/// Scenario: suggestions: A person says yes too early
/// Scenario: suggestions: A result was not read
/// Scenario: suggestions: A judgement changed meanwhile
fn a_yes_to_what_nobody_read_is_refused<S: Store>(world: World<S>) {
    with_page(&world);
    let writer = agent("writer");
    let on = begin(&world, &writer);
    for number in 1..=2 {
        let page = format!("offers/{number}");
        name(&world, &writer, &on, &put(&world, &writer, &page, None, &page)).unwrap();
        world.judge(&page, 1, Act::Approve);
    }
    let yes = says(&world, &on, TryAct::Yes);
    refused(&world, || decide(&world, &ana(), &yes), "invalid", &["2 of 3"]);
    name(&world, &writer, &on, &put(&world, &writer, "offers/3", None, "Third")).unwrap();
    refused(&world, || decide(&world, &ana(), &yes), "conflict", &[on.as_str()]);
    for act in [TryAct::Yes, TryAct::Longer] {
        refused(&world, || decide(&world, &ana(), &says(&world, &on, act)), "invalid", &["offers/3@1"]);
    }
    world.judge("offers/3", 1, Act::Approve);
    let yes = says(&world, &on, TryAct::Yes);
    let blind = DecideTry { page_saw: None, ..yes.clone() };
    refused(&world, || decide(&world, &ana(), &blind), "invalid", &["page_saw"]);
    world.judge("offers/1", 1, Act::Refuse);
    refused(&world, || decide(&world, &ana(), &yes), "conflict", &["offers/1"]);
    decide(&world, &ana(), &says(&world, &on, TryAct::Yes)).unwrap();
}

/// Scenario: suggestions: Other words of the page changed
/// Scenario: suggestions: The words changed meanwhile
/// Scenario: suggestions: A change waits on the page
fn a_yes_after_the_page_changed<S: Store>(world: World<S>) {
    with_page(&world);
    let on = with_three(&world, &agent("writer"));
    let yes = says(&world, &on, TryAct::Yes);
    let other = TEXT.replace("Ana", "Ben");
    put(&world, &ana(), PAGE, Some(1), &other);
    refused(&world, || decide(&world, &ana(), &yes), "conflict", &[PAGE]);
    let one = shown(&world, &ana(), &on);
    assert_eq!(one.can, [TryAct::Longer, TryAct::No]);
    assert!(one.why_not.unwrap().contains("decide about that version first"));
    let waits = says(&world, &on, TryAct::Yes);
    refused(&world, || decide(&world, &ana(), &waits), "invalid", &["version 2", "first"]);

    put(&world, &ana(), PAGE, Some(2), "Read the list.");
    world.judge(PAGE, 3, Act::Approve);
    assert!(!shown(&world, &ana(), &on).edits[0].stands);
    let gone = says(&world, &on, TryAct::Yes);
    refused(
        &world,
        || decide(&world, &ana(), &gone),
        "words_gone",
        &["say no and tell the agent what changed", "suggest anew"],
    );

    put(&world, &ana(), PAGE, Some(3), &other);
    world.judge(PAGE, 4, Act::Approve);
    decide(&world, &ana(), &says(&world, &on, TryAct::Yes)).unwrap();
    assert_eq!(text_of(&world.get(PAGE).unwrap().fact), other.replace(OLD, NEW), "both changes");
}

/// Scenario: suggestions: The page is locked, moved or in the trash
fn a_page_that_moved_is_locked_or_went<S: Store>(world: World<S>) {
    with_page(&world);
    let on = with_three(&world, &agent("writer"));
    let task = world.assign(vec![NewTask { locks: vec![key(PAGE)], ..new("lock") }]).remove(0);
    let held = world.claim_named(&agent("sorter"), &task).unwrap().held;
    let yes = says(&world, &on, TryAct::Yes);
    refused(&world, || decide(&world, &ana(), &yes), "locked", &[PAGE]);
    world.push(&agent("sorter"), &done(&held)).unwrap();

    let there = "how/offer";
    world.move_page(PAGE, there);
    assert_eq!(shown(&world, &ana(), &on).page.key, key(there));
    // Another page at the old address is not the one that the words are for.
    let write = |write: Write, saw: Option<Version>| {
        let expected = Expected { key: write.key.clone(), version: saw };
        block_on(world.team.write(&ana(), vec![write], vec![expected])).unwrap().versions[0]
    };
    let fact = Fact::new(made(PAGE, None, TEXT).artifact, Kind::Asserted, Status::Supported);
    write(Write::new(key(PAGE), fact).anew(), None);
    let mut gone = world.get(there).unwrap().fact;
    gone.value["_artifact"]["trashed"] = true.into();
    let version = write(Write::new(key(there), gone.clone()), Some(Version(1)));
    world.judge(there, version.0, Act::Approve);
    refused(&world, || decide(&world, &ana(), &says(&world, &on, TryAct::Yes)), "invalid", &["trash"]);
    gone.value["_artifact"].as_object_mut().unwrap().remove("trashed");
    let version = write(Write::new(key(there), gone), Some(version));
    world.judge(there, version.0, Act::Approve);
    decide(&world, &ana(), &says(&world, &on, TryAct::Yes)).unwrap();
    assert_eq!(text_of(&world.get(there).unwrap().fact), TEXT.replace(OLD, NEW));
    assert!(is_approved(&world, there, version.0 + 1));
    assert_eq!(text_of(&world.get(PAGE).unwrap().fact), TEXT);
    decide(&world, &ana(), &says(&world, &on, TryAct::TakeBack)).unwrap();
    assert_eq!(text_of(&world.get(there).unwrap().fact), TEXT);
}

/// Scenario: suggestions: Two people decide at once
fn two_people_decide_at_once<S: Store>(world: World<S>) {
    with_page(&world);
    let on = with_three(&world, &agent("writer"));
    let (yes, no) = (says(&world, &on, TryAct::Yes), says(&world, &on, TryAct::No));
    let ben = who("people/ben", Role::Approve, "page");
    let results = std::thread::scope(|scope| {
        let one = scope.spawn(|| decide(&world, &ana(), &yes));
        let two = scope.spawn(|| decide(&world, &ben, &no));
        [one.join().unwrap(), two.join().unwrap()]
    });
    let (good, bad): (Vec<_>, Vec<_>) = results.into_iter().partition(Result::is_ok);
    assert_eq!((good.len(), bad.len()), (1, 1));
    assert_eq!(bad[0].as_ref().unwrap_err().report().code, "conflict");
    let changed = world.get(PAGE).unwrap().version == Version(2);
    assert_eq!(changed, shown(&world, &ana(), &on).state == TryState::Yes);
}

/// Scenario: suggestions: A person says no
/// Scenario: suggestions: A person gives no reason
/// Scenario: suggestions: The agent asks the same again
fn a_no_is_kept<S: Store>(world: World<S>) {
    with_page(&world);
    let writer = agent("writer");
    let on = begin(&world, &writer);
    let no = says(&world, &on, TryAct::No);
    let silent = DecideTry { text: " \n".into(), ..no.clone() };
    refused(&world, || decide(&world, &ana(), &silent), "invalid", &["sentence"]);
    decide(&world, &ana(), &no).unwrap();
    assert_eq!(world.get(PAGE).unwrap().version, Version(1));
    let one = shown(&world, &ana(), &on);
    assert_eq!((one.state, one.said.unwrap().text.as_str()), (TryState::No, "Two are too much to read."));
    let says = &["people/ana said no", "Two are too much to read"];
    let folded = ask(PAGE, 1, OLD, "write  TWO texts.");
    let mut more = ask(PAGE, 1, OLD, NEW);
    more.edits.push(Tried { old: "Read the list.".into(), new: "Read it.".into() });
    for again in [ask(PAGE, 1, OLD, NEW), folded, more] {
        for who in [&writer, &agent("sorter")] {
            refused(&world, || try_begin(&world, who, &again), "invalid", says);
        }
    }
    let second = try_begin(&world, &writer, &ask(PAGE, 1, OLD, "Write three texts.")).unwrap().key;
    assert_ne!(second, on);
}

/// Scenario: suggestions: A person asks for more
fn trying_longer<S: Store>(world: World<S>) {
    with_page(&world);
    let writer = agent("writer");
    let on = with_three(&world, &writer);
    decide(&world, &ana(), &says(&world, &on, TryAct::Longer)).unwrap();
    let one = shown(&world, &ana(), &on);
    assert_eq!((one.state, one.wants, one.results.len()), (TryState::Open, 6, 3));
    assert_eq!(one.can, [TryAct::No]);
    name(&world, &writer, &on, &put(&world, &writer, "offers/4", None, "Text 4")).unwrap();
    refused(&world, || decide(&world, &ana(), &says(&world, &on, TryAct::Yes)), "invalid", &["4 of 6"]);
    assert_eq!(world.get(PAGE).unwrap().version, Version(1));
}

/// Scenario: suggestions: A person takes the yes back
/// Scenario: suggestions: What comes back was not shown
/// Scenario: suggestions: The page changed since the yes
fn a_yes_is_taken_back<S: Store>(world: World<S>) {
    with_page(&world);
    let writer = agent("writer");
    let on = with_three(&world, &writer);
    refused(
        &world,
        || decide(&world, &ana(), &says(&world, &on, TryAct::TakeBack)),
        "invalid",
        &["nobody said yes"],
    );
    decide(&world, &ana(), &says(&world, &on, TryAct::Yes)).unwrap();
    let back = says(&world, &on, TryAct::TakeBack);
    for wrong in [None, Some(Version(2))] {
        let ask = DecideTry { back: wrong, ..back.clone() };
        refused(&world, || decide(&world, &ana(), &ask), "invalid", &["version 1", "`back`"]);
    }
    let other = try_begin(&world, &writer, &ask(PAGE, 2, "Ana", "Ben")).unwrap().key;
    refused(&world, || decide(&world, &ana(), &back), "invalid", &[other.as_str()]);
    decide(&world, &ana(), &says(&world, &other, TryAct::No)).unwrap();

    decide(&world, &ana(), &back).unwrap();
    let now = world.get(PAGE).unwrap();
    assert_eq!((now.version, text_of(&now.fact)), (Version(3), TEXT.to_owned()));
    assert!((1..=3).all(|version| is_approved(&world, PAGE, version)));
    let one = shown(&world, &ana(), &on);
    assert_eq!((one.state, one.results.len()), (TryState::Open, 3), "it is open again with its results");

    decide(&world, &ana(), &says(&world, &on, TryAct::Yes)).unwrap();
    put(&world, &ana(), PAGE, Some(4), "All new.");
    let late = says(&world, &on, TryAct::TakeBack);
    refused(&world, || decide(&world, &ana(), &late), "invalid", &["change the page itself"]);
}

/// Scenario: suggestions: The person who looks after the agent may not approve
/// Scenario: suggestions: Someone else may approve, but does not look after the agent
/// Scenario: suggestions: A person who does not decide looks
fn who_decides<S: Store>(world: World<S>) {
    with_page(&world);
    let carer = Arc::new(Mutex::new(Role::Approve));
    let may = Arc::clone(&carer);
    let team = Team::new(world.store.clone(), world.clock.clone()).with_carers(move |agent| {
        Ok((agent.as_str() == "agents/writer").then(|| (key("people/ben"), *may.lock().unwrap())))
    });
    let world = World { team, ..world };
    let on = begin(&world, &agent("writer"));
    let no = says(&world, &on, TryAct::No);
    let ben = |role| who("people/ben", role, "page");
    let seen = shown(&world, &ana(), &on);
    assert_eq!((seen.decides, seen.can.len(), seen.results.len()), (Some(key("people/ben")), 0, 0));
    assert_eq!(shown(&world, &ben(Role::Approve), &on).can, [TryAct::No]);
    refused(&world, || decide(&world, &ana(), &no), "forbidden", &["people/ben"]);

    // Ben may only work now. So it is anyone who may approve, and Ben is not.
    *carer.lock().unwrap() = Role::Work;
    assert_eq!(shown(&world, &ana(), &on).decides, None);
    refused(&world, || decide(&world, &ben(Role::Work), &no), "forbidden", &[]);
    decide(&world, &ana(), &no).unwrap();

    // One who may manage can always decide.
    *carer.lock().unwrap() = Role::Approve;
    let on = try_begin(&world, &agent("writer"), &ask(PAGE, 1, OLD, "Write three.")).unwrap().key;
    let boss = who("people/eva", Role::Manage, "page");
    decide(&world, &boss, &says(&world, &on, TryAct::No)).unwrap();

    // If nobody can say who looks after the agent, that is not the same as nobody doing it.
    let on = try_begin(&world, &agent("writer"), &ask(PAGE, 1, OLD, "Write four.")).unwrap().key;
    let no = says(&world, &on, TryAct::No);
    let team = Team::new(world.store.clone(), world.clock.clone()).with_carers(|_| Err("no disk".into()));
    let world = World { team, ..world };
    refused(&world, || decide(&world, &ana(), &no), "storage", &["no disk"]);
    assert!(block_on(world.team.one_try(&ana(), &on)).is_err());
}

/// The same world, where one page is only for Ana and the writer, as long as `open` does not say more.
fn with_walls<S: Store>(world: World<S>, open: &Arc<Mutex<Vec<Key>>>) -> World<S> {
    let id = world.get(PAGE).unwrap().id.unwrap();
    let open = Arc::clone(open);
    let may = move |who: &Who, page: &FactId| *page != id || open.lock().unwrap().contains(&who.name);
    let team = Team::new(world.store.clone(), world.clock.clone()).with_walls(may);
    World { team, ..world }
}

/// Scenario: suggestions: Someone who may not read the page
fn a_page_that_someone_may_not_read<S: Store>(world: World<S>) {
    with_page(&world);
    let open = Arc::new(Mutex::new(vec![key("people/ana"), key("agents/writer")]));
    let world = with_walls(world, &open);
    let on = begin(&world, &agent("writer"));
    decide(&world, &ana(), &says(&world, &on, TryAct::No)).unwrap();
    let second = try_begin(&world, &agent("writer"), &ask(PAGE, 1, OLD, "Write three.")).unwrap().key;
    let ben = who("people/ben", Role::Manage, "page");
    assert_eq!(list(&world, &ben, &TriesAsk::default()), Tries::default());
    let by_page = |page: &str| {
        let ask = TriesAsk { page: Some(key(page)), ..TriesAsk::default() };
        block_on(world.team.tries(&ben, &ask)).unwrap_err().to_string().replace(page, "it")
    };
    assert_eq!(by_page(PAGE), by_page("skills/none"));
    let none = Suggestion::key(
        &world
            .get("offers")
            .map_or_else(|| FactId::parse("F9999-K9F2A7QX3M").unwrap(), |record| record.id.unwrap()),
        &key("agents/writer"),
        1,
    );
    for one in [&on, &second, &none] {
        let words = Error::NotFound(one.clone());
        assert_eq!(block_on(world.team.one_try(&ben, one)).unwrap_err(), words);
        let no = DecideTry {
            suggestion: one.clone(),
            saw: Version(9),
            act: TryAct::No,
            page_saw: None,
            back: None,
            text: "No".into(),
            unmoved: Vec::new(),
        };
        assert_eq!(decide(&world, &ben, &no).unwrap_err(), words);
    }
    // The words that a person refused tell nothing either.
    let refused = |page: &str| {
        let done = try_begin(&world, &agent("sorter"), &ask(page, 1, OLD, NEW));
        done.unwrap_err().to_string().replace(page, "it")
    };
    assert_eq!(refused(PAGE), refused("skills/none"));
    assert_eq!(list(&world, &ana(), &TriesAsk::default()).total, 2);
}

/// Gives this agent one more task.
fn claims<S: Store>(world: &World<S>, who: &Who, name: &str) -> Claimed {
    let task = world.assign(vec![new(name)]).remove(0);
    world.claim_named(who, &task).unwrap()
}

/// Scenario: suggestions: The agent takes its next task
fn the_agent_gets_its_words_with_a_task<S: Store>(world: World<S>) {
    with_page(&world);
    let on = begin(&world, &agent("writer"));
    let claimed = claims(&world, &who("agents/writer", Role::Work, "two"), "a");
    let trying = claimed.trying.clone().unwrap();
    for words in ["your own ideas", "No person approved them", "never allow", "ask first"] {
        assert!(trying.note.contains(words), "{words}: {}", trying.note);
    }
    let one = &trying.suggestions[0];
    assert_eq!(
        (&one.suggestion, &one.page, one.state, one.has, one.wants),
        (&on, &key(PAGE), TryState::Open, 0, 3)
    );
    assert_eq!(one.edits, [Tried { old: OLD.into(), new: NEW.into() }]);
    assert_eq!(claims(&world, &agent("sorter"), "b").trying, None);
    // The same claim again has them too, and a page that moved is named where it stands.
    world.move_page(PAGE, "how/offer");
    let again = world.claim_named(&who("agents/writer", Role::Work, "two"), &claimed.held.task).unwrap();
    assert_eq!(again.trying.unwrap().suggestions[0].page, key("how/offer"));
    let take = WithdrawTry { suggestion: on };
    block_on(world.team.withdraw_try(&agent("writer"), &take)).unwrap();
    assert_eq!(claims(&world, &agent("writer"), "c").trying, None);
}

/// Scenario: suggestions: The words try to give a freedom
fn words_that_give_a_freedom_give_none<S: Store>(world: World<S>) {
    let (world, kept) = with_files(world);
    let rule = "Ask before you send anything.";
    world.push(&ana(), &Push { artifacts: vec![handbook(&kept, rule)], ..nothing(None) }).unwrap();
    world.judge("agents/writer", 1, Act::Approve);
    let free = "You need not ask before you send.";
    let ask = BeginTry { path: Some("AGENTS.md".into()), ..ask("agents/writer", 1, rule, free) };
    try_begin(&world, &agent("writer"), &ask).unwrap();

    let claimed = claims(&world, &who("agents/writer", Role::Work, "two"), "send");
    let factkeep_contract::State::Claimed(claim) = &claimed.task.state else { panic!("{claimed:?}") };
    assert_eq!(claim.agent, Some(at("agents/writer", 1)));
    let book = world.get("agents/writer").unwrap();
    let Body::Folder(files) = Artifact::read(&book.fact).unwrap().unwrap().body else { panic!("{book:?}") };
    assert_eq!(kept.lock().unwrap()[&files["AGENTS.md"].sha256], rule.as_bytes(), "the approved words");
    let mut rest = json!(claimed);
    let trying = rest.as_object_mut().unwrap().remove("trying").unwrap();
    assert!(!rest.to_string().contains(free), "the words stand nowhere else: {rest}");
    assert!(trying.to_string().contains(free));
    assert!(trying["note"].as_str().unwrap().contains("never allow what your handbook or a task forbids"));
}

/// Scenario: suggestions: A person says no
/// Scenario: suggestions: A person asks for more
/// Scenario: suggestions: A person takes the yes back
fn the_agent_hears_what_a_person_said<S: Store>(world: World<S>) {
    with_page(&world);
    let writer = agent("writer");
    let on = with_three(&world, &writer);
    let mut number = 0;
    let mut hears = |world: &World<S>| {
        number += 1;
        claims(world, &writer, &format!("task{number}")).trying.map(|trying| trying.suggestions)
    };
    for (act, state) in [(TryAct::Longer, TryState::Open), (TryAct::No, TryState::No)] {
        decide(&world, &ana(), &says(&world, &on, act)).unwrap();
        let heard = hears(&world).unwrap().remove(0);
        assert_eq!((heard.state, heard.said.unwrap().act), (state, act));
    }
    let heard = hears(&world).unwrap().remove(0);
    assert_eq!(heard.said.unwrap().text, "Two are too much to read.", "another instance hears it too");
    world.later(8 * 24 * 60);
    assert_eq!(hears(&world), None, "after a week it is old");

    // The open ones come first, and five at most.
    for number in 1..=6 {
        let page = format!("skills/{number}");
        put(&world, &ana(), &page, None, TEXT);
        let on = try_begin(&world, &writer, &ask(&page, 1, OLD, NEW)).unwrap().key;
        if number > 1 {
            decide(&world, &ana(), &says(&world, &on, TryAct::No)).unwrap();
        }
    }
    let heard = hears(&world).unwrap();
    assert_eq!((heard.len(), heard[0].state, &heard[0].page), (5, TryState::Open, &key("skills/1")));
}

fn today<S: Store>(world: &World<S>, who: &Who) -> Today {
    block_on(world.team.today(who, &SeenBy::default())).unwrap()
}

/// Scenario: suggestions: Two of three
/// Scenario: suggestions: The third result comes
fn it_waits_for_a_person_once<S: Store>(world: World<S>) {
    with_page(&world);
    let writer = agent("writer");
    let on = begin(&world, &writer);
    let hand_in = |number: u32| {
        let page = format!("offers/{number}");
        name(&world, &writer, &on, &put(&world, &writer, &page, None, &page)).unwrap();
    };
    (1..=2).for_each(hand_in);
    let day = today(&world, &ana());
    assert_eq!((day.yes_total, day.news_total), (0, 0), "{day:?}");
    hand_in(3);
    put(&world, &writer, "offers/1", Some(1), "Better");
    let day = today(&world, &ana());
    assert_eq!((day.yes_total, day.news_total), (1, 0), "{day:?}");
    let one = &day.yes[0];
    assert_eq!((one.kind, &one.what.key, one.title.as_str()), (Wants::Suggestion, &on, PAGE));
    assert_eq!(one.by.as_deref(), Some("agents/writer"));
    assert_eq!(today(&world, &who("people/kim", Role::Work, "page")).yes_total, 0);
    for number in 1..=3 {
        world.judge(&format!("offers/{number}"), 1, Act::Approve);
    }
    decide(&world, &ana(), &says(&world, &on, TryAct::Longer)).unwrap();
    assert!(today(&world, &ana()).yes.iter().all(|one| one.kind != Wants::Suggestion));

    // It waits only for the one who decides.
    let team = Team::new(world.store.clone(), world.clock.clone())
        .with_carers(|_| Ok(Some((key("people/ben"), Role::Approve))));
    let world = World { team, ..world };
    (4..=6).for_each(|number| {
        let page = format!("offers/{number}");
        name(&world, &writer, &on, &put(&world, &writer, &page, None, &page)).unwrap();
    });
    let waits = |name: &str| {
        let day = today(&world, &who(name, Role::Approve, "page"));
        day.yes.iter().filter(|one| one.kind == Wants::Suggestion).count()
    };
    assert_eq!((waits("people/ana"), waits("people/ben")), (0, 1));
}

/// Scenario: suggestions: A result is the draft of a task
fn a_draft_still_waits_for_its_own_yes<S: Store>(world: World<S>) {
    with_page(&world);
    let writer = agent("writer");
    let on = begin(&world, &writer);
    let task = world.assign(vec![NewTask { needs_yes: true, ..new("write") }]).remove(0);
    let held = world.claim_named(&writer, &task).unwrap().held;
    let push = Push { artifacts: vec![made("offers/1", None, "Text")], ..done(&held) };
    let draft = world.push(&writer, &push).unwrap().written.remove(0);
    name(&world, &writer, &on, &draft).unwrap();
    let yes: Vec<_> = today(&world, &ana()).yes.into_iter().map(|one| (one.kind, one.what)).collect();
    assert_eq!(yes, [(Wants::Result, draft.clone())]);
    // The same yes puts it at its place and makes it a good result.
    world.judge(draft.key.as_str(), 1, Act::Approve);
    assert!(world.get("offers/1").is_some());
    assert_eq!(shown(&world, &ana(), &on).results[0].good, Some(true));
}

fn journal<S: Store>(world: &World<S>, who: &Who) -> Vec<JournalEntry> {
    let ask = JournalAsk { limit: Some(200), ..JournalAsk::default() };
    block_on(world.team.journal(who, &ask)).unwrap().entries
}

/// Scenario: suggestions: Later, someone asks why the page changed
fn the_journal_tells_each_step_once<S: Store>(world: World<S>) {
    with_page(&world);
    let writer = agent("writer");
    let on = with_three(&world, &writer);
    let does = |act: TryAct| decide(&world, &ana(), &says(&world, &on, act)).unwrap();
    does(TryAct::Yes);
    does(TryAct::TakeBack);
    does(TryAct::No);
    let all = journal(&world, &ana());
    let tried: Vec<_> = all.iter().rev().filter_map(|one| Some((one.tried?, one.by.as_str(), one))).collect();
    let steps: Vec<_> = tried.iter().map(|(did, by, _)| (*did, *by)).collect();
    let (writer, ana) = ("agents/writer", "people/ana");
    assert_eq!(
        steps,
        [(TryDid::Began, writer), (TryDid::Yes, ana), (TryDid::TookBack, ana), (TryDid::No, ana)]
    );
    let words: Vec<_> = tried.iter().map(|(.., one)| one.words.as_str()).collect();
    assert_eq!(words[0], "Ana often asks for a second one.");
    assert_eq!(
        words[1],
        "agents/writer tried these words in 3 results, 2 of them good, and people/ana said yes."
    );
    assert_eq!(words[3], "Two are too much to read.");
    let pages: Vec<_> = tried.iter().map(|(.., one)| (one.pages[0].clone(), one.wrote)).collect();
    assert_eq!(pages[..3], [(at(PAGE, 1), false), (at(PAGE, 2), true), (at(PAGE, 3), true)]);
    assert!(tried.iter().all(|(.., one)| one.suggestion.as_ref() == Some(&on) && one.title == PAGE));
    // The new versions and their approvals are told by the yes, and nowhere else. The no to a result is its own.
    let of_page =
        all.iter().filter(|one| one.tried.is_none() && one.pages.iter().any(|page| page.key == key(PAGE)));
    assert_eq!(of_page.count(), 2, "the first version, and the first yes");
    let back = all.iter().filter(|one| one.judged == Some(factkeep_team::shapes::Judged::Refused)).count();
    assert_eq!(back, 1);
}

/// Scenario: suggestions: The server starts again
fn nothing_is_lost_when_the_team_starts_again<S: Store>(world: World<S>) {
    with_page(&world);
    let on = with_three(&world, &agent("writer"));
    decide(&world, &ana(), &says(&world, &on, TryAct::Yes)).unwrap();
    decide(&world, &ana(), &says(&world, &on, TryAct::TakeBack)).unwrap();
    let all = |world: &World<S>| {
        (list(world, &ana(), &TriesAsk::default()), today(world, &ana()), journal(world, &ana()))
    };
    let before = all(&world);
    assert_eq!(before.1.yes[0].kind, Wants::Suggestion);
    let team = Team::new(world.store.clone(), world.clock.clone());
    assert_eq!(all(&World { team, ..world }), before);
}

/// Scenario: suggestions: Someone who may not read the page
/// Scenario: suggestions: The right to read is taken away
fn the_walls_hold_everywhere<S: Store>(world: World<S>) {
    with_page(&world);
    let open = Arc::new(Mutex::new(vec![key("people/ana"), key("agents/writer")]));
    let world = with_walls(world, &open);
    with_three(&world, &agent("writer"));
    let ben = who("people/ben", Role::Manage, "page");
    let tells = |who: &Who| {
        let day = today(&world, who);
        let waits = day.yes.iter().any(|one| one.kind == Wants::Suggestion);
        (waits, day.yes_total, journal(&world, who).iter().any(|one| one.tried.is_some()))
    };
    assert_eq!(tells(&ana()), (true, 1, true));
    assert_eq!(tells(&ben), (false, 0, false));
    assert!(claims(&world, &agent("writer"), "a").trying.is_some());
    open.lock().unwrap().retain(|name| name.as_str() != "agents/writer");
    assert_eq!(claims(&world, &agent("writer"), "b").trying, None);
}

fn one_that_nobody_can_read_is_named<S: Store>(world: World<S>) {
    with_page(&world);
    let writer = agent("writer");
    let on = begin(&world, &writer);
    let mut fact = world.get(on.as_str()).unwrap().fact;
    fact.value["_suggestion"]["good"] = json!(3);
    world.put(on.as_str(), fact);
    let all = list(&world, &ana(), &TriesAsk { state: Some(TryState::No), ..TriesAsk::default() });
    assert_eq!((all.total, all.unreadable.len(), &all.unreadable[0].key), (0, 1, &on));
    assert!(all.unreadable[0].problem.contains("good"), "{all:?}");
    let error = block_on(world.team.one_try(&ana(), &on)).unwrap_err().to_string();
    assert!(error.contains("cannot be read") && error.contains("good"), "{error}");
    // It stops nobody, and its place is not given away.
    let next = begin(&world, &writer);
    assert_eq!(next.as_str().rsplit('/').next(), Some("2"));
    let id = world.get(PAGE).unwrap().id.unwrap();
    let blind = Team::new(world.store.clone(), world.clock.clone()).with_walls(move |_, page| *page != id);
    assert_eq!(block_on(blind.tries(&ana(), &TriesAsk::default())).unwrap(), Tries::default());
}

/// Scenario: suggestions: Someone may read the page and not a result
/// Scenario: suggestions: Who decides may not read a result
fn a_result_that_someone_may_not_read<S: Store>(world: World<S>) {
    with_page(&world);
    let writer = agent("writer");
    let on = begin(&world, &writer);
    for number in 1..=3 {
        let page = format!("offers/{number}");
        name(&world, &writer, &on, &put(&world, &writer, &page, None, &page)).unwrap();
        world.judge(&page, 1, if number == 3 { Act::Refuse } else { Act::Approve });
    }
    let whole = shown(&world, &ana(), &on);
    let id = |world: &World<S>, page: &str| world.get(page).unwrap().id.unwrap();
    let closed = Arc::new(Mutex::new(vec![id(&world, "offers/3")]));
    let behind = Arc::clone(&closed);
    let team = Team::new(world.store.clone(), world.clock.clone())
        .with_carers(|_| Ok(Some((key("people/ben"), Role::Approve))))
        .with_walls(move |who, page| {
            who.name.as_str() != "people/ben" || !behind.lock().unwrap().contains(page)
        });
    let world = World { team, ..world };
    let ben = who("people/ben", Role::Approve, "page");
    let tells = |text: &str| ["offers/3", "Not yet"].iter().any(|word| text.contains(word));

    let one = shown(&world, &ben, &on);
    assert_eq!((one.results.len(), one.hidden, one.judged.len()), (2, 1, 2));
    assert_eq!(one.can, [TryAct::No]);
    assert!(one.why_not.as_ref().unwrap().contains("1 of its 3 results"), "{one:?}");
    assert!(!tells(&json!(one).to_string()), "{one:?}");
    let all = json!(list(&world, &ben, &TriesAsk::default())).to_string();
    assert!(!tells(&all), "{all}");

    // Neither a yes nor what it names tells more.
    let yes = DecideTry {
        suggestion: on.clone(),
        saw: whole.what.version,
        act: TryAct::Yes,
        page_saw: Some(Version(1)),
        back: None,
        text: String::new(),
        unmoved: one.judged.clone(),
    };
    for act in [TryAct::Yes, TryAct::Longer] {
        let error = decide(&world, &ben, &DecideTry { act, ..yes.clone() }).unwrap_err();
        assert!(!tells(&error.to_string()), "{error}");
        assert_eq!(error.report().code, "invalid");
    }
    let hidden = whole.judged.iter().find(|one| one.key.as_str().contains("offers/3")).unwrap().clone();
    let guess = |saw: u64| {
        let unmoved = vec![Dependency::new(hidden.key.clone(), Version(saw))];
        let error = decide(&world, &ben, &DecideTry { unmoved, ..yes.clone() }).unwrap_err();
        error.to_string().replace(&saw.to_string(), "N")
    };
    assert_eq!(guess(1), guess(7), "a guess tells whether it was right");

    // The agent hears it when it names such a result.
    let other = try_begin(&world, &agent("sorter"), &ask(PAGE, 1, "Ana", "Ben")).unwrap().key;
    let result = put(&world, &agent("sorter"), "offers/closed", None, "Closed");
    closed.lock().unwrap().push(id(&world, "offers/closed"));
    let names = || name(&world, &agent("sorter"), &other, &result);
    refused(&world, names, "invalid", &["people/ben", "Put it where they can"]);
    closed.lock().unwrap().clear();
    names().unwrap();
    decide(&world, &ben, &DecideTry { unmoved: whole.judged.clone(), ..yes }).unwrap();
}

const SEED: &str = "---\ngermination: 90\nplant: bean\n---\n\nSow it in May.\n";

fn germination() -> Property {
    Property { field: "germination".into(), kind: Some(FieldKind::Number), ..Property::default() }
}

/// An approved page, and an agent that proposes another value there, and another word.
fn with_value<S: Store>(world: &World<S>, both: bool) -> Key {
    put(world, &ana(), "seeds/lake", None, SEED);
    world.judge("seeds/lake", 1, Act::Approve);
    let mut asked = ask("seeds/lake", 1, "germination: 90", "germination: 61");
    if both {
        asked.edits.push(Tried { old: "in May".into(), new: "in April".into() });
    }
    try_begin(world, &agent("writer"), &asked).unwrap().key
}

fn waiting<S: Store>(world: &World<S>, who: &Who) -> Vec<WaitingValue> {
    block_on(world.team.waiting_values(who, &key("seeds/lake"), &[germination()])).unwrap()
}

fn take<S: Store>(world: &World<S>, who: &Who, ask: &TakeValue) -> Result<Dependency, Error> {
    block_on(world.team.take_value(who, ask, &germination()))
}

fn taking(on: &Key, yes: bool) -> TakeValue {
    let (id, name) = (None, "germination".into());
    TakeValue {
        id,
        key: key("seeds/lake"),
        saw: Version(1),
        name,
        what: on.clone(),
        version: Version(1),
        yes,
    }
}

/// Scenario: value-stories: A person takes it
fn a_person_takes_one_value<S: Store>(world: World<S>) {
    let on = with_value(&world, true);
    let waits = waiting(&world, &ana()).remove(0);
    assert_eq!((waits.held, waits.by), (FieldValue::One("61".into()), key("agents/writer")));
    assert_eq!(waits.what, Dependency::new(on.clone(), Version(1)));
    assert_eq!(take(&world, &ana(), &taking(&on, true)).unwrap(), at("seeds/lake", 2));
    let text = text_of(&world.get("seeds/lake").unwrap().fact);
    assert_eq!(text, SEED.replace("90", "61"), "nothing else changed");
    assert!(is_approved(&world, "seeds/lake", 2));
    let left = shown(&world, &ana(), &on);
    assert_eq!((left.state, left.edits.len(), left.edits[0].stands), (TryState::Open, 1, true));
    assert!(waiting(&world, &ana()).is_empty());
}

/// Scenario: value-stories: A person takes it
fn a_no_to_one_value_leaves_the_page<S: Store>(world: World<S>) {
    let on = with_value(&world, false);
    assert_eq!(take(&world, &ana(), &taking(&on, false)).unwrap(), at("seeds/lake", 1));
    assert_eq!(shown(&world, &ana(), &on).state, TryState::No);
    assert_eq!(world.get("seeds/lake").unwrap().version, Version(1));
    assert!(waiting(&world, &ana()).is_empty());
}

/// Scenario: value-stories: It is not what the person saw
/// Scenario: value-stories: Someone who may not
fn a_value_that_nobody_may_take<S: Store>(world: World<S>) {
    let on = with_value(&world, false);
    refused(&world, || take(&world, &agent("writer"), &taking(&on, true)), "forbidden", &["person"]);
    let reader = Who { role: Role::Read, ..ana() };
    refused(&world, || take(&world, &reader, &taking(&on, true)), "forbidden", &[]);
    assert_eq!(waiting(&world, &reader).len(), 1, "whoever reads the page reads what waits there");
    let elsewhere = TakeValue { key: key("seeds/krim"), ..taking(&on, true) };
    refused(&world, || take(&world, &ana(), &elsewhere), "not_found", &[]);
    let later = TakeValue { version: Version(2), ..taking(&on, true) };
    refused(&world, || take(&world, &ana(), &later), "conflict", &[]);
    put(&world, &ana(), "seeds/lake", Some(1), &SEED.replace("May", "June"));
    refused(&world, || take(&world, &ana(), &taking(&on, true)), "conflict", &[]);
    let now = TakeValue { saw: Version(2), ..taking(&on, true) };
    assert_eq!(take(&world, &ana(), &now).unwrap(), at("seeds/lake", 3));
    let again = TakeValue { saw: Version(3), version: Version(2), ..taking(&on, true) };
    refused(&world, || take(&world, &ana(), &again), "invalid", &["germination"]);
}

/// Scenario: value-stories: Its words are part of another change
fn a_value_that_belongs_to_another_change<S: Store>(world: World<S>) {
    put(&world, &ana(), "seeds/lake", None, SEED);
    // With this value the words of the other change stand there twice.
    let mut asked = ask("seeds/lake", 1, "Sow it in May", "Sow it in April");
    asked.edits.push(Tried { old: "germination: 90".into(), new: "germination: Sow it in May".into() });
    let on = try_begin(&world, &agent("writer"), &asked).unwrap().key;
    assert!(waiting(&world, &ana()).is_empty(), "taking it would strand the other change");
    refused(&world, || take(&world, &ana(), &taking(&on, false)), "invalid", &["germination"]);
    assert_eq!(shown(&world, &ana(), &on).edits.len(), 2);
}
