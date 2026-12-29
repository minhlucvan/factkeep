//! A page that moved in the space takes its file along, inside its part of the folder.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{Dependency, Key, Meant, Record, Store};
use factkeep_core::{held_name, is_page_of, looks_like_a_key, moved_path, part_of, stands_with, twins};

use crate::Error;
use crate::disk::{Walk, Wrote};
use crate::index::{Known, Last};
use crate::page::{Content, Files};
use crate::round::{Side, may_write};

/// The files that are there, each with its hash.
pub(crate) type There = BTreeMap<String, String>;

impl<S: Store, F: Files> Side<'_, S, F> {
    /// Finds the file of a page that left its address, and writes down where the page stands now. If the page has no file,
    /// it is as good as new, and this gives who took the file away.
    pub fn went(
        &mut self,
        record: &Record,
        by_key: &mut BTreeMap<Key, String>,
        there: &There,
    ) -> Option<Last> {
        let files = &mut self.kept.index.files;
        let is_of = |key: &Key| {
            let path = by_key.get(key)?;
            let link = Dependency::new(key.clone(), files.get(path)?.version?);
            (record.meant_by(&link) == Meant::This).then(|| (key.clone(), path.clone()))
        };
        let left = record.addresses.iter().rev().map(|left| &left.key).filter(|key| **key != record.key);
        let (old, path) = left.into_iter().find_map(is_of)?;
        let part = self.rule.parts.iter().find(|part| record.key.is_within(&part.to));
        let known = files.get_mut(&path)?;
        if !known.has_file() {
            by_key.remove(&old);
            return files.remove(&path)?.both;
        }
        // A round that was stopped can have moved the file and not written it down.
        let sha256 = Content::of(&record.fact).map(|content| content.sha256());
        let last = known.last().cloned();
        let is_its =
            |(_, now): &(&String, &String)| Some(*now) == sha256.as_ref() || Some(*now) == last.as_ref();
        if part.is_none() || (part != part_of(&self.rule, &path) && there.contains_key(&path)) {
            known.out = Some(record.key.clone());
            return None;
        }
        known.key.clone_from(&record.key);
        known.out = None;
        // A yes from before does not count everywhere.
        known.follows = None;
        by_key.remove(&old);
        let new = part.filter(|_| !there.contains_key(&path)).and_then(|part| {
            let is_free = |path: &&String| !files.contains_key(*path);
            let mut its = there.iter().filter(is_its).map(|(path, _)| path).filter(is_free);
            its.find(|path| is_page_of(part, &record.key, path)).cloned()
        });
        let path = match new.and_then(|new| Some((files.remove(&path)?, new))) {
            Some((known, new)) => {
                files.insert(new.clone(), known);
                new
            }
            None => path,
        };
        by_key.insert(record.key.clone(), path);
        None
    }

    /// Whether the file that is known for this page belongs to another one, which left the address. That one has not been
    /// heard of yet.
    pub fn is_of_another(&self, record: &Record, by_key: &BTreeMap<Key, String>) -> bool {
        let known = by_key.get(&record.key).and_then(|path| self.kept.index.files.get(path));
        known.and_then(|known| known.version).is_some_and(|version| {
            let link = Dependency::new(record.key.clone(), version);
            matches!(record.meant_by(&link), Meant::Other(_))
        })
    }

    /// Whether the page of this file stands in another folder now, so that the file goes there too.
    pub fn is_leaving(&self, path: &str) -> bool {
        self.kept.index.files.get(path).is_some_and(|known| {
            known.has_file()
                && known.out.is_none()
                && part_of(&self.rule, path).is_some_and(|part| !stands_with(part, &known.key, path))
        })
    }

    /// Where the file at this path goes. `None` if no file can have a place that is that of its page.
    fn place_for(&self, path: &str, there: &There) -> Option<String> {
        let known = self.kept.index.files.get(path)?;
        let part = part_of(&self.rule, path)?;
        let others = there.keys().chain(self.kept.index.files.keys()).filter(|other| *other != path);
        moved_path(part, &known.key, path, others.map(|other| &**other)).filter(|to| {
            held_name(to).is_none() && !looks_like_a_key(to) && part_of(&self.rule, to) == Some(part)
        })
    }

    /// Writes down which files moved in a round that was stopped before it could do so.
    pub fn moved_before(&mut self, walk: &Walk, there: &There) {
        let gone =
            self.kept.index.files.keys().filter(|path| !walk.files.contains(*path) && !walk.holds(path));
        let gone: Vec<String> = gone.filter(|path| self.is_leaving(path)).cloned().collect();
        for path in gone {
            let Some(to) = self.place_for(&path, there) else { continue };
            let files = &mut self.kept.index.files;
            let last = files.get(&path).and_then(Known::last);
            if there.get(&to) == last
                && !files.contains_key(&to)
                && let Some(known) = files.remove(&path)
            {
                files.insert(to, known);
            }
        }
    }

    /// The files that go where their pages stand now, each with its new path. The others are named.
    pub fn moving(
        &mut self,
        walk: &Walk,
        there: &There,
        orders: &BTreeSet<String>,
    ) -> BTreeMap<String, String> {
        let is_there = |path: &&String| there.contains_key(*path) && !self.round.held.contains_key(*path);
        let leaving = self.kept.index.files.keys().filter(is_there).filter(|path| self.is_leaving(path));
        let leaving: Vec<String> = leaving.cloned().collect();
        let mut going: BTreeMap<String, String> = BTreeMap::new();
        for path in leaving {
            let known = &self.kept.index.files[&path];
            // It goes to the trash.
            if known.counts().is_some_and(|counts| counts.text.is_none()) {
                continue;
            }
            let key = known.key.clone();
            let to = self.place_for(&path, there);
            let is_taken = |to: &str| {
                let others = walk.files.iter().chain(self.kept.index.files.keys()).chain(going.values());
                let others = others.filter(|other| **other != path).map(|other| &**other);
                walk.holds(to)
                    || others.clone().any(|other| other == to)
                    || twins(others.chain([to])).contains_key(to)
            };
            let why = match &to {
                _ if !may_write(&path, orders) || to.as_ref().is_some_and(|to| !may_write(to, orders)) => {
                    "agents can take this file as an order, so it stays: move it yourself, or move the page back".into()
                }
                None => "no file can have that place. Move the page to another one".into(),
                Some(to) if is_taken(to) => {
                    format!("another file has the path {to:?}. Neither was touched: move that one, or the page")
                }
                Some(to) => {
                    going.insert(path, to.clone());
                    continue;
                }
            };
            self.wait(&path, &format!("its page stands at `{key}` now, and {why}"));
        }
        going
    }

    /// Moves these files. What a person typed in one meanwhile goes along.
    pub fn move_files(&mut self, going: Vec<(String, String)>) -> Result<(), Error> {
        for (from, to) in going {
            match self.disk.move_file(&from, &to)? {
                Wrote::Done => {
                    if let Some(known) = self.kept.index.files.remove(&from) {
                        self.kept.index.files.insert(to.clone(), known);
                    }
                    self.round.files_moved.push((from, to));
                }
                Wrote::Moved => self.round.again.push(from),
                Wrote::Refused(why) => {
                    self.wait(
                        &from,
                        &format!("its page stands somewhere else now, and the file stays: {why}"),
                    );
                }
            }
        }
        Ok(())
    }

    /// Whether a page that moved says that it is this file because it was that before.
    pub fn was_its(&self, record: &Record, path: &str) -> bool {
        let is_its = |key: &Key| self.rule.parts.iter().any(|part| is_page_of(part, key, path));
        record.addresses.iter().any(|left| is_its(&left.key))
    }

    /// The file of a page that moved, if nothing is known of it. It is one that has its place, or else the one that it was
    /// before, or else the one that this would become.
    pub fn path_after(&self, record: &Record, says: &str, there: &There) -> Option<String> {
        let part = self.rule.parts.iter().find(|part| record.key.is_within(&part.to))?;
        let is_free = |path: &&String| !self.kept.index.files.contains_key(*path);
        let mut its = there.keys().filter(is_free).filter(|path| is_page_of(part, &record.key, path));
        if let Some(path) = its.next() {
            return Some(path.clone());
        }
        let to = moved_path(part, &record.key, says, there.keys().map(|other| &**other))?;
        let is_before =
            there.contains_key(says) && !there.contains_key(&to) && part_of(&self.rule, says) == Some(part);
        Some(if is_before { says.to_owned() } else { to })
    }
}
