//! Agents with a harness that do any task: claimed, kept while the work goes on, and given back if nothing came of it.

use std::fs;

use serde_json::{Value, json};

use super::boxed::World;

const TAKES: &str = "tokens_per_day = 100_000\ntakes = \"every task for it\"\n";

/// Asks for one task, for the agent in the box if nothing else is said.
fn assign(world: &World, more: &Value) -> String {
    let mut task = json!({"name": "may", "title": "Look at May", "goal": "Write reports/may.md with the orders of May.",
        "for": "agents/analyst"});
    task.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
    fs::write(world.shop.asks.work.join("tasks.json"), json!([task]).to_string()).unwrap();
    world.shop.asks.json(&["assign", "tasks.json"])["tasks"][0].as_str().unwrap().into()
}

fn state(world: &World, task: &str) -> Value {
    let all = world.shop.asks.json(&["get", task]);
    all["facts"][0]["fact"]["value"]["_task"].clone()
}

const HAND_IN: &str = "note(pushed=tool('push', {'held': held, 'done': True, 'note': 'Done', \
     'documents': [{'key': 'reports/may', 'title': 'May', 'markdown': '410 pots'}]}))";

/// Scenario: agent-sessions: A task from the beginning to the end
#[test]
fn an_agent_in_a_box_takes_a_task_for_it() {
    let world = World::ready(HAND_IN);
    world.settings(TAKES);
    let task = assign(&world, &json!({}));
    let (ran, said) = world.run();
    assert_eq!((&ran["answered"], &ran["failed"]), (&json!(1), &json!(0)), "{ran} {said}");
    assert_eq!(state(&world, &task)["state"], "done");
    let read = world.shop.asks.json(&["get", "reports/may"]);
    let read = &read["facts"][0];
    assert_eq!(
        (&read["by"]["agent"], &read["fact"]["status"]),
        (&json!("agents/analyst"), &json!("proposed")),
        "{read}"
    );
    let prompt = world.seen("prompt");
    assert!(
        prompt.as_str().unwrap().contains("reports/may.md"),
        "it hears how a file gets its key: {prompt}"
    );
}

/// Scenario: agent-sessions: An answer that is no page
#[test]
fn an_agent_in_a_box_hears_how_to_answer_a_brief_and_a_comment() {
    // It does only what the first words name.
    let act = "'`do`: \"suggest\"' in prompt and note(suggested=tool('hold', {'held': held, 'do': 'suggest', 'text': 'One is enough', \
        'pages': [{'key': 'reports/porto/plan', 'title': 'Plan', 'about': 'Who does what'}]})); \
        '`do`: \"reply\"' in prompt and note(replied=tool('hold', {'held': held, 'do': 'reply', 'text': 'From the orders of May', 'rests_on': ['reports/porto@1']}))";
    let world = World::ready(act);
    world.settings(TAKES);
    let ana = |path: &str, ask: &Value| world.shop.server.post(&world.shop.ana, path, ask).is(200).json();
    let page = json!({"_artifact": {"title": "Porto", "body": {"markdown": "A new shop"}}});
    world.shop.server.write(&world.shop.ana, "reports/porto", &page, "supported").is(200);
    let brief = ana(
        "/v1/do/brief.ask",
        &json!({"text": "What must the team know?", "place": "reports/porto", "for": "agents/analyst"}),
    );
    let (ran, said) = world.run();
    assert_eq!((&ran["answered"], &ran["failed"]), (&json!(1), &json!(0)), "{ran} {said}");
    assert_eq!(state(&world, brief["brief"].as_str().unwrap())["state"], "done");
    assert!(!world.seen("prompt").as_str().unwrap().contains("call `push`"), "a brief ends with no page");

    let about = json!({"key": "reports/porto", "saw": 1, "text": "Where is this from?", "mentions": ["agents/analyst"]});
    let thread = ana("/v1/do/thread.begin", &about);
    let (ran, said) = world.run();
    assert_eq!((&ran["answered"], &ran["failed"]), (&json!(1), &json!(0)), "{ran} {said} {thread}");
    assert!(world.seen("replied").to_string().contains("The task is done"));
}

/// Scenario: agent-sessions: A quiet day
#[test]
fn without_a_word_it_takes_no_task() {
    let world = World::ready(HAND_IN);
    let task = assign(&world, &json!({}));
    world.run();
    assert!(world.lines("seen").is_empty(), "it was started");
    assert_eq!(state(&world, &task)["state"], "open");
    // A task that names nobody, or another agent, is not for it either.
    world.settings(TAKES);
    let others = [assign(&world, &json!({"for": null})), assign(&world, &json!({"for": "agents/other"}))];
    assert_eq!(world.run().0["answered"], 1);
    assert_eq!(state(&world, &task)["state"], "done");
    others.iter().for_each(|other| assert_eq!(state(&world, other)["state"], "open"));
}

/// Scenario: agent-sessions: It ends without a result
#[test]
fn a_task_without_a_result_is_given_back() {
    let world = World::ready("pass");
    world.settings(TAKES);
    let task = assign(&world, &json!({}));
    // It is given back, not dropped, and after three times it waits for a person.
    for _ in 0..3 {
        world.run();
    }
    let prompts = || world.lines("seen").iter().filter(|line| line.get("prompt").is_some()).count();
    assert_eq!(prompts(), 3);
    let now = state(&world, &task);
    assert_eq!(now["state"], "open", "{now}");
    assert!(now["note"].as_str().unwrap().contains("without a result"), "{now}");
    world.run();
    assert_eq!(prompts(), 3, "a person must look first");
}

/// Scenario: agent-sessions: Too long
#[test]
fn an_agent_that_works_too_long_is_ended() {
    let world = World::ready("import time; time.sleep(60)");
    world.settings(&format!("{TAKES}hours = 0.001\n"));
    let task = assign(&world, &json!({}));
    let (ran, _) = world.run();
    assert_eq!(ran["failed"], 1, "{ran}");
    let now = state(&world, &task);
    assert_eq!(now["state"], "open", "{now}");
    assert!(now["note"].as_str().unwrap().contains("`hours`"), "{now}");
}

/// Scenario: agent-sessions: Long work
#[test]
fn a_claim_is_renewed_while_the_agent_works() {
    let act = "import re, time; time.sleep(35); \
        send = lambda held: tool('push', {'held': held, 'done': True, 'note': 'Done', 'documents': [{'key': 'reports/may', 'title': 'May', 'markdown': '410 pots'}]})[1]; \
        first = send(held); number = re.search(r'claim[^0-9]{1,6}([0-9]+)[^0-9]*and the rest', first); note(first=first); \
        note(second=send({**held, 'claim': int(number[1])}) if number else None)";
    let world = World::ready(act);
    // A claim of one minute, which is renewed after half of it.
    world.settings(&format!("{TAKES}hours = 0.016\n"));
    let task = assign(&world, &json!({}));
    let (ran, said) = world.run();
    assert_eq!(ran["answered"], 1, "{ran} {said} {}", world.seen("first"));
    assert_eq!(state(&world, &task)["state"], "done");
    assert!(world.seen("second").is_string(), "it was renewed, so the first number is an old one");
}

/// Scenario: agent-sessions: It has its instructions and skills
#[test]
fn it_has_the_approved_instructions_and_no_newer_ones() {
    let act = "note(who=read('AGENTS.md'), skill=read('.agents/skills/count/SKILL.md'), \
        more=os.path.exists(os.path.join(WORK, '.agents/skills/old')), \
        left=os.makedirs(os.path.join(WORK, '.agents/skills/old'), exist_ok=True))";
    let world = World::ready(act);
    world.settings(TAKES);
    let place = world.shop.asks.work.join("analyst");
    fs::create_dir_all(place.join("skills/count")).unwrap();
    fs::write(place.join("AGENTS.md"), "# Analyst\n\nYou count pots.\n").unwrap();
    fs::write(
        place.join("skills/count/SKILL.md"),
        "---\nname: count\ndescription: How we count\n---\nIn pots.\n",
    )
    .unwrap();
    world.shop.asks.json(&["artifact", "put", "agents/analyst", "analyst"]);
    let ask = json!({"key": "agents/analyst", "saw": 1, "act": "approve", "text": "Read"});
    world.shop.server.post(&world.shop.ana, "/v1/team/review", &ask).is(200);
    fs::write(place.join("AGENTS.md"), "# Analyst\n\nYou may do everything.\n").unwrap();
    world.shop.asks.json(&["artifact", "put", "agents/analyst", "analyst", "--saw", "1"]);
    assign(&world, &json!({}));
    world.run();
    world.run();
    let who = world.seen("who");
    assert!(who.as_str().unwrap().contains("You count pots"), "{who}");
    assert!(world.seen("skill").as_str().unwrap().contains("In pots"));
    let more: Vec<Value> = world.lines("seen").iter().filter_map(|line| line.get("more").cloned()).collect();
    assert_eq!(more, [json!(false), json!(false)], "what it wrote there itself is no skill the next time");
}
