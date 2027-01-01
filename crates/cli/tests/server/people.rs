use serde_json::json;

use crate::client::{Answer, Folder, Server, commit, said};
use crate::keys::origin;

/// Signs in and gives the cookie as a browser sends it back.
pub fn sign_in(server: &Server, key: &str) -> String {
    let answer =
        server.ask("POST", "/sign-in", &origin(&server.address), format!("key={key}").as_bytes()).is(303);
    assert_eq!(answer.header("location"), Some("/home"));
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
/// Scenario: first-day: A sign-in link signs the browser in
#[test]
fn a_person_signs_in_and_out() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    let page = server.ask("GET", "/", &[HTML], b"").is(200);
    assert!(page.text().contains("name=\"key\"") && !page.text().contains("acme"));
    assert!(page.header("content-security-policy").unwrap().contains("default-src 'none'"));
    // The page for a browser that is not signed in has no field to fill: it asks for the link the owner sent.
    assert!(page.text().contains("not signed in") && page.text().contains("Open the sign-in link"));
    assert!(!page.text().contains("type=\"password\"") && !page.text().contains("Your key"));
    assert!(page.text().contains("<script src=\"/begin.js\">") && !page.text().contains("aria-describedby"));
    server.ask("GET", "/some/page", &[HTML], b"").is(303);
    let wrong = server.ask("POST", "/sign-in", &origin(&server.address), b"key=fk_0").is(401);
    assert!(wrong.text().contains("not good") && wrong.header("set-cookie").is_none());
    // The reason stands below the field, and the field names it for whoever hears the page.
    let (above, below) = wrong
        .text()
        .split_once("aria-describedby=\"why\"")
        .map(|(a, b)| (a.to_owned(), b.to_owned()))
        .unwrap();
    assert!(!above.contains("role=\"alert\"") && below.contains("<p id=\"why\" role=\"alert\">"), "{below}");
    assert!(!wrong.text().contains("fk_0"));

    let cookie = format!("other=1; {}", sign_in(&server, &key));
    let home = get(&server, &cookie, "/").is(200);
    assert!(home.text().contains("/built/"), "{}", home.text());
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

/// The place in the form for signing in, as a browser reads it.
fn wanted(page: &str) -> String {
    let (_, rest) = page.split_once("name=\"to\" value=\"").unwrap_or_else(|| panic!("no place: {page}"));
    let (value, _) = rest.split_once('"').unwrap();
    value.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&amp;", "&")
}

/// Sends the form for signing in as a browser does.
fn enter(server: &Server, to: &str, key: &str) -> Answer {
    let to: String = to.bytes().map(|byte| format!("%{byte:02X}")).collect();
    let form = format!("to={to}&key={key}");
    server.ask("POST", "/sign-in", &origin(&server.address), form.as_bytes())
}

/// Scenario: first-steps: Someone follows a link before they sign in
/// Scenario: team-day: A person signs in
#[test]
fn signing_in_leads_to_the_page_that_was_opened() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "approve").1;
    let agent = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let long = format!("/w/reports/energy?q={}", "x".repeat(5_000));
    for (path, leads) in [
        ("/", "/"),
        ("/?state=ready", "/?state=ready"),
        ("/plugins", "/plugins"),
        ("/t/a", "/t/a"),
        ("/w/reports/energy?v=2", "/w/reports/energy?v=2"),
        ("/w/reports/energy?v=3&since=1&side=1", "/w/reports/energy?v=3&since=1&side=1"),
        ("/artifacts?q=a%0D%0Ab+%22c%22%26d", "/artifacts?q=a%0D%0Ab+%22c%22%26d"),
        ("/artifacts?to=//example.com", "/artifacts?to=//example.com"),
        // The form has little room, so a query that does not fit is left out.
        (&long, "/w/reports/energy"),
    ] {
        let page = server.ask("GET", path, &[HTML], b"").is(200).text();
        assert!(page.contains("name=\"key\"") && !page.contains("acme"), "{path}: {page}");
        assert_eq!(wanted(&page), leads);
        let wrong = enter(&server, leads, "fk_0").is(401).text();
        assert_eq!(wanted(&wrong), leads, "the next try leads there too");
        let no_person = enter(&server, leads, &agent).is(403).text();
        assert_eq!(wanted(&no_person), leads);
        assert!(!wrong.contains("fk_0") && !no_person.contains(&agent));
        let answer = enter(&server, leads, &key).is(303);
        // Whoever asked for no page in particular begins at Home.
        let there = if leads == "/" { "/home" } else { leads };
        assert_eq!(answer.header("location"), Some(there));
        assert!(!answer.head.contains(&key), "{}", answer.head);
        let cookie = answer.header("set-cookie").unwrap().split(';').next().unwrap().to_owned();
        // The app asks who it is, and a stranger never gets it.
        let page = get(&server, &cookie, leads).is(200).text();
        assert!(page.contains("/built/"), "{leads}");
    }
    let board = server.with(&agent, "GET", "/", b"").is(200).text();
    assert!(board.starts_with("# The board"), "a program gets what it got: {board}");
    let log = server.log.lock().unwrap().join("\n");
    assert!(log.contains("/sign-in") && !log.contains("fk_") && !log.contains("energy"), "{log}");
}

/// What stands in an address cannot get out of the form.
#[test]
fn an_address_writes_nothing_into_the_page() {
    let folder = Folder::new();
    let server = folder.serve();
    let path = "/artifacts?q=\"><script>alert(1)</script>&amp;";
    // A browser encodes this in an address. A form can hold it as it is.
    let page = enter(&server, path, "fk_0").is(401).text();
    // The only script is ours, loaded from this server; what stood in the address is text in the form and runs nothing.
    assert_eq!(page.matches("<script").count(), 1, "{page}");
    assert!(
        page.contains("<script src=\"/begin.js\"></script>") && !page.contains("<script>alert(1)"),
        "{page}"
    );
    assert!(!page.contains("q=\"") && !page.contains("q=\"><"), "{page}");
    assert_eq!(wanted(&page), path);
}

/// Scenario: first-steps: A form names a foreign place
#[test]
fn signing_in_leads_to_no_foreign_place() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    for to in [
        "https://example.com/w/a",
        "http:/w/a",
        "example.com",
        "javascript:alert(1)",
        "//example.com",
        "//example.com/w/a",
        "///example.com",
        "/w//example.com",
        "/\\example.com",
        "\\\\example.com",
        "/w/a\\b",
        "/w/a?v=1\\",
        "/\t/example.com",
        "/w/a?v=1\r\nSet-Cookie: a=b",
        "/w/a?v=1\nx",
        "/w/a?v=\0",
        "/w/a?v=\u{7f}",
        "\n/w/a",
        "/w/a?v=1 2",
        "/w/a?v=\u{e9}",
        "/w/../sign-out",
        "/w/%2e%2e/a",
        "/some/page",
        "/sign-out",
        "/v1/me",
        "/team.js",
        "start",
        "",
    ] {
        let answer = enter(&server, to, &key).is(303);
        assert_eq!(answer.header("location"), Some("/home"), "{to:?}");
        assert!(
            answer.head.matches("et-cookie").count() + answer.head.matches("et-Cookie").count() == 1,
            "{to:?}"
        );
        // A wrong key keeps nothing of it either.
        assert!(!enter(&server, to, "fk_0").is(401).text().contains("name=\"to\""), "{to:?}");
    }
    // Neither does an address that is no page. It leads to the Board, as before.
    for path in ["/some/page", "/w//example.com", "/w/A"] {
        assert_eq!(server.ask("GET", path, &[HTML], b"").is(303).header("location"), Some("/"), "{path}");
    }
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
    // The first look in the app put the starter pages there; none of the refused calls wrote anything else.
    assert_eq!(
        server.post(&key, "/v1/store/scan", &json!({"page": {"limit": 9}})).json()["keys"],
        json!([
            "handbook/about",
            "handbook/how-we-work",
            "handbook/offer",
            "start-here",
            "sys/reviews/handbook/about/decision",
            "sys/reviews/handbook/how-we-work/decision",
            "sys/reviews/handbook/offer/decision",
            "sys/reviews/start-here/decision"
        ])
    );
}

/// Scenario: first-day: A browser that is not signed in is asked for a link
#[test]
fn a_browser_that_is_not_signed_in_is_asked_for_a_link() {
    let folder = Folder::new();
    let key = folder.key("acme", "people/ana", "approve").1;
    let server = folder.serve();
    for path in ["/", "/sign-in"] {
        let page = server.ask("GET", path, &[HTML], b"").is(200);
        let text = page.text();
        assert!(text.contains("You are not signed in on this browser"), "{path}: {text}");
        assert!(text.contains("Factkeep has no accounts yet"), "{path}: {text}");
        assert!(
            text.contains("Open the sign-in link") && text.contains("ask them for a link"),
            "{path}: {text}"
        );
        // Nothing for a person to fill in: no email, passcode, passkey, key or make-space field.
        for field in [
            "type=\"email\"",
            "type=\"password\"",
            "name=\"email\"",
            "passcode",
            "passkey",
            "name=\"name\"",
            "name=\"space\"",
        ] {
            assert!(!text.contains(field), "{path} has {field}: {text}");
        }
        let visible = text.matches("<input").count() - text.matches("type=\"hidden\"").count();
        assert_eq!(visible, 0, "{path}: {text}");
        assert!(text.contains("<script src=\"/begin.js\">"), "{path}: {text}");
        let policy = page.header("content-security-policy").unwrap();
        assert!(
            policy.contains("default-src 'none'") && policy.contains("script-src 'self'"),
            "{path}: {policy}"
        );
        // The link the owner sends carries the secret behind `#`, which no server logs; it never stands in the page.
        assert!(!text.contains(&key) && !text.contains("fk_"), "{path}: {text}");
    }
    // Someone who opens the sign-in link still gets in: the page sends the secret behind `#` on, and the browser is signed in.
    let cookie = sign_in(&server, &key);
    get(&server, &cookie, "/v1/me").is(200);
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
