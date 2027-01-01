//! The rules for the browser part below `web/`. They read files as text, so they need no Node.
//!
//! Comments are read too. A check that knows what a comment is can be fooled about where one ends, and then it would
//! pass over the code behind it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::{Finding, notes};

/// What each folder below `web/` may use: folders of ours, then packages. This is the one home of these rules.
/// `""` stands for the files directly in `web/`, which set up the tools.
const MAY_USE: &[(&str, &[&str], &[&str])] = &[
    ("client", &[], &[]),
    ("views", &["client/shapes"], &[]),
    ("design", &[], &["react", "react-dom", "@base-ui/react"]),
    ("app", &["client", "views", "design"], &["react", "react-dom"]),
    // Only builders see these two.
    ("sample", &["design"], &["react", "react-dom"]),
    ("trial", &[], &["react", "react-dom", "@base-ui/react", "@tiptap/core", "@tiptap/pm"]),
    ("", &["design/rem"], &["vite", "vitest", "@vitejs/plugin-react"]),
];
const EDITOR: &str = "app/page/editor/";
const FOR_THE_EDITOR: &[&str] = &["@tiptap/core", "@tiptap/pm"];
/// Only here, and what is here runs in a closed frame: see the note D-a-pdf-stands-in-a-closed-frame.
const PDF: &str = "app/pdf/";
const FOR_THE_PDF: &[&str] = &["pdfjs-dist"];
/// Every folder may use this in a file that ends with `.test.ts` or `.test.tsx`.
const FOR_TESTS: &str = "vitest";
/// A test may read a file of the app where it stands, as the canvas style test reads its CSS. No test is built, so
/// nothing of Node comes into the app.
const READS_IN_TEST: &str = "node:fs";

/// Only this file asks the server.
const ASKS: &str = "client/wire";
/// Only this file keeps something in the browser.
const KEEPS: &str = "client/kept";

const LIST: &str = "web/packages.json";
const RULES: &str = "pnpm-workspace.yaml";
const HELD: &[(&str, &str)] = &[
    (
        "verifyDepsBeforeRun: false",
        "without it `pnpm exec openspec` downloads the packages of `web` by itself",
    ),
    ("minimumReleaseAge: 10080", "a harmful version is mostly found in its first seven days"),
];
/// The owner allowed BSD-2-Clause on 30 December 2026, for `openjpeg.wasm`, which draws the JPEG 2000 pictures of a PDF.
const IN_THE_APP: &[&str] = &["Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "ISC", "MIT"];
/// A tool that we only run may also have this one. It asks for the source from whoever passes the tool on.
const FOR_BUILDERS: &[&str] = &["MPL-2.0"];

/// Another kind of file could hold code that no rule here reads.
const OTHER_CODE: &[&str] = &["js", "jsx", "mjs", "cjs", "mts", "cts", "vue", "svelte"];

/// Words that turn text into markup or into code. The browser refuses most of them on our pages, but only when they run.
const MARKUP: &[&str] = &[
    "innerHTML",
    "outerHTML",
    "insertAdjacentHTML",
    "dangerouslySetInnerHTML",
    "DOMParser",
    "createContextualFragment",
    "setHTMLUnsafe",
    "parseHTMLUnsafe",
    "srcDoc",
    "srcdoc",
    "trustedTypes",
    "eval",
    "Function (",
    "document . write",
    "document . writeln",
];
const KEEPING: &[&str] = &[
    "localStorage",
    "sessionStorage",
    "indexedDB",
    "document . cookie",
    "caches . open",
    "caches . match",
    "navigator . storage",
    "serviceWorker",
];
const ASKING: &[&str] = &["fetch", "XMLHttpRequest", "EventSource", "WebSocket", "sendBeacon"];
/// Here one method may have the name `fetch`. PDF.js calls it to get a part that a file needs, and the method asks the app
/// for it through the closed channel. A call still fails, also in here. The owner allowed exactly this on 30 December 2026.
const HANDS_PARTS: &str = "web/app/pdf/inside.ts";
const CLASSES: &[&str] = &["getElementsByClassName", "classList", ". className"];

/// One file below `web/`.
struct Source {
    /// From the root of the repository.
    at: String,
    /// From `web/`.
    path: String,
    text: String,
}

impl Source {
    fn finding(&self, at: usize, problem: impl Into<String>, fix: &str) -> Finding {
        let line = self.text[..at].matches('\n').count() + 1;
        Finding::new(format!("{}:{line}", self.at), problem, fix)
    }

    fn kind(&self) -> &str {
        self.path.rsplit_once('.').map_or("", |(_, kind)| kind)
    }

    fn folder(&self) -> &str {
        self.path.split_once('/').map_or("", |(folder, _)| folder)
    }

    fn is_test(&self) -> bool {
        self.path.ends_with(".test.ts") || self.path.ends_with(".test.tsx")
    }

    /// Whether it is this file, or the test of it.
    fn is(&self, name: &str) -> bool {
        [".ts", ".test.ts"].iter().any(|end| self.path.strip_suffix(end) == Some(name))
    }
}

/// The files below `web/`, without the packages that are installed there.
fn sources(root: &Path) -> io::Result<Vec<Source>> {
    let web = root.join("web");
    let (mut folders, mut files) = (vec![web.clone()], Vec::new());
    while let Some(folder) = folders.pop() {
        folders.extend(notes::folders(&folder)?.into_iter().filter(|inner| !inner.ends_with("node_modules")));
        files.extend(notes::plain_files(&folder)?);
    }
    files.sort();
    let read = |file: PathBuf| {
        let (at, path) = (notes::relative(root, &file), notes::relative(&web, &file));
        let kind = path.rsplit_once('.').map_or("", |(_, kind)| kind);
        let is_code = ["ts", "tsx", "css", "html"].contains(&kind);
        if !is_code && !OTHER_CODE.contains(&kind) {
            return Ok(None);
        }
        let text = if is_code { fs::read_to_string(&file)? } else { String::new() };
        Ok(Some(Source { at, path, text }))
    };
    files.into_iter().filter_map(|file| read(file).transpose()).collect()
}

/// The tests below `web/`.
pub fn tests(root: &Path) -> io::Result<Vec<String>> {
    Ok(sources(root)?.into_iter().filter(Source::is_test).map(|source| source.text).collect())
}

// ---- Who uses whom ----

pub fn direction(root: &Path) -> io::Result<Vec<Finding>> {
    Ok(sources(root)?.iter().flat_map(wrong_uses).collect())
}

fn wrong_uses(source: &Source) -> Vec<Finding> {
    if OTHER_CODE.contains(&source.kind()) {
        let fix = "write it in TypeScript, as `.ts` or `.tsx`, so that the rules reach it";
        return vec![source.finding(0, "no rule reads this kind of file", fix)];
    }
    let folder = source.folder();
    let Some((_, ours, packages)) = MAY_USE.iter().find(|(name, _, _)| *name == folder) else {
        let fix = "move the file to `client`, `views`, `design` or `app`; a new folder needs a line in MAY_USE in \
                   xtask/src/web.rs and a decision note";
        return vec![source.finding(0, format!("the folder `{folder}` has no rule"), fix)];
    };
    let judge = |(at, used): (usize, Result<&str, &str>)| {
        let used = match used {
            Ok(used) => used.split(['?', '#']).next().filter(|path| !path.is_empty()).unwrap_or(used),
            Err(what) => {
                let fix = "name the file or the package as plain text in quotes";
                return Some(source.finding(at, format!("`{what}` cannot be read by this check"), fix));
            }
        };
        let problem = if used.starts_with('.') {
            wrong_file(source, ours, used)
        } else {
            wrong_package(source, packages, used)
        };
        problem.map(|(problem, fix)| source.finding(at, problem, fix))
    };
    imports(&source.text).into_iter().filter_map(judge).collect()
}

fn wrong_package(source: &Source, packages: &[&str], used: &str) -> Option<(String, &'static str)> {
    let parts = if used.starts_with('@') { 2 } else { 1 };
    let name = used.splitn(parts + 1, '/').take(parts).collect::<Vec<_>>().join("/");
    let is_fine = packages.contains(&&*name)
        || (source.path.starts_with(EDITOR) && FOR_THE_EDITOR.contains(&&*name))
        || (source.path.starts_with(PDF) && FOR_THE_PDF.contains(&&*name))
        || (source.is_test() && (name == FOR_TESTS || name == READS_IN_TEST));
    let fix = "do it in a folder that may use it, and pass the result in; widening MAY_USE in xtask/src/web.rs needs a \
               decision note";
    (!is_fine).then(|| (format!("it may not use the package `{name}`"), fix))
}

fn wrong_file(source: &Source, ours: &[&str], used: &str) -> Option<(String, &'static str)> {
    let mut path: Vec<&str> = source.path.split('/').collect();
    path.pop();
    for part in used.split('/') {
        match part {
            "" | "." => {}
            ".." if path.pop().is_none() => {
                return Some((
                    format!("`{used}` is outside of `web`"),
                    "ask the server for it, or let `cargo xtask` write it into `web`",
                ));
            }
            ".." => {}
            part => path.push(part),
        }
    }
    let target = path.join("/");
    let (folder, own) = (path.first().copied().unwrap_or_default(), source.folder());
    if folder == own || (own.is_empty() && path.len() == 1) {
        let mut mine = source.path.split('/').skip(1);
        let feature = mine.next().filter(|_| mine.next().is_some());
        let is_front =
            path.len() < 3 || (path.len() == 3 && ["index", "index.ts", "index.tsx"].contains(&path[2]));
        if own != "app" || is_front || feature == path.get(1).copied() {
            return None;
        }
        let fix = "use what the front file of that feature, `index.ts`, gives; if both need it, move it to `design` or \
                   `views`";
        return Some((format!("it reaches into another feature, to `{target}`"), fix));
    }
    let is_below = |rule: &&str| {
        target.strip_prefix(*rule).is_some_and(|rest| rest.is_empty() || rest.starts_with(['/', '.']))
    };
    if ours.iter().any(is_below) {
        return None;
    }
    let is_part = ours.iter().any(|rule| rule.starts_with(&format!("{folder}/")));
    let shown = if is_part { &target } else { folder };
    let fix = "`app` uses `client`, `views` and `design`, `views` uses only `client/shapes`, and nothing goes the other \
               way: pass it in from `app`";
    Some((format!("`{own}` may not use `{shown}`"), fix))
}

/// What a file uses, with the place in the text. `Err` is an import whose name is worked out.
fn imports(text: &str) -> Vec<(usize, Result<&str, &str>)> {
    let mut found = Vec::new();
    for at in places(text, "from") {
        // A hyphenated name such as `canvas-from` ends in `from`; the keyword never follows a hyphen.
        if text.as_bytes()[..at].last() == Some(&b'-') {
            continue;
        }
        let rest = after_gap(&text[at + 4..]);
        // After `from` the language allows no backtick. If a colon follows, this is the name of a field: `"from": 1`.
        let is_name = |name: &&str| !rest.starts_with('`') && !name.trim_start().starts_with(':');
        if let Some(name) = quoted(rest).map(|(name, _)| name).filter(is_name) {
            found.push((at, Ok(name)));
        }
    }
    for (word, needs_bracket) in [("import", false), ("require", true)] {
        for at in places(text, word) {
            let rest = after_gap(&text[at + word.len()..]);
            if let Some(inside) = rest.strip_prefix('(') {
                let name = quoted(after_gap(inside)).filter(|(name, _)| !name.contains("${"));
                found.push((at, name.map(|(name, _)| name).ok_or(word)));
            } else if !needs_bracket && let Some((name, _)) = quoted(rest) {
                found.push((at, Ok(name)));
            }
        }
    }
    found.extend(places(text, "import . meta . glob").into_iter().map(|at| (at, Err("import.meta.glob"))));
    for (at, _) in text.match_indices("<reference") {
        let line = text[at..].lines().next().unwrap_or_default();
        for kind in ["types=", "path="] {
            let name = line.split_once(kind).and_then(|(_, rest)| quoted(rest));
            found.extend(name.map(|(name, _)| (at, Ok(name))));
        }
    }
    found.sort_by_key(|(at, _)| *at);
    found
}

// ---- Words that are not for everyone ----

pub fn words(root: &Path) -> io::Result<Vec<Finding>> {
    Ok(sources(root)?.iter().flat_map(wrong_words).collect())
}

fn wrong_words(source: &Source) -> Vec<Finding> {
    let text = &source.text;
    let mut found = Vec::new();
    let mut refuse = |words: &[&str], why: &str, fix: &str| {
        for word in words {
            for at in places(text, word) {
                found.push((at, format!("`{}` {why}", word.replace(' ', "")), fix.to_owned()));
            }
        }
    };
    refuse(
        MARKUP,
        "makes markup or code from text, and that text may be from anyone",
        "make elements and give them the text; write round the word in a comment",
    );
    refuse(
        CLASSES,
        "asks how something looks",
        "keep what the program has to know as a value, and give `className` only when drawing",
    );
    if !source.is(KEEPS) {
        refuse(
            KEEPING,
            "keeps something in the browser",
            "no page and no typed word may stay on a shared computer; a choice of the look goes through \
             web/client/kept.ts",
        );
    }
    if !source.is(ASKS) {
        refuse(
            ASKING,
            "asks the server",
            "ask through `client`; only web/client/wire.ts speaks to the server",
        );
    }
    if source.at == HANDS_PARTS {
        // Only a method can have both words on one line. A call after `async` would stand on the next one.
        found.retain(|(at, _, _)| !(text[*at..].starts_with("fetch(") && text[..*at].ends_with(" async ")));
    }
    for word in ["querySelectorAll", "querySelector", "closest", "matches"] {
        let always = word.starts_with("query");
        for at in places(text, word) {
            let is_asked = always || text[..at].trim_end().ends_with('.');
            if is_asked && names_a_class(&text[at + word.len()..]).unwrap_or(always) {
                let problem = format!("`{word}` may look for a class");
                let fix = "keep the element in a `ref`, or ask for an id, a role or a name written in quotes";
                found.push((at, problem, fix.to_owned()));
            }
        }
    }
    for (at, _) in text.match_indices("url(").filter(|_| source.kind() == "css") {
        let address = text[at + 4..].trim_start().trim_start_matches(['"', '\'']);
        if address.starts_with("http") || address.starts_with("//") {
            let fix = "put the file into `web/design`: no page loads anything from elsewhere";
            found.push((at, "it loads something from another address".into(), fix.to_owned()));
        }
    }
    found.sort_by_key(|(at, _, _)| *at);
    found.into_iter().map(|(at, problem, fix)| source.finding(at, problem, &fix)).collect()
}

/// Where the names of these events may stand, and why it is no key of a command.
const HEARS_KEYS: &[(&str, &str)] = &[
    ("app/keys.ts", "it is the one that hears them"),
    ("app/page/marks.ts", "it opens a comment from inside a text, before the editor uses the key"),
    ("app/page/comments.tsx", "it looks which words are chosen after any key"),
    ("app/page/first-keys.ts", "it keeps the letters that are typed before a new page is there"),
    ("app/heights.ts", "any key says that a person took over, whichever it is"),
    ("app/page/aim.ts", "any key says that a person took over, whichever it is"),
    // Presenting shows one frame over the page and leaves the editor behind; next, previous and exit are its keys.
    ("app/canvas/present.tsx", "it hears the arrows and Escape while a frame is presented"),
];

/// One place hears the keys of the whole page. The others would not know when someone writes or has a menu open.
pub fn keys(root: &Path) -> io::Result<Vec<Finding>> {
    Ok(sources(root)?.iter().flat_map(wrong_keys).collect())
}

fn wrong_keys(source: &Source) -> Vec<Finding> {
    let is_ours = ["app", "design", "client", "views"].contains(&source.folder()) && !source.is_test();
    if !is_ours || HEARS_KEYS.iter().any(|(file, _)| *file == source.path) {
        return Vec::new();
    }
    let events = ["keydown", "keyup", "keypress", "onkeydown", "onkeyup", "onkeypress"];
    let mut found: Vec<_> = events
        .iter()
        .flat_map(|word| places(&source.text, word).into_iter().map(move |at| (at, word)))
        .collect();
    found.sort_unstable();
    let finding = |(at, word)| {
        source.finding(
            at,
            format!("`{word}` hears the keys of the whole page"),
            "name the command in web/app/commands.json and say with `useCommands` what it does; an element takes \
             `onKeyDown`; if neither can be, add the file with its reason to `HEARS_KEYS` in xtask/src/web.rs",
        )
    };
    found.into_iter().map(finding).collect()
}

/// What only the hand can press, by a part of its tag, and the way that goes there with keys.
const HAND_ONLY: &[(&str, &str, &str)] = &[
    (
        "app/at-names.tsx",
        "role=\"option\"",
        "the arrows go through the names while one writes, and Enter takes one",
    ),
    ("app/files/shown.tsx", "<td", "the arrows go through the cells of the sheet"),
    ("app/frame/frame.tsx", "className=\"beside\"", "Escape closes the list that lies above the page"),
    ("app/page/editor/grip.tsx", "id=\"add\"", "the button below the text, and `/` in a new line"),
    ("app/page/editor/grip.tsx", "id=\"drag\"", "Alt and Enter opens the menu of a part"),
    ("app/page/editor/menu.tsx", "role=\"menuitem\"", "the arrows go through the menu"),
    ("app/page/editor/menu.tsx", "role=\"option\"", "the arrows go through the list while one writes"),
    ("app/page/panel.tsx", "<a key={key} href={href}", "the lists below the drawing have the same links"),
    // Double-click opens a card with the pointer; a chosen card also has an Open button in the selected element panel,
    // which the outline reaches with Tab and Enter.
    (
        "app/canvas/surface.tsx",
        "onDoubleClick={() => onOpenCard",
        "a selected card opens from the selected element panel with a button the outline reaches with keys",
    ),
];

/// Whatever takes a click is reached with Tab, or stands in [`HAND_ONLY`] with its way.
pub fn hands(root: &Path) -> io::Result<Vec<Finding>> {
    Ok(sources(root)?.iter().flat_map(only_hands).collect())
}

fn only_hands(source: &Source) -> Vec<Finding> {
    if !["app", "design", "views"].contains(&source.folder()) || source.kind() != "tsx" || source.is_test() {
        return Vec::new();
    }
    // The browser goes to these with Tab, unless something keeps it from that.
    let by_itself = ["a", "button", "input", "label", "option", "select", "summary", "textarea"];
    let takes = |tag: &str, all: &[&str]| all.iter().any(|event| !places(tag, event).is_empty());
    let is_missed = |(_, name, tag): &(usize, &str, &str)| {
        let is_reached = by_itself.contains(name) && !tag.contains("tabIndex={-1}");
        // A press that only keeps the keyboard where it is does nothing by itself.
        let presses: &[&str] = if by_itself.contains(name) {
            &["onClick", "onDoubleClick", "onPointerDown", "onMouseDown"]
        } else {
            &["onClick", "onDoubleClick"]
        };
        let is_known = HAND_ONLY.iter().any(|(file, part, _)| *file == source.path && tag.contains(part));
        !is_reached && !tag.contains("tabIndex={0}") && takes(tag, presses) && !is_known
    };
    let finding = |(at, name, _): (usize, &str, &str)| {
        source.finding(
            at,
            format!("only the hand can press this `{name}`"),
            "make it a button or a link that Tab reaches; if there is another way with keys, name it in \
             `HAND_ONLY` in xtask/src/web.rs",
        )
    };
    tags(&source.text).into_iter().filter(is_missed).map(finding).collect()
}

/// The tags of the elements of a page, each with where it begins, its name and all of it up to its end.
fn tags(text: &str) -> Vec<(usize, &str, &str)> {
    let read = |(at, _): (usize, &str)| {
        // After a name it is a type, as in `useRef<symbol>(…)`.
        if text.as_bytes()[..at].last().copied().is_some_and(is_name) {
            return None;
        }
        let rest = &text[at + 1..];
        let name = &rest[..rest.find(|sign: char| !sign.is_ascii_lowercase() && !sign.is_ascii_digit())?];
        let (mut depth, mut inside) = (0_usize, None);
        for (end, sign) in rest.char_indices() {
            match (inside, sign) {
                (Some(quote), _) if quote == sign => inside = None,
                (Some(_), _) => {}
                (None, '"' | '\'' | '`') => inside = Some(sign),
                (None, '{') => depth += 1,
                (None, '}') => depth = depth.checked_sub(1)?,
                (None, '>') if depth == 0 => return Some((at, name, &text[at..=at + 1 + end])),
                _ => {}
            }
        }
        None
    };
    text.match_indices('<').filter_map(read).filter(|(_, name, _)| !name.is_empty()).collect()
}

/// Whether what a call asks for has a class, or cannot be read. `None` if this is no call.
fn names_a_class(rest: &str) -> Option<bool> {
    let rest = rest.trim_start();
    let rest = if rest.starts_with('<') { rest.split_once('>')?.1.trim_start() } else { rest };
    let inside = after_gap(rest.strip_prefix("?.").unwrap_or(rest).strip_prefix('(')?);
    let Some((asked, rest)) = quoted(inside) else { return Some(true) };
    let is_whole = after_gap(rest).starts_with([')', ',']);
    Some(!is_whole || asked.contains("${") || asked.contains('.') || asked.contains("class"))
}

// ---- Reading text ----

const fn is_name(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'$'
}

/// Where these words stand as whole words. Between two of them there may be space, as in `document . write`.
fn places(text: &str, words: &str) -> Vec<usize> {
    let mut parts = words.split(' ');
    let first = parts.next().unwrap_or_default();
    let is_word = |part: &str| part.bytes().all(is_name);
    let ends = |rest: &str, part: &str| !is_word(part) || !rest.bytes().next().is_some_and(is_name);
    let stands = |at: &usize| {
        let before = text.as_bytes()[..*at].last().copied().is_some_and(is_name);
        let mut rest = &text[at + first.len()..];
        if (before && is_word(first)) || !ends(rest, first) {
            return false;
        }
        for part in parts.clone() {
            rest = rest.trim_start();
            rest = rest.strip_prefix('?').filter(|_| part == ".").unwrap_or(rest);
            match rest.strip_prefix(part) {
                Some(after) if ends(after, part) => rest = after,
                _ => return false,
            }
        }
        true
    };
    text.match_indices(first).map(|(at, _)| at).filter(stands).collect()
}

/// Without the space and the comments that begin it.
fn after_gap(mut text: &str) -> &str {
    loop {
        text = text.trim_start();
        let after = match (text.strip_prefix("/*"), text.strip_prefix("//")) {
            (Some(rest), _) => rest.split_once("*/").map(|(_, after)| after),
            (_, Some(rest)) => rest.split_once('\n').map(|(_, after)| after),
            _ => None,
        };
        match after {
            Some(after) => text = after,
            None => return text,
        }
    }
}

/// The text in quotes that this begins with, and what comes after it.
fn quoted(text: &str) -> Option<(&str, &str)> {
    let mark = text.chars().next().filter(|mark| ['"', '\'', '`'].contains(mark))?;
    text[1..].split_once(mark)
}

// ---- Packages ----

struct Allowed {
    licence: String,
    /// Files of others that come along inside of the package, each with its own licence.
    parts: Vec<(String, String)>,
    in_app: bool,
    has_reason: bool,
}

/// A package with its version.
type Exact = (String, String);
/// Whether each package is in the app, and who brings it.
type Used = BTreeMap<Exact, (bool, String)>;

pub fn packages(root: &Path) -> io::Result<Vec<Finding>> {
    let own = root.join("web/package.json");
    if !own.exists() {
        return Ok(Vec::new());
    }
    let one = |at: &str, problem: String, fix: &str| Ok(vec![Finding::new(at, problem, fix)]);
    let own: Value = match serde_json::from_str(&fs::read_to_string(own)?) {
        Ok(own) => own,
        Err(error) => return one("web/package.json", error.to_string(), "mend the file"),
    };
    let list = if root.join(LIST).exists() { fs::read_to_string(root.join(LIST))? } else { String::new() };
    let Some(list) = read_list(&list) else {
        let fix = "write a list, each with `name`, `version`, `licence`, `in` as `app` or `builders`, and `why` for one \
                   that we chose";
        return one(LIST, "the list of packages cannot be read".into(), fix);
    };
    let lock = root.join("pnpm-lock.yaml");
    let lock = if lock.exists() { fs::read_to_string(lock)? } else { String::new() };
    let Some(lock) = Lock::read(&lock) else {
        let fix = "run `pnpm install`; if pnpm writes the lock in another way now, teach xtask/src/web.rs to read it";
        return one("pnpm-lock.yaml", "it does not say what `web` uses".into(), fix);
    };
    let rules = root.join(RULES);
    let rules = if rules.exists() { fs::read_to_string(rules)? } else { String::new() };
    Ok(judge_packages(&own, &list, &lock).into_iter().chain(judge_rules(&rules)).collect())
}

/// Each line that keeps pnpm from bringing something in that nobody asked for.
fn judge_rules(rules: &str) -> Vec<Finding> {
    let judge = |(line, why): &(&str, &str)| {
        let is_there = rules.lines().any(|one| one.trim_end() == *line);
        (!is_there).then(|| Finding::new(RULES, format!("`{line}` is missing: {why}"), "put the line back"))
    };
    HELD.iter().filter_map(judge).collect()
}

fn judge_packages(own: &Value, list: &BTreeMap<Exact, Allowed>, lock: &Lock) -> Vec<Finding> {
    let mut found = Vec::new();
    let mut chosen = BTreeSet::new();
    for kind in ["dependencies", "devDependencies", "optionalDependencies", "peerDependencies"] {
        for (name, version) in own[kind].as_object().into_iter().flatten() {
            chosen.insert(&**name);
            let version = version.as_str().unwrap_or_default();
            if !is_exact(version) {
                let fix = "write one version, such as `1.2.0`, so that nothing newer comes by itself";
                found.push(Finding::new(
                    "web/package.json",
                    format!("`{name}` has the version `{version}`"),
                    fix,
                ));
            }
            if !lock.chosen.iter().any(|one| one.name == *name) {
                let fix = "run `pnpm install`, and look at what it brings";
                found.push(Finding::new(
                    "pnpm-lock.yaml",
                    format!("`{name}` is not in the lock for `web`"),
                    fix,
                ));
            }
        }
    }
    let (used, lost) = lock.follow();
    found.extend(lost.into_iter().map(|(what, by)| {
        let fix = "take a version from the registry, and run `pnpm install`; if the lock is right, teach \
                   xtask/src/web.rs to read it";
        Finding::new(
            "pnpm-lock.yaml",
            format!("`{what}`, which {by} brings, is no package of this lock"),
            fix,
        )
    }));
    for ((name, version), (in_app, by)) in &used {
        let Some(allowed) = list.get(&(name.clone(), version.clone())) else {
            let fix = "leave it out, or ask the owner, and then add it to web/packages.json with its licence";
            found.push(Finding::new(
                LIST,
                format!("`{name}` {version} is not on the list. {by} brings it"),
                fix,
            ));
            continue;
        };
        if *in_app != allowed.in_app {
            let place = if *in_app { "is in the app" } else { "is only for builders" };
            let fix =
                "say so in `in`, after a look at its licence: what is in the app is passed on to everyone";
            found.push(Finding::new(
                LIST,
                format!("`{name}` {version} {place}, and the list says otherwise"),
                fix,
            ));
        } else if !IN_THE_APP.contains(&&*allowed.licence)
            && (*in_app || !FOR_BUILDERS.contains(&&*allowed.licence))
        {
            let fix = "leave it out; another licence needs the owner, and then a line in xtask/src/web.rs";
            let problem =
                format!("`{name}` {version} has the licence {}, which is not allowed here", allowed.licence);
            found.push(Finding::new(LIST, problem, fix));
        }
        for (file, licence) in &allowed.parts {
            if !licence.split(" AND ").all(|one| IN_THE_APP.contains(&one)) {
                let fix = "leave this file out; another licence needs the owner, and then a line in xtask/src/web.rs";
                let problem = format!(
                    "`{file}` in `{name}` {version} has the licence {licence}, which is not allowed here"
                );
                found.push(Finding::new(LIST, problem, fix));
            }
        }
        if chosen.contains(&**name) && !allowed.has_reason {
            let fix = "say in `why` what we need it for";
            found.push(Finding::new(LIST, format!("`{name}` was chosen by us and has no reason"), fix));
        }
    }
    for (name, version) in list.keys().filter(|exact| !used.contains_key(*exact)) {
        let fix = "take it off the list";
        found.push(Finding::new(LIST, format!("nothing uses `{name}` {version}"), fix));
    }
    found
}

fn is_exact(version: &str) -> bool {
    let (numbers, rest) = version.split_once('-').unwrap_or((version, "0"));
    let is_number = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    numbers.split('.').count() == 3
        && numbers.split('.').all(is_number)
        && !rest.is_empty()
        && rest.bytes().all(|byte| byte.is_ascii_alphanumeric() || b".-".contains(&byte))
}

fn read_list(text: &str) -> Option<BTreeMap<Exact, Allowed>> {
    let list: Value = serde_json::from_str(text).ok()?;
    let read = |one: &Value| {
        let text = |name: &str| one[name].as_str().map(str::to_owned);
        let in_app = match one["in"].as_str()? {
            "app" => true,
            "builders" => false,
            _ => return None,
        };
        let has_reason = one["why"].as_str().is_some_and(|why| !why.trim().is_empty());
        let part = |part: &Value| {
            let has_texts = part["texts"].as_array().is_some_and(|texts| !texts.is_empty());
            let text = |name: &str| part[name].as_str().map(str::to_owned);
            has_texts.then_some((text("file")?, text("licence")?))
        };
        let parts = one["parts"].as_array().map_or(Some(Vec::new()), |all| all.iter().map(part).collect())?;
        Some((
            (text("name")?, text("version")?),
            Allowed { licence: text("licence")?, parts, in_app, has_reason },
        ))
    };
    list.as_array()?.iter().map(read).collect()
}

/// One line of the lock that names a package.
struct Named {
    name: String,
    /// As the lock writes it, such as `1.2.0(react@19.3.1)`.
    version: String,
    in_app: bool,
}

/// What pnpm wrote down for `web`.
struct Lock {
    chosen: Vec<Named>,
    /// What each package brings.
    brings: BTreeMap<String, Vec<(String, String)>>,
}

impl Lock {
    /// The file can have two documents. The first is about pnpm itself.
    fn read(text: &str) -> Option<Self> {
        let (mut chosen, mut brings) = (Vec::new(), BTreeMap::<_, Vec<_>>::new());
        // The keys above the line, one for each step of two spaces.
        let mut above: Vec<String> = Vec::new();
        for line in text.lines() {
            let words = line.trim_start();
            if words.is_empty() || words.starts_with('#') {
                continue;
            }
            let depth = (line.len() - words.len()) / 2;
            let Some((key, value)) = entry(words) else { continue };
            above.truncate(depth);
            above.push(key.to_owned());
            let path: Vec<&str> = above.iter().map(String::as_str).collect();
            match path[..] {
                ["importers", "web", kind, name, "version"] => {
                    let (name, version) = (name.to_owned(), value.to_owned());
                    chosen.push(Named { name, version, in_app: kind != "devDependencies" });
                }
                ["snapshots", package] => {
                    brings.entry(package.to_owned()).or_default();
                }
                ["snapshots", package, "dependencies" | "optionalDependencies", name] => {
                    brings.entry(package.to_owned()).or_default().push((name.to_owned(), value.to_owned()));
                }
                _ => {}
            }
        }
        (!chosen.is_empty()).then_some(Self { chosen, brings })
    }

    /// Every package that `web` gets, whether it is in the app, and who brings it. Then what could not be found.
    fn follow(&self) -> (Used, BTreeSet<(String, String)>) {
        let (mut used, mut lost, mut seen) = (BTreeMap::new(), BTreeSet::new(), BTreeSet::new());
        for in_app in [true, false] {
            let own = "web/package.json".to_owned();
            let first = self.chosen.iter().filter(|one| one.in_app == in_app);
            let mut next: Vec<_> = first.map(|one| (&*one.name, &*one.version, own.clone())).collect();
            while let Some((name, version, by)) = next.pop() {
                let plain = version.split('(').next().unwrap_or_default();
                // A package under another name stands there with its own one.
                let key = if plain.contains('@') { version.to_owned() } else { format!("{name}@{version}") };
                let Some(brings) = self.brings.get(&key) else {
                    lost.insert((if plain.contains(':') { version.to_owned() } else { key }, by));
                    continue;
                };
                if !seen.insert(key.clone()) {
                    continue;
                }
                let whole = key.split('(').next().unwrap_or_default();
                let (name, version) = whole.rsplit_once('@').unwrap_or((whole, ""));
                used.entry((name.to_owned(), version.to_owned())).or_insert((in_app, by));
                next.extend(
                    brings.iter().map(|(inner, version)| (&**inner, &**version, format!("`{name}`"))),
                );
            }
        }
        (used, lost)
    }
}

/// `'@a/b': 1.2.0` as its two sides.
fn entry(line: &str) -> Option<(&str, &str)> {
    let (key, rest) = match line.strip_prefix('\'') {
        Some(rest) => rest.split_once('\'')?,
        None => {
            let end = line.find(": ").or_else(|| line.ends_with(':').then(|| line.len() - 1))?;
            line.split_at(end)
        }
    };
    Some((key, rest.strip_prefix(':')?.trim().trim_matches('\'')))
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::*;

    type Check = fn(&Path) -> io::Result<Vec<Finding>>;

    /// What a check finds in an invented repository, as `place: problem`.
    fn found(check: Check, files: &[(&str, &str)]) -> Vec<String> {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let name = format!("factkeep-web-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
        let root = std::env::temp_dir().join(name);
        for (file, text) in files {
            let file = root.join(file);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
        let found = check(&root);
        fs::remove_dir_all(&root).unwrap();
        found.unwrap().into_iter().map(|finding| format!("{}: {}", finding.at, finding.problem)).collect()
    }

    #[track_caller]
    fn passes(check: Check, file: &str, text: &str) {
        assert_eq!(found(check, &[(file, text)]), [""; 0], "{file} with {text}");
    }

    /// It must fail once, and name the file, the line and this word.
    #[track_caller]
    fn fails(check: Check, file: &str, line: usize, text: &str, word: &str) {
        let found = found(check, &[(file, text)]);
        assert_eq!(found.len(), 1, "{file} with {text}: {found:?}");
        assert!(found[0].starts_with(&format!("{file}:{line}: ")), "{found:?}");
        assert!(found[0].contains(word), "{found:?}");
    }

    #[test]
    fn a_field_or_a_comment_with_the_word_from_is_no_import() {
        passes(direction, "web/client/a.ts", "const a = { \"from\": 1, \"by\": \"ana\" };");
        passes(direction, "web/client/a.ts", "const a = {\"from\":\"x\"};");
        passes(direction, "web/client/a.ts", "/** One line, from `from` to `version`. */");
        passes(
            direction,
            "web/app/canvas/handoff.tsx",
            "<section className=\"canvas-from\" aria-label={isPlan ? \"Plan\" : \"From the canvas\"}>",
        );
        fails(direction, "web/client/a.ts", 1, "export * as \"x\"from\"react\";", "`react`");
        fails(direction, "web/client/a.ts", 1, "export { a }from'react';", "`react`");
        fails(direction, "web/client/a.ts", 1, "const a = import(`react`);", "`react`");
    }

    /// Scenario: web-build: A wrong import
    #[test]
    fn each_folder_uses_only_what_it_may() {
        passes(direction, "web/client/records.ts", "import { ask } from \"./wire\";");
        fails(direction, "web/client/records.ts", 2, "\nimport { useState } from \"react\";", "`react`");
        fails(direction, "web/client/records.ts", 1, "import { sorted } from \"../views/order\";", "`views`");

        passes(direction, "web/views/order.ts", "import type { Page } from \"../client/shapes\";");
        passes(direction, "web/views/order.ts", "import type { Page } from \"../client/shapes/page.ts\";");
        fails(
            direction,
            "web/views/order.ts",
            1,
            "import { store } from \"../client/records\";",
            "`client/records`",
        );
        fails(
            direction,
            "web/views/order.ts",
            1,
            "import { a } from \"../client/shapes-of-old\";",
            "`client/shapes-of-old`",
        );

        passes(
            direction,
            "web/design/menu.tsx",
            "import { Menu } from '@base-ui/react/menu';\nimport \"./menu.css\";",
        );
        fails(direction, "web/design/menu.tsx", 1, "import { page } from \"../client/records\";", "`client`");
        fails(
            direction,
            "web/design/menu.tsx",
            1,
            "import { Editor } from \"@tiptap/core\";",
            "`@tiptap/core`",
        );
        fails(direction, "web/design/menu.css", 1, "@import \"../app/page/page.css\";", "`app`");

        passes(
            direction,
            "web/app/today/index.tsx",
            "import { row } from \"../../design/row\";\nimport { useMemo } from \"react\";",
        );
        fails(
            direction,
            "web/app/today/index.tsx",
            1,
            "import { Menu } from \"@base-ui/react\";",
            "`@base-ui/react`",
        );
        fails(direction, "web/app/today/index.tsx", 1, "import x from \"../../trial/x\";", "`trial`");
        fails(
            direction,
            "web/app/today/index.tsx",
            1,
            "import x from \"../../../crates/x.json\";",
            "outside of `web`",
        );
    }

    /// A test may read a file of the app with Node; the app itself may not.
    #[test]
    fn a_test_may_read_a_file_of_the_app_with_node() {
        passes(direction, "web/app/canvas/access.test.tsx", "import { readFileSync } from \"node:fs\";");
        fails(
            direction,
            "web/app/canvas/editor.tsx",
            1,
            "import { readFileSync } from \"node:fs\";",
            "`node:fs`",
        );
    }

    /// Scenario: keyboard: A click that no key can do
    #[test]
    fn whatever_takes_a_click_has_a_way_with_keys() {
        let app = "web/app/a.tsx";
        fails(hands, app, 1, "<div className=\"x\" onClick={() => a > b}>", "`div`");
        fails(hands, app, 2, "<p>\n<button tabIndex={-1} onClick={go}>", "`button`");
        fails(hands, app, 1, "<a tabIndex={-1} onPointerDown={go}>", "`a`");
        passes(hands, app, "<button type=\"button\" onClick={() => go()}>");
        passes(hands, app, "<div role=\"grid\" tabIndex={0} onClick={go}>");
        passes(
            hands,
            app,
            "<div onPointerDown={(event) => event.preventDefault()}><b onKeyDown={go}>onClick</b></div>",
        );
        passes(hands, app, "<h1 tabIndex={-1}>{name}</h1> <Row onClick={go} />");
        passes(hands, app, "const a = useRef<symbol>(null); const b = a < c;");
        passes(hands, "web/app/a.test.tsx", "<div onClick={go}>");
        passes(hands, "web/app/frame/frame.tsx", "<div className=\"beside\" onClick={hide} />");
    }

    #[test]
    fn only_one_file_hears_the_keys_of_the_whole_page() {
        let hears = "\ndocument.addEventListener(\"keydown\", hear);";
        fails(keys, "web/app/tasks/index.tsx", 2, hears, "`keydown`");
        fails(keys, "web/design/menu.tsx", 1, "const OWN = ['keyup'];", "`keyup`");
        fails(keys, "web/app/tasks/index.tsx", 1, "window.onkeydown = hear;", "`onkeydown`");
        passes(keys, "web/app/keys.ts", hears);
        passes(keys, "web/app/page/marks.ts", hears);
        // Part of a page has keys of its own, and a test may press some.
        passes(keys, "web/app/tasks/index.tsx", "<ul onKeyDown={move}>");
        passes(keys, "web/app/tasks/index.test.tsx", hears);
    }

    #[test]
    fn only_the_editor_uses_the_packages_of_the_editor() {
        let text = "import { Editor } from \"@tiptap/core\";\nimport { keymap } from \"@tiptap/pm/keymap\";";
        passes(direction, "web/app/page/editor/writing.ts", text);
        fails(direction, "web/app/page/index.tsx", 1, text.lines().next().unwrap(), "`@tiptap/core`");
    }

    #[test]
    fn only_the_view_of_a_pdf_uses_its_reader() {
        let text = "import { getDocument } from \"pdfjs-dist/build/pdf.min.mjs\";";
        passes(direction, "web/app/pdf/inside.ts", text);
        fails(direction, "web/app/thing/made.tsx", 1, text, "`pdfjs-dist`");
    }

    #[test]
    fn a_feature_uses_another_one_through_its_front_file() {
        for front in ["../people", "../people/index", "../people/index.ts", "../people/", "../routes"] {
            passes(direction, "web/app/today/row.tsx", &format!("import {{ a }} from \"{front}\";"));
        }
        passes(direction, "web/app/today/row.tsx", "import { a } from \"./parts/deep\";");
        passes(direction, "web/app/main.tsx", "import { Today } from \"./today\";");
        fails(
            direction,
            "web/app/today/row.tsx",
            1,
            "import { a } from \"../people/row\";",
            "`app/people/row`",
        );
        fails(direction, "web/app/main.tsx", 1, "import { a } from \"./today/row\";", "`app/today/row`");
        // The editor belongs to the page, and is no feature of its own.
        passes(direction, "web/app/page/index.tsx", "import { a } from \"./editor/writing\";");
    }

    #[test]
    fn every_way_to_import_counts() {
        for text in [
            "import {\n  a,\n  b,\n} from \"react\";",
            "import \"react\";",
            "export * from 'react';",
            "export { a } from\"react\";",
            "export * as \"a\"from\"react\";",
            "const a = await import(\"react\");",
            "const a = await import(`react`);",
            "const a = await import(\n\"react\");",
            "const a = import /* why */ (\"react\");",
            "import a = require(\"react\");",
            "/* it ends here */ import a from \"react\";",
            "const a = \"//\"; import(\"react\");",
            "/// <reference types=\"react\" />",
        ] {
            assert_eq!(found(direction, &[("web/client/a.ts", text)]).len(), 1, "{text}");
        }
        fails(direction, "web/client/a.ts", 1, "await import(name);", "cannot be read");
        fails(direction, "web/client/a.ts", 1, "await import(`./${name}`);", "cannot be read");
        fails(direction, "web/client/a.ts", 1, "import.meta.glob(\"../app/*\");", "import.meta.glob");
    }

    #[test]
    fn words_that_only_look_like_an_import_pass() {
        for text in [
            "const important = 1;",
            "const from = 3;",
            "// a draft from “Ana”",
            "import.meta.url;",
            "reimport(x);",
            "const a = { \"from\": 1, \"to\": \"b\" };",
        ] {
            passes(direction, "web/client/a.ts", text);
        }
    }

    #[test]
    fn tests_may_use_the_tool_for_tests_and_nothing_else_more() {
        passes(direction, "web/client/a.test.ts", "import { expect } from \"vitest\";");
        fails(direction, "web/client/a.ts", 1, "import { expect } from \"vitest\";", "`vitest`");
        fails(direction, "web/client/a.test.ts", 1, "import a from \"react\";", "`react`");
    }

    #[test]
    fn a_new_folder_and_another_kind_of_file_need_a_rule() {
        fails(direction, "web/helpers/a.ts", 1, "export const a = 1;", "`helpers`");
        for name in ["a.js", "a.jsx", "a.mjs", "a.mts", "a.vue"] {
            fails(direction, &format!("web/client/{name}"), 1, "", "kind of file");
        }
        passes(direction, "web/node_modules/react/index.js", "module.exports = {};");
        passes(direction, "web/vite.config.ts", "import react from \"@vitejs/plugin-react\";");
        passes(direction, "web/vite.config.ts", "import { inRem } from \"./design/rem.ts\";");
        fails(
            direction,
            "web/vite.config.ts",
            1,
            "import { Tile } from \"./design/tile.tsx\";",
            "`design/tile.tsx`",
        );
        assert_eq!(found(direction, &[("README.md", "")]), [""; 0], "no `web` folder yet");
    }

    /// Scenario: web-build: Someone makes markup from text
    #[test]
    fn no_file_makes_markup_looks_for_classes_or_keeps_things() {
        let app = "web/app/page/index.tsx";
        for word in [
            "innerHTML",
            "outerHTML",
            "insertAdjacentHTML",
            "dangerouslySetInnerHTML",
            "DOMParser",
            "createContextualFragment",
            "setHTMLUnsafe",
            "parseHTMLUnsafe",
            "srcDoc",
            "srcdoc",
            "trustedTypes",
            "eval",
        ] {
            fails(words, app, 2, &format!("\nx({word});"), word);
            fails(words, app, 1, &format!("x[\"{word}\"]"), word);
        }
        fails(words, app, 1, "document.write(x)", "document.write");
        fails(words, app, 1, "document . write(x)", "document.write");
        fails(words, app, 1, "new Function(x)", "Function(");
        for word in ["localStorage", "sessionStorage", "indexedDB"] {
            fails(words, app, 1, &format!("{word}.a = 1"), word);
        }
        fails(words, app, 1, "document.cookie", "document.cookie");
        fails(words, app, 1, "caches.open(x)", "caches.open");
        fails(words, app, 1, "navigator.storage", "navigator.storage");
        fails(words, app, 1, "navigator.serviceWorker", "serviceWorker");
        passes(words, "web/client/kept.ts", "localStorage.setItem(a, b)");
        passes(words, "web/client/kept.test.ts", "localStorage.clear()");
        fails(words, "web/client/kept.ts", 1, "a.innerHTML = b", "innerHTML");
        fails(words, "web/client/kept-more.ts", 1, "localStorage.a", "localStorage");

        for text in ["getElementsByClassName(a)", "a.classList", "a.className === b", "a?.className"] {
            assert_eq!(found(words, &[(app, text)]).len(), 1, "{text}");
        }
        for ask in ["querySelector", "querySelectorAll", "closest", "matches"] {
            for of in [
                "\".done\"",
                "'li.done'",
                "`.done`",
                "\"[class~=done]\"",
                "name",
                "`#${id}`",
                "\n  \".done\"",
            ] {
                assert_eq!(found(words, &[(app, &format!("a.{ask}({of})"))]).len(), 1, "{ask}({of})");
            }
            passes(words, app, &format!("a.{ask}(\"#main\")"));
            passes(words, app, &format!("a.{ask}<HTMLElement>('li, [role=\"row\"]')"));
        }
    }

    #[test]
    fn only_one_file_asks_the_server() {
        for word in ["fetch", "XMLHttpRequest", "EventSource", "WebSocket", "sendBeacon"] {
            fails(words, "web/client/news.ts", 1, &format!("{word}(a)"), word);
            passes(words, "web/client/wire.ts", &format!("{word}(a)"));
            passes(words, "web/client/wire.test.ts", &format!("{word}(a)"));
            assert_eq!(found(words, &[("web/app/client/wire.ts", &format!("{word}(a)"))]).len(), 1);
        }
    }

    #[test]
    fn one_method_may_have_the_name_that_the_pdf_reader_asks_for() {
        let method = "class Parts {\n  async fetch({ kind }: { kind: string }): Promise<Uint8Array> {}\n}";
        passes(words, "web/app/pdf/inside.ts", method);
        // It asks nobody. A call would, and a line that ends with `async` begins none of these.
        for call in [
            "fetch(a)",
            "await fetch(a)",
            "new Parts().fetch(a)",
            "this.fetch(a)",
            "async\nfetch(a)",
            "fetch(a) {",
        ] {
            let found = found(words, &[("web/app/pdf/inside.ts", call)]);
            assert!(found.len() == 1 && found[0].contains("`fetch` asks the server"), "{call}: {found:?}");
        }
        fails(words, "web/app/pdf/inside.ts", 1, "  async fetch(a = fetch(b)) {}", "`fetch` asks the server");
        fails(words, "web/app/pdf/inside.ts", 1, "const a = { b: fetch };", "`fetch` asks the server");
        fails(words, "web/app/pdf/inside.ts", 1, "new WebSocket(a)", "`WebSocket` asks the server");
        for other in [
            "web/app/pdf/index.tsx",
            "web/app/pdf/inside.tsx",
            "web/app/files/inside.ts",
            "web/app/pdf/inside/index.ts",
        ] {
            fails(words, other, 2, method, "`fetch` asks the server");
        }
    }

    #[test]
    fn styles_load_nothing_from_elsewhere() {
        let style = "web/design/menu.css";
        for text in [
            "a { background: url(https://example.com/a.png) }",
            "a { background: url( \"//example.com/a\" ) }",
        ] {
            fails(words, style, 1, text, "another address");
        }
        fails(words, style, 1, "@import url(\"http://example.com/a.css\");", "another address");
        passes(words, style, "a { background: url(\"./a.svg\") }");
    }

    #[test]
    fn ordinary_words_pass() {
        for text in [
            "refetch(a)",
            "matchMedia(a).matches",
            "<p className={row}>",
            "const { className } = props;",
            "evaluate(a)",
            "// It is written down.",
            "prefetched",
            "a.innerText",
            "const matches = 1; matches.length",
        ] {
            passes(words, "web/app/page/index.tsx", text);
        }
    }

    const PACKAGE: &str = r#"{"dependencies": {"alpha": "1.2.0"}, "devDependencies": {"tool": "3.0.1"}}"#;
    const ALLOWED: &str = r#"[
        {"name": "alpha", "version": "1.2.0", "licence": "MIT", "in": "app", "why": "It draws"},
        {"name": "@beta/one", "version": "2.0.0", "licence": "ISC", "in": "app"},
        {"name": "tool", "version": "3.0.1", "licence": "MPL-2.0", "in": "builders", "why": "It builds"}
    ]"#;
    /// Two documents in one file, as pnpm 12 writes it. The first is about pnpm itself.
    const LOCK: &str = "---
lockfileVersion: '9.0'

importers:

  .:
    packageManagerDependencies:
      pnpm:
        specifier: 12.28.0
        version: 12.28.0

snapshots:

  'pnpm@12.28.0': {}

---
lockfileVersion: '9.0'

importers:

  .:
    devDependencies:
      other:
        specifier: 9.9.9
        version: 9.9.9

  web:
    dependencies:
      alpha:
        specifier: 1.2.0
        version: 1.2.0(peer@1.0.0)
    devDependencies:
      tool:
        specifier: 3.0.1
        version: 3.0.1

packages:

  alpha@1.2.0:
    resolution: {integrity: sha512-a}

snapshots:

  '@beta/one@2.0.0': {}

  alpha@1.2.0(peer@1.0.0):
    dependencies:
      '@beta/one': 2.0.0
    transitivePeerDependencies:
      - beside

  other@9.9.9: {}

  tool@3.0.1: {}
";

    fn listed(package: &str, list: &str, lock: &str) -> Vec<String> {
        let rules: String = HELD.iter().map(|(line, _)| format!("{line}\n")).collect();
        found(
            packages,
            &[("web/package.json", package), (LIST, list), ("pnpm-lock.yaml", lock), (RULES, &rules)],
        )
    }

    /// Scenario: web-build: A package that nobody chose
    #[test]
    fn a_package_is_on_the_list_or_the_check_fails() {
        assert_eq!(listed(PACKAGE, ALLOWED, LOCK), [""; 0]);
        assert_eq!(found(packages, &[("README.md", "")]), [""; 0], "no `web` folder yet");

        let more = LOCK.replace(
            "  '@beta/one@2.0.0': {}\n",
            "  '@beta/one@2.0.0':\n    optionalDependencies:\n      stranger: 0.0.1\n\n  stranger@0.0.1: {}\n",
        );
        let found = listed(PACKAGE, ALLOWED, &more);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("`stranger` 0.0.1") && found[0].contains("`@beta/one`"), "{found:?}");

        let other_version = listed(PACKAGE, &ALLOWED.replace("2.0.0", "2.0.1"), LOCK);
        assert!(other_version.iter().any(|one| one.contains("`@beta/one` 2.0.0")), "{other_version:?}");
    }

    #[test]
    fn the_list_is_strict() {
        let one = |list: &str, word: &str| {
            let found = listed(PACKAGE, list, LOCK);
            assert!(found.len() == 1 && found[0].contains(word), "{word}: {found:?}");
        };
        one(&ALLOWED.replace("\"ISC\"", "\"GPL-3.0\""), "GPL-3.0");
        one(&ALLOWED.replace("\"ISC\"", "\"MPL-2.0\""), "MPL-2.0");
        one(&ALLOWED.replace("\"why\": \"It draws\"", "\"why\": \" \""), "no reason");
        one(&ALLOWED.replace("\"in\": \"app\"}", "\"in\": \"builders\"}"), "is in the app");
        one(
            &ALLOWED.replacen(
                '[',
                r#"[{"name": "gone", "version": "1.0.0", "licence": "MIT", "in": "app"},"#,
                1,
            ),
            "`gone`",
        );
        assert_eq!(listed(PACKAGE, "[", LOCK).len(), 1, "a list that nobody can read");
    }

    #[test]
    fn a_file_inside_of_a_package_has_its_own_licence() {
        let with = |part: &str| {
            let parts = format!("\"why\": \"It draws\", \"parts\": [{part}]");
            listed(PACKAGE, &ALLOWED.replace("\"why\": \"It draws\"", &parts), LOCK)
        };
        let part = r#"{"file": "a.wasm", "licence": "Apache-2.0 AND BSD-3-Clause", "texts": ["LICENSE_A"]}"#;
        assert_eq!(with(part), [""; 0]);
        assert_eq!(with(&part.replace("Apache-2.0 AND BSD-3-Clause", "BSD-2-Clause")), [""; 0]);
        for other in ["GPL-3.0", "Apache-2.0 AND GPL-3.0"] {
            let found = with(&part.replace("Apache-2.0 AND BSD-3-Clause", other));
            assert!(
                found.len() == 1 && found[0].contains("`a.wasm`") && found[0].contains(other),
                "{found:?}"
            );
        }
        // Without its text or its licence nobody can pass it on.
        assert_eq!(with(&part.replace("\"LICENSE_A\"", "")).len(), 1);
        assert_eq!(with(r#"{"file": "a.wasm", "texts": ["LICENSE_A"]}"#).len(), 1);
    }

    #[test]
    fn a_version_is_exact_and_comes_from_the_registry() {
        for loose in [
            "^1.2.0",
            "~1.2.0",
            "1.2",
            "latest",
            "*",
            "1.2.0 || 2.0.0",
            "npm:other@1.2.0",
            "https://example.com/a.tgz",
        ] {
            let found = listed(&PACKAGE.replace("\"1.2.0\"", &format!("\"{loose}\"")), ALLOWED, LOCK);
            assert!(found.len() == 1 && found[0].contains(loose), "{loose}: {found:?}");
        }
        assert_eq!(listed(&PACKAGE.replace("1.2.0", "1.2.0-rc.1"), ALLOWED, LOCK), [""; 0]);

        let renamed = LOCK.replace("'@beta/one': 2.0.0", "'@beta/one': evil@6.6.6") + "\n  evil@6.6.6: {}\n";
        assert!(listed(PACKAGE, ALLOWED, &renamed).iter().any(|one| one.contains("`evil` 6.6.6")));
        let elsewhere = LOCK.replace("'@beta/one': 2.0.0", "'@beta/one': https://example.com/a.tgz");
        assert!(
            listed(PACKAGE, ALLOWED, &elsewhere).iter().any(|one| one.contains("https://example.com/a.tgz"))
        );
    }

    #[test]
    fn pnpm_brings_nothing_in_by_itself() {
        let ours = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(RULES);
        let ours = fs::read_to_string(ours).unwrap();
        assert!(judge_rules(&ours).is_empty());
        for (line, _) in HELD {
            for other in
                [String::new(), format!("# {line}"), line.replace("false", "install").replace("10080", "0")]
            {
                let found = judge_rules(&ours.replace(line, &other));
                assert!(found.len() == 1 && found[0].problem.contains(line), "{other}");
            }
        }
    }

    /// The lock of this repository, as pnpm wrote it, read as if its tools were those of `web`.
    #[test]
    fn a_real_lock_can_be_read() {
        let lock =
            fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../pnpm-lock.yaml")).unwrap();
        let (_, own) = lock.rsplit_once("\n---\n").unwrap();
        let (used, lost) = Lock::read(&own.replace("\n  .:\n", "\n  web:\n")).unwrap().follow();
        assert_eq!(lost, BTreeSet::new());
        assert!(used.keys().any(|(name, _)| name == "@fission-ai/openspec"));
        assert_eq!(used.len(), own.split_once("\nsnapshots:\n").unwrap().1.matches("\n\n  ").count() + 1);
    }

    /// A lock in a form that this check does not know must never pass as one without packages.
    #[test]
    fn a_lock_that_cannot_be_read_fails() {
        assert_eq!(listed(PACKAGE, ALLOWED, "lockfileVersion: '10.0'\n").len(), 1);
        assert!(!listed(PACKAGE, ALLOWED, &LOCK.replace("  tool@3.0.1: {}\n", "")).is_empty());
        assert!(!listed(PACKAGE, ALLOWED, &LOCK.replace("\n  web:\n", "\n  site:\n")).is_empty());
        assert_eq!(found(packages, &[("web/package.json", PACKAGE), (LIST, ALLOWED)]).len(), 1, "no lock");
    }
}
