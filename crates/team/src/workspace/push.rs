use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::wire::Refusal;
use factkeep_contract::{
    Artifact, Body, Bytes, Dependency, Drafted, Fact, File, FileRef, Key, Kind, Record, State, Status, Task,
    Version, Write, path_problem,
};
use factkeep_core::{led_on, path_beside};
use serde_json::{Map, Value, json};

use super::disk::Disk;
use super::list::{Entry, Is, OnDisk, Sending};
use super::pull::{fetch, is_in, lay_out};
use super::single::mandate_title;
use super::words::{LEARNED, SEEN, STAYS};
use super::{Aside, Desk, LARGEST, Stopped, Workspace};
use crate::artifact::{can_be_readable, ending, heading, media, readable};
use crate::files::Hash;
use crate::names;
use crate::shapes::{Held, LockedPage, Made, NewTask, NewWords, Push, SawBox, Unseen};

/// The folder for what an agent keeps for itself. A push never looks into it.
pub(super) const SCRATCH: &str = "scratch";
/// How many files a message names.
const MOST_NAMED: usize = 10;

/// A file that a push would not send, although someone may think so.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
pub struct Stray {
    /// Where it is.
    pub path: String,
    /// Where it belongs if it is a result.
    pub instead: String,
}

/// What of a folder is not sent yet.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Changes {
    /// Artifacts that were not there before.
    pub new: Vec<String>,
    /// Artifacts that were changed.
    pub changed: Vec<String>,
    /// How many changes in `facts.json` were not sent.
    pub facts: usize,
    /// How many tasks in `next.json` were not sent.
    pub next: usize,
    /// How many entries of `tips.json` were not sent.
    pub tips: usize,
    /// Files that a push does not send. As long as there is one, a push is refused.
    pub not_sent: Vec<Stray>,
    /// Versions of others that someone must look at first.
    pub asides: Vec<Aside>,
}

/// What a push did.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Sent {
    /// Every artifact and fact that was written, with its version. It has those of an earlier push whose answer
    /// never came.
    pub written: Vec<Dependency>,
    /// Those of them that are drafts, with the place that a yes gives them.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub drafts: Vec<Drafted>,
    /// Those of them that a person locked in the app.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub locked: Vec<LockedPage>,
    /// What came in and nobody can look into for keys and passwords.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unseen: Vec<Unseen>,
    /// The tasks that were made.
    pub tasks: Vec<Key>,
    /// What a person changed about the task since it was claimed, if the work does not follow it yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_words: Option<NewWords>,
    /// Whether the task is finished.
    pub finished: bool,
}

/// An artifact as it lies in the folder now.
pub(super) struct Found {
    pub path: String,
    pub kind: Is,
    pub key: Key,
    pub files: Vec<OnDisk>,
}

/// One entry of `tips.json`: a tip that was used, or one that is new or changed.
enum Learned {
    Used(Dependency),
    Wrote(Made),
}

impl Learned {
    fn read(mut entry: Map<String, Value>) -> Result<Self, String> {
        if let Some(used) = entry.remove("used") {
            if let Some(other) = entry.keys().next() {
                return Err(format!("an entry with `used` has nothing else, and this has `{other}`"));
            }
            let used = used.as_str().unwrap_or_default();
            let both = used.rsplit_once('@').and_then(|(key, version)| {
                Some(Dependency::new(Key::parse(key).ok()?, Version(version.parse().ok()?)))
            });
            let help = || format!("`{used}` needs its version, as `tips.md` shows it, such as `{used}@1`");
            return both.map(Self::Used).ok_or_else(help);
        }
        let key = entry.remove("key").unwrap_or_default();
        let key = Key::parse(key.as_str().unwrap_or_default()).map_err(|error| error.to_string())?;
        let saw = entry.remove("saw").map(serde_json::from_value).transpose();
        let saw = saw.map_err(|error| format!("`saw` of `{key}` is no version: {error}"))?;
        let artifact = json!({"_tip": entry});
        let fact = Fact::new(artifact.clone(), Kind::Derived, Status::Proposed);
        Write::new(key.clone(), fact).check().map_err(|error| error.to_string())?;
        Ok(Self::Wrote(Made { key, saw, artifact }))
    }
}

struct Look {
    new: Vec<Found>,
    changed: Vec<Found>,
    not_sent: Vec<Stray>,
    facts: Vec<(Hash, Value)>,
    next: Vec<(Hash, NewTask)>,
    learned: Vec<(Hash, Learned)>,
    /// What needs no change. Only the end of the task says it.
    stays: BTreeMap<Key, String>,
    /// What the agent saw for each box. Only the end of the task says it.
    seen: Vec<SawBox>,
}

impl Look {
    fn is_empty(&self) -> bool {
        self.new.is_empty()
            && self.changed.is_empty()
            && self.facts.is_empty()
            && self.next.is_empty()
            && self.learned.is_empty()
    }

    fn found(&self) -> impl Iterator<Item = &Found> {
        self.changed.iter().chain(&self.new)
    }
}

impl Workspace {
    /// What a push would send.
    pub fn changes(&self) -> Result<Changes, Stopped> {
        let look = self.look()?;
        let paths = |found: &[Found]| found.iter().map(|one| one.path.clone()).collect();
        Ok(Changes {
            new: paths(&look.new),
            changed: paths(&look.changed),
            facts: look.facts.len(),
            next: look.next.len(),
            tips: look.learned.len(),
            not_sent: look.not_sent,
            asides: self.asides()?.0,
        })
    }

    /// Sends what is new and changed in one commit, and ends the task if it is done. If anything has moved, it
    /// writes nothing and puts the other versions into the folder.
    pub fn push(&mut self, desk: &dyn Desk, done: bool, note: &str) -> Result<Sent, Stopped> {
        if !self.list.whole {
            return Err(Stopped::Folder(
                "the task was not brought to its end: run `factkeep pull` here first".into(),
            ));
        }
        let before = self.recover(desk)?;
        let task = if self.list.finished { None } else { self.still_open(desk)? };
        let look = self.look()?;
        refuse_strays(&look.not_sent)?;
        let mut sent = Sent {
            written: before.clone().unwrap_or_default(),
            drafts: Vec::new(),
            locked: Vec::new(),
            unseen: Vec::new(),
            tasks: Vec::new(),
            new_words: None,
            finished: self.list.finished,
        };
        // Only a result that it handed in can be corrected, and the server knows whether that still waits.
        let in_json = !(look.facts.is_empty() && look.next.is_empty() && look.learned.is_empty());
        if self.list.finished && (in_json || !look.new.is_empty()) {
            let first = look.new.first().map_or("what a JSON file has", |found| &*found.path);
            return Err(Stopped::Folder(format!(
                "the task is finished, so `{first}` cannot be sent with it: ask for a new task, or use \
                 `factkeep artifact put`. Only a result that you handed in can still be corrected"
            )));
        }
        let (waiting, looked_at) = self.asides()?;
        if !waiting.is_empty() {
            return Err(Stopped::Moved(waiting));
        }
        self.list.asides.clear();
        self.list.looked_at.extend(looked_at);
        let only_words = look.is_empty() && !done;
        if self.list.finished && look.is_empty() || only_words && (note.is_empty() || before.is_some()) {
            self.disk.save(&self.list)?;
            return Ok(sent);
        }
        let has_result = task
            .is_some_and(|task| !task.outputs.is_empty() || task.asked > 0 || !task.tips.learned.is_empty());
        if look.is_empty() && look.stays.is_empty() && !has_result && note.trim().is_empty() {
            return Err(Stopped::Folder(
                "the task has no result yet: write one into `outputs/`, or say with --note why there is none"
                    .into(),
            ));
        }
        self.refuse_moved(desk, &look)?;
        let (push, sending) = self.pack(desk, &look, done, note)?;
        self.list.sending = Some(sending.clone());
        self.disk.save(&self.list)?;
        let pushed = match desk.push(&push) {
            Ok(pushed) => pushed,
            Err(refusal) if refusal.code == "conflict" => {
                self.list.sending = None;
                self.disk.save(&self.list)?;
                self.refuse_moved(desk, &look)?;
                return Err(refusal.into());
            }
            // The answer may be lost and the work written. The next push finds out.
            Err(refusal) => return Err(refusal.into()),
        };
        self.list.know(&pushed.drafts);
        self.settle(sending, &pushed.written, pushed.held)?;
        sent.drafts = pushed.drafts;
        sent.locked = pushed.locked;
        sent.unseen = pushed.unseen;
        sent.written.extend(pushed.written);
        sent.tasks = pushed.tasks;
        sent.new_words = pushed.new_words;
        sent.finished = self.list.finished;
        Ok(sent)
    }

    /// The task as it is now. It stops if the task waits for a person or for someone to claim it again.
    fn still_open(&self, desk: &dyn Desk) -> Result<Option<Task>, Stopped> {
        let newest = desk.records(&[(self.list.held.task.clone(), None)])?.pop().flatten();
        let Some(task) = newest.and_then(|record| Task::read(&record.fact)) else { return Ok(None) };
        let why = match &task.state {
            State::Waiting(question) => format!(
                "the task waits for a person: {question}. Nothing was sent, and your files stay here. When \
                 `factkeep inbox` shows the task as ready, run `factkeep pull` here and push again"
            ),
            State::Open => "nobody holds the task now, so nothing was sent, and your files stay here: run \
                            `factkeep pull` here and push again"
                .into(),
            _ => return Ok(Some(task)),
        };
        Err(Stopped::Desk(Box::new(Refusal {
            code: "lost".into(),
            message: why,
            current: None,
            store: None,
            taken: None,
        })))
    }

    /// Finds out what became of a push whose answer never came, and gives what it wrote.
    ///
    /// A push makes the version of the task that follows the claim, so that version tells.
    pub(super) fn recover(&mut self, desk: &dyn Desk) -> Result<Option<Vec<Dependency>>, Stopped> {
        let Some(sending) = self.list.sending.clone() else { return Ok(None) };
        let Held { task, claim } = self.list.held.clone();
        if self.list.finished {
            // Only this folder corrects what it gave, so the versions that were sent tell whether they arrived.
            let now = desk.records(&[(task, None)])?.pop().flatten().and_then(|now| Task::read(&now.fact));
            let gave = now.map(|now| now.outputs).unwrap_or_default();
            let sent = sending.entries.iter().map(|one| Dependency::new(one.key.clone(), one.version));
            let sent: Vec<_> = sent.collect();
            if sent.iter().all(|one| gave.contains(one)) {
                self.settle(sending, &sent, None)?;
                return Ok(Some(sent));
            }
            self.list.sending = None;
            self.disk.save(&self.list)?;
            return Ok(None);
        }
        let next = Version(claim.0 + 1);
        let records = desk.records(&[(task.clone(), Some(claim)), (task.clone(), Some(next))])?;
        let read = |record: &Option<Record>| -> Option<Task> {
            serde_json::from_value(record.as_ref()?.fact.value.get("_task")?.clone()).ok()
        };
        let landed = match (read(&records[0]), read(&records[1])) {
            (Some(old), Some(new)) if arrived(&old, &new) => Some((old, new)),
            _ => None,
        };
        let Some((old, new)) = landed else {
            self.list.sending = None;
            self.disk.save(&self.list)?;
            return Ok(None);
        };
        self.list.know(&new.drafts);
        let all = new.outputs.into_iter().chain(new.tips.learned);
        let known = |one: &Dependency| old.outputs.contains(one) || old.tips.learned.contains(one);
        let written: Vec<_> = all.filter(|one| !known(one)).collect();
        let held = matches!(new.state, State::Claimed(_)).then_some(Held { task, claim: next });
        self.settle(sending, &written, held)?;
        Ok(Some(written))
    }

    /// Notes what was written.
    fn settle(
        &mut self,
        sending: Sending,
        written: &[Dependency],
        held: Option<Held>,
    ) -> Result<(), Stopped> {
        for mut entry in sending.entries {
            entry.key = self.list.known_as(entry.key);
            if let Some(got) = written.iter().find(|got| got.key == entry.key) {
                entry.version = got.version;
            }
            let all =
                if is_in(&entry.path, "inputs") { &mut self.list.inputs } else { &mut self.list.outputs };
            match all.iter_mut().find(|old| old.path == entry.path) {
                Some(old) => *old = entry,
                None => all.push(entry),
            }
        }
        self.list.told.extend(sending.told);
        self.list.finished = sending.done;
        self.list.sending = None;
        if let Some(held) = held {
            self.list.held = held;
        }
        self.disk.save(&self.list)
    }

    /// The versions of others that are still here, and those that someone has moved away.
    fn asides(&self) -> Result<(Vec<Aside>, BTreeMap<Key, Version>), Stopped> {
        let (mut here, mut gone) = (Vec::new(), BTreeMap::new());
        for aside in &self.list.asides {
            if self.disk.at(&aside.path)?.is_some() {
                here.push(aside.clone());
            } else {
                gone.insert(aside.key.clone(), aside.version);
            }
        }
        Ok((here, gone))
    }

    fn look(&self) -> Result<Look, Stopped> {
        let mut look = Look {
            new: Vec::new(),
            changed: Vec::new(),
            not_sent: Vec::new(),
            facts: Vec::new(),
            next: Vec::new(),
            learned: Vec::new(),
            stays: BTreeMap::new(),
            seen: Vec::new(),
        };
        let mut outputs = Vec::new();
        self.outputs("outputs", &mut outputs, &mut look.not_sent)?;
        for entry in &self.list.inputs {
            let Some(files) =
                now(&self.disk, &entry.path, entry.kind)?.filter(|files| !same(files, &entry.files))
            else {
                continue;
            };
            if entry.kind == Is::Fact {
                look.not_sent.push(Stray { path: entry.path.clone(), instead: "facts.json".into() });
                continue;
            }
            if let Some(other) = outputs.iter().find(|found| found.key == entry.key) {
                return Err(Stopped::Folder(format!(
                    "`{}` and `{}` are both `{}`, and both were changed: keep your work in one, and put the \
                     other back or delete it",
                    entry.path, other.path, entry.key
                )));
            }
            let Entry { path, kind, key, .. } = entry.clone();
            look.changed.push(Found { path, kind, key, files });
        }
        if self.disk.at("inputs")?.is_some() {
            let known: Vec<_> = self.list.inputs.iter().map(|entry| &entry.path).collect();
            let asides = self.list.asides.iter().map(|aside| &aside.path);
            let known: Vec<_> = known.into_iter().chain(asides).collect();
            for path in self.disk.files("inputs")? {
                let whole = format!("inputs/{path}");
                if !litter(&path) && !known.iter().any(|known| is_in(&whole, known)) {
                    look.not_sent.push(Stray { path: whole, instead: format!("outputs/{path}") });
                }
            }
        }
        self.strays(&mut look.not_sent)?;
        for found in outputs {
            match self.list.outputs.iter().find(|entry| entry.path == found.path) {
                Some(entry) if same(&found.files, &entry.files) => {}
                Some(_) => look.changed.push(found),
                None => look.new.push(found),
            }
        }
        look.facts = self.untold("facts.json", "fact")?;
        look.next = self.untold("next.json", "task")?;
        for (hash, entry) in self.untold(LEARNED, "tip")? {
            let entry = Learned::read(entry)
                .map_err(|problem| Stopped::Folder(format!("`{LEARNED}` cannot be sent: {problem}")))?;
            look.learned.push((hash, entry));
        }
        if let Some(text) = self.disk.read(STAYS)? {
            look.stays = serde_json::from_slice(&text).map_err(|error| {
                Stopped::Folder(format!(
                    "`{STAYS}` cannot be read: {error}. `TASK.md` shows what it looks like"
                ))
            })?;
        }
        if let Some(text) = self.disk.read(SEEN)? {
            look.seen = serde_json::from_slice(&text).map_err(|error| {
                Stopped::Folder(format!(
                    "`{SEEN}` cannot be read: {error}. `TASK.md` shows what it looks like"
                ))
            })?;
        }
        look.not_sent.sort();
        Ok(look)
    }

    /// Finds what lies beside the places of a task. Names with a dot in front are those of tools.
    fn strays(&self, not_sent: &mut Vec<Stray>) -> Result<(), Stopped> {
        let ours = [
            self.list.task.path.as_str(),
            "facts.json",
            "next.json",
            LEARNED,
            STAYS,
            SEEN,
            "inputs",
            "outputs",
            "agent",
            SCRATCH,
        ];
        let came: Vec<&str> = self.list.beside().map(|file| &*file.path).collect();
        for name in self.disk.names("")? {
            if name.starts_with('.') || litter(&name) || came.contains(&&*name) || ours.contains(&&*name) {
                continue;
            }
            let is_folder = self.disk.at(&name)?.is_some_and(|is| is.is_dir());
            let files = if is_folder {
                self.disk.files(&name)?.into_iter().map(|path| format!("{name}/{path}")).collect()
            } else {
                vec![name]
            };
            let files = files.into_iter().filter(|path| !litter(path));
            not_sent.extend(files.map(|path| Stray { instead: format!("outputs/{path}"), path }));
        }
        if let Some(agent) = &self.list.agent {
            let known: BTreeSet<_> = agent.files.iter().map(|file| &file.path).collect();
            let files = if self.disk.at("agent")?.is_some() { self.disk.files("agent")? } else { Vec::new() };
            for path in files.into_iter().filter(|path| !litter(path)) {
                let whole = format!("agent/{path}");
                if !known.contains(&whole) {
                    not_sent.push(Stray { path: whole, instead: format!("outputs/{path}") });
                }
            }
        }
        Ok(())
    }

    /// Finds every artifact in `outputs/`.
    fn outputs(
        &self,
        folder: &str,
        found: &mut Vec<Found>,
        not_sent: &mut Vec<Stray>,
    ) -> Result<(), Stopped> {
        if self.disk.at(folder)?.is_none() {
            return Ok(());
        }
        for name in self.disk.names(folder)? {
            let path = format!("{folder}/{name}");
            let Some(is) = self.disk.at(&path)? else { continue };
            if litter(&name) || self.list.asides.iter().any(|aside| aside.path == path) {
                continue;
            }
            if name.starts_with('.') {
                let instead = format!("{folder}/{}", name.trim_start_matches('.'));
                not_sent.push(Stray { path, instead });
                continue;
            }
            let (kind, bare) = match name.strip_suffix(names::FOLDER) {
                Some(bare) if is.is_dir() => (Is::Folder, bare),
                _ if is.is_dir() => {
                    self.outputs(&path, found, not_sent)?;
                    continue;
                }
                _ => (Is::File, name.strip_suffix(ending(&name)).unwrap_or(&name)),
            };
            let inside = folder.strip_prefix("outputs").unwrap_or_default().trim_start_matches('/');
            let key = if inside.is_empty() { bare.to_owned() } else { format!("{inside}/{bare}") };
            let key = names::key_of(&key).map_err(|problem| {
                Stopped::Folder(format!("`{path}` cannot be sent under its name: {problem}. Rename the file"))
            })?;
            let key = self.list.known_as(key);
            // An empty folder holds no work.
            let Some(files) = now(&self.disk, &path, kind)? else { continue };
            if let Some(other) = found.iter().find(|other| other.key == key) {
                return Err(Stopped::Folder(format!(
                    "`{}` and `{path}` would both be `{key}`: rename one",
                    other.path
                )));
            }
            found.push(Found { path, kind, key, files });
        }
        Ok(())
    }

    /// What a list in a file has that was not sent. The same words are never sent twice.
    fn untold<T: serde::de::DeserializeOwned>(
        &self,
        file: &str,
        what: &str,
    ) -> Result<Vec<(Hash, T)>, Stopped> {
        let Some(text) = self.disk.read(file)? else { return Ok(Vec::new()) };
        let bad = |error: serde_json::Error| {
            Stopped::Folder(format!("`{file}` cannot be read: {error}. `TASK.md` shows what it looks like"))
        };
        let all: Vec<Value> = serde_json::from_slice(&text).map_err(bad)?;
        let mut untold = Vec::new();
        for one in all {
            let hash = Hash::of(format!("{what} {one}").as_bytes());
            if !self.list.told.contains(&hash) {
                untold.push((hash, serde_json::from_value(one).map_err(bad)?));
            }
        }
        Ok(untold)
    }

    /// The version of an artifact that the agent saw last.
    fn saw(&self, key: &Key) -> Option<Version> {
        let entries = self.list.inputs.iter().chain(&self.list.outputs).filter(|entry| entry.key == *key);
        entries.map(|entry| entry.version).chain(self.list.looked_at.get(key).copied()).max()
    }

    /// Stops if someone else has changed one of these artifacts, and puts their version beside the agent's.
    fn refuse_moved(&mut self, desk: &dyn Desk, look: &Look) -> Result<(), Stopped> {
        let wanted: Vec<_> = look.found().map(|found| (found.key.clone(), None)).collect();
        if wanted.is_empty() {
            return Ok(());
        }
        let newest = desk.records(&wanted)?;
        let mut asides = Vec::new();
        for (found, newest) in look.found().zip(newest) {
            let Some(newest) = newest.filter(|newest| Some(newest.version) != self.saw(&found.key)) else {
                continue;
            };
            asides.push(self.put_aside(desk, found, newest)?);
        }
        if asides.is_empty() {
            return Ok(());
        }
        // Noted last, so that an aside that is not whole never counts as looked at.
        self.list.asides.clone_from(&asides);
        self.disk.save(&self.list)?;
        Err(Stopped::Moved(asides))
    }

    fn put_aside(&self, desk: &dyn Desk, found: &Found, newest: Record) -> Result<Aside, Stopped> {
        let version = newest.version;
        let end = if found.kind == Is::Folder { names::FOLDER } else { ending(&found.path) };
        let mut base =
            format!("{}.version-{}", found.path.strip_suffix(end).unwrap_or(&found.path), version.0);
        loop {
            let (loose, entry) = lay_out(newest.clone())?;
            let path = format!("{base}{}", loose.ending);
            let mut sources = BTreeMap::new();
            let entry = loose.settle(entry, path.clone(), &mut sources);
            let mut missing = Vec::new();
            let mut other = false;
            for file in &entry.files {
                match self.disk.hash(&file.path, LARGEST)? {
                    None => missing.push(file),
                    Some(kept) => other |= kept.sha256 != file.sha256,
                }
            }
            if other {
                base.push('_');
                continue;
            }
            for file in missing {
                if let Some(source) = sources.get(&file.path) {
                    fetch(desk, &self.disk, &file.path, source, false)?;
                }
            }
            return Ok(Aside { key: found.key.clone(), version, path, beside: found.path.clone() });
        }
    }

    /// Makes the request, and sends the files that are not there yet.
    fn pack(&self, desk: &dyn Desk, look: &Look, done: bool, note: &str) -> Result<(Push, Sending), Stopped> {
        let mut artifacts = Vec::new();
        let mut entries = Vec::new();
        for found in look.found() {
            let saw = self.saw(&found.key);
            let all = self.list.inputs.iter().chain(&self.list.outputs);
            let old = all.filter(|entry| entry.key == found.key).max_by_key(|entry| entry.version);
            let mut body = body(&self.disk, found)?;
            if let Body::Markdown(text) = &mut body
                && is_in(&found.path, "outputs")
            {
                *text = led_on(text, |to| self.page_at(&found.path, to));
            }
            let named = old.map(|old| old.title.clone()).filter(|title| !title.is_empty());
            let last = found.key.as_str().rsplit('/').next().unwrap_or_default().to_owned();
            let title = named
                .or_else(|| mandate_title(&self.disk, found, &body, None))
                .or_else(|| heading(&body))
                .unwrap_or(last);
            let cites = old.map(|old| old.cites.clone()).unwrap_or_default();
            let artifact = Artifact {
                title: title.clone(),
                body,
                cites: cites.clone(),
                from_file: None,
                trashed: false,
                asks: None,
            };
            send(desk, &self.disk, found, &artifact)?;
            artifacts.push(Made { key: found.key.clone(), saw, artifact: artifact.to_value() });
            let version = Version(saw.map_or(1, |saw| saw.0 + 1));
            let Found { path, kind, key, files } = found;
            let (path, key, files) = (path.clone(), key.clone(), files.clone());
            entries.push(Entry { key, version, path, kind: *kind, title, cites, files });
        }
        let mut used = Vec::new();
        for (_, entry) in &look.learned {
            match entry {
                Learned::Used(one) => used.push(one.clone()),
                Learned::Wrote(made) => artifacts.push(made.clone()),
            }
        }
        let told = look.facts.iter().map(|one| one.0).chain(look.next.iter().map(|one| one.0));
        let told = told.chain(look.learned.iter().map(|one| one.0)).collect();
        let push = Push {
            held: Some(self.list.held.clone()),
            used,
            artifacts,
            edits: Vec::new(),
            rests_on: std::collections::BTreeMap::new(),
            facts: look.facts.iter().map(|one| one.1.clone()).collect(),
            done,
            note: note.to_owned(),
            stays: if done { look.stays.clone() } else { BTreeMap::new() },
            next: look.next.iter().map(|one| one.1.clone()).collect(),
            words: self.words,
            order: self.order,
            seen: if done { look.seen.clone() } else { Vec::new() },
            dry_run: false,
        };
        Ok((push, Sending { entries, told, done: done || self.list.finished }))
    }

    /// The address of the page that a link to a file of `inputs/` means. The file is only in this folder, and the page
    /// is where people read. `None` for all else, which stays as it is written.
    fn page_at(&self, from: &str, to: &str) -> Option<String> {
        let (path, place) = to.find('#').map_or((to, ""), |at| to.split_at(at));
        // From the file, as Markdown means it, or from the folder of the task, as an agent sees it.
        let beside = path_beside(from, path);
        let key = path.trim_start_matches('/');
        let is_it = |one: &&Entry| {
            beside.as_deref() == Some(&*one.path) || path == one.path || key == one.key.as_str()
        };
        self.list.inputs.iter().find(is_it).map(|one| format!("/{}.md{place}", one.key))
    }
}

/// The files of an artifact as they are, or `None` if none is there.
pub(super) fn now(disk: &Disk, path: &str, kind: Is) -> Result<Option<Vec<OnDisk>>, Stopped> {
    let paths = if kind != Is::Folder {
        vec![path.to_owned()]
    } else {
        match disk.at(path)? {
            None => return Ok(None),
            Some(is) if is.is_dir() => {}
            Some(_) => {
                return Err(Stopped::Folder(format!("`{path}` must be a folder: rename the file")));
            }
        }
        let inner = disk.files(path)?;
        let inner: Vec<_> = inner.into_iter().filter(|inner| !litter(inner)).collect();
        if let Some(problem) = path_problem(inner.iter().map(|inner| &**inner)) {
            return Err(Stopped::Folder(format!("`{path}`: {problem}")));
        }
        inner.into_iter().map(|inner| format!("{path}/{inner}")).collect()
    };
    let mut files = Vec::new();
    for path in paths {
        if let Some(kept) = disk.hash(&path, LARGEST)? {
            files.push(OnDisk { path, sha256: kept.sha256, size: kept.size, was: None });
        }
    }
    Ok((!files.is_empty()).then_some(files))
}

pub(super) fn body(disk: &Disk, found: &Found) -> Result<Body, Stopped> {
    if found.kind == Is::Folder {
        let inner = |file: &OnDisk| {
            let path = file.path[found.path.len() + 1..].to_owned();
            (path, FileRef { sha256: file.sha256.to_string(), size: file.size })
        };
        return Ok(Body::Folder(found.files.iter().map(inner).collect()));
    }
    let file = &found.files[0];
    if can_be_readable(file.size) {
        let bytes = disk.read(&file.path)?.ok_or_else(|| changing(&file.path))?;
        if Hash::of(&bytes) != file.sha256 {
            return Err(changing(&file.path));
        }
        if let Some(body) = readable(&file.path, &bytes) {
            return Ok(body);
        }
    }
    let name = file.path.rsplit('/').next().unwrap_or_default().to_owned();
    let bytes = Bytes::Outside { sha256: file.sha256.to_string(), size: file.size };
    Ok(Body::File(File { media: media(&name).into(), name, bytes }))
}

/// Sends the files of an artifact that are not there yet.
pub(super) fn send(desk: &dyn Desk, disk: &Disk, found: &Found, artifact: &Artifact) -> Result<(), Stopped> {
    let outside: BTreeSet<_> = artifact.files().into_iter().map(|(sha256, _)| sha256).collect();
    for from in &found.files {
        let file = &from.sha256;
        if outside.contains(&*file.to_string()) && !desk.has(file)? {
            let mut open = disk.file(&from.path)?.ok_or_else(|| changing(&from.path))?;
            desk.send(file, from.size, &mut open)?;
        }
    }
    Ok(())
}

/// Whether the second version of a task is what a push from the first one makes, and not what a longer claim, a
/// new claim or a person makes.
fn arrived(old: &Task, new: &Task) -> bool {
    let State::Claimed(ours) = &old.state else { return false };
    match &new.state {
        State::Done => true,
        State::Claimed(claim) => {
            (&claim.by, &claim.instance, new.tries) == (&ours.by, &ours.instance, old.tries)
                && (&new.outputs, &new.note, new.asked, &new.tips)
                    != (&old.outputs, &old.note, old.asked, &old.tips)
        }
        _ => false,
    }
}

fn changing(path: &str) -> Stopped {
    Stopped::Folder(format!("`{path}` changed while it was sent, and nothing was written: push again"))
}

fn same(now: &[OnDisk], before: &[OnDisk]) -> bool {
    let of =
        |files: &[OnDisk]| files.iter().map(|file| (file.path.clone(), file.sha256)).collect::<BTreeSet<_>>();
    of(now) == of(before)
}

fn refuse_strays(strays: &[Stray]) -> Result<(), Stopped> {
    if strays.is_empty() {
        return Ok(());
    }
    let named = strays.iter().take(MOST_NAMED);
    let named: Vec<_> =
        named.map(|Stray { path, instead }| format!("`{path}` belongs in `{instead}`")).collect();
    let more = match strays.len().saturating_sub(MOST_NAMED) {
        0 => String::new(),
        more => format!(", and {more} more"),
    };
    Err(Stopped::Folder(format!(
        "nothing was sent, because these files would stay here: {}{more}. Move each one there if it is a result, and \
         else into `{SCRATCH}/`, which is never sent",
        named.join(", ")
    )))
}

/// What desktops leave in every folder.
fn litter(path: &str) -> bool {
    matches!(path.rsplit('/').next(), Some(".DS_Store" | "Thumbs.db" | "desktop.ini"))
}
