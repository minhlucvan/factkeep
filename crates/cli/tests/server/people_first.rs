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
fn meanwhile(server: &Server, agents: &[String], page: &str, person: impl FnOnce()) -> usize {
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
        while started.load(Ordering::Relaxed) < agents.len() * EACH || ended.load(Ordering::Relaxed) == 0 {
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
#[test]
fn a_person_does_not_stand_in_the_line_of_agents() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "approve").1;
    let agents = ["a", "b", "c", "d"].map(|name| folder.key("acme", &format!("agents/{name}"), "work").1);
    let server = folder.serve();
    server.write(&ana, "teas/green", &page(), "proposed").is(200);
    let slow = slow_page(&server, &ana);
    let cookie = sign_in(&server, &ana);
    let ended = meanwhile(&server, &agents, slow, || open_and_save(&server, &cookie));
    assert!(ended < PROGRAMS, "{ended} requests of agents were answered first");
}

/// Scenario: server: The agents of one person are busy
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
    let ended = meanwhile(&server, &agents, slow, || open_and_save(&server, &cookie));
    assert!(ended < 16, "{ended} requests of their own agents were answered first");
}
