//! What may run on this computer. It stands in a file that only a person of this computer changes, and that no bundle
//! and no server can write.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use factkeep_app::{Error, from_toml, visible};
use factkeep_contract::{Author, Bundle, FileRef, Harness, Key, On, Record, Tool, Trigger, Version};
use factkeep_team::files::Hash;
use factkeep_team::workspace::Desk;
use factkeep_team::{
    MOST_PER_DAY, approved_version, bundle_from, fingerprint, folder_of, host_problem, is_approved,
};
use serde::Deserialize;
use serde_json::json;

use crate::Said;
use crate::problem::Problem;
use crate::settings;
use crate::team::{Me, Office};

const FILE: &str = "runner.toml";
const AT_ONCE: usize = 4;
const MOST_AT_ONCE: usize = 32;
/// A file with more bytes than this is not shown.
const SHOWN: u64 = 64 * 1024;
/// Two texts are compared line by line up to this many pairs of lines.
const PAIRS: usize = 4_000_000;

/// The settings of the runner.
#[derive(Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    /// The store that all of this is for. A bundle of the same name in another place is another one.
    store: String,
    /// The workspace on that server.
    workspace: Option<String>,
    /// So many scripts may run at the same time.
    #[serde(default = "at_once")]
    pub at_once: usize,
    #[serde(default)]
    pub bundles: BTreeMap<Key, Allowed>,
    /// How each agent is started here, if a tool of an allowed bundle asks for it.
    #[serde(default)]
    pub agents: BTreeMap<Key, Start>,
}

/// The most that `hours` can be.
const MOST_HOURS: f64 = 24.0;

/// How an agent is started.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Start {
    /// The program and its words, exactly as they are used. Nothing is ever added.
    #[serde(default)]
    pub start: Vec<String>,
    /// So many of it may run at the same time.
    #[serde(default = "one")]
    pub at_once: usize,
    /// So often it is started in one day at the most, counted in UTC. Each start can cost money.
    #[serde(default = "per_day")]
    pub per_day: u32,
    /// The bundle whose harness runs it behind a wall, in place of `start`. What follows is only for that.
    pub harness: Option<Key>,
    /// The folders that it may read beside its own: first that of the harness, then what it runs on, such as Node.
    #[serde(default)]
    pub programs: Vec<PathBuf>,
    pub model: Option<String>,
    /// Where the model is, such as `https://api.deepseek.com/anthropic`.
    pub model_at: Option<String>,
    /// The name of the setting of that bundle which holds the key of the model.
    pub key: Option<String>,
    /// The hosts that it may reach.
    #[serde(default)]
    pub hosts: Vec<String>,
    pub tokens_per_day: Option<u64>,
    #[serde(default = "memory")]
    pub memory_mb: u32,
    #[serde(default = "processes")]
    pub processes: u32,
    /// Whether it does tasks beside the questions to tools. Without this, no task starts it.
    pub takes: Option<Takes>,
    /// So long may it work on one task, or on the answer to one message.
    #[serde(default = "hours")]
    pub hours: f64,
    /// So large may its folder become.
    #[serde(default = "disk")]
    pub disk_mb: u64,
    /// It does not start if the disk of this computer has less room than this.
    #[serde(default = "free")]
    pub free_mb: u64,
}

/// Which tasks an agent with a harness does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Takes {
    /// Each one that names it.
    #[serde(rename = "every task for it")]
    All,
}

fn hours() -> f64 {
    4.0
}

fn memory() -> u32 {
    2048
}

fn processes() -> u32 {
    256
}

fn disk() -> u64 {
    10_240
}

fn free() -> u64 {
    5_120
}

fn one() -> usize {
    1
}

fn per_day() -> u32 {
    50
}

/// One bundle that may run here.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Allowed {
    /// Of the whole folder, in the one version that a person of this computer read.
    sha256: Hash,
    /// The settings that its scripts may ask for.
    #[serde(default)]
    pub env: BTreeMap<String, String>,
}

fn at_once() -> usize {
    AT_ONCE
}

/// The file with the settings: the one that was named, or that of this person.
pub fn place(named: Option<PathBuf>) -> Result<PathBuf, Error> {
    named.map_or_else(|| Ok(settings::folder()?.join(FILE)), Ok)
}

impl Rules {
    /// Reads the settings, or gives `None` if there are none. Those for another place are refused.
    pub fn read(file: &Path, me: &Me) -> Result<Option<Self>, Problem> {
        let Some(text) = text_of(file)? else { return Ok(None) };
        let rules = parse(file, &text)?;
        if rules.store != me.store || rules.workspace != me.workspace {
            let named = |store: &str, workspace: Option<&String>| {
                workspace
                    .map_or_else(|| store.to_owned(), |name| format!("the workspace `{name}` on {store}"))
            };
            return Err(Error::Invalid(format!(
                "{} is for {}, and you work in {}. What may run for one may not run for the other: name another file \
                 with --settings FILE",
                file.display(),
                named(&rules.store, rules.workspace.as_ref()),
                named(&me.store, me.workspace.as_ref()),
            ))
            .into());
        }
        Ok(Some(rules))
    }

    /// The bundles that may run here, each with the hash of its files.
    pub fn allowed(&self) -> BTreeMap<Key, Hash> {
        self.bundles.iter().map(|(key, allowed)| (key.clone(), allowed.sha256)).collect()
    }

    /// The bundle, if exactly these files may run here.
    pub fn allows(&self, key: &Key, files: &BTreeMap<String, FileRef>) -> Option<&Allowed> {
        self.bundles.get(key).filter(|allowed| allowed.sha256 == fingerprint(files))
    }
}

fn text_of(file: &Path) -> Result<Option<String>, Error> {
    match std::fs::read_to_string(file) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(Error::Invalid(format!("{} cannot be read: {error}", file.display()))),
    }
}

fn parse(file: &Path, text: &str) -> Result<Rules, Error> {
    let wrong = |problem: String| Error::Invalid(format!("{} has a mistake: {problem}", file.display()));
    let rules: Rules = from_toml(text).map_err(wrong)?;
    if !(1..=MOST_AT_ONCE).contains(&rules.at_once) {
        return Err(wrong(format!("`at_once` must be 1 to {MOST_AT_ONCE}")));
    }
    for (name, agent) in &rules.agents {
        let wrong = |problem: String| wrong(format!("`[agents.\"{name}\"]`: {problem}"));
        if !name.as_str().starts_with("agents/") {
            return Err(wrong("write the name of an agent, such as `agents/analyst`".into()));
        }
        let legacy = [agent.model.is_some(), agent.model_at.is_some(), agent.key.is_some()];
        if legacy.iter().any(|one| *one) && !legacy.iter().all(|one| *one) {
            return Err(wrong(
                "write `model`, `model_at` and `key` together, or leave all three out so that the agent's model \
                 in Factkeep gives its model"
                    .into(),
            ));
        }
        if agent.harness.is_some() {
            if !agent.start.is_empty() {
                return Err(wrong("write `start` or `harness`, and not both".into()));
            }
            if agent.at_once != 1 {
                return Err(wrong("an agent with a harness has one folder, so `at_once` stays 1".into()));
            }
            if [agent.memory_mb, agent.processes].contains(&0) || agent.disk_mb == 0 {
                return Err(wrong("a limit of 0 lets nothing run".into()));
            }
            if !(agent.hours > 0.0 && agent.hours <= MOST_HOURS) {
                return Err(wrong(format!("`hours` is more than 0 and at most {MOST_HOURS}")));
            }
            if let Some(problem) = agent.hosts.iter().find_map(|host| host_problem(host)) {
                return Err(wrong(format!("`hosts`: {problem}")));
            }
            continue;
        }
        if agent.takes.is_some() {
            return Err(wrong(
                "only an agent with a `harness` takes tasks by itself, because it runs behind a wall: leave `takes` out"
                    .into(),
            ));
        }
        let program = agent.start.first().map(String::as_str).unwrap_or_default();
        // It works in the folder of a task, and what lies there comes from others.
        if program.trim().is_empty() || !Path::new(program).is_absolute() && program.contains(['/', '\\']) {
            return Err(wrong(
                "`start` begins with a program: name one that is in `PATH`, or its whole path from the top"
                    .into(),
            ));
        }
        if !(1..=MOST_AT_ONCE).contains(&agent.at_once) {
            return Err(wrong(format!("`at_once` must be 1 to {MOST_AT_ONCE}")));
        }
    }
    Ok(rules)
}

/// The text with this version allowed. Everything else in it stays, also the remarks.
fn with(text: Option<&str>, me: &Me, key: &Key, sha256: Hash) -> String {
    let quoted = |text: &str| serde_json::Value::from(text).to_string();
    let mut text = text.map_or_else(
        || {
            let workspace = me.workspace.as_ref().map(|name| format!("workspace = {}\n", quoted(name)));
            format!(
                "# What may run on this computer. No bundle and no server changes this file.\nstore = {}\n{}",
                quoted(&me.store),
                workspace.unwrap_or_default()
            )
        },
        str::to_owned,
    );
    let line = format!("sha256 = \"{sha256}\"");
    let head = format!("[bundles.\"{key}\"]");
    let mut lines: Vec<&str> = text.lines().collect();
    if let Some(at) = lines.iter().position(|line| line.trim() == head) {
        let own = lines[at + 1..].iter().take_while(|line| !line.trim_start().starts_with('['));
        let old = own.enumerate().find(|(_, line)| line.trim_start().starts_with("sha256")).map(|(n, _)| n);
        if let Some(old) = old {
            lines[at + 1 + old] = &line;
        } else {
            lines.insert(at + 1, &line);
        }
        return lines.join("\n") + "\n";
    }
    if !text.ends_with('\n') {
        text.push('\n');
    }
    text + &format!("\n{head}\n{line}\n")
}

/// All that the setup of an agent writes on this computer.
pub struct SetUp<'a> {
    pub agent: &'a Key,
    /// What may run here, each with the hash of its files. The first one is the harness.
    pub bundles: &'a [(Key, Hash)],
    /// The name of the setting with the key of the model, and the key. Older file settings only: a profile setup
    /// leaves these out and removes the lines of an older file.
    pub key: Option<(&'a str, &'a str)>,
    pub programs: &'a [PathBuf],
    pub model: Option<&'a str>,
    pub model_at: Option<&'a str>,
    pub tokens_per_day: u64,
}

/// The key of the model that the settings have already, if so.
pub fn key_here(rules: Option<&Rules>, bundle: &Key, name: &str) -> Option<String> {
    rules?.bundles.get(bundle)?.env.get(name).filter(|key| !key.is_empty()).cloned()
}

/// Writes one line below a heading, in place of the one with that name. The heading comes if it is missing.
fn set(text: &str, head: &str, name: &str, value: &str) -> String {
    let line = format!("{name} = {value}");
    let mut lines: Vec<&str> = text.lines().collect();
    let Some(at) = lines.iter().position(|line| line.trim() == head) else {
        return format!("{}\n\n{head}\n{line}\n", text.trim_end());
    };
    let own = lines[at + 1..].iter().take_while(|line| !line.trim_start().starts_with('['));
    let is_it = |line: &&str| line.split_once('=').is_some_and(|(old, _)| old.trim() == name);
    let old = own.enumerate().find(|(_, line)| is_it(line)).map(|(n, _)| at + 1 + n);
    match old {
        Some(old) => lines[old] = &line,
        None => lines.insert(at + 1, &line),
    }
    lines.join("\n") + "\n"
}

/// Removes the line with this name below a heading, if it is there. All else stays.
fn unset(text: &str, head: &str, name: &str) -> Option<String> {
    let mut lines: Vec<&str> = text.lines().collect();
    let at = lines.iter().position(|line| line.trim() == head)?;
    let end = lines[at + 1..]
        .iter()
        .position(|line| line.trim_start().starts_with('['))
        .map_or(lines.len(), |next| at + 1 + next);
    let is_it = |line: &&str| line.split_once('=').is_some_and(|(old, _)| old.trim() == name);
    if let Some(old) = lines[at + 1..end].iter().position(is_it).map(|next| at + 1 + next) {
        lines.remove(old);
    }
    Some(lines.join("\n") + "\n")
}

/// Writes what an agent needs here. All else in the file stays, and what it would not understand is not touched.
pub fn set_up(file: &Path, me: &Me, new: &SetUp<'_>) -> Result<Rules, Problem> {
    let old = text_of(file)?;
    let quoted = |text: &str| serde_json::Value::from(text).to_string();
    if new.key.is_some() != (new.model.is_some() && new.model_at.is_some()) {
        return Err(Error::Invalid(
            "the settings need `key`, `model` and `model_at` together, or none of them for an agent's model"
                .into(),
        )
        .into());
    }
    let before = old.as_deref().map(|old| parse(file, old)).transpose()?;
    let harness = new.bundles.first().map(|(key, _)| key.to_string()).unwrap_or_default();
    let mut text = old.clone();
    for (key, sha256) in new.bundles {
        text = Some(with(text.as_deref(), me, key, *sha256));
    }
    let head = format!("[bundles.\"{harness}\"]");
    let old_agent = before.as_ref().and_then(|before| before.agents.get(new.agent));
    let old_harness = old_agent.and_then(|agent| agent.harness.clone());
    let old_key = old_agent.and_then(|agent| agent.key.clone());
    let mut text = text.unwrap_or_default();
    if let Some((name, value)) = new.key {
        let env = format!("{{ {name} = {} }}", quoted(value));
        text = set(&text, &head, "env", &env);
    } else if let (Some(old_harness), Some(old_key)) = (old_harness.as_ref(), old_key.as_deref()) {
        // An agent's model replaces the model key in env, so that no key stays in an older file.
        let old_head = format!("[bundles.\"{old_harness}\"]");
        let entries =
            before.as_ref().and_then(|before| before.bundles.get(old_harness)).map(|allowed| &allowed.env);
        if entries.is_some_and(|env| env.contains_key(old_key)) {
            let left: Vec<String> = entries
                .into_iter()
                .flatten()
                .filter(|(name, _)| name.as_str() != old_key)
                .map(|(name, value)| format!("{name} = {}", quoted(value)))
                .collect();
            if left.is_empty() {
                text = unset(&text, &old_head, "env").unwrap_or(text);
            } else {
                text = set(&text, &old_head, "env", &format!("{{ {} }}", left.join(", ")));
            }
        }
    }
    let programs: Vec<String> =
        new.programs.iter().map(|folder| quoted(&folder.display().to_string())).collect();
    let head = format!("[agents.\"{}\"]", new.agent);
    // Each goes to the top, so the last one stands first.
    let mut lines = Vec::new();
    if let Some((name, _)) = new.key {
        let model = new.model.unwrap_or_default();
        let model_at = new.model_at.unwrap_or_default();
        lines.extend([
            ("takes", quoted("every task for it")),
            ("tokens_per_day", new.tokens_per_day.to_string()),
            ("key", quoted(name)),
            ("model_at", quoted(model_at)),
            ("model", quoted(model)),
            ("programs", format!("[{}]", programs.join(", "))),
            ("harness", quoted(&harness)),
        ]);
    } else {
        for name in ["key", "model_at", "model"] {
            text = unset(&text, &head, name).unwrap_or(text);
        }
        lines.extend([
            ("takes", quoted("every task for it")),
            ("tokens_per_day", new.tokens_per_day.to_string()),
            ("programs", format!("[{}]", programs.join(", "))),
            ("harness", quoted(&harness)),
        ]);
    }
    for (name, value) in lines {
        text = set(&text, &head, name, &value);
    }
    let harness_key = new.bundles.first().map(|(key, _)| key.clone());
    let mut expected_agent = old_agent.cloned().unwrap_or(Start {
        start: Vec::new(),
        at_once: one(),
        per_day: per_day(),
        harness: None,
        programs: Vec::new(),
        model: None,
        model_at: None,
        key: None,
        hosts: Vec::new(),
        tokens_per_day: None,
        memory_mb: memory(),
        processes: processes(),
        takes: None,
        hours: hours(),
        disk_mb: disk(),
        free_mb: free(),
    });
    expected_agent.harness.clone_from(&harness_key);
    expected_agent.programs = new.programs.to_vec();
    expected_agent.tokens_per_day = Some(new.tokens_per_day);
    expected_agent.takes = Some(Takes::All);
    match new.key {
        Some((name, _)) => {
            expected_agent.key = Some(name.to_owned());
            expected_agent.model = new.model.map(str::to_owned);
            expected_agent.model_at = new.model_at.map(str::to_owned);
        }
        None => {
            expected_agent.key = None;
            expected_agent.model = None;
            expected_agent.model_at = None;
        }
    }
    let mut expected_bundles = before.as_ref().map(|before| before.bundles.clone()).unwrap_or_default();
    for (key, sha256) in new.bundles {
        let allowed = expected_bundles
            .entry(key.clone())
            .or_insert_with(|| Allowed { sha256: *sha256, env: BTreeMap::new() });
        allowed.sha256 = *sha256;
    }
    // An older file's model key stands in `env` under the harness bundle that is written now.
    if let (Some(name), Some(harness)) = (new.key, harness_key.as_ref())
        && let Some(allowed) = expected_bundles.get_mut(harness)
    {
        allowed.env = BTreeMap::from([(name.0.to_owned(), name.1.to_owned())]);
    }
    if new.key.is_none()
        && let (Some(old_harness), Some(old_key)) = (old_harness.as_ref(), old_key.as_deref())
        && let Some(allowed) = expected_bundles.get_mut(old_harness)
    {
        allowed.env.remove(old_key);
    }
    let written = parse(file, &text).ok().filter(|now| {
        let is_kept = now.bundles == expected_bundles
            && before.as_ref().is_none_or(|before| {
                before
                    .agents
                    .iter()
                    .filter(|(key, _)| *key != new.agent)
                    .all(|(key, agent)| now.agents.get(key) == Some(agent))
            });
        is_kept && now.agents.get(new.agent) == Some(&expected_agent)
    });
    let Some(written) = written else {
        return Err(Error::Invalid(format!(
            "{} is written in a way that this command does not change: move it away, and run this again. Nothing in it \
             was changed",
            file.display()
        ))
        .into());
    };
    settings::write_private(file, text.as_bytes())
        .map_err(|error| Error::Invalid(format!("{} cannot be written: {error}", file.display())))?;
    Ok(written)
}

/// Shows a version of a bundle and what it changes. With `saw`, that version may run here from now on.
pub fn allow(
    office: &Office,
    author: &Author,
    file: &Path,
    key: &Key,
    saw: Option<Version>,
) -> Result<Said, Problem> {
    if author.agent.is_some() || author.session.is_some() {
        let saw = saw.map(|saw| format!(" --saw {}", saw.0)).unwrap_or_default();
        return Err(Problem::new(
            "forbidden",
            format!(
                "only a person says what may run on their computer: ask yours to run `factkeep runner allow {key}{saw}` \
                 in their own terminal"
            ),
        ));
    }
    let me = office.me()?;
    let rules = Rules::read(file, &me)?;
    let (versions, decisions) = office.history(key)?;
    let approved = approved_version(&versions, &decisions);
    let missing = || Problem::new("not_found", format!("there is no such version of a bundle at `{key}`"));
    let version = saw.or(approved).or_else(|| versions.last().map(|record| record.version));
    let find = |version| versions.iter().find(|record| Some(record.version) == version);
    let files = find(version).and_then(|record| folder_of(&record.fact.value)).ok_or_else(missing)?;
    let version = version.ok_or_else(missing)?;
    let bundle = bundle_of(office, key, &files)?;
    let is_approved = is_approved(version, &versions, &decisions);
    let state = if is_approved { "approved" } else { "not approved, so nobody can ask it yet" };
    let sha256 = fingerprint(&files);

    let Some(saw) = saw else {
        let old = rules.as_ref().and_then(|rules| rules.bundles.get(key));
        let old = old.and_then(|allowed| {
            let is_it = |record: &&Record| {
                folder_of(&record.fact.value).is_some_and(|files| fingerprint(&files) == allowed.sha256)
            };
            versions.iter().find(is_it)
        });
        let mut text = format!("{key}  version {}  {state}\n", version.0);
        match old {
            Some(old) if old.version == version => text += "It may run here already.\n",
            Some(old) => {
                _ = writeln!(
                    text,
                    "Version {} may run here now. This is what changed since then:",
                    old.version.0
                );
            }
            None => text += "No version of it may run here yet. This is all of it:\n",
        }
        tools(&mut text, &bundle.tools);
        triggers(&mut text, &bundle.triggers);
        if let Some(harness) = &bundle.harness {
            let before = old.and_then(|old| folder_of(&old.fact.value));
            let before = before.and_then(|files| bundle_of(office, key, &files).ok()?.harness);
            harness_in_words(&mut text, harness, before.as_ref());
        }
        text += &programs(&bundle, rules.as_ref(), file);
        let before = old.and_then(|old| folder_of(&old.fact.value)).unwrap_or_default();
        changes(&mut text, office, &before, &files)?;
        _ = writeln!(
            text,
            "\nIt will run with your rights on this computer. If you trust it, type:\n  factkeep runner allow {key} \
             --saw {}",
            version.0
        );
        let json = json!({"bundle": key, "version": version, "approved": is_approved, "sha256": sha256,
            "allowed": rules.is_some_and(|rules| rules.allows(key, &files).is_some())});
        return Ok(Said::new(text, json));
    };

    let old = text_of(file)?;
    let new = with(old.as_deref(), &me, key, sha256);
    let written = parse(file, &new).ok().filter(|new| {
        let mut before = rules.map(|rules| rules.bundles).unwrap_or_default();
        let env = before.remove(key).map(|old| old.env).unwrap_or_default();
        let mut now: BTreeMap<_, _> = new.bundles.iter().collect();
        now.remove(key) == Some(&Allowed { sha256, env }) && now == before.iter().collect()
    });
    let Some(written) = written else {
        return Err(Error::Invalid(format!(
            "{} is written in a way that this command does not change: write `sha256 = \"{sha256}\"` for `{key}` \
             yourself",
            file.display()
        ))
        .into());
    };
    settings::write_private(file, new.as_bytes())
        .map_err(|error| Error::Invalid(format!("{} cannot be written: {error}", file.display())))?;
    let mut text = format!("{key}  version {}  may run on this computer now\n", saw.0);
    let env = written.bundles.get(key).map(|allowed| &allowed.env);
    let needs: Vec<&String> = bundle.tools.values().flat_map(|tool| &tool.env).collect();
    let needs: Vec<&String> =
        needs.into_iter().filter(|name| !env.is_some_and(|env| env.contains_key(*name))).collect();
    if let Some(first) = needs.first() {
        let all = needs.iter().map(|name| format!("`{name}`")).collect::<Vec<_>>().join(", ");
        _ = writeln!(
            text,
            "It needs the settings {all}. Write them under `[bundles.\"{key}\"]` in {}, such as:\n  env = {{ {first} = \
             \"...\" }}",
            file.display()
        );
    }
    text += &programs(&bundle, Some(&written), file);
    if !is_approved {
        _ = writeln!(text, "It is {state}: a person {}.", office.how_to_approve(key, saw));
    }
    text += "Next:\n  factkeep runner\n";
    let json = json!({"bundle": key, "version": saw, "approved": is_approved, "sha256": sha256, "allowed": true,
        "needs": needs, "file": file});
    Ok(Said::new(text, json))
}

/// Reads the `plugin.toml` of these files.
pub fn bundle_of(office: &Office, key: &Key, files: &BTreeMap<String, FileRef>) -> Result<Bundle, Problem> {
    let wrong = |problem: String| Problem::new("invalid", format!("`{key}`: {problem}"));
    let file = files.get(Bundle::FILE).ok_or_else(|| wrong(format!("it has no `{}`", Bundle::FILE)))?;
    let text = text_in(office, file)?.ok_or_else(|| wrong(format!("`{}` is no text", Bundle::FILE)))?;
    bundle_from(key, &text).map_err(wrong)
}

/// A file as text, or `None` if it is large or no text. Its bytes are checked.
fn text_in(office: &Office, file: &FileRef) -> Result<Option<String>, Problem> {
    if file.size > SHOWN {
        return Ok(None);
    }
    let hash: Hash =
        file.sha256.parse().map_err(|_| Problem::new("invalid", "a file has no good SHA-256"))?;
    let mut bytes = Vec::new();
    office.fetch(&hash, &mut bytes)?;
    if Hash::of(&bytes) != hash {
        return Err(Problem::new("network", format!("the file {hash} came with other bytes: try again")));
    }
    Ok(String::from_utf8(bytes).ok())
}

/// What a person still has to write so that the agents of this bundle are started here.
fn programs(bundle: &Bundle, rules: Option<&Rules>, file: &Path) -> String {
    let named = |agent: &&Key| rules.is_some_and(|rules| rules.agents.contains_key(*agent));
    let agents: BTreeSet<&Key> = bundle.tools.values().filter_map(|tool| tool.agent.as_ref()).collect();
    agents.into_iter().filter(|agent| !named(agent)).map(|agent| how_to_start(agent, file)).collect()
}

/// How a person names the program of an agent.
pub fn how_to_start(agent: &Key, file: &Path) -> String {
    format!(
        "Nothing says how `{agent}` is started on this computer. Log it in with `factkeep login --as {agent}`, and write \
         its program into {}, such as:\n  [agents.\"{agent}\"]\n  start = [\"claude\", \"-p\", \"Follow TASK.md\"]\n",
        file.display()
    )
}

fn tools(text: &mut String, tools: &BTreeMap<String, Tool>) {
    for (name, tool) in tools {
        let runs = match (&tool.agent, &tool.instructions) {
            (Some(agent), Some(file)) => format!("asks  {agent}, who does what {} says", visible(file)),
            _ => format!("runs  {}", visible(&tool.run.join(" "))),
        };
        _ = writeln!(text, "\ntool {name}: {}\n  {runs}", visible(&tool.about));
        let reads: Vec<&str> = tool.reads.iter().map(Key::as_str).collect();
        for (word, all) in
            [("after", tool.first.join(", ")), ("reads", reads.join(", ")), ("needs", tool.env.join(", "))]
        {
            if !all.is_empty() {
                _ = writeln!(text, "  {word} {all}");
            }
        }
        _ = writeln!(text, "  for at most {} seconds", tool.seconds());
    }
}

/// The program that runs agents, and which of its hosts are new since the version that may run here.
fn harness_in_words(text: &mut String, harness: &Harness, before: Option<&Harness>) {
    _ = writeln!(
        text,
        "\nharness: {}\n  runs  {}\n  behind a wall of this Mac, in the exact version of {}",
        visible(&harness.about),
        visible(&harness.run.join(" ")),
        visible(&harness.lock)
    );
    for host in &harness.hosts {
        let is_new = before.is_some_and(|before| !before.hosts.contains(host));
        _ = writeln!(text, "  {}  {}", if is_new { "new host" } else { "wants host" }, visible(host));
    }
    for (name, value) in &harness.env {
        _ = writeln!(text, "  sets  {} = {}", visible(name), visible(value));
    }
    for kept in &harness.keeps {
        _ = writeln!(text, "  keeps  {}  of its home folder", visible(kept));
    }
    text.push_str("  It reaches a host only if `hosts` of its agent names it on this computer\n");
}

/// What asks these tools without a person.
fn triggers(text: &mut String, triggers: &BTreeMap<String, Trigger>) {
    for (name, trigger) in triggers {
        let when = match (trigger.on, &trigger.scope, &trigger.at) {
            (On::Changed, Some(scope), _) => format!("a fact in {scope} changes"),
            (On::Approved, Some(scope), _) => format!("a person approves something in {scope}"),
            (_, _, at) => format!("it is {} UTC", visible(at.as_deref().unwrap_or_default())),
        };
        _ = writeln!(
            text,
            "\ntrigger {name}: when {when}\n  asks {}: {}\n  at most {} times a day, in the name of this runner",
            trigger.ask,
            visible(trigger.question.trim()),
            trigger.per_day.unwrap_or(MOST_PER_DAY)
        );
    }
}

/// Shows each file that is new, gone or other than before.
fn changes(
    text: &mut String,
    office: &Office,
    old: &BTreeMap<String, FileRef>,
    new: &BTreeMap<String, FileRef>,
) -> Result<(), Problem> {
    for path in old.keys().filter(|path| !new.contains_key(*path)) {
        _ = writeln!(text, "\ngone  {}", visible(path));
    }
    for (path, file) in new.iter().filter(|(path, file)| old.get(*path) != Some(*file)) {
        let before = old.get(path);
        let word = if before.is_some() { "changed" } else { "new" };
        _ = writeln!(text, "\n{word}  {}", visible(path));
        let was = before.map(|before| text_in(office, before)).transpose()?.unwrap_or(Some(String::new()));
        let (Some(was), Some(is)) = (was, text_in(office, file)?) else {
            _ = writeln!(
                text,
                "  {} bytes that cannot be shown here: look at them with `artifact get`",
                file.size
            );
            continue;
        };
        for (sign, line) in compare(&was.lines().collect::<Vec<_>>(), &is.lines().collect::<Vec<_>>()) {
            _ = writeln!(text, "  {sign} {}", visible(line));
        }
    }
    Ok(())
}

/// The lines that are gone and those that are new, in their order.
fn compare<'a>(old: &[&'a str], new: &[&'a str]) -> Vec<(char, &'a str)> {
    let same = old.iter().zip(new).take_while(|(old, new)| old == new).count();
    let (old, new) = (&old[same..], &new[same..]);
    let same = old.iter().rev().zip(new.iter().rev()).take_while(|(old, new)| old == new).count();
    let (old, new) = (&old[..old.len() - same], &new[..new.len() - same]);
    let gone = |line: &&'a str| ('-', *line);
    let more = |line: &&'a str| ('+', *line);
    if old.len().saturating_mul(new.len()) > PAIRS {
        return old.iter().map(gone).chain(new.iter().map(more)).collect();
    }
    // How many lines the rests have in common, for each pair of places.
    let wide = new.len() + 1;
    let mut common = vec![0_u32; (old.len() + 1) * wide];
    for (i, a) in old.iter().enumerate().rev() {
        for (j, b) in new.iter().enumerate().rev() {
            common[i * wide + j] = if a == b {
                common[(i + 1) * wide + j + 1] + 1
            } else {
                common[(i + 1) * wide + j].max(common[i * wide + j + 1])
            };
        }
    }
    let (mut i, mut j, mut found) = (0, 0, Vec::new());
    while i < old.len() || j < new.len() {
        if i < old.len() && j < new.len() && old[i] == new[j] {
            (i, j) = (i + 1, j + 1);
        } else if j == new.len() || i < old.len() && common[(i + 1) * wide + j] >= common[i * wide + j + 1] {
            found.push(gone(&old[i]));
            i += 1;
        } else {
            found.push(more(&new[j]));
            j += 1;
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_lines_that_changed_are_shown() {
        let show = |old: &str, new: &str| -> String {
            let (old, new): (Vec<_>, Vec<_>) = (old.split(' ').collect(), new.split(' ').collect());
            compare(&old, &new).into_iter().map(|(sign, line)| format!("{sign}{line} ")).collect()
        };
        assert_eq!(show("a b c d", "a b c d"), "");
        assert_eq!(show("a b c d", "a x c d y"), "-b +x +y ");
        assert_eq!(show("a b a b", "b a"), "-a -b ");
        assert_eq!(show("a", "b a c"), "+b +c ");
    }

    #[test]
    fn a_setup_changes_its_own_lines_and_no_others() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("runner.toml");
        let me = Me {
            name: "people/ana".into(),
            store: "http://a".into(),
            workspace: Some("acme".into()),
            replaced: None,
        };
        let key = |text: &str| Key::parse(text).unwrap();
        let (agent, one) = (key("agents/admin"), Hash::of(b"1"));
        let bundles = [(key("plugins/dsh"), one), (key("plugins/care"), one)];
        let programs = [folder.path().join("dsh"), folder.path().join("node")];
        let set_up = |secret: &str, tokens_per_day| {
            let new = SetUp {
                agent: &agent,
                bundles: &bundles,
                key: Some(("DEEPSEEK_KEY", secret)),
                programs: &programs,
                model: Some("small"),
                model_at: Some("https://model.example"),
                tokens_per_day,
            };
            super::set_up(&file, &me, &new)
        };
        let first = set_up("invented-1", 5).unwrap();
        assert_eq!(key_here(Some(&first), &bundles[0].0, "DEEPSEEK_KEY").as_deref(), Some("invented-1"));
        assert_eq!(first.agents[&agent].takes, Some(Takes::All));
        let more = "# mine\nhosts = [\"registry.example\"]\n\n[agents.\"agents/a\"]\nstart = [\"claude\"]\n";
        std::fs::write(&file, std::fs::read_to_string(&file).unwrap() + more).unwrap();
        let second = set_up("invented-2", 7).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.contains("# mine") && !text.contains("invented-1"), "{text}");
        assert_eq!((second.agents.len(), second.agents[&agent].tokens_per_day), (2, Some(7)));
        assert_eq!(second.agents[&agent].hosts, ["registry.example"]);
        // Written in another way, the same thing is left to the person.
        let odd =
            "store = \"http://a\"\nworkspace = \"acme\"\nagents.\"agents/admin\".start = [\"claude\"]\n";
        std::fs::write(&file, odd).unwrap();
        assert!(set_up("invented-3", 7).is_err());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), odd);
    }

    /// Scenario: agent-profiles: Setup asks no key with a model route
    #[test]
    fn an_agent_model_setup_removes_the_key_and_the_model_of_an_older_file() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("runner.toml");
        let me = Me {
            name: "people/ana".into(),
            store: "http://a".into(),
            workspace: Some("acme".into()),
            replaced: None,
        };
        let key = |text: &str| Key::parse(text).unwrap();
        let (agent, one) = (key("agents/admin"), Hash::of(b"1"));
        let harness = key("plugins/dsh");
        let programs = [folder.path().join("dsh"), folder.path().join("node")];
        let legacy = SetUp {
            agent: &agent,
            bundles: &[(harness.clone(), one)],
            key: Some(("DEEPSEEK_KEY", "invented-1")),
            programs: &programs,
            model: Some("small"),
            model_at: Some("https://model.example"),
            tokens_per_day: 5,
        };
        super::set_up(&file, &me, &legacy).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.contains("DEEPSEEK_KEY") && text.contains("model_at"), "{text}");
        // A comment and another bundle's setting stay; the model key and the model lines go.
        let with_more = format!(
            "{text}# mine\n\n[bundles.\"plugins/care\"]\nsha256 = \"{}\"\nenv = {{ OTHER = \"kept\" }}\n",
            Hash::of(b"2")
        );
        std::fs::write(&file, with_more).unwrap();
        let model_set = SetUp { key: None, model: None, model_at: None, tokens_per_day: 9, ..legacy };
        let now = super::set_up(&file, &me, &model_set).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        for gone in ["DEEPSEEK_KEY", "model_at", "model ="] {
            assert!(!text.contains(gone), "{gone} stayed: {text}");
        }
        assert!(text.contains("# mine") && text.contains("OTHER = \"kept\""), "{text}");
        assert_eq!(key_here(Some(&now), &harness, "DEEPSEEK_KEY"), None);
        let start = &now.agents[&agent];
        assert_eq!(
            (start.model.as_deref(), start.model_at.as_deref(), start.key.as_deref()),
            (None, None, None)
        );
        assert_eq!(start.tokens_per_day, Some(9));
        assert_eq!(now.bundles[&key("plugins/care")].env["OTHER"], "kept");
    }

    #[test]
    fn a_partial_model_triple_is_refused() {
        let me = Me {
            name: "people/ana".into(),
            store: "http://a".into(),
            workspace: Some("acme".into()),
            replaced: None,
        };
        let key = |text: &str| Key::parse(text).unwrap();
        let sha = Hash::of(b"1");
        let head = format!(
            "store = \"http://a\"\nworkspace = \"acme\"\n\n[bundles.\"plugins/dsh\"]\nsha256 = \"{sha}\"\n"
        );
        for fields in [
            "model = \"small\"",
            "model = \"small\"\nmodel_at = \"https://model.example\"",
            "key = \"DEEPSEEK_KEY\"",
            "model_at = \"https://model.example\"\nkey = \"DEEPSEEK_KEY\"",
        ] {
            let text = format!(
                "{head}\n[agents.\"agents/admin\"]\nharness = \"plugins/dsh\"\nprograms = [\"/dsh\"]\ntokens_per_day = 5\n{fields}\n"
            );
            let why = parse(Path::new("runner.toml"), &text).unwrap_err().to_string();
            assert!(why.contains("`model`, `model_at` and `key` together"), "{fields}: {why}");
        }
        let good = format!(
            "{head}\n[agents.\"agents/admin\"]\nharness = \"plugins/dsh\"\nprograms = [\"/dsh\"]\ntokens_per_day = 5\n"
        );
        let read = parse(Path::new("runner.toml"), &good).unwrap();
        assert_eq!(read.agents[&key("agents/admin")].key, None);
        let _ = me;
    }

    #[test]
    fn a_version_is_allowed_beside_what_stands_there() {
        let me = Me {
            name: "agents/runner".into(),
            store: "http://a".into(),
            workspace: Some("acme".into()),
            replaced: None,
        };
        let key = |text: &str| Key::parse(text).unwrap();
        let (one, two) = (Hash::of(b"1"), Hash::of(b"2"));
        let first = with(None, &me, &key("plugins/a"), one);
        let both = with(Some(&first), &me, &key("plugins/b"), one);
        let mine = both.replace("[bundles.\"plugins/b\"]", "# mine\n[bundles.\"plugins/b\"]")
            + "env = { A = \"1\" }";
        let changed = with(Some(&mine), &me, &key("plugins/b"), two);
        assert!(changed.contains("# mine"), "{changed}");
        let rules = parse(Path::new("runner.toml"), &changed).unwrap();
        assert_eq!((rules.at_once, rules.bundles.len()), (AT_ONCE, 2));
        assert_eq!(rules.bundles[&key("plugins/a")].sha256, one);
        let b = &rules.bundles[&key("plugins/b")];
        assert_eq!((b.sha256, b.env["A"].as_str()), (two, "1"));
        // An agent that is named beside it stays too. What nobody knows is refused by name.
        let agent = format!("{changed}\n[agents.\"agents/a\"]\nstart = [\"claude\"]\n");
        let more = parse(Path::new("runner.toml"), &with(Some(&agent), &me, &key("plugins/b"), one)).unwrap();
        let start = &more.agents[&key("agents/a")];
        assert_eq!((start.start.len(), start.at_once, start.per_day), (1, 1, 50));
        // So many at once and no more, of scripts and of one agent.
        for (number, good) in [(0, false), (32, true), (33, false)] {
            let all = format!("at_once = {number}\n{}", with(None, &me, &key("plugins/a"), one));
            let own = format!("{agent}at_once = {number}\n");
            for text in [all, own] {
                let read = parse(Path::new("runner.toml"), &text);
                assert_eq!(read.is_ok(), good, "{number}: {text}");
            }
        }
        let triggers = parse(Path::new("runner.toml"), &format!("{changed}\n[triggers.a]\n"));
        assert!(triggers.unwrap_err().to_string().contains("`triggers`"));
    }
}
