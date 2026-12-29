//! What the files of a mandate say. A store does not see them, so they are checked when somebody hands them in, and read
//! again when a person said yes.

use std::collections::BTreeMap;

use factkeep_contract::{Body, FileRef, Key, Mandate, Store, Value};
use factkeep_core::{OnlyPeople, mandate_files_problem, mandate_problem, works_at};

use super::too_far;
use crate::Error;
use crate::artifact::heading;
use crate::querying::folder_of;
use crate::shapes::{Role, Who};
use crate::team::Team;

/// One version of a mandate, as its files say it.
#[derive(Clone, Debug)]
pub struct MandateFiles {
    /// What it covers and what a change must pass. Without a scope of its own, it has the one of its place.
    pub mandate: Mandate,
    /// Its checks as they were written.
    pub checks: Vec<Value>,
    /// Its words for people.
    pub words: String,
}

/// Why nobody can work by a version of a mandate.
#[derive(Clone, Debug)]
pub struct Unread {
    /// The reason in words.
    pub why: String,
    /// Its checks as they were written, as far as somebody can read them.
    pub checks: Vec<Value>,
    /// Its words for people, if they can be read.
    pub words: String,
    /// Whether a file is not here. It can still come, so it is worth another look.
    pub is_lost: bool,
}

/// What people call a mandate that says this. A title that is only its name for programs is told in words.
pub(crate) fn title_in(key: &Key, value: &Value) -> String {
    match value["_artifact"]["title"].as_str().unwrap_or_default().trim() {
        title if title.is_empty() || title == last(key) => name_in_words(key),
        title => title.to_owned(),
    }
}

/// The title that its words for people begin with, or else its name in words.
pub(crate) fn first_title(key: &Key, words: Option<&str>) -> String {
    words.and_then(title_of_words).unwrap_or_else(|| name_in_words(key))
}

/// The first heading of these words, if they have one.
pub(crate) fn title_of_words(words: &str) -> Option<String> {
    heading(&Body::Markdown(words.to_owned()))
}

fn last(key: &Key) -> &str {
    key.as_str().rsplit('/').next().unwrap_or_default()
}

/// `tea-prices` is "Tea prices".
#[must_use]
pub fn name_in_words(key: &Key) -> String {
    let words = last(key).replace('-', " ");
    let mut letters = words.trim().chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

/// Reads the mandate that this folder holds at `key`. `file` reads one of its files by the SHA-256.
pub fn read_mandate(
    key: &Key,
    files: &BTreeMap<String, FileRef>,
    file: impl Fn(&str) -> Result<Vec<u8>, String>,
) -> Result<MandateFiles, Unread> {
    let mut unread = Unread { why: String::new(), checks: Vec::new(), words: String::new(), is_lost: false };
    let read = |name: &str| -> Option<Result<String, (String, bool)>> {
        let given = files.get(name)?;
        let text = file(&given.sha256).map_err(|problem| (format!("`{name}`: {problem}"), true));
        Some(text.and_then(|text| {
            String::from_utf8(text).map_err(|_| (format!("`{name}` is no text in UTF-8"), false))
        }))
    };
    let mut first: Option<(String, bool)> = None;
    match read(Mandate::WORDS) {
        Some(Ok(words)) => unread.words = words,
        Some(Err(problem)) => first = Some(problem),
        None => {}
    }
    let mut mandate = None;
    match read(Mandate::FILE) {
        Some(Ok(text)) => {
            let loose = factkeep_app::from_toml::<Value>(&text).unwrap_or_default();
            unread.checks = loose.get("check").and_then(Value::as_array).cloned().unwrap_or_default();
            match mandate_from(key, &text) {
                Ok(one) => mandate = Some(one),
                Err(why) => first = Some((why, false)),
            }
        }
        Some(Err(problem)) => first = Some(problem),
        None => {}
    }
    if let Some(problem) = mandate_files_problem(files.keys().map(String::as_str)) {
        first = Some((problem, false));
    }
    match (first, mandate) {
        (None, Some(mandate)) => Ok(MandateFiles { mandate, checks: unread.checks, words: unread.words }),
        (first, _) => {
            (unread.why, unread.is_lost) = first.unwrap_or_default();
            Err(unread)
        }
    }
}

/// Reads the text of a `mandate.toml` that stands at `key`, and says what is wrong with it.
pub fn mandate_from(key: &Key, text: &str) -> Result<Mandate, String> {
    let named = Mandate::FILE;
    let mandate: Mandate = factkeep_app::from_toml(text).map_err(|error| format!("`{named}`: {error}"))?;
    match mandate_problem(key, &mandate) {
        Some(problem) => Err(format!("`{named}`: {problem}")),
        None => Ok(works_at(key, mandate)),
    }
}

impl<S: Store> Team<S> {
    /// What the files of this version say. `None` if it is no folder, so only a page that groups others.
    pub(crate) fn mandate_in(&self, key: &Key, value: &Value) -> Option<Result<MandateFiles, Unread>> {
        let files = folder_of(value)?;
        Some(read_mandate(key, &files, |sha256| self.small_file(sha256)))
    }

    /// Refuses whoever may not take a mandate away. A page without files counts too, or one could be put over a mandate
    /// and into the trash in one step.
    pub(crate) fn may_trash(&self, who: &Who, key: &Key, value: &Value) -> Result<(), Error> {
        let is_trashed = value["_artifact"]["trashed"] == true;
        if is_trashed && Mandate::is_place(key) {
            self.may(who, Role::Approve, OnlyPeople::TrashMandate.words())
        } else {
            Ok(())
        }
    }

    /// Refuses a folder that lies where mandates are and is none, before it is written.
    pub(crate) fn is_mandate(&self, key: &Key, value: &Value) -> Result<(), Error> {
        if !Mandate::is_place(key) {
            return Ok(());
        }
        match self.mandate_in(key, value) {
            None => Ok(()),
            Some(Ok(files)) => too_far(&files.mandate, self.now()),
            Some(Err(unread)) => Err(Error::Invalid(format!("`{key}`: {}", unread.why))),
        }
    }
}
