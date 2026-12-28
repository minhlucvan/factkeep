//! Replays the commits of the vault into versions of facts.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use factkeep_contract::moves::{self, Log, Move, Moves, Stretch, Trace};
use factkeep_contract::{
    At, Author, CommitId, Dependency, Fact, FactId, Key, Recipe, Record, StoreError, Timestamp, Unreadable,
    Version, all_or_unreadable,
};
use serde_json::Value;

use crate::config::Config;
use crate::git::{Git, RawChange, RawCommit, failed};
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
    pub moves: Moves,
    /// Where each commit wrote a version, by the id of a fact that begins there.
    wrote: BTreeMap<CommitId, Arc<HashMap<FactId, Key>>>,
    /// What looks like a move and is none.
    pub misses: Vec<Miss>,
}

/// What looks like a move in a commit, and does not count as one.
#[derive(Clone, Debug)]
pub struct Miss {
    pub commit: CommitId,
    /// The keys it is about, if they are keys.
    pub keys: Vec<Key>,
    pub why: Why,
}

#[derive(Clone, Debug)]
pub enum Why {
    /// A line of the commit names a move that the files do not show. This is what it says.
    Line(String),
    /// Notes with the same content were renamed: these paths went, and these came.
    Same(Vec<String>, Vec<String>),
}

/// One commit, or the edits that will be in the next one.
pub struct Step<'a> {
    pub commit: CommitId,
    pub recorded_at: Timestamp,
    pub by: &'a Author,
    /// How some of the facts were made.
    pub made: BTreeMap<Key, Recipe>,
    /// Whether Git has it. A fact gets its id from its first commit, so an edit has none yet.
    pub is_recorded: bool,
}

#[derive(Clone)]
pub struct File {
    pub note: Arc<Note>,
    /// Its key, whether or not it is a fact. `None` if no key can be made from its name.
    pub key: Option<Key>,
}

/// One key over time.
#[derive(Clone)]
pub struct Timeline {
    /// Every version that was written here. After a move they can belong to more than one fact.
    pub records: Vec<Arc<Record>>,
    /// The highest version that was ever here. A fact can bring it along from another key.
    pub top: Version,
    /// The newest version of what stands here, wherever it was written.
    last: Option<Last>,
    standing: Vec<(CommitId, Standing)>,
}

/// What the newest version was made from.
#[derive(Clone)]
struct Last {
    draft: Draft,
    record: Arc<Record>,
    /// Its value is the name of its file, because the note gives none.
    is_named: bool,
    /// It moved in the commit that is being read, so another name of its file is no new value.
    has_moved: bool,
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
            .filter_map(|change| change.now.as_ref())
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
            let number = history.last();
            let (moves, mut misses) = history.moves_of(&commit, recorded_at);
            let made = commit.made.iter().filter_map(|line| recipe(line)).collect();
            let changes = commit
                .changes
                .into_iter()
                .map(|RawChange { path, now, .. }| {
                    (path, now.and_then(|object| history.notes.get(&object).cloned()))
                })
                .collect();
            let step = Step { commit: number, recorded_at, by: &commit.by, made, is_recorded: true };
            for wrong in history.state.apply(changes, moves, step) {
                misses.push(wrong);
            }
            history.state.misses.extend(misses);
        }
        Ok(Arc::new(history))
    }

    /// What this commit says or shows about moves: those to try, and those that cannot be one.
    fn moves_of(&self, commit: &RawCommit, recorded_at: Timestamp) -> (Vec<Claim>, Vec<Miss>) {
        let number = self.last();
        let (mut claims, mut misses) = (Vec::new(), Vec::new());
        for line in &commit.moved {
            let keys: Vec<Key> = line.split(' ').filter_map(|key| Key::parse(key).ok()).collect();
            let miss = Miss { commit: number, keys: keys.clone(), why: Why::Line(line.clone()) };
            match <[Key; 2]>::try_from(keys) {
                Ok([from, to]) if *line == format!("{from} {to}") => claims.push(Claim { from, to, miss }),
                _ => misses.push(miss),
            }
        }
        if self.config.follows_from.is_none_or(|from| recorded_at < from) {
            return (claims, misses);
        }
        // Which paths a content left, and which it came to.
        let mut contents: BTreeMap<&String, [Vec<(&String, Key)>; 2]> = BTreeMap::new();
        for RawChange { path, before, now } in &commit.changes {
            let (object, side) = match (before, now) {
                (Some(object), None) => (object, 0),
                (None, Some(object)) => (object, 1),
                _ => continue,
            };
            // A note that names its own key keeps it under every name.
            let is_named =
                self.notes.get(object).is_some_and(|note| note.draft.is_some() && note.key.is_none());
            let key = names::key(names::stem(path)).filter(|_| is_named);
            let claimed = |key: &Key| claims.iter().any(|claim| claim.from == *key || claim.to == *key);
            if let Some(key) = key.filter(|key| !claimed(key)) {
                contents.entry(object).or_default()[side].push((path, key));
            }
        }
        for [gone, new] in contents.into_values().filter(|sides| sides.iter().all(|side| !side.is_empty())) {
            let paths = |side: &[(&String, Key)]| side.iter().map(|(path, _)| (*path).clone()).collect();
            let why = Why::Same(paths(&gone), paths(&new));
            let keys = gone.iter().chain(&new).map(|(_, key)| key.clone()).collect();
            let miss = Miss { commit: number, keys, why };
            match (&gone[..], &new[..]) {
                ([(_, from)], [(_, to)]) if from == to => {}
                ([(_, from)], [(_, to)]) => claims.push(Claim { from: from.clone(), to: to.clone(), miss }),
                _ => misses.push(miss),
            }
        }
        (claims, misses)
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

/// A move that a commit says or shows, and what to tell if it is none.
pub struct Claim {
    pub from: Key,
    pub to: Key,
    pub miss: Miss,
}

/// A key and a recipe, as a line of a commit gives them.
fn recipe(line: &str) -> Option<(Key, Recipe)> {
    let (key, made) = line.split_once(' ')?;
    let made: Recipe = serde_json::from_str(made).ok()?;
    Some((Key::parse(key).ok()?, made)).filter(|(_, made)| made.problem().is_none())
}

impl Default for Timeline {
    fn default() -> Self {
        Self { records: Vec::new(), top: Version(0), last: None, standing: Vec::new() }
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

    pub fn version(&self, version: Version) -> Option<&Arc<Record>> {
        self.records.get(self.records.binary_search_by_key(&version, |record| record.version).ok()?)
    }

    /// Whether anything here changed after this commit.
    fn changed_after(&self, commit: CommitId) -> bool {
        self.standing.last().is_some_and(|(last, _)| *last > commit)
            || self.records.last().is_some_and(|record| record.commit > commit)
    }
}

/// The notes as they were after one commit.
pub struct Then<'a> {
    pub state: &'a State,
    pub at: CommitId,
}

impl<'a> Then<'a> {
    fn stands(&self, key: &Key) -> &'a Standing {
        self.state.facts.get(key).map_or(&Standing::Absent, |timeline| timeline.standing(self.at))
    }

    /// The keys that have something, in order, also if it cannot be read.
    pub fn standing(&self) -> impl Iterator<Item = &'a Key> {
        let at = self.at;
        let standing = move |(_, timeline): &(&Key, &Timeline)| *timeline.standing(at) != Standing::Absent;
        self.state.facts.iter().filter(standing).map(|(key, _)| key)
    }

    pub fn get(&self, key: &Key) -> Result<Option<Record>, StoreError> {
        // A note that cannot be read is there, so it does not lead on to one that left this key.
        self.holds(key)?;
        let Some(trace) = Trace::find(self, key)? else { return Ok(None) };
        if !self.holds(trace.key())? {
            return Ok(None);
        }
        let newest = trace.newest(self)?.and_then(|(key, version)| self.state.version(key, version));
        newest.map(|record| trace.complete(self, Record::clone(record))).transpose()
    }

    /// The records that are current, in the order asked, or every key among them that cannot be read.
    pub fn records<'b>(
        &self,
        keys: impl Iterator<Item = &'b Key>,
    ) -> Result<Vec<Option<Record>>, StoreError> {
        all_or_unreadable(keys.map(|key| self.get(key)))
    }

    pub fn history(&self, key: &Key) -> Result<Vec<Record>, StoreError> {
        // This fails if the key cannot be read now.
        self.get(key)?;
        let Some(trace) = Trace::find(self, key)? else { return Ok(Vec::new()) };
        let id = trace.id(self)?;
        let mut all = Vec::new();
        for Stretch { key, above, left } in &trace.stretches {
            let is_here = |record: &&Arc<Record>| {
                record.version > *above && left.as_ref().is_none_or(|left| record.version <= left.version)
            };
            let here = self.versions(key).iter().filter(is_here);
            all.extend(here.map(|record| Record { id: id.clone(), ..Record::clone(record) }));
        }
        if let Some(newest) = all.pop() {
            all.push(Record { key: newest.key.clone(), ..trace.complete(self, newest)? });
        }
        Ok(all)
    }

    /// The versions that were written at a key.
    fn versions(&self, key: &Key) -> &'a [Arc<Record>] {
        let all = self.state.facts.get(key).map(|timeline| timeline.records.as_slice()).unwrap_or_default();
        &all[..all.partition_point(|record| record.commit <= self.at)]
    }
}

impl Log for Then<'_> {
    fn left(&self, key: &Key, end: u64) -> Result<Option<Move>, StoreError> {
        Ok(self.state.moves.left(key, end, self.at))
    }

    fn came(&self, key: &Key, end: u64) -> Result<Option<Move>, StoreError> {
        Ok(self.state.moves.came(key, end, self.at))
    }

    fn next(&self, key: &Key, start: u64) -> Result<Option<Move>, StoreError> {
        Ok(self.state.moves.next(key, start, self.at))
    }

    fn begun(&self, key: &Key, above: Version) -> Result<Option<FactId>, StoreError> {
        // Each version holds the id of a fact that begins with it.
        Ok(self.versions(key).iter().find(|record| record.version > above).and_then(|first| first.id.clone()))
    }

    fn written(&self, id: &FactId) -> Result<Option<(Key, u64)>, StoreError> {
        let commit = id.commit();
        let key = self.state.wrote.get(&commit).filter(|_| commit <= self.at).and_then(|wrote| wrote.get(id));
        Ok(key.map(|key| (key.clone(), self.state.moves.upto(commit))))
    }

    fn newest(
        &self,
        key: &Key,
        above: Version,
        upto: Option<Version>,
    ) -> Result<Option<Version>, StoreError> {
        let fits = |version: &Version| upto.is_none_or(|upto| *version <= upto);
        let newest = self.versions(key).iter().rev().map(|record| record.version).find(fits);
        Ok(newest.filter(|version| *version > above))
    }

    fn holds(&self, key: &Key) -> Result<bool, StoreError> {
        match self.stands(key) {
            Standing::Absent => Ok(false),
            Standing::Present(_) => Ok(true),
            Standing::Broken(problem) => {
                let bad = Unreadable::new(key.clone(), problem.clone());
                Err(StoreError::Unreadable(vec![bad]))
            }
        }
    }
}

impl State {
    /// Everything that this state knows.
    pub fn now(&self) -> Then<'_> {
        Then { state: self, at: CommitId(u64::MAX) }
    }

    pub fn version(&self, key: &Key, version: Version) -> Option<&Arc<Record>> {
        self.facts.get(key)?.version(version)
    }

    /// What looked like a move, and nothing was done about it since.
    pub fn open_misses(&self) -> impl Iterator<Item = &Miss> {
        let settled = |miss: &Miss, key| {
            self.facts.get(key).is_some_and(|timeline: &Timeline| timeline.changed_after(miss.commit))
        };
        self.misses.iter().filter(move |miss| !miss.keys.iter().any(|key| settled(miss, key)))
    }

    /// Moves on by one commit. Gives back what looked like a move and is none.
    pub fn apply(&mut self, changes: Vec<Change>, moves: Vec<Claim>, step: Step<'_>) -> Vec<Miss> {
        let mut touched = self.shift(changes);
        let (moved, misses) = self.carry(moves, &step);
        touched.extend(moved);
        self.settle(touched, step);
        misses
    }

    /// Puts other notes at these paths, and gives the keys that this is about.
    pub fn shift(&mut self, changes: Vec<Change>) -> BTreeSet<Key> {
        let mut touched = BTreeSet::new();
        for (path, note) in changes {
            touched.extend(self.remove(&path));
            if let Some(note) = note {
                touched.extend(self.insert(path, note));
            }
        }
        touched
    }

    /// Takes the facts along whose notes moved. A move counts only if the files show it, and if a store would do it.
    pub fn carry(&mut self, claims: Vec<Claim>, step: &Step<'_>) -> (Vec<Key>, Vec<Miss>) {
        let (mut moved, mut misses) = (Vec::new(), Vec::new());
        for Claim { from, to, miss } in claims {
            let before = Then { state: self, at: CommitId(step.commit.0 - 1) };
            let shown = self.owners(&from).next().is_none() && self.owner(&to).is_some();
            let is_first = !moved.contains(&from) && !moved.contains(&to);
            let last = self.facts.get(&from).and_then(|timeline| timeline.last.clone());
            let may = moves::may_go(&before, &from, &to).ok();
            let (true, true, Some(last), Some((_, version))) = (shown, is_first, last, may) else {
                misses.push(miss);
                continue;
            };
            self.moves.add(Move {
                number: 0,
                commit: step.commit,
                moved_at: step.recorded_at,
                by: step.by.clone(),
                from: from.clone(),
                to: to.clone(),
                version,
            });
            self.facts.entry(from.clone()).or_default().stand(step.commit, Standing::Absent);
            let timeline = self.facts.entry(to.clone()).or_default();
            timeline.top = timeline.top.max(version);
            timeline.last = Some(Last { has_moved: true, ..last });
            timeline.stand(step.commit, Standing::Present(version));
            moved.extend([from, to]);
        }
        (moved, misses)
    }

    /// Gives a new version to each of these keys that says something new.
    fn settle(&mut self, touched: BTreeSet<Key>, mut step: Step<'_>) {
        let commit = step.commit;
        // First every new version gets its number, so that notes changed together can name each other.
        let mut fresh = BTreeMap::new();
        for key in &touched {
            let standing = self.judge(key);
            let timeline = self.facts.entry(key.clone()).or_default();
            let standing = match standing {
                Ok(None) => Standing::Absent,
                Err(reason) => Standing::Broken(reason),
                Ok(Some((draft, is_named))) => {
                    let is_there = *timeline.now() != Standing::Absent;
                    match timeline.last.as_mut().filter(|last| is_there && last.draft == draft) {
                        Some(last) => {
                            last.is_named = is_named;
                            Standing::Present(timeline.top)
                        }
                        None => {
                            let version = Version(timeline.top.0 + 1);
                            fresh.insert(key.clone(), (draft, is_named, version));
                            continue;
                        }
                    }
                }
            };
            timeline.stand(commit, standing);
        }
        let numbers: BTreeMap<_, _> =
            fresh.iter().map(|(key, (_, _, version))| (key.clone(), *version)).collect();
        for (key, (draft, is_named, version)) in fresh {
            let from = self.owner(&key).unwrap_or_default().to_owned();
            let fact = self.resolve(&draft, is_named, &from, &numbers, self.before(&key));
            let id = step.is_recorded.then(|| FactId::begun(commit, step.recorded_at, &key));
            let record = Arc::new(Record {
                trashed: false,
                since: Vec::new(),
                id,
                made: step.made.remove(&key),
                addresses: Vec::new(),
                before: Vec::new(),
                key: key.clone(),
                version,
                commit,
                recorded_at: step.recorded_at,
                by: step.by.clone(),
                fact,
            });
            let timeline = self.facts.entry(key).or_default();
            timeline.records.push(Arc::clone(&record));
            timeline.top = version;
            timeline.last = Some(Last { draft, record, is_named, has_moved: false });
            timeline.stand(commit, Standing::Present(version));
        }
        for key in &touched {
            if let Some(last) = self.facts.get_mut(key).and_then(|timeline| timeline.last.as_mut()) {
                last.has_moved = false;
            }
        }
        if step.is_recorded && !numbers.is_empty() {
            let id = |key| (FactId::begun(commit, step.recorded_at, &key), key);
            self.wrote.insert(commit, Arc::new(numbers.into_keys().map(id).collect()));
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
    fn judge(&self, key: &Key) -> Result<Option<(Draft, bool)>, String> {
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
        is_named: bool,
        from: &str,
        numbers: &BTreeMap<Key, Version>,
        before: Option<&Timeline>,
    ) -> Fact {
        let last = before.and_then(|timeline| timeline.last.as_ref());
        let last = last.filter(|last| {
            last.draft.fact.value == draft.fact.value || (last.has_moved && last.is_named && is_named)
        });
        let kept = |link: &Source, key: &Key| {
            let index = last?.draft.sources.iter().position(|source| source == link)?;
            // Version 0 stood for no fact, so nothing can have moved under it.
            let kept = last?.record.fact.rests_on.get(index).filter(|kept| kept.version != Version(0))?;
            (kept.key == *key || self.leads_to(&kept.key).as_ref() == Some(key)).then(|| kept.clone())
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
                        Found::Many(_) => names::key(names::stem(link)),
                        Found::None => self.moved_to(link, from).or_else(|| names::key(names::stem(link))),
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
                    Some(Dependency::new(key, current.unwrap_or(Version(0))))
                }
            })
            .collect();
        fact
    }

    /// Where the fact stands that a read of this key gives. `None` if nothing ever moved away from it.
    fn leads_to(&self, key: &Key) -> Option<Key> {
        let now = self.now();
        now.left(key, u64::MAX).ok()??;
        Some(Trace::of(&now, key).ok()?.key().clone())
    }

    /// Where the note is now that a link meant before it moved. It never picks one of several.
    pub fn moved_to(&self, link: &str, from: &str) -> Option<Key> {
        let mut left = self.moves.left_keys().peekable();
        left.peek()?;
        let link = names::stem(link);
        let is_relative = link.starts_with("./") || link.starts_with("../");
        let link = if is_relative { links::joined(from, link)? } else { link.to_owned() };
        let meant = names::key(link.trim_start_matches('/'))?;
        let now = if let Some(to) = self.leads_to(&meant) {
            Some(to)
        } else if is_relative {
            None
        } else {
            let below = format!("/{meant}");
            let mut found: Vec<Key> = left
                .filter(|key| key.as_str().ends_with(&below))
                .filter_map(|key| self.leads_to(key))
                .collect();
            found.sort();
            found.dedup();
            <[Key; 1]>::try_from(found).ok().map(|[one]| one)
        };
        now.filter(|key| self.facts.get(key).is_some_and(|timeline| *timeline.now() != Standing::Absent))
    }

    /// What the store will read from a note once it is committed.
    pub fn meaning(
        &self,
        note: &Note,
        path: &str,
        key: &Key,
        numbers: &BTreeMap<Key, Version>,
    ) -> Option<Fact> {
        let (draft, is_named) = drafted(note, path).filter(|_| note.mistakes.is_empty())?;
        let before = self.before(key);
        match before.and_then(|timeline| timeline.last.as_ref()) {
            // The same words add no version, so their links keep the versions they had.
            Some(last) if last.draft == draft => Some(last.record.fact.clone()),
            _ => Some(self.resolve(&draft, is_named, path, numbers, before)),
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

/// The fact in a note, with its title or its name as the value if it gives none, and whether that is its name.
fn drafted(note: &Note, path: &str) -> Option<(Draft, bool)> {
    let mut draft = note.draft.clone()?;
    let is_named = !draft.has_value && note.title.is_none();
    if !draft.has_value {
        let title = note.title.clone().unwrap_or_else(|| names::title(path).to_owned());
        draft.fact.value = Value::String(title);
        draft.has_value = true;
    }
    Some((draft, is_named))
}
