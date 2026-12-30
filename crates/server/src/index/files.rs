//! The words of the files that pages hold. Reading a file takes long, so a page is in the index at once and the words of
//! its files come later. Until then a search says that it waits for them.

use std::collections::BTreeSet;
use std::sync::Arc;

use factkeep_app::FileLine;
use factkeep_contract::Key;
use rusqlite::{Connection, OptionalExtension as _, Row, TransactionBehavior, params};
use schemars::JsonSchema;
use serde::Serialize;

use super::derive::Small;
use super::file::Index;
use super::lines::parsed;
use super::take::run;
use super::words::{Asked, cut};

/// How often a file is looked for that is not there.
const TRIES: i64 = 3;
/// How many lines are compared to find the one with the most words, if none has all of them.
const LINES: i64 = 200;

/// Reads the words of files, which come as in `Derived::files`.
pub(crate) type ReadFiles = Arc<dyn Fn(&str) -> FileWords + Send + Sync>;

/// What came of reading the files of a page.
pub(crate) enum FileWords {
    /// All lines that a search keeps. A file that cannot be opened has none.
    Read(Vec<FileLine>),
    /// Somebody else opens a file now.
    Busy,
    /// The bytes are not there, or we made a mistake, and why.
    Away(String),
}

/// A page whose files nobody has read yet.
pub(crate) struct Unread {
    thing: i64,
    pub(crate) files: String,
}

/// Where some words stand in the files of a page.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Place {
    /// The file, if the page is a folder of files.
    #[serde(skip_serializing_if = "Option::is_none")]
    path: Option<String>,
    /// The place in it, such as `May!A7`, `paragraph 3` or `line 4`. `/v1/page/look` takes it as `at` for Excel, Word and
    /// PowerPoint.
    at: String,
}

impl Index {
    pub(crate) fn next_unread(&self) -> rusqlite::Result<Option<Unread>> {
        let query = "SELECT thing, files FROM unread WHERE tries < ?1 ORDER BY tries, thing LIMIT 1";
        let unread = |row: &Row<'_>| Ok(Unread { thing: row.get(0)?, files: row.get(1)? });
        self.connection.prepare_cached(query)?.query_row([TRIES], unread).optional()
    }

    /// How many pages have files that are still to be read.
    pub(crate) fn files_wait(&self) -> rusqlite::Result<usize> {
        let query = "SELECT count(*) FROM unread WHERE tries < ?1";
        let count: i64 = self.connection.prepare_cached(query)?.query_row([TRIES], |row| row.get(0))?;
        Ok(usize::try_from(count).unwrap_or_default())
    }

    /// Writes the words of the files of a page, if the page still has these files.
    pub(crate) fn put_files(&mut self, unread: &Unread, words: &FileWords) -> rusqlite::Result<()> {
        let Unread { thing, files } = unread;
        let step = self.connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let query = "SELECT key, small FROM unread JOIN things ON id = thing WHERE thing = ?1 AND files = ?2";
        let page = |row: &Row<'_>| {
            let small = parsed(row, 1, |small| serde_json::from_str::<Small>(small))?;
            Ok((parsed(row, 0, Key::parse)?, small.title))
        };
        // The page can have changed, moved away or gone while the files were read.
        let Some((key, title)) = step.query_row(query, params![thing, files], page).optional()? else {
            return Ok(());
        };
        match words {
            FileWords::Busy => {}
            FileWords::Away(_) => {
                run(&step, "UPDATE unread SET tries = tries + 1 WHERE thing = ?1", [thing])?;
            }
            FileWords::Read(lines) => {
                clear_lines(&step, *thing)?;
                let mut all = String::new();
                for FileLine { file, at, says } in lines {
                    let query = "INSERT INTO file_lines (thing, file, at, says) VALUES (?1, ?2, ?3, ?4)";
                    run(&step, query, params![thing, file, at, says])?;
                    let says = cut(says);
                    let line = params![step.last_insert_rowid(), says];
                    run(&step, "INSERT INTO line_words (rowid, says) VALUES (?1, ?2)", line)?;
                    all.push_str(&says);
                    all.push(' ');
                }
                // The words of a page are kept without the page, so its row is written anew. A page with files has no text.
                run(&step, "DELETE FROM words WHERE rowid = ?1", [thing])?;
                put_words(&step, *thing, &[cut(&title), cut(key.as_str()), all], false)?;
                run(&step, "DELETE FROM unread WHERE thing = ?1", [thing])?;
            }
        }
        step.commit()
    }

    /// For each page the line in its files that has the most of these words, and where it stands.
    pub(crate) fn lines_in_files<'a>(
        &self,
        keys: impl Iterator<Item = &'a Key>,
        asked: &Asked,
    ) -> rusqlite::Result<Vec<Option<(Place, String)>>> {
        let (questions, _) = self.questions(asked)?;
        keys.map(|key| self.line_in_files(key, asked, &questions)).collect()
    }

    fn line_in_files(
        &self,
        key: &Key,
        asked: &Asked,
        questions: &[String],
    ) -> rusqlite::Result<Option<(Place, String)>> {
        let query = "SELECT min(file_lines.id), max(file_lines.id) FROM file_lines
            JOIN things ON things.id = thing WHERE key = ?1";
        let ends = |row: &Row<'_>| Ok((row.get::<_, Option<i64>>(0)?, row.get::<_, Option<i64>>(1)?));
        let (Some(first), Some(last)) =
            self.connection.prepare_cached(query)?.query_row([key.as_str()], ends)?
        else {
            return Ok(None);
        };
        // Nearly always one line has all of them. Else a few are compared.
        for (question, most) in [(questions.join(" AND "), 1), (questions.join(" OR "), LINES)] {
            let query = "SELECT file, at, file_lines.says FROM line_words JOIN file_lines ON id = line_words.rowid
                WHERE line_words MATCH ?1 AND line_words.rowid BETWEEN ?2 AND ?3 ORDER BY line_words.rowid LIMIT ?4";
            let mut query = self.connection.prepare_cached(query)?;
            let line = |row: &Row<'_>| Ok((Place { path: row.get(0)?, at: row.get(1)? }, row.get(2)?));
            let mut best: Option<(usize, (Place, String))> = None;
            for found in query.query_map(params![question, first, last, most], line)? {
                let found: (Place, String) = found?;
                let says = cut(&found.1);
                let count = asked.words.iter().filter(|word| word.is_in(&says)).count();
                if best.as_ref().is_none_or(|(most, _)| count > *most) {
                    best = Some((count, found));
                }
            }
            if let Some((_, best)) = best {
                return Ok(Some(best));
            }
        }
        Ok(None)
    }
}

/// Takes the lines of the files of a page away.
pub(crate) fn clear_lines(lines: &Connection, thing: i64) -> rusqlite::Result<()> {
    run(
        lines,
        "DELETE FROM line_words WHERE rowid IN (SELECT id FROM file_lines WHERE thing = ?1)",
        [thing],
    )?;
    run(lines, "DELETE FROM file_lines WHERE thing = ?1", [thing])?;
    Ok(())
}

/// Writes the words of a page. A large file has tens of thousands of numbers, and nobody looks for a part inside one, so
/// without `numbers` a word with a digit is found by itself and by its beginning alone.
pub(crate) fn put_words(
    lines: &Connection,
    thing: i64,
    words: &[String; 3],
    numbers: bool,
) -> rusqlite::Result<()> {
    let [title, address, text] = words;
    let line = params![thing, title, address, text];
    run(lines, "INSERT INTO words (rowid, title, address, text) VALUES (?1, ?2, ?3, ?4)", line)?;
    let own = [title, address].into_iter().flat_map(|words| words.split_ascii_whitespace());
    let of_text = text
        .split_ascii_whitespace()
        .filter(|word| numbers || !word.contains(|sign: char| sign.is_numeric()));
    let all: BTreeSet<&str> = own.chain(of_text).collect();
    // Shorter ones have no group of three letters, so nobody finds them by a part.
    for word in all.into_iter().filter(|word| word.chars().nth(2).is_some()) {
        if run(lines, "INSERT OR IGNORE INTO terms (word) VALUES (?1)", [word])? > 0 {
            let line = params![lines.last_insert_rowid(), word];
            run(lines, "INSERT INTO inside (rowid, word) VALUES (?1, ?2)", line)?;
        }
    }
    Ok(())
}
