//! Tries files in a real browser under the rules that our server sends with its own app, and counts each rule that they
//! break. The rules are asked from a running server, so they are written nowhere a second time.
//!
//! ```bash
//! cargo test -p factkeep --test server walk::trial -- --ignored
//! ```

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

use serde_json::Value;

use super::browser::Browser;
use crate::client::{Folder, Server, WAIT};
use crate::people::{get, sign_in};

/// It stands before everything else in the page, so that it hears of each broken rule.
const COUNT: &str = include_str!("trial.js");

/// What our server sends with the page of the app, and with each kind of file.
struct Rules {
    page: String,
    script: String,
    style: String,
}

impl Rules {
    fn of_our_server() -> Self {
        let folder = Folder::new();
        let key = folder.key("acme", "people/ana", "manage").1;
        let server = folder.serve();
        let cookie = sign_in(&server, &key);
        let [page, script, style] =
            ["/today", "/app.js", "/app.css"].map(|path| Self::head(&server, &cookie, path));
        Self { page, script, style }
    }

    fn head(server: &Server, cookie: &str, path: &str) -> String {
        let answer = get(server, cookie, path).is(200);
        let not_ours = ["content-length", "connection", "transfer-encoding", "date", "set-cookie"];
        let is_ours = |line: &&str| {
            let name = line.split(':').next().unwrap_or_default().to_ascii_lowercase();
            !not_ours.contains(&&*name)
        };
        answer
            .head
            .lines()
            .filter(|line| !line.is_empty())
            .filter(is_ours)
            .map(|l| format!("{l}\r\n"))
            .collect()
    }
}

/// Opens the first file as a page, with the others beside it, and gives the rules that were broken until it was quiet.
fn broken(files: &[(&str, &str)]) -> Vec<Value> {
    let files: Vec<_> = files.iter().map(|(path, text)| ((*path).to_owned(), (*text).to_owned())).collect();
    let (say, hear) = channel();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let first = files[0].0.clone();
    let shared = Arc::new((Rules::of_our_server(), files));
    thread::spawn(move || {
        for stream in listener.incoming().map_while(Result::ok) {
            let (shared, say) = (Arc::clone(&shared), say.clone());
            thread::spawn(move || serve(stream, &shared.0, &shared.1, &say));
        }
    });
    let _browser = Browser::open(&format!("http://{address}{first}"), true);
    until_quiet(&hear)
}

fn until_quiet(hear: &Receiver<Value>) -> Vec<Value> {
    let mut broken = Vec::new();
    loop {
        let said = hear.recv_timeout(WAIT).expect("the page never said that it was quiet");
        if let Some(failed) = said["failed"].as_str() {
            panic!("the page failed: {failed}");
        }
        if said["quiet"] == true {
            return broken;
        }
        broken.push(said);
    }
}

fn serve(stream: TcpStream, rules: &Rules, files: &[(String, String)], say: &Sender<Value>) -> Option<()> {
    let mut out = stream.try_clone().ok()?;
    let mut stream = BufReader::new(stream);
    let mut first = String::new();
    stream.read_line(&mut first).ok()?;
    let path = first.split(' ').nth(1)?.split('?').next()?.to_owned();
    let mut length = 0;
    loop {
        let mut line = String::new();
        stream.read_line(&mut line).ok()?;
        let Some((name, value)) = line.split_once(':') else { break };
        if name.eq_ignore_ascii_case("content-length") {
            length = value.trim().parse().ok()?;
        }
    }
    let mut body = vec![0; length];
    stream.read_exact(&mut body).ok()?;
    let (head, text) = if path == "/trial/said" {
        say.send(serde_json::from_slice(&body).ok()?).ok()?;
        ("HTTP/1.1 200 OK\r\n", String::new())
    } else if path == "/trial/count.js" {
        (&*rules.script, COUNT.to_owned())
    } else if let Some((_, text)) = files.iter().find(|(name, _)| *name == path) {
        match path.rsplit('.').next()? {
            "js" => (&*rules.script, text.clone()),
            "css" => (&*rules.style, text.clone()),
            _ => {
                (&*rules.page, text.replacen("<head>", "<head><script src=\"/trial/count.js\"></script>", 1))
            }
        }
    } else {
        ("HTTP/1.1 404 Not Found\r\n", String::new())
    };
    write!(out, "{head}Content-Length: {}\r\nConnection: close\r\n\r\n{text}", text.len()).ok()
}

const PAGE: &str = "<!doctype html><html lang=\"en\"><head><title>A trial</title>\
                    <link rel=\"stylesheet\" href=\"/trial.css\"><script src=\"/trial.js\" defer></script></head>\
                    <body><main id=\"main\"><p>One page</p></main></body></html>";

/// The names of the rules that a script breaks.
fn rules_broken_by(script: &str) -> Vec<String> {
    let found = broken(&[("/trial.html", PAGE), ("/trial.css", "p { color: green }"), ("/trial.js", script)]);
    found.iter().map(|one| one["rule"].as_str().unwrap().to_owned()).collect()
}

/// The count itself: a page that breaks one rule is told from one that breaks none.
#[test]
#[ignore = "it needs a browser"]
fn each_broken_rule_is_counted_once() {
    let main = "const main = document.getElementById('main');";
    for (what, script, rule) in [
        ("markup from text", "try { main.innerHTML = '<b>a</b>' } catch {}", "require-trusted-types-for"),
        (
            "a style element",
            "const s = document.createElement('style'); s.append('p { color: red }'); document.head.append(s)",
            "style-src-elem",
        ),
        ("a style in an attribute", "main.setAttribute('style', 'color: red')", "style-src-attr"),
        ("another address", "fetch('http://127.0.0.1:9/').catch(() => {})", "connect-src"),
    ] {
        assert_eq!(rules_broken_by(&format!("{main} {script}")), [rule], "{what}");
    }
    // This one stands in the page itself, before any file of ours.
    let page = PAGE.replace("<body>", "<body><script>document.title = 'it ran'</script>");
    let found = broken(&[("/trial.html", &page), ("/trial.css", ""), ("/trial.js", "")]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["rule"], "script-src-elem");
}

/// What the plan builds on: these ways keep every rule.
#[test]
#[ignore = "it needs a browser"]
fn the_ways_of_the_plan_break_no_rule() {
    let script = "
        const main = document.getElementById('main');
        main.style.color = 'green';
        main.style.setProperty('--accent', 'oklch(0.55 0.12 230)');
        document.documentElement.style.setProperty('--paper', 'white');
        main.append(document.createElement('table'));
        new BroadcastChannel('news').postMessage(1);
        navigator.locks.request('news', () => {});
        if (getComputedStyle(document.querySelector('p')).color !== 'rgb(0, 128, 0)') throw new Error('the style did not come');
    ";
    assert_eq!(rules_broken_by(script), [""; 0]);
}

/// Why pasting and news go other ways: the rule that ProseMirror makes for itself, and a shared worker, are refused.
#[test]
#[ignore = "it needs a browser"]
fn what_the_plan_avoids_is_refused() {
    let policy = "let made = true;
        try { trustedTypes.createPolicy('ProseMirrorClipboard', { createHTML: (text) => text }) } catch { made = false }
        if (made) throw new Error('the policy was made');";
    assert_eq!(rules_broken_by(policy), ["trusted-types"]);
    let worker = "let made = true;
        try { new SharedWorker('/trial.js') } catch { made = false }
        if (made) throw new Error('the worker was made');";
    assert_eq!(rules_broken_by(worker), ["require-trusted-types-for"]);
    let reader = "let read = true;
        try { new DOMParser().parseFromString('<p>a</p>', 'text/html') } catch { read = false }
        if (read) throw new Error('it was read');";
    assert_eq!(rules_broken_by(reader), ["require-trusted-types-for"]);
}
