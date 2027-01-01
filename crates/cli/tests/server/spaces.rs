//! How the first space is made in a browser, and one browser that is signed in to several.

use std::thread;

use serde_json::json;

use crate::client::{Answer, Folder, Server, WAIT, commit, contains, everything, factkeep, run, said};
use crate::keys::origin;
use crate::people::{HTML, get};

/// A server that was just made, and its link without the address in front.
struct New {
    temp: tempfile::TempDir,
    server: Server,
    link: String,
}

/// A space that a person just made in the browser.
pub struct Space {
    pub server: Server,
    /// What stands before each path in it.
    pub place: String,
    /// The key of the person, which may manage.
    pub key: String,
    pub temp: tempfile::TempDir,
}

impl Space {
    pub fn start() -> Self {
        let new = New::start();
        let key = key(&new.send(new.code(), "Ana", "Seeds").is(200).text());
        let me = new.server.with(&key, "GET", "/v1/me", b"").is(200).json();
        let place = format!("/s/{}", me["workspace"].as_str().unwrap());
        Self { server: new.server, place, key, temp: new.temp }
    }
}

impl New {
    fn start() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let (server, link) = begin(&temp.path().join("team"));
        Self { temp, server, link }
    }

    fn folder(&self) -> String {
        self.temp.path().join("team").to_str().unwrap().to_owned()
    }

    fn code(&self) -> &str {
        self.link.split_once('#').unwrap().1
    }

    fn page(&self) -> Answer {
        self.server.ask("GET", "/begin", &[HTML], b"")
    }

    fn send(&self, code: &str, name: &str, space: &str) -> Answer {
        let form = format!("code={code}&name={}&space={}", encoded(name), encoded(space));
        self.server.ask("POST", "/begin", &origin(&self.server.address), form.as_bytes())
    }
}

/// A new server, and the link that it printed, without the address in front.
pub fn begin(folder: &std::path::Path) -> (Server, String) {
    let server =
        Server::run(factkeep(&["server", "new", folder.to_str().unwrap(), "--listen", "127.0.0.1:0"]));
    let start = std::time::Instant::now();
    let whole = format!("http://{}/begin#", server.address);
    let link = loop {
        assert!(start.elapsed() < WAIT, "no link: {:?}", server.log.lock().unwrap());
        let line = server
            .log
            .lock()
            .unwrap()
            .iter()
            .find_map(|line| line.split_once(&whole).map(|(_, code)| code.to_owned()));
        if let Some(code) = line {
            break format!("/begin#{code}");
        }
        thread::sleep(std::time::Duration::from_millis(5));
    };
    (server, link)
}

fn encoded(text: &str) -> String {
    text.bytes().map(|byte| format!("%{byte:02X}")).collect()
}

fn cookie(answer: &Answer) -> String {
    answer.header("set-cookie").unwrap().split(';').next().unwrap().to_owned()
}

/// The key that stands on a page once.
fn key(page: &str) -> String {
    let at = page.find("fk_").unwrap_or_else(|| panic!("no key: {page}"));
    page[at..].chars().take(67).collect()
}

fn sign_in(server: &Server, cookie: Option<&str>, key: &str, to: &str) -> Answer {
    let mut headers = origin(&server.address).to_vec();
    headers.extend(cookie.map(|cookie| ("Cookie", cookie)));
    server.ask("POST", "/sign-in", &headers, format!("to={}&key={key}", encoded(to)).as_bytes())
}

fn write(server: &Server, cookie: &str, path: &str, fact: &str) -> Answer {
    let headers = [("Cookie", cookie), origin(&server.address)[0]];
    server.ask("POST", path, &headers, commit(fact, &json!(1), "proposed").to_string().as_bytes())
}

/// Scenario: spaces: Someone begins
/// Scenario: first-day: A space made in a browser opens Home
#[test]
fn the_first_space_is_made_in_the_browser() {
    let new = New::start();
    let page = new.page().is(200);
    assert!(page.header("content-security-policy").unwrap().contains("default-src 'none'"));
    assert!(page.text().contains("name=\"name\"") && page.text().contains("name=\"space\""));
    // The code stands behind `#`, which no browser sends. So it is in no log, and a script of ours puts it into the form.
    assert!(!page.text().contains(new.code()) && page.text().contains("<script src=\"/begin.js\">"));
    let script = new.server.ask("GET", "/begin.js", &[], b"").is(200);
    assert!(script.header("content-type").unwrap().starts_with("text/javascript"));
    // A browser may load a link before anyone looks at it.
    let done = new.send(new.code(), "Zoë Đặng", "Larkmoor <b>Seeds</b>").is(200);
    let (page, cookie) = (done.text(), cookie(&done));
    let key = key(&page);
    // The browser is signed in and one button opens Home. No key is shown to save, and no agent is asked for.
    assert!(
        !page.contains("Keep your key") && !page.contains("id=\"key\"") && !page.contains("<pre"),
        "{page}"
    );
    assert!(!page.contains("factkeep start admin") && !page.contains("Open Claude"), "{page}");
    assert!(page.contains("Larkmoor &lt;b&gt;Seeds") && !page.contains("<b>"), "{page}");

    let me = get(&new.server, &cookie, "/v1/me").is(200).json();
    assert_eq!((&me["name"], &me["role"]), (&json!("people/zoe-dang"), &json!("manage")));
    assert_eq!(me["title"], "Larkmoor <b>Seeds</b>");
    let space = me["workspace"].as_str().unwrap();
    assert!(space.len() >= 16 && !space.contains("lark"), "{space}");
    assert_eq!(new.server.with(&key, "GET", "/v1/me", b"").is(200).json()["workspace"], space);
    assert!(page.contains(&format!("/s/{space}")), "{page}");
    get(&new.server, &cookie, &format!("/s/{space}/")).is(200);
    // The next thing that they need is the open space, and Home is where it leads.
    assert!(page.contains(&format!("name=\"to\" value=\"/s/{space}/home\"")), "{page}");
    let opened = sign_in(&new.server, None, &key, &format!("/s/{space}/home")).is(303);
    assert_eq!(opened.header("location"), Some(&*format!("/s/{space}/home")));

    // Neither the key nor the code is anywhere else.
    let log = new.server.log.lock().unwrap().join("\n");
    assert!(!log.contains("fk_") && log.matches(new.code()).count() == 1, "{log}");
    let kept = everything(&new.temp.path().join("team"));
    assert!(kept.iter().all(|(_, bytes)| !contains(bytes, &key) && !contains(bytes, new.code())));
}

/// Scenario: spaces: The link is used again
/// Scenario: first-day: A bad name makes no space
#[test]
fn the_link_works_once() {
    let mut new = New::start();
    new.page().is(200);
    for (name, space) in
        [("", "Seeds"), ("Ana", " "), ("Ana", "a\u{202e}b"), ("李", "Seeds"), ("Ana", &*"x".repeat(61))]
    {
        let page = new.send(new.code(), name, space).is(400);
        assert!(
            page.text().contains("role=\"alert\"") && page.header("set-cookie").is_none(),
            "{name} {space}"
        );
    }
    for code in ["", "0", &"0".repeat(64)] {
        assert!(new.send(code, "Ana", "Seeds").is(410).header("set-cookie").is_none());
    }
    // Another page cannot use the link that a person has open.
    let form = format!("code={}&name=Ana&space=Seeds", new.code());
    let elsewhere = [("Origin", "http://example.com")];
    new.server.ask("POST", "/begin", &elsewhere, form.as_bytes()).refused(403, "forbidden");
    // Two clicks at once make one space.
    let made: Vec<Answer> = thread::scope(|scope| {
        let all: Vec<_> = (0..8).map(|_| scope.spawn(|| new.send(new.code(), "Ana", "Seeds"))).collect();
        all.into_iter().map(|one| one.join().unwrap()).collect()
    });
    assert_eq!(made.iter().filter(|answer| answer.status == 200).count(), 1);
    for page in [new.page(), new.send(new.code(), "Bo", "Other")] {
        let page = page.is(410);
        assert!(page.text().contains("factkeep server new") && page.header("set-cookie").is_none());
    }
    let keys = said(&["server", "key", "list", "--dir", &new.folder(), "--json"]);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&keys).unwrap()["keys"].as_array().unwrap().len(),
        1
    );

    // With a space in it, the folder is no new one.
    new.server.stop();
    assert_eq!(new.server.ended(), Some(0));
    let again = run(&["server", "new", &new.folder()]);
    let help = String::from_utf8(again.stderr).unwrap();
    assert!(!again.status.success() && help.contains("factkeep server run"), "{help}");
}

/// Scenario: spaces: The link is used again
#[test]
fn a_server_without_a_space_gives_a_new_link() {
    let New { temp, mut server, link } = New::start();
    server.stop();
    assert_eq!(server.ended(), Some(0));
    let (server, newer) = begin(&temp.path().join("team"));
    assert_ne!(link, newer);
    server.ask("GET", "/begin", &[HTML], b"").is(200);
    let form = |link: &str| format!("code={}&name=Ana&space=Seeds", link.split_once('#').unwrap().1);
    let send = |link: &str| server.ask("POST", "/begin", &origin(&server.address), form(link).as_bytes());
    send(&link).is(410);
    send(&newer).is(200);
    // A server that was started without this command has no link at all.
    let other = Folder::new().serve();
    other.ask("GET", "/begin", &[HTML], b"").is(410);
}

/// Scenario: spaces: One browser, two spaces
#[test]
fn a_browser_has_the_right_of_each_space() {
    let folder = Folder::new();
    let manages = folder.key("acme", "people/ana", "manage").1;
    let sees = folder.key("beta", "people/ana", "read").1;
    let server = folder.serve();
    let first = cookie(&sign_in(&server, None, &manages, "/").is(303));
    // With one space, nothing needs to name it.
    write(&server, &first, "/v1/store/commit", "pages/one").is(200);
    let second = sign_in(&server, Some(&first), &sees, "/artifacts").is(303);
    assert_eq!(second.header("location"), Some("/s/beta/artifacts"));
    let both = cookie(&second);
    get(&server, &first, "/v1/me").refused(401, "no_key");

    write(&server, &both, "/s/acme/v1/store/commit", "pages/two").is(200);
    write(&server, &both, "/s/beta/v1/store/commit", "pages/two").refused(403, "forbidden");
    for (space, role) in [("acme", "manage"), ("beta", "read")] {
        let me = get(&server, &both, &format!("/s/{space}/v1/me")).is(200).json();
        assert_eq!((&me["workspace"], &me["role"]), (&json!(space), &json!(role)));
        assert!(
            get(&server, &both, &format!("/s/{space}/w/pages/two?v=1")).is(200).text().contains("/built/")
        );
    }
    // Nothing is guessed: a page that forgot to name the space could write into the wrong one.
    write(&server, &both, "/v1/store/commit", "pages/three").refused(400, "which_space");
    get(&server, &both, "/api/agents").refused(400, "which_space");
    assert_eq!(get(&server, &both, "/t/a?x=1").is(303).header("location"), Some("/s/beta/t/a?x=1"));

    // The script and the style are the same in every space, and a page names them without one.
    let page = get(&server, &both, "/s/acme/").is(200).text();
    let parts: Vec<&str> = page
        .split("src=\"")
        .chain(page.split("href=\""))
        .filter_map(|part| part.strip_prefix('/')?.split_once('"').map(|(name, _)| name))
        .collect();
    for (start, end) in [("built/main-", ".js"), ("built/main-", ".css"), ("icon", ".svg")] {
        assert!(
            parts.iter().any(|part| part.starts_with(start) && part.ends_with(end)),
            "{start}{end}: {parts:?}"
        );
    }
    for part in parts {
        get(&server, &both, &format!("/{part}")).is(200);
        assert_ne!(server.ask("GET", &format!("/{part}"), &[], b"").status, 200, "a stranger gets {part}");
    }

    let spaces = get(&server, &both, "/v1/spaces").is(200).json();
    let line = |address: &str, role: &str| json!({"address": address, "name": address, "you": "people/ana", "role": role});
    assert_eq!(spaces, json!({"spaces": [line("acme", "manage"), line("beta", "read")]}));
    // Something that was stored in one space and is shown in a frame has no origin. It writes in none, and reads none.
    for from in ["null", "http://example.com"] {
        for place in ["/s/acme", "/s/beta"] {
            let headers = [("Cookie", &*both), ("Origin", from)];
            for path in ["/v1/store/commit", "/v1/spaces", "/sign-out", "/api/decide"] {
                server.ask("POST", &format!("{place}{path}"), &headers, b"{}").refused(403, "forbidden");
            }
        }
    }
    // It can leave one and stay in the other.
    let headers = [("Cookie", &*both), origin(&server.address)[0]];
    server.ask("POST", "/s/beta/sign-out", &headers, b"").is(303);
    get(&server, &both, "/s/beta/v1/me").refused(404, "no_space");
    get(&server, &both, "/v1/me").is(200);
    // A key that ends takes only its own space away.
    let both = cookie(&sign_in(&server, Some(&both), &sees, "/").is(303));
    said(&["server", "key", "end", "--workspace", "acme", "--name", "people/ana", "--dir", folder.text()]);
    get(&server, &both, "/s/beta/v1/me").is(200);
    get(&server, &both, "/s/acme/v1/me").refused(401, "no_key");
    assert_eq!(get(&server, &both, "/v1/spaces").json()["spaces"], json!([line("beta", "read")]));
}

/// Scenario: spaces: Someone names another space
#[test]
fn a_refusal_does_not_say_whether_there_is_a_space() {
    let folder = Folder::new();
    let person = folder.key("acme", "people/ana", "manage").1;
    let agent = folder.key("acme", "agents/writer", "work").1;
    let server = folder.serve();
    let cookie = cookie(&sign_in(&server, None, &person, "/").is(303));
    let without = |answer: Answer| {
        // Only the name that was sent may differ.
        (answer.status, answer.head.replace("beta", "nope"), answer.text().replace("beta", "nope"))
    };
    let whole = commit("a/b", &json!(1), "proposed").to_string();
    let own = origin(&server.address)[0];
    let bearer = format!("Bearer {agent}");
    for (method, path) in [
        ("GET", "/v1/me"),
        ("GET", "/api/home"),
        ("GET", "/w/reports/may"),
        ("GET", "/llms.txt"),
        ("GET", ""),
        ("POST", "/v1/store/commit"),
        ("POST", "/mcp"),
        ("POST", "/v1/spaces"),
        ("POST", "/sign-out"),
    ] {
        for headers in [
            vec![("Cookie", &*cookie), own],
            vec![("Cookie", &*cookie), own, HTML],
            vec![("Authorization", &*bearer)],
            vec![HTML],
            vec![],
        ] {
            let ask =
                |space: &str| server.ask(method, &format!("/s/{space}{path}"), &headers, whole.as_bytes());
            // Both say the time. If a second ends between them, they are asked again, so that all else can be compared.
            let both = || (ask("beta"), ask("nope"));
            let is_one_second = |(one, other): &(Answer, Answer)| one.header("date") == other.header("date");
            let (there, nowhere) =
                std::iter::repeat_with(both).take(20).find(is_one_second).expect("two answers in one second");
            let (there, nowhere) = (without(there), without(nowhere));
            assert_eq!(there, nowhere, "{method} {path}");
            assert!(!there.2.contains("acme"), "{}", there.2);
        }
    }
    for odd in ["", "..", "%2e%2e", "acme%2f", "ACME", "acme%00", &"a".repeat(5_000)] {
        server.with(&agent, "GET", &format!("/s/{odd}/v1/me"), b"").refused(404, "no_space");
    }
    server.with(&agent, "GET", "/s/acme/v1/me", b"").is(200);
    let page = sign_in(&server, None, &person, "/s/beta/w/reports/may").is(303);
    assert_eq!(page.header("location"), Some("/s/acme/home"), "the key opens another space than the link");
}

/// Scenario: spaces: Someone makes a second space
#[test]
fn a_second_space_says_nothing_about_others() {
    let new = New::start();
    let first = new.send(new.code(), "Ana", "Seeds").is(200);
    let cookie_ = cookie(&first);
    let own = origin(&new.server.address)[0];
    let add = |headers: &[(&str, &str)], path: &str, title: &str| {
        new.server.ask("POST", path, headers, json!({"name": title}).to_string().as_bytes())
    };
    // Someone else has a space with this name, and it cannot be seen here.
    let made = add(&[("Cookie", &cookie_), own], "/v1/spaces", "Private").is(200);
    let other = made.json();
    let hers = cookie(&made);
    let bearer = format!("Bearer {}", key(&first.text()));
    let same = add(&[("Authorization", &bearer)], "/v1/spaces", "Private").is(200);
    assert!(same.header("set-cookie").is_none(), "a program has no browser");
    let same = same.json();
    assert_eq!((&same["name"], &other["name"]), (&json!("Private"), &json!("Private")));
    assert_ne!(same["address"], other["address"]);
    assert_eq!(
        same.as_object().unwrap().keys().collect::<Vec<_>>(),
        other.as_object().unwrap().keys().collect::<Vec<_>>()
    );

    let place = format!("/s/{}", other["address"].as_str().unwrap());
    assert_eq!(get(&new.server, &hers, &format!("{place}/v1/me")).is(200).json()["role"], "manage");
    let titles = get(&new.server, &hers, "/v1/spaces").is(200).json();
    let titles: Vec<_> = titles["spaces"].as_array().unwrap().iter().map(|space| &space["name"]).collect();
    assert_eq!(titles, ["Seeds", "Private"]);
    // Whoever logs in hears the name that people use.
    let secret = other["secret"].as_str().unwrap();
    let computer = new.server.post(secret, "/v1/login/computer", &json!({})).is(200).json();
    assert_eq!(computer["key"]["title"], "Private");
    let agent = new.server.post(secret, "/v1/login/agent", &json!({"as": "agents/admin"})).is(200).json();
    assert_eq!(agent["key"]["title"], "Private");
    let keys = said(&["server", "key", "list", "--dir", &new.folder()]);
    assert!(keys.contains("(Private)") && keys.contains("(Seeds)"), "{keys}");
    // A name that says nothing is refused before anything is made, and only who looks after a space makes one.
    add(&[("Authorization", &bearer)], "/v1/spaces", " ").refused(400, "invalid");
    let address =
        get(&new.server, &hers, "/v1/spaces").json()["spaces"][0]["address"].as_str().unwrap().to_owned();
    for (name, role) in [("people/bo", "approve"), ("agents/a", "work")] {
        let args = [
            "server",
            "key",
            "add",
            "--workspace",
            &address,
            "--name",
            name,
            "--role",
            role,
            "--dir",
            &new.folder(),
        ];
        let bearer = format!("Bearer {}", said(&args).trim());
        add(&[("Authorization", &bearer)], "/v1/spaces", "More").refused(403, "forbidden");
    }
    add(&[("Cookie", &hers), ("Origin", "http://example.com")], &format!("{place}/v1/spaces"), "More")
        .refused(403, "forbidden");
}

/// Scenario: spaces: Someone names another space
#[test]
fn a_computer_joins_the_space_that_it_names() {
    let folder = Folder::new();
    let person = |space: &str| folder.key(space, "people/ana", "manage").1;
    let (acme, beta) = (person("acme"), person("beta"));
    let server = folder.serve();
    let ask = |path: &str, key: Option<&str>, body: serde_json::Value| {
        let bearer = key.map(|key| format!("Bearer {key}"));
        let headers: Vec<_> = bearer.iter().map(|bearer| ("Authorization", &**bearer)).collect();
        server.ask("POST", path, &headers, body.to_string().as_bytes())
    };
    let join = ask("/s/beta/v1/join", None, json!({})).is(200).json();
    let typed = json!({"code": join["code"]});
    for way in ["", "/allow", "/refuse"] {
        let refused = ask(&format!("/api/join{way}"), Some(&acme), typed.clone());
        refused.refused(404, "not_found");
    }
    ask("/api/join/allow", Some(&beta), typed).is(200);
    // The older kind of workspace is called what its folder is called.
    let let_in = ask("/s/beta/v1/join/wait", None, json!({"secret": join["secret"]})).is(200).json();
    assert_eq!((&let_in["key"]["workspace"], &let_in["key"]["title"]), (&json!("beta"), &json!("beta")));
}
