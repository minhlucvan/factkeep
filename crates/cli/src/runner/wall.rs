//! The wall around one agent, its proxy, and the end of all that stands behind it.
//!
//! macOS holds the wall: `sandbox-exec` puts it up, and nothing that was started behind it can leave it. The proxy stands
//! behind another one, on the one port that the wall of the agent leaves open. If the runner is killed, the proxy ends
//! with its input, and a third program, the keeper, ends what is left of the agent. Nobody can speak to the keeper.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant};

use super::guard::{apart, end_started};
use super::proxy;
use crate::settings;

const WALL: &str = "/usr/bin/sandbox-exec";
const ASKS: &str = "/usr/bin/osascript";
const PROFILE: &str = include_str!("wall.sb");
const PROXY_PROFILE: &str = include_str!("proxy.sb");
const BEHIND: &str = include_str!("behind.js");
/// Where a folder of `programs` can hold them, in the order in which they are looked for.
pub const INSIDE: [&str; 3] = ["node_modules/.bin", "bin", ""];
/// Where the programs of the system and of Homebrew lie.
const PATH: &str = "/opt/homebrew/bin:/usr/local/bin:/Library/Developer/CommandLineTools/usr/bin:/usr/bin:/bin:/usr/sbin:/sbin";
/// The libraries of the compiler, if its tools are there.
const SDK: &str = "/Library/Developer/CommandLineTools/SDKs/MacOSX.sdk";
/// The folder with a file for each wall of this agent of which nobody knows yet that nothing is left behind it.
const MARKS: &str = "walls";
/// A file beside them, which no agent may read. A program that may is an ordinary one.
const LOCK: &str = "lock";
const TO_BEGIN: Duration = Duration::from_secs(20);
/// So long may a program of the system take for one answer. Then it counts as failed, so it cannot hold up a Stop.
const PATIENCE: Duration = Duration::from_secs(20);
const LOOK: Duration = Duration::from_millis(10);
/// So often it is looked for more of them until a Stop counts as failed.
const LOOKS: usize = 20;

/// What an agent may use up. The runner looks at it, because macOS holds nobody to it.
pub struct Limits {
    pub memory_mb: u32,
    pub processes: u32,
}

/// One agent on this computer.
pub struct Place {
    /// A name without spaces that no other agent on this computer has.
    pub agent: String,
    /// The folder with everything that is kept of it.
    pub folder: PathBuf,
    /// The folders with the harness and what it runs on. The agent only reads them.
    pub programs: Vec<PathBuf>,
}

impl Place {
    pub fn work(&self) -> PathBuf {
        self.folder.join("work")
    }

    pub fn state(&self) -> PathBuf {
        self.folder.join("state")
    }

    pub fn home(&self) -> PathBuf {
        self.folder.join("home")
    }

    /// For what lasts only as long as one session.
    pub fn short(&self) -> PathBuf {
        self.folder.join("tmp")
    }
}

/// What runs behind the wall.
pub struct Inner<'a> {
    pub run: &'a [String],
    /// Its own settings. `{proxy}` and `{home}` in them stand for those of this session.
    pub env: &'a BTreeMap<String, String>,
    /// The grants of its profile for its environment. They are used as they are, never as a pattern.
    pub values: &'a BTreeMap<String, String>,
}

/// An agent behind its wall, and its proxy. All of it is gone when this is.
pub struct Walled {
    mark: PathBuf,
    folder: PathBuf,
    proxy: Child,
    keeper: Child,
    pub agent: Child,
    /// Where the proxy answers this agent, with its secret word.
    pub door: String,
}

/// Waits for a program, but not for ever.
fn done_within(
    mut command: Command,
    name: &str,
    input: String,
    patience: Duration,
) -> Result<String, String> {
    let begun = command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn();
    let mut program = begun.map_err(|error| format!("`{name}` cannot be started: {error}"))?;
    if let Some(mut into) = program.stdin.take() {
        thread::spawn(move || into.write_all(input.as_bytes()).ok());
    }
    let (said, complained) = (all_of(program.stdout.take()), all_of(program.stderr.take()));
    let until = Instant::now() + patience;
    let status = loop {
        match program.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < until => thread::sleep(LOOK),
            _ => {
                program.kill().ok();
                program.wait().ok();
                return Err(format!("`{name}` did not end within {} seconds", patience.as_secs()));
            }
        }
    };
    // What it started can hold its output open.
    let text = |from: Receiver<String>| from.recv_timeout(patience).unwrap_or_default();
    if status.success() {
        return Ok(text(said).trim().to_owned());
    }
    Err(format!("`{name}` failed: {}", text(complained).trim().lines().last().unwrap_or_default()))
}

fn all_of(from: Option<impl Read + Send + 'static>) -> Receiver<String> {
    let (tell, told) = channel();
    thread::spawn(move || {
        let mut all = Vec::new();
        from.map(|mut from| from.read_to_end(&mut all));
        tell.send(String::from_utf8_lossy(&all).into_owned()).ok();
    });
    told
}

/// Why no agent may run behind a wall here, if so.
pub fn problem() -> Option<String> {
    if let Some(why) = system_problem(std::env::consts::OS) {
        return Some(why);
    }
    #[cfg(unix)]
    if rustix::process::getuid().is_root() {
        return Some("root runs no agents: use an ordinary user of this computer".into());
    }
    missing(&[WALL, ASKS])
}

fn system_problem(system: &str) -> Option<String> {
    (system != "macos")
        .then(|| "an agent with a harness, such as DeepAgent, works only on a Mac for now".into())
}

fn missing(programs: &[&str]) -> Option<String> {
    programs.iter().find(|program| !Path::new(program).is_file()).map(|program| {
        format!("this Mac has no `{program}`, and without it nothing holds an agent, so none starts")
    })
}

/// A folder that holds programs for the agent, by its real place, or why it must not be one.
pub fn programs(folder: &Path) -> Result<PathBuf, String> {
    let shown = folder.display();
    let real = folder.canonicalize().map_err(|error| format!("`programs` names {shown}: {error}"))?;
    if !real.is_dir() || !folder.is_absolute() {
        return Err(format!("`programs` names {shown}: write the whole path of a folder"));
    }
    let settings = settings::folder().map_err(|error| error.to_string())?;
    let closed = [std::env::home_dir(), Some(settings.clone())];
    let is_around =
        closed.into_iter().flatten().any(|place| place.canonicalize().unwrap_or(place).starts_with(&real));
    if is_around || real.starts_with(settings.canonicalize().unwrap_or(settings)) {
        return Err(format!(
            "`programs` names {shown}, and the agent could read your own files or settings there: name only the folder \
             of the program"
        ));
    }
    Ok(real)
}

/// One program that runs: its number and when it began. A number is given again, but not with the same time.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Program {
    id: u32,
    began: String,
}

/// A program, and how much memory it takes up now, in KB.
type Seen = (Program, u64);

/// Everything that runs on this computer, or only this one.
fn running(only: Option<u32>) -> Result<Vec<Seen>, String> {
    let mut command = Command::new("/bin/ps");
    command.env("LC_ALL", "C");
    match only {
        Some(id) => command.args(["-p", &id.to_string()]),
        None => command.arg("-A"),
    };
    command.args(["-o", "pid=,state=,rss=,lstart="]);
    if only.is_some() {
        // It fails if there is no such program, and that is an answer.
        let told = command.stdin(Stdio::null()).output().map_err(|error| format!("`ps` failed: {error}"))?;
        return Ok(seen(&String::from_utf8_lossy(&told.stdout)));
    }
    let all = seen(&done_within(command, "ps", String::new(), PATIENCE)?);
    if all.is_empty() { Err("`ps` named no program".into()) } else { Ok(all) }
}

fn seen(told: &str) -> Vec<Seen> {
    let line = |line: &str| {
        let mut words = line.split_whitespace();
        let (id, state, memory) = (words.next()?.parse().ok()?, words.next()?, words.next()?.parse().ok()?);
        // One that has ended and waits for its parent does nothing any more.
        (!state.starts_with('Z'))
            .then(|| (Program { id, began: words.collect::<Vec<_>>().join(" ") }, memory))
    };
    told.lines().filter_map(line).collect()
}

/// Which of these stand behind one of the walls with these marks. macOS knows it, whatever a program did to its parents,
/// its group and its environment.
fn behind(folder: &Path, marks: &[PathBuf], of: &[&Program]) -> Result<BTreeSet<Program>, String> {
    if marks.is_empty() || of.is_empty() {
        return Ok(BTreeSet::new());
    }
    let is_apple = if cfg!(target_arch = "aarch64") { "1" } else { "0" };
    let mut command = Command::new(ASKS);
    command.args(["-l", "JavaScript", "-e", BEHIND, is_apple]).arg(folder.join(LOCK)).args(marks);
    let ids: Vec<String> = of.iter().map(|program| program.id.to_string()).collect();
    let told = done_within(command, "osascript", ids.join(" "), PATIENCE)?;
    let found = named(&told)?;
    Ok(of.iter().filter(|program| found.contains(&program.id)).map(|program| (*program).clone()).collect())
}

/// The numbers in an answer. Another answer than that of our own words is none.
fn named(told: &str) -> Result<BTreeSet<u32>, String> {
    let ids = told.strip_prefix("behind").map(|ids| ids.split_whitespace().map(str::parse).collect());
    ids.and_then(Result::ok).ok_or_else(|| "macOS does not say which programs stand behind a wall".into())
}

/// Ends all that stands behind these walls, and gives how many it were. Nothing else gets a signal.
fn end(folder: &Path, marks: &[PathBuf]) -> Result<usize, String> {
    let mut ended = 0;
    for _ in 0..LOOKS {
        let all = running(None)?;
        let found = behind(folder, marks, &all.iter().map(|(program, _)| program).collect::<Vec<_>>())?;
        if found.is_empty() {
            return Ok(ended);
        }
        // First none of them can start another one.
        found.iter().for_each(|program| _ = signal(program, Signal::Stop));
        ended += found.iter().filter(|program| signal(program, Signal::End)).count();
    }
    Err("it goes on starting programs, and not all of them could be ended".into())
}

#[derive(Clone, Copy)]
enum Signal {
    Stop,
    End,
}

/// Sends it only if the number still belongs to the same program. No program can leave its wall, so it then still stands
/// behind the same one.
fn signal(to: &Program, what: Signal) -> bool {
    let is_same = running(Some(to.id)).is_ok_and(|now| now.iter().any(|(program, _)| program == to));
    is_same && send(to.id, what)
}

#[cfg(unix)]
fn send(id: u32, what: Signal) -> bool {
    use rustix::process::{Pid, Signal as Known, kill_process};
    let what = match what {
        Signal::Stop => Known::STOP,
        Signal::End => Known::KILL,
    };
    let id = i32::try_from(id).ok().filter(|id| *id > 1).and_then(Pid::from_raw);
    id.is_some_and(|id| kill_process(id, what).is_ok())
}

#[cfg(not(unix))]
fn send(_id: u32, _what: Signal) -> bool {
    false
}

/// Ends whatever a runner that was killed left behind of this agent. If this fails, the agent may still work.
pub fn clear(folder: &Path) -> Result<(), String> {
    let lost = |error: std::io::Error| format!("the walls of this agent cannot be read: {error}");
    let marks = match std::fs::read_dir(folder.join(MARKS)) {
        Ok(marks) => {
            marks.map(|mark| mark.map(|mark| mark.path())).collect::<Result<Vec<_>, _>>().map_err(lost)?
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(lost(error)),
    };
    end_behind(folder, &marks)
}

/// Ends all behind these walls. Only then nobody looks for them any more.
pub fn end_behind(folder: &Path, marks: &[PathBuf]) -> Result<(), String> {
    end(folder, marks)?;
    marks.iter().for_each(|mark| _ = std::fs::remove_file(mark));
    Ok(())
}

/// What one agent uses now, seen from outside.
pub struct Watch {
    folder: PathBuf,
    mark: PathBuf,
    /// Those that were asked about. What stands outside stays there, and so does what stands inside.
    outside: BTreeSet<Program>,
    inside: BTreeSet<Program>,
}

impl Watch {
    /// Why it uses too much now, if so. A look that fails is as bad.
    pub fn over(&mut self, limits: &Limits) -> Option<String> {
        let (memory, count) = match self.look() {
            Ok(found) => found,
            Err(why) => return Some(format!("it is not known how much it uses: {why}")),
        };
        if memory > u64::from(limits.memory_mb) {
            return Some(format!("it used more than its `memory_mb`, {} MB", limits.memory_mb));
        }
        (count > limits.processes as usize)
            .then(|| format!("it ran more programs at a time than its `processes`, {}", limits.processes))
    }

    /// The memory in MB, and the number of programs.
    pub fn look(&mut self) -> Result<(u64, usize), String> {
        let all = running(None)?;
        let is_new = |program: &&Program| !self.outside.contains(program) && !self.inside.contains(program);
        let new: Vec<&Program> = all.iter().map(|(program, _)| program).filter(is_new).collect();
        let found = behind(&self.folder, std::slice::from_ref(&self.mark), &new)?;
        let is_there = |known: &Program| all.iter().any(|(program, _)| program == known);
        self.outside.extend(new.into_iter().filter(|program| !found.contains(program)).cloned());
        self.inside.extend(found);
        self.outside.retain(is_there);
        self.inside.retain(is_there);
        let ours = all.iter().filter(|(program, _)| self.inside.contains(program));
        Ok((ours.map(|(_, memory)| memory).sum::<u64>() / 1024, self.inside.len()))
    }
}

impl Walled {
    /// Starts the proxy and then the program behind the wall. `also` is one more program that it may run.
    pub fn start(
        place: &Place,
        plan: &proxy::Plan,
        inner: &Inner<'_>,
        also: Option<&Path>,
    ) -> Result<Self, String> {
        if let Some(why) = problem() {
            return Err(why);
        }
        let lost = |error: std::io::Error| format!("{} cannot be used: {error}", place.folder.display());
        std::fs::remove_dir_all(place.short()).ok();
        for folder in [place.work(), place.state(), place.home(), place.short(), place.folder.join(MARKS)] {
            std::fs::create_dir_all(&folder).map_err(lost)?;
        }
        // The wall goes by the real place of a file, so no link may stand in the way.
        let folder = place.folder.canonicalize().map_err(lost)?;
        let name = settings::new_instance("wall");
        let mark = folder.join(MARKS).join(&name);
        std::fs::write(&mark, "").map_err(lost)?;
        let secret = secret().map_err(lost)?;
        let plan = proxy::Plan {
            place: place.state(),
            secret: secret.clone(),
            beside: folder.clone(),
            ..plan.clone()
        };
        let own = std::env::current_exe().and_then(|own| own.canonicalize()).map_err(lost)?;
        let state = folder.join("state");
        let mut proxy = proxy_behind(&own, &state, &plan)?
            .spawn()
            .map_err(|error| format!("the proxy did not start: {error}"))?;
        let at = match is_ready(&mut proxy, &plan) {
            Ok(at) => at,
            Err(why) => {
                proxy.kill().ok();
                proxy.wait().ok();
                std::fs::remove_file(&mark).ok();
                return Err(why);
            }
        };
        // The keeper is there before the agent is, so nothing is ever left alone.
        let begun = keeper(&own, &folder, &mark).and_then(|mut keeper| {
            let agent = walled(place, &folder, &mark, at, &secret, inner, also).spawn();
            let agent = agent.map_err(|error| {
                keeper.kill().ok();
                keeper.wait().ok();
                format!("`{WALL}` cannot be started: {error}")
            })?;
            Ok((keeper, agent))
        });
        let (keeper, agent) = match begun {
            Ok(both) => both,
            Err(why) => {
                proxy.kill().ok();
                proxy.wait().ok();
                std::fs::remove_file(&mark).ok();
                return Err(why);
            }
        };
        let door = format!("http://{at}/{secret}");
        let mut walled = Self { mark, folder, proxy, keeper, agent, door };
        walled.is_known()?;
        Ok(walled)
    }

    /// Waits until macOS says that the program stands behind its wall. Where it does not say so, no Stop would find it.
    fn is_known(&mut self) -> Result<(), String> {
        let until = Instant::now() + TO_BEGIN;
        loop {
            // One that has ended has said why.
            if !matches!(self.agent.try_wait(), Ok(None)) || self.watch().look()?.1 > 0 {
                return Ok(());
            }
            if Instant::now() > until {
                return Err(
                    "macOS does not say that the agent stands behind its wall, so it was ended".into()
                );
            }
            thread::sleep(LOOK);
        }
    }

    pub fn watch(&self) -> Watch {
        let (folder, mark) = (self.folder.clone(), self.mark.clone());
        Watch { folder, mark, outside: BTreeSet::new(), inside: BTreeSet::new() }
    }
}

/// The proxy with its own wall around it.
fn proxy_behind(own: &Path, state: &Path, plan: &proxy::Plan) -> Result<Command, String> {
    let mut command = in_proxy_wall(own, state, &[port_of(&plan.model)?, port_of(&plan.facts)?]);
    command.args(["runner", "proxy"]).env_clear();
    apart(&mut command);
    command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    Ok(command)
}

/// This one program behind the wall of a proxy, with this one folder and these ports.
fn in_proxy_wall(own: &Path, state: &Path, ports: &[String]) -> Command {
    let mut command = Command::new(WALL);
    for (name, value) in [("SELF", own), ("STATE", state)] {
        let mut word = std::ffi::OsString::from(format!("{name}="));
        word.push(value);
        command.arg("-D").arg(word);
    }
    command.args(["-p", &PROXY_PROFILE.replace(";PORTS", &ports.join(" "))]).arg(own);
    command
}

/// The port of this address, as a rule of a wall. macOS knows only this computer and every computer.
fn port_of(address: &str) -> Result<String, String> {
    let wrong = || format!("`{address}` is no address that a proxy can call");
    let (scheme, rest) = address.split_once("://").ok_or_else(wrong)?;
    let host = rest.split('/').next().unwrap_or_default();
    // An address of the newest kind has colons too, but within its brackets.
    let (name, port) = match host.rsplit_once(':').filter(|(_, port)| !port.ends_with(']')) {
        Some((name, port)) => (name, port.parse::<u16>().map_err(|_| wrong())?),
        None => (host, if scheme == "https" { 443 } else { 80 }),
    };
    let to = if matches!(name, "localhost" | "127.0.0.1" | "[::1]") { "localhost" } else { "*" };
    Ok(format!("(remote tcp \"{to}:{port}\")"))
}

/// Starts the program that ends what is left of an agent when its runner is gone.
fn keeper(own: &Path, folder: &Path, mark: &Path) -> Result<Child, String> {
    let lost = |error: std::io::Error| format!("the keeper of the agent did not start: {error}");
    let mut command = Command::new(own);
    command.args(["runner", "keeper"]).stdout(Stdio::null()).stderr(Stdio::null());
    apart(&mut command);
    let mut keeper = command.stdin(Stdio::piped()).spawn().map_err(lost)?;
    let mut line = serde_json::to_vec(&(folder, mark)).map_err(|error| error.to_string())?;
    line.push(b'\n');
    if let Some(into) = &mut keeper.stdin {
        into.write_all(&line).map_err(lost)?;
    }
    Ok(keeper)
}

/// Waits until the runner is gone, ends what is left behind the wall that it was told, and gives the code that the program
/// ends with.
pub fn keep() -> i32 {
    let mut runner = BufReader::new(std::io::stdin());
    let mut line = String::new();
    let told = runner.read_line(&mut line).ok();
    let Some((folder, mark)) = told.and_then(|_| serde_json::from_str::<(PathBuf, PathBuf)>(&line).ok())
    else {
        eprintln!("only `factkeep runner` starts this");
        return 1;
    };
    std::io::copy(&mut runner, &mut std::io::sink()).ok();
    // The runner takes the mark away when it has done this itself.
    i32::from(mark.exists() && end_behind(&folder, &[mark]).is_err())
}

/// The program with its wall around it, and with nothing of the environment of the runner.
fn walled(
    place: &Place,
    folder: &Path,
    mark: &Path,
    at: SocketAddr,
    secret: &str,
    inner: &Inner<'_>,
    also: Option<&Path>,
) -> Command {
    let mut command = Command::new("/usr/bin/nice");
    command.args(["-n", "10", WALL]);
    let mut set = |name: &str, value: &Path| {
        let mut word = std::ffi::OsString::from(format!("{name}="));
        word.push(value);
        command.arg("-D").arg(word);
    };
    let [work, home, short] = ["work", "home", "tmp"].map(|name| folder.join(name));
    set("WORK", &work);
    set("HOME", &home);
    set("TMP", &short);
    set("MARK", mark);
    set("PORT", Path::new(&at.port().to_string()));
    let (mut programs, mut ancestors) = (String::new(), String::new());
    for (n, program) in place.programs.iter().map(PathBuf::as_path).chain(also).enumerate() {
        set(&format!("PROGRAM_{n}"), program);
        programs += &format!("(subpath (param \"PROGRAM_{n}\")) ");
        ancestors += &format!("(path-ancestors (param \"PROGRAM_{n}\")) ");
    }
    let profile = PROFILE.replace(";PROGRAMS", &programs).replace(";ANCESTORS", &ancestors);
    command.args(["-p", &profile]).args(inner.run);

    let door = format!("http://{at}/{secret}");
    let through = format!("http://{}:{secret}@{at}", proxy::NAME);
    let ways = place
        .programs
        .iter()
        .flat_map(|folder| INSIDE.map(|inside| folder.join(inside).display().to_string()));
    let path: Vec<String> = ways.chain([PATH.to_owned()]).collect();
    let here = |path: &Path| path.display().to_string();
    command.env_clear();
    for (name, value) in inner.env {
        command.env(name, value.replace("{proxy}", &door).replace("{home}", &here(&home)));
    }
    for (name, value) in inner.values {
        command.env(name, value);
    }
    for name in ["http_proxy", "https_proxy", "all_proxy", "HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY"] {
        command.env(name, &through);
    }
    command.envs([("no_proxy", "127.0.0.1"), ("NO_PROXY", "127.0.0.1"), ("LANG", "en_US.UTF-8")]);
    // The settings of Git for the whole computer are closed, and Git stops at a file that it may not read. The compiler
    // asks a service for the place of its libraries, and nobody answers.
    command.envs([("GIT_CONFIG_NOSYSTEM", "1"), ("SDKROOT", SDK)]);
    command.envs([("PATH", path.join(":")), ("HOME", here(&home)), ("TMPDIR", here(&short))]);
    apart(&mut command);
    command.current_dir(&work).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    command
}

/// A word that nobody can guess.
fn secret() -> std::io::Result<String> {
    let mut bytes = [0; 24];
    std::fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// Tells the proxy what it may do, and waits until it listens.
fn is_ready(proxy: &mut Child, plan: &proxy::Plan) -> Result<SocketAddr, String> {
    let mut line = serde_json::to_vec(plan).map_err(|error| error.to_string())?;
    line.push(b'\n');
    if let Some(into) = &mut proxy.stdin {
        into.write_all(&line).map_err(|error| format!("the proxy did not start: {error}"))?;
    }
    let (tell, told) = channel();
    if let Some(from) = proxy.stdout.take() {
        thread::spawn(move || {
            let mut line = String::new();
            BufReader::new(from).read_line(&mut line).ok();
            tell.send(line).ok();
        });
    }
    let said = told.recv_timeout(TO_BEGIN).unwrap_or_default();
    if let Some(at) = said.strip_prefix(proxy::READY).and_then(|at| at.trim().parse().ok()) {
        return Ok(at);
    }
    // It names no key in what it says.
    let mut why = String::new();
    proxy.kill().ok();
    if let Some(from) = proxy.stderr.take() {
        BufReader::new(from).read_line(&mut why).ok();
    }
    Err(format!("the proxy did not start: {}", why.trim()))
}

impl Drop for Walled {
    fn drop(&mut self) {
        // First its only way out. What is missed after that has no model, no login and no network.
        self.proxy.kill().ok();
        self.proxy.wait().ok();
        // Then what this runner started, and whatever left it.
        end_started(&mut self.agent);
        let gone = end_behind(&self.folder, std::slice::from_ref(&self.mark));
        // Its input ends now. If something is left, it tries once more.
        drop(self.keeper.stdin.take());
        if gone.is_ok() {
            self.keeper.wait().ok();
        }
        // Nobody hears that a Stop is done before [`clear`] did what failed here.
        if let Err(why) = gone {
            eprintln!("A program of an agent could not be ended, and may still work: {why}");
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn a_program_that_hangs_holds_up_nothing() {
        let shell = |words: &str, patience| {
            let mut command = Command::new("/bin/sh");
            command.args(["-c", words]);
            done_within(command, "ps", "given".into(), patience)
        };
        let begun = Instant::now();
        let why = shell("sleep 30", Duration::from_millis(200)).unwrap_err();
        assert!(why.contains("`ps` did not end") && begun.elapsed() < Duration::from_secs(10), "{why}");
        assert_eq!(shell("cat", PATIENCE), Ok("given".into()));
        assert_eq!(shell("echo no >&2; exit 1", PATIENCE).unwrap_err(), "`ps` failed: no");
    }

    /// Scenario: agent-wall: Not on a Mac
    #[test]
    fn it_works_only_on_a_mac() {
        assert_eq!(system_problem("macos"), None);
        for system in ["linux", "windows"] {
            assert!(system_problem(system).unwrap().contains("only on a Mac"), "{system}");
        }
    }

    /// Scenario: agent-wall: No wall on this computer
    #[test]
    fn without_the_programs_of_the_system_nothing_starts() {
        assert_eq!(missing(&["/bin/sh"]), None);
        assert!(missing(&["/bin/sh", "/not/there"]).unwrap().contains("`/not/there`"));
        assert_eq!(named("behind 7 12"), Ok([7, 12].into()));
        assert_eq!(named("behind "), Ok(BTreeSet::new()));
        for wrong in ["", "undefined", "behind seven"] {
            assert!(named(wrong).unwrap_err().contains("does not say"), "{wrong}");
        }
    }

    /// Scenario: agent-wall: A fault in the proxy
    #[test]
    fn the_proxy_may_call_only_the_ports_that_it_needs() {
        for (address, rule) in [
            ("https://api.example/anthropic", "*:443"),
            ("https://api.example:8443/anthropic", "*:8443"),
            ("http://127.0.0.1:7700", "localhost:7700"),
            ("http://localhost/x:9", "localhost:80"),
            ("http://[::1]:7700/a", "localhost:7700"),
            ("https://[2001:db8::1]", "*:443"),
        ] {
            assert_eq!(port_of(address), Ok(format!("(remote tcp \"{rule}\")")), "{address}");
        }
        for wrong in ["api.example", "http://localhost:x\") (allow default", "http://a:99999"] {
            assert!(port_of(wrong).is_err(), "{wrong}");
        }
    }

    /// Scenario: agent-wall: A fault in the proxy
    #[cfg(target_os = "macos")]
    #[test]
    fn a_fault_in_the_proxy_gets_no_file_and_no_program() {
        let place = tempfile::tempdir().unwrap();
        let folder = place.path().canonicalize().unwrap();
        let state = folder.join("state");
        std::fs::create_dir(&state).unwrap();
        for file in [state.join("mine"), folder.join("beside")] {
            std::fs::write(file, "invented").unwrap();
        }
        // An ordinary program takes the place of the proxy, as one that somebody took over.
        let does = |program: &str, words: &[&str]| {
            let mut command = in_proxy_wall(Path::new(program), &state, &[]);
            command.args(words).stdin(Stdio::null()).output().unwrap().status.success()
        };
        let at = |path: PathBuf| path.display().to_string();
        assert!(does("/bin/cat", &[&at(state.join("mine"))]), "its own folder must be open");
        assert!(!does("/bin/cat", &[&at(folder.join("beside"))]));
        assert!(!does("/bin/ls", &[&at(folder.clone())]));
        assert!(does("/usr/bin/touch", &[&at(state.join("new"))]));
        assert!(!does("/usr/bin/touch", &[&at(folder.join("new"))]));
        assert!(!does("/usr/bin/env", &["/usr/bin/true"]), "it started a program");
    }

    /// Scenario: agent-wall: Keys of other programs
    #[cfg(target_os = "macos")]
    #[test]
    fn a_fault_in_the_proxy_gets_no_settings_of_other_programs() {
        let place = tempfile::tempdir().unwrap();
        let state = place.path().canonicalize().unwrap();
        // This test is the other program, and each one has a `PATH`. `perl` only starts another one, which no proxy may.
        let me = std::process::id().to_string();
        let words = ["-e", super::super::walls::ASKS, &me, "PATH="];
        let all = std::fs::read_dir("/usr/bin").unwrap().flatten().map(|file| file.path());
        let perl =
            all.into_iter().find(|path| path.to_string_lossy().starts_with("/usr/bin/perl5.")).unwrap();
        let said = |mut command: Command| {
            let output = command.args(words).stdin(Stdio::null()).output().unwrap();
            assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
            String::from_utf8(output.stdout).unwrap()
        };
        assert_eq!(said(Command::new(&perl)), "own read", "without a wall it can be read");
        assert_eq!(said(in_proxy_wall(&perl, &state, &[])), "own ", "it may ask only about itself");
    }

    /// Scenario: agent-wall: The number of a program is given again
    #[test]
    fn a_number_that_was_given_again_is_another_program() {
        let told = "  7 Ss 2048 Tue Dec 29 13:00:01 2026\n 8 Z 0 Tue Dec 29 13:00:01 2026\nwrong\n";
        let known = seen(told);
        assert_eq!(known.len(), 1, "one that has ended does nothing any more");
        let again = seen("7 S 2048 Tue Dec 29 13:00:02 2026");
        assert!(known[0].0.id == again[0].0.id && known[0].0 != again[0].0);
        // The number of this test with another time belongs to nobody, so nothing is sent.
        let me = Program { id: std::process::id(), began: "Tue Dec 29 13:00:01 2020".into() };
        assert!(running(Some(me.id)).unwrap().iter().all(|(now, _)| now.id == me.id && *now != me));
        assert!(!signal(&me, Signal::Stop), "or this test would stand still now");
    }

    /// Scenario: agent-wall: A folder with too much in it
    #[test]
    fn a_folder_of_programs_holds_nothing_of_the_person() {
        let home = std::env::home_dir().unwrap();
        for wide in [Path::new("/"), &home, home.parent().unwrap()] {
            assert!(programs(wide).unwrap_err().contains("your own files"), "{}", wide.display());
        }
        assert!(programs(Path::new("/not/there")).unwrap_err().contains("/not/there"));
        assert_eq!(programs(Path::new("/usr/bin")), Ok("/usr/bin".into()));
    }
}
