//! The pages of one workspace, to list them place by place and to find words in them.
//!
//! It is kept in memory and follows the store, so that a list of thousands does not read each page again.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound;
use std::sync::{Mutex, PoisonError};

use factkeep_contract::{Artifact, At, Body, CommitId, Key, Record, Status, Store, is_views};
use factkeep_review::{Field, field, fields};
use pollster::block_on;
use serde_json::{Value, json};

use crate::caller::Caller;
use crate::refused::Refused;

/// How many facts are read at once.
const PART: usize = 500;
/// How many names one answer has.
const MOST: usize = 200;
/// How many pages one search shows.
const MOST_FOUND: usize = 50;
/// How long the line of a page may be that shows where the words stand.
const MOST_LINE: usize = 200;

#[derive(Default)]
pub(crate) struct Listing(Mutex<Known>);

struct Known {
    upto: CommitId,
    pages: BTreeMap<Key, Line>,
}

impl Default for Known {
    fn default() -> Self {
        Self { upto: CommitId(0), pages: BTreeMap::new() }
    }
}

pub(crate) struct Line {
    pub(crate) title: String,
    pub(crate) fields: Vec<Field>,
    /// Whether the editor can open it.
    opens: bool,
    shown: Value,
    /// Its title and its text in small letters.
    words: [String; 2],
}

/// What we keep for ourselves is no page, such as a draft that waits for a yes, or the views of a collection.
pub(crate) fn is_listed(key: &Key) -> bool {
    key.as_str() != "sys" && !key.as_str().starts_with("sys/") && !is_views(key)
}

impl Line {
    fn new(record: &Record) -> Option<Self> {
        if !is_listed(&record.key) || matches!(record.fact.status, Status::Wrong | Status::Superseded) {
            return None;
        }
        let (title, text) = match Artifact::read(&record.fact)? {
            // It keeps its versions and its address, and stands in no list.
            Ok(Artifact { trashed: true, .. }) => return None,
            Ok(Artifact { title, body: Body::Markdown(text), .. }) => (title, Some(text)),
            Ok(artifact) => (artifact.title, None),
            Err(_) => (record.key.to_string(), None),
        };
        let shown = json!({"version": record.version, "by": record.by, "at": record.recorded_at});
        let words = [title.to_lowercase(), text.as_deref().unwrap_or_default().to_lowercase()];
        let fields = text.as_deref().map(fields).unwrap_or_default();
        Some(Self { title, fields, opens: text.is_some(), shown, words })
    }

    /// Whether each of these words, in small letters, is in its name, its title or its text.
    pub(crate) fn has(&self, key: &Key, wanted: &BTreeSet<&str>) -> bool {
        let ([title, text], name) = (&self.words, key.as_str().to_lowercase());
        wanted.iter().all(|word| title.contains(word) || name.contains(word) || text.contains(word))
    }

    pub(crate) fn told(&self) -> Value {
        let mut told = self.shown.clone();
        told["title"] = self.title.as_str().into();
        told["opens"] = self.opens.into();
        told
    }
}

impl Listing {
    /// Reads what was written since the last look, and answers from it.
    pub(crate) fn look<T>(
        &self,
        caller: &Caller,
        answer: impl FnOnce(&BTreeMap<Key, Line>) -> T,
    ) -> Result<T, Refused> {
        let mut known = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let store = &caller.workspace.store;
        let mut goal = None;
        loop {
            let news = block_on(store.changed(known.upto, PART))?;
            for record in news.records {
                match Line::new(&record) {
                    Some(line) => known.pages.insert(record.key, line),
                    None => known.pages.remove(&record.key),
                };
            }
            // What others write meanwhile is for the next look, or this one may never end.
            let goal = *goal.get_or_insert(news.last);
            let stands = news.upto == known.upto;
            known.upto = news.upto;
            if stands || news.upto >= goal {
                return Ok(answer(&known.pages));
            }
        }
    }
}

/// What stands directly below a place: pages, and places with pages in them.
pub(crate) fn places(caller: &Caller, query: &str) -> Result<Value, Refused> {
    let key = |name: &str| {
        let given = field(query, name).filter(|given| !given.is_empty());
        given.map(|given| Key::parse(&given)).transpose().map_err(|error| Refused::invalid(error.to_string()))
    };
    let (place, after) = (key("in")?, key("after")?);
    caller.workspace.listing.look(caller, |pages| {
        let start = place.as_ref().map_or(0, |place| place.as_str().len() + 1);
        let mut found: BTreeMap<&str, (Option<&Line>, usize)> = BTreeMap::new();
        let from = place.as_ref().map_or(Bound::Unbounded, Bound::Excluded);
        // Names that only begin alike, such as `teas-old`, may stand between a place and what is below it.
        let begins = |key: &Key| place.as_ref().is_none_or(|place| key.as_str().starts_with(place.as_str()));
        let all = pages.range::<Key, _>((from, Bound::Unbounded)).take_while(|(key, _)| begins(key));
        for (key, line) in all {
            let name = key.as_str();
            if start > 0 && name.as_bytes()[start - 1] != b'/' {
                continue;
            }
            let end = name[start..].find('/').map_or(name.len(), |end| start + end);
            let entry = found.entry(&name[..end]).or_default();
            if end == name.len() { entry.0 = Some(line) } else { entry.1 += 1 }
        }
        let total = found.len();
        let later =
            found.into_iter().filter(|(name, _)| after.as_ref().is_none_or(|after| *name > after.as_str()));
        let places = later
            .take(MOST)
            .map(|(name, (line, below))| json!({"key": name, "page": line.map(Line::told), "below": below}));
        json!({"places": places.collect::<Vec<_>>(), "total": total})
    })
}

/// The pages that have all these words. First those with all of them in the title, then in the name, then anywhere.
pub(crate) fn find(caller: &Caller, query: &str) -> Result<Value, Refused> {
    let wanted = field(query, "words").unwrap_or_default().to_lowercase();
    let wanted: BTreeSet<&str> = wanted.split_whitespace().collect();
    if wanted.is_empty() {
        return Ok(json!({"found": [], "total": 0}));
    }
    let (total, best) = caller.workspace.listing.look(caller, |pages| {
        let mut found = Vec::new();
        for (key, line) in pages {
            let name = key.as_str().to_lowercase();
            let [title, _] = &line.words;
            let all = |fits: &dyn Fn(&str) -> bool| wanted.iter().all(|word| fits(word));
            let rank = if all(&|word| title.contains(word)) {
                0
            } else if all(&|word| title.contains(word) || name.contains(word)) {
                1
            } else if line.has(key, &wanted) {
                2
            } else {
                continue;
            };
            found.push((rank, title, key, line));
        }
        found.sort_by_key(|(rank, title, key, _)| (*rank, *title, *key));
        let best = found.iter().take(MOST_FOUND).map(|(_, _, key, line)| ((*key).clone(), line.told()));
        (found.len(), best.collect::<Vec<_>>())
    })?;
    let keys: Vec<Key> = best.iter().map(|(key, _)| key.clone()).collect();
    let records = block_on(caller.workspace.store.get_many(&keys, At::Latest))?;
    let found = best.into_iter().zip(records).map(|((key, mut told), record)| {
        told["key"] = key.as_str().into();
        told["line"] = record.and_then(|record| line_with(&record, &wanted)).into();
        told
    });
    Ok(json!({"found": found.collect::<Vec<_>>(), "total": total}))
}

/// The line of the text that has the most of the words.
fn line_with(record: &Record, wanted: &BTreeSet<&str>) -> Option<String> {
    let Body::Markdown(text) = Artifact::read(&record.fact)?.ok()?.body else { return None };
    let count = |line: &str| {
        let line = line.to_lowercase();
        wanted.iter().filter(|word| line.contains(**word)).count()
    };
    let mut best = (0, "");
    for line in text.lines() {
        let count = count(line);
        if count > best.0 {
            best = (count, line);
        }
    }
    let (count, line) = best;
    // The signs of a heading, a quote or a list say nothing here.
    let line = line.trim_start_matches(|sign: char| "#>-*+ \t".contains(sign)).trim_end();
    let short: String = line.chars().take(MOST_LINE).collect();
    (count > 0).then(|| if short.len() < line.len() { format!("{short}…") } else { short })
}

#[cfg(test)]
mod tests {
    use factkeep_contract::Key;

    use super::is_listed;

    #[test]
    fn a_draft_is_in_no_list() {
        for (key, listed) in [
            ("sys/drafts/may/1", false),
            ("sys", false),
            ("teas/collection.views", false),
            ("system/x", true),
            ("teas/sys/x", true),
            ("teas", true),
        ] {
            assert_eq!(is_listed(&Key::parse(key).unwrap()), listed, "{key}");
        }
    }
}
