//! Replays the commits of the vault into versions of facts.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use factkeep_contract::{
    At, Author, CommitId, Dependency, Fact, Key, Record, StoreError, Timestamp, Unreadable, Version,
};
use serde_json::Value;

use crate::config::Config;
use crate::git::{Git, failed};
use crate::note::{self, Draft, Note, Source};
use crate::{links, names};

/// A note that changed, and what it holds now. `None` means that it is gone.
pub type Change = (String, Option<Arc<Note>>);

/// Everything recorded up to one commit of Git.
pub struct History {
    pub head: Option<String>,
    settings: Vec<u8>,
    pub config: Config,
    /// When each commit was recorded. The first commit is number 1.
    commits: Vec<Timestamp>,
    pub state: State,
    /// Every note ever stored, by its name in Git. That name says exactly what it holds, so it never goes stale.
    notes: HashMap<String, Arc<Note>>,
}

/// The notes and facts at one point, with all earlier versions.
#[derive(Clone, Default)]
pub struct State {
    pub files: BTreeMap<String, File>,
    /// Paths by the last part of their name, in lower case.
    by_name: HashMap<String, BTreeSet<String>>,
    /// The notes that say they are this fact. More than one is a mistake.
    owners: HashMap<Key, BTreeSet<String>>,
    pub facts: BTreeMap<Key, Timeline>,
}

#[derive(Clone)]
pub struct File {
    pub note: Arc<Note>,
    /// Its key, whether or not it is a fact. `None` if no key can be made from its name.
    pub key: Option<Key>,
}

/// One key over time.
#[derive(Clone, Default)]
pub struct Timeline {
    pub records: Vec<Arc<Record>>,
    /// What the last record was made from.
    last: Option<Draft>,
    standing: Vec<(CommitId, Standing)>,
}

/// What a key was from one commit on.
#[derive(Clone, Debug, PartialEq)]
pub enum Standing {
    Absent,
    /// It has a fact, the record with this version.
    Present(Version),
    /// There is something, but it cannot be read.
    Broken(String),
}

/// What a link leads to.
pub enum Found<'a> {
    One(&'a str),
    Many(Vec<&'a str>),
    None,
}

impl History {
    /// Reads the history up to `head`, reusing what `before` has already read.
    pub fn load(
        git: &Git,
        head: Option<String>,
        settings: Vec<u8>,
        before: Option<&Arc<Self>>,
    ) -> Result<Arc<Self>, StoreError> {
        let same_settings = before.filter(|before| before.settings == settings);
        if let Some(before) = same_settings.filter(|before| before.head == head) {
            return Ok(Arc::clone(before));
        }
        let config = Config::parse(&settings)
            .map_err(|reason| failed(format!("{} has a mistake: {reason}", crate::config::FILE)))?;
        // What was read stays right as long as the main line only goes on.
        let mut known = None;
        if let Some(before) = same_settings
            && let (Some(earlier), Some(head)) = (&before.head, &head)
            && git.continues(earlier, head)?
        {
            known = Some((before, format!("{earlier}..{head}")));
        }
        let line = known.as_ref().map(|(_, line)| line).or(head.as_ref());
        let commits = line.map(|line| git.log(line)).transpose()?.unwrap_or_default();
        let known = known.map(|(before, _)| before);

        let used: BTreeSet<&String> = commits
            .iter()
            .flat_map(|commit| &commit.changes)
            .filter_map(|(_, object)| object.as_ref())
            .collect();
        let mut notes = known.map(|known| known.notes.clone()).unwrap_or_default();
        let mut missing = Vec::new();
        for object in used {
            if notes.contains_key(object) {
                continue;
            }
            match same_settings.and_then(|before| before.notes.get(object)) {
                Some(note) => {
                    notes.insert(object.clone(), Arc::clone(note));
                }
                None => missing.push(object.clone()),
            }
        }
        for (object, content) in git.objects(&missing)? {
            notes.insert(object, Arc::new(note::parse_bytes(&content, &config)));
        }

        let mut history = Self {
            head,
            settings,
            config,
            commits: known.map(|known| known.commits.clone()).unwrap_or_default(),
            state: known.map(|known| known.state.clone()).unwrap_or_default(),
            notes,
        };
        for commit in commits {
            // People's clocks disagree. A commit never counts as earlier than the one before it.
            let recorded_at =
                history.commits.last().map_or(commit.recorded_at, |last| commit.recorded_at.max(*last));
            history.commits.push(recorded_at);
            let changes = commit
                .changes
                .into_iter()
                .map(|(path, object)| (path, object.and_then(|object| history.notes.get(&object).cloned())))
                .collect();
            let number = history.last();
            history.state.apply(changes, number, recorded_at, &commit.by);
        }
        Ok(Arc::new(history))
    }

    pub fn last(&self) -> CommitId {
        CommitId(self.commits.len() as u64)
    }

    pub fn last_recorded(&self) -> Option<Timestamp> {
        self.commits.last().copied()
    }

    /// The commit that a view of the past stands at.
    pub fn resolve(&self, at: At) -> Result<CommitId, StoreError> {
        match at {
            At::Commit(commit) if commit > self.last() => Err(StoreError::UnknownCommit(commit)),
            At::Commit(commit) => Ok(commit),
            At::Latest => Ok(self.last()),
            At::Time(moment) => {
                Ok(CommitId(self.commits.partition_point(|recorded| *recorded <= moment) as u64))
            }
        }
    }
}

impl Timeline {
    pub fn standing(&self, at: CommitId) -> &Standing {
        let count = self.standing.partition_point(|(commit, _)| *commit <= at);
        count.checked_sub(1).map_or(&Standing::Absent, |index| &self.standing[index].1)
    }

    fn now(&self) -> &Standing {
        self.standing.last().map_or(&Standing::Absent, |(_, standing)| standing)
    }

    fn stand(&mut self, commit: CommitId, standing: Standing) {
        if *self.now() != standing {
            self.standing.push((commit, standing));
        }
    }

    /// The record that is current, or why there is none to give.
    pub fn record(&self, at: CommitId) -> Result<Option<&Arc<Record>>, &str> {
        match self.standing(at) {
            Standing::Absent => Ok(None),
            Standing::Present(version) => Ok(self.version(*version)),
            Standing::Broken(reason) => Err(reason),
        }
    }

    pub fn version(&self, version: Version) -> Option<&Arc<Record>> {
        self.records.get(usize::try_from(version.0).ok()?.checked_sub(1)?)
    }

    fn next_version(&self) -> Version {
        Version(self.records.len() as u64 + 1)
    }
}

impl State {
    /// The records that are current, in the order asked, or every key among them that cannot be read.
    pub fn records<'a>(
        &self,
        keys: impl Iterator<Item = &'a Key>,
        at: CommitId,
    ) -> Result<Vec<Option<&Arc<Record>>>, StoreError> {
        let mut unreadable = Vec::new();
        let mut found = Vec::new();
        for key in keys {
            match self.facts.get(key).map_or(Ok(None), |timeline| timeline.record(at)) {
                Ok(record) => found.push(record),
                Err(problem) => unreadable.push(Unreadable { key: key.clone(), problem: problem.to_owned() }),
            }
        }
        if unreadable.is_empty() { Ok(found) } else { Err(StoreError::Unreadable(unreadable)) }
    }

    /// Moves on by one commit.
    pub fn apply(&mut self, changes: Vec<Change>, commit: CommitId, recorded_at: Timestamp, by: &Author) {
        let mut touched = BTreeSet::new();
        for (path, note) in changes {
            touched.extend(self.remove(&path));
            if let Some(note) = note {
                touched.extend(self.insert(path, note));
            }
        }

        // First every new version gets its number, so that notes changed together can name each other.
        let mut fresh = BTreeMap::new();
        for key in touched {
            let standing = self.judge(&key);
            let timeline = self.facts.entry(key.clone()).or_default();
            let standing = match standing {
                Ok(None) => Standing::Absent,
                Err(reason) => Standing::Broken(reason),
                Ok(Some(draft)) => {
                    if *timeline.now() != Standing::Absent && timeline.last.as_ref() == Some(&draft) {
                        Standing::Present(Version(timeline.records.len() as u64))
                    } else {
                        let version = timeline.next_version();
                        fresh.insert(key, (draft, version));
                        continue;
                    }
                }
            };
            timeline.stand(commit, standing);
        }
        let numbers: BTreeMap<_, _> =
            fresh.iter().map(|(key, (_, version))| (key.clone(), *version)).collect();
        for (key, (draft, version)) in fresh {
            let from = self.owner(&key).unwrap_or_default().to_owned();
            let fact = self.resolve(&draft, &from, &numbers, self.before(&key));
            let record = Record {
                id: None,
                made: None,
                addresses: Vec::new(),
                before: Vec::new(),
                key: key.clone(),
                version,
                commit,
                recorded_at,
                by: by.clone(),
                fact,
            };
            let timeline = self.facts.entry(key).or_default();
            timeline.records.push(Arc::new(record));
            timeline.last = Some(draft);
            timeline.stand(commit, Standing::Present(version));
        }
    }

    fn remove(&mut self, path: &str) -> Option<Key> {
        let file = self.files.remove(path)?;
        let name = names::title(path).to_lowercase();
        if let Some(paths) = self.by_name.get_mut(&name) {
            paths.remove(path);
        }
        let key = file.key.filter(|_| file.note.draft.is_some())?;
        if let Some(paths) = self.owners.get_mut(&key) {
            paths.remove(path);
        }
        Some(key)
    }

    fn insert(&mut self, path: String, note: Arc<Note>) -> Option<Key> {
        let key = note.key.clone().or_else(|| names::key(names::stem(&path)));
        self.by_name.entry(names::title(&path).to_lowercase()).or_default().insert(path.clone());
        let owned = key.clone().filter(|_| note.draft.is_some());
        if let Some(key) = &owned {
            self.owners.entry(key.clone()).or_default().insert(path.clone());
        }
        self.files.insert(path, File { note, key });
        owned
    }

    /// The notes that say they are this fact.
    pub fn owners(&self, key: &Key) -> impl Iterator<Item = &str> {
        self.owners.get(key).into_iter().flatten().map(String::as_str)
    }

    /// The one note that holds this fact.
    pub fn owner(&self, key: &Key) -> Option<&str> {
        let mut owners = self.owners(key);
        owners.next().filter(|_| owners.next().is_none())
    }

    /// What a key holds now: nothing, a fact, or something that cannot be read.
    fn judge(&self, key: &Key) -> Result<Option<Draft>, String> {
        let owners: Vec<_> = self.owners(key).collect();
        match owners[..] {
            [] => Ok(None),
            [path] => {
                let Some(file) = self.files.get(path) else { return Ok(None) };
                if let Some(mistake) = file.note.mistakes.first() {
                    let line = mistake.line.map(|line| format!(":{line}")).unwrap_or_default();
                    return Err(format!("{path}{line}: {}: {}", mistake.problem, mistake.fix));
                }
                Ok(drafted(&file.note, path))
            }
            _ => Err(format!(
                "the notes {} all have the key `{key}`: rename one, or give one its own `key:`",
                owners.join(", ")
            )),
        }
    }

    /// What a new version of this key follows. A key that was gone starts anew.
    fn before(&self, key: &Key) -> Option<&Timeline> {
        self.facts.get(key).filter(|timeline| *timeline.now() != Standing::Absent)
    }

    /// Turns links into versions. `numbers` holds the versions that this commit adds.
    ///
    /// Only a new value shows that someone worked it out again. So with the same value as `before`, a link that
    /// was there keeps its version, or an edit of the words would hide that the source has moved.
    fn resolve(
        &self,
        draft: &Draft,
        from: &str,
        numbers: &BTreeMap<Key, Version>,
        before: Option<&Timeline>,
    ) -> Fact {
        let last = before.and_then(|timeline| Some((timeline.last.as_ref()?, timeline.records.last()?)));
        let last = last.filter(|(last, _)| last.fact.value == draft.fact.value);
        let kept = |link: &Source, key: &Key| {
            let (last, record) = last?;
            let index = last.sources.iter().position(|source| source == link)?;
            // Version 0 stood for no fact, so nothing can have moved under it.
            record
                .fact
                .rests_on
                .get(index)
                .filter(|kept| kept.key == *key && kept.version != Version(0))
                .cloned()
        };
        let mut fact = draft.fact.clone();
        fact.rests_on = draft
            .sources
            .iter()
            .filter_map(|source| match source {
                Source::Pinned(dependency) => Some(dependency.clone()),
                Source::Link(link) => {
                    let key = match self.find(link, from) {
                        Found::One(path) => self.files.get(path).and_then(|file| file.key.clone()),
                        Found::Many(_) | Found::None => names::key(names::stem(link)),
                    };
                    // A name that no key can be made from still has to show up as missing.
                    let key = key.or_else(|| Key::parse("unnamed").ok())?;
                    if let Some(kept) = kept(source, &key) {
                        return Some(kept);
                    }
                    let current = numbers.get(&key).copied().or_else(|| match self.facts.get(&key)?.now() {
                        Standing::Present(version) => Some(*version),
                        Standing::Absent | Standing::Broken(_) => None,
                    });
                    // Nothing ever has version 0, so a source that is not a fact counts as missing.
                    Some(Dependency { key, version: current.unwrap_or(Version(0)) })
                }
            })
            .collect();
        fact
    }

    /// What the store will read from a note once it is committed.
    pub fn meaning(
        &self,
        note: &Note,
        path: &str,
        key: &Key,
        numbers: &BTreeMap<Key, Version>,
    ) -> Option<Fact> {
        let draft = drafted(note, path).filter(|_| note.mistakes.is_empty())?;
        match self.before(key) {
            // The same words add no version, so their links keep the versions they had.
            Some(timeline) if timeline.last.as_ref() == Some(&draft) => {
                timeline.records.last().map(|record| record.fact.clone())
            }
            timeline => Some(self.resolve(&draft, path, numbers, timeline)),
        }
    }

    /// The note a link leads to. It never picks one of several.
    pub fn find(&self, link: &str, from: &str) -> Found<'_> {
        let link = names::stem(link).trim_start_matches('/').to_lowercase();
        let is = |path: &str, wanted: &str| names::stem(path).to_lowercase() == wanted;
        let last = link.rsplit('/').next().unwrap_or(&link);
        let named: Vec<&str> = self.by_name.get(last).into_iter().flatten().map(String::as_str).collect();
        if link.starts_with("./") || link.starts_with("../") {
            let wanted = links::joined(&from.to_lowercase(), &link);
            let mut found =
                named.into_iter().filter(|path| wanted.as_deref().is_some_and(|wanted| is(path, wanted)));
            return found.next().map_or(Found::None, Found::One);
        }
        let exact: Vec<_> = named.iter().copied().filter(|path| is(path, &link)).collect();
        let below = format!("/{link}");
        let found = if exact.is_empty() {
            named.into_iter().filter(|path| names::stem(path).to_lowercase().ends_with(&below)).collect()
        } else {
            exact
        };
        match found[..] {
            [one] => Found::One(one),
            [] => {
                let owner = Key::parse(&link).ok().and_then(|key| self.owner(&key));
                owner.map_or(Found::None, Found::One)
            }
            _ => Found::Many(found),
        }
    }
}

/// The fact in a note, with its title or its name as the value if it gives none.
fn drafted(note: &Note, path: &str) -> Option<Draft> {
    let mut draft = note.draft.clone()?;
    if !draft.has_value {
        let title = note.title.clone().unwrap_or_else(|| names::title(path).to_owned());
        draft.fact.value = Value::String(title);
        draft.has_value = true;
    }
    Some(draft)
}
