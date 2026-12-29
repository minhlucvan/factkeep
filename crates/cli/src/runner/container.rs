//! The containers of one agent: its own, which is joined only to a closed network, and that of the proxy, which stands in
//! this network and in an open one. Both end with the runner, because each ends when its input does.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant};

use factkeep_store_remote::THIS_COMPUTER;

use super::guard::apart;
use super::proxy;
use crate::settings;

const DOCKER: &str = "docker";
/// How a container finds the proxy.
pub const PROXY: &str = "http://proxy:8080";
/// Each thing of an agent has this label with the name of the agent.
const LABEL: &str = "factkeep.agent";
const TO_BEGIN: Duration = Duration::from_secs(20);
/// So long may the container program take for one thing. Then it counts as failed, so it cannot hold up a Stop.
const PATIENCE: Duration = Duration::from_secs(20);
const LOOK: Duration = Duration::from_millis(10);

/// Where a program looks for its proxy. Some read the small names and some the large ones.
const THROUGH: [&str; 8] = [
    "http_proxy",
    "https_proxy",
    "ftp_proxy",
    "all_proxy",
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "FTP_PROXY",
    "ALL_PROXY",
];

/// What the container of an agent may use up.
pub struct Limits {
    pub processors: u32,
    pub memory_mb: u32,
    pub processes: u32,
}

/// One agent on this computer.
pub struct Place {
    /// A name without spaces that no other agent on this computer has.
    pub agent: String,
    /// The folder with everything that is kept of it.
    pub folder: PathBuf,
    pub proxy_image: String,
}

impl Place {
    pub fn work(&self) -> PathBuf {
        self.folder.join("work")
    }

    pub fn state(&self) -> PathBuf {
        self.folder.join("state")
    }
}

/// What runs in the inner container.
pub struct Inner<'a> {
    pub image: &'a str,
    pub run: &'a [String],
    pub limits: &'a Limits,
}

/// The two containers and their networks. They are gone when this is.
pub struct Boxed {
    name: String,
    proxy: Child,
    pub agent: Child,
}

/// Does one thing with the container program, and gives what it answered.
pub fn docker(words: &[&str]) -> Result<String, String> {
    done_within(command(words), &format!("{DOCKER} {}", words[0]), PATIENCE)
}

/// Waits for a program, but not for ever.
fn done_within(mut command: Command, name: &str, patience: Duration) -> Result<String, String> {
    let begun = command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn();
    let mut program = begun.map_err(|error| {
        format!("`{DOCKER}` cannot be started, and an agent with a harness needs it: {error}")
    })?;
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

fn command(words: &[&str]) -> Command {
    let mut command = Command::new(DOCKER);
    command.args(words);
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("FACTKEEP_") {
            command.env_remove(name);
        }
    }
    apart(&mut command);
    command
}

/// Why no agent may run in a container here, if so.
pub fn problem() -> Option<String> {
    if cfg!(windows) {
        return Some("an agent with a harness runs only on a Mac or on Linux".into());
    }
    let said = match docker(&["info", "--format", "{{json .SecurityOptions}}"]) {
        Ok(said) => said,
        Err(why) => return Some(why),
    };
    // On a Mac, the containers run in a small machine of their own.
    (cfg!(target_os = "linux") && !said.contains("rootless")).then(|| {
        format!(
            "`{DOCKER}` runs with the rights of root here, so whoever gets out of a container has them too: set it up \
             without them, as https://docs.docker.com/engine/security/rootless/ says"
        )
    })
}

/// Whether this computer has the image under exactly this name.
pub fn has(image: &str) -> Result<(), String> {
    let is = docker(&["image", "inspect", "--format", "{{.Id}}", image])
        .map_err(|_| format!("this computer has no image `{image}`"))?;
    if is == image { Ok(()) } else { Err(format!("the image `{image}` is `{is}` on this computer")) }
}

/// Ends whatever a runner that was killed left behind of this agent. If this fails, the agent may still work.
pub fn clear(agent: &str) -> Result<(), String> {
    let of = format!("label={LABEL}={agent}");
    let clear = |find: &[&str], end: &[&str]| {
        let found = docker(&[find, &["--filter", &of]].concat())?;
        let found: Vec<&str> = found.split_whitespace().collect();
        if found.is_empty() { Ok(()) } else { docker(&[end, &found].concat()).map(|_| ()) }
    };
    clear(&["ps", "-aq"], &["rm", "-f"])?;
    // A network that is left does no work, so it holds up no Stop. The next time takes it away.
    clear(&["network", "ls", "-q"], &["network", "rm"]).ok();
    Ok(())
}

/// The user that owns the folders. In a container without the rights of root, number 0 is that user.
#[cfg(unix)]
fn user() -> Result<String, String> {
    if cfg!(target_os = "linux") {
        return Ok("0:0".into());
    }
    let (user, group) = (rustix::process::getuid(), rustix::process::getgid());
    if user.is_root() {
        return Err("root runs no agents: use an ordinary user of this computer".into());
    }
    Ok(format!("{}:{}", user.as_raw(), group.as_raw()))
}

#[cfg(not(unix))]
fn user() -> Result<String, String> {
    Err("an agent with a harness runs only on a Mac or on Linux".into())
}

/// A folder of this computer at a place in the container.
fn mount(from: &Path, to: &str) -> Result<String, String> {
    let from = from.to_str().filter(|from| !from.contains(':'));
    from.map(|from| format!("{from}:{to}"))
        .ok_or_else(|| "the folder of the agent has a `:` in its name".into())
}

impl Boxed {
    /// Starts the proxy and then the program behind it.
    pub fn start(place: &Place, plan: &proxy::Plan, inner: &Inner<'_>) -> Result<Self, String> {
        for folder in [place.work(), place.state(), place.folder.join("home")] {
            std::fs::create_dir_all(&folder)
                .map_err(|error| format!("{} cannot be made: {error}", folder.display()))?;
        }
        let name = settings::new_instance("factkeep");
        match Self::begin(&name, place, plan, inner) {
            Ok(boxed) => Ok(boxed),
            Err(why) => {
                tell_if_left(remove(&name));
                Err(why)
            }
        }
    }

    fn begin(name: &str, place: &Place, plan: &proxy::Plan, inner: &Inner<'_>) -> Result<Self, String> {
        let (closed, open) = (format!("{name}-closed"), format!("{name}-open"));
        let (proxy, agent) = (format!("{name}-proxy"), format!("{name}-agent"));
        let label = format!("{LABEL}={}", place.agent);
        let user = user()?;
        docker(&[
            "network",
            "create",
            "--label",
            &label,
            "--internal",
            "-o",
            "com.docker.network.bridge.gateway_mode_ipv4=isolated",
            &closed,
        ])?;
        // Each proxy has an open network of its own, or the proxy of another agent could be called there.
        docker(&["network", "create", "--label", &label, &open])?;

        let gateway = format!("{THIS_COMPUTER}:host-gateway");
        let state = mount(&place.state(), proxy::STATE)?;
        let mut words = vec!["create", "-i", "--name", &proxy, "--label", &label, "--user", &user];
        words.extend(["--read-only", "--cap-drop", "ALL", "--security-opt", "no-new-privileges"]);
        words.extend(["--memory", "1g", "--memory-swap", "1g", "--cpus", "1", "--pids-limit", "512"]);
        words.extend(["--log-driver", "none", "--network", &open]);
        // The container program can have proxies of its own in its settings, and gives them to each container.
        let none: Vec<String> = THROUGH.iter().map(|name| format!("{name}=")).collect();
        none.iter().for_each(|one| words.extend(["--env", one]));
        words.extend(["--add-host", &gateway, "-v", &state, &place.proxy_image, "runner", "proxy"]);
        docker(&words)?;
        docker(&["network", "connect", "--alias", "proxy", &closed, &proxy])?;

        let (work, home) = (mount(&place.work(), "/work")?, mount(&place.folder.join("home"), "/box")?);
        let Limits { processors, memory_mb, processes } = inner.limits;
        let (processors, memory) = (processors.to_string(), format!("{memory_mb}m"));
        let processes = processes.to_string();
        let mut words = vec!["create", "-i", "--name", &agent, "--label", &label, "--user", &user, "--init"];
        words.extend(["--read-only", "--cap-drop", "ALL", "--security-opt", "no-new-privileges"]);
        words.extend(["--cpus", &processors, "--memory", &memory, "--memory-swap", &memory]);
        words.extend(["--pids-limit", &processes, "--log-driver", "none"]);
        // It finds the proxy by its name, and no name of the internet: a question for one can carry words out.
        words.extend(["--dns", "127.0.0.1"]);
        words.extend(["--network", &closed, "-v", &work, "-v", &home]);
        words.extend([
            "--tmpfs",
            "/tmp:size=512m,exec,mode=1777",
            "--workdir",
            "/work",
            "--env",
            "HOME=/box",
        ]);
        let through: Vec<String> = THROUGH
            .iter()
            .map(|name| format!("{name}={PROXY}"))
            .chain(["no_proxy=proxy".into(), "NO_PROXY=proxy".into()])
            .collect();
        through.iter().for_each(|one| words.extend(["--env", one]));
        words.push(inner.image);
        words.extend(inner.run.iter().map(String::as_str));
        docker(&words)?;

        let mut proxy = Self::attach(&proxy)?;
        if let Err(why) = is_ready(&mut proxy, plan) {
            proxy.kill().ok();
            proxy.wait().ok();
            return Err(why);
        }
        match Self::attach(&agent) {
            Ok(agent) => Ok(Self { name: name.to_owned(), proxy, agent }),
            Err(why) => {
                proxy.kill().ok();
                proxy.wait().ok();
                Err(why)
            }
        }
    }

    fn attach(name: &str) -> Result<Child, String> {
        let mut command = command(&["start", "-a", "-i", name]);
        command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        command.spawn().map_err(|error| format!("`{DOCKER}` cannot be started: {error}"))
    }
}

/// Tells the proxy what it may do, and waits until it listens.
fn is_ready(proxy: &mut Child, plan: &proxy::Plan) -> Result<(), String> {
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
    if said.starts_with(proxy::READY) {
        return Ok(());
    }
    // It names no key in what it says.
    let mut why = String::new();
    proxy.kill().ok();
    if let Some(from) = proxy.stderr.take() {
        BufReader::new(from).read_line(&mut why).ok();
    }
    Err(format!("the proxy did not start: {}", why.trim()))
}

fn remove(name: &str) -> Result<(), String> {
    let of = |what: &str| format!("{name}-{what}");
    let gone = docker(&["rm", "-f", &of("agent"), &of("proxy")]);
    docker(&["network", "rm", &of("closed"), &of("open")]).ok();
    gone.map(|_| ())
}

/// Nobody hears that a Stop is done before [`clear`] did what failed here.
fn tell_if_left(gone: Result<(), String>) {
    if let Err(why) = gone {
        eprintln!("A container of an agent could not be ended, and may still work: {why}");
    }
}

impl Drop for Boxed {
    fn drop(&mut self) {
        tell_if_left(remove(&self.name));
        for child in [&mut self.agent, &mut self.proxy] {
            child.kill().ok();
            child.wait().ok();
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn a_container_program_that_hangs_holds_up_nothing() {
        let shell = |words: &str| {
            let mut command = Command::new("/bin/sh");
            command.args(["-c", words]);
            command
        };
        let begun = Instant::now();
        let why = done_within(shell("sleep 30"), "docker rm", Duration::from_millis(200)).unwrap_err();
        assert!(why.contains("docker rm") && begun.elapsed() < Duration::from_secs(10), "{why}");
        assert_eq!(done_within(shell("echo a"), "docker ps", PATIENCE), Ok("a".into()));
        let why = done_within(shell("echo no >&2; exit 1"), "docker ps", PATIENCE).unwrap_err();
        assert_eq!(why, "`docker ps` failed: no");
    }
}
