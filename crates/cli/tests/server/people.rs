use serde_json::json;

use crate::client::{Answer, Folder, Server, commit, said};
use crate::keys::origin;

/// Signs in and gives the cookie as a browser sends it back.
pub fn sign_in(server: &Server, key: &str) -> String {
    let answer =
        server.ask("POST", "/sign-in", &origin(&server.address), format!("key={key}").as_bytes()).is(303);
    assert_eq!(answer.header("location"), Some("/"));
    let cookie = answer.header("set-cookie").unwrap();
    for part in ["HttpOnly", "SameSite=Strict", "Path=/"] {
        assert!(cookie.contains(part), "{cookie}");
    }
    cookie.split(';').next().unwrap().to_owned()
}

/// What a browser asks for when it opens a page. Without it, the server gives the text for programs.
pub const HTML: (&str, &str) = ("Accept", "text/html,application/xhtml+xml,*/*;q=0.8");

pub fn get(server: &Server, cookie: &str, path: &str) -> Answer {
    server.ask("GET", path, &[("Cookie", cookie), HTML], b"")
}

/// Scenario: server: A person signs in
#[test]
fn a_person_signs_in_and_out() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let page = server.ask("GET", "/", &[HTML], b"").is(200);
    assert!(page.text().contains("name=\"key\"") && !page.text().contains("acme"));
    assert!(page.header("content-security-policy").unwrap().contains("default-src 'none'"));
    server.ask("GET", "/some/page", &[HTML], b"").is(303);
    let wrong = server.ask("POST", "/sign-in", &origin(&server.address), b"key=fk_0").is(401);
    assert!(wrong.text().contains("not good") && wrong.header("set-cookie").is_none());

    let cookie = format!("other=1; {}", sign_in(&server, &key));
    let home = get(&server, &cookie, "/").is(200);
    assert!(home.text().contains("people/ana") && home.text().contains("acme"));
    let policy = home.header("content-security-policy").unwrap();
    assert!(policy.contains("frame-ancestors 'none'") && !policy.contains("unsafe"), "{policy}");
    assert_eq!(get(&server, &cookie, "/v1/me").is(200).json()["name"], "people/ana");
    let ours = [("Cookie", cookie.as_str()), origin(&server.address)[0]];
    let fact = commit("team/spend", &json!(1), "supported").to_string();
    server.ask("POST", "/v1/store/commit", &ours, fact.as_bytes()).is(200);

    let out = server.ask("POST", "/sign-out", &ours, b"").is(303);
    assert!(out.header("set-cookie").unwrap().contains("Max-Age=0"));
    get(&server, &cookie, "/v1/me").refused(401, "no_key");
}

/// Scenario: server: Another page uses the cookie
#[test]
fn another_page_can_do_nothing_with_the_cookie() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "manage").1;
    let server = folder.serve();
    let cookie = sign_in(&server, &key);
    let fact = commit("team/spend", &json!(1), "supported").to_string();
    let other_port = "http://127.0.0.1:1".to_owned();
    let secure = format!("https://{}", server.address);
    let longer = format!("http://{}.example.com", server.address);
    let origins = [
        None,
        Some("null"),
        Some("http://example.com"),
        Some(&other_port),
        Some(&secure),
        Some(&longer),
        Some(""),
    ];
    let (bytes, sha) = crate::client::HELLO;
    for origin in origins {
        let headers: Vec<_> = [("Cookie", cookie.as_str())]
            .into_iter()
            .chain(origin.map(|origin| ("Origin", origin)))
            .collect();
        server.ask("POST", "/v1/store/commit", &headers, fact.as_bytes()).refused(403, "forbidden");
        server.ask("PUT", &format!("/v1/files/{sha}"), &headers, bytes).refused(403, "forbidden");
        server.ask("POST", "/anything", &headers, b"").refused(403, "forbidden");
        server.ask("POST", "/sign-out", &headers, b"").refused(403, "forbidden");
        let form = format!("key={key}");
        server.ask("POST", "/sign-in", &headers, form.as_bytes()).refused(403, "forbidden");
    }
    // The door of the agents does not know cookies at all.
    let ours = [("Cookie", cookie.as_str()), origin(&server.address)[0]];
    server.ask("POST", "/mcp", &ours, b"{}").refused(401, "no_key");
    let found = get(&server, &cookie, "/v1/me").is(200);
    assert!(found.header("access-control-allow-origin").is_none());
    assert_eq!(server.post(&key, "/v1/store/scan", &json!({"page": {"limit": 9}})).json()["keys"], json!([]));
}

/// Scenario: server: The key of a signed-in person is ended
#[test]
fn an_ended_key_ends_the_visit() {
    let folder = Folder::new();
    let (id, key) = folder.key("acme", "people/ana", "manage");
    let server = folder.serve();
    let cookie = sign_in(&server, &key);
    get(&server, &cookie, "/v1/me").is(200);
    said(&["server", "key", "end", &id, "--dir", folder.text()]);
    get(&server, &cookie, "/v1/me").refused(401, "no_key");
    assert!(get(&server, &cookie, "/").is(200).text().contains("name=\"key\""));
}

/// A browser sends the cookies of a computer to every port of it, so each server needs a name of its own.
///
/// Scenario: server: Two servers run on one computer
#[test]
fn two_servers_on_one_computer_do_not_mix() {
    let folders = [Folder::new(), Folder::new()];
    let keys = [&folders[0], &folders[1]].map(|folder| folder.key("acme", "people/ana", "approve").1);
    let servers = [folders[0].serve(), folders[1].serve()];
    let cookies = [0, 1].map(|one| sign_in(&servers[one], &keys[one]));
    let names = cookies.each_ref().map(|cookie| cookie.split('=').next().unwrap());
    assert_ne!(names[0], names[1], "the browser would keep only one of them");
    let both = cookies.join("; ");
    for server in &servers {
        get(server, &both, "/v1/me").is(200);
    }
    get(&servers[1], &cookies[0], "/v1/me").refused(401, "no_key");
}

#[test]
fn behind_tls_the_cookie_is_only_for_tls() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "manage").1;
    let server = Server::start(&folder.path, &["--behind-tls-proxy"]);
    let form = format!("key={key}");
    server.ask("POST", "/sign-in", &origin(&server.address), form.as_bytes()).refused(403, "forbidden");
    let secure = format!("https://{}", server.address);
    let answer = server.ask("POST", "/sign-in", &[("Origin", &secure)], form.as_bytes()).is(303);
    let cookie = answer.header("set-cookie").unwrap();
    assert!(cookie.starts_with("__Host-factkeep=") && cookie.contains("; Secure"), "{cookie}");
}
