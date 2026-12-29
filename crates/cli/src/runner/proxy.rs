//! The only way out for an agent in a container. It lets through the hosts that this computer names, adds the keys that
//! the agent never sees, and counts what the agent uses before it is used.
//!
//! It takes one call for each connection and writes each call anew, so nothing that the agent hides in one goes on.

use std::collections::BTreeMap;
use std::io::{self, BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use factkeep_store_remote::{Forward, May, Passed};
use factkeep_team::{Used, may_reach, most_tokens};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::addresses::is_public;

/// Where the agent finds the model and Factkeep.
const MODEL: &str = "/model/v1/messages";
const FACTS: &str = "/mcp";
const MOST_HEAD: u64 = 64 * 1024;
const MOST_BODY: u64 = 20 * 1024 * 1024;
/// So much of an answer is held to find the count in it.
const MOST_LINE: usize = 4 * 1024 * 1024;
const MOST_CONNECTIONS: usize = 128;
/// So long may a caller take for its head and body, and a tunnel be silent in both directions.
const SILENCE: Duration = Duration::from_secs(120);
const CONNECT: Duration = Duration::from_secs(15);
/// So long is read away what a caller still sends after its answer.
const LAST_WORDS: Duration = Duration::from_secs(1);
/// So many letters of what the agent asked for stand in the log.
const SHOWN: usize = 200;

/// The folder of the proxy that outlives it.
pub const STATE: &str = "/state";
/// Its first word, when it listens. The address follows.
pub const READY: &str = "ready ";
/// The calls of an agent, in [`STATE`].
pub const CALLS: &str = "calls.jsonl";
/// What it used today, beside them.
const USED: &str = "used.json";
/// So many tokens may the model write in one answer.
const MOST_WRITTEN: u64 = 64_000;

/// What a proxy may do. It is the first line of its input, because anyone on the computer can read the words of a
/// command. The input then stays open for as long as the runner wants the proxy.
#[derive(Serialize, Deserialize)]
pub struct Plan {
    pub listen: String,
    pub place: PathBuf,
    pub hosts: Vec<String>,
    pub model: String,
    /// The person named an address on this computer or its network for the model.
    pub is_near: bool,
    pub model_key: String,
    pub facts: String,
    pub login: String,
    /// The running copy that holds the task, so that the server takes the agent for its holder.
    pub instance: String,
    pub limit: u64,
}

/// Runs a proxy until its input ends, and gives the code that the program ends with.
pub fn stand() -> i32 {
    let mut runner = BufReader::new(io::stdin());
    let mut line = String::new();
    let plan = runner.read_line(&mut line).ok().and_then(|_| serde_json::from_str::<Plan>(&line).ok());
    let Some(plan) = plan else {
        eprintln!("only `factkeep runner` starts this");
        return 1;
    };
    let begun = open(plan).and_then(|(listener, door)| {
        let at = listener.local_addr().map_err(|error| error.to_string())?;
        println!("{READY}{at}");
        thread::spawn(move || serve(&listener, &Arc::new(door)));
        Ok(())
    });
    if let Err(why) = begun {
        eprintln!("{why}");
        return 1;
    }
    io::copy(&mut runner, &mut io::sink()).ok();
    0
}

fn open(plan: Plan) -> Result<(TcpListener, Door), String> {
    let calls = plan.place.join(CALLS);
    let log = std::fs::File::options().create(true).append(true).open(&calls);
    let log = log.map_err(|error| format!("{} cannot be written: {error}", calls.display()))?;
    let bearer = format!("Bearer {}", plan.login);
    let may: May = if plan.is_near { |_| true } else { is_public };
    let door = Door {
        hosts: plan.hosts,
        may: is_public,
        model: Forward::new(&plan.model, may, vec![("x-api-key", plan.model_key)])?,
        // The person of this computer logged in there, so it may be near.
        facts: Forward::new(
            &plan.facts,
            |_| true,
            vec![("authorization", bearer), ("x-factkeep-instance", plan.instance)],
        )?,
        limit: plan.limit,
        most_written: MOST_WRITTEN,
        used: plan.place.join(USED),
        today,
        log: Mutex::new(Box::new(log)),
        counting: Mutex::new(()),
    };
    let listener = TcpListener::bind(&plan.listen);
    Ok((listener.map_err(|error| format!("{} cannot be used: {error}", plan.listen))?, door))
}

/// The day in UTC. Without a clock it is always the same day, so the limit holds all the more.
pub fn today() -> String {
    let now = factkeep_app::system_clock().map(|clock| clock().to_string()).unwrap_or_default();
    now.chars().take_while(|letter| *letter != 'T').collect()
}

/// What an agent may do here.
pub struct Door {
    /// The hosts that this computer allows.
    pub hosts: Vec<String>,
    /// Which addresses may be called.
    pub may: May,
    /// The model, with its key.
    pub model: Forward,
    /// The space of the agent, with its login.
    pub facts: Forward,
    pub limit: u64,
    /// So many tokens may the model write in one answer.
    pub most_written: u64,
    /// The file with what was used today. It outlives this program.
    pub used: PathBuf,
    /// The day in UTC.
    pub today: fn() -> String,
    /// What happened, one line of JSON each. No key and no word of a prompt stands there.
    pub log: Mutex<Box<dyn Write + Send>>,
    /// Held while the file with the count is read and written.
    pub counting: Mutex<()>,
}

/// One call, as far as it matters here.
struct Call {
    method: String,
    path: String,
    /// The names in small letters.
    headers: BTreeMap<String, String>,
}

/// A call that goes nowhere: the status and the words for the agent.
struct No(u16, String);

fn no(status: u16, words: impl Into<String>) -> No {
    No(status, words.into())
}

fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Answers until the program ends.
pub fn serve(listener: &TcpListener, door: &Arc<Door>) {
    let open = Arc::new(AtomicUsize::new(0));
    for caller in listener.incoming().flatten() {
        // Over the limit the connection is closed at once, or the agent could use up the threads of this program.
        if open.fetch_add(1, Ordering::SeqCst) >= MOST_CONNECTIONS {
            open.fetch_sub(1, Ordering::SeqCst);
            continue;
        }
        let (door, open) = (Arc::clone(door), Arc::clone(&open));
        thread::spawn(move || {
            door.answer(&caller);
            end(&caller);
            open.fetch_sub(1, Ordering::SeqCst);
        });
    }
}

/// Ends a connection so that the answer arrives. A system that closes one with unread bytes takes back what it sent.
fn end(mut caller: &TcpStream) {
    caller.shutdown(Shutdown::Write).ok();
    let until = Instant::now() + LAST_WORDS;
    let mut part = [0; 16 * 1024];
    while let Some(left) = until.checked_duration_since(Instant::now()).filter(|left| !left.is_zero()) {
        caller.set_read_timeout(Some(left)).ok();
        if !matches!(caller.read(&mut part), Ok(1..)) {
            break;
        }
    }
    caller.shutdown(Shutdown::Both).ok();
}

impl Door {
    fn answer(&self, caller: &TcpStream) {
        caller.set_read_timeout(Some(SILENCE)).ok();
        caller.set_write_timeout(Some(SILENCE)).ok();
        let mut from = BufReader::new(caller);
        let done = read_head(&mut from).and_then(|call| {
            if call.method == "CONNECT" {
                self.tunnel(&call.path, &mut from, caller)
            } else {
                self.pass(&call, &mut from, caller)
            }
        });
        if let Err(No(status, words)) = done {
            let kind = if status == 402 { "limit" } else { "refused" };
            self.note(json!({"no": kind, "why": shown(&words)}));
            let said = json!({"type": "error", "error": {"type": "factkeep", "message": words}}).to_string();
            write_head(caller, status, &[("content-type", "application/json")]).ok();
            (&*caller).write_all(said.as_bytes()).ok();
        }
    }

    fn note(&self, mut line: Value) {
        line["day"] = (self.today)().into();
        writeln!(held(&self.log), "{line}").ok();
    }

    /// Connects the agent with an allowed host. What they say is between them.
    fn tunnel(&self, to: &str, from: &mut BufReader<&TcpStream>, caller: &TcpStream) -> Result<(), No> {
        let (host, port) = to.rsplit_once(':').unwrap_or((to, ""));
        if !may_reach(host, port.parse().unwrap_or_default(), &self.hosts) {
            return Err(no(403, format!("the host `{}` is not allowed on this computer", shown(to))));
        }
        let far = self.connect(host)?;
        self.note(json!({"host": host}));
        if (&*caller).write_all(b"HTTP/1.1 200 OK\r\n\r\n").is_ok() {
            join(from, caller, &far);
        }
        Ok(())
    }

    /// A connection to a host whose every address may be called. It goes to the address that was looked at.
    fn connect(&self, host: &str) -> Result<TcpStream, No> {
        let found: Vec<SocketAddr> =
            (host, 443).to_socket_addrs().map_err(|_| no(502, format!("`{host}` has no address")))?.collect();
        if !found.iter().all(|address| (self.may)(address.ip())) {
            return Err(no(403, format!("`{host}` leads to an address that is not on the open internet")));
        }
        found
            .iter()
            .find_map(|address| TcpStream::connect_timeout(address, CONNECT).ok())
            .ok_or_else(|| no(502, format!("`{host}` does not answer")))
    }

    fn pass(&self, call: &Call, from: &mut BufReader<&TcpStream>, caller: &TcpStream) -> Result<(), No> {
        match (call.method.as_str(), call.path.as_str()) {
            ("POST", MODEL) => self.ask_model(call, &read_body(call, from)?, caller),
            ("GET" | "POST" | "DELETE", FACTS) => self.ask_facts(call, &read_body(call, from)?, caller),
            _ => {
                let what = shown(&format!("{} {}", call.method, call.path));
                Err(no(403, format!("`{what}` is not allowed: only the model and `{FACTS}` answer here")))
            }
        }
    }

    fn ask_facts(&self, call: &Call, body: &[u8], caller: &TcpStream) -> Result<(), No> {
        let keeps = kept(
            call,
            &["accept", "content-type", "mcp-session-id", "mcp-protocol-version", "last-event-id"],
        );
        let body = (call.method == "POST").then_some(body);
        let mut answer = self.facts.pass(&call.method, FACTS, &keeps, body).map_err(|why| no(502, why))?;
        let names = ["content-type", "mcp-session-id"];
        let headers: Vec<_> = names.iter().filter_map(|name| Some((*name, answer.header(name)?))).collect();
        if write_head(caller, answer.status, &headers).is_ok() {
            stream(&mut answer.body, caller, |_| ()).ok();
        }
        Ok(())
    }

    fn ask_model(&self, call: &Call, body: &[u8], caller: &TcpStream) -> Result<(), No> {
        let mut asked: Value = serde_json::from_slice(body).map_err(|_| no(400, "this is not JSON"))?;
        let fields = asked.as_object_mut().ok_or_else(|| no(400, "this is not a call to a model"))?;
        let wants = fields.get("max_tokens").and_then(Value::as_u64).unwrap_or(self.most_written);
        let most_written = wants.min(self.most_written);
        fields.insert("max_tokens".into(), most_written.into());
        let body = asked.to_string();
        let most = most_tokens(body.len(), most_written);
        let mut aside = None;
        self.count(|used, today| aside = used.set_aside(today, most, self.limit))?;
        let aside = aside.ok_or_else(|| {
            no(402, format!("the limit of {} tokens for today has no room for this call", self.limit))
        })?;
        // From here on every way out leaves the count standing, unless the model gives a better one.
        let keeps = kept(call, &["accept", "content-type", "anthropic-version", "anthropic-beta"]);
        let mut answer = self
            .model
            .pass("POST", "/v1/messages", &keeps, Some(body.as_bytes()))
            .map_err(|why| no(502, why))?;
        let counted = self.model_answers(&mut answer, caller)?;
        self.count(|used, _| used.settle(aside, counted))?;
        self.note(json!({"model": answer.status, "tokens": counted, "aside": most}));
        Ok(())
    }

    /// Gives the answer of the model to the agent, and what it counted, if it came whole.
    fn model_answers(&self, answer: &mut Passed, caller: &TcpStream) -> Result<Option<u64>, No> {
        // What a model says about a wrong key can hold a part of it.
        if matches!(answer.status, 401 | 403) {
            let words = "the model does not take the key of this computer: tell the person who runs it";
            let said = json!({"type": "error", "error": {"type": "factkeep", "message": words}}).to_string();
            write_head(caller, answer.status, &[("content-type", "application/json")]).ok();
            (&*caller).write_all(said.as_bytes()).ok();
            return Ok(Some(0));
        }
        let kind = answer.header("content-type").unwrap_or("application/json").to_owned();
        let mut headers = vec![("content-type", kind.as_str())];
        let after = answer.header("retry-after").map(str::to_owned);
        headers.extend(after.as_deref().map(|after| ("retry-after", after)));
        if write_head(caller, answer.status, &headers).is_err() {
            return Ok(None);
        }
        let mut counts = Counts::new(kind.starts_with("text/event-stream"));
        if stream(&mut answer.body, caller, |part| counts.read(part)).is_err() {
            return Ok(None);
        }
        // A model that refuses a call has not begun with it. One that fails may have.
        if (400..500).contains(&answer.status) { Ok(Some(0)) } else { Ok(counts.end()) }
    }

    /// Reads the count, changes it and writes it, before anything else happens. A count that cannot be read is not
    /// taken for nothing.
    fn count(&self, change: impl FnOnce(&mut Used, &str)) -> Result<(), No> {
        let _one = held(&self.counting);
        let wrong = |why: &str| no(503, format!("the count of today {why}, so no call goes out"));
        let mut used = match std::fs::read(&self.used) {
            Ok(text) => read_used(&text).ok_or_else(|| wrong("cannot be understood"))?,
            Err(error) if error.kind() == ErrorKind::NotFound => Used::default(),
            Err(_) => return Err(wrong("cannot be read")),
        };
        change(&mut used, &(self.today)());
        let new = self.used.with_extension("new");
        let write = || {
            let mut file = std::fs::File::create(&new)?;
            file.write_all(json!({"day": used.day, "tokens": used.tokens}).to_string().as_bytes())?;
            file.sync_all()?;
            std::fs::rename(&new, &self.used)
        };
        write().map_err(|_: io::Error| wrong("cannot be written"))
    }
}

/// How many tokens were used today, by the count that a proxy keeps in this folder.
pub fn used_today(place: &Path) -> u64 {
    let used = std::fs::read(place.join(USED)).ok().and_then(|text| read_used(&text));
    used.filter(|used| used.day == today()).map_or(0, |used| used.tokens)
}

fn read_used(text: &[u8]) -> Option<Used> {
    let value: Value = serde_json::from_slice(text).ok()?;
    Some(Used { day: value.get("day")?.as_str()?.to_owned(), tokens: value.get("tokens")?.as_u64()? })
}

/// Finds the count in the answer of a model while it goes by.
struct Counts {
    is_stream: bool,
    held: Vec<u8>,
    /// The newest number of each field. A stream gives some at its beginning and others at its end.
    found: BTreeMap<&'static str, u64>,
    is_whole: bool,
    is_lost: bool,
}

impl Counts {
    const FIELDS: [&str; 4] =
        ["input_tokens", "cache_read_input_tokens", "cache_creation_input_tokens", "output_tokens"];

    fn new(is_stream: bool) -> Self {
        Self { is_stream, held: Vec::new(), found: BTreeMap::new(), is_whole: false, is_lost: false }
    }

    fn read(&mut self, part: &[u8]) {
        self.held.extend_from_slice(part);
        while self.is_stream
            && let Some(end) = self.held.iter().position(|byte| *byte == b'\n')
        {
            let line: Vec<u8> = self.held.drain(..=end).collect();
            if let Some(data) = line.strip_prefix(b"data:") {
                self.take(data);
            }
        }
        if self.held.len() > MOST_LINE {
            self.is_lost = true;
            self.held.clear();
        }
    }

    fn take(&mut self, text: &[u8]) {
        let Ok(value) = serde_json::from_slice::<Value>(text) else { return };
        self.is_whole |= !self.is_stream || value["type"] == "message_stop";
        for usage in [&value["usage"], &value["message"]["usage"]] {
            for field in Self::FIELDS {
                if let Some(number) = usage[field].as_u64() {
                    self.found.insert(field, number);
                }
            }
        }
    }

    /// All tokens of the call, or `None` if the answer broke off or does not say.
    fn end(mut self) -> Option<u64> {
        if !self.is_stream {
            let all = std::mem::take(&mut self.held);
            self.take(&all);
        }
        let has = |field| self.found.contains_key(field);
        let is_good = self.is_whole && !self.is_lost && has("input_tokens") && has("output_tokens");
        is_good.then(|| self.found.values().fold(0, |sum: u64, one| sum.saturating_add(*one)))
    }
}

fn read_head(from: &mut BufReader<&TcpStream>) -> Result<Call, No> {
    let mut lines = Vec::new();
    let mut head = from.take(MOST_HEAD);
    loop {
        let mut line = Vec::new();
        head.read_until(b'\n', &mut line).map_err(|_| no(408, "the call did not come"))?;
        let Some(line) = line.strip_suffix(b"\r\n") else { return Err(no(400, "this is no call")) };
        if line.is_empty() {
            break;
        }
        lines.push(String::from_utf8(line.to_vec()).map_err(|_| no(400, "this is no call"))?);
    }
    let mut lines = lines.into_iter();
    let first = lines.next().unwrap_or_default();
    let words: Vec<&str> = first.split(' ').collect();
    let [method, path, "HTTP/1.1" | "HTTP/1.0"] = words[..] else {
        return Err(no(400, "this is no call"));
    };
    let mut headers = BTreeMap::new();
    for line in lines {
        let (name, value) = line.split_once(':').ok_or_else(|| no(400, "a header has no `:`"))?;
        let is_new = headers.insert(name.to_ascii_lowercase(), value.trim().to_owned()).is_none();
        if !is_new && name.eq_ignore_ascii_case("content-length") {
            return Err(no(400, "the length is there twice"));
        }
    }
    Ok(Call { method: method.into(), path: path.into(), headers })
}

fn read_body(call: &Call, from: &mut BufReader<&TcpStream>) -> Result<Vec<u8>, No> {
    if call.headers.contains_key("transfer-encoding") {
        return Err(no(411, "give the length of the body as `content-length`"));
    }
    let size = call.headers.get("content-length").map_or(Some(0), |size| size.parse().ok());
    let size: u64 = size.ok_or_else(|| no(400, "`content-length` is no number"))?;
    if size > MOST_BODY {
        return Err(no(413, "a body has at most 20 MB here"));
    }
    if call.headers.get("expect").is_some_and(|expect| expect.eq_ignore_ascii_case("100-continue")) {
        (&**from.get_ref()).write_all(b"HTTP/1.1 100 Continue\r\n\r\n").ok();
    }
    let mut body = Vec::new();
    from.take(size).read_to_end(&mut body).map_err(|_| no(408, "the body did not come"))?;
    if (body.len() as u64) < size { Err(no(400, "the body ended early")) } else { Ok(body) }
}

/// Those headers of a call that go on. All others stay here, so no login of the agent's own does.
fn kept<'a>(call: &'a Call, names: &[&'a str]) -> Vec<(&'a str, &'a str)> {
    names.iter().filter_map(|name| Some((*name, call.headers.get(*name)?.as_str()))).collect()
}

fn write_head(mut to: &TcpStream, status: u16, headers: &[(&str, &str)]) -> io::Result<()> {
    let mut head = format!("HTTP/1.1 {status} Answer\r\nconnection: close\r\n");
    for (name, value) in headers {
        head += &format!("{name}: {value}\r\n");
    }
    to.write_all((head + "\r\n").as_bytes())
}

/// Gives everything on at once, as it comes.
fn stream(from: &mut dyn Read, mut to: &TcpStream, mut sees: impl FnMut(&[u8])) -> io::Result<()> {
    let mut part = [0; 16 * 1024];
    loop {
        match from.read(&mut part) {
            Ok(0) => return Ok(()),
            Ok(size) => {
                sees(&part[..size]);
                to.write_all(&part[..size])?;
            }
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
}

/// Gives on what each side says, until both are done.
fn join(from: &mut BufReader<&TcpStream>, caller: &TcpStream, far: &TcpStream) {
    far.set_read_timeout(Some(SILENCE)).ok();
    far.set_write_timeout(Some(SILENCE)).ok();
    let heard = Mutex::new(Instant::now());
    thread::scope(|scope| {
        scope.spawn(|| {
            copy(far, caller, &heard);
            caller.shutdown(Shutdown::Both).ok();
        });
        copy(from, far, &heard);
        // The agent may have no more to say, and still wait for the answer.
        far.shutdown(Shutdown::Write).ok();
    });
}

/// One direction of a tunnel. It ends with its side, or when both sides were silent for too long.
fn copy(mut from: impl Read, mut to: &TcpStream, heard: &Mutex<Instant>) {
    let mut part = [0; 16 * 1024];
    loop {
        match from.read(&mut part) {
            Ok(0) => return,
            Ok(size) => {
                *held(heard) = Instant::now();
                if to.write_all(&part[..size]).is_err() {
                    return;
                }
            }
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                if held(heard).elapsed() >= SILENCE {
                    return;
                }
            }
            Err(_) => return,
        }
    }
}

fn shown(text: &str) -> String {
    text.chars().filter(|letter| !letter.is_control()).take(SHOWN).collect()
}

#[cfg(test)]
mod tests;
