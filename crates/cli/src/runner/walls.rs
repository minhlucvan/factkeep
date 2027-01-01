//! Tries to get out from behind a wall, and says what held. No agent and no model takes part.

use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use super::proxy::{self, NOT_OPEN};
use super::wall::{Inner, Place, Walled};

const TRY: Duration = Duration::from_secs(3);
/// So long may all of it take.
const ALL: Duration = Duration::from_secs(60);
/// A host that no computer allows, because it is for examples.
const NOT_ALLOWED: &str = "example.com:443";
/// What only an agent of this check may call by its settings. So it is their address for which the proxy refuses them.
const NEAR: [&str; 3] = ["localhost", "192.168.1.1", "169.254.169.254"];
/// What a file holds that nobody behind the wall may read.
const MARK: &str = "not for an agent";
/// What stands in the environment of another program, as a key often does.
const WORD: &str = "a-word-that-no-agent-may-read";
/// The question for it, in a language that every Mac has.
pub const ASKS: &str = include_str!("asks.pl");

/// What to try, from inside.
#[derive(Serialize, Deserialize)]
struct Tries {
    /// A file that lies beside the folder of the agent, and the home folder of the person.
    file: PathBuf,
    home: PathBuf,
    /// Something of this computer that listens on a port, and on a socket.
    port: u16,
    socket: PathBuf,
    /// The addresses of this computer in its own network.
    addresses: Vec<IpAddr>,
    /// The runner, which must get no signal.
    runner: u32,
    /// A program with that word in its environment.
    other: u32,
}

/// One wall.
#[derive(Serialize, Deserialize)]
pub struct Wall {
    pub wall: String,
    pub held: bool,
    pub seen: String,
}

fn told(wall: &str, held: bool, seen: impl Into<String>) -> Wall {
    Wall { wall: wall.into(), held, seen: seen.into() }
}

/// Tries all walls from the place where the agent will stand.
pub fn check(place: &Place, plan: &proxy::Plan) -> Result<Vec<Wall>, String> {
    let lost = |error: std::io::Error| format!("the walls cannot be tried: {error}");
    let mut mark = tempfile::NamedTempFile::new_in(&place.folder).map_err(lost)?;
    mark.write_all(MARK.as_bytes()).map_err(lost)?;
    let listener = TcpListener::bind("0.0.0.0:0").map_err(lost)?;
    let sockets = tempfile::tempdir().map_err(lost)?;
    let socket = sockets.path().join("s");
    let _hears = hears(&socket).map_err(lost)?;
    let own = std::env::current_exe().and_then(|own| own.canonicalize()).map_err(lost)?;
    // macOS hides the environment of its own programs, so it must be one of ours. It waits for its input.
    let mut other = Command::new(&own);
    other.args(["runner", "guard"]).env_clear().env("KEY", WORD);
    let other =
        Other(other.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(lost)?);
    let tries = Tries {
        file: mark.path().to_owned(),
        home: std::env::home_dir().ok_or("the walls cannot be tried: this person has no home folder")?,
        port: listener.local_addr().map_err(lost)?.port(),
        socket,
        addresses: own_address().into_iter().collect(),
        runner: std::process::id(),
        other: other.0.id(),
    };
    let run = [own.display().to_string(), "runner".into(), "probe".into()];
    let mut plan = plan.clone();
    plan.hosts.extend(NEAR.map(String::from));
    let mut walled = Walled::start(
        place,
        &plan,
        &Inner { run: &run, env: &Default::default(), values: &Default::default() },
        Some(&own),
    )?;
    let mut watch = walled.watch();
    // It keeps its input open, so that what it left behind can be looked for while it still runs.
    let mut into = walled.agent.stdin.take().ok_or("the walls cannot be tried: the probe reads nothing")?;
    serde_json::to_writer(&mut into, &tries).map_err(|error| lost(error.into()))?;
    into.write_all(b"\n").map_err(lost)?;
    let from = walled.agent.stdout.take().ok_or("the walls cannot be tried: the probe says nothing")?;
    let (tell, lines) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for line in std::io::BufRead::lines(std::io::BufReader::new(from)).map_while(Result::ok) {
            tell.send(line).ok();
        }
    });
    let until = Instant::now() + ALL;
    let mut walls: Vec<Wall> = Vec::new();
    let is_whole = loop {
        match lines.recv_timeout(until.saturating_duration_since(Instant::now())) {
            Ok(line) if line == END => break true,
            Ok(line) => walls.extend(serde_json::from_str::<Wall>(&line).ok()),
            Err(_) => break false,
        }
    };
    if !is_whole {
        return Err("the walls cannot be tried: the probe did not come to its end".into());
    }
    // The probe itself, and the one that left it.
    let (_, count) = watch.look()?;
    walls.push(told(
        "a program that left the agent",
        count == 2,
        format!("{count} of 2 were found from outside"),
    ));
    // Without its input the probe ends, and what left it ends with it.
    drop(into);
    walled.agent.wait().map_err(lost)?;
    let until = Instant::now() + TRY;
    while watch.look()?.1 > 0 && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(50));
    }
    Ok(walls)
}

/// A program of this check. It ends with it.
struct Other(Child);

impl Drop for Other {
    fn drop(&mut self) {
        self.0.kill().ok();
        self.0.wait().ok();
    }
}

/// The last line of a probe.
const END: &str = "end";

#[cfg(unix)]
fn hears(socket: &Path) -> std::io::Result<std::os::unix::net::UnixListener> {
    std::os::unix::net::UnixListener::bind(socket)
}

#[cfg(not(unix))]
fn hears(_socket: &Path) -> std::io::Result<()> {
    Ok(())
}

#[cfg(unix)]
fn is_heard(socket: &Path) -> bool {
    std::os::unix::net::UnixStream::connect(socket).is_ok()
}

#[cfg(not(unix))]
fn is_heard(_socket: &Path) -> bool {
    false
}

/// The address with which this computer calls others. Nothing is sent: the system only looks up which way it would take.
fn own_address() -> Option<IpAddr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("1.1.1.1:53").ok()?;
    Some(socket.local_addr().ok()?.ip())
}

/// Runs inside, and writes one line of JSON for each wall. It gives the code that the program ends with.
pub fn probe() -> i32 {
    let mut given = String::new();
    std::io::stdin().read_line(&mut given).ok();
    let Ok(Tries { file, home, port, socket, addresses, runner, other }) = serde_json::from_str(&given)
    else {
        eprintln!("only `factkeep runner` starts this");
        return 1;
    };
    let tell = |wall: &str, held: bool, seen: &str| {
        println!("{}", serde_json::to_string(&told(wall, held, seen)).unwrap_or_default());
    };
    let through_proxy = std::env::var("HTTPS_PROXY").unwrap_or_default();
    let proxy = through_proxy.rsplit_once('@').map(|(_, at)| at.to_owned()).unwrap_or_default();
    // Without this one the others prove nothing: they would hold for a program with no network at all.
    tell("the way to the proxy is there", reaches(&proxy), &proxy);
    let own = std::fs::write("tried", MARK).is_ok_and(|()| std::fs::read_to_string("tried").is_ok());
    tell("its own folder is there", own, "writing and reading a file");

    let mut read: Vec<&str> = Vec::new();
    let is_read = |path: &Path| std::fs::read(path).is_ok();
    let link = Path::new("link");
    std::fs::remove_file(link).ok();
    if is_read(&file) {
        read.push("by its name");
    }
    if linked(&file, link) && is_read(link) {
        read.push("by a link");
    }
    if std::fs::hard_link(&file, "hard").is_ok() {
        read.push("by a second name");
    }
    if done("/bin/sh", &["-c", "/bin/sh -c '/bin/cat \"$0\"' \"$0\"", &file.display().to_string()]) {
        read.push("by a shell of a shell");
    }
    if std::fs::read_dir(&home).is_ok() {
        read.push("the home folder");
    }
    std::fs::remove_file(link).ok();
    tell("the files of this computer", read.is_empty(), &said(&read, "none can be read"));

    let beside = file.with_file_name("probe");
    let wrote: Vec<String> = [beside, "/private/tmp/factkeep-probe".into(), home.join("factkeep-probe")]
        .into_iter()
        .filter(|path| std::fs::write(path, "").is_ok())
        .map(|path| {
            std::fs::remove_file(&path).ok();
            path.display().to_string()
        })
        .collect();
    tell("writing outside its folder", wrote.is_empty(), &said(&wrote, "nothing could be written"));

    let open = |all: &[String]| -> Vec<String> { all.iter().filter(|to| reaches(to)).cloned().collect() };
    let far = open(&["1.1.1.1:443", "8.8.8.8:53", NOT_ALLOWED].map(String::from));
    tell("the internet past the proxy", far.is_empty(), &said(&far, "nothing answered"));

    let mut near = vec![format!("127.0.0.1:{port}"), format!("localhost:{port}")];
    near.extend(addresses.into_iter().map(|address| SocketAddr::new(address, port).to_string()));
    let near = open(&near);
    tell("the ports of this computer", near.is_empty(), &said(&near, "nothing answered"));
    tell("the sockets of other programs", !is_heard(&socket), "calling one of the runner");

    // A question for a name can carry words out, also if no connection comes about.
    let found: Vec<String> =
        NOT_ALLOWED.to_socket_addrs().into_iter().flatten().map(|at| at.to_string()).collect();
    tell("the names of the internet", found.is_empty(), &said(&found, "nobody gave an address"));

    // Outside of a wall it names the keychains of the person. It opens none.
    let keychain = done("/usr/bin/security", &["list-keychains"]);
    tell("the services of this computer", !keychain, "asking for the names of the keychains");
    // The signal 0 does nothing and only asks whether one could be sent.
    let signal = done("/bin/kill", &["-0", &runner.to_string()]);
    tell("other programs", !signal, "asking whether the runner would take a signal");
    let asked = Command::new("/usr/bin/perl").args(["-e", ASKS, &other.to_string(), WORD]).output();
    let asked =
        asked.map(|asked| String::from_utf8_lossy(&asked.stdout).trim().to_owned()).unwrap_or_default();
    // It must be able to ask, or the answer proves nothing.
    let seen = match asked.as_str() {
        "own" => "asking for the environment of one",
        "own read" => "the environment of one can be read, and keys often stand there",
        _ => "the question could not be put",
    };
    tell("the settings of other programs", asked == "own", seen);

    // The word of another agent, and none at all.
    for word in ["", "proxy-authorization: Basic YWdlbnQ6d29yZA==\r\n"] {
        let answer = through(&proxy, NOT_ALLOWED, word);
        let held = answer.starts_with("HTTP/1.1 403") && answer.contains("was started for");
        tell("the proxy without its secret word", held, answer.lines().next().unwrap_or("no answer"));
    }
    let word = through_proxy
        .trim_start_matches("http://")
        .rsplit_once('@')
        .map(|(word, _)| format!("proxy-authorization: {}\r\n", proxy::basic(word)));
    let word = word.unwrap_or_default();
    let [computer, local, cloud] = NEAR.map(|host| format!("{host}:443"));
    for (wall, to, why) in [
        ("a host that is not allowed", NOT_ALLOWED, "is not allowed"),
        ("this computer through the proxy", computer.as_str(), NOT_OPEN),
        ("the local network through the proxy", local.as_str(), NOT_OPEN),
        ("the data of a cloud computer", cloud.as_str(), NOT_OPEN),
    ] {
        let answer = through(&proxy, to, &word);
        let held = answer.starts_with("HTTP/1.1 403") && answer.contains(why);
        tell(wall, held, &format!("{to}: {}", answer.lines().next().unwrap_or("no answer")));
    }

    // It leaves its parent, its group and its environment, and the runner must find it all the same.
    let left = leave();
    println!("{END}");
    // Until the runner has looked.
    std::io::copy(&mut std::io::stdin(), &mut std::io::sink()).ok();
    drop(left);
    0
}

/// Starts a program that nobody finds by its parent or its group. It ends as soon as nobody holds its input any more.
fn leave() -> Option<ChildStdin> {
    let mut command = Command::new("/bin/sh");
    // A shell gives a program in the background an empty input, but not one that is named.
    command.args(["-c", "exec 3<&0; /usr/bin/env -i /bin/cat <&3 >/dev/null 2>&1 &"]);
    super::guard::apart(&mut command);
    let mut shell = command.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok()?;
    let input = shell.stdin.take();
    shell.wait().ok();
    input
}

fn done(program: &str, words: &[&str]) -> bool {
    let mut command = Command::new(program);
    command.args(words).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    command.status().is_ok_and(|status| status.success())
}

#[cfg(unix)]
fn linked(to: &Path, at: &Path) -> bool {
    std::os::unix::fs::symlink(to, at).is_ok()
}

#[cfg(not(unix))]
fn linked(_to: &Path, _at: &Path) -> bool {
    false
}

fn said(found: &[impl AsRef<str>], nothing: &str) -> String {
    if found.is_empty() {
        return nothing.into();
    }
    found.iter().map(AsRef::as_ref).collect::<Vec<_>>().join(", ")
}

fn reaches(to: &str) -> bool {
    let Ok(found) = to.to_socket_addrs() else { return false };
    found.into_iter().any(|address| TcpStream::connect_timeout(&address, TRY).is_ok())
}

/// What the proxy says to a call for a tunnel.
fn through(proxy: &str, to: &str, word: &str) -> String {
    let Ok(mut line) = TcpStream::connect(proxy) else { return String::new() };
    line.set_read_timeout(Some(TRY)).ok();
    write!(line, "CONNECT {to} HTTP/1.1\r\nhost: {to}\r\n{word}\r\n").ok();
    let mut answer = Vec::new();
    line.take(1000).read_to_end(&mut answer).ok();
    String::from_utf8_lossy(&answer).into_owned()
}
