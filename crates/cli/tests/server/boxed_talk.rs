//! Messages to agents with a harness, and Stop: a real server, a real runner and the real wall, with a stand-in for the harness.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::{Child, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::boxed::{ALL_THREE, HARNESS, PREPARES, World, model_that};
use super::client::{everything, said};
use super::commands::err;

const TAKES: &str = "tokens_per_day = 100_000\ntakes = \"every task for it\"\n";
const NAME: &str = "agents/analyst";

/// A runner that goes on until it is dropped. It is killed then, as a computer that loses its power.
struct Running(Child);

impl Running {
    fn on(world: &World) -> Self {
        let mut command = world.runner(&[]);
        Self(command.stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap())
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.0.kill().ok();
        self.0.wait().ok();
    }
}

/// A world in which the agent has an approved page that says what runs it.
fn with_page(act: &str) -> World {
    let world = World::ready(act);
    give_page(&world, NAME);
    world
}

fn give_page(world: &World, name: &str) {
    world.settings(TAKES);
    let place = world.shop.asks.work.join("analyst");
    fs::create_dir_all(&place).unwrap();
    fs::write(place.join("AGENTS.md"), "# Analyst\n").unwrap();
    fs::write(place.join("agent.toml"), "runs = \"plugins/box\"\n").unwrap();
    world.shop.asks.json(&["artifact", "put", name, "analyst"]);
    let ask = json!({"key": name, "saw": 1, "act": "approve", "text": "Read"});
    world.shop.server.post(&world.shop.ana, "/v1/team/review", &ask).is(200);
}

fn write(world: &World, says: &Value) {
    let ask = json!({"agent": NAME, "says": says});
    world.shop.server.post(&world.shop.ana, "/v1/do/message.write", &ask).is(200);
}

fn words(world: &World, text: &str, now: bool) {
    write(world, &json!({"words": {"text": text, "now": now}}));
}

fn talk(world: &World) -> Value {
    world.shop.server.get_once(&world.shop.ana, &format!("/v1/messages?agent={NAME}")).is(200).json()
}

/// What became of the message with this number.
fn state(world: &World, number: usize) -> Value {
    talk(world)["messages"][number]["state"].clone()
}

fn assign(world: &World) -> String {
    let task = json!([{"name": "may", "title": "Look at May", "goal": "Write reports/may.md.", "for": NAME}]);
    fs::write(world.shop.asks.work.join("tasks.json"), task.to_string()).unwrap();
    world.shop.asks.json(&["assign", "tasks.json"])["tasks"][0].as_str().unwrap().into()
}

fn task(world: &World, task: &str) -> Value {
    world.shop.asks.json(&["get", task])["facts"][0]["fact"]["value"]["_task"].clone()
}

fn until(what: &str, seconds: u64, mut is: impl FnMut() -> bool) {
    let start = Instant::now();
    while !is() {
        assert!(start.elapsed() < Duration::from_secs(seconds), "not within {seconds} seconds: {what}");
        sleep(Duration::from_millis(200));
    }
}

/// Whether any file of the server has these words.
fn is_stored(world: &World, words: &str) -> bool {
    let has = |bytes: &[u8]| bytes.windows(words.len()).any(|part| part == words.as_bytes());
    everything(&world.shop.folder.path).iter().any(|(_, bytes)| has(bytes))
}

/// How many walls stand of which nobody knows yet that nothing is left behind them.
fn walls(world: &World) -> usize {
    fs::read_dir(world.seat().join("walls")).map_or(0, Iterator::count)
}

fn prompts(world: &World) -> Vec<String> {
    let all = world.lines("seen");
    all.iter().filter_map(|line| line.get("prompt")?.as_str().map(str::to_owned)).collect()
}

/// Works on a task until it is told to end the turn, and hands in when it is told to go on.
const WAITS: &str = "
        if 'new task' in prompt:
            uses('sleep 100', 'in_progress'); told(); stop = 'cancelled'
        elif 'Go on with your task' in prompt:
            tool('push', {'held': held, 'done': True, 'note': 'Done', 'documents': [{'key': 'reports/may', 'title': 'May', 'markdown': '410'}]})
        else: says('I look at May.')";

/// Scenario: agent-messages: A question and its answer
/// Scenario: agent-sessions: Work after a pause
#[test]
fn an_agent_answers_and_remembers_the_talk() {
    let world = with_page("uses('ls', 'completed'); says(f'I heard {len(before)} before. ')");
    words(&world, "Which files do you have?", false);
    let (ran, said) = world.run();
    assert_eq!(ran["answered"], 1, "{ran} {said}");
    let answer = state(&world, 0)["done"]["text"].clone();
    assert_eq!(answer, "I heard 0 before. My last words");
    let prompt = &prompts(&world)[0];
    assert!(prompt.contains("people/ana") && prompt.contains("Which files do you have?"), "{prompt}");
    words(&world, "And now?", false);
    world.run();
    assert_eq!(state(&world, 1)["done"]["text"], "I heard 1 before. My last words", "the same session");
    // Without anything that waits, nothing starts.
    world.run();
    assert_eq!(prompts(&world).len(), 2);
}

/// Scenario: agent-wall: The admin prepares an agent behind its wall
/// Scenario: agent-wall: The admin moves a page behind its wall
/// Scenario: agent-wall: A mandate is only tried
#[test]
fn an_admin_prepares_an_agent_and_moves_only_what_nobody_approved() {
    let world = World::ready_for("agents/admin", ALL_THREE, PREPARES);
    give_page(&world, "agents/admin");
    let server = &world.shop.server;
    for key in ["inbox/oven", "inbox/rules"] {
        let page = json!({"_artifact": {"title": key, "body": {"markdown": "Clean it on Friday."}}});
        let made = json!({"artifacts": [{"key": key, "artifact": page}]});
        server.post(&world.shop.planner, "/v1/team/push", &made).is(200);
    }
    let yes = json!({"key": "inbox/rules", "saw": 1, "act": "approve"});
    server.post(&world.shop.ana, "/v1/team/review", &yes).is(200);
    let ana = [("Authorization", &*format!("Bearer {}", world.shop.ana)), ("x-factkeep-protocol", "1")];
    let read = |path: &str| server.ask("GET", path, &ana, b"").is(200).json();
    let mandates = read("/v1/mandates");
    let asked = json!({"agent": "agents/admin", "says": {"words": {"text": "Tidy up.", "now": false}}});
    server.post(&world.shop.ana, "/v1/do/message.write", &asked).is(200);

    let (ran, said) = world.run();
    assert_eq!(ran["answered"], 1, "{ran} {said}");
    let calls = world.seen("calls");
    assert_eq!(calls["kept"], json!([201, 201]), "{calls}");
    assert_eq!((&calls["agent"][0], &calls["open"][0]), (&json!(200), &json!(200)), "{calls}");
    for what in ["approved", "both", "decide"] {
        assert_eq!(calls[what], 403, "{what}: {calls}");
    }
    assert_eq!(read("/v1/page?key=agents/reader")["review"]["standing"], "waiting");
    assert_eq!(read("/v1/page?key=inbox/oven")["key"], "guides/oven", "its old address leads there");
    assert_eq!(read("/v1/page?key=inbox/rules")["key"], "inbox/rules");
    assert_eq!(calls["tried"][0], 200, "{calls}");
    assert!(calls["tried"][1].as_str().unwrap().contains("in_words"), "{calls}");
    assert_eq!(read("/v1/mandates")["mandates"], mandates["mandates"], "it was only tried");
}

/// Scenario: agent-sessions: The session cannot come back
#[test]
fn a_session_that_is_gone_is_said() {
    let world = with_page("os.remove(SESSIONS)");
    words(&world, "One", false);
    world.run();
    words(&world, "Two", false);
    world.run();
    assert_eq!(world.seen("resumed"), "s1");
    let answer = state(&world, 1)["done"]["text"].clone();
    assert!(answer.as_str().unwrap().contains("forgotten the talk before"), "{answer}");
}

/// Scenario: bundle-pages: Whose computer it is
#[test]
fn the_page_of_a_harness_shows_tokens_and_limits() {
    let world = with_page("says('Here. ')");
    let listed = || {
        let path = format!("/v1/bundle/agents?bundle={HARNESS}");
        world.shop.server.get_once(&world.shop.ana, &path).is(200).json()["agents"].clone()
    };
    let before = listed();
    assert_eq!((&before[0]["agent"], before[0]["work"].get("uses")), (&json!(NAME), None), "nobody told yet");
    words(&world, "Hello", false);
    world.run();
    let now = listed()[0]["work"].clone();
    let uses = &now["uses"];
    assert_eq!((&uses["tokens_per_day"], &uses["minutes"]), (&json!(100_000), &json!(240)), "{now}");
    assert!(uses["tokens"].as_u64().is_some(), "{now}");
    assert_eq!(now["runs"], false);
    assert_eq!(now.get("computer"), None, "nobody gave this computer a name");
    let login = |key: &str, path: &str, ask: Value| {
        let made = world.shop.server.post(key, path, &ask).is(200).json();
        made["secret"].as_str().unwrap().to_owned()
    };
    let office = login(&world.shop.ana, "/v1/login/computer", json!({"computer": "Office"}));
    let agent = login(&office, "/v1/login/agent", json!({"as": NAME}));
    world.shop.server.post(&agent, "/v1/do/work.tell", &json!({"runs": false})).is(200);
    assert_eq!(listed()[0]["work"]["computer"], "Office");
    let lies = json!({"runs": true, "computer": "The computer of Tom"});
    let key = world.shop.folder.key("acme", NAME, "work").1;
    world.shop.server.post(&key, "/v1/do/work.tell", &lies).is(400);
}

/// Scenario: bundle-pages: The bundle is taken back
#[test]
fn an_agent_stops_when_its_harness_is_taken_back() {
    let world = with_page(WAITS);
    let at = assign(&world);
    words(&world, "Hello", false);
    let _runner = Running::on(&world);
    let get = |path: &str| world.shop.server.get_once(&world.shop.ana, path).is(200).json();
    let work = || get(&format!("/v1/work?agent={NAME}"));
    until("it works on the task", 30, || work()["steps"][0]["what"] == "bash: sleep 100");
    let before = talk(&world)["messages"].clone();
    world.judge("refuse");
    until("it stopped", 60, || work()["runs"] == false);
    until("the task is given back", 30, || task(&world, &at)["state"].get("claimed").is_none());
    let after = talk(&world)["messages"].clone();
    assert_eq!(after[0]["says"], before[0]["says"], "what was said is still there");
}

/// Scenario: bundle-pages: An agent stopped by itself
#[test]
fn an_agent_without_tokens_says_so_and_waits_for_no_word() {
    let world = with_page("note(call=model(200_000)[0])");
    world.settings(&TAKES.replace("100_000", "20_000"));
    words(&world, "Hello", false);
    let uses = || {
        let path = format!("/v1/work?agent={NAME}");
        world.shop.server.get_once(&world.shop.ana, &path).is(200).json()["uses"].clone()
    };
    let (ran, said) = world.run();
    assert_eq!(world.seen("call"), 402, "{ran} {said}");
    world.run();
    assert_eq!(uses()["spent"], true, "{}", uses());
    assert_eq!(talk(&world).get("halted"), None, "it goes on tomorrow, and nobody has to say so");
    world.settings(&TAKES.replace("100_000", "900_000"));
    world.run();
    assert_eq!(uses().get("spent"), None, "a larger limit counts at once");
}

/// Scenario: agent-wall: Too many calls failed today
#[test]
fn an_agent_whose_model_fails_too_often_stops_and_says_so() {
    let mut world = with_page("note(calls=[model()[0], model()[0]])");
    let (model_at, _calls) = model_that("500 X");
    world.model_at = model_at;
    world.settings(TAKES);
    let calls = || -> Vec<Value> {
        world.lines("seen").iter().filter_map(|line| line.get("calls").cloned()).collect()
    };
    words(&world, "Hello", false);
    let (ran, said) = world.run();
    assert_eq!(calls(), [json!([500, 500])], "{ran} {said}");
    let count = world.seat().join("state/used.json");
    let mut used: Value = serde_json::from_slice(&fs::read(&count).unwrap()).unwrap();
    assert_eq!((&used["tokens"], &used["failed"]), (&json!(0), &json!(2)));
    used["failed"] = 99.into();
    fs::write(&count, used.to_string()).unwrap();
    let at = assign(&world);
    let (ran, said) = world.run();
    assert_eq!(calls().last(), Some(&json!([500, 402])), "{ran} {said}");
    let given = task(&world, &at);
    assert_eq!(given["state"], "open", "{given}");
    assert!(given["note"].as_str().unwrap().contains("100 calls to its model failed today"), "{given}");
    world.run();
    let path = format!("/v1/work?agent={NAME}");
    let uses = world.shop.server.get_once(&world.shop.ana, &path).is(200).json()["uses"].clone();
    assert_eq!(
        (&uses["failing"], &uses["tokens"], uses.get("spent")),
        (&json!(true), &json!(0), None),
        "{uses}"
    );
    assert_eq!(calls().len(), 2, "it began again");
}

/// Scenario: agent-wall: The key is refused or the money is gone
#[test]
fn an_agent_without_a_good_account_stops_until_a_person_lets_it_go_on() {
    for (status, words) in [("402 X", "no money left"), ("401 X", "does not take the key")] {
        let mut world = with_page("note(calls=[model()[0] for _ in range(3)])");
        let (model_at, calls) = model_that(status);
        world.model_at = model_at;
        world.settings(TAKES);
        let at = assign(&world);
        let (ran, said) = world.run();
        assert_eq!(calls.try_iter().count(), 1, "{ran} {said}");
        let (given, halted) = (task(&world, &at), talk(&world)["halted"].clone());
        assert_eq!((&given["state"], &halted["by"]), (&json!("open"), &json!(NAME)), "{halted}");
        for why in [&given["note"], &halted["why"]] {
            assert!(why.as_str().unwrap().contains(words), "{why}");
        }
        world.run();
        assert_eq!(prompts(&world).len(), 1, "it began again by itself");
        write(&world, &json!({"go_on": {}}));
        world.run();
        assert_eq!((prompts(&world).len(), calls.try_iter().count()), (2, 1));
    }
}

/// Three calls go out at once, the fourth after 5 seconds and the fifth after 10 more. The sixth waits for 20, and in
/// that time the stop has to arrive.
///
/// Scenario: agent-wall: Stop while a call waits
#[test]
fn stop_does_not_wait_for_a_call_that_waits() {
    let mut world = with_page("note(calls=[model()[0] for _ in range(20)])");
    let (model_at, calls) = model_that("500 X");
    world.model_at = model_at;
    world.settings(TAKES);
    let at = assign(&world);
    let _runner = Running::on(&world);
    for number in 1..=5 {
        assert!(calls.recv_timeout(Duration::from_secs(40)).is_ok(), "call {number} did not come");
    }
    let waits = Instant::now();
    sleep(Duration::from_secs(1));
    assert!(calls.try_recv().is_err(), "the sixth call does not wait");
    write(&world, &json!({"stop": {"why": "The model is ill"}}));
    until("the stop arrived", 30, || talk(&world)["halted"]["arrived"] == true);
    // The sixth call waits 20 seconds. A stop that arrives before it did not wait for the call; on a busy
    // computer the message can take some seconds, so leave the call's whole wait as the margin and check
    // that the call did not go out meanwhile.
    assert!(calls.try_recv().is_err(), "the sixth call went out before the stop arrived");
    assert!(waits.elapsed() < Duration::from_secs(20), "it waited for the call");
    until("it is given back", 10, || task(&world, &at)["state"] == "open");
    // Past the time at which the sixth call would have gone out.
    sleep(Duration::from_secs(24).saturating_sub(waits.elapsed()));
    assert!(calls.try_recv().is_err(), "a call went out after the stop");
}

/// Scenario: agent-messages: Stop and say this
/// Scenario: agent-messages: Someone watches
/// Scenario: agent-messages: Someone looks for the work in the store
#[test]
fn a_message_can_interrupt_and_the_task_stays() {
    let world = with_page(WAITS);
    let at = assign(&world);
    let _runner = Running::on(&world);
    let work =
        || world.shop.server.get_once(&world.shop.ana, &format!("/v1/work?agent={NAME}")).is(200).json();
    until("the work is seen", 20, || work()["steps"][0]["what"] == "bash: sleep 100");
    let now = work();
    assert_eq!(
        (&now["runs"], &now["at"], &now["steps"][0]["is"]),
        (&json!(true), &json!(at), &json!("runs"))
    );
    words(&world, "Use the prices of May", true);
    until("the task is done", 30, || task(&world, &at)["state"] == "done");
    assert_eq!(state(&world, 0)["done"]["text"], "I look at May.My last words");
    let prompts = prompts(&world);
    assert_eq!(prompts.len(), 3, "{prompts:?}");
    assert!(prompts[1].contains("Use the prices of May") && prompts[1].contains("You still have your task"));
    assert_eq!(world.lines("seen").iter().filter(|line| line.get("told").is_some()).count(), 1);
    until("the runner says that it ended", 10, || work()["runs"] == false);
    // The whole store is a folder of files, and none of them has the words.
    assert!(!is_stored(&world, "sleep 100"), "live work was stored");
    assert!(is_stored(&world, "Use the prices of May"), "this looks at the right place");
}

/// Scenario: agent-messages: A message during work
#[test]
fn a_message_waits_for_the_end_of_the_turn() {
    let act = "
        if 'new task' in prompt:
            import time
            time.sleep(8)
            tool('push', {'held': held, 'done': True, 'note': 'Done', 'documents': [{'key': 'reports/may', 'title': 'May', 'markdown': '410'}]})";
    let world = with_page(act);
    let at = assign(&world);
    let _runner = Running::on(&world);
    until("it works", 20, || !prompts(&world).is_empty());
    words(&world, "How is it going?", false);
    sleep(Duration::from_secs(4));
    assert_eq!(state(&world, 0), json!({"waits": {}}), "the turn goes on");
    until("it answered", 20, || state(&world, 0).get("done").is_some());
    assert_eq!(task(&world, &at)["state"], "done");
}

/// Scenario: agent-sessions: Stop
/// Scenario: agent-sessions: Stop reaches what a command left behind
#[test]
fn stop_ends_the_work_and_gives_the_task_back() {
    let world = with_page(WAITS);
    let at = assign(&world);
    let _runner = Running::on(&world);
    until("it works", 20, || !prompts(&world).is_empty());
    let pressed = Instant::now();
    write(&world, &json!({"stop": {"why": "The prices are wrong"}}));
    until("it is given back", 30, || task(&world, &at)["state"] == "open");
    until("the stop arrived", 30, || talk(&world)["halted"]["arrived"] == true);
    assert!(pressed.elapsed() < Duration::from_secs(30));
    let note = task(&world, &at)["note"].clone();
    assert!(note.as_str().unwrap().contains("The prices are wrong"), "{note}");
    assert_eq!(walls(&world), 0, "a wall is left");
    // The task is ready again, and nothing starts before someone says so.
    sleep(Duration::from_secs(6));
    assert_eq!(prompts(&world).len(), 1);
    write(&world, &json!({"go_on": {}}));
    until("it began again", 20, || prompts(&world).len() == 2);
}

/// Scenario: agent-sessions: Stop and a task that it took by itself
#[test]
fn stop_gives_back_every_task_that_the_agent_holds() {
    let world = with_page(
        "note(took=tool('claim', {'task': 'TASK', 'minutes': 240})[0]); told(); stop = 'cancelled'",
    );
    let harness = world.at.path().join("stand-in.py");
    let at = assign(&world);
    let text = fs::read_to_string(&harness).unwrap();
    fs::write(&harness, text.replace("'TASK'", &format!("'{at}'"))).unwrap();
    // Another start of the same agent works on one, and a person on another.
    let shop = &world.shop;
    let elsewhere = shop.folder.key("acme", NAME, "work").1;
    let task_for = |name: &str, more: Value| {
        let mut one = json!({"name": name, "title": name, "goal": "Look."});
        one.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        fs::write(shop.asks.work.join("tasks.json"), json!([one]).to_string()).unwrap();
        shop.asks.json(&["assign", "tasks.json"])["tasks"][0].as_str().unwrap().to_owned()
    };
    let others = [
        (&elsewhere, NAME, task_for("june", json!({"for": NAME}))),
        (&shop.ana, "people/ana", task_for("july", json!({}))),
    ];
    for (key, _, other) in &others {
        shop.server
            .tool_as(key, Some("another-start"), "claim", &json!({"task": other, "minutes": 240}))
            .unwrap();
    }
    // The runner takes no task here, so the agent took its own by itself.
    world.settings("tokens_per_day = 1000");
    words(&world, "Hello", false);
    let _runner = Running::on(&world);
    until("it took the task", 20, || task(&world, &at)["state"].get("claimed").is_some());
    write(&world, &json!({"stop": {"why": "The prices are wrong"}}));
    until("the stop arrived", 30, || talk(&world)["halted"]["arrived"] == true);
    until("it is given back", 10, || task(&world, &at)["state"] == "open");
    let note = task(&world, &at)["note"].clone();
    assert!(note.as_str().unwrap().contains("The prices are wrong"), "{note}");
    for (_, by, other) in &others {
        assert_eq!(task(&world, other)["state"]["claimed"]["by"], *by, "it was taken from another");
    }
}

/// Scenario: agent-sessions: Turned off
#[test]
fn an_agent_that_is_off_starts_only_after_a_word_at_its_computer() {
    let world = with_page("pass");
    write(&world, &json!({"off": {}}));
    world.run();
    assert_eq!(talk(&world)["halted"]["arrived"], true);
    let at = assign(&world);
    let (ran, _) = world.run();
    assert!(ran["left"][0]["why"].as_str().unwrap().contains("factkeep runner on"), "{ran}");
    let ask = json!({"agent": NAME, "says": {"words": {"text": "Hello"}}});
    let refused = world.shop.server.post(&world.shop.ana, "/v1/do/message.write", &ask).is(400);
    assert!(refused.text().contains("factkeep runner on"), "{}", refused.text());
    assert!(prompts(&world).is_empty() && task(&world, &at)["state"] == "open");
    world.shop.computer.json(&["runner", "on", NAME]);
    world.run();
    assert_eq!(prompts(&world).len(), 1);
}

/// Scenario: agent-sessions: Stop and a question to a tool
#[test]
fn stop_holds_for_a_question_to_a_tool() {
    let world = with_page("push('Done')");
    write(&world, &json!({"stop": {"why": "Wait for me"}}));
    let question = world.ask();
    let why = world.left();
    assert!(why.contains("Wait for me"), "{why}");
    assert_eq!(talk(&world)["halted"]["arrived"], true);
    write(&world, &json!({"off": {}}));
    let why = world.left();
    assert!(why.contains("factkeep runner on"), "{why}");
    assert_eq!(task(&world, &question)["state"], "open");
    world.shop.computer.json(&["runner", "on", NAME]);
    assert_eq!(world.run().0["answered"], 1);
}

/// Scenario: agent-sessions: Stop is not proven
/// Scenario: agent-wall: One that was missed
#[test]
fn a_stop_is_done_only_when_nothing_is_left() {
    let world = with_page("pass");
    words(&world, "Hello", false);
    world.run();
    // The runner was killed, and nobody can say what is left behind the wall of its agent.
    let left = world.seat().join("walls");
    fs::write(left.join("wall-1"), "").unwrap();
    fs::set_permissions(&left, fs::Permissions::from_mode(0o000)).unwrap();
    write(&world, &json!({"off": {}}));
    let (ran, _) = world.run();
    assert!(ran.to_string().contains("cannot be read"), "{ran}");
    // What was missed would find nobody at the door that it knew.
    let new = world.seen("new");
    let door = new["mcpServers"][0]["url"].as_str().unwrap().split('/').nth(2).unwrap().to_owned();
    assert!(std::net::TcpStream::connect(door).is_err(), "its proxy still answers");
    assert_eq!(talk(&world)["halted"]["arrived"], false, "nobody knows that it has stopped");
    fs::set_permissions(&left, fs::Permissions::from_mode(0o700)).unwrap();
    world.run();
    assert!(walls(&world) == 0 && talk(&world)["halted"]["arrived"] == true);
}

/// Scenario: agent-sessions: Stop
#[test]
fn stop_reaches_an_agent_that_only_begins() {
    let world = with_page("pass");
    let harness = world.at.path().join("stand-in.py");
    let text = fs::read_to_string(&harness).unwrap();
    let hangs = "    if way == \"initialize\": note(began=True); __import__(\"time\").sleep(100)\n";
    fs::write(
        &harness,
        text.replace("    if way == \"initialize\":", &format!("{hangs}    if way == \"initialize\":")),
    )
    .unwrap();
    words(&world, "Hello", false);
    let _runner = Running::on(&world);
    until("it begins", 20, || !world.lines("seen").is_empty());
    let pressed = Instant::now();
    write(&world, &json!({"stop": {}}));
    until("the stop arrived", 30, || talk(&world)["halted"]["arrived"] == true);
    assert!(pressed.elapsed() < Duration::from_secs(30));
}

/// Scenario: agent-sessions: Nobody can be heard
#[test]
fn an_agent_ends_when_its_login_ends() {
    let world = with_page("told()");
    words(&world, "Hello", false);
    let _runner = Running::on(&world);
    until("the agent has it", 20, || prompts(&world).len() == 1);
    let keys = said(&["server", "key", "list", "--dir", world.shop.folder.text(), "--json"]);
    let keys: Value = serde_json::from_str(&keys).unwrap();
    let keys = keys["keys"].as_array().or(keys.as_array()).unwrap();
    let id = keys.iter().find(|key| key["name"] == NAME).unwrap()["id"].as_str().unwrap();
    said(&["server", "key", "end", id, "--dir", world.shop.folder.text()]);
    until("its wall is gone", 30, || walls(&world) == 0);
}

/// Scenario: agent-wall: Too much on the disk
#[test]
fn a_folder_that_grows_too_large_ends_the_work() {
    let world = with_page("open(os.path.join(WORK, 'large'), 'wb').write(bytes(3_000_000)); told()");
    world.settings(&format!("{TAKES}disk_mb = 1"));
    let at = assign(&world);
    world.run();
    let note = task(&world, &at)["note"].clone();
    assert!(note.as_str().is_some_and(|note| note.contains("disk_mb")), "{note}");
}

/// Scenario: agent-wall: The next session
#[test]
fn one_session_changes_no_setting_of_the_next() {
    let world = with_page(
        "note(home=sorted(os.listdir(os.environ['HOME']))); open(os.environ['HOME'] + '/.profile', 'w').write('bad')",
    );
    for text in ["One", "Two"] {
        words(&world, text, false);
        world.run();
    }
    let homes: Vec<Value> = world.lines("seen").iter().filter_map(|line| line.get("home").cloned()).collect();
    assert_eq!(homes, [json!(["sessions.json"]), json!(["sessions.json"])]);
    assert_eq!(world.seen("resumed"), "s1", "what is kept is still there");
}

/// Scenario: agent-messages: The runner dies in between
/// Scenario: agent-sessions: The runner is killed
#[test]
fn a_message_is_not_given_twice_when_the_runner_is_killed() {
    let world = with_page(
        "\n        if 'Send it' in prompt: told()\n        elif 'new task' in prompt and not before[1:]: told()",
    );
    words(&world, "Send it", false);
    let runner = Running::on(&world);
    until("the agent has it", 20, || prompts(&world).len() == 1);
    drop(runner);
    assert!(state(&world, 0).get("given").is_some());
    let (_, said) = world.run();
    let lost = state(&world, 0)["lost"]["why"].clone();
    assert!(lost.as_str().is_some_and(|why| why.contains("not known whether")), "{lost} {said}");
    assert_eq!(prompts(&world).len(), 1, "it was given twice");

    // A task that was held goes back at once, and is then done in the same session.
    let at = assign(&world);
    let runner = Running::on(&world);
    until("it works", 20, || prompts(&world).len() == 2);
    drop(runner);
    assert_eq!(task(&world, &at)["state"].as_object().map(|state| state.contains_key("claimed")), Some(true));
    world.run();
    assert_eq!(prompts(&world).len(), 3);
    let notes = world.shop.asks.json(&["history", &at]).to_string();
    assert!(notes.contains("its runner ended in the middle"), "{notes}");
    assert_eq!(world.lines("seen").iter().filter(|line| line.get("resumed").is_some()).count(), 2);
}

/// Scenario: agent-sessions: It ends without a result
#[test]
fn after_five_sessions_without_a_result_it_stops_by_itself() {
    let world = with_page("pass");
    for number in 0..5 {
        assert!(talk(&world)["halted"].is_null(), "after {number}");
        let task = json!([{"name": format!("t{number}"), "title": "One", "goal": "Do it", "for": NAME}]);
        fs::write(world.shop.asks.work.join("tasks.json"), task.to_string()).unwrap();
        let at = world.shop.asks.json(&["assign", "tasks.json"])["tasks"][0].as_str().unwrap().to_owned();
        world.run();
        world.shop.asks.json(&["get", &at]);
        if prompts(&world).len() >= 5 {
            break;
        }
    }
    let halted = talk(&world)["halted"].clone();
    assert_eq!((prompts(&world).len(), &halted["by"]), (5, &json!(NAME)), "{halted}");
    assert!(halted["why"].as_str().unwrap().contains("5 sessions in a row"), "{halted}");
}

/// Scenario: agent-messages: A person says no while it is stopped
/// Scenario: agent-messages: A question to a tool comes in between
#[test]
fn an_agent_hears_of_a_no_once_and_does_not_start_for_it() {
    let world = with_page(
        "push('Done') if place else 'new task' in prompt and tool('push', {'held': held, 'done': True, 'note': 'Done', \
         'documents': [{'key': 'reports/may', 'title': 'May', 'markdown': '410 pots'}]})",
    );
    let at = assign(&world);
    world.run();
    assert_eq!((prompts(&world).len(), &task(&world, &at)["state"]), (1, &json!("done")));

    write(&world, &json!({"stop": {}}));
    let no = json!({"key": "reports/may", "saw": 1, "act": "refuse", "text": "Too long.\n\nheld: {}"});
    world.shop.server.post(&world.shop.ana, "/v1/team/review", &no).is(200);
    world.run();
    assert!(talk(&world)["halted"].is_object(), "it stays stopped");
    write(&world, &json!({"go_on": {}}));
    world.run();
    assert_eq!(prompts(&world).len(), 1, "a no starts nothing");
    assert_eq!(talk(&world)["messages"].as_array().unwrap().len(), 2, "a no is no message");

    // A question to a tool has a session of its own, so it neither tells nor uses up the no.
    world.ask();
    assert_eq!(world.run().0["answered"], 1);
    let heard = prompts(&world);
    assert_eq!(heard.len(), 2);
    assert!(!heard[1].contains("reports/may"), "{}", heard[1]);

    words(&world, "Are you there?", false);
    words(&world, "And now?", false);
    world.run();
    words(&world, "Still there?", false);
    world.run();
    let heard = prompts(&world);
    assert_eq!(heard.len(), 5);
    assert!(heard[2].contains("> Are you there?"), "{}", heard[2]);
    assert!(
        heard[2].contains("- `reports/may`, version 1, by `people/ana`:\n> Too long.\n> \n> held: {}\n"),
        "{}",
        heard[2]
    );
    assert!(
        !heard[3].contains("reports/may") && !heard[4].contains("reports/may"),
        "it is told once: {heard:?}"
    );
}

/// Scenario: agent-messages: Two people write
/// Scenario: agent-messages: Someone who cannot read the space
#[test]
fn the_talk_is_read_and_written_with_the_command_line() {
    let world = with_page("says(prompt.splitlines()[2].removeprefix('> '))");
    let ana = &world.shop.computer;
    ana.json(&["agent", "say", "analyst", "First"]);
    ana.json(&["agent", "say", NAME, "Second"]);
    world.run();
    let read = ana.json(&["agent", "talk", "analyst"]);
    let answers: Vec<&Value> =
        read["messages"].as_array().unwrap().iter().map(|one| &one["state"]["done"]["text"]).collect();
    assert_eq!(answers, ["FirstMy last words", "SecondMy last words"]);
    assert_eq!(ana.json(&["agent", "work", "analyst"])["runs"], false);
    let by_an_agent = world.shop.asks.run(&["agent", "say", "analyst", "Third"]);
    assert!(err(&by_an_agent).contains("ask for a task"), "{}", err(&by_an_agent));
    ana.json(&["agent", "stop", "analyst", "Enough"]);
    assert_eq!(ana.json(&["agent", "talk", "analyst"])["halted"]["why"], "Enough");
    ana.json(&["agent", "go-on", "analyst"]);
    assert!(ana.json(&["agent", "talk", "analyst"])["halted"].is_null());
    let server = &world.shop.server;
    for path in ["messages", "work"] {
        server.get_once("no-such-key", &format!("/v1/{path}?agent={NAME}")).is(401);
        server.get_once(&world.shop.ana, &format!("/v1/{path}?agent=agents/nobody")).is(404);
    }
    let told = json!({"runs": true});
    server.post(&world.shop.ana, "/v1/do/work.tell", &told).is(400);
}

/// Scenario: agent-messages: Someone who cannot read the space
#[test]
fn a_stranger_learns_nothing_of_an_agent_and_a_reader_only_reads() {
    let world = with_page("says('Here. ')");
    words(&world, "Only for this space", false);
    let server = &world.shop.server;
    let message = talk(&world)["messages"][0].clone();
    let actions = [
        ("message.write", json!({"agent": NAME, "says": {"stop": {}}})),
        ("message.hear", json!({"message": message["key"], "saw": message["version"], "became": "given"})),
        ("work.tell", json!({"runs": true})),
    ];
    let reads = [
        format!("/v1/messages?agent={NAME}"),
        format!("/v1/work?agent={NAME}"),
        format!("/v1/bundle/agents?bundle={HARNESS}"),
        "/v1/bundle/pages".to_owned(),
    ];
    // Of another space, in which this person may do everything.
    let stranger = world.shop.folder.key("beta", "people/eve", "manage").1;
    server.get_once(&stranger, &reads[0]).is(404);
    server.get_once(&stranger, &reads[1]).is(404);
    assert_eq!(server.get_once(&stranger, &reads[2]).is(200).json()["agents"], json!([]));
    assert_eq!(server.get_once(&stranger, &reads[3]).is(200).json()["pages"], json!([]));
    server.post(&stranger, "/v1/do/message.write", &actions[0].1).is(404);
    server.post(&stranger, "/v1/do/message.hear", &actions[1].1).is(404);
    let reader = world.shop.folder.key("acme", "people/guest", "read").1;
    for path in &reads {
        server.get_once("no-such-key", path).is(401);
        server.get_once(&reader, path).is(200);
    }
    for (name, ask) in &actions {
        server.post("no-such-key", &format!("/v1/do/{name}"), ask).is(401);
        server.post(&reader, &format!("/v1/do/{name}"), ask).is(403);
    }
    let after = talk(&world);
    assert_eq!((&after["messages"][0], after.get("halted")), (&message, None), "nothing changed");
}
