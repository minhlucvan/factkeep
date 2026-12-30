//! Which pages have some words, and in which order.

use std::collections::BTreeSet;

use factkeep_contract::Key;
use rusqlite::{Connection, Row, params};

use super::file::Index;
use super::lines::parsed;
use super::words::{Asked, Word, cut};

/// How many different words are looked at that have a part inside them.
const PARTS: usize = 200;

/// How long the line of a page may be that shows where the words stand.
const MOST_LINE: usize = 200;

/// The place of a page among those that were found. The smallest comes first.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub(crate) struct Rank {
    /// 0 if all words are in the title, 1 if they are in the title and the address, else 2.
    where_it_is: u8,
    /// Whether nobody approved it, or something changed since.
    is_open: bool,
    /// The title without capitals and accents.
    title: String,
    pub(crate) key: Key,
}

/// What a search found.
#[derive(Debug)]
pub(crate) struct Found {
    pub(crate) hits: Vec<Rank>,
    /// How many pages there are with these words.
    pub(crate) total: usize,
    /// Whether every word was looked at that has a part of this kind inside it.
    pub(crate) complete: bool,
}

impl Index {
    /// The pages that have all these words, from the one after `after`, and at most so many. Whoever asks holds a moment,
    /// so all of the answer is of one, also while someone saves.
    pub(crate) fn search(&self, asked: &Asked, after: Option<&Rank>, most: usize) -> rusqlite::Result<Found> {
        if asked.words.is_empty() {
            return Ok(Found { hits: Vec::new(), total: 0, complete: true });
        }
        let moment = &self.connection;
        let (all, complete) = self.question(asked)?;
        let mut query = moment.prepare_cached(include_str!("search.sql"))?;
        let from = after.map(|after| (after.where_it_is, after.is_open, &after.title, after.key.as_str()));
        let values = params![
            format!("{{title}} : ({all})"),
            format!("{{title address}} : ({all})"),
            all,
            from.map(|from| from.0),
            from.map(|from| from.1),
            from.map(|from| from.2),
            from.map(|from| from.3),
            i64::try_from(most).unwrap_or(i64::MAX),
        ];
        let (mut hits, mut total) = (Vec::new(), None);
        let mut rows = query.query(values)?;
        while let Some(row) = rows.next()? {
            total = Some(row.get::<_, i64>(4)?);
            hits.push(rank(row)?);
        }
        // Each hit says how many there are. Only a part with none has to ask.
        let count = "SELECT count(*) FROM words WHERE words MATCH ?1";
        let total = total.map_or_else(|| moment.query_row(count, [&all], |row| row.get(0)), Ok)?;
        Ok(Found { hits, total: usize::try_from(total).unwrap_or_default(), complete })
    }

    /// The same without an order, and all of them. The second value says whether every word was looked at.
    pub(crate) fn having(&self, asked: &Asked) -> rusqlite::Result<(BTreeSet<Key>, bool)> {
        if asked.words.is_empty() {
            return Ok((BTreeSet::new(), true));
        }
        let (all, complete) = self.question(asked)?;
        let query = "SELECT key FROM words JOIN things ON id = words.rowid WHERE words MATCH ?1";
        let mut query = self.connection.prepare_cached(query)?;
        let keys = query.query_map([all], |row| parsed(row, 0, Key::parse))?;
        Ok((keys.collect::<rusqlite::Result<_>>()?, complete))
    }

    /// The question to the word search of SQLite, and whether it has every word with a part of what is asked.
    fn question(&self, asked: &Asked) -> rusqlite::Result<(String, bool)> {
        let (questions, complete) = self.questions(asked)?;
        Ok((questions.join(" AND "), complete))
    }

    /// The same for each word alone.
    pub(crate) fn questions(&self, asked: &Asked) -> rusqlite::Result<(Vec<String>, bool)> {
        let (mut questions, mut complete) = (Vec::with_capacity(asked.words.len()), true);
        for word in &asked.words {
            let (parts, is_all) = parts(&self.connection, word)?;
            complete &= is_all;
            let parts = parts.iter().map(|part| format!(" OR \"{part}\""));
            questions.push(format!("({}{})", word.question(), parts.collect::<String>()));
        }
        Ok((questions, complete))
    }
}

/// The words of the pages that have this one inside them, and whether that is all of them. Those that begin with it are
/// found without this.
fn parts(moment: &Connection, word: &Word) -> rusqlite::Result<(Vec<String>, bool)> {
    let Some(part) = word.part() else { return Ok((Vec::new(), true)) };
    let query = "SELECT word FROM terms WHERE id IN (SELECT rowid FROM inside WHERE inside MATCH ?1)
        ORDER BY length(word), word";
    let mut query = moment.prepare_cached(query)?;
    let mut all = query.query([format!("\"{part}\"")])?;
    let mut found = Vec::new();
    while let Some(row) = all.next()? {
        let one: String = row.get(0)?;
        if one.starts_with(part) {
            continue;
        }
        // The list also has words that every page has lost since. How many there are depends on what was there before, so
        // they must not count.
        let is_there = "SELECT EXISTS (SELECT 1 FROM words WHERE words MATCH ?1)";
        if moment.prepare_cached(is_there)?.query_row([format!("\"{one}\"")], |row| row.get(0))? {
            if found.len() == PARTS {
                return Ok((found, false));
            }
            found.push(one);
        }
    }
    Ok((found, true))
}

fn rank(row: &Row<'_>) -> rusqlite::Result<Rank> {
    let key = parsed(row, 3, Key::parse)?;
    Ok(Rank { where_it_is: row.get(0)?, is_open: row.get(1)?, title: row.get(2)?, key })
}

/// The line of a text that has the most of the words, cut if it is long.
pub(crate) fn line_with(text: &str, asked: &Asked) -> Option<String> {
    let mut best = (0, "");
    for line in text.lines() {
        let says = cut(line);
        let count = asked.words.iter().filter(|word| word.is_in(&says)).count();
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
mod tests;
