//! The server on the folder of the app, as a program of its own. It writes its log into a file, so it can go on when the
//! shell ends by a fault, and the next start finds it by its lock.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::Done;

/// How long a start may take, also with a large space on a slow disk.
const START: Duration = Duration::from_secs(60);
/// How long the server may finish what it writes. It cuts off the rest itself after 30 seconds.
const FINISH: Duration = Duration::from_secs(40);
const AGAIN: Duration = Duration::from_millis(20);
const MOST_LOG: u64 = 5 * 1024 * 1024;

pub struct Server {
    pub port: u16,
    folder: PathBuf,
    log: PathBuf,
    whose: Whose,
}

enum Whose {
    /// This app started it now.
    Child(Child),
    /// This app started it before, and ended by a fault or let it go on. It has the number and the start of the process.
    Before(u32, String),
    /// A person started it. It is used and never stopped.
    Theirs,
}

/// Why there is no server, for a person.
#[derive(Debug)]
pub struct Trouble {
    pub title: String,
    pub says: String,
}

impl Trouble {
    pub fn new(says: impl Into<String>) -> Self {
        Self { title: "Factkeep could not start".into(), says: says.into() }
    }

    /// The server ended again and again.
    pub fn ended(data: &Path) -> Self {
        Self::new(format!("The server ended several times: {}", last_line(&data.join("server.log"))))
    }

    fn port(port: u16) -> Self {
        Self {
            title: format!("Another program uses port {port}"),
            says: format!(
                "Your agents know Factkeep by this port, so it does not take another one. Quit the program that uses \
                 port {port}, then try again."
            ),
        }
    }
}

impl From<Box<dyn std::error::Error>> for Trouble {
    fn from(error: Box<dyn std::error::Error>) -> Self {
        Self::new(error.to_string())
    }
}

impl From<std::io::Error> for Trouble {
    fn from(error: std::io::Error) -> Self {
        Self::new(error.to_string())
    }
}

fn folder(data: &Path) -> PathBuf {
    data.join("server")
}

/// Whether somebody made a space already.
pub fn has_space(data: &Path) -> bool {
    fs::read_dir(folder(data).join("workspaces")).is_ok_and(|mut spaces| spaces.next().is_some())
}

/// A code that signs a window in once.
pub fn code(program: &Path, data: &Path) -> Done<String> {
    let done =
        Command::new(program).args(["server", "window"]).arg(folder(data)).stdin(Stdio::null()).output()?;
    if !done.status.success() {
        return Err(String::from_utf8_lossy(&done.stderr).trim().to_owned().into());
    }
    Ok(String::from_utf8(done.stdout)?.trim().to_owned())
}

impl Server {
    /// Uses the server that runs on the folder, or starts one. Without a space it also gives the link that makes one.
    pub fn start(program: &Path, data: &Path) -> Result<(Self, Option<String>), Trouble> {
        let (folder, log) = (folder(data), data.join("server.log"));
        let holder = holder(&folder);
        if let Holder::Unsure = holder {
            return Err(Trouble::new(UNSURE));
        }
        if let Holder::Known(id, port) = holder {
            let whose = match kept(data) {
                Some((before, begun)) if before == id && started(id).as_ref() == Some(&begun) => {
                    Whose::Before(id, begun)
                }
                _ => Whose::Theirs,
            };
            let server = Self { port, folder, log: log.clone(), whose };
            if has_space(data) {
                return Ok((server, None));
            }
            // Its link was seen by nobody, so one of ours begins anew.
            if matches!(server.whose, Whose::Theirs) {
                return Err(Trouble::new(
                    "A server without a space runs on the folder of Factkeep. Stop it, then try again.",
                ));
            }
            drop(server);
        }
        let folder = self::folder(data);
        let is_new = !has_space(data);
        let known =
            fs::read_to_string(data.join("port")).ok().and_then(|port| port.trim().parse().ok()).unwrap_or(0);
        // A link that makes the first space stands in it, so only this person may read it.
        let out = OpenOptions::new().append(true).create(true).mode(0o600).open(&log)?;
        out.set_len(0)?;
        let child = Command::new(program)
            .args(["server", if is_new { "new" } else { "run" }])
            .arg(&folder)
            .args(["--listen", &format!("127.0.0.1:{known}")])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(out)
            .spawn()?;
        let id = child.id();
        // From here on, whatever fails also stops it.
        let mut server = Self { port: known, folder, log, whose: Whose::Child(child) };
        // Without its start, a later app would not know it for sure, and would leave it alone.
        fs::write(data.join("pid"), format!("{id} {}", started(id).unwrap_or_default()))?;
        let end = Instant::now() + START;
        loop {
            let said = fs::read_to_string(&server.log)?;
            if let Some((port, link)) = begun(&said, is_new) {
                server.port = port;
                fs::write(data.join("port"), port.to_string())?;
                if link.is_some() {
                    File::options().write(true).open(&server.log)?.set_len(0)?;
                }
                return Ok((server, link));
            }
            if server.is_gone() {
                let is_taken = known != 0 && said.contains("cannot listen on");
                return Err(if is_taken {
                    Trouble::port(known)
                } else {
                    Trouble::new(last_line(&server.log))
                });
            }
            if Instant::now() > end {
                return Err(Trouble::new("The server did not begin within a minute."));
            }
            thread::sleep(AGAIN);
        }
    }

    pub fn is_ours(&self) -> bool {
        !matches!(self.whose, Whose::Theirs)
    }

    /// Whether it ended. It also keeps the log short.
    pub fn is_gone(&mut self) -> bool {
        if self.is_ours() && fs::metadata(&self.log).is_ok_and(|log| log.len() > MOST_LOG) {
            // It only ever adds at the end, so it goes on at the new one.
            let _ = File::options().write(true).open(&self.log).and_then(|log| log.set_len(0));
        }
        match &mut self.whose {
            Whose::Child(child) => !matches!(child.try_wait(), Ok(None)),
            _ => !is_held(&self.folder),
        }
    }

    /// Lets it go on alone. The next start finds it.
    pub fn leave(mut self) {
        self.whose = Whose::Theirs;
    }
}

impl Server {
    /// The process to stop, if it is for sure the one that this app started and that runs on this folder. On one
    /// computer several servers can run, and a number alone may be that of any of them.
    fn to_stop(&self) -> Option<u32> {
        match &self.whose {
            Whose::Child(child) => Some(child.id()),
            Whose::Before(id, begun) => {
                let is_it = matches!(holder(&self.folder), Holder::Known(now, _) if now == *id);
                (is_it && started(*id).as_ref() == Some(begun)).then_some(*id)
            }
            Whose::Theirs => None,
        }
    }

    /// Whether this app started it, and still cannot be sure enough to stop it.
    pub fn is_left(&mut self) -> bool {
        matches!(self.whose, Whose::Before(..)) && !self.is_gone() && self.to_stop().is_none()
    }
}

/// What a person reads if a server goes on because nobody knows for sure whose it is.
pub const UNSURE: &str = "A server runs on the folder of Factkeep, and the app cannot tell which one. It stopped nothing. \
                          Stop that server where you started it, or restart the Mac, then try again.";

impl Drop for Server {
    /// Asks it to stop, so that it finishes what it writes. One that a person started goes on, and so does one that
    /// is not known for sure.
    fn drop(&mut self) {
        if self.is_gone() {
            return;
        }
        let Some(id) = self.to_stop() else { return };
        let _ = Command::new("/bin/kill").args(["-TERM", &id.to_string()]).status();
        let end = Instant::now() + FINISH;
        while !self.is_gone() && Instant::now() < end {
            thread::sleep(AGAIN);
        }
        if let Whose::Child(child) = &mut self.whose {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// Who has the lock of a folder.
enum Holder {
    Nobody,
    /// The process, and the port on which it listens.
    Known(u32, u16),
    /// Somebody, and what stands in the lock is not from them.
    Unsure,
}

fn is_held(folder: &Path) -> bool {
    let file = File::options().read(true).write(true).open(folder.join("server.lock"));
    // If nobody holds it, it is let go of again at once.
    file.is_ok_and(|file| matches!(file.try_lock(), Err(TryLockError::WouldBlock)))
}

/// Finds who has the lock. What stands in it may be from a server that ended by a fault, if one from before 0.4 has it
/// now. So the system must say that this process has this very file open.
fn holder(folder: &Path) -> Holder {
    let path = folder.join("server.lock");
    let end = Instant::now() + Duration::from_secs(2);
    while is_held(folder) {
        let known = fs::read_to_string(&path).ok().and_then(|said| told(&said));
        if let Some((id, port)) = known.filter(|(id, _)| has_open(*id, &path)) {
            return Holder::Known(id, port);
        }
        // It takes the lock a moment before it says where it listens.
        if Instant::now() > end {
            return Holder::Unsure;
        }
        thread::sleep(AGAIN);
    }
    Holder::Nobody
}

fn has_open(id: u32, path: &Path) -> bool {
    let said = Command::new("/usr/sbin/lsof").args(["-w", "-t", "--"]).arg(path).output();
    said.is_ok_and(|said| {
        String::from_utf8_lossy(&said.stdout).lines().any(|line| line.trim() == id.to_string())
    })
}

/// When a process began, to the second. A number comes again, but not with the same start.
fn started(id: u32) -> Option<String> {
    let said =
        Command::new("/bin/ps").env("LC_ALL", "C").args(["-o", "lstart=", "-p", &id.to_string()]).output();
    let said = String::from_utf8(said.ok()?.stdout).ok()?.trim().to_owned();
    (!said.is_empty()).then_some(said)
}

/// The process that this app started last, and when that began.
fn kept(data: &Path) -> Option<(u32, String)> {
    let said = fs::read_to_string(data.join("pid")).ok()?;
    let (id, begun) = said.split_once(' ')?;
    (!begun.is_empty()).then_some((id.parse().ok()?, begun.to_owned()))
}

fn told(said: &str) -> Option<(u32, u16)> {
    let (id, address) = said.trim().split_once(' ')?;
    Some((id.parse().ok()?, address.parse::<std::net::SocketAddr>().ok()?.port()))
}

/// The port, and for a new server the link, once the log has them.
fn begun(said: &str, is_new: bool) -> Option<(u16, Option<String>)> {
    let rest = said.split_once("listening on http://127.0.0.1:")?.1;
    let port = rest.split_once('\n')?.0.trim().parse().ok()?;
    if !is_new {
        return Some((port, None));
    }
    let whole =
        said.lines().map(str::trim).find(|line| line.starts_with("http://") && line.contains("/begin#"))?;
    // The line may still be on its way.
    said.split_once(whole)?.1.starts_with('\n').then(|| (port, Some(whole.to_owned())))
}

fn last_line(log: &Path) -> String {
    let said = fs::read_to_string(log).unwrap_or_default();
    said.lines().rfind(|line| !line.trim().is_empty()).unwrap_or("it said nothing").to_owned()
}

#[cfg(test)]
mod tests {
    use super::{begun, told};

    #[test]
    fn a_start_is_read_only_when_it_is_whole() {
        let log = "factkeep: listening on http://127.0.0.1:4711\nfactkeep: open this link:\n\n  http://127.0.0.1:4711/begin#c0de\n\n";
        assert_eq!(begun(log, false), Some((4711, None)));
        assert_eq!(begun(log, true), Some((4711, Some("http://127.0.0.1:4711/begin#c0de".into()))));
        for cut in ["", "factkeep: listening on http://127.0.0.1:47", &log[..log.len() - 4]] {
            assert_eq!(begun(cut, true), None, "{cut}");
        }
    }

    #[test]
    fn a_lock_names_the_program_and_the_port() {
        assert_eq!(told("812 127.0.0.1:4600\n"), Some((812, 4600)));
        assert_eq!(told(""), None);
        assert_eq!(told("812 "), None);
    }
}
