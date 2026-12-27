//! Tries files in a real browser under the rules that our server sends with its own app, and counts each rule that they
//! break. The rules are asked from a running server, so they are written nowhere a second time.
//!
//! ```bash
//! pnpm --dir web run trial
//! cargo test -p factkeep --test server walk::trial -- --ignored
//! ```

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::ops::{Deref, DerefMut};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

use factkeep_review::{from_editor, to_editor};
use serde_json::{Value, json};

use super::browser::Browser;
use crate::client::{Folder, Server, WAIT};
use crate::people::{get, sign_in};

#[path = "../../../../core/src/editing/pages.rs"]
mod pages;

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

/// What `pnpm --dir web run <kind>` built, with a page that opens `name`.
fn built(kind: &str, name: &str) -> Vec<(String, String)> {
    let folder = format!("{}/../../target/web-{kind}/", env!("CARGO_MANIFEST_DIR"));
    let read = |file: &str| {
        fs::read_to_string(format!("{folder}{file}"))
            .unwrap_or_else(|_| panic!("{file} is not built: run `pnpm --dir web run {kind}`"))
    };
    let page = format!(
        "<!doctype html><html lang=\"en\"><head><title>Trial: {name}</title>\
         <meta name=\"viewport\" content=\"width=device-width\"><link rel=\"stylesheet\" href=\"/{kind}.css\">\
         <script type=\"module\" src=\"/{name}.js\"></script></head><body><main id=\"main\"></main></body></html>"
    );
    let mut files = vec![(format!("/{name}.html"), page)];
    for file in [&format!("{kind}.css"), &format!("{name}.js")] {
        files.push((format!("/{file}"), read(file)));
    }
    if kind == "trial" {
        files.push(("/shared-trial.js".into(), read("shared-trial.js")));
    }
    files
}

/// Gives these files to whoever asks, under our rules. The address, and what the pages say.
fn give(files: Vec<(String, String)>) -> (String, Receiver<Value>) {
    let (say, hear) = channel();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let shared = Arc::new((Rules::of_our_server(), files));
    thread::spawn(move || {
        for stream in listener.incoming().map_while(Result::ok) {
            let (shared, say) = (Arc::clone(&shared), say.clone());
            thread::spawn(move || serve(stream, &shared.0, &shared.1, &say));
        }
    });
    (format!("http://{address}"), hear)
}

/// A page that is open in a browser, under our rules.
pub(super) struct Trial {
    pub(super) browser: Browser,
    hear: Receiver<Value>,
}

impl Deref for Trial {
    type Target = Browser;

    fn deref(&self) -> &Browser {
        &self.browser
    }
}

impl DerefMut for Trial {
    fn deref_mut(&mut self) -> &mut Browser {
        &mut self.browser
    }
}

impl Trial {
    /// Opens the first file, with the others beside it.
    fn open(files: &[(&str, &str)]) -> Self {
        let files: Vec<_> =
            files.iter().map(|(path, text)| ((*path).to_owned(), (*text).to_owned())).collect();
        Self::of(files)
    }

    fn of(files: Vec<(String, String)>) -> Self {
        let first = files[0].0.clone();
        let (address, hear) = give(files);
        Self { browser: Browser::open(&format!("{address}{first}"), true), hear }
    }

    /// Opens a page that `pnpm --dir web run trial` built, and waits for it.
    fn built(name: &str) -> Self {
        Self::built_as("trial", name)
    }

    pub(super) fn built_as(kind: &str, name: &str) -> Self {
        let trial = Self::of(built(kind, name));
        assert_eq!(trial.broken(), [Value::Null; 0], "{name} breaks a rule when it opens");
        trial
    }

    /// The rules that were broken until the page had loaded and was quiet.
    fn broken(&self) -> Vec<Value> {
        let mut broken = Vec::new();
        loop {
            let said = self.hear.recv_timeout(WAIT).expect("the page never said that it was quiet");
            if let Some(failed) = said["failed"].as_str() {
                panic!("the page failed: {failed}");
            }
            if said["quiet"] == true {
                return broken;
            }
            broken.push(said);
        }
    }

    /// Ends the page. No rule may have been broken on the way.
    #[track_caller]
    pub(super) fn ends_clean(mut self) {
        self.run("dispatchEvent(new Event('trial-ends'))");
        assert_eq!(self.broken(), [Value::Null; 0]);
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
    let found =
        Trial::open(&[("/trial.html", PAGE), ("/trial.css", "p { color: green }"), ("/trial.js", script)])
            .broken();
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
    let found = Trial::open(&[("/trial.html", &page), ("/trial.css", ""), ("/trial.js", "")]).broken();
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

// ---- The menu and the search box ----

#[test]
#[ignore = "it needs a browser"]
fn a_menu_and_a_search_box_with_keys_only() {
    for width in [1200, 375] {
        let mut page = Trial::built("parts");
        page.browser.call(
            "Emulation.setDeviceMetricsOverride",
            &json!({"width": width, "height": 800, "deviceScaleFactor": 1, "mobile": false}),
        );
        page.press(&["Tab"]);
        assert_eq!(page.at(), "more");
        page.press(&["Enter"]);
        let heard = page.heard();
        assert!(heard.iter().any(|one| one.starts_with("menu \"More for this page\"")), "{heard:#?}");
        assert!(heard.contains(&"menuitem \"Rename\" focused=true".into()), "{heard:#?}");
        page.press(&["ArrowDown", "ArrowDown"]);
        assert!(page.heard().contains(&"menuitem \"Copy the link\" focused=true".into()));
        page.press(&["Escape"]);
        assert_eq!((page.at(), page.run("did.textContent")), ("more".into(), json!("Nothing yet")));
        page.press(&["Enter", "ArrowDown", "Enter"]);
        assert_eq!(
            (page.at(), page.run("did.textContent")),
            ("more".into(), json!("Move to another folder"))
        );

        page.press(&["Tab"]);
        assert_eq!(page.at(), "who");
        page.write("ch");
        let heard = page.heard();
        let has = |heard: &[String], parts: &[&str]| {
            assert!(
                heard.iter().any(|one| parts.iter().all(|part| one.contains(part))),
                "{parts:?} is missing in {heard:#?}"
            );
        };
        has(&heard, &["combobox \"Who should know this\"", "expanded=true", "focused=true", "value=\"ch\""]);
        has(&heard, &["status", "live=\"polite\""]);
        assert_eq!(page.run("document.querySelector('.note').textContent"), "38 people");
        page.press(&["ArrowDown"]);
        let meant = "document.getElementById(who.getAttribute('aria-activedescendant'))";
        let name = page.run(&format!("{meant}.textContent"));
        assert_eq!(page.run(&format!("{meant}.getAttribute('role')")), "option");
        let inside = page.run(
            "(() => { const box = document.querySelector('.popup').getBoundingClientRect(); \
             return box.left >= 0 && box.right <= innerWidth && document.documentElement.scrollWidth <= innerWidth })()",
        );
        assert_eq!(inside, true, "the list is wider than {width}");
        page.press(&["Enter"]);
        assert_eq!((page.at(), page.run("who.value")), ("who".into(), name.clone()));
        page.press(&["ArrowDown"]);
        has(&page.heard(), &["combobox", "expanded=true"]);
        page.press(&["Escape"]);
        has(&page.heard(), &["combobox", "expanded=false"]);
        assert_eq!((page.at(), page.run("who.value")), ("who".into(), name));
        page.press(&["Tab"]);
        assert_eq!(page.at(), "after");
        page.ends_clean();
    }
}

// ---- The page ----

fn odd_pages() -> Vec<String> {
    let mut dice = pages::Dice(0x7e57_ab1e);
    let company = factkeep_example::files().into_iter().filter(|file| file.path.ends_with(".md"));
    let company = company.filter_map(|file| String::from_utf8(file.content).ok());
    let single = pages::PIECES.iter().map(|piece| (*piece).to_owned());
    single.chain(company).chain((0..1_000).map(|_| pages::page(&mut dice))).collect()
}

/// Each page is opened and sent back. Nothing was touched, so nothing is sent. The editor also lost nothing: if it
/// sends every part as if it were new, the server writes the same as if no editor had been between.
#[test]
#[ignore = "it needs a browser"]
fn a_page_that_nobody_touched_is_the_same_byte_for_byte() {
    let mut page = Trial::built("page");
    let all = odd_pages();
    assert!(all.len() > 1_050, "the pages of the company are missing: {}", all.len());
    for some in all.chunks(100) {
        let docs: Vec<Value> = some.iter().map(|text| to_editor(text)).collect();
        let found = page.run(&format!(
            "{}.map((doc) => {{ trial.open(doc); return [trial.left(), trial.all()] }})",
            json!(docs)
        ));
        for ((text, doc), found) in some.iter().zip(&docs).zip(found.as_array().unwrap()) {
            let parts = doc["content"].as_array().unwrap().len();
            let same: Vec<_> = (0..parts).map(|number| json!({"same": number})).collect();
            assert_eq!(found[0], json!(same), "{text:?}");
            let as_new = |nodes: &Value| {
                let nodes = nodes.as_array().unwrap().iter().enumerate();
                let nodes: Vec<_> = nodes.map(|(was, node)| json!({"was": was, "node": node})).collect();
                from_editor(text, &json!(nodes)).unwrap()
            };
            assert_eq!(as_new(&found[1]), as_new(&doc["content"]), "{text:?}");
        }
    }
    page.ends_clean();
}

#[test]
#[ignore = "it needs a browser"]
fn one_touched_part_is_sent_and_undoing_takes_it_back() {
    let mut page = Trial::built("page");
    let mut touched = 0;
    for piece in pages::PIECES {
        let text = format!("---\na:   1\n---\n\nBefore  it.\n\n{piece}\n\n\nBehind *it*.\n");
        let doc = to_editor(&text);
        page.run(&format!("trial.open({doc})"));
        let parts = doc["content"].as_array().unwrap().len();
        let untouched: Vec<_> = (0..parts).map(|number| json!({"same": number})).collect();
        for number in 0..parts {
            if page.run(&format!("trial.goTo({number})")) == false {
                continue;
            }
            page.press(&["x"]);
            let left = page.run("trial.left()");
            let mut wanted = untouched.clone();
            wanted[number] = left[number].clone();
            assert_eq!(left, json!(wanted), "part {number} of {text:?}");
            assert_eq!(left[number]["was"], number, "part {number} of {text:?}");
            let saved =
                from_editor(&text, &left).unwrap_or_else(|why| panic!("{why}: part {number} of {text:?}"));
            assert!(saved.contains("a:   1") && saved != text, "{saved:?}");
            page.press(&["Mod+z"]);
            assert_eq!(page.run("trial.left()"), json!(untouched), "undone in part {number} of {text:?}");
            touched += 1;
        }
    }
    assert!(touched > 60, "only {touched} parts could be written in");
    page.ends_clean();
}

#[test]
#[ignore = "it needs a browser"]
fn letters_from_several_keys_arrive_once() {
    let mut page = Trial::built("page");
    page.run(&format!("trial.open({})", to_editor("Tea *now*.\n\nNext.\n")));
    page.run("trial.goTo(0)");
    for (word, steps) in WORDS {
        for step in steps {
            compose(&mut page, step);
            page.browser.call(
                "Input.imeSetComposition",
                &json!({"text": step, "selectionStart": end, "selectionEnd": end}),
            );
        }
        page.browser.call("Input.insertText", &json!({"text": word}));
        page.press(&[" "]);
    }
    assert_eq!(page.run("trial.words()"), "Tđường Zoë ea now.\nNext.");
    let left = page.run("trial.left()");
    assert_eq!(left[1], json!({"same": 1}));
    let saved = from_editor("Tea *now*.\n\nNext.\n", &left).unwrap();
    assert_eq!(saved, "Tđường Zoë ea *now*.\n\nNext.\n");
    page.ends_clean();
}

/// Plays the keys of an input method: what stands there after each of them, before the letter is finished.
fn compose(page: &mut Trial, step: &str) {
    let end = step.encode_utf16().count();
    let given = json!({"text": step, "selectionStart": end, "selectionEnd": end});
    page.browser.call("Input.imeSetComposition", &given);
}

/// What the page asks to be saved, as soon as it asks. It is written by the code that the server has.
fn saved(page: &mut Trial, text: &str, saw: u64) -> String {
    let asked = page.run(
        "(async () => { for (let i = 0; i < 100 && !trial.asked(); i++) await new Promise((done) => setTimeout(done, 20)); \
         return trial.asked() })()",
    );
    assert_eq!(asked["saw"], saw, "{asked}");
    from_editor(text, &asked["left"]).unwrap()
}

/// The server gives a page: as the answer to a save, or as news.
fn give_page(page: &mut Trial, how: &str, version: u64, text: &str) {
    page.run(&format!("trial.{how}({})", json!({"version": version, "doc": to_editor(text)})));
    rest(page);
}

/// Longer than the page waits after a letter.
fn rest(page: &mut Trial) {
    page.run("new Promise((done) => setTimeout(done, 120))");
}

const WORDS: [(&str, &[&str]); 2] =
    [("đường", &["d", "đ", "đu", "đư", "đươ", "đườ", "đườn", "đường"]), ("Zoë", &["Z", "Zo", "Zo¨"])];

/// Scenario: web-editor: Letters with several signs
///
/// News and a save come after each key of both words. They wait for the end of the word, and then all of it is there.
#[test]
#[ignore = "it needs a browser"]
fn news_and_a_save_wait_for_the_end_of_a_letter() {
    let mut page = Trial::built("page");
    let (first, second) = ("Tea *now*.\n\nNext.\n\nLast.\n", "Tea *now*.\n\nNext.\n\nLast two.\n");
    for (word, steps) in WORDS {
        for middle in 0..steps.len() {
            let what = format!("{word:?}, after key {middle}");
            page.run(&format!("trial.open({})", to_editor(first)));
            page.run("trial.goTo(0)");
            for (at, step) in steps.iter().enumerate() {
                compose(&mut page, step);
                if at == middle {
                    page.run("trial.save()");
                    give_page(&mut page, "heard", 2, second);
                    assert_eq!(page.run("trial.isComposing()"), true, "{what}");
                    assert_eq!(page.run("trial.asked()"), Value::Null, "{what}");
                    assert_eq!(page.run("trial.words()"), format!("T{step}ea now.\nNext.\nLast."), "{what}");
                }
            }
            page.browser.call("Input.insertText", &json!({"text": word}));
            // What someone else wrote is not lost by the save, although this person has not looked at it yet.
            let stored = saved(&mut page, second, 2);
            assert_eq!(stored, format!("T{word}ea *now*.\n\nNext.\n\nLast two.\n"), "{what}");
            assert_eq!(page.run("trial.words()"), format!("T{word}ea now.\nNext.\nLast."), "{what}");

            // Now the answer comes in the middle of the next letter, and more news behind it.
            compose(&mut page, "đ");
            let third = stored.replace("Next.", "Next one.");
            give_page(&mut page, "answer", 3, &third);
            let fourth = format!("New.\n\n{third}");
            give_page(&mut page, "heard", 4, &fourth);
            assert_eq!(page.run("trial.isComposing()"), true, "{what}");
            compose(&mut page, "đi");
            page.browser.call("Input.insertText", &json!({"text": "đi"}));
            rest(&mut page);
            assert_eq!(page.run("trial.words()"), format!("T{word}điea now.\nNext.\nLast."), "{what}");
            page.run("offer.click()");
            rest(&mut page);
            assert_eq!(
                page.run("trial.words()"),
                format!("New.\nT{word}điea now.\nNext one.\nLast two."),
                "{what}"
            );
            assert_eq!(page.run("document.getElementById('offer')"), Value::Null);
            page.run("trial.save()");
            let wanted = fourth.replace(word, &format!("{word}đi"));
            assert_eq!(saved(&mut page, &fourth, 4), wanted, "{what}");
            give_page(&mut page, "answer", 5, &wanted);
            // Undoing takes back what this person wrote, and nothing of what the other one did.
            page.run("document.querySelector('.text').focus()");
            for _ in 0..12 {
                page.press(&["Mod+z"]);
            }
            assert_eq!(page.run("trial.words()"), "New.\nTea now.\nNext one.\nLast two.", "{what}");
        }
    }
    page.ends_clean();
}

#[test]
#[ignore = "it needs a browser"]
fn a_page_takes_what_is_new_if_nobody_writes() {
    let mut page = Trial::built("page");
    page.run(&format!("trial.open({})", to_editor("Tea.\n\nNext.\n")));
    page.run("trial.goTo(1)");
    give_page(&mut page, "heard", 2, "New.\n\nTea.\n\nNext.\n");
    assert_eq!(page.run("trial.words()"), "New.\nTea.\nNext.");
    // The cursor is where it was, in the same word.
    page.write("x");
    assert_eq!(page.run("trial.words()"), "New.\nTea.\nNxext.");
    page.press(&["Mod+z", "Mod+z", "Mod+z"]);
    assert_eq!(page.run("trial.words()"), "New.\nTea.\nNext.");
    page.run("trial.save()");
    rest(&mut page);
    assert_eq!(page.run("trial.asked()"), Value::Null, "nothing is left to save");

    // The server keeps no space at the end. The person writes on behind theirs.
    page.run(&format!("trial.open({})", to_editor("a\n")));
    page.run("trial.goTo(0)");
    page.press(&[" "]);
    page.run("trial.save()");
    let stored = saved(&mut page, "a\n", 1);
    assert_eq!(stored, "a\n");
    give_page(&mut page, "answer", 1, &stored);
    page.write("b");
    assert_eq!(page.run("trial.words()"), "a b");
    page.ends_clean();
}

#[test]
#[ignore = "it needs a browser"]
fn if_both_changed_a_part_the_person_chooses() {
    let mut page = Trial::built("page");
    for (choice, words, stored) in
        [("mine", "Txea.\nNext.", "Txea.\n\nNext.\n"), ("theirs", "Coffee.\nNext.", "")]
    {
        page.run(&format!("trial.open({})", to_editor("Tea.\n\nNext.\n")));
        page.run("trial.goTo(0)");
        page.write("x");
        let theirs = "Coffee.\n\nNext.\n";
        give_page(&mut page, "heard", 2, theirs);
        page.run("trial.save()");
        rest(&mut page);
        assert_eq!(page.run("trial.asked()"), Value::Null, "nothing is saved over the words of another");
        assert_eq!(page.run("trial.words()"), "Txea.\nNext.");
        page.run(&format!("document.getElementById('{choice}').click()"));
        rest(&mut page);
        assert_eq!(page.run("trial.words()"), words);
        assert_eq!(page.run("document.getElementById('clash')"), Value::Null);
        if stored.is_empty() {
            assert_eq!(page.run("trial.asked()"), Value::Null, "it stands there already");
        } else {
            assert_eq!(saved(&mut page, theirs, 2), stored);
        }
    }
    page.ends_clean();
}

/// Two saves of one page at once would be a clash of a person with themselves.
#[test]
#[ignore = "it needs a browser"]
fn one_save_goes_after_the_other() {
    let mut page = Trial::built("page");
    let first = "Tea.\n\nNext.\n";
    page.run(&format!("trial.open({})", to_editor(first)));
    page.run("trial.goTo(0)");
    page.write("x");
    page.run("trial.save()");
    let stored = saved(&mut page, first, 1);
    let asked = page.run("trial.asked()");
    page.write("y");
    page.run("trial.save()");
    // Someone else was fast: their news overtake the answer.
    let theirs = format!("{stored}\nNew.\n");
    give_page(&mut page, "heard", 3, &theirs);
    assert_eq!(page.run("trial.asked()"), asked, "the second one waits");
    assert_eq!(page.run("document.getElementById('offer') || document.getElementById('clash')"), Value::Null);
    give_page(&mut page, "answer", 2, &stored);
    assert_eq!(saved(&mut page, &theirs, 3), "Txyea.\n\nNext.\n\nNew.\n");
    page.ends_clean();
}

const CLIPBOARD: &str = "(kind, given) => { const data = new DataTransfer();
    for (const [type, text] of Object.entries(given)) data.setData(type, text);
    document.querySelector('.text').dispatchEvent(kind === 'drop'
        ? new DragEvent(kind, { dataTransfer: data, bubbles: true, cancelable: true })
        : new ClipboardEvent(kind, { clipboardData: data, bubbles: true, cancelable: true }));
    return Object.fromEntries([...data.types].map((type) => [type, data.getData(type)])) }";

#[test]
#[ignore = "it needs a browser"]
fn pasting_brings_words_and_our_own_form() {
    let mut page = Trial::built("page");
    let foreign = json!({
        "text/plain": "Pay now\r\n\r\nor later",
        "text/html": "<b onclick=\"ran = 1\">Pay now</b><img src=\"http://127.0.0.1:9/x.png\" onerror=\"ran = 1\"><p>or later</p>",
    });
    for kind in ["paste", "drop"] {
        page.run(&format!("trial.open({})", to_editor("Tea.\n\nNext.\n")));
        page.run("trial.goTo(0)");
        page.run(&format!("({CLIPBOARD})('{kind}', {foreign})"));
        page.run("new Promise((done) => setTimeout(done, 50))");
        assert_eq!(page.run("trial.words()"), "TPay now\nor laterea.\nNext.", "{kind}");
        assert_eq!(page.run("note.textContent"), "The form was left out. The words are here.");
        assert_eq!(page.run("typeof ran"), "undefined");
    }
    let table = "| a | b |\n| --- | --: |\n| *1* | 2 |\n";
    page.run(&format!("trial.open({})", to_editor(table)));
    page.run("trial.select(0, 0)");
    page.press(&["Mod+a"]);
    let copied = page.run(&format!("({CLIPBOARD})('copy', {{}})"));
    assert!(
        copied["application/x-factkeep-parts"].as_str().is_some_and(|text| text.contains("table")),
        "{copied}"
    );
    page.run(&format!("trial.open({})", to_editor("Tea.\n")));
    page.run("trial.goTo(0)");
    page.run(&format!("({CLIPBOARD})('paste', {copied})"));
    let left = page.run("trial.left()");
    let saved = from_editor("Tea.\n", &left).unwrap();
    assert!(saved.contains(table.trim_end()), "{saved}");
    // Something that says it is ours and is not.
    page.run(&format!("trial.open({})", to_editor("Tea.\n")));
    page.run("trial.goTo(0)");
    let false_one =
        json!({"application/x-factkeep-parts": "{\"content\":[{\"type\":\"script\"}]}", "text/plain": "x"});
    page.run(&format!("({CLIPBOARD})('paste', {false_one})"));
    assert_eq!(page.run("trial.words()"), "Txea.");
    page.ends_clean();
}

/// A spreadsheet gives its cells as words with tabs, and beside them as HTML, which nobody reads.
#[test]
#[ignore = "it needs a browser"]
fn cells_from_a_spreadsheet_become_a_table() {
    let mut page = Trial::built("page");
    let copied = |words: &str| json!({"text/plain": words, "text/html": "<table><td>Tea</td></table>"});
    let odd = "Tea\tPrice\tNote\r\nMint\t2\t\"a | b\"\r\n\"Two\nlines\"\t\t*x* <b> [[Tea]]\r\n";
    let table = |text: &str| {
        let doc = to_editor(text);
        let tables: Vec<_> = doc["content"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|part| part["type"] == "table")
            .cloned()
            .collect();
        assert_eq!(tables.len(), 1, "{text}");
        let cell = |cell: &Value| {
            let words = cell["content"][0]["content"].as_array().cloned().unwrap_or_default();
            words.iter().map(|word| word["text"].as_str().unwrap_or("?")).collect::<String>()
        };
        let row = |row: &Value| row["content"].as_array().unwrap().iter().map(cell).collect::<Vec<_>>();
        tables[0]["content"].as_array().unwrap().iter().map(row).collect::<Vec<_>>()
    };
    let wanted = [["Tea", "Price", "Note"], ["Mint", "2", "\"a | b\""], ["Two lines", "", "*x* <b> [[Tea]]"]];
    for kind in ["paste", "drop"] {
        // In the middle of a paragraph, in an empty page, and in a list. No word around it is lost.
        for (text, around) in
            [("Tea.\n\nNext.\n", vec!["T", "ea.", "Next."]), ("- Tea.\n\nNext.\n", vec!["Tea.", "Next."])]
        {
            page.run(&format!("trial.open({})", to_editor(text)));
            page.run("trial.goTo(0)");
            page.run(&format!("({CLIPBOARD})('{kind}', {})", copied(odd)));
            let stored = from_editor(text, &page.run("trial.left()")).unwrap();
            assert_eq!(table(&stored), wanted, "{stored}");
            for words in around {
                assert!(
                    stored.lines().any(|line| line.trim_start_matches("- ") == words),
                    "{words:?} in {stored}"
                );
            }
            assert_eq!(page.run("note.textContent"), "", "all of it came");
            page.run("document.querySelector('.text').focus()");
            page.press(&["Mod+z"]);
            assert_eq!(page.run("trial.left()"), json!([{"same": 0}, {"same": 1}]), "undone at once");
        }
    }
    // In a cell there is no room for a table, so the words come. In code they come as they are.
    for (text, wanted) in [("| Tea |\n| --- |\n", "| Ta b c dea |"), ("```\nTea\n```\n", "Ta\tb\nc\tdea")] {
        page.run(&format!("trial.open({})", to_editor(text)));
        page.run("trial.goTo(0)");
        page.run(&format!("({CLIPBOARD})('paste', {})", copied("a\tb\nc\td")));
        let stored = from_editor(text, &page.run("trial.left()")).unwrap();
        assert!(stored.contains(wanted), "{stored}");
    }
    // A large one does not hold up the page.
    page.run(&format!("trial.open({})", to_editor("Tea.\n")));
    page.run("trial.goTo(0)");
    let large = (0..1_000).map(|row| [row.to_string().as_str(); 8].join("\t")).collect::<Vec<_>>().join("\n");
    let took = page.run(&format!(
        "(() => {{ const start = performance.now(); ({CLIPBOARD})('paste', {}); \
         document.body.getBoundingClientRect(); return performance.now() - start }})()",
        copied(&large)
    ));
    println!("1,000 rows of 8 cells took {took} ms");
    assert!(took.as_f64().unwrap() < 3_000.0, "{took} ms");
    let stored = from_editor("Tea.\n", &page.run("trial.left()")).unwrap();
    assert_eq!(table(&stored).len(), 1_000);
    page.ends_clean();
}

#[test]
#[ignore = "it needs a browser"]
fn the_text_can_be_entered_and_left() {
    let mut page = Trial::built("page");
    page.press(&["Tab"]);
    assert_eq!(page.at(), "title");
    page.press(&["Tab"]);
    assert!(page.at().contains("text"), "{}", page.at());
    let heard = page.heard();
    let text = heard.iter().find(|one| one.starts_with("textbox \"Text of the page\"")).unwrap();
    for part in ["focused=true", "multiline=true", "Escape and then Tab leaves the text."] {
        assert!(text.contains(part), "{part} is missing in {text}");
    }
    assert!(heard.iter().any(|one| one.starts_with("heading \"Opening the shop\" level=2")), "{heard:#?}");
    assert!(heard.iter().any(|one| one.starts_with("listitem")), "{heard:#?}");
    // In a list, Tab moves the item in. Escape and then Tab leaves.
    page.run("trial.select(trial.words().indexOf('Bread') + 11, trial.words().indexOf('Bread') + 11)");
    page.press(&["Tab"]);
    assert!(page.at().contains("text"));
    assert_eq!(page.run("trial.left()")[2]["was"], 2);
    page.press(&["Escape", "Tab"]);
    assert_eq!(page.at(), "after");
    page.press(&["Shift+Tab"]);
    assert!(page.at().contains("text"));
    page.press(&["Escape", "Shift+Tab"]);
    assert_eq!(page.at(), "title");
    page.ends_clean();
}

/// Stays open for an hour, so that a person can listen with a screen reader in any browser. It prints each broken rule.
#[test]
#[ignore = "it waits for a person"]
fn a_person_listens() {
    if std::env::var_os("FACTKEEP_LISTEN").is_none() {
        return println!("set FACTKEEP_LISTEN=1 to open the trial for a person");
    }
    let (address, hear) = give([built("trial", "parts"), built("trial", "page")].concat());
    println!("\nOpen {address}/parts.html and then {address}/page.html");
    while let Ok(said) = hear.recv_timeout(std::time::Duration::from_secs(3600)) {
        if said["quiet"] != true {
            println!("{said}");
        }
    }
}
