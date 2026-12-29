//! What lists and tables need of every page, in memory. It comes from the index, so after a start no page is read for it.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Deref;
use std::sync::Arc;

use factkeep_contract::{CommitId, FactId, Key, Unreadable, Version};
use factkeep_review::{FieldValue, Leads, Link, Names, links};
use rusqlite::types::Type;
use rusqlite::{OptionalExtension as _, Row};

use super::derive::Small;
use super::file::Index;
use crate::holds::Yes;

/// What a list knows of a page. A copy costs nothing.
#[derive(Clone)]
pub(crate) struct Line(Arc<Says>);

pub(crate) struct Says {
    pub(crate) id: FactId,
    pub(crate) version: Version,
    /// The commit of this version.
    pub(crate) commit: CommitId,
    small: Small,
    /// Who approved it, if that counts. It can be an earlier version.
    pub(crate) yes: Option<Yes>,
    /// Whether a person refused this version. If there is a yes, it is for an earlier one.
    pub(crate) is_refused: bool,
    /// Whether something that it rests on has another version now.
    pub(crate) has_moved: bool,
    names: Names,
    /// The names that it had at each address that it left, the first one first.
    left: Vec<Names>,
}

impl Says {
    /// Under which words it is looked for: by its names of now, and by those that it had where it stood before.
    fn called(&self) -> BTreeSet<String> {
        std::iter::once(&self.names).chain(&self.left).flat_map(Names::index).collect()
    }

    /// Under which words it looks for others with the links in its properties. Few pages have such links.
    fn names_others(&self) -> BTreeSet<String> {
        let words = self.fields.iter().flat_map(|field| match &field.held {
            FieldValue::One(word) => std::slice::from_ref(word),
            FieldValue::Many(words) => words,
            FieldValue::Nothing | FieldValue::AsIs(_) => &[],
        });
        let mut words = words.filter(|word| word.contains("[[")).peekable();
        if words.peek().is_none() {
            return BTreeSet::new();
        }
        let froms = self.froms();
        words
            .flat_map(|word| links(word).into_values())
            .flat_map(|link| froms.iter().flat_map(move |from| link.wanted(from)).collect::<Vec<_>>())
            .collect()
    }

    /// From where the links on it are read: from where these words were written. Someone can have written them after a
    /// move and left a link as it was, so then from where it stood before.
    pub(crate) fn froms(&self) -> Vec<Names> {
        let written_at = self.small.left.iter().position(|(_, last)| *last == self.version);
        let written = written_at.map(|at| &self.left[at]);
        written.into_iter().chain([&self.names]).chain(self.left.iter().rev()).cloned().collect()
    }
}

impl Deref for Line {
    type Target = Says;

    fn deref(&self) -> &Says {
        &self.0
    }
}

impl Deref for Says {
    type Target = Small;

    fn deref(&self) -> &Small {
        &self.small
    }
}

/// What the index learned since someone last asked.
#[derive(Default)]
pub(crate) struct Changes {
    /// The addresses at which something stood that changed.
    pub(super) left: BTreeSet<Key>,
    /// The numbers of the lines that changed, or that something changed under.
    pub(super) things: BTreeSet<i64>,
}

impl Changes {
    pub(super) fn add(&mut self, mut later: Self) {
        self.left.append(&mut later.left);
        self.things.append(&mut later.things);
    }
}

/// All pages of one space as of one commit. A copy copies only the addresses.
#[derive(Clone, Default)]
pub(crate) struct Known {
    /// Everything up to this commit is in it.
    pub(crate) upto: CommitId,
    /// What the lists show.
    pub(crate) pages: BTreeMap<Key, Line>,
    /// What is in the trash, and in no other list.
    pub(crate) trash: BTreeMap<Key, Line>,
    /// Which pages can be called so, by key. Most changes leave it as it is. Nearly every name has one page, and a set takes
    /// ten times the room for that.
    called: Arc<BTreeMap<String, Vec<Key>>>,
    /// Which pages look for these words with a link in a property.
    named: Arc<BTreeMap<String, Vec<Key>>>,
    unreadable: BTreeMap<Key, String>,
}

impl Known {
    /// Everything that the index says.
    pub(super) fn all(index: &Index) -> rusqlite::Result<Self> {
        let query = format!("{LINE} WHERE small IS NOT NULL");
        let mut query = index.connection.prepare(&query)?;
        let lines = query.query_map([], line)?.collect::<rusqlite::Result<Vec<_>>>()?;
        let mut known = Self::default();
        lines.into_iter().for_each(|(key, line)| known.put(key, line));
        known.stand(index.stands()?.upto, index.unreadable()?);
        Ok(known)
    }

    /// Takes in what changed.
    pub(super) fn take(&mut self, changed: Changed) {
        for key in &changed.left {
            self.trash.remove(key);
            let Some(before) = self.pages.remove(key) else { continue };
            let next = changed.lines.get(key).filter(|line| !line.trashed);
            if next.is_none_or(|line| line.called() != before.called()) {
                take_out(&mut self.called, key, before.called());
            }
            if next.is_none_or(|line| line.names_others() != before.names_others()) {
                take_out(&mut self.named, key, before.names_others());
            }
        }
        changed.lines.into_iter().for_each(|(key, line)| self.put(key, line));
        self.stand(changed.upto, changed.unreadable);
    }

    fn stand(&mut self, upto: CommitId, unreadable: BTreeMap<Key, String>) {
        (self.upto, self.unreadable) = (upto, unreadable);
    }

    fn put(&mut self, key: Key, line: Line) {
        if line.trashed {
            self.trash.insert(key, line);
            return;
        }
        put_in(&mut self.called, &key, line.called());
        put_in(&mut self.named, &key, line.names_others());
        self.pages.insert(key, line);
    }

    /// The pages that can lead to this one with a property. Where each link leads is still to be seen.
    pub(crate) fn naming(&self, page: &Key) -> BTreeMap<&Key, &Line> {
        let names = self.pages.get(page).map(|line| line.called()).unwrap_or_default();
        let keys = names.iter().filter_map(|name| self.named.get(name)).flatten();
        keys.filter_map(|key| self.pages.get_key_value(key)).collect()
    }

    /// The same without what this reader may not see. For them it is as if that were not there, so a link to it leads
    /// nowhere, and nothing counts it.
    pub(crate) fn seen(self: Arc<Self>, may_see: impl Fn(&Key) -> bool) -> Arc<Self> {
        if self.pages.keys().chain(self.trash.keys()).chain(self.unreadable.keys()).all(&may_see) {
            return self;
        }
        let mut known = Self::default();
        let lines = self.pages.iter().chain(&self.trash).filter(|(key, _)| may_see(key));
        lines.for_each(|(key, line)| known.put(key.clone(), line.clone()));
        let unreadable = self.unreadable.iter().filter(|(key, _)| may_see(key));
        known.stand(self.upto, unreadable.map(|(key, problem)| (key.clone(), problem.clone())).collect());
        Arc::new(known)
    }

    /// Where a link leads that stands on the page with these names, the first of them that lead anywhere.
    pub(crate) fn leads(&self, link: &Link, froms: &[Names]) -> Leads<'_> {
        let mut all = froms.iter().map(|from| self.leads_from(link, from));
        all.find(|to| *to != Leads::Nowhere).unwrap_or(Leads::Nowhere)
    }

    fn leads_from(&self, link: &Link, from: &Names) -> Leads<'_> {
        let wanted = link.wanted(from);
        let keys: BTreeSet<&Key> = wanted.iter().filter_map(|name| self.called.get(name)).flatten().collect();
        let pages = keys.into_iter().filter_map(|key| self.pages.get_key_value(key));
        let mut found: Vec<(&Key, &Names)> = Vec::new();
        for (key, line) in pages {
            found.extend(std::iter::once(&line.names).chain(&line.left).map(|names| (key, names)));
        }
        link.leads(from, &found)
    }

    /// What cannot be read and may belong here. What it was, nobody can say.
    pub(crate) fn bad(&self, is_here: impl Fn(&Key) -> bool) -> Vec<Unreadable> {
        let here = self.unreadable.iter().filter(|(key, _)| is_here(key));
        here.map(|(key, problem)| Unreadable::new(key.clone(), problem.clone())).collect()
    }
}

fn put_in(all: &mut Arc<BTreeMap<String, Vec<Key>>>, key: &Key, names: BTreeSet<String>) {
    if names.iter().all(|name| all.get(name).is_some_and(|keys| keys.binary_search(key).is_ok())) {
        return;
    }
    let all = Arc::make_mut(all);
    for name in names {
        let keys = all.entry(name).or_default();
        if let Err(at) = keys.binary_search(key) {
            keys.reserve_exact(1);
            keys.insert(at, key.clone());
        }
    }
}

fn take_out(all: &mut Arc<BTreeMap<String, Vec<Key>>>, key: &Key, names: BTreeSet<String>) {
    if names.is_empty() {
        return;
    }
    let all = Arc::make_mut(all);
    for name in names {
        if let Some(keys) = all.get_mut(&name) {
            keys.retain(|other| other != key);
            if keys.is_empty() {
                all.remove(&name);
            }
        }
    }
}

/// The lines of what changed, as they are now.
pub(super) struct Changed {
    left: BTreeSet<Key>,
    lines: BTreeMap<Key, Line>,
    upto: CommitId,
    unreadable: BTreeMap<Key, String>,
}

impl Changed {
    pub(super) fn of(index: &Index, Changes { mut left, things }: Changes) -> rusqlite::Result<Self> {
        let query = format!("{LINE} WHERE id = ?1 AND small IS NOT NULL");
        let mut query = index.connection.prepare_cached(&query)?;
        let mut lines = BTreeMap::new();
        for thing in things {
            lines.extend(query.query_row([thing], line).optional()?);
        }
        // One that stays where it is gives way to its new line.
        left.extend(lines.keys().cloned());
        Ok(Self { left, lines, upto: index.stands()?.upto, unreadable: index.unreadable()? })
    }
}

const LINE: &str = "SELECT page, key, version, commit_id, small, yes, refused,
    EXISTS (SELECT 1 FROM rests WHERE thing = things.id AND moved) FROM things";

fn line(row: &Row<'_>) -> rusqlite::Result<(Key, Line)> {
    let key: Key = parsed(row, 1, Key::parse)?;
    let small: Small = parsed(row, 4, |small| serde_json::from_str(small))?;
    let yes = row.get_ref(5)?.as_str_or_null()?;
    let yes = yes.map(serde_json::from_str).transpose().map_err(|error| bad(5, error))?;
    let (names, left) = (small.names(&key), small.left_names());
    let says = Says {
        id: parsed(row, 0, FactId::parse)?,
        version: Version(row.get::<_, i64>(2)?.cast_unsigned()),
        commit: CommitId(row.get::<_, i64>(3)?.cast_unsigned()),
        small,
        yes,
        is_refused: row.get(6)?,
        has_moved: row.get(7)?,
        names,
        left,
    };
    Ok((key, Line(Arc::new(says))))
}

/// Reads a word of ours. If it says nothing that we wrote, the file is damaged.
pub(super) fn parsed<T, E: std::error::Error + Send + Sync + 'static>(
    row: &Row<'_>,
    at: usize,
    read: impl FnOnce(&str) -> Result<T, E>,
) -> rusqlite::Result<T> {
    read(row.get_ref(at)?.as_str()?).map_err(|error| bad(at, error))
}

fn bad(at: usize, error: impl std::error::Error + Send + Sync + 'static) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(at, Type::Text, Box::new(error))
}

impl Index {
    pub(super) fn unreadable(&self) -> rusqlite::Result<BTreeMap<Key, String>> {
        let mut query = self.connection.prepare_cached("SELECT key, problem FROM unreadable")?;
        query.query_map([], |row| Ok((parsed(row, 0, Key::parse)?, row.get(1)?)))?.collect()
    }
}

#[cfg(test)]
mod tests;
