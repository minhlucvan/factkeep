//! One round: look at both sides, then send what changed in the folder and write what changed in the space.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;

use factkeep_app::unlocked;
use factkeep_contract::{
    At, Author, CommitId, Expected, Fact, Key, Record, Status, Store, StoreError, Timestamp, Write,
};
use factkeep_core::{
    FolderRule, Step, folder_problem, gives_orders, goes_back, held_content, held_name, imports,
    looks_like_a_key, loose, page_key, page_path, step,
};

use crate::Error;
use crate::disk::{Disk, Walk, Wrote, hash};
use crate::error::failed;
use crate::ignored::Ignored;
use crate::index::{Kept, Known, Seen};
use crate::page::{Content, Files, from_file, is_a_text, path_of};

/// How many facts are read or written in one call.
const PAGES: usize = 100;
/// How many bytes of text one commit has at most, if it has more than one page.
const BYTES: usize = 1024 * 1024;
const MOST: u64 = 20 * 1024 * 1024;
/// How many files with orders take in one another, one after the other.
const HOPS: usize = 5;

/// Which folder is kept in step with which space.
#[derive(Clone, Copy, Debug)]
pub struct Place<'a> {
    /// The name of the folder in the space.
    pub name: &'a str,
    /// The folder of the person.
    pub root: &'a Path,
    /// A folder of ours beside the settings of the person, for this folder alone.
    pub state: &'a Path,
    /// The space, as a text that no other space has, such as its address.
    pub space: &'a str,
}

/// What a round did, and what it left alone. Every path is that of a file in the folder.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Round {
    /// Files that are a new version of their page now.
    pub sent: Vec<String>,
    /// Files that have the text of their page now.
    pub written: Vec<String>,
    /// Files and folders that stay where they are, and why. The reason never repeats what stands in them.
    pub held: BTreeMap<String, String>,
    /// Pages that changed, and whose file is never written. A person can copy the text.
    pub suggested: Vec<(String, Key)>,
    /// What a person must look at.
    pub waits: Vec<Waits>,
    /// Files that moved while the round ran. The next one looks again.
    pub again: Vec<String>,
    /// How many files are the same as their page.
    pub in_step: usize,
}

/// A file and a page that a round left as they are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waits {
    /// The file.
    pub path: String,
    /// Its page.
    pub key: Option<Key>,
    /// Why, and what to do.
    pub why: String,
}

struct Side<'a, S, F> {
    store: &'a S,
    files: &'a F,
    place: &'a Place<'a>,
    rule: &'a FolderRule,
    by: Author,
    now: Timestamp,
    disk: Disk,
    kept: Kept,
    round: Round,
}

/// Does one round. `rule` must be the one that a person approved: whoever calls this reads it from the space.
///
/// It can stop at any moment. What it did until then is whole, and the next round goes on.
pub async fn round<S: Store, F: Files>(
    store: &S,
    files: &F,
    place: &Place<'_>,
    rule: &FolderRule,
    by: &Author,
    now: Timestamp,
) -> Result<Round, Error> {
    if let Some(problem) = folder_problem(rule) {
        return Err(Error::Wrong(problem));
    }
    let disk = Disk::open(place.root)?;
    let kept = Kept::open(place.state, &disk.root().display().to_string(), place.space)?;
    // Nobody knows who typed in the folder, so no version says that it was a person.
    let by = Author { person: None, agent: by.agent.clone().or(Some("folder-sync".into())), ..by.clone() };
    let mut side = Side { store, files, place, rule, by, now, disk, kept, round: Round::default() };
    side.go().await?;
    Ok(side.round)
}

impl<S: Store, F: Files> Side<'_, S, F> {
    async fn go(&mut self) -> Result<(), Error> {
        let state =
            self.place.state.canonicalize().map_err(failed(self.place.state.display().to_string()))?;
        if state.starts_with(self.disk.root()) {
            return Err(Error::Wrong(
                "the index would lie in the folder itself: keep it somewhere else".into(),
            ));
        }
        let walk = self.disk.walk(self.rule, &Ignored::new(self.disk.root(), &state))?;
        let there = self.look(&walk)?;
        let unreadable = self.news().await?;
        self.round.held.extend(walk.held.clone());

        let known = self.kept.index.files.keys().cloned();
        let paths: BTreeSet<String> = known.chain(there.keys().cloned()).collect();
        let (mut send, mut write) = (Vec::new(), Vec::new());
        for path in paths {
            // What is held back is not gone, and what is in it stays as it is.
            if walk.holds(&path) || self.round.held.contains_key(&path) || unreadable.contains(&path) {
                continue;
            }
            let known = self.kept.index.files.get(&path);
            let page = known.and_then(|known| known.page.as_ref());
            let both = known.and_then(|known| known.both.as_ref());
            let sha256 = |seen: &'_ Seen| seen.sha256.clone();
            match step(there.get(&path).cloned(), page.map(sha256), both.map(sha256)) {
                Step::Nothing => self.agree(&path),
                Step::Send => send.push(path),
                Step::Write => write.push(path),
                Step::Join => self.wait(&path, "the file and its page both changed. Neither was touched"),
                Step::Ask if both.is_none() => {
                    self.wait(&path, "the file and a page with its name differ, and neither was touched");
                }
                Step::Ask => self.wait(&path, "one side is gone and the other changed. Neither was touched"),
                Step::TrashPage => {
                    self.wait(&path, "the file is gone. Its page stays until a person decides")
                }
                Step::TrashFile => {
                    self.wait(&path, "the page is gone. Its file stays until a person decides")
                }
            }
        }
        self.send(send).await?;
        self.kept.save()?;
        let orders = self.orders(&walk);
        self.write(write, &orders).await?;
        self.round.in_step = self.kept.index.files.values().filter(|known| known.page == known.both).count();
        self.kept.save()
    }

    /// The hash of each file that can be a page. The others are held back.
    fn look(&mut self, walk: &Walk) -> Result<BTreeMap<String, String>, Error> {
        let mut there = BTreeMap::new();
        for path in &walk.files {
            match self.disk.read(path) {
                Ok(Some(bytes)) => {
                    let sha256 = hash(&bytes);
                    // The rules can get stricter with a newer program, so this looks at old files too.
                    if let Some(why) = held_content(path, &bytes) {
                        self.round.held.insert(path.clone(), why.to_string());
                    } else {
                        there.insert(path.clone(), sha256);
                    }
                }
                // It went away or was changed at this moment.
                Ok(None) => {
                    self.round.held.insert(path.clone(), "it changed at this moment".into());
                }
                Err(error) => {
                    self.round.held.insert(path.clone(), format!("it cannot be read: {error}"));
                }
            }
        }
        Ok(there)
    }

    /// Reads what changed in the space since the last round. Gives the paths of pages that nobody can read.
    async fn news(&mut self) -> Result<BTreeSet<String>, Error> {
        let parts: Vec<(String, Key)> =
            self.rule.parts.iter().map(|part| (part.path.clone(), part.to.clone())).collect();
        let index = &mut self.kept.index;
        if index.parts != parts {
            // A page of a new part can be older than the last look.
            index.parts = parts;
            index.upto = CommitId(0);
        }
        let rule = self.rule;
        index
            .files
            .retain(|path, known| rule.part_of(path).is_some_and(|part| known.key.is_within(&part.to)));
        let mut by_key: BTreeMap<Key, String> =
            index.files.iter().map(|(path, known)| (known.key.clone(), path.clone())).collect();
        let mut upto = index.upto;
        let mut unreadable = BTreeSet::new();
        loop {
            let part = self.store.changed(upto, PAGES).await?;
            for bad in part.unreadable {
                if let Some(path) = by_key.get(&bad.key).filter(|path| unreadable.insert((*path).clone())) {
                    self.wait(path, &format!("its page cannot be read: {}", bad.problem));
                }
            }
            for record in part.records {
                if self.rule.parts.iter().any(|part| record.key.is_within(&part.to)) {
                    self.hear(&record, &mut by_key);
                }
            }
            upto = part.upto;
            if part.upto >= part.last {
                break;
            }
        }
        self.kept.index.upto = upto;
        Ok(unreadable)
    }

    /// Takes in the newest version of one page.
    fn hear(&mut self, record: &Record, by_key: &mut BTreeMap<Key, String>) {
        // `wrong` and `superseded` are how a page is gone. Its versions stay.
        let gone = matches!(record.fact.status, Status::Wrong | Status::Superseded);
        let content = Content::of(&record.fact).filter(|_| !gone);
        let page = content.map(|content| Seen { version: record.version, sha256: content.sha256() });
        if let Some(path) = by_key.get(&record.key) {
            if let Some(known) = self.kept.index.files.get_mut(path) {
                known.page = page;
            }
            return;
        }
        let Some(page) = page else { return };
        let Some(path) = self.path_for(record) else { return };
        let key = record.key.clone();
        if self.kept.index.files.contains_key(&path) {
            self.wait_for(&path, Some(key), "another page has this file already, so this one has none");
            return;
        }
        by_key.insert(key.clone(), path.clone());
        self.kept.index.files.insert(path, Known { key, page: Some(page), both: None });
    }

    /// Where the file of a page would be. Without a place that the rule allows, it gets none.
    fn path_for(&mut self, record: &Record) -> Option<String> {
        let part = self.rule.parts.iter().find(|part| record.key.is_within(&part.to))?;
        let path = path_of(self.place.name, &record.fact)
            .or_else(|| page_path(part, &record.key, is_a_text(&record.fact)))?;
        let why = if let Some(why) = held_name(&path) {
            Some(why.to_string())
        } else if looks_like_a_key(&path) {
            Some("its name looks like a key".into())
        } else if self.rule.part_of(&path) != Some(part) {
            Some("its file would lie outside the part of the folder that its place belongs to".into())
        } else {
            None
        };
        let Some(why) = why else { return Some(path) };
        self.wait_for(&path, Some(record.key.clone()), &format!("nothing was written: {why}"));
        None
    }

    /// Both sides have the same.
    fn agree(&mut self, path: &str) {
        if let Some(known) = self.kept.index.files.get_mut(path) {
            known.both.clone_from(&known.page);
        }
    }

    fn wait(&mut self, path: &str, why: &str) {
        let key = self.kept.index.files.get(path).map(|known| known.key.clone());
        self.wait_for(path, key, why);
    }

    fn wait_for(&mut self, path: &str, key: Option<Key>, why: &str) {
        self.round.waits.push(Waits { path: path.to_owned(), key, why: why.to_owned() });
    }

    /// Gives each new file a key that no other fact has.
    async fn keys(&self, paths: &[String]) -> Result<BTreeMap<String, Key>, Error> {
        let index = &self.kept.index;
        let new = paths.iter().filter(|path| !index.files.contains_key(*path));
        let new: Vec<&String> = new.collect();
        let mut taken: BTreeSet<Key> = index.files.values().map(|known| known.key.clone()).collect();
        let mut wanted = Vec::new();
        for path in &new {
            let Some(part) = self.rule.part_of(path) else { continue };
            wanted.push((*path, page_key(part, path, false), page_key(part, path, true)));
        }
        for some in wanted.chunks(PAGES) {
            let keys: Vec<Key> = some.iter().map(|(_, key, _)| key.clone()).collect();
            let found = self.store.get_many(&keys, At::Latest).await?;
            taken.extend(found.into_iter().flatten().map(|record| record.key));
        }
        let mut keys = BTreeMap::new();
        for (path, key, other) in wanted {
            let key = if taken.contains(&key) { other } else { key };
            taken.insert(key.clone());
            keys.insert(path.clone(), key);
        }
        Ok(keys)
    }

    async fn send(&mut self, paths: Vec<String>) -> Result<(), Error> {
        let keys = self.keys(&paths).await?;
        let mut left: VecDeque<String> = paths.into();
        while !left.is_empty() {
            let mut batch: Vec<(String, Key, Vec<u8>)> = Vec::new();
            let mut size = 0;
            while let Some(path) = left.front() {
                let bytes = self.disk.read(path).map_err(failed(path))?;
                // It may be another text than the one that was looked at.
                let Some(bytes) = bytes.filter(|bytes| held_content(path, bytes).is_none()) else {
                    self.round.again.extend(left.pop_front());
                    continue;
                };
                if !batch.is_empty() && (batch.len() == PAGES || size + bytes.len() > BYTES) {
                    break;
                }
                size += bytes.len();
                let known = self.kept.index.files.get(path).map(|known| &known.key);
                let key = known.or_else(|| keys.get(path)).cloned();
                if let (Some(path), Some(key)) = (left.pop_front(), key) {
                    batch.push((path, key, bytes));
                }
            }
            if batch.is_empty() || self.commit(&batch).await? {
                continue;
            }
            // One of them moved. The others need not wait for it.
            let many = batch.len() > 1;
            for one in batch {
                if !many || !self.commit(std::slice::from_ref(&one)).await? {
                    self.round.again.push(one.0);
                }
            }
        }
        Ok(())
    }

    /// Writes new versions in one commit. Gives `false` if something moved meanwhile, and then nothing was written.
    async fn commit(&mut self, batch: &[(String, Key, Vec<u8>)]) -> Result<bool, Error> {
        let keys: Vec<Key> = batch.iter().map(|(_, key, _)| key.clone()).collect();
        let now = self.store.get_many(&keys, At::Latest).await?;
        let mut expected = match unlocked(self.store, &keys, &BTreeSet::new(), self.now).await {
            Ok(expected) => expected,
            Err(_) if batch.len() > 1 => return Ok(false),
            Err(why) => {
                self.wait_for(&batch[0].0, Some(keys[0].clone()), &why.to_string());
                return Ok(true);
            }
        };
        let mut writes = Vec::new();
        for ((path, key, bytes), record) in batch.iter().zip(now) {
            let known = self.kept.index.files.get(path).and_then(|known| known.page.as_ref());
            // The page must be at the version that was compared, or a change of somebody would be lost.
            let version = record.as_ref().map(|record| record.version);
            if version != known.map(|page| page.version) {
                return Ok(false);
            }
            let old: Option<&Fact> = record.as_ref().map(|record| &record.fact);
            let fact = from_file(self.place.name, path, bytes, old, self.files)?;
            expected.push(Expected { key: key.clone(), version });
            writes.push(Write { key: key.clone(), fact });
        }
        let done = match self.store.commit(writes, expected, self.by.clone()).await {
            Err(StoreError::Conflict { .. }) => return Ok(false),
            done => done?,
        };
        for ((path, key, bytes), version) in batch.iter().zip(done.versions) {
            let seen = Some(Seen { version, sha256: hash(bytes) });
            let known = Known { key: key.clone(), page: seen.clone(), both: seen };
            self.kept.index.files.insert(path.clone(), known);
            self.round.sent.push(path.clone());
        }
        if done.commit.0 == self.kept.index.upto.0 + 1 {
            // Nobody else wrote in between, so there is nothing to read again.
            self.kept.index.upto = done.commit;
        }
        Ok(true)
    }

    /// The files that files with orders take in. They are orders too.
    fn orders(&self, walk: &Walk) -> BTreeSet<String> {
        const NAMES: [&str; 4] = ["CLAUDE.md", "CLAUDE.local.md", "AGENTS.md", ".claude/CLAUDE.md"];
        let mut folders = BTreeSet::from([""]);
        for path in walk.files.iter().chain(self.rule.parts.iter().map(|part| &part.path)) {
            folders.extend(path.match_indices('/').map(|(end, _)| &path[..end]));
        }
        folders.extend(self.rule.parts.iter().map(|part| &*part.path).filter(|path| *path != "."));
        let beside = folders.iter().flat_map(|folder| {
            NAMES.map(|name| if folder.is_empty() { name.to_owned() } else { format!("{folder}/{name}") })
        });
        let mut open: Vec<String> = beside.collect();
        open.extend(walk.files.iter().filter(|path| gives_orders(path)).cloned());
        let by_name: BTreeMap<String, &String> = walk.files.iter().map(|path| (loose(path), path)).collect();
        let mut found = BTreeSet::new();
        for _ in 0..HOPS {
            let mut next = Vec::new();
            for path in open {
                let Ok(Some(bytes)) = self.disk.read(&path) else { continue };
                for named in imports(&path, &String::from_utf8_lossy(&bytes)) {
                    if found.insert(named.clone()) {
                        next.extend(by_name.get(&named).map(|path| (*path).clone()));
                    }
                }
            }
            open = next;
        }
        found
    }

    async fn write(&mut self, paths: Vec<String>, orders: &BTreeSet<String>) -> Result<(), Error> {
        let mut good = Vec::new();
        for path in paths {
            let Some(known) = self.kept.index.files.get(&path) else { continue };
            if goes_back(&path) && !orders.contains(&loose(&path)) {
                good.push((path, known.clone()));
            } else {
                self.round.suggested.push((path, known.key.clone()));
            }
        }
        for some in good.chunks(PAGES) {
            let keys: Vec<Key> = some.iter().map(|(_, known)| known.key.clone()).collect();
            let records = self.store.get_many(&keys, At::Latest).await?;
            for ((path, known), record) in some.iter().zip(records) {
                self.write_one(path, known, record)?;
            }
            self.kept.save()?;
        }
        Ok(())
    }

    fn write_one(&mut self, path: &str, known: &Known, record: Option<Record>) -> Result<(), Error> {
        let page = known.page.as_ref();
        let record = record.filter(|record| page.is_some_and(|page| page.version == record.version));
        let Some(content) = record.and_then(|record| Content::of(&record.fact)) else {
            self.round.again.push(path.to_owned());
            return Ok(());
        };
        let bytes = match content.bytes(self.files, MOST) {
            Ok(bytes) => bytes,
            Err(why) => {
                self.wait(path, &format!("nothing was written: {why}"));
                return Ok(());
            }
        };
        if let Some(why) = held_content(path, &bytes) {
            self.wait(path, &format!("nothing was written, because of what is in the page: {why}"));
            return Ok(());
        }
        let before = known.both.as_ref().map(|both| &*both.sha256);
        match self.disk.write(path, before, &bytes)? {
            Wrote::Done => {
                self.agree(path);
                self.round.written.push(path.to_owned());
            }
            Wrote::Moved => self.round.again.push(path.to_owned()),
            Wrote::Refused(why) => self.wait(path, &format!("nothing was written: {why}")),
        }
        Ok(())
    }
}
