//! Speaks the Agent Client Protocol with a harness: one line of JSON for each message, over its input and output.
//!
//! The other side is the program of an agent, so nothing that it sends is trusted: it gets no file and no shell of this
//! computer, a permission is always refused, and it can neither fill the memory nor hold up the runner.

use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::Child;
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use factkeep_team::shapes::{StepGoes, WorkStep};
use serde_json::{Value, json};

/// A longer line ends the session.
const MOST_LINE: u64 = 16 * 1024 * 1024;
/// So many messages wait in each direction.
const WAITING: usize = 64;
/// So much of the live work is kept of one session.
const MOST_LOG: u64 = 20 * 1024 * 1024;
/// So many of its last letters are held.
const LAST: usize = 16 * 1024;
const LOOK: Duration = Duration::from_secs(1);
/// So long may it take to end its turn after it was told to.
const TO_CANCEL: Duration = Duration::from_secs(10);

/// The tools that it used and that nobody was told of yet.
pub type Steps = Arc<Mutex<Vec<WorkStep>>>;

/// Why a call is not waited for any longer.
pub enum Break {
    /// At once, for this reason.
    Now(String),
    /// It shall end the turn of this session by itself.
    Turn(String),
}

/// Why a call ended whose time was over.
pub const OVER: &str = "its time was over";
/// So many uses of tools wait to be told.
const MOST_STEPS: usize = 400;

pub struct Talk {
    into: SyncSender<Value>,
    from: Receiver<Value>,
    number: u64,
    log: File,
    logged: u64,
    said: String,
    /// What it said since it used a tool last.
    answer: String,
    pub steps: Steps,
    /// What it wrote to its error output.
    complained: Arc<Mutex<String>>,
}

fn keep_end(text: &mut String, more: &str) {
    text.push_str(more);
    let from = text.len().saturating_sub(LAST);
    if from > 0 {
        let from = (from..text.len()).find(|at| text.is_char_boundary(*at)).unwrap_or(text.len());
        text.drain(..from);
    }
}

impl Talk {
    /// Takes over the input and output of a program. Its live work goes into `log`, which stays on this computer, and
    /// into `steps`, for whoever tells others.
    pub fn with(program: &mut Child, log: &Path, steps: Steps) -> Result<Self, String> {
        let log =
            File::create(log).map_err(|error| format!("{} cannot be written: {error}", log.display()))?;
        let (Some(mut input), Some(output)) = (program.stdin.take(), program.stdout.take()) else {
            return Err("the harness has no input or output".into());
        };
        let (into, to_write) = sync_channel::<Value>(WAITING);
        thread::spawn(move || {
            for words in to_write {
                if writeln!(input, "{words}").and_then(|()| input.flush()).is_err() {
                    return;
                }
            }
        });
        let (tell, from) = sync_channel(WAITING);
        thread::spawn(move || {
            let mut output = BufReader::new(output);
            loop {
                let mut line = Vec::new();
                let read = output.by_ref().take(MOST_LINE).read_until(b'\n', &mut line);
                if !matches!(read, Ok(1..)) || line.last() != Some(&b'\n') {
                    return;
                }
                if let Ok(said) = serde_json::from_slice(&line)
                    && tell.send(said).is_err()
                {
                    return;
                }
            }
        });
        let complained = Arc::new(Mutex::new(String::new()));
        if let Some(mut errors) = program.stderr.take() {
            let complained = Arc::clone(&complained);
            thread::spawn(move || {
                let mut part = [0; 4096];
                while let Ok(size @ 1..) = errors.read(&mut part) {
                    let mut all = complained.lock().unwrap_or_else(PoisonError::into_inner);
                    keep_end(&mut all, &String::from_utf8_lossy(&part[..size]));
                }
            });
        }
        Ok(Self {
            into,
            from,
            number: 0,
            log,
            logged: 0,
            said: String::new(),
            answer: String::new(),
            steps,
            complained,
        })
    }

    /// Forgets what it said, because a new turn begins.
    pub fn begin_turn(&mut self) {
        self.said.clear();
        self.answer.clear();
    }

    /// What it said at the end of its turn, after its last tool, or all of the turn if that is nothing.
    pub fn answer(&self) -> &str {
        if self.answer.trim().is_empty() { self.said.trim() } else { self.answer.trim() }
    }

    /// Its last words, or its last errors if it said nothing.
    pub fn last(&self) -> String {
        if self.said.trim().is_empty() {
            self.complained.lock().unwrap_or_else(PoisonError::into_inner).clone()
        } else {
            self.said.clone()
        }
    }

    fn write(&self, mut words: Value) -> Result<(), String> {
        words["jsonrpc"] = "2.0".into();
        self.into.try_send(words).map_err(|_| "the harness ended, or reads nothing any more".to_owned())
    }

    /// Asks for one thing and waits for the answer. `stop` is asked each second whether that is over.
    pub fn call(
        &mut self,
        method: &str,
        params: &Value,
        mut until: Instant,
        mut stop: impl FnMut() -> Option<Break>,
    ) -> Result<Value, String> {
        self.number += 1;
        self.write(json!({"id": self.number, "method": method, "params": params}))?;
        let mut looked = Instant::now();
        let mut is_told = false;
        loop {
            if Instant::now() >= until {
                let why = if is_told { "it did not end its turn when it was told to" } else { OVER };
                return Err(why.into());
            }
            // Also when it talks without a pause.
            if looked.elapsed() >= LOOK {
                looked = Instant::now();
                match stop() {
                    Some(Break::Now(why)) => return Err(why),
                    Some(Break::Turn(session)) if !is_told => {
                        self.write(json!({"method": "session/cancel", "params": {"sessionId": session}}))?;
                        is_told = true;
                        until = until.min(Instant::now() + TO_CANCEL);
                    }
                    _ => {}
                }
            }
            let said = match self.from.recv_timeout(LOOK) {
                Ok(said) => said,
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => {
                    return Err("the harness ended in the middle of it".into());
                }
            };
            self.keep(&said);
            match (said.get("method"), said.get("id")) {
                (Some(asked), Some(id)) => self.write(refusal(asked, id, &said["params"]))?,
                (Some(_), None) => {
                    let update = &said["params"]["update"];
                    if update["sessionUpdate"] == "agent_message_chunk"
                        && let Some(text) = update["content"]["text"].as_str()
                    {
                        keep_end(&mut self.said, text);
                        keep_end(&mut self.answer, text);
                    }
                    if let Some(step) = step(update) {
                        self.answer.clear();
                        let mut steps = self.steps.lock().unwrap_or_else(PoisonError::into_inner);
                        // Nobody may be there to tell.
                        if steps.len() < MOST_STEPS {
                            steps.push(step);
                        }
                    }
                }
                (None, Some(id)) if *id == json!(self.number) => {
                    if let Some(error) = said.get("error").filter(|error| !error.is_null()) {
                        let what = error["message"].as_str().unwrap_or("no reason");
                        let what: String = what.chars().filter(|one| !one.is_control()).take(300).collect();
                        return Err(format!("the harness refused `{method}`: {what}"));
                    }
                    return Ok(said["result"].clone());
                }
                _ => {}
            }
        }
    }

    fn keep(&mut self, said: &Value) {
        let line = said.to_string();
        self.logged += line.len() as u64 + 1;
        if self.logged <= MOST_LOG {
            writeln!(self.log, "{line}").ok();
        }
    }
}

/// Where a tool is told what it works on.
const ON: [&str; 7] = ["command", "file_path", "path", "url", "query", "pattern", "name"];

/// What an update says of a tool, if it does.
fn step(update: &Value) -> Option<WorkStep> {
    if !matches!(update["sessionUpdate"].as_str(), Some("tool_call" | "tool_call_update")) {
        return None;
    }
    let is = match update["status"].as_str() {
        Some("completed") => StepGoes::Done,
        Some("failed") => StepGoes::Failed,
        Some(_) => StepGoes::Runs,
        None if update["title"].is_string() => StepGoes::Runs,
        None => return None,
    };
    let word = |name: &str| update[name].as_str().unwrap_or_default().chars().take(400).collect::<String>();
    // `dsh` calls a step `bash`, and says beside it what the shell shall do.
    let on = ON.iter().find_map(|name| update["rawInput"][name].as_str());
    let on: String = on.unwrap_or_default().chars().take(400).collect();
    let title = word("title");
    let what = if on.is_empty() || title.contains(&on) { title } else { format!("{title}: {on}") };
    Some(WorkStep { id: word("toolCallId"), what, is })
}

/// The answer to whatever the harness wants from this computer.
fn refusal(method: &Value, id: &Value, params: &Value) -> Value {
    if method != "session/request_permission" {
        return json!({"id": id, "error": {"code": -32601, "message": "this computer offers nothing like that"}});
    }
    let options = params["options"].as_array();
    let no = options.into_iter().flatten().find(|option| option["kind"] == "reject_once");
    let outcome = no.map_or_else(
        || json!({"outcome": "cancelled"}),
        |no| json!({"outcome": "selected", "optionId": no["optionId"]}),
    );
    json!({"id": id, "result": {"outcome": outcome}})
}

/// The value that chooses this model, among those that the harness offers.
pub fn model_value(session: &Value, model: &str) -> Option<Value> {
    let options = session["configOptions"].as_array()?;
    let groups = options.iter().find(|option| option["id"] == "model")?["options"].as_array()?;
    let is_it = |value: &Value| {
        let Some(text) = value.as_str() else { return false };
        // `dsh` names a model with its provider, as a list in a text.
        let parts: Vec<String> = serde_json::from_str(text).unwrap_or_default();
        text == model || parts.last().is_some_and(|last| last == model)
    };
    let each = groups.iter().flat_map(|group| match group["options"].as_array() {
        Some(inner) => inner.iter().collect::<Vec<_>>(),
        None => vec![group],
    });
    each.map(|one| &one["value"]).find(|value| is_it(value)).cloned()
}
