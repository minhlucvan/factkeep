//! One run of a script: its folders, its environment, its limits, and what of its words may be kept.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{TryRecvError, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;

use super::guard::{Plan, apart};

/// So much may a script answer.
const MOST: usize = 1024 * 1024;
/// So many of the last letters of its error output are kept.
const TAIL: usize = 2_000;
/// So much of the error output is held while it runs. It is more, because a setting is taken out before it is cut.
const HELD: usize = 64 * 1024;
const LOOK: Duration = Duration::from_millis(20);
/// The guard has this long to end a script. Then it is ended itself.
const TO_END: Duration = Duration::from_secs(10);
/// So long is waited for the last words after the end.
const LAST_WORDS: Duration = Duration::from_secs(2);
/// So long the output must be still after the guard ended, before what the script wrote is taken.
/// On Windows a program that the script left behind can keep the output open after the guard has ended.
const QUIET: Duration = Duration::from_millis(500);

/// What a script needs of the computer beside `PATH`. On Windows, a program does not start without some of them.
const NEEDED: &[&str] = if cfg!(windows) { &["PATH", "SystemRoot", "PATHEXT", "COMSPEC"] } else { &["PATH"] };
/// Where a script looks for a folder of its own.
const HOMES: &[&str] = if cfg!(windows) { &["HOME", "USERPROFILE", "TEMP", "TMP"] } else { &["HOME"] };

/// What to run.
pub struct Script<'a> {
    /// The program and its words, as the bundle says.
    pub run: &'a [String],
    /// The settings that it named.
    pub env: &'a BTreeMap<String, String>,
    pub limit: Duration,
    /// The paths of the files of the bundle.
    pub files: BTreeSet<&'a str>,
}

/// Runs a script on this input, and gives all that it wrote to its output, or why that is no answer. Both can hold the
/// settings, so nothing of them may be kept before [`Hidden`] saw it.
pub fn run(script: &Script<'_>, bundle: &Path, work: &Path, input: String) -> Result<Vec<u8>, String> {
    let place = |word: &String| {
        let inner = word.strip_prefix("./").unwrap_or(word);
        script.files.contains(inner).then(|| bundle.join(inner).display().to_string())
    };
    let mut words = script.run.iter().map(|word| place(word).unwrap_or_else(|| word.clone()));
    let program = words.next().unwrap_or_default();
    if script.run.first().is_some_and(|word| place(word).is_some()) {
        may_run(Path::new(&program))
            .map_err(|error| format!("`{program}` cannot be made a program: {error}"))?;
    }
    let of_computer = |name: &&str| Some(((*name).to_owned(), std::env::var(name).ok()?));
    let home = |name: &&str| ((*name).to_owned(), work.display().to_string());
    let env = NEEDED.iter().filter_map(of_computer).chain(HOMES.iter().map(home));
    let env = env.chain(script.env.iter().map(|(name, value)| (name.clone(), value.clone()))).collect();
    let plan = Plan { program, words: words.collect(), env, folder: work.to_owned(), input };
    let Ended { answer, code, wrong, last } = watch("the script", &plan, script.limit, true)?;
    match wrong.or_else(|| (code != 0).then(|| format!("the script ended with code {code}"))) {
        None => Ok(answer),
        Some(wrong) => Err(with_last_words(&wrong, &last)),
    }
}

/// How a program ended.
pub struct Ended {
    /// What it wrote to its output, if that was asked for.
    answer: Vec<u8>,
    pub code: i32,
    /// Why it was ended, if it did not end by itself.
    pub wrong: Option<String>,
    /// Its last words. They can hold whatever it found on this computer.
    pub last: String,
}

/// Runs a program to its end, or to its time limit, with all that it started. `what` names it. Without `answers`, what it
/// writes to its output is only talk, like its error output.
pub fn watch(what: &str, plan: &Plan, limit: Duration, answers: bool) -> Result<Ended, String> {
    let mut guard = start(plan).map_err(|error| format!("{what} cannot be started: {error}"))?;

    let lifeline = guard.stdin.take();
    let (tell, told) = channel();
    let last = Arc::new(Mutex::new(Vec::new()));
    if let Some(from) = guard.stdout.take() {
        let last = Arc::clone(&last);
        thread::spawn(move || {
            if answers {
                let mut from = from.take(MOST as u64 + 1);
                let mut part = [0; 8192];
                // Each piece goes on at once: on Windows a program that the script left behind can keep its
                // output open after the guard has ended, and then the end of the output never comes.
                while let Ok(size @ 1..) = from.read(&mut part) {
                    if tell.send(part[..size].to_vec()).is_err() {
                        return;
                    }
                }
            } else {
                keep_last(from, &last);
            }
        });
    }
    let (ended, has_ended) = channel();
    if let Some(from) = guard.stderr.take() {
        let last = Arc::clone(&last);
        thread::spawn(move || {
            keep_last(from, &last);
            ended.send(()).ok();
        });
    }

    let end = Instant::now() + limit;
    let mut answer: Vec<u8> = Vec::new();
    let mut wrong = None;
    let status = loop {
        while let Ok(piece) = told.try_recv() {
            answer.extend(piece);
        }
        if answer.len() > MOST {
            wrong = Some(format!("{what} answered with more than 1 MB"));
            break None;
        }
        if let Ok(Some(status)) = guard.try_wait() {
            break Some(status);
        }
        if Instant::now() >= end {
            let seconds = limit.as_secs();
            wrong = Some(format!("{what} was ended after {seconds} seconds, which is its `time_limit`"));
            break None;
        }
        thread::sleep(LOOK);
    };
    // Now the guard ends whatever still runs.
    drop(lifeline);
    let status = status.or_else(|| stop(&mut guard));
    has_ended.recv_timeout(LAST_WORDS).ok();
    // Take what the script answered before it ended. On Windows the output may stay open after the guard has ended,
    // because a program that the script left behind holds it: then take what came once it has been still for a moment.
    let until = Instant::now() + LAST_WORDS;
    let mut still = (!answer.is_empty()).then(Instant::now);
    loop {
        match told.try_recv() {
            Ok(piece) => {
                answer.extend(piece);
                still = Some(Instant::now());
            }
            Err(TryRecvError::Disconnected) => break,
            Err(TryRecvError::Empty) => {
                if still.is_some_and(|then| then.elapsed() >= QUIET) || Instant::now() >= until {
                    break;
                }
                thread::sleep(LOOK);
            }
        }
    }
    let code = status.and_then(|status| status.code()).unwrap_or(1);
    let wrong =
        wrong.or_else(|| (answer.len() > MOST).then(|| format!("{what} answered with more than 1 MB")));
    let last = String::from_utf8_lossy(&last.lock().unwrap_or_else(PoisonError::into_inner)).into_owned();
    Ok(Ended { answer, code, wrong, last })
}

/// The end of a long text.
pub fn tail(text: &str) -> &str {
    let from = text.char_indices().rev().nth(TAIL - 1).map_or(0, |(at, _)| at);
    &text[from..]
}

fn with_last_words(wrong: &str, last: &str) -> String {
    if last.trim().is_empty() { wrong.to_owned() } else { format!("{wrong}{WORDS}{}", last.trim_end()) }
}

const WORDS: &str = ". The last words of its error output:\n";

/// Whether a script that failed said something about it.
pub fn has_words(why: &str) -> bool {
    why.contains(WORDS)
}

/// Starts the guard with the plan, and keeps its input open.
fn start(plan: &Plan) -> std::io::Result<Child> {
    // Two that start at once could hold the input of each other open, and then none would hear that it is over.
    static ONE: Mutex<()> = Mutex::new(());
    let mut line = serde_json::to_vec(plan)?;
    line.push(b'\n');
    let mut command = Command::new(std::env::current_exe()?);
    command.args(["runner", "guard"]).env_clear();
    command.envs(NEEDED.iter().filter_map(|name| Some((name, std::env::var_os(name)?))));
    command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    apart(&mut command);
    let mut guard = {
        let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
        command.spawn()?
    };
    if let Some(into) = &mut guard.stdin {
        into.write_all(&line)?;
    }
    Ok(guard)
}

fn stop(guard: &mut Child) -> Option<std::process::ExitStatus> {
    let end = Instant::now() + TO_END;
    while Instant::now() < end {
        if let Ok(Some(status)) = guard.try_wait() {
            return Some(status);
        }
        thread::sleep(LOOK);
    }
    guard.kill().ok();
    guard.wait().ok()
}

fn keep_last(mut from: impl Read, last: &Mutex<Vec<u8>>) {
    let mut part = [0; 8192];
    while let Ok(size @ 1..) = from.read(&mut part) {
        let mut last = last.lock().unwrap_or_else(PoisonError::into_inner);
        last.extend_from_slice(&part[..size]);
        let old = last.len().saturating_sub(HELD);
        last.drain(..old);
    }
}

#[cfg(unix)]
fn may_run(program: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(program, std::fs::Permissions::from_mode(0o700))
}

#[cfg(not(unix))]
#[allow(clippy::unnecessary_wraps, reason = "elsewhere this can fail")]
fn may_run(_program: &Path) -> std::io::Result<()> {
    Ok(())
}

/// The values of the settings that a script got, to take them out of everything that is kept.
///
/// It finds a value as it is, as JSON writes it, and each long line of one with several lines. It does not find one that
/// the script changed, such as one in base64.
pub struct Hidden(Vec<(String, String)>);

/// A shorter line of a setting can be any word.
const LONG_LINE: usize = 8;

impl Hidden {
    pub fn new(env: &BTreeMap<String, String>) -> Self {
        let mut all = Vec::new();
        for (name, value) in env {
            let written = Value::from(value.as_str()).to_string();
            let lines = value.lines().map(str::trim).filter(|line| line.len() >= LONG_LINE);
            let forms =
                [value.trim(), written.trim_matches('"')].into_iter().chain([value.as_str()]).chain(lines);
            all.extend(
                forms.filter(|form| !form.is_empty()).map(|form| (form.to_owned(), format!("[{name}]"))),
            );
        }
        // The longest first, so that no part of one is left because another one begins like it.
        all.sort_by_key(|(form, _)| std::cmp::Reverse(form.len()));
        Self(all)
    }

    pub fn text(&self, text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(letter) = rest.chars().next() {
            if let Some((form, name)) = self.0.iter().find(|(form, _)| rest.starts_with(form)) {
                out.push_str(name);
                rest = &rest[form.len()..];
            } else {
                out.push(letter);
                rest = &rest[letter.len_utf8()..];
            }
        }
        out
    }

    /// The same in every text, name and number of a value.
    pub fn value(&self, value: Value) -> Value {
        match value {
            Value::String(text) => self.text(&text).into(),
            Value::Array(all) => all.into_iter().map(|one| self.value(one)).collect(),
            Value::Object(all) => {
                all.into_iter().map(|(name, one)| (self.text(&name), self.value(one))).collect()
            }
            other => {
                let written = other.to_string();
                let shown = self.text(&written);
                if shown == written { other } else { shown.into() }
            }
        }
    }

    /// Why something failed: without the settings, and with only the last words of the script.
    pub fn failure(&self, why: &str) -> String {
        let shown = self.text(why);
        let Some((what, last)) = shown.split_once(WORDS) else { return shown };
        format!("{what}{WORDS}{}", tail(last))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn hidden(all: &[(&str, &str)]) -> Hidden {
        Hidden::new(&all.iter().map(|(name, value)| ((*name).into(), (*value).into())).collect())
    }

    #[test]
    fn a_setting_is_found_in_each_form() {
        let all = hidden(&[
            ("DB", "invented\"pass"),
            ("SHORT", "invented"),
            ("PIN", "4711"),
            ("PEM", "-----BEGIN-----\ninvented-line-1\nab"),
        ]);
        for (text, shown) in [
            ("x invented\"pass y", "x [DB] y"),
            (r#"{"a": "invented\"pass"}"#, r#"{"a": "[DB]"}"#),
            ("invented", "[SHORT]"),
            ("only invented-line-1 here", "only [PEM] here"),
            ("abba", "abba"),
            ("ä 4711 ö", "ä [PIN] ö"),
        ] {
            assert_eq!(all.text(text), shown);
        }
        let value = json!({"a invented": [4711, 5, "invented", true, null]});
        assert_eq!(all.value(value), json!({"a [SHORT]": ["[PIN]", 5, "[SHORT]", true, null]}));
        assert_eq!(hidden(&[("EMPTY", "")]).text("as it is"), "as it is");
    }

    #[test]
    fn the_last_words_are_cut_after_the_settings_are_gone() {
        let secret = "invented-and-long";
        // Cut first, the end of the setting would stay.
        let last = format!("{secret}{}", "ä".repeat(TAIL - 4));
        let shown = hidden(&[("DB", secret)]).failure(&with_last_words("it failed", &last));
        assert!(!shown.contains("long") && shown.contains("it failed"), "{shown}");
        let kept = shown.split_once(WORDS).unwrap().1;
        assert_eq!(kept.chars().count(), TAIL);
    }
}
