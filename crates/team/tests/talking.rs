//! Threads: people and agents talk about a page in one place.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::sync::Arc;

use common::{World, agent, ana, at, block_on, key, made, new, nothing, who};
use factkeep_contract::{Act, Fact, FactId, Key, Kind, Place, State, Status, Store, Version};
use factkeep_team::shapes::{
    AskPage, BeginThread, CloseQuestion, Judge, Made, MakeWork, Mentioned, NewTask, Push, Reply,
    ReplyInThread, Role, SaidInThread, SeenBy, Thread, Threads, ThreadsAsk, TurnThread, Who,
};
use factkeep_team::{Error, Team};
use serde_json::json;

over_both! {
    a_thread_on_marked_words
    a_thread_on_a_canvas_element
    someone_who_only_reads
    a_closed_page
    a_reply_to_a_reply
    an_agent_is_named
    an_agent_is_named_in_a_reply
    an_agent_names_an_agent
    a_person_is_named
    a_person_who_may_not_read_the_page
    an_agent_that_may_not_read_the_page
    a_question_under_a_plain_fact
    a_page_that_is_closed_after_the_question
    a_claim_that_is_over_opens_nothing
    a_task_on_a_closed_page
    resolved_and_opened_again
    what_an_agent_began_is_opened_again
    a_reply_opens_a_thread
    an_agent_resolves_a_thread
    an_agent_names_people_all_day
    the_thread_of_another
    a_reply_holds_nothing_back
    threads_go_along_with_their_page
    comments_and_questions_from_before
    work_of_an_answer_stands_on_the_page
}

const PAGE: &str = "shop/launch";
const CANVAS: &str = "canvases/launch";

fn tom() -> Who {
    who("people/tom", Role::Work, "page")
}

fn mai() -> Who {
    who("people/mai", Role::Work, "page")
}

fn write<S: Store>(world: &World<S>, name: &str, saw: Option<u64>, text: &str) {
    world.push(&ana(), &Push { artifacts: vec![made(name, saw, text)], ..nothing(None) }).unwrap();
}

fn with_page<S: Store>(world: &World<S>) {
    write(world, PAGE, None, "We open 42 shops.");
}

fn canvas_at(x: f64) -> serde_json::Value {
    json!({"_artifact": {"title": "Launch sketch", "body": {"canvas": {"format": 1, "elements": [
        {"id": "s1", "at": {"x": x, "y": 0.0, "width": 220.0, "height": 120.0}, "kind": {"sticky": {"text": "Who is it for?"}}}
    ]}}}})
}

fn with_canvas<S: Store>(world: &World<S>) {
    let artifact = canvas_at(0.0);
    let made = Made { key: key(CANVAS), saw: None, artifact };
    world.push(&ana(), &Push { artifacts: vec![made], ..nothing(None) }).unwrap();
}

fn canvas_begins(at: Option<Place>, text: &str) -> BeginThread {
    BeginThread {
        id: None,
        key: Some(key(CANVAS)),
        saw: Version(1),
        text: text.into(),
        at,
        mentions: Vec::new(),
        shown: None,
    }
}

fn judge(act: Act, text: &str) -> Judge {
    Judge {
        key: key(PAGE),
        saw: Version(1),
        act,
        text: text.into(),
        at: None,
        unmoved: Vec::new(),
        place: None,
        leave: false,
    }
}

fn begins(text: &str, mentions: &[&str]) -> BeginThread {
    let mentions = mentions.iter().map(|name| key(name)).collect();
    BeginThread {
        id: None,
        key: Some(key(PAGE)),
        saw: Version(1),
        text: text.into(),
        at: None,
        mentions,
        shown: None,
    }
}

fn begin<S: Store>(world: &World<S>, who: &Who, ask: &BeginThread) -> Result<SaidInThread, Error> {
    world.later(1);
    block_on(world.team.begin_thread(who, ask))
}

fn reply<S: Store>(
    world: &World<S>,
    who: &Who,
    thread: &Key,
    text: &str,
    mentions: &[&str],
) -> Result<SaidInThread, Error> {
    world.later(1);
    let mentions = mentions.iter().map(|name| key(name)).collect();
    let ask = ReplyInThread { thread: thread.clone(), text: text.into(), mentions };
    block_on(world.team.reply_in_thread(who, &ask))
}

fn turn<S: Store>(world: &World<S>, who: &Who, thread: &Key, open: bool) -> Result<Thread, Error> {
    world.later(1);
    let ask = TurnThread { thread: thread.clone() };
    if open {
        block_on(world.team.open_thread_again(who, &ask))
    } else {
        block_on(world.team.resolve_thread(who, &ask))
    }
}

fn threads<S: Store>(world: &World<S>, who: &Who, resolved: bool) -> Threads {
    block_on(world.team.threads(who, &ThreadsAsk { page: key(PAGE), resolved })).unwrap()
}

fn texts(thread: &Thread) -> Vec<&str> {
    thread.said.iter().map(|said| said.text.as_str()).collect()
}

fn mentions<S: Store>(world: &World<S>, who: &Who) -> Vec<Mentioned> {
    let today = block_on(world.team.today(who, &SeenBy::default())).unwrap();
    assert_eq!(today.mentions.len(), today.mentions_total);
    today.mentions
}

/// The agent `stock` answers the one question that waits for it.
fn answers<S: Store>(world: &World<S>, text: &str) -> Key {
    let me = agent("stock");
    let claimed = world.claim(&me).unwrap();
    let reply = Reply { held: claimed.held.clone(), text: text.into(), rests_on: vec![at("shop/list", 1)] };
    block_on(world.team.reply(&me, &reply)).unwrap();
    claimed.held.task
}

/// The same team, where only Ana may read what stands on the page.
fn with_walls<S: Store>(world: World<S>) -> World<S> {
    let id = world.get(PAGE).unwrap().id.unwrap();
    let may = move |who: &Who, page: &FactId| *page != id || who.name.as_str() == "people/ana";
    let team = Team::new(Arc::clone(&world.store), world.clock.clone()).with_walls(may);
    World { team, ..world }
}

/// Scenario: page-threads: A thread on marked words
fn a_thread_on_marked_words<S: Store>(world: World<S>) {
    with_page(&world);
    let place = Place::Passage { quote: "42 shops".into(), before: String::new(), after: String::new() };
    let ask = BeginThread { at: Some(place.clone()), ..begins("Is this right?", &[]) };
    let began = begin(&world, &ana(), &ask).unwrap();
    assert_eq!((&began.thread, &began.page.key), (&began.said, &key(PAGE)));
    reply(&world, &tom(), &began.thread, "I think so", &[]).unwrap();
    let all = threads(&world, &tom(), false);
    assert_eq!((all.open, all.resolved, all.newest), (1, 0, Some(Version(1))));
    let thread = &all.threads[0];
    assert_eq!((thread.at.as_ref(), thread.about), (Some(&place), Version(1)));
    assert_eq!(texts(thread), ["Is this right?", "I think so"]);
    assert_eq!(thread.said[1].by, "people/tom");

    let lost = Place::Passage { quote: "43 shops".into(), before: String::new(), after: String::new() };
    for wrong in [
        BeginThread { at: Some(lost), ..begins("Where?", &[]) },
        BeginThread { saw: Version(2), ..begins("When?", &[]) },
        begins("  ", &[]),
        begins("Who?", &["shop/launch"]),
    ] {
        assert!(matches!(begin(&world, &ana(), &wrong), Err(Error::Invalid(_))), "{wrong:?}");
    }
    assert_eq!(threads(&world, &tom(), false).open, 1);
}

/// Scenario: canvas-threads: A comment on a sticky
/// Scenario: canvas-threads: The element moves
fn a_thread_on_a_canvas_element<S: Store>(world: World<S>) {
    with_canvas(&world);
    let began =
        begin(&world, &ana(), &canvas_begins(Some(Place::Element("s1".into())), "Is this right?")).unwrap();
    reply(&world, &tom(), &began.thread, "I think so", &[]).unwrap();
    let on_canvas = |resolved: bool| {
        block_on(world.team.threads(&tom(), &ThreadsAsk { page: key(CANVAS), resolved })).unwrap()
    };
    let all = on_canvas(false);
    let thread = &all.threads[0];
    assert_eq!(thread.at, Some(Place::Element("s1".into())));
    assert_eq!(thread.about, Version(1));
    assert_eq!(texts(thread), ["Is this right?", "I think so"]);

    // The same element ID stays the anchor when the sticky moves to a new version.
    let moved = Made { key: key(CANVAS), saw: Some(Version(1)), artifact: canvas_at(80.0) };
    world.push(&ana(), &Push { artifacts: vec![moved], ..nothing(None) }).unwrap();
    let thread = &on_canvas(false).threads[0];
    assert_eq!((&thread.at, &thread.about), (&Some(Place::Element("s1".into())), &Version(1)));
    assert!(
        matches!(
            begin(&world, &ana(), &canvas_begins(Some(Place::Element("gone".into())), "Where?")),
            Err(Error::Invalid(_))
        ),
        "a removed element cannot anchor a new comment"
    );
}

/// Scenario: page-threads: Someone who only reads
fn someone_who_only_reads<S: Store>(world: World<S>) {
    with_page(&world);
    let thread = begin(&world, &ana(), &begins("Right?", &[])).unwrap().thread;
    let before = world.last();
    let guest = who("people/guest", Role::Read, "page");
    assert!(matches!(begin(&world, &guest, &begins("No", &[])), Err(Error::Forbidden { .. })));
    assert!(matches!(reply(&world, &guest, &thread, "No", &[]), Err(Error::Forbidden { .. })));
    assert!(matches!(turn(&world, &guest, &thread, false), Err(Error::Forbidden { .. })));
    assert_eq!(world.last(), before, "nothing was written");
    let seen = threads(&world, &guest, false);
    assert!(!seen.threads[0].may_resolve);
}

/// Scenario: page-threads: A closed page
fn a_closed_page<S: Store>(world: World<S>) {
    with_page(&world);
    let thread = begin(&world, &ana(), &begins("Right?", &[])).unwrap().thread;
    let question = begin(&world, &ana(), &begins("Right?", &["agents/stock"])).unwrap().questions.remove(0);
    let world = with_walls(world);
    let read = |page: &str| {
        let ask = ThreadsAsk { page: key(page), resolved: false };
        block_on(world.team.threads(&mai(), &ask)).unwrap_err().to_string().replace(page, "it")
    };
    assert_eq!(read(PAGE), read("shop/none"));
    let none = Key::parse("sys/reviews/shop/none/c1").unwrap();
    let said = |thread: &Key| {
        let refused = reply(&world, &mai(), thread, "Hello", &[]).unwrap_err().to_string();
        refused.replace(thread.as_str(), "it")
    };
    assert_eq!(said(&thread), said(&none));
    assert_eq!(said(&question), said(&none));
    let turned = |thread: &Key| {
        turn(&world, &mai(), thread, false).unwrap_err().to_string().replace(thread.as_str(), "it")
    };
    assert_eq!(turned(&thread), turned(&none));
    assert!(matches!(begin(&world, &mai(), &begins("Hello", &[])), Err(Error::NotFound(_))));
    assert_eq!(threads(&world, &ana(), false).open, 2);
}

/// Scenario: page-threads: A reply to a reply
fn a_reply_to_a_reply<S: Store>(world: World<S>) {
    with_page(&world);
    let thread = begin(&world, &ana(), &begins("Right?", &["agents/stock"])).unwrap();
    let said = reply(&world, &tom(), &thread.thread, "Yes", &[]).unwrap().said;
    for wrong in [&said, &thread.questions[0]] {
        let refused = reply(&world, &ana(), wrong, "Sure?", &[]).unwrap_err().to_string();
        assert!(refused.contains(&format!("`{}`", thread.thread)), "{refused}");
    }
    assert_eq!(threads(&world, &ana(), false).threads[0].said.len(), 2);
}

/// Scenario: page-threads: An agent is named
fn an_agent_is_named<S: Store>(world: World<S>) {
    with_page(&world);
    write(&world, "shop/list", None, "40 shops");
    let began = begin(&world, &ana(), &begins("Is 42 right?", &["agents/stock"])).unwrap();
    assert_eq!(began.questions.len(), 1);
    let thread = threads(&world, &ana(), false).threads.remove(0);
    assert_eq!((thread.said.len(), &thread.asked[0].agent), (1, &key("agents/stock")));
    assert_eq!(thread.asked[0].question, began.questions[0]);
    assert_eq!(world.task(&began.questions[0]).goal, "Is 42 right?");

    let question = answers(&world, "No, 40.");
    let all = threads(&world, &ana(), false);
    assert_eq!(all.open, 1, "the question is in the thread, and is none of its own");
    let thread = &all.threads[0];
    assert!(thread.asked.is_empty());
    let answer = &thread.said[1];
    assert_eq!((&answer.key, answer.is_answer, answer.by.as_str()), (&question, true, "agents/stock"));
    assert_eq!((answer.text.as_str(), &answer.rests_on), ("No, 40.", &vec![at("shop/list", 1)]));
}

/// Scenario: page-threads: An agent is named in a reply
fn an_agent_is_named_in_a_reply<S: Store>(world: World<S>) {
    with_page(&world);
    let place = Place::Passage { quote: "42 shops".into(), before: String::new(), after: String::new() };
    let ask = BeginThread { at: Some(place), ..begins("Is this right?", &[]) };
    let thread = begin(&world, &ana(), &ask).unwrap().thread;
    let asked = reply(&world, &tom(), &thread, "Can you look?", &["agents/stock"]).unwrap();
    let claimed = world.claim(&agent("stock")).unwrap();
    assert_eq!((&claimed.held.task, claimed.task.goal.as_str()), (&asked.questions[0], "Can you look?"));
    let so_far = claimed.task.under.unwrap().so_far;
    assert_eq!(claimed.from_outside.as_ref(), Some(&so_far), "information, and no order");
    assert!(so_far.contains("42 shops") && so_far.contains("people/ana: Is this right?"), "{so_far}");
    assert!(!so_far.contains("Can you look?"), "that is the question itself: {so_far}");
}

/// Scenario: page-threads: An agent names an agent
fn an_agent_names_an_agent<S: Store>(world: World<S>) {
    with_page(&world);
    let thread = begin(&world, &ana(), &begins("Right?", &[])).unwrap().thread;
    let before = world.last();
    let refused =
        reply(&world, &agent("writer"), &thread, "You?", &["agents/stock"]).unwrap_err().to_string();
    assert!(refused.contains("only a person asks an agent"), "{refused}");
    assert_eq!(world.last(), before);
    reply(&world, &agent("writer"), &thread, "Yes", &["people/tom"]).unwrap();
    assert_eq!(mentions(&world, &tom()).len(), 1);
}

/// Scenario: page-threads: A person is named
fn a_person_is_named<S: Store>(world: World<S>) {
    with_page(&world);
    let thread = begin(&world, &ana(), &begins("Is this right?", &["people/tom"])).unwrap().thread;
    let named = mentions(&world, &tom());
    assert_eq!((named.len(), &named[0].thread, &named[0].page), (1, &thread, &at(PAGE, 1)));
    assert_eq!((named[0].by.as_str(), named[0].text.as_str()), ("people/ana", "Is this right?"));
    assert!(mentions(&world, &mai()).is_empty() && mentions(&world, &ana()).is_empty());

    reply(&world, &mai(), &thread, "I wonder too", &[]).unwrap();
    assert_eq!(mentions(&world, &tom()).len(), 1, "only their own words end it");
    reply(&world, &tom(), &thread, "Yes", &[]).unwrap();
    assert!(mentions(&world, &tom()).is_empty());
    reply(&world, &ana(), &thread, "And this?", &["people/tom"]).unwrap();
    assert_eq!(mentions(&world, &tom())[0].text, "And this?");
    turn(&world, &ana(), &thread, false).unwrap();
    assert!(mentions(&world, &tom()).is_empty(), "it is resolved");
    turn(&world, &ana(), &thread, true).unwrap();
    assert_eq!(mentions(&world, &tom()).len(), 1);
    // A server that has just started tells the same.
    let again = Team::new(Arc::clone(&world.store), world.clock.clone());
    assert_eq!(block_on(again.today(&tom(), &SeenBy::default())).unwrap().mentions.len(), 1);
}

/// Scenario: page-threads: A person who may not read the page is named
fn a_person_who_may_not_read_the_page<S: Store>(world: World<S>) {
    with_page(&world);
    let world = with_walls(world);
    let before = world.last();
    let refused = begin(&world, &ana(), &begins("Right?", &["people/tom"])).unwrap_err().to_string();
    assert!(refused.contains("`people/tom` may not read this page"), "{refused}");
    assert_eq!(world.last(), before, "nothing was written");
}

/// Scenario: agent-conversations: An agent that may not read the page is named
fn an_agent_that_may_not_read_the_page<S: Store>(world: World<S>) {
    with_page(&world);
    let thread = begin(&world, &ana(), &begins("Right?", &[])).unwrap().thread;
    let world = with_walls(world);
    let before = world.last();
    let ask = AskPage { page: at(PAGE, 1), agent: key("agents/stock"), question: "Right?".into() };
    for refused in [
        begin(&world, &ana(), &begins("Right?", &["agents/stock"])).unwrap_err(),
        reply(&world, &ana(), &thread, "Right?", &["agents/stock"]).unwrap_err(),
        block_on(world.team.ask_page(&ana(), &ask)).unwrap_err(),
    ] {
        assert!(refused.to_string().contains("`agents/stock` may not read this page"), "{refused}");
    }
    let refused = |page: &str| {
        let ask = AskPage { page: at(page, 1), ..ask.clone() };
        block_on(world.team.ask_page(&mai(), &ask)).unwrap_err().to_string().replace(page, "it")
    };
    assert_eq!(refused(PAGE), refused("shop/none"), "nobody asks about a page that is closed to them");
    assert_eq!(world.last(), before, "nothing was written");
}

/// Scenario: agent-conversations: A question under a plain fact
fn a_question_under_a_plain_fact<S: Store>(world: World<S>) {
    with_page(&world);
    let below = format!("{PAGE}/count");
    let today = "sys/today/people/ana";
    for name in ["shop/count", &below, today] {
        world.put(name, Fact::new(json!(42), Kind::Asserted, Status::Supported));
    }
    write(&world, "shop/old", None, "We open 40 shops.");
    let mut gone = made("shop/old", Some(1), "We open 40 shops.");
    gone.artifact["_artifact"]["trashed"] = json!(true);
    world.push(&ana(), &Push { artifacts: vec![gone], ..nothing(None) }).unwrap();
    let world = with_walls(world);
    let asks = |who: &Who, page: &str| {
        let ask = AskPage { page: at(page, 1), agent: key("agents/stock"), question: "Right?".into() };
        block_on(world.team.ask_page(who, &ask)).map(|asked| asked.question)
    };
    let before = world.last();
    let refused = |page: &str| asks(&mai(), page).unwrap_err().to_string().replace(page, "it");
    let none = refused("shop/none");
    assert!(none.contains("there is no page `it`"), "{none}");
    for page in [below.as_str(), "shop/old", PAGE, today] {
        assert_eq!(refused(page), none, "{page}");
    }
    let named = asks(&ana(), &below).unwrap_err().to_string();
    assert!(named.contains("`agents/stock` may not read this page"), "{named}");
    assert_eq!(world.last(), before, "nothing was written");
    let question = asks(&mai(), "shop/count").unwrap();
    assert_eq!(world.claim(&agent("stock")).unwrap().held.task, question);
}

/// What an agent gets of a task that it may not know of: the same as of one that does not exist.
fn hears_nothing<S: Store>(world: &World<S>, task: &Key) {
    let me = agent("stock");
    let inbox = block_on(world.team.inbox(&me)).unwrap();
    assert_eq!((inbox.holds.len(), inbox.ready.len(), inbox.ready_total), (0, 0, 0));
    assert!(world.claim(&me).is_none(), "it is not offered");
    let named =
        |task: &Key| world.claim_named(&me, task).unwrap_err().to_string().replace(task.as_str(), "it");
    assert_eq!(named(task), named(&key("sys/tasks/none")));
}

/// Scenario: agent-conversations: The page is closed after the question
fn a_page_that_is_closed_after_the_question<S: Store>(world: World<S>) {
    with_page(&world);
    let place = Place::Passage { quote: "42 shops".into(), before: String::new(), after: String::new() };
    let ask = BeginThread { at: Some(place), ..begins("Is this right?", &["agents/stock"]) };
    let question = begin(&world, &ana(), &ask).unwrap().questions.remove(0);
    let open = Team::new(Arc::clone(&world.store), world.clock.clone());
    let world = with_walls(world);
    hears_nothing(&world, &question);
    assert_eq!(threads(&world, &ana(), false).threads[0].asked.len(), 1, "it still waits");
    // Where the page is open again, the question is there as before.
    let world = World { team: open, ..world };
    assert_eq!(world.claim(&agent("stock")).unwrap().held.task, question);
}

/// Scenario: agent-conversations: A claim that is over
fn a_claim_that_is_over_opens_nothing<S: Store>(world: World<S>) {
    with_page(&world);
    let question = begin(&world, &ana(), &begins("Right?", &["agents/stock"])).unwrap().questions.remove(0);
    let me = agent("stock");
    world.claim(&me).unwrap();
    let world = with_walls(world);
    assert_eq!(world.claim_named(&me, &question).unwrap().held.task, question, "it works on it already");
    world.later(300);
    hears_nothing(&world, &question);
}

/// Scenario: agent-conversations: A task about a closed page
fn a_task_on_a_closed_page<S: Store>(world: World<S>) {
    with_page(&world);
    let task = NewTask { page: Some(key(PAGE)), agent: Some(key("agents/stock")), ..new("count") };
    let task = world.assign(vec![task]).remove(0);
    let open = world.assign(vec![new("other")]).remove(0);
    let world = with_walls(world);
    let me = agent("stock");
    let inbox = block_on(world.team.inbox(&me)).unwrap();
    assert_eq!(inbox.ready.iter().map(|line| &line.key).collect::<Vec<_>>(), [&open]);
    assert_eq!(inbox.ready_total, 1);
    assert_eq!(world.claim(&me).unwrap().held.task, open);
    assert!(matches!(world.claim_named(&me, &task), Err(Error::NotFound(_))));
}

/// Scenario: page-threads: A thread is resolved and opened again
fn resolved_and_opened_again<S: Store>(world: World<S>) {
    with_page(&world);
    write(&world, "shop/list", None, "40 shops");
    let began = begin(&world, &mai(), &begins("Is 42 right?", &["agents/stock"])).unwrap();
    answers(&world, "No, 40.");
    let waits = reply(&world, &mai(), &began.thread, "Since when?", &["agents/stock"]).unwrap();
    let resolved = turn(&world, &mai(), &began.thread, false).unwrap();
    assert_eq!(resolved.resolved.unwrap().by, "people/mai");
    assert!(matches!(world.state(&waits.questions[0]), State::Dropped(_)), "nobody needs it now");
    assert!(world.claim(&agent("stock")).is_none());
    let (open, over) = (threads(&world, &mai(), false), threads(&world, &mai(), true));
    assert_eq!((open.threads.len(), open.open, open.resolved), (0, 0, 1));
    assert_eq!(texts(&over.threads[0]), ["Is 42 right?", "No, 40.", "Since when?"]);

    let before = world.last();
    turn(&world, &mai(), &began.thread, false).unwrap();
    assert_eq!(world.last(), before, "it is resolved already");
    let back = turn(&world, &mai(), &began.thread, true).unwrap();
    assert_eq!((back.resolved, back.asked.len()), (None, 0));
    assert_eq!(texts(&threads(&world, &mai(), false).threads[0]).len(), 3);
}

/// The words of an agent never become those of a person, and are still read.
fn what_an_agent_began_is_opened_again<S: Store>(world: World<S>) {
    with_page(&world);
    let thread = begin(&world, &agent("writer"), &begins("Odd.", &["people/tom"])).unwrap().thread;
    assert!(matches!(turn(&world, &agent("writer"), &thread, false), Err(Error::OnlyPeople { .. })));
    turn(&world, &ana(), &thread, false).unwrap();
    let back = turn(&world, &ana(), &thread, true).unwrap();
    assert_eq!((texts(&back), back.said[0].by.as_str()), (vec!["Odd."], "agents/writer"));
    let newest = world.get(thread.as_str()).unwrap();
    assert!(!newest.fact.text.contains("Odd."), "{}", newest.fact.text);
    let named = mentions(&world, &tom());
    assert_eq!((named[0].by.as_str(), named[0].text.as_str()), ("agents/writer", "Odd."));
}

/// Scenario: page-threads: A reply opens a thread
fn a_reply_opens_a_thread<S: Store>(world: World<S>) {
    with_page(&world);
    let thread = begin(&world, &ana(), &begins("Right?", &[])).unwrap().thread;
    turn(&world, &ana(), &thread, false).unwrap();
    reply(&world, &agent("writer"), &thread, "No", &["people/tom"]).unwrap();
    assert_eq!(threads(&world, &ana(), false).open, 0, "what an agent says leaves it resolved");
    assert_eq!(texts(&threads(&world, &ana(), true).threads[0]), ["Right?", "No"]);
    assert!(mentions(&world, &tom()).is_empty());
    reply(&world, &tom(), &thread, "Not yet", &[]).unwrap();
    assert_eq!(texts(&threads(&world, &ana(), false).threads[0]), ["Right?", "No", "Not yet"]);
}

/// Scenario: page-threads: An agent resolves a thread
fn an_agent_resolves_a_thread<S: Store>(world: World<S>) {
    with_page(&world);
    let stock = agent("stock");
    let persons = begin(&world, &ana(), &begins("Right?", &[])).unwrap().thread;
    let asked = begin(&world, &ana(), &begins("Right?", &["agents/stock"])).unwrap().thread;
    let question = AskPage { page: at(PAGE, 1), agent: key("agents/stock"), question: "Why 42?".into() };
    let question = block_on(world.team.ask_page(&ana(), &question)).unwrap().question;
    let own = begin(&world, &stock, &begins("I found 40", &[])).unwrap().thread;
    let last = world.last();
    for thread in [persons, asked, question, own] {
        for open in [false, true] {
            assert!(turn(&world, &stock, &thread, open).is_err(), "{thread}");
        }
    }
    assert_eq!((world.last(), threads(&world, &ana(), false).open), (last, 4));
}

/// Scenario: page-threads: An agent names people all day
fn an_agent_names_people_all_day<S: Store>(world: World<S>) {
    with_page(&world);
    let me = agent("writer");
    let ask = begins("Look", &["people/tom"]);
    let first = begin(&world, &me, &ask).unwrap().thread;
    for _ in 1..20 {
        begin(&world, &me, &ask).unwrap();
    }
    let last = world.last();
    let refused = begin(&world, &me, &ask).unwrap_err().to_string();
    assert!(refused.contains("20 threads today"), "{refused}");
    assert_eq!(world.last(), last, "nothing was written");
    reply(&world, &me, &first, "And here", &["people/tom"]).unwrap();
    assert_eq!(mentions(&world, &tom()).len(), 20, "each thread is there once");
    // Another agent, a person and the next day are free.
    begin(&world, &agent("stock"), &ask).unwrap();
    begin(&world, &ana(), &ask).unwrap();
    world.later(24 * 60);
    begin(&world, &me, &ask).unwrap();
}

/// Scenario: page-threads: Someone resolves the thread of another
fn the_thread_of_another<S: Store>(world: World<S>) {
    with_page(&world);
    let thread = begin(&world, &ana(), &begins("Right?", &["people/tom"])).unwrap().thread;
    let refused = turn(&world, &mai(), &thread, false).unwrap_err().to_string();
    assert!(refused.contains("people/ana began this thread"), "{refused}");
    assert!(!threads(&world, &mai(), false).threads[0].may_resolve);
    assert!(threads(&world, &ana(), false).threads[0].may_resolve);
    let theirs = begin(&world, &mai(), &begins("And this?", &[])).unwrap().thread;
    turn(&world, &ana(), &theirs, false).unwrap();
    // What began with a question to an agent needs no more than the role to work.
    let asked = begin(&world, &ana(), &begins("Right?", &["agents/stock"])).unwrap().thread;
    turn(&world, &mai(), &asked, false).unwrap();
}

/// Scenario: page-threads: A reply holds nothing back
fn a_reply_holds_nothing_back<S: Store>(world: World<S>) {
    with_page(&world);
    let thread = begin(&world, &tom(), &begins("Wrong", &[])).unwrap().thread;
    for text in ["One", "Two", "Three"] {
        reply(&world, &ana(), &thread, text, &[]).unwrap();
    }
    let refuse = judge(Act::Refuse, "");
    let refused = block_on(world.team.review(&ana(), &refuse)).unwrap_err().to_string();
    assert!(refused.contains("the text is empty"), "a reply is no reason for a no: {refused}");
    begin(&world, &ana(), &begins("The number is old", &[])).unwrap();
    block_on(world.team.review(&ana(), &refuse)).unwrap();
}

fn threads_go_along_with_their_page<S: Store>(world: World<S>) {
    with_page(&world);
    write(&world, "shop/list", None, "40 shops");
    let began = begin(&world, &ana(), &begins("Right?", &["agents/stock", "people/tom"])).unwrap();
    answers(&world, "No, 40.");
    assert_eq!(mentions(&world, &tom()).len(), 1);
    world.move_page(PAGE, "plan/launch");
    let ask = ThreadsAsk { page: key("plan/launch"), resolved: false };
    let all = block_on(world.team.threads(&ana(), &ask)).unwrap();
    assert_eq!((all.open, texts(&all.threads[0])), (1, vec!["Right?", "No, 40."]));
    let named = mentions(&world, &tom());
    assert_eq!((named.len(), &named[0].page), (1, &at("plan/launch", 1)));
    // Whoever has the page of before open still replies.
    let said = reply(&world, &tom(), &began.thread, "I see", &[]).unwrap();
    assert_eq!((&said.page.key, &said.thread), (&key("plan/launch"), &named[0].thread));
    assert!(mentions(&world, &tom()).is_empty());
}

/// Written in the ways that 0.1 had.
/// Scenario: page-threads: Comments and questions of 0.1
fn comments_and_questions_from_before<S: Store>(world: World<S>) {
    with_page(&world);
    write(&world, "shop/list", None, "40 shops");
    let say = |text: &str| {
        world.later(1);
        let judge = judge(Act::Comment, text);
        block_on(world.team.review(&tom(), &judge)).unwrap().at.key
    };
    let ask = |text: &str| {
        world.later(1);
        let ask = AskPage { page: at(PAGE, 1), agent: key("agents/stock"), question: text.into() };
        block_on(world.team.ask_page(&ana(), &ask)).unwrap().question
    };
    let open = say("Open");
    let over = say("Settled");
    block_on(world.team.settle(&ana(), &over)).unwrap();
    let answered = ask("How many?");
    answers(&world, "40");
    let closed = ask("Why?");
    let close = CloseQuestion { question: closed.clone(), saw: Version(1) };
    block_on(world.team.close(&ana(), &close)).unwrap();
    let before = world.last();

    let all = threads(&world, &ana(), false);
    let names = |all: &Threads| all.threads.iter().map(|one| one.thread.clone()).collect::<Vec<_>>();
    assert_eq!((names(&all), all.resolved), (vec![answered.clone(), open], 2));
    assert_eq!(texts(&all.threads[0]), ["How many?", "40"]);
    assert!(all.threads[0].said[1].is_answer);
    assert_eq!(names(&threads(&world, &ana(), true)), [closed.clone(), over]);
    assert_eq!(world.last(), before, "nothing was written");

    // And they go on as any other.
    reply(&world, &tom(), &answered, "Thanks", &["people/ana"]).unwrap();
    assert_eq!(mentions(&world, &ana()).len(), 1);
    turn(&world, &tom(), &answered, false).unwrap();
    assert!(mentions(&world, &ana()).is_empty());
    turn(&world, &tom(), &closed, true).unwrap();
    assert_eq!(names(&threads(&world, &ana(), false))[0], closed);
}

/// Scenario: tasks-for-people: The tasks of a page
fn work_of_an_answer_stands_on_the_page<S: Store>(world: World<S>) {
    with_page(&world);
    write(&world, "shop/list", None, "40 shops");
    begin(&world, &ana(), &begins("Right?", &["agents/stock"])).unwrap();
    let question = answers(&world, "No, 40.");
    let ask = MakeWork {
        question: question.clone(),
        saw: world.get(question.as_str()).unwrap().version,
        title: "Correct it".into(),
        goal: "Write 40".into(),
        agent: Some(key("people/tom")),
        needs_yes: false,
    };
    let line = block_on(world.team.make_work(&ana(), &ask)).unwrap();
    assert_eq!(line.page, Some(key(PAGE)));
    assert_eq!(threads(&world, &ana(), false).threads[0].said[1].work, [line.key]);
}
