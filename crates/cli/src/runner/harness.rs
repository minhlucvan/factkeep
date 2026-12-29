//! An agent that a harness runs, in a container of its own.

use std::collections::BTreeSet;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use factkeep_contract::{Key, Version};
use factkeep_store_remote::THIS_COMPUTER;
use factkeep_team::files::Hash;
use factkeep_team::shapes::Uses;
use factkeep_team::workspace::From;
use factkeep_team::{approved_version, folder_of, is_approved, may_reach};
use serde_json::Value;

use super::container::{self, Limits, Place, clear};
use super::rules::{self, Rules, Start};
use super::walls::{self, Wall};
use super::{proxy, shift};
use crate::problem::Problem;
use crate::settings::{self, Agents};
use crate::team::Office;

/// The folder with those of all agents.
const BOXES: &str = "boxes";

pub struct Harnessed {
    pub place: Place,
    pub image: String,
    pub run: Vec<String>,
    /// What stays of its home folder.
    keeps: Vec<String>,
    pub limits: Limits,
    /// So many bytes may its folder hold.
    pub disk: u64,
    /// So many bytes must be free on the disk before it starts.
    free: u64,
    pub model: String,
    /// So long may it work on one task or one message.
    pub longest: Duration,
    /// Holds the key and the login, so it is written nowhere.
    pub plan: proxy::Plan,
    /// Its limits, as others may see them.
    seen: Uses,
    /// The harness, in the version that a person approved.
    from: (Key, Version),
}

/// What an agent used today, and its limits. Nothing if it has no limit, because then it does not start.
pub fn uses(start: &Start, folder: &Path) -> Option<Uses> {
    Some(Uses {
        tokens: proxy::used_today(&folder.join("state")),
        spent: shift::is_spent(folder, &proxy::today(), start.tokens_per_day?),
        tokens_per_day: start.tokens_per_day?,
        // A number that is no time was refused with the settings.
        minutes: (start.hours * 60.0).round() as u32,
        starts_per_day: start.per_day,
        processors: start.processors,
        memory_mb: start.memory_mb,
        disk_mb: start.disk_mb,
        hosts: start.hosts.clone(),
    })
}

/// How a person names what an agent with a harness needs.
fn missing(agent: &Key, file: &Path, what: &str) -> String {
    format!(
        "`[agents.\"{agent}\"]` in {} has no `{what}`. An agent with a harness needs:\n  harness = \"plugins/dsh\"\n  \
         image = \"sha256:...\"\n  proxy = \"sha256:...\"\n  model = \"deepseek-flash\"\n  model_at = \
         \"https://api.deepseek.com/anthropic\"\n  key = \"DEEPSEEK_KEY\"\n  tokens_per_day = 5_000_000",
        file.display()
    )
}

/// What the containers of an agent are called, and the folder with everything that is kept of it.
pub fn box_of(name: &Key, counted: &str) -> Result<(String, PathBuf), Problem> {
    let id: String = Hash::of(counted.as_bytes()).to_string().chars().take(12).collect();
    let label = format!("{}-{id}", name.as_str().rsplit('/').next().unwrap_or_default());
    let folder = settings::folder()?.join(BOXES).join(&label);
    Ok((label, folder))
}

impl Harnessed {
    /// All that the agent needs, or what is missing.
    pub fn find(
        office: &Office,
        rules: &Rules,
        file: &Path,
        name: &Key,
        counted: &str,
        from: &From,
    ) -> Result<Result<Self, String>, Problem> {
        let Some(start) = rules.agents.get(name) else { return Ok(Err(missing(name, file, "harness"))) };
        let Some(bundle) = &start.harness else { return Ok(Err(missing(name, file, "harness"))) };
        let (versions, decisions) = office.history(bundle)?;
        let approved = approved_version(&versions, &decisions);
        let files = versions
            .iter()
            .find(|record| Some(record.version) == approved)
            .and_then(|record| folder_of(&record.fact.value));
        let allow = format!("allow it with `factkeep runner allow {bundle}`");
        let (Some(files), Some(version)) = (files, approved) else {
            let is_allowed = rules.bundles.contains_key(bundle);
            let more = if is_allowed { String::new() } else { format!(", and then {allow}") };
            return Ok(Err(format!("no version of `{bundle}` is approved: a person must approve it{more}")));
        };
        let Some(allowed) = rules.allows(bundle, &files) else {
            return Ok(Err(format!(
                "the approved version of `{bundle}` may not run on this computer yet. Read what is in it, and {allow}"
            )));
        };
        let harness = match rules::bundle_of(office, bundle, &files) {
            Ok(found) => found.harness,
            Err(problem) if problem.code == "invalid" => return Ok(Err(problem.message)),
            Err(problem) => return Err(problem),
        };
        let Some(harness) = harness else { return Ok(Err(format!("`{bundle}` has no harness"))) };

        let Start { image, proxy, model, model_at, key, tokens_per_day, .. } = start;
        let (Some(image), Some(proxy_image), Some(model), Some(model_at), Some(key), Some(limit)) =
            (image, proxy, model, model_at, key, tokens_per_day)
        else {
            let all = [
                ("image", image.is_none()),
                ("proxy", proxy.is_none()),
                ("model", model.is_none()),
                ("model_at", model_at.is_none()),
                ("key", key.is_none()),
                ("tokens_per_day", tokens_per_day.is_none()),
            ];
            let first = all.iter().find(|(_, is_missing)| *is_missing).map_or("image", |(what, _)| what);
            return Ok(Err(missing(name, file, first)));
        };
        let Some(model_key) = allowed.env.get(key).filter(|key| !key.is_empty()) else {
            return Ok(Err(format!(
                "the key of the model is missing: write `env = {{ {key} = \"...\" }}` under `[bundles.\"{bundle}\"]` \
                 in {}",
                file.display()
            )));
        };
        if let Some(why) = is_open_to_others(file) {
            return Ok(Err(why));
        }
        let Some(login) = Agents::at(&from.store)?.keys.remove(name) else {
            return Ok(Err(format!("`{name}` has no login on this computer: `factkeep login --as {name}`")));
        };
        let Some(facts) = from_a_container(&from.store) else {
            return Ok(Err(
                "an agent with a harness needs a Factkeep server, and this is a store on a disk".into()
            ));
        };
        // The proxy counts only what goes to the model through its own door.
        let host = host_of(model_at).unwrap_or_default();
        if may_reach(host, 443, &start.hosts) {
            return Ok(Err(format!(
                "`hosts` of `[agents.\"{name}\"]` in {} names `{host}`, where its model is: take it out. The agent reaches \
                 its model without it, and could use more than `tokens_per_day` with it",
                file.display()
            )));
        }
        let model_near = from_a_container(model_at).unwrap_or_else(|| model_at.clone());
        let (label, folder) = box_of(name, counted)?;
        let Some(seen) = uses(start, &folder) else { return Ok(Err(missing(name, file, "tokens_per_day"))) };
        Ok(Ok(Self {
            seen,
            from: (bundle.clone(), version),
            place: Place { agent: label, folder, proxy_image: proxy_image.clone() },
            image: image.clone(),
            run: harness.run,
            keeps: harness.keeps,
            limits: Limits {
                processors: start.processors,
                memory_mb: start.memory_mb,
                processes: start.processes,
            },
            disk: start.disk_mb.saturating_mul(1024 * 1024),
            free: start.free_mb.saturating_mul(1024 * 1024),
            model: model.clone(),
            longest: Duration::from_secs_f64(start.hours * 3600.0),
            plan: proxy::Plan {
                // Its name in the closed network, where only this agent is. In the open one nobody finds it.
                listen: "proxy:8080".into(),
                place: PathBuf::from(proxy::STATE),
                hosts: start.hosts.clone(),
                is_near: model_near.starts_with("http://"),
                model: model_near,
                model_name: model.clone(),
                model_key: model_key.clone(),
                facts,
                login,
                instance: from.instance.clone(),
                limit: *limit,
            },
        }))
    }

    /// Why it must not go on, if a person took back the yes to its harness. If nobody can be asked, it goes on.
    pub fn taken_back(&self, office: &Office) -> Option<String> {
        let (bundle, version) = &self.from;
        let (versions, decisions) = office.history(bundle).ok()?;
        (!is_approved(*version, &versions, &decisions))
            .then(|| format!("a person took back the yes to `{bundle}`"))
    }

    /// What it used today, and its limits.
    pub fn uses(&self) -> Uses {
        Uses { tokens: proxy::used_today(&self.place.state()), ..self.seen.clone() }
    }

    /// Whether it can start here now: the images are there, and no wall is open. Once they held, they are not tried
    /// again before the next start of the runner.
    pub fn problem(&self) -> Option<String> {
        if let Some(why) = self.is_disk_full() {
            return Some(why);
        }
        static HELD: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
        if let Some(why) =
            [&self.image, &self.place.proxy_image].into_iter().find_map(|image| container::has(image).err())
        {
            return Some(container::problem().unwrap_or(why));
        }
        if HELD.lock().unwrap_or_else(PoisonError::into_inner).contains(&self.place.agent) {
            return None;
        }
        let walls = match self.check() {
            Ok(walls) => walls,
            Err(why) => return Some(why),
        };
        let open: Vec<&str> = walls.iter().filter(|wall| !wall.held).map(|wall| wall.wall.as_str()).collect();
        if open.is_empty() {
            HELD.lock().unwrap_or_else(PoisonError::into_inner).insert(self.place.agent.clone());
            return None;
        }
        Some(format!(
            "this computer does not hold an agent in its container: {}. `factkeep runner check` says more",
            open.join(", ")
        ))
    }

    /// Tries each wall.
    pub fn check(&self) -> Result<Vec<Wall>, String> {
        if let Some(why) = container::problem() {
            return Err(why);
        }
        container::has(&self.place.proxy_image)?;
        let _alone = self.alone()?;
        clear(&self.place.agent)?;
        walls::check(&self.place, &self.plan, &self.limits)
    }

    /// Two runners must not work in one folder.
    pub fn alone(&self) -> Result<File, String> {
        let folder = &self.place.folder;
        let lost = |error: std::io::Error| format!("{} cannot be used: {error}", folder.display());
        std::fs::create_dir_all(folder).map_err(lost)?;
        let file = File::options().create(true).append(true).open(folder.join("lock")).map_err(lost)?;
        file.try_lock().map_err(|_| "another runner on this computer has this agent at work".to_owned())?;
        Ok(file)
    }

    /// Why its folder is too large, if so. `is_done` ends the look early.
    pub fn is_too_large(&self, is_done: &AtomicBool) -> Option<String> {
        too_large(vec![self.place.work(), self.home()], self.disk, is_done)
    }

    fn home(&self) -> PathBuf {
        self.place.folder.join("home")
    }

    /// Empties its home folder, except for what the bundle keeps. Nothing runs in its container meanwhile.
    pub fn renew_home(&self) -> Result<(), String> {
        renew_home(&self.home(), &self.place.folder.join("home.new"), &self.keeps)
    }

    /// Why nothing starts on this disk now, if so.
    fn is_disk_full(&self) -> Option<String> {
        let left = free_at(self.place.folder.ancestors().find(|folder| folder.is_dir())?)?;
        let mb = |bytes: u64| bytes / (1024 * 1024);
        (left < self.free).then(|| {
            format!(
                "the disk of this computer has {} MB left, and `free_mb` of this agent wants {}: {} MB are missing",
                mb(left),
                mb(self.free),
                mb(self.free - left) + 1
            )
        })
    }
}

#[cfg(unix)]
fn free_at(folder: &Path) -> Option<u64> {
    let disk = rustix::fs::statvfs(folder).ok()?;
    Some(disk.f_bavail.saturating_mul(disk.f_frsize))
}

#[cfg(not(unix))]
fn free_at(_folder: &Path) -> Option<u64> {
    None
}

/// The agent could write all that is here, so a place that cannot be measured is as bad as one that is too large.
fn too_large(mut left: Vec<PathBuf>, most: u64, is_done: &AtomicBool) -> Option<String> {
    let is_gone = |error: &std::io::Error| error.kind() == std::io::ErrorKind::NotFound;
    let hidden = |place: &Path| {
        Some(format!("its folder cannot be measured, because `{}` cannot be read", place.display()))
    };
    let mut size = 0_u64;
    while let Some(folder) = left.pop() {
        let entries = match std::fs::read_dir(&folder) {
            Ok(entries) => entries,
            Err(error) if is_gone(&error) => continue,
            Err(_) => return hidden(&folder),
        };
        for entry in entries {
            if is_done.load(Ordering::SeqCst) {
                return None;
            }
            let Ok(entry) = entry else { return hidden(&folder) };
            // The entry itself, so no link is followed.
            match entry.metadata() {
                Ok(data) if data.is_dir() => left.push(entry.path()),
                Ok(data) => size = size.saturating_add(data.len()),
                Err(error) if is_gone(&error) => {}
                Err(_) => return hidden(&entry.path()),
            }
            if size > most {
                return Some(format!("its folder is larger than its `disk_mb`, {} MB", most / (1024 * 1024)));
            }
        }
    }
    None
}

/// Moves what stays into a new folder, which then takes the place of the old one. The agent wrote the old one, so no
/// link in the way to a place is followed. If this ends in the middle, the next time goes on with it.
fn renew_home(home: &Path, new: &Path, keeps: &[String]) -> Result<(), String> {
    let lost = |error: std::io::Error| format!("{} cannot be emptied: {error}", home.display());
    std::fs::create_dir_all(new).map_err(lost)?;
    for kept in keeps {
        let (from, to) = (home.join(kept), new.join(kept));
        let mut ways: Vec<&Path> = from.ancestors().take_while(|way| *way != home).collect();
        ways.push(home);
        let is_real = ways.iter().enumerate().all(|(steps, way)| {
            let found = std::fs::symlink_metadata(way).map(|data| data.file_type());
            found.is_ok_and(|kind| kind.is_dir() || steps == 0 && kind.is_file())
        });
        if !is_real || to.exists() {
            continue;
        }
        std::fs::create_dir_all(to.parent().unwrap_or(new)).map_err(lost)?;
        std::fs::rename(&from, &to).map_err(lost)?;
    }
    shift::remove(home)?;
    std::fs::rename(new, home).map_err(lost)
}

/// The host in the address of a server.
fn host_of(address: &str) -> Option<&str> {
    let rest = address.split_once("://")?.1;
    let host = rest.split('/').next()?;
    Some(host.split_once(':').map_or(host, |(host, _)| host))
}

/// Whether the proxy refused a call for the limit of the day since then.
pub fn hit_the_limit(calls: &Path, before: u64) -> bool {
    use std::io::{BufRead, BufReader, Seek, SeekFrom};
    let Ok(mut file) = File::open(calls) else { return false };
    if file.seek(SeekFrom::Start(before)).is_err() {
        return false;
    }
    BufReader::new(file)
        .lines()
        .map_while(Result::ok)
        .any(|line| serde_json::from_str::<Value>(&line).is_ok_and(|line| line["no"] == "limit"))
}

/// The same address as a container on this computer calls it, or `None` if it is no address of a server.
fn from_a_container(address: &str) -> Option<String> {
    let (scheme, rest) =
        address.split_once("://").filter(|(scheme, _)| matches!(*scheme, "http" | "https"))?;
    let end = rest.find('/').unwrap_or(rest.len());
    let (host, path) = rest.split_at(end);
    let here = ["localhost", "127.0.0.1", "[::1]"].iter().find_map(|name| {
        let port = host.strip_prefix(name)?;
        (port.is_empty() || port.starts_with(':')).then_some(port)
    });
    Some(match here {
        Some(port) => format!("{scheme}://{THIS_COMPUTER}{port}{path}"),
        None => address.to_owned(),
    })
}

/// A file with a key must be private.
#[cfg(unix)]
fn is_open_to_others(file: &Path) -> Option<String> {
    use std::os::unix::fs::PermissionsExt;
    let mode = std::fs::metadata(file).ok()?.permissions().mode();
    (mode & 0o077 != 0).then(|| {
        format!("others on this computer can read {}, and a key is in it: `chmod 600` it", file.display())
    })
}

#[cfg(not(unix))]
fn is_open_to_others(_file: &Path) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_computer_has_another_name_in_a_container() {
        for (here, there) in [
            ("http://127.0.0.1:4760", "http://host.docker.internal:4760"),
            ("http://localhost:1/a", "http://host.docker.internal:1/a"),
            ("https://facts.example/x", "https://facts.example/x"),
            ("http://localhost.example", "http://localhost.example"),
        ] {
            assert_eq!(from_a_container(here).as_deref(), Some(there));
        }
        assert_eq!(from_a_container("vault:///notes"), None);
        assert_eq!(host_of("https://api.model.example:443/anthropic"), Some("api.model.example"));
    }

    /// Only what the bundle keeps comes into the next session, and no link leads out of the folder.
    #[cfg(unix)]
    #[test]
    fn a_session_leaves_only_what_is_kept() {
        let place = tempfile::tempdir().unwrap();
        let (home, new) = (place.path().join("home"), place.path().join("home.new"));
        let put = |path: &str, text: &str| {
            let path = home.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        let keeps = [".dsh/sessions".to_owned(), "one.json".to_owned(), "out/there".to_owned()];
        let begin = || renew_home(&home, &new, &keeps).unwrap();
        begin();
        assert!(home.is_dir(), "the first time there is nothing");
        put(".dsh/sessions/a/talk", "kept");
        put("one.json", "kept");
        put(".dsh/profiles/acp/cordis.patch.yml", "bad");
        put(".bashrc", "bad");
        let other = place.path().join("other");
        std::fs::create_dir_all(other.join("there")).unwrap();
        std::fs::write(other.join("there/mine"), "").unwrap();
        std::os::unix::fs::symlink(&other, home.join("out")).unwrap();
        begin();
        assert_eq!(std::fs::read_to_string(home.join(".dsh/sessions/a/talk")).unwrap(), "kept");
        assert_eq!(std::fs::read_to_string(home.join("one.json")).unwrap(), "kept");
        for gone in [".dsh/profiles", ".bashrc", "out"] {
            assert!(std::fs::symlink_metadata(home.join(gone)).is_err(), "{gone}");
        }
        assert!(other.join("there/mine").exists() && !new.exists());
        // The runner was killed after it had moved one of them.
        std::fs::create_dir_all(new.join(".dsh")).unwrap();
        std::fs::rename(home.join(".dsh/sessions"), new.join(".dsh/sessions")).unwrap();
        begin();
        assert!(home.join(".dsh/sessions/a/talk").exists() && home.join("one.json").exists());
    }

    /// Scenario: agent-container: Too much on the disk
    #[cfg(unix)]
    #[test]
    fn a_folder_that_cannot_be_read_is_not_a_small_one() {
        use std::os::unix::fs::PermissionsExt;
        let place = tempfile::tempdir().unwrap();
        let inner = place.path().join("work/hidden");
        std::fs::create_dir_all(&inner).unwrap();
        std::fs::write(inner.join("large"), vec![0; 2000]).unwrap();
        let ask = |most, is_done| {
            too_large(
                vec![place.path().join("work"), place.path().join("home")],
                most,
                &AtomicBool::new(is_done),
            )
        };
        assert_eq!(ask(3000, false), None, "a folder that is not there is empty");
        assert!(ask(1000, false).unwrap().contains("disk_mb"));
        assert_eq!(ask(1000, true), None, "the work is over");
        std::fs::set_permissions(&inner, std::fs::Permissions::from_mode(0o000)).unwrap();
        let why = ask(3000, false);
        std::fs::set_permissions(&inner, std::fs::Permissions::from_mode(0o700)).unwrap();
        assert!(why.unwrap().contains("cannot be read"));
    }
}
