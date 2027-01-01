//! The only way out for an agent behind its wall. It lets through the hosts that this computer names, adds the keys that
//! the agent never sees, and counts what the agent uses before it is used.
//!
//! It takes one call for each connection and writes each call anew, so nothing that the agent hides in one goes on.

mod asked;
mod hello;

use std::collections::BTreeMap;
use std::io::{self, BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use factkeep_contract::Harness;
use factkeep_store_remote::{Forward, May, Passed};
use factkeep_team::files::Hash;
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
/// A body is large from this size, and so many of them are held at the same time. This keeps the proxy in its memory.
const LARGE: u64 = 1024 * 1024;
const MOST_LARGE: usize = 8;
/// So long may the log of the calls become, in one work and before it begins anew.
const MOST_LOG: u64 = 10 * 1024 * 1024;
/// The port of each host that may be called.
const PORT: u16 = 443;
/// So long may a caller take for its head and body, and a tunnel be silent in both directions.
const SILENCE: Duration = Duration::from_secs(120);
const CONNECT: Duration = Duration::from_secs(15);
/// So long is read away what a caller still sends after its answer.
const LAST_WORDS: Duration = Duration::from_secs(1);
/// So many letters of what the agent asked for stand in the log.
const SHOWN: usize = 200;

/// What it says of an address that nobody may call from here.
pub const NOT_OPEN: &str = "is not on the open internet";

/// Who the agent is for the proxy, beside its secret word.
pub const NAME: &str = "agent";
/// Its first word, when it listens. The address follows.
pub const READY: &str = "ready ";
/// The calls of an agent, in the folder of the proxy that outlives it.
pub const CALLS: &str = "calls.jsonl";
/// Those before them.
const OLD_CALLS: &str = "calls.old.jsonl";
/// What it used today, beside them.
const USED: &str = "used.json";
/// So many tokens may the model write in one answer.
const MOST_WRITTEN: u64 = 64_000;
/// What the log says once when the model takes no call of this account. The runner looks for these words.
pub const NO_KEY: &str = "key";
pub const NO_MONEY: &str = "money";
/// So many calls may fail at the model on one day. They use no tokens, so without this nothing would end them.
pub const MOST_FAILED: u32 = 100;
/// After so many failures in a row each further call waits: at first so long, then twice as long each time.
const FAILURES_BEFORE_A_WAIT: u32 = 3;
const FIRST_WAIT: u64 = 5;
const LONGEST_WAIT: u64 = 60;

/// What a proxy may do. It is the first line of its input, because anyone on the computer can read the words of a
/// command. The input then stays open for as long as the runner wants the proxy.
#[derive(Clone, Serialize, Deserialize)]
pub struct Plan {
    pub place: PathBuf,
    /// The word without which it answers nobody. Others on this computer reach its port too.
    pub secret: String,
    /// A folder that the wall around this proxy keeps it out of. If it can look into it, there is no wall.
    pub beside: PathBuf,
    pub hosts: Vec<String>,
    /// Where the model is.
    pub model: String,
    /// The one model that this computer names. Each call goes to it.
    pub model_name: String,
    /// The person named an address on this computer or its network for the model.
    pub is_near: bool,
    /// The model is Factkeep's router, which may stand on loopback or a private address.
    #[serde(default)]
    pub via_router: bool,
    /// The provider key in an older setup, or a profile token that opens the router's route.
    pub model_key: String,
    pub facts: String,
    pub login: String,
    /// The running copy that holds the task, so that the server takes the agent for its holder.
    pub instance: String,
    /// What it may ask of its space beside the tools, by the names in the contract.
    pub calls: Vec<String>,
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
    if std::fs::read_dir(&plan.beside).is_ok() {
        eprintln!("the wall around it does not hold");
        return 1;
    }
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
    // The router is the server the person logged in to, on loopback or on its own network. An older setup names its
    // provider directly, and only a public address or a local one the person named counts.
    let may: May = if plan.is_near || plan.via_router { |_| true } else { is_public };
    let door = Door {
        secret: plan.secret,
        hosts: plan.hosts,
        may: is_public,
        port: PORT,
        model_name: plan.model_name,
        model: Forward::new(&plan.model, may, vec![("x-api-key", plan.model_key)])?,
        // The person of this computer logged in there, so it may be near.
        facts: Forward::new(
            &plan.facts,
            |_| true,
            vec![("authorization", bearer), ("x-factkeep-instance", plan.instance)],
        )?,
        calls: plan.calls,
        limit: plan.limit,
        most_written: MOST_WRITTEN,
        used: plan.place.join(USED),
        today,
        pause,
        log: Mutex::new(Box::new(log)),
        most_log: MOST_LOG,
        inside: Inside::default(),
    };
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0));
    Ok((listener.map_err(|error| format!("no port of this computer can be used: {error}"))?, door))
}

/// Puts a log of calls aside that has become long. Only while no proxy writes it.
pub fn begin_log(place: &Path) {
    let calls = place.join(CALLS);
    if std::fs::metadata(&calls).is_ok_and(|data| data.len() > MOST_LOG) {
        std::fs::rename(calls, place.join(OLD_CALLS)).ok();
    }
}

/// The day in UTC. Without a clock it is always the same day, so the limit holds all the more.
pub fn today() -> String {
    let now = factkeep_app::system_clock().map(|clock| clock().to_string()).unwrap_or_default();
    now.chars().take_while(|letter| *letter != 'T').collect()
}

/// What an agent may do here.
pub struct Door {
    /// The word without which it answers nobody.
    pub secret: String,
    /// The hosts that this computer allows.
    pub hosts: Vec<String>,
    /// Which addresses may be called.
    pub may: May,
    /// Where a host is called.
    pub port: u16,
    pub model_name: String,
    /// The model, with its key.
    pub model: Forward,
    /// The space of the agent, with its login.
    pub facts: Forward,
    /// What it may ask there beside the tools.
    pub calls: Vec<String>,
    pub limit: u64,
    /// So many tokens may the model write in one answer.
    pub most_written: u64,
    /// The file with what was used today. It outlives this program.
    pub used: PathBuf,
    /// The day in UTC.
    pub today: fn() -> String,
    /// How long a call waits after so many failures in a row.
    pub pause: fn(u32) -> Duration,
    /// What happened, one line of JSON each. No key and no word of a prompt stands there.
    pub log: Mutex<Box<dyn Write + Send>>,
    /// So many bytes are written there. After that only the end of the day's limit is, once.
    pub most_log: u64,
    pub inside: Inside,
}

/// What the calls share.
#[derive(Default)]
pub struct Inside {
    /// Held while the file with the count is read and written.
    counting: Mutex<()>,
    /// Held while a call is taken apart, which can need many times its size.
    reading: Mutex<()>,
    large: AtomicUsize,
    /// The failures in a row at the model.
    failures: AtomicU32,
    /// Before this moment the model wants no call.
    not_before: Mutex<Option<Instant>>,
    /// Whether the model refused this account. Only a new start tries again.
    is_refused: AtomicBool,
    logged: AtomicU64,
    /// Whether the log says that the limit is reached.
    is_over: AtomicBool,
}

/// The place of one large body, until it is not needed any more.
struct Room<'a>(&'a AtomicUsize);

impl Drop for Room<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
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

/// A name and a password as a program writes them into the head of a call.
pub fn basic(words: &str) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = String::from("Basic ");
    for three in words.as_bytes().chunks(3) {
        let bits = (0..3).fold(0, |bits, at| bits << 8 | usize::from(three.get(at).copied().unwrap_or(0)));
        for at in 0..4 {
            let is_there = at <= three.len();
            text.push(if is_there { char::from(LETTERS[bits >> (18 - 6 * at) & 63]) } else { '=' });
        }
    }
    text
}

/// How long the next call waits after so many failures in a row.
fn pause(failures: u32) -> Duration {
    let Some(more) = failures.checked_sub(FAILURES_BEFORE_A_WAIT) else { return Duration::ZERO };
    Duration::from_secs(FIRST_WAIT.saturating_mul(2_u64.saturating_pow(more)).min(LONGEST_WAIT))
}

/// Whether the model does not work for this agent now. Any other refusal is about the one call, such as 400.
fn has_failed(status: u16) -> bool {
    matches!(status, 401 | 402 | 403 | 408 | 429 | 500..)
}

/// What the model has against this whole account, and not against a call: the word for the log.
fn refusal(status: u16) -> Option<&'static str> {
    match status {
        401 | 403 => Some(NO_KEY),
        402 => Some(NO_MONEY),
        _ => None,
    }
}

/// How long the model asks to wait after too many calls. A date in place of the seconds is not read.
fn asked_wait(after: &str) -> Duration {
    Duration::from_secs(after.trim().parse().unwrap_or(0).min(LONGEST_WAIT))
}

/// Counts the failures in a row.
fn next_in(row: &AtomicU32, is_good: bool) {
    if is_good {
        row.store(0, Ordering::SeqCst);
    } else {
        row.fetch_add(1, Ordering::SeqCst);
    }
}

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
        let done = read_head(&mut from).and_then(|call| self.known(call)).and_then(|call| {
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

    /// The call without the secret word, if it had it: in the way of an address, or as the password for a tunnel.
    fn known(&self, mut call: Call) -> Result<Call, No> {
        let is_same = |given: &str, all: &str| Hash::of(given.as_bytes()) == Hash::of(all.as_bytes());
        if call.method == "CONNECT" {
            let asked = basic(&format!("{NAME}:{}", self.secret));
            if call.headers.get("proxy-authorization").is_some_and(|given| is_same(given, &asked)) {
                return Ok(call);
            }
        } else if let Some((given, path)) = call.path.strip_prefix('/').and_then(|path| path.split_once('/'))
            && is_same(given, &self.secret)
        {
            call.path = format!("/{path}");
            return Ok(call);
        }
        // Nothing of the call stands in the log, because a word that is almost right could be in it.
        Err(no(403, "this proxy answers only the agent that it was started for"))
    }

    fn note(&self, mut line: Value) {
        line["day"] = (self.today)().into();
        let is_limit = line["no"] == "limit";
        // It is written only once.
        let is_refusal = line["no"] == NO_KEY || line["no"] == NO_MONEY;
        let line = format!("{line}\n");
        let size = line.len() as u64;
        let is_full =
            self.inside.logged.fetch_add(size, Ordering::SeqCst).saturating_add(size) > self.most_log;
        // The runner looks for this one.
        let is_first = is_limit && !self.inside.is_over.swap(true, Ordering::SeqCst) || is_refusal;
        if !is_full || is_first {
            held(&self.log).write_all(line.as_bytes()).ok();
        }
    }

    /// Connects the agent with an allowed host. After the first words, what they say is between them.
    fn tunnel(&self, to: &str, from: &mut BufReader<&TcpStream>, caller: &TcpStream) -> Result<(), No> {
        let (host, port) = to.rsplit_once(':').unwrap_or((to, ""));
        if !may_reach(host, port.parse().unwrap_or_default(), &self.hosts) {
            return Err(no(403, format!("the host `{}` is not allowed on this computer", shown(to))));
        }
        let far = self.connect(host)?;
        self.note(json!({"host": host}));
        if (&*caller).write_all(b"HTTP/1.1 200 OK\r\n\r\n").is_err() {
            return Ok(());
        }
        // The tunnel is open for the agent, so only the log can say why it ends.
        match hello::to(host, from) {
            Ok(first) => {
                if (&far).write_all(&first).is_ok() {
                    join(from, caller, &far);
                }
            }
            Err(why) => self.note(json!({"no": "refused", "why": shown(&why)})),
        }
        Ok(())
    }

    /// A connection to a host whose every address may be called. It goes to the address that was looked at.
    fn connect(&self, host: &str) -> Result<TcpStream, No> {
        let found: Vec<SocketAddr> = (host, self.port)
            .to_socket_addrs()
            .map_err(|_| no(502, format!("`{host}` has no address")))?
            .collect();
        if !found.iter().all(|address| (self.may)(address.ip())) {
            return Err(no(403, format!("`{host}` leads to an address that {NOT_OPEN}")));
        }
        found
            .iter()
            .find_map(|address| TcpStream::connect_timeout(address, CONNECT).ok())
            .ok_or_else(|| no(502, format!("`{host}` does not answer")))
    }

    fn pass(&self, call: &Call, from: &mut BufReader<&TcpStream>, caller: &TcpStream) -> Result<(), No> {
        match (call.method.as_str(), call.path.as_str()) {
            ("POST", MODEL) => {
                let _room = self.room(call)?;
                self.ask_model(call, &read_body(call, from)?, caller)
            }
            ("GET" | "POST" | "DELETE", FACTS) => {
                let _room = self.room(call)?;
                self.ask_facts(call, &read_body(call, from)?, caller)
            }
            (method, path) if self.may_call(method, path) => {
                let _room = self.room(call)?;
                self.ask_facts(call, &read_body(call, from)?, caller)
            }
            _ => {
                let what = shown(&format!("{} {}", call.method, call.path));
                Err(no(403, format!("`{what}` is not allowed: only the model and `{FACTS}` answer here")))
            }
        }
    }

    /// Whether this is one of the calls that this agent has. Only what follows the address, after a `?`, is its own.
    fn may_call(&self, method: &str, path: &str) -> bool {
        let address = path.split('?').next().unwrap_or_default();
        Harness::CALLS.iter().any(|(name, by, at)| {
            *by == method && is_at(address, at) && self.calls.iter().any(|call| call == name)
        })
    }

    /// A place for the body of this call, if it is large.
    fn room(&self, call: &Call) -> Result<Option<Room<'_>>, No> {
        let size = call.headers.get("content-length").and_then(|size| size.parse::<u64>().ok());
        if size.is_none_or(|size| size < LARGE) {
            return Ok(None);
        }
        let before = self.inside.large.fetch_add(1, Ordering::SeqCst);
        let room = Room(&self.inside.large);
        if before >= MOST_LARGE {
            return Err(no(503, "too many large calls at the same time: try again when one has ended"));
        }
        Ok(Some(room))
    }

    fn ask_facts(&self, call: &Call, body: &[u8], caller: &TcpStream) -> Result<(), No> {
        let keeps = kept(
            call,
            &[
                "accept",
                "content-type",
                "mcp-session-id",
                "mcp-protocol-version",
                "last-event-id",
                "x-factkeep-protocol",
            ],
        );
        let body = matches!(call.method.as_str(), "POST" | "PUT").then_some(body);
        let mut answer =
            self.facts.pass(&call.method, &call.path, &keeps, body).map_err(|lost| no(502, lost.words))?;
        let names = ["content-type", "mcp-session-id"];
        let headers: Vec<_> = names.iter().filter_map(|name| Some((*name, answer.header(name)?))).collect();
        if write_head(caller, answer.status, &headers).is_ok() {
            stream(&mut answer.body, caller, |_| ()).ok();
        }
        Ok(())
    }

    /// Waits after failures in a row, or as long as the model asked for if that is longer.
    fn wait(&self) {
        let after_failures = (self.pause)(self.inside.failures.load(Ordering::SeqCst));
        let until = *held(&self.inside.not_before);
        let asked = until.map_or(Duration::ZERO, |until| until.saturating_duration_since(Instant::now()));
        thread::sleep(after_failures.max(asked));
    }

    /// Keeps what an answer means for the calls after it.
    fn heed(&self, answer: &Passed) {
        if let Some(kind) = refusal(answer.status)
            && !self.inside.is_refused.swap(true, Ordering::SeqCst)
        {
            self.note(json!({"no": kind}));
        }
        if answer.status == 429 {
            let asked = answer.header("retry-after").map_or(Duration::ZERO, asked_wait);
            *held(&self.inside.not_before) = Some(Instant::now() + asked);
        }
    }

    fn ask_model(&self, call: &Call, body: &[u8], caller: &TcpStream) -> Result<(), No> {
        let (body, most_written) = {
            let _one = held(&self.inside.reading);
            asked::checked(body, &self.model_name, self.most_written).map_err(|why| no(400, why))?
        };
        // This says something about the call and nothing about the day, so the agent can go on with a smaller one.
        if body.len() as u64 > self.limit / 2 {
            let limit = self.limit;
            return Err(no(413, format!("this call alone could use half of the {limit} tokens for a day")));
        }
        self.wait();
        if self.inside.is_refused.load(Ordering::SeqCst) {
            return Err(no(403, "the model takes no more calls of this account, so the work ends here"));
        }
        let most = most_tokens(body.len(), most_written);
        let (mut aside, mut is_failing) = (None, false);
        self.count(|used, today| {
            is_failing = used.day == today && used.failed >= MOST_FAILED;
            if !is_failing {
                aside = used.set_aside(today, most, self.limit);
            }
        })?;
        if is_failing {
            return Err(no(402, format!("{MOST_FAILED} calls to the model failed today, so no more go out")));
        }
        let aside = aside.ok_or_else(|| {
            no(402, format!("the limit of {} tokens for today has no room for this call", self.limit))
        })?;
        // From here on every way out leaves the count standing, unless the model gives a better one.
        let mut keeps = kept(call, &["accept", "content-type", "anthropic-version"]);
        let new_things = call.headers.get("anthropic-beta").and_then(|asked| asked::new_things(asked));
        keeps.extend(new_things.as_deref().map(|new| ("anthropic-beta", new)));
        let answer = self.model.pass("POST", "/v1/messages", &keeps, Some(body.as_bytes()));
        let is_good = answer.as_ref().is_ok_and(|answer| !has_failed(answer.status));
        next_in(&self.inside.failures, is_good);
        if let Ok(answer) = &answer {
            self.heed(answer);
        }
        if !is_good {
            // A computer without a network waits too, and does not use up what may fail at the model.
            let went_out = answer.as_ref().map_or_else(|lost| lost.went_out, |_| true);
            let back = |used: &mut Used| {
                if went_out { used.fail(&aside) } else { used.settle(aside.clone(), Some(0)) }
            };
            self.count(|used, _| back(used))?;
        }
        let mut answer = answer.map_err(|lost| no(502, lost.words))?;
        let counted = self.model_answers(&mut answer, caller)?;
        if is_good {
            self.count(|used, _| used.settle(aside, counted))?;
        }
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
        // A model that refuses a call has not begun with it. One that fails was counted before.
        if (400..500).contains(&answer.status) { Ok(Some(0)) } else { Ok(counts.end()) }
    }

    /// Reads the count, changes it and writes it, before anything else happens. A count that cannot be read is not
    /// taken for nothing.
    fn count(&self, change: impl FnOnce(&mut Used, &str)) -> Result<(), No> {
        let _one = held(&self.inside.counting);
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
            file.write_all(
                json!({"day": used.day, "tokens": used.tokens, "failed": used.failed}).to_string().as_bytes(),
            )?;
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

/// Whether so many calls failed today that no more go out, by the same count.
pub fn is_failing(place: &Path) -> bool {
    let used = std::fs::read(place.join(USED)).ok().and_then(|text| read_used(&text));
    used.is_some_and(|used| used.day == today() && used.failed >= MOST_FAILED)
}

fn read_used(text: &[u8]) -> Option<Used> {
    let value: Value = serde_json::from_slice(text).ok()?;
    // A count of an older version says nothing of failures.
    let failed = value.get("failed").map_or(Some(0), Value::as_u64)?;
    Some(Used {
        day: value.get("day")?.as_str()?.to_owned(),
        tokens: value.get("tokens")?.as_u64()?,
        failed: u32::try_from(failed).unwrap_or(u32::MAX),
    })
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

/// Whether an address is one of the list. Only the hash of a file can stand in one, as the server writes it.
fn is_at(address: &str, at: &str) -> bool {
    let Some(before) = at.strip_suffix("{sha}") else { return address == at };
    let is_hex = |letter: u8| matches!(letter, b'0'..=b'9' | b'a'..=b'f');
    address.strip_prefix(before).is_some_and(|sha| sha.len() == 64 && sha.bytes().all(is_hex))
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
