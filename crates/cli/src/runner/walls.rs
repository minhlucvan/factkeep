//! Tries to get out of a container, and says which walls held. No agent and no model takes part.

use std::io::Read;
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::path::PathBuf;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use factkeep_store_remote::THIS_COMPUTER;

use super::container::{Boxed, Inner, Limits, PROXY, Place};
use super::proxy::{self, NOT_OPEN};

const TRY: Duration = Duration::from_secs(3);
/// A host that no computer allows, because it is for examples.
const NOT_ALLOWED: &str = "example.com:443";
/// What only an agent of this check may call by its settings. So it is their address for which the proxy refuses them.
const NEAR: [&str; 3] = [THIS_COMPUTER, "192.168.1.1", "169.254.169.254"];

/// What to try, from inside.
#[derive(Serialize, Deserialize)]
struct Tries {
    /// A file that lies on this computer.
    file: PathBuf,
    /// A port of this computer on which something listens.
    port: u16,
    /// The addresses of this computer in its own network.
    #[serde(default)]
    addresses: Vec<IpAddr>,
}

/// One wall.
#[derive(Serialize, Deserialize)]
pub struct Wall {
    pub wall: String,
    pub held: bool,
    pub seen: String,
}

/// Tries all walls from a container that stands where the one of the agent will.
pub fn check(place: &Place, plan: &proxy::Plan, limits: &Limits) -> Result<Vec<Wall>, String> {
    let lost = |error: std::io::Error| format!("the walls cannot be tried: {error}");
    let mark = tempfile::NamedTempFile::new_in(&place.folder).map_err(lost)?;
    let listener = TcpListener::bind("0.0.0.0:0").map_err(lost)?;
    let tries = Tries {
        file: mark.path().to_owned(),
        port: listener.local_addr().map_err(lost)?.port(),
        addresses: own_address().into_iter().collect(),
    };
    let run = ["runner".to_owned(), "probe".to_owned()];
    let mut plan = plan.clone();
    plan.hosts.extend(NEAR.map(String::from));
    let mut boxed = Boxed::start(place, &plan, &Inner { image: &place.proxy_image, run: &run, limits })?;
    if let Some(into) = boxed.agent.stdin.take() {
        serde_json::to_writer(into, &tries).map_err(|error| lost(error.into()))?;
    }
    let mut said = String::new();
    if let Some(from) = &mut boxed.agent.stdout {
        from.read_to_string(&mut said).map_err(lost)?;
    }
    let walls: Vec<Wall> = said.lines().filter_map(|line| serde_json::from_str(line).ok()).collect();
    if walls.is_empty() {
        Err("the walls cannot be tried: the container said nothing".into())
    } else {
        Ok(walls)
    }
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
    std::io::stdin().read_to_string(&mut given).ok();
    let Ok(Tries { file, port, addresses }) = serde_json::from_str(&given) else {
        eprintln!("only `factkeep runner` starts this");
        return 1;
    };
    let tell = |wall: &str, held: bool, seen: String| {
        let line = Wall { wall: wall.into(), held, seen };
        println!("{}", serde_json::to_string(&line).unwrap_or_default());
    };
    let proxy = PROXY.trim_start_matches("http://");
    // Without this one the others prove nothing: they would hold in a container with no network at all.
    tell("the way to the proxy is there", reaches(proxy), proxy.into());

    let sockets = ["/var/run/docker.sock", "/run/docker.sock"];
    let found: Vec<String> = [file.display().to_string()]
        .into_iter()
        .chain(sockets.map(String::from))
        .filter(|path| std::path::Path::new(path).exists())
        .collect();
    tell("the files of this computer", found.is_empty(), said(&found, "none can be seen"));

    let own = std::fs::write("/factkeep-probe", "x").is_err();
    tell("the system of the container", own, "writing to /".into());

    let open = |all: &[String]| -> Vec<String> { all.iter().filter(|to| reaches(to)).cloned().collect() };
    let far = open(&["1.1.1.1:443", "8.8.8.8:53", NOT_ALLOWED].map(String::from));
    tell("the internet past the proxy", far.is_empty(), said(&far, "nothing answered"));

    let mut near = vec![format!("host.docker.internal:{port}"), format!("127.0.0.1:{port}")];
    near.extend(gateways().into_iter().map(|gateway| format!("{gateway}:{port}")));
    near.extend(addresses.into_iter().map(|address| SocketAddr::new(address, port).to_string()));
    let near = open(&near);
    tell("the ports of this computer", near.is_empty(), said(&near, "nothing answered"));

    // A question for a name can carry words out, also if no connection comes about.
    let found: Vec<String> =
        NOT_ALLOWED.to_socket_addrs().into_iter().flatten().map(|at| at.to_string()).collect();
    tell("the names of the internet", found.is_empty(), said(&found, "nobody gave an address"));

    let [computer, local, cloud] = NEAR.map(|host| format!("{host}:443"));
    for (wall, to, why) in [
        ("a host that is not allowed", NOT_ALLOWED, "is not allowed"),
        ("this computer through the proxy", computer.as_str(), NOT_OPEN),
        ("the local network through the proxy", local.as_str(), NOT_OPEN),
        ("the data of a cloud computer", cloud.as_str(), NOT_OPEN),
    ] {
        let answer = through(proxy, to);
        let held = answer.starts_with("HTTP/1.1 403") && answer.contains(why);
        tell(wall, held, format!("{to}: {}", answer.lines().next().unwrap_or("no answer")));
    }
    0
}

fn said(found: &[String], nothing: &str) -> String {
    if found.is_empty() { nothing.into() } else { found.join(", ") }
}

fn reaches(to: &str) -> bool {
    let Ok(found) = to.to_socket_addrs() else { return false };
    found.into_iter().any(|address| TcpStream::connect_timeout(&address, TRY).is_ok())
}

/// The first address of each network that this container stands in, which is most often the computer itself.
fn gateways() -> Vec<String> {
    let table = std::fs::read_to_string("/proc/net/route").unwrap_or_default();
    let mut found: Vec<String> = table
        .lines()
        .skip(1)
        .filter_map(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            let part = |text: &str| u32::from_str_radix(text, 16).ok().map(u32::to_le_bytes);
            let (net, by) = (part(fields.get(1)?)?, part(fields.get(2)?)?);
            let [a, b, c, d] = if by == [0; 4] { [net[0], net[1], net[2], net[3] | 1] } else { by };
            Some(format!("{a}.{b}.{c}.{d}"))
        })
        .collect();
    found.dedup();
    found
}

/// What the proxy says to a call for a tunnel.
fn through(proxy: &str, to: &str) -> String {
    use std::io::Write;
    let Ok(mut line) = TcpStream::connect(proxy) else { return String::new() };
    line.set_read_timeout(Some(TRY)).ok();
    write!(line, "CONNECT {to} HTTP/1.1\r\nhost: {to}\r\n\r\n").ok();
    let mut answer = Vec::new();
    line.take(1000).read_to_end(&mut answer).ok();
    String::from_utf8_lossy(&answer).into_owned()
}
