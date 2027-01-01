//! Threads on a canvas: anchored to an element, frame or the whole canvas, with people and agents.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::sync::Arc;

use common::{World, agent, ana, at, block_on, key, made, nothing, who};
use factkeep_contract::{FactId, Key, Place, Store, Version};
use factkeep_team::shapes::{
    BeginThread, Made, Mentioned, Push, ReadCanvas, Reply, ReplyInThread, Role, SaidInThread, SeenBy, Thread,
    Threads, ThreadsAsk, TurnThread, Who,
};
use factkeep_team::{Error, Team};

const CANVAS: &str = "canvases/launch";

fn tom() -> Who {
    who("people/tom", Role::Work, "page")
}

fn mai() -> Who {
    who("people/mai", Role::Work, "page")
}

fn canvas_json(elements: serde_json::Value) -> serde_json::Value {
    serde_json::json!({"_artifact": {"title": "Launch sketch", "body": {"canvas": {"format": 1, "elements": elements}}}})
}

fn sticky(id: &str, text: &str, frame: Option<&str>) -> serde_json::Value {
    let mut value = serde_json::json!({"id": id, "at": {"x": 0.0, "y": 0.0, "width": 220.0, "height": 120.0}, "kind": {"sticky": {"text": text}}});
    if let Some(frame) = frame {
        value["frame"] = serde_json::json!(frame);
    }
    value
}

fn push_canvas<S: Store>(world: &World<S>, saw: Option<u64>, artifact: serde_json::Value) {
    let made = Made { key: key(CANVAS), saw: saw.map(Version), artifact };
    world.push(&ana(), &Push { artifacts: vec![made], ..nothing(None) }).unwrap();
}

fn canvas_begins(at: Option<Place>, text: &str, mentions: &[&str]) -> BeginThread {
    BeginThread {
        id: None,
        key: Some(key(CANVAS)),
        saw: Version(1),
        text: text.into(),
        at,
        mentions: mentions.iter().map(|name| key(name)).collect(),
        shown: None,
    }
}

fn begin<S: Store>(world: &World<S>, by: &Who, ask: &BeginThread) -> Result<SaidInThread, Error> {
    world.later(1);
    block_on(world.team.begin_thread(by, ask))
}

fn reply<S: Store>(
    world: &World<S>,
    by: &Who,
    thread: &Key,
    text: &str,
    mentions: &[&str],
) -> Result<SaidInThread, Error> {
    world.later(1);
    let mentions = mentions.iter().map(|name| key(name)).collect();
    block_on(
        world
            .team
            .reply_in_thread(by, &ReplyInThread { thread: thread.clone(), text: text.into(), mentions }),
    )
}

fn turn<S: Store>(world: &World<S>, by: &Who, thread: &Key, open: bool) -> Result<Thread, Error> {
    world.later(1);
    let ask = TurnThread { thread: thread.clone() };
    if open {
        block_on(world.team.open_thread_again(by, &ask))
    } else {
        block_on(world.team.resolve_thread(by, &ask))
    }
}

fn try_threads<S: Store>(world: &World<S>, by: &Who, resolved: bool) -> Result<Threads, Error> {
    block_on(world.team.threads(by, &ThreadsAsk { page: key(CANVAS), resolved }))
}

fn threads<S: Store>(world: &World<S>, by: &Who, resolved: bool) -> Threads {
    try_threads(world, by, resolved).unwrap()
}

fn texts(thread: &Thread) -> Vec<&str> {
    thread.said.iter().map(|said| said.text.as_str()).collect()
}

fn mentioned<S: Store>(world: &World<S>, by: &Who) -> Vec<Mentioned> {
    let today = block_on(world.team.today(by, &SeenBy::default())).unwrap();
    today.mentions
}

fn write_page<S: Store>(world: &World<S>, name: &str, text: &str) {
    world.push(&ana(), &Push { artifacts: vec![made(name, None, text)], ..nothing(None) }).unwrap();
}

/// The agent stock answers the one question that waits for it.
fn answers<S: Store>(world: &World<S>, text: &str) -> Key {
    let me = agent("stock");
    let claimed = world.claim(&me).unwrap();
    let reply = Reply { held: claimed.held.clone(), text: text.into(), rests_on: vec![at("shop/list", 1)] };
    block_on(world.team.reply(&me, &reply)).unwrap();
    claimed.held.task
}

/// The same world, where the canvas is closed to everyone but Ana.
fn closed_to_others<S: Store>(world: World<S>) -> World<S> {
    let id = world.get(CANVAS).unwrap().id.unwrap();
    let may = move |who: &Who, page: &FactId| *page != id || who.name.as_str() == "people/ana";
    let team = Team::new(Arc::clone(&world.store), world.clock.clone()).with_walls(may);
    World { team, ..world }
}

/// Scenario: canvas-threads: A comment on a sticky
/// Scenario: canvas-threads: The element moves
/// Scenario: canvas-threads: The element is removed
#[test]
fn a_thread_on_a_sticky_follows_its_id_and_falls_back_when_it_is_gone() {
    let world = common::in_memory();
    let first = canvas_json(serde_json::json!([
        {"id": "f1", "at": {"x": 0.0, "y": 0.0, "width": 400.0, "height": 300.0}, "kind": {"frame": {"title": "Launch"}}},
        sticky("s1", "Who is it for?", Some("f1")),
        sticky("s2", "Elsewhere", None),
    ]));
    push_canvas(&world, None, first);
    let began =
        begin(&world, &ana(), &canvas_begins(Some(Place::Element("s1".into())), "Is this right?", &[]))
            .unwrap();
    reply(&world, &tom(), &began.thread, "I think so", &[]).unwrap();
    let one = threads(&world, &tom(), false);
    assert_eq!((one.open, one.threads[0].at.clone()), (1, Some(Place::Element("s1".into()))));
    assert_eq!(texts(&one.threads[0]), ["Is this right?", "I think so"]);

    // The sticky moves: the same ID still anchors the thread.
    let mut moved = sticky("s1", "Who is it for?", Some("f1"));
    moved["at"]["x"] = serde_json::json!(80.0);
    push_canvas(
        &world,
        Some(1),
        canvas_json(serde_json::json!([
            {"id": "f1", "at": {"x": 0.0, "y": 0.0, "width": 400.0, "height": 300.0}, "kind": {"frame": {"title": "Launch"}}},
            moved,
            sticky("s2", "Elsewhere", None),
        ])),
    );
    let after_move = threads(&world, &tom(), false);
    assert_eq!(after_move.threads[0].at, Some(Place::Element("s1".into())));
    assert_eq!(after_move.threads[0].about, Version(1));

    // The sticky is removed in version 3, and a copy with the same words stands elsewhere. The thread keeps its old
    // place and words, and the copy gets no thread.
    push_canvas(
        &world,
        Some(2),
        canvas_json(serde_json::json!([
            {"id": "f1", "at": {"x": 0.0, "y": 0.0, "width": 400.0, "height": 300.0}, "kind": {"frame": {"title": "Launch"}}},
            sticky("s9", "Who is it for?", None),
            sticky("s2", "Elsewhere", None),
        ])),
    );
    let after = threads(&world, &tom(), false);
    assert_eq!(after.threads.len(), 1, "the copy gets no thread");
    let thread = &after.threads[0];
    assert_eq!((&thread.at, thread.about), (&Some(Place::Element("s1".into())), Version(1)));
    assert_eq!(texts(thread), ["Is this right?", "I think so"]);
    let old = block_on(world.team.read_canvas(
        &tom(),
        &ReadCanvas { key: key(CANVAS), version: Some(Version(1)), after: None, limit: None },
    ))
    .unwrap();
    let old_s1 = old.elements.iter().find(|one| one.id == "s1").unwrap();
    assert_eq!(old_s1.text, "Who is it for?", "the fallback keeps the old words");
    assert!(after.threads.iter().all(|one| one.at != Some(Place::Element("s9".into()))));
}

/// Scenario: canvas-threads: A comment on a frame or region
/// Scenario: canvas-threads: A comment on the whole canvas
#[test]
fn a_comment_on_a_frame_or_the_whole_canvas() {
    let world = common::in_memory();
    let artifact = canvas_json(serde_json::json!([
        {"id": "f1", "at": {"x": 0.0, "y": 0.0, "width": 400.0, "height": 300.0}, "kind": {"frame": {"title": "Launch"}}},
        sticky("s1", "Who is it for?", Some("f1")),
    ]));
    push_canvas(&world, None, artifact);
    begin(&world, &ana(), &canvas_begins(Some(Place::Element("f1".into())), "About the frame", &[])).unwrap();
    begin(&world, &ana(), &canvas_begins(None, "About the whole canvas", &[])).unwrap();
    let all = threads(&world, &tom(), false);
    assert_eq!(all.open, 2, "both anchors open a thread");
    assert!(all.threads.iter().any(|one| one.at == Some(Place::Element("f1".into()))));
    assert!(all.threads.iter().any(|one| one.at.is_none()));
    // A frame is a place, and a removed frame cannot anchor a new comment.
    let gone = begin(&world, &ana(), &canvas_begins(Some(Place::Element("gone".into())), "Where?", &[]));
    assert!(matches!(gone, Err(Error::Invalid(_))));
}

/// Scenario: canvas-threads: An agent is named
/// Scenario: canvas-threads: A person is named
/// Scenario: canvas-threads: An agent names an agent
/// Scenario: canvas-threads: A person who may not read is named
#[test]
fn a_canvas_thread_names_people_and_agents() {
    let world = common::in_memory();
    push_canvas(&world, None, canvas_json(serde_json::json!([sticky("s1", "Who is it for?", None)])));
    write_page(&world, "shop/list", "40 shops");
    let began = begin(
        &world,
        &ana(),
        &canvas_begins(Some(Place::Element("s1".into())), "Is 42 right?", &["agents/stock", "people/tom"]),
    )
    .unwrap();
    assert_eq!(began.questions.len(), 1);
    let all = threads(&world, &ana(), false);
    assert_eq!((all.threads[0].said.len(), &all.threads[0].asked[0].agent), (1, &key("agents/stock")));
    let named = mentioned(&world, &tom());
    assert_eq!((named.len(), &named[0].thread, &named[0].page.key), (1, &began.thread, &key(CANVAS)));
    assert_eq!(named[0].text, "Is 42 right?");

    let question = answers(&world, "No, 40.");
    let all = threads(&world, &ana(), false);
    let thread = &all.threads[0];
    assert!(thread.asked.is_empty());
    let answer = &thread.said[1];
    assert_eq!((&answer.key, answer.is_answer, answer.by.as_str()), (&question, true, "agents/stock"));
    assert_eq!((answer.text.as_str(), &answer.rests_on), ("No, 40.", &vec![at("shop/list", 1)]));

    // Only a person asks an agent: an agent naming another agent is refused, and nothing is stored.
    let before = world.last();
    let refused =
        reply(&world, &agent("writer"), &began.thread, "You?", &["agents/stock"]).unwrap_err().to_string();
    assert!(refused.contains("only a person asks an agent"), "{refused}");
    assert_eq!(world.last(), before);
    // An agent may name a person, who then finds the thread in Today.
    reply(&world, &agent("writer"), &began.thread, "Yes", &["people/tom"]).unwrap();
    assert!(!mentioned(&world, &tom()).is_empty());

    // Someone who may not read the canvas may not be named in it.
    let world = closed_to_others(world);
    let before = world.last();
    let refused =
        begin(&world, &ana(), &canvas_begins(Some(Place::Element("s1".into())), "Right?", &["people/tom"]))
            .unwrap_err()
            .to_string();
    assert!(refused.contains("may not read"), "{refused}");
    assert_eq!(world.last(), before, "nothing was written");
}

/// Scenario: canvas-threads: A thread is resolved and opened again
/// Scenario: canvas-threads: A reader or an agent resolves a thread
/// Scenario: canvas-threads: A closed canvas is asked for
/// Scenario: canvas-threads: A reply from a reader
/// Scenario: canvas-threads: A reply opens the thread
#[test]
fn a_canvas_thread_resolves_by_the_right_people() {
    let world = common::in_memory();
    push_canvas(&world, None, canvas_json(serde_json::json!([sticky("s1", "Who is it for?", None)])));
    write_page(&world, "shop/list", "40 shops");
    let began = begin(&world, &ana(), &canvas_begins(Some(Place::Element("s1".into())), "Is 42 right?", &[]))
        .unwrap();
    reply(&world, &tom(), &began.thread, "I think so", &[]).unwrap();
    let resolved = turn(&world, &ana(), &began.thread, false).unwrap();
    assert_eq!(resolved.resolved.unwrap().by, "people/ana");
    assert_eq!((threads(&world, &tom(), false).open, threads(&world, &tom(), true).resolved), (0, 1));
    assert_eq!(texts(&threads(&world, &tom(), true).threads[0]), ["Is 42 right?", "I think so"]);
    let back = turn(&world, &ana(), &began.thread, true).unwrap();
    assert_eq!(back.resolved, None);
    assert_eq!(texts(&threads(&world, &tom(), false).threads[0]), ["Is 42 right?", "I think so"]);

    // A reader cannot reply, resolve or open it; an agent cannot resolve it.
    let guest = who("people/guest", Role::Read, "page");
    let before = world.last();
    assert!(matches!(reply(&world, &guest, &began.thread, "No", &[]), Err(Error::Forbidden { .. })));
    assert!(matches!(turn(&world, &guest, &began.thread, false), Err(Error::Forbidden { .. })));
    assert!(matches!(turn(&world, &guest, &began.thread, true), Err(Error::Forbidden { .. })));
    assert_eq!(world.last(), before, "nothing was written");
    assert!(matches!(
        turn(&world, &agent("writer"), &began.thread, false),
        Err(Error::OnlyPeople { .. } | Error::Forbidden { .. })
    ));

    // A reply of an agent stands in a resolved thread and leaves it resolved; a person's reply opens it.
    turn(&world, &ana(), &began.thread, false).unwrap();
    reply(&world, &agent("writer"), &began.thread, "No", &[]).unwrap();
    assert_eq!(threads(&world, &tom(), false).open, 0, "what an agent says leaves it resolved");
    assert_eq!(texts(&threads(&world, &tom(), true).threads[0]), ["Is 42 right?", "I think so", "No"]);
    reply(&world, &tom(), &began.thread, "Not yet", &[]).unwrap();
    assert_eq!(
        texts(&threads(&world, &tom(), false).threads[0]),
        ["Is 42 right?", "I think so", "No", "Not yet"]
    );

    // A closed canvas answers as one that is not there, for its threads and for a reply by key.
    let world = closed_to_others(world);
    let denied = try_threads(&world, &mai(), false).unwrap_err();
    assert!(matches!(denied, Error::NotFound(_)), "{denied:?}");
    let denied = reply(&world, &mai(), &began.thread, "No", &[]).unwrap_err();
    assert!(matches!(denied, Error::NotFound(_)), "{denied:?}");
    assert!(threads(&world, &ana(), false).open >= 1);
}
