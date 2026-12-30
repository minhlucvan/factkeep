//! What people say to agents with a harness, and what becomes of it.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, agent, ana, block_on, folder, key, who};
use factkeep_contract::{Act, Heard, Message, Saying, Stands, Store, Version, Write};
use factkeep_team::Error;
use factkeep_team::shapes::{
    Became, HearMessage, MessageLine, Messages, MessagesAsk, Role, SetMember, Who, WriteMessage,
};

over_both! {
    a_message_and_its_answer
    who_may_write
    a_window_reads_and_nobody_stops_it
    two_windows_have_one_message
    a_message_is_given_once
    two_people_write_at_once
    a_stop_ends_with_words_and_an_off_does_not
    messages_have_an_end
    nobody_writes_one_by_hand
    a_message_makes_no_task
    an_approved_bundle_brings_its_page
    a_harness_shows_only_its_own_agents
}

const TO: &str = "agents/builder";

fn words(text: &str) -> Saying {
    Saying::Words { text: text.into(), now: false }
}

/// A world with an agent that a harness runs, and one that has none.
fn with_agents<S: Store>(world: World<S>) -> World<S> {
    for (name, seat) in [
        (TO, "runs = \"plugins/dsh\"\n"),
        ("agents/writer", "window = true\n"),
        ("agents/helper", "window = false\n"),
    ] {
        let page = folder("An agent", &[("AGENTS.md", "# One\n"), ("agent.toml", seat)]);
        let fact = factkeep_contract::Fact::new(
            page,
            factkeep_contract::Kind::Asserted,
            factkeep_contract::Status::Proposed,
        );
        world.put(name, fact);
        world.judge(name, 1, Act::Approve);
    }
    world
}

fn says<S: Store>(world: &World<S>, by: &Who, to: &str, says: Saying) -> Result<MessageLine, Error> {
    let ask = WriteMessage { agent: key(to), says };
    let at = block_on(world.team.write_message(by, &ask))?;
    let all = talk(world, &ana(), to).unwrap().messages;
    Ok(all.into_iter().find(|one| one.key == at.key).unwrap())
}

fn talk<S: Store>(world: &World<S>, by: &Who, to: &str) -> Result<Messages, Error> {
    block_on(world.team.messages(by, &MessagesAsk { agent: key(to), open: false }))
}

fn hears<S: Store>(
    world: &World<S>,
    one: &MessageLine,
    became: Became,
    text: &str,
) -> Result<MessageLine, Error> {
    let ask = HearMessage { message: one.key.clone(), saw: one.version, became, text: text.into() };
    block_on(world.team.hear_message(&agent("builder"), &ask))?;
    let all = talk(world, &ana(), TO).unwrap().messages;
    Ok(all.into_iter().find(|other| other.key == one.key).unwrap())
}

fn said(result: Result<impl std::fmt::Debug, Error>) -> String {
    result.unwrap_err().to_string()
}

/// Scenario: agent-messages: A question and its answer
fn a_message_and_its_answer<S: Store>(world: World<S>) {
    let world = with_agents(world);
    let one = says(&world, &ana(), TO, words("  Which files do you have? ")).unwrap();
    assert_eq!(
        (&one.message.says, one.message.by.as_str()),
        (&words("Which files do you have?"), "people/ana")
    );
    let one = hears(&world, &one, Became::Given, "").unwrap();
    let one = hears(&world, &one, Became::Done, "Two files.").unwrap();
    // Everyone who reads the space reads both.
    let read = talk(&world, &who("people/ben", Role::Read, "page"), TO).unwrap();
    assert_eq!(read.messages, std::slice::from_ref(&one));
    assert!(matches!(&one.message.state, Heard::Done { text, .. } if text == "Two files."));
    assert!(talk(&world, &agent("builder"), TO).is_ok());
    assert!(said(talk(&world, &agent("writer"), TO)).contains("only the messages to itself"));
}

/// Scenario: agent-messages: Someone who only reads
/// Scenario: agent-messages: An agent writes to an agent
/// Scenario: agent-messages: Another space
fn who_may_write<S: Store>(world: World<S>) {
    let world = with_agents(world);
    let before = world.last();
    let ben = who("people/ben", Role::Read, "page");
    assert!(matches!(says(&world, &ben, TO, words("Go")), Err(Error::Forbidden { .. })));
    let why = said(says(&world, &agent("writer"), TO, words("Go")));
    assert!(why.contains("ask for a task"), "{why}");
    assert!(said(says(&world, &agent("builder"), TO, words("Go"))).contains("ask for a task"));
    // One that is not in this space, and one that nobody would read to.
    assert!(matches!(says(&world, &ana(), "agents/other", words("Go")), Err(Error::NotFound(_))));
    assert!(matches!(talk(&world, &ana(), "agents/other"), Err(Error::NotFound(_))));
    let why = said(says(&world, &ana(), "agents/helper", words("Go")));
    assert!(why.contains("agent.toml") && why.contains("runs"), "{why}");
    assert!(said(says(&world, &ana(), TO, words(" "))).contains("empty"));
    let works = who("people/cem", Role::Work, "page");
    assert!(matches!(says(&world, &works, TO, Saying::Off {}), Err(Error::Forbidden { .. })));
    assert!(said(says(&world, &ana(), TO, Saying::On {})).contains("factkeep runner on"));
    assert_eq!(world.last(), before, "nothing was written");
    let out = SetMember { agent: key(TO), stands: Some(Stands::Out), undo: None };
    block_on(world.team.set_member(&ana(), &out)).unwrap();
    assert!(said(says(&world, &ana(), TO, words("Go"))).contains("out of the team"));
}

/// Scenario: agents-as-pages: Stop for a window
fn a_window_reads_and_nobody_stops_it<S: Store>(world: World<S>) {
    let world = with_agents(world);
    let writer = "agents/writer";
    let before = world.last();
    let interrupt = Saying::Words { text: "Now".into(), now: true };
    for order in [Saying::Stop { why: String::new() }, Saying::GoOn {}, Saying::Off {}, interrupt] {
        let why = said(says(&world, &ana(), writer, order));
        assert!(why.contains("window"), "{why}");
    }
    assert_eq!(world.last(), before, "nothing was written");
    let one = says(&world, &ana(), writer, words("Is the offer ready?")).unwrap();
    assert!(matches!(one.message.state, Heard::Waits {}));
    let talk = talk(&world, &who("people/ben", Role::Read, "page"), writer).unwrap();
    assert_eq!((talk.halted, talk.messages.len()), (None, 1));
}

/// Scenario: agents-as-pages: Two windows read
/// Scenario: agents-as-pages: The messages of somebody else
fn two_windows_have_one_message<S: Store>(world: World<S>) {
    let world = with_agents(world);
    let one = says(&world, &ana(), "agents/writer", words("Is it ready?")).unwrap();
    let ask = |saw: Version, became: Became, text: &str| HearMessage {
        message: one.key.clone(),
        saw,
        became,
        text: text.into(),
    };
    let window = |name: &str| who("agents/writer", Role::Work, name);
    let hear = |by: &Who, ask: &HearMessage| block_on(world.team.hear_message(by, ask));
    let given = hear(&window("one"), &ask(one.version, Became::Given, "")).unwrap();
    assert!(matches!(hear(&window("two"), &ask(one.version, Became::Given, "")), Err(Error::Conflict(_))));
    // Another agent hears of this message what it hears of one that is not there.
    let none = HearMessage {
        message: key("sys/messages/agents/writer/000000000000001"),
        ..ask(given.version, Became::Done, "Yes")
    };
    let words = |ask: &HearMessage| said(hear(&agent("helper"), ask)).replace(ask.message.as_str(), "KEY");
    assert_eq!(words(&ask(given.version, Became::Done, "Yes")), words(&none));
    let read = |agent: &str| said(talk(&world, &who("agents/helper", Role::Work, "x"), agent));
    assert_eq!(read("agents/writer"), read("agents/nobody"));
    hear(&window("one"), &ask(given.version, Became::Done, "Yes")).unwrap();
    assert!(hear(&window("two"), &ask(given.version, Became::Done, "No")).is_err(), "one answer is enough");
}

/// Scenario: agent-messages: The runner dies in between
fn a_message_is_given_once<S: Store>(world: World<S>) {
    let world = with_agents(world);
    let one = says(&world, &ana(), TO, words("Send it")).unwrap();
    // Only the agent itself says what became of it.
    let ask = HearMessage {
        message: one.key.clone(),
        saw: one.version,
        became: Became::Given,
        text: String::new(),
    };
    for other in [ana(), agent("writer")] {
        assert!(matches!(block_on(world.team.hear_message(&other, &ask)), Err(Error::NotFound(_))));
    }
    let given = hears(&world, &one, Became::Given, "").unwrap();
    assert!(matches!(hears(&world, &one, Became::Given, ""), Err(Error::Conflict(_))));
    assert!(said(hears(&world, &given, Became::Given, "")).contains("already"));
    let lost = hears(&world, &given, Became::Lost, "The runner ended").unwrap();
    assert!(said(hears(&world, &lost, Became::Given, "")).contains("already"));
    assert!(said(hears(&world, &lost, Became::Done, "Late")).contains("already"));
}

/// Scenario: agent-messages: Two people write
fn two_people_write_at_once<S: Store>(world: World<S>) {
    let world = with_agents(world);
    let ben = who("people/ben", Role::Work, "page");
    says(&world, &ana(), TO, words("First")).unwrap();
    // The clock stands still, and then goes back.
    says(&world, &ben, TO, words("Second")).unwrap();
    world.later(-5);
    says(&world, &ana(), TO, words("Third")).unwrap();
    let all = talk(&world, &ana(), TO).unwrap().messages;
    let all: Vec<_> = all.iter().map(|one| (one.message.by.as_str(), &one.message.says)).collect();
    assert_eq!(
        all,
        [("people/ana", &words("First")), ("people/ben", &words("Second")), ("people/ana", &words("Third"))]
    );
}

/// Scenario: agent-sessions: Turned off
fn a_stop_ends_with_words_and_an_off_does_not<S: Store>(world: World<S>) {
    let world = with_agents(world);
    let halted = || talk(&world, &ana(), TO).unwrap().halted.map(|halt| (halt.off, halt.arrived));
    let stop = || Saying::Stop { why: String::new() };
    assert_eq!(halted(), None);
    assert!(said(says(&world, &ana(), TO, Saying::GoOn {})).contains("not stopped"));
    let one = says(&world, &ana(), TO, stop()).unwrap();
    assert_eq!(says(&world, &ana(), TO, stop()).unwrap(), one, "pressed twice is one stop");
    assert_eq!(halted(), Some((false, false)));
    hears(&world, &one, Became::Done, "").unwrap();
    assert_eq!(halted(), Some((false, true)));
    says(&world, &ana(), TO, words("Go on with May")).unwrap();
    assert_eq!(halted(), None);

    says(&world, &ana(), TO, stop()).unwrap();
    says(&world, &ana(), TO, Saying::Off {}).unwrap();
    assert_eq!(halted(), Some((true, false)));
    for more in [words("Hello"), Saying::GoOn {}] {
        assert!(said(says(&world, &ana(), TO, more)).contains("factkeep runner on"));
    }
    says(&world, &agent("builder"), TO, Saying::On {}).unwrap();
    assert_eq!(halted(), None);
    // The runner stops it by itself, with the reason.
    says(&world, &agent("builder"), TO, Saying::Stop { why: "Five times without a result".into() }).unwrap();
    let halt = talk(&world, &ana(), TO).unwrap().halted.unwrap();
    assert_eq!((halt.by.as_str(), halt.why.as_str()), (TO, "Five times without a result"));
}

fn messages_have_an_end<S: Store>(world: World<S>) {
    let world = with_agents(world);
    for number in 0..20 {
        says(&world, &ana(), TO, words(&format!("{number}"))).unwrap();
    }
    assert!(said(says(&world, &ana(), TO, words("One more"))).contains("wait"));
    // A stop always gets through.
    says(&world, &ana(), TO, Saying::Stop { why: String::new() }).unwrap();
    let open = block_on(world.team.messages(&agent("builder"), &MessagesAsk { agent: key(TO), open: true }));
    let open = open.unwrap().messages;
    assert_eq!(open.len(), 21);
    hears(&world, &open[0], Became::Done, "Yes").unwrap();
    says(&world, &ana(), TO, words("One more")).unwrap();
}

/// A message that someone writes past the team would come from nobody.
fn nobody_writes_one_by_hand<S: Store>(world: World<S>) {
    let world = with_agents(world);
    let one = says(&world, &ana(), TO, words("Hello")).unwrap();
    let write = Write::new(one.key.clone(), one.message.fact());
    let refused = block_on(world.team.write(&ana(), vec![write], vec![]));
    assert!(said(refused).contains("factkeep agent say"));
    assert!(Message::to(&one.key).is_some());
}

/// Scenario: bundle-pages: A message makes no task
fn a_message_makes_no_task<S: Store>(world: World<S>) {
    let world = with_agents(world);
    let tasks = |world: &World<S>| {
        let place = key("sys/tasks");
        let all =
            world.store.scan(Some(&place), factkeep_contract::Page::first(9), factkeep_contract::At::Latest);
        block_on(all).unwrap().len()
    };
    let before = tasks(&world);
    let one = says(&world, &ana(), TO, words("Please write the report")).unwrap();
    hears(&world, &one, Became::Given, "").unwrap();
    let one = talk(&world, &ana(), TO).unwrap().messages.remove(0);
    hears(&world, &one, Became::Done, "I need a task for that").unwrap();
    assert_eq!(tasks(&world), before);
}

const DSH: &str = r#"
name = "dsh"
version = "0.1.0"
protocol = 1

[harness]
about = "Runs agents"
lock = "package-lock.json"
run = ["dsh"]

[pages.agents]
title = "<script>alert(1)</script>"
shows = "agents"
"#;

fn put_folder<S: Store>(world: &World<S>, name: &str, files: &[(&str, &str)]) -> u64 {
    let fact = factkeep_contract::Fact::new(
        folder(name, files),
        factkeep_contract::Kind::Asserted,
        factkeep_contract::Status::Proposed,
    );
    world.put(name, fact).0
}

/// Scenario: bundle-pages: The bundle is approved
fn an_approved_bundle_brings_its_page<S: Store>(world: World<S>) {
    let pages = |who: &Who| block_on(world.team.bundle_pages(who)).unwrap().pages;
    put_folder(&world, "plugins/dsh", &[("plugin.toml", DSH), ("package-lock.json", "{}\n")]);
    assert_eq!(pages(&ana()), [], "nobody approved it yet");
    world.judge("plugins/dsh", 1, Act::Approve);
    let shown = pages(&who("people/tom", Role::Read, "one"));
    assert_eq!(shown.len(), 1);
    assert_eq!((&shown[0].bundle, shown[0].name.as_str()), (&key("plugins/dsh"), "agents"));
    assert_eq!(
        shown[0].page.title, "<script>alert(1)</script>",
        "the words as they are, and the app shows them"
    );
    // A newer version without a page counts only after a yes.
    let without = DSH.split("[pages").next().unwrap();
    put_folder(&world, "plugins/dsh", &[("plugin.toml", without), ("package-lock.json", "{}\n")]);
    assert_eq!(pages(&ana()).len(), 1);
    world.judge("plugins/dsh", 1, Act::Refuse);
    assert_eq!(pages(&ana()), [], "the yes was taken back");
}

fn a_harness_shows_only_its_own_agents<S: Store>(world: World<S>) {
    let world = with_agents(world);
    put_folder(
        &world,
        "agents/waits",
        &[("AGENTS.md", "# One\n"), ("agent.toml", "runs = \"plugins/dsh\"\n")],
    );
    let listed = |who: &Who, bundle: &str| {
        let found = block_on(world.team.harness_agents(who, &key(bundle))).unwrap();
        found.agents.into_iter().map(|one| (one.agent.to_string(), one.halted.is_some())).collect::<Vec<_>>()
    };
    assert_eq!(listed(&ana(), "plugins/dsh"), [(TO.to_owned(), false)], "not one that nobody approved");
    assert_eq!(listed(&ana(), "plugins/other"), []);
    says(&world, &ana(), TO, Saying::Stop { why: String::new() }).unwrap();
    assert_eq!(listed(&ana(), "plugins/dsh"), [(TO.to_owned(), true)]);
    assert_eq!(listed(&agent("writer"), "plugins/dsh"), [], "an agent does not see how another one does");
}
