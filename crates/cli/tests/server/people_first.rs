//! A person at the page, while agents keep the server as busy as they can.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::client::{Folder, Server};
use crate::keys::origin;
use crate::people::sign_in;

/// How many requests each agent sends at once. As many of each may work.
const EACH: usize = 16;
/// The most that agents may have at work in a space.
pub const PROGRAMS: usize = 24;
/// The working places of one person, with all of their own agents and computers.
const ONE_PERSON: usize = 16;

/// Two versions with nothing in common. The server compares them for a whole second, however fast it is, and then stops.
pub fn slow_page(server: &Server, key: &str) -> &'static str {
    for (saw, word) in [(None, "old"), (Some(1), "new")] {
        let text: String = (0..6_000).map(|number| format!("{word}{number}\n\n")).collect();
        let page = json!({"_artifact": {"title": "Steps", "body": {"markdown": text}}});
        let fact = json!({"value": page, "kind": "observed", "status": "supported"});
        let commit = json!({
            "writes": [{"key": "sources/steps", "fact": fact}],
            "expected": [{"key": "sources/steps", "version": saw}],
        });
        server.post(key, "/v1/store/commit", &commit).is(200);
    }
    "/api/artifact?key=sources/steps&version=2&since=1"
}

/// Lets these agents ask for the slow page at once, and gives how many of them had an answer when the person was done.
/// `holding` is how many answers the agents must have before the person begins. One answer means that they hold every
/// place and the others stand in the line; a full group of one person's places means that the next group holds them.
fn meanwhile(server: &Server, agents: &[String], page: &str, holding: usize, person: impl FnOnce()) -> usize {
    let (started, ended) = (AtomicUsize::new(0), AtomicUsize::new(0));
    thread::scope(|scope| {
        for agent in agents {
            for _ in 0..EACH {
                scope.spawn(|| {
                    started.fetch_add(1, Ordering::Relaxed);
                    server.with(agent, "GET", page, b"").is(200);
                    ended.fetch_add(1, Ordering::Relaxed);
                });
            }
        }
        // The first answer comes after a second. By then all places are taken, and the others stand in the line.
        let since = Instant::now();
        while started.load(Ordering::Relaxed) < agents.len() * EACH || ended.load(Ordering::Relaxed) < holding
        {
            assert!(since.elapsed() < Duration::from_secs(60), "no agent got an answer");
            thread::sleep(Duration::from_millis(1));
        }
        let before = ended.load(Ordering::Relaxed);
        person();
        ended.load(Ordering::Relaxed) - before
    })
}

/// Opens the page and saves it, as the editor does.
fn open_and_save(server: &Server, cookie: &str) {
    let page = server.ask("GET", "/api/page?key=teas/green", &[("Cookie", cookie)], b"").is(200).json();
    let words = json!({"type": "paragraph", "content": [{"type": "text", "text": "New words"}]});
    let left = json!([{"node": words}]);
    let body = json!({"key": "teas/green", "saw": page["version"], "left": left});
    let headers = [("Cookie", cookie), origin(&server.address)[0], ("Content-Type", "application/json")];
    server.ask("POST", "/api/page/save", &headers, body.to_string().as_bytes()).is(200);
}

fn page() -> Value {
    json!({"_artifact": {"title": "Green tea", "body": {"markdown": "# Green\n\nMild\n"}}})
}

/// Scenario: server: Agents take every place they can get
/// The first group of 24 agents ended before the person began, the next group of 24 holds every place that agents may
/// have, and the last 16 stand in the line. Were the person behind them, all 40 requests still in the line would end
/// before the page and the save do (32 in the run without places for people, when the person began after the first
/// answer). On a busy four-core runner the person's calls can be delayed by the comparisons that already run, and the
/// next group of 24 can end meanwhile: allow part of the last 16 too, but not all of them.
#[test]
fn a_person_does_not_stand_in_the_line_of_agents() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "approve").1;
    let agents = ["a", "b", "c", "d"].map(|name| folder.key("acme", &format!("agents/{name}"), "work").1);
    let server = folder.serve();
    server.write(&ana, "teas/green", &page(), "proposed").is(200);
    let slow = slow_page(&server, &ana);
    let cookie = sign_in(&server, &ana);
    let ended = meanwhile(&server, &agents, slow, PROGRAMS, || open_and_save(&server, &cookie));
    // 24 hold the places now and 16 stand in the line. Allow part of that 16 too, but not all 40.
    assert!(ended < 32, "{ended} requests of agents were answered first");
}

/// Scenario: server: The agents of one person are busy
/// The places of one person are held by a group of their own agents, and the next group holds them while the first one
/// is answered. Were the person behind them, all 32 requests still in the line would end before the page and the save
/// do (33 in the run without places kept for a person). On a busy four-core runner the person's calls can be delayed
/// by the comparisons that already run, and part of the next group of 16 can end meanwhile: some, not all of them.
#[test]
fn a_person_does_not_wait_for_their_own_agents() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    server.write(&ana, "teas/green", &page(), "proposed").is(200);
    let slow = slow_page(&server, &ana);
    let agents = ["a", "b", "c"].map(|name| {
        let made = server.post(&ana, "/v1/login/agent", &json!({"as": format!("agents/{name}")})).is(200);
        made.json()["secret"].as_str().unwrap().to_owned()
    });
    let cookie = sign_in(&server, &ana);
    let ended = meanwhile(&server, &agents, slow, ONE_PERSON, || open_and_save(&server, &cookie));
    assert!(ended < PROGRAMS, "{ended} requests of their own agents were answered first");
}
