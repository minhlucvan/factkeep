//! An agent that a harness runs, behind a wall of its own.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use factkeep_contract::{FileRef, Harness, Key, Version};
use factkeep_team::files::Hash;
use factkeep_team::shapes::Uses;
use factkeep_team::workspace::From;
use factkeep_team::{approved_version, folder_of, is_approved, may_reach};
use serde_json::Value;

use super::rules::{self, Rules, Start};
use super::wall::{self, Limits, Place, clear};
use super::walls::{self, Wall};
use super::{profile, proxy, shift};
use crate::problem::Problem;
use crate::settings::{self, Agents};
use crate::team::Office;

/// The folder with those of all agents.
const BOXES: &str = "boxes";

pub struct Harnessed {
    pub place: Place,
    pub run: Vec<String>,
    /// Its own settings, as the bundle has them.
    pub env: BTreeMap<String, String>,
    /// Grants of its profile that the agent may read in its environment, by name. Empty for an older file.
    pub environment: BTreeMap<String, String>,
    /// The approved file with the exact version of the harness, and where the same one must lie on this computer.
    lock: (String, PathBuf),
    /// What stays of its home folder.
    keeps: Vec<String>,
    pub limits: Limits,
    /// So many bytes may its folder hold.
    pub disk: u64,
    /// So many bytes must be free on the disk before it starts.
    free: u64,
    /// The model that the harness is told to use. `None` when the profile's route chooses it at the router.
    pub model: Option<String>,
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
        failing: proxy::is_failing(&folder.join("state")),
        tokens_per_day: start.tokens_per_day?,
        // A number that is no time was refused with the settings.
        minutes: (start.hours * 60.0).round() as u32,
        starts_per_day: start.per_day,
        memory_mb: start.memory_mb,
        disk_mb: start.disk_mb,
        hosts: start.hosts.clone(),
    })
}

/// How a person names what an agent with a harness needs.
fn missing(agent: &Key, file: &Path, what: &str) -> String {
    format!(
        "`[agents.\"{agent}\"]` in {} has no `{what}`. An agent with a harness needs:\n  harness = \"plugins/dsh\"\n  \
         programs = [\"/the/folder/of/dsh\", \"/the/folder/of/node\"]\n  tokens_per_day = 5_000_000\n\
         Its model, key, settings and hosts come from its profile in Factkeep. An older file may name `model`, \
         `model_at` and `key` together instead.",
        file.display()
    )
}

/// What an agent is called on this computer, and the folder with everything that is kept of it.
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
        if rules.allows(bundle, &files).is_none() {
            return Ok(Err(format!(
                "the approved version of `{bundle}` may not run on this computer yet. Read what is in it, and {allow}"
            )));
        }
        let harness = match rules::bundle_of(office, bundle, &files) {
            Ok(found) => found.harness,
            Err(problem) if problem.code == "invalid" => return Ok(Err(problem.message)),
            Err(problem) => return Err(problem),
        };
        let Some(harness) = harness else { return Ok(Err(format!("`{bundle}` has no harness"))) };
        Self::of(rules, file, name, counted, from, (&files, version, harness))
    }

    /// The same with these files of its harness, whether a person approved them or not. Only the walls are tried with that.
    pub fn of(
        rules: &Rules,
        file: &Path,
        name: &Key,
        counted: &str,
        from: &From,
        (files, version, harness): (&BTreeMap<String, FileRef>, Version, Harness),
    ) -> Result<Result<Self, String>, Problem> {
        let Some(start) = rules.agents.get(name) else { return Ok(Err(missing(name, file, "harness"))) };
        let Some(bundle) = &start.harness else { return Ok(Err(missing(name, file, "harness"))) };
        let Some(allowed) = rules.allows(bundle, files) else {
            return Ok(Err(format!("these files of `{bundle}` may not run on this computer")));
        };
        let Start { programs, model, model_at, key, tokens_per_day, .. } = start;
        let (Some(first), Some(limit)) = (programs.first(), tokens_per_day) else {
            let what = if programs.is_empty() { "programs" } else { "tokens_per_day" };
            return Ok(Err(missing(name, file, what)));
        };
        // An older file names model, model_at and key together. Without them, the agent's profile gives all of it.
        let is_legacy = model.is_some();
        let (acp_model, model_at, model_name, model_key, hosts, via_router, environment) = if is_legacy {
            let (Some(model), Some(model_at), Some(key)) = (model, model_at, key) else {
                return Ok(Err(missing(name, file, "model")));
            };
            let Some(given) = allowed.env.get(key).filter(|key| !key.is_empty()) else {
                return Ok(Err(format!(
                    "the key of the model is missing: write `env = {{ {key} = \"...\" }}` under `[bundles.\"{bundle}\"]` \
                     in {}",
                    file.display()
                )));
            };
            (
                Some(model.clone()),
                model_at.clone(),
                model.clone(),
                given.clone(),
                start.hosts.clone(),
                false,
                BTreeMap::new(),
            )
        } else {
            let run = match profile::resolve(&from.store, name, &from.instance) {
                Ok(run) => run,
                Err(problem) if problem.code == "network" => return Err(problem),
                Err(problem) => return Ok(Err(problem.message)),
            };
            if !run.model.door.eq_ignore_ascii_case("anthropic") {
                return Ok(Err(format!(
                    "the profile gives `{name}` the route `{}` with the {} door, and this harness speaks Anthropic: \
                     choose a profile with an Anthropic route, or change the route in Factkeep",
                    run.route, run.model.door
                )));
            }
            if let Some(problem) = profile::grants_problem(&run.environment, &run.tools) {
                return Ok(Err(format!("the profile `{}` cannot be used: {problem}", run.profile)));
            }
            let host = host_of(&run.model.base_url).unwrap_or_default();
            if may_reach(host, 443, &run.hosts) {
                return Ok(Err(format!(
                    "the profile `{}` names `{host}` in its hosts, and that is where its model is: take it out. The \
                     agent reaches its model without it, and could use more than `tokens_per_day` with it",
                    run.profile
                )));
            }
            (
                None,
                run.model.base_url.clone(),
                run.model.model.clone(),
                run.model.key.clone(),
                run.hosts.clone(),
                run.model.via_router,
                run.environment.clone(),
            )
        };
        if let Some(why) = is_open_to_others(file) {
            return Ok(Err(why));
        }
        let Some(login) = Agents::at(&from.store)?.keys.remove(name) else {
            return Ok(Err(format!("`{name}` has no login on this computer: `factkeep login --as {name}`")));
        };
        if !from.store.starts_with("http") {
            return Ok(Err(
                "an agent with a harness needs a Factkeep server, and this is a store on a disk".into()
            ));
        }
        let Some(lock) = files.get(&harness.lock) else {
            return Ok(Err(format!("`{bundle}` has no file `{}`, which its `lock` names", harness.lock)));
        };
        let name_of_lock = harness.lock.rsplit('/').next().unwrap_or_default();
        let lock = (lock.sha256.clone(), first.join(name_of_lock));
        let programs = match programs.iter().map(|folder| wall::programs(folder)).collect() {
            Ok(programs) => programs,
            Err(why) => return Ok(Err(why)),
        };
        // The proxy counts only what goes to the model through its own door. A profile's hosts were checked by the
        // server, and the profile above cannot name the host of its model.
        if is_legacy {
            let host = host_of(&model_at).unwrap_or_default();
            if may_reach(host, 443, &hosts) {
                return Ok(Err(format!(
                    "`hosts` of `[agents.\"{name}\"]` in {} names `{host}`, where its model is: take it out. The agent \
                     reaches its model without it, and could use more than `tokens_per_day` with it",
                    file.display()
                )));
            }
        }
        let (label, folder) = box_of(name, counted)?;
        let Some(seen) = uses(start, &folder) else { return Ok(Err(missing(name, file, "tokens_per_day"))) };
        let seen = Uses { hosts: hosts.clone(), ..seen };
        Ok(Ok(Self {
            seen,
            from: (bundle.clone(), version),
            place: Place { agent: label, folder, programs },
            run: harness.run,
            env: harness.env,
            environment,
            lock,
            keeps: harness.keeps,
            limits: Limits { memory_mb: start.memory_mb, processes: start.processes },
            disk: start.disk_mb.saturating_mul(1024 * 1024),
            free: start.free_mb.saturating_mul(1024 * 1024),
            model: acp_model,
            longest: Duration::from_secs_f64(start.hours * 3600.0),
            plan: proxy::Plan {
                // These three are new at each start.
                place: PathBuf::new(),
                secret: String::new(),
                beside: PathBuf::new(),
                hosts: hosts.clone(),
                is_near: model_at.starts_with("http://"),
                model: model_at.clone(),
                model_name,
                model_key,
                via_router,
                facts: from.store.clone(),
                login,
                instance: from.instance.clone(),
                calls: if name.as_str() == Harness::OFFICE { harness.calls } else { Vec::new() },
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
        let state = self.place.state();
        Uses { tokens: proxy::used_today(&state), failing: proxy::is_failing(&state), ..self.seen.clone() }
    }

    /// Whether it can start here now: its program is the approved one, and no wall is open. Once they held, they are not tried
    /// again before the next start of the runner.
    pub fn problem(&self) -> Option<String> {
        if let Some(why) = self.is_disk_full() {
            return Some(why);
        }
        static HELD: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
        if let Some(why) = wall::problem().or_else(|| self.is_another_version()) {
            return Some(why);
        }
        if HELD.lock().unwrap_or_else(PoisonError::into_inner).contains(&self.place.agent) {
            return None;
        }
        let walls = match self.check() {
            Ok(walls) => walls,
            Err(why) => return Some(why),
        };
        let why = open_wall(&walls);
        if why.is_none() {
            HELD.lock().unwrap_or_else(PoisonError::into_inner).insert(self.place.agent.clone());
        }
        why
    }

    /// Tries each wall.
    pub fn check(&self) -> Result<Vec<Wall>, String> {
        if let Some(why) = wall::problem() {
            return Err(why);
        }
        let _alone = self.alone()?;
        clear(&self.place.folder)?;
        walls::check(&self.place, &self.plan)
    }

    /// Why the program on this computer is not the one that a person approved, if so.
    fn is_another_version(&self) -> Option<String> {
        let (approved, file) = &self.lock;
        let bundle = &self.from.0;
        let install = "install the harness again with that file, and name its folder first in `programs`";
        match std::fs::read(file) {
            Ok(here) if Hash::of(&here).to_string() == *approved => {
                let why = changed_program(file, self.run.first().map_or("", String::as_str), &here)?;
                Some(format!("{why}, so it is not what a person approved in `{bundle}`: {install}"))
            }
            Ok(_) => Some(format!(
                "{} is another one than the approved file of `{bundle}`, so the harness here can be another version: \
                 {install}",
                file.display()
            )),
            Err(error) => Some(format!("{} cannot be read: {error}. {install}", file.display())),
        }
    }

    /// Two runners must not work in one folder.
    pub fn alone(&self) -> Result<File, String> {
        let folder = &self.place.folder;
        let lost = |error: std::io::Error| format!("{} cannot be used: {error}", folder.display());
        std::fs::create_dir_all(folder).map_err(lost)?;
        // Windows locks no file that is open only to append.
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(folder.join("lock"))
            .map_err(lost)?;
        file.try_lock().map_err(|_| "another runner on this computer has this agent at work".to_owned())?;
        Ok(file)
    }

    /// Why its folder is too large, if so. `is_done` ends the look early.
    pub fn is_too_large(&self, is_done: &AtomicBool) -> Option<String> {
        too_large(vec![self.place.work(), self.place.home(), self.place.short()], self.disk, is_done)
    }

    /// Empties its home folder, except for what the bundle keeps. Nothing runs behind its wall meanwhile.
    pub fn renew_home(&self) -> Result<(), String> {
        renew_home(&self.place.home(), &self.place.folder.join("home.new"), &self.keeps)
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

/// Why no agent may start, if one of these walls did not hold.
fn open_wall(walls: &[Wall]) -> Option<String> {
    let open: Vec<&str> = walls.iter().filter(|wall| !wall.held).map(|wall| wall.wall.as_str()).collect();
    (!open.is_empty() || walls.is_empty()).then(|| {
        format!(
            "this computer does not hold an agent behind its wall: {}. `factkeep runner check` says more",
            if walls.is_empty() { "nothing was tried".into() } else { open.join(", ") }
        )
    })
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

/// A lock file that ends with `.sha256` names each program and its hash, as `shasum -a 256` writes them. Then the programs
/// themselves are looked at, and not only the file that names them. `starts` is the one that the harness starts, so it must be
/// among them, and no other file may be found before it. Says what is wrong.
fn changed_program(lock: &Path, starts: &str, text: &[u8]) -> Option<String> {
    if lock.extension().is_none_or(|end| !end.eq_ignore_ascii_case("sha256")) {
        return None;
    }
    let text = String::from_utf8_lossy(text);
    let mut lines = text.lines().filter(|line| !line.trim().is_empty()).peekable();
    if lines.peek().is_none() {
        return Some(format!("{} names no program", lock.display()));
    }
    let mut is_named = false;
    let wrong = lines.find_map(|line| {
        let Some((hash, name)) = line.split_once("  ").filter(|(_, name)| !name.contains(['/', '\\'])) else {
            return Some(format!("{} has a line that is no hash and name", lock.display()));
        };
        is_named |= name == starts;
        let program = lock.with_file_name(name);
        match std::fs::read(&program) {
            Ok(here) if Hash::of(&here).to_string() == hash => None,
            Ok(_) => Some(format!("{} is another program", program.display())),
            Err(error) => Some(format!("{} cannot be read: {error}", program.display())),
        }
    });
    if wrong.is_some() {
        return wrong;
    }
    if !is_named {
        return Some(format!("{} does not name `{starts}`, which the harness starts", lock.display()));
    }
    // The wall looks for programs in these places too: in the first two before, and in others if this one cannot start.
    let program = lock.with_file_name(starts);
    let before = wall::INSIDE.iter().filter(|inside| !inside.is_empty());
    before
        .map(|inside| lock.with_file_name(inside).join(starts))
        .find(|other| other.symlink_metadata().is_ok())
        .map(|other| format!("{} would start instead of {}", other.display(), program.display()))
        .or_else(|| {
            (!can_start(&program)).then(|| format!("{} is no program that can start", program.display()))
        })
}

#[cfg(unix)]
fn can_start(program: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    program.metadata().is_ok_and(|about| about.is_file() && about.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn can_start(program: &Path) -> bool {
    program.is_file()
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

/// Whether the log of the proxy names this reason since then, such as `limit`.
pub fn has_noted(calls: &Path, before: u64, reason: &str) -> bool {
    use std::io::{BufRead, BufReader, Seek, SeekFrom};
    let Ok(mut file) = File::open(calls) else { return false };
    if file.seek(SeekFrom::Start(before)).is_err() {
        return false;
    }
    BufReader::new(file)
        .lines()
        .map_while(Result::ok)
        .any(|line| serde_json::from_str::<Value>(&line).is_ok_and(|line| line["no"] == reason))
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

    /// Scenario: agent-wall: The network is open
    #[test]
    fn one_open_wall_is_enough_to_start_nothing() {
        let wall = |name: &str, held| Wall { wall: name.into(), held, seen: String::new() };
        let all =
            |held| [wall("the files of this computer", true), wall("the internet past the proxy", held)];
        assert_eq!(open_wall(&all(true)), None);
        let why = open_wall(&all(false)).unwrap();
        assert!(
            why.contains(": the internet past the proxy.") && why.contains("factkeep runner check"),
            "{why}"
        );
        assert!(open_wall(&[]).is_some(), "what was not tried does not hold");
    }

    #[test]
    fn the_host_of_a_model_is_known() {
        assert_eq!(host_of("https://api.model.example:443/anthropic"), Some("api.model.example"));
    }

    /// Scenario: agent-wall: Another program under the approved name
    #[cfg(unix)]
    #[test]
    fn a_list_of_hashes_holds_for_the_programs_that_it_names() {
        use std::os::unix::fs::PermissionsExt;
        let place = tempfile::tempdir().unwrap();
        let lock = place.path().join("agent.sha256");
        std::fs::write(place.path().join("agent"), "one").unwrap();
        std::fs::set_permissions(place.path().join("agent"), std::fs::Permissions::from_mode(0o755)).unwrap();
        let good = format!("{}  agent\n", Hash::of(b"one"));
        assert_eq!(changed_program(&lock, "agent", good.as_bytes()), None);
        assert!(changed_program(&lock, "agent", b"\n").unwrap().contains("names no program"));
        for bad in ["one", &format!("{}  ../agent", Hash::of(b"one"))] {
            assert!(
                changed_program(&lock, "agent", bad.as_bytes()).unwrap().contains("no hash and name"),
                "{bad}"
            );
        }
        std::fs::write(place.path().join("agent"), "two").unwrap();
        assert!(changed_program(&lock, "agent", good.as_bytes()).unwrap().contains("another program"));
        std::fs::remove_file(place.path().join("agent")).unwrap();
        assert!(changed_program(&lock, "agent", good.as_bytes()).unwrap().contains("cannot be read"));
        assert_eq!(changed_program(&lock.with_file_name("package-lock.json"), "agent", b"{}"), None);
    }

    /// Scenario: agent-wall: A program that the list does not name
    #[cfg(unix)]
    #[test]
    fn the_program_that_starts_is_the_one_that_was_compared() {
        use std::os::unix::fs::PermissionsExt;
        let place = tempfile::tempdir().unwrap();
        let put = |name: &str, mode| {
            let file = place.path().join(name);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&file, "one").unwrap();
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(mode)).unwrap();
            file
        };
        for name in ["agent", "other"] {
            put(name, 0o755);
        }
        let list = format!("{}  agent\n", Hash::of(b"one"));
        for lock in ["agent.sha256", "agent.SHA256"].map(|name| place.path().join(name)) {
            let wrong = |starts| changed_program(&lock, starts, list.as_bytes());
            assert_eq!(wrong("agent"), None);
            for starts in ["other", "./agent", ""] {
                assert!(wrong(starts).is_some_and(|why| why.contains("does not name")), "{starts}");
            }
            for name in ["bin/agent", "node_modules/.bin/agent"] {
                let first = put(name, 0o755);
                assert!(wrong("agent").is_some_and(|why| why.contains("instead of")), "{name}");
                std::fs::remove_file(first).unwrap();
            }
            put("agent", 0o644);
            assert!(wrong("agent").is_some_and(|why| why.contains("can start")));
            put("agent", 0o755);
        }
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

    /// Scenario: agent-wall: Too much on the disk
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
