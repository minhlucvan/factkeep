//! What every list says of itself: whether all of it is there, how to go on, and of which moment it is.
//!
//! The word to go on with holds the last entry and not a number of entries, so nothing is lost or comes twice if the list
//! changes between two parts. It fits only the question that it was given for.

use std::collections::BTreeMap;

use axum::http::StatusCode;
use factkeep_contract::{Changed, CommitId, Key, Store, StoreError, Unreadable};
use factkeep_team::files::Hash;
use pollster::block_on;
use schemars::JsonSchema;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::refused::Refused;

/// So many letters of the word are a mark of the question. They keep mistakes away, and are no secret.
const MARK: usize = 16;

/// A list, or a part of one.
#[derive(JsonSchema, Serialize)]
#[schemars(rename = "{T}Part")]
pub(crate) struct Part<T> {
    #[serde(flatten)]
    list: T,
    /// Whether all of it is there, up to its end. If not, ask on with `next`, or look at `unreadable`.
    complete: bool,
    /// Give this as `cursor` to get what comes after this part.
    #[serde(skip_serializing_if = "Option::is_none")]
    next: Option<String>,
    /// The commit that this part was read at. A later part can be of a later one.
    upto: CommitId,
    /// What belongs here and cannot be read, or may belong here. A list that goes on names it in its last part.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    unreadable: Vec<Unreadable>,
}

impl<T> Part<T> {
    pub(crate) fn new(list: T, next: Option<String>, upto: CommitId, unreadable: Vec<Unreadable>) -> Self {
        let unreadable = if next.is_none() { unreadable } else { Vec::new() };
        Self::with_bad(list, next, upto, unreadable)
    }

    /// The same for a list where each part has things of its own that cannot be read.
    pub(crate) fn with_bad(
        list: T,
        next: Option<String>,
        upto: CommitId,
        unreadable: Vec<Unreadable>,
    ) -> Self {
        Self { list, complete: next.is_none() && unreadable.is_empty(), next, upto, unreadable }
    }

    /// A list in it is not complete, and says itself how to go on.
    pub(crate) fn cut_inside(self) -> Self {
        Self { complete: false, ..self }
    }
}

/// How far something kept in memory follows the store, and what it could not read on the way.
#[derive(Clone, Default)]
pub(crate) struct Moment {
    pub(crate) upto: CommitId,
    /// What cannot be read, why, and a commit that is not before the one that wrote it.
    unreadable: BTreeMap<Key, (String, CommitId)>,
}

impl Moment {
    /// Call it with each part of the news, after its records are taken in.
    pub(crate) fn hear(&mut self, news: &Changed) {
        if !self.unreadable.is_empty() {
            for record in &news.records {
                self.unreadable.remove(&record.key);
                for left in &record.addresses {
                    // If it left after that, it was the one that nobody could read, or came after it.
                    if self.unreadable.get(&left.key).is_some_and(|(_, heard)| left.commit > *heard) {
                        self.unreadable.remove(&left.key);
                    }
                }
            }
        }
        let bad = news.unreadable.iter().map(|bad| (bad.key.clone(), (bad.problem.clone(), news.upto)));
        self.unreadable.extend(bad);
        self.upto = news.upto;
    }

    /// What cannot be read and may belong here. What it was, nobody can say.
    pub(crate) fn bad(&self, is_here: impl Fn(&Key) -> bool) -> Vec<Unreadable> {
        let here = self.unreadable.iter().filter(|(key, _)| is_here(key));
        here.map(|(key, (problem, _))| Unreadable { key: key.clone(), problem: problem.clone() }).collect()
    }
}

/// How many facts are read at once.
pub(crate) const PART: usize = 500;

/// Reads what was written after this commit, part by part, up to a moment of which nothing is missing.
///
/// It is only whole when an answer reaches its own end. A page that changes meanwhile is told once, at its new place. So
/// whoever stops at the commit that was the last one before may have heard neither of the old state nor of the new one.
/// It ends all the same while others write, unless they change [`PART`] pages during each question.
pub(crate) fn read_news(
    store: &impl Store,
    after: CommitId,
    mut hear: impl FnMut(Changed),
) -> Result<(), StoreError> {
    let mut from = after;
    loop {
        let news = block_on(store.changed(from, PART))?;
        let is_whole = news.upto >= news.last || news.upto == from;
        from = news.upto;
        hear(news);
        if is_whole {
            return Ok(());
        }
    }
}

/// How many entries a part has, if `asked` says so, and else `usual`.
pub(crate) fn few(asked: Option<usize>, usual: usize, most: usize) -> Result<usize, Refused> {
    match asked.unwrap_or(usual) {
        limit if (1..=most).contains(&limit) => Ok(limit),
        limit => Err(Refused::invalid(format!("a `limit` of {limit} cannot be used: give 1 to {most}"))),
    }
}

/// Keeps the first ones, and says whether there are more.
pub(crate) fn cut<T>(entries: &mut Vec<T>, most: usize) -> bool {
    let more = entries.len() > most;
    entries.truncate(most);
    more
}

/// What someone asked, without how far they are in the answer.
pub(crate) struct Question(String);

impl Question {
    /// `list` is the name of the read, so that no word of one list fits another one.
    pub(crate) fn new(list: &str, ask: &impl Serialize) -> Result<Self, Refused> {
        let mut ask = serde_json::to_value(ask).map_err(|error| Refused::broken(&error.to_string()))?;
        if let Value::Object(fields) = &mut ask {
            // Someone may take larger or smaller parts on the way.
            fields.remove("cursor");
            fields.remove("limit");
        }
        Ok(Self(format!("{list} {ask}")))
    }

    fn mark(&self, last: &str) -> String {
        Hash::of(format!("{}\n{last}", self.0).as_bytes()).to_string().chars().take(MARK).collect()
    }

    /// The word with which the list goes on after this entry.
    pub(crate) fn next(&self, last: &impl Serialize) -> Result<String, Refused> {
        let last = serde_json::to_string(last).map_err(|error| Refused::broken(&error.to_string()))?;
        let signs = last.bytes().map(|byte| format!("{byte:02x}")).collect::<String>();
        Ok(self.mark(&last) + &signs)
    }

    /// The entry that such a word names.
    pub(crate) fn after<P: DeserializeOwned>(&self, cursor: Option<&str>) -> Result<Option<P>, Refused> {
        let Some(cursor) = cursor else { return Ok(None) };
        let read = || {
            let (mark, signs) = cursor.split_at_checked(MARK)?;
            let pairs = signs
                .as_bytes()
                .chunks(2)
                .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok());
            let last = String::from_utf8(pairs.collect::<Option<_>>()?).ok()?;
            if self.mark(&last) != mark {
                return None;
            }
            serde_json::from_str(&last).ok()
        };
        let help = "this `cursor` belongs to another question, or nobody gave it: ask again without it, and go on \
                    with the `next` that you get";
        read().map(Some).ok_or_else(|| Refused::new(StatusCode::BAD_REQUEST, "wrong_cursor", help))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "a failure should stop the test")]
mod tests {
    use factkeep_contract::Key;
    use serde_json::json;

    use super::*;

    /// Scenario: one-interface: The word belongs to another question
    #[test]
    fn a_word_to_go_on_fits_one_question() {
        let ask = |words: &str, limit: usize| json!({"words": words, "limit": limit, "cursor": null});
        let question = Question::new("find", &ask("tea", 5)).unwrap();
        let last = (2, "Grüner Tee".to_owned(), "teas/green".to_owned());
        let next = question.next(&last).unwrap();
        assert_eq!(question.after(Some(&next)).unwrap(), Some(last));
        assert_eq!(question.after::<String>(None).unwrap(), None);
        // The size of a part is no part of the question.
        let larger = Question::new("find", &ask("tea", 50)).unwrap();
        assert!(larger.after::<(usize, String, String)>(Some(&next)).is_ok());

        type Last = (usize, String, String);
        for (list, words) in [("find", "milk"), ("trash", "tea")] {
            let other = Question::new(list, &ask(words, 5)).unwrap();
            assert!(other.after::<Last>(Some(&next)).is_err(), "{list} {words}");
        }
        let turned = format!("{}{}", &next[..MARK], "5b5d");
        for made_up in ["", "abc", "ü", &next[..MARK], &next[..next.len() - 1], &turned, &format!("{next}é")]
        {
            assert!(question.after::<Last>(Some(made_up)).is_err(), "{made_up}");
        }
    }

    /// Scenario: one-interface: A page cannot be read
    #[test]
    fn a_list_with_something_that_nobody_can_read_is_never_complete() {
        let bad = || vec![Unreadable { key: Key::parse("notes/bad").unwrap(), problem: "line 3".into() }];
        let told = |next: Option<&str>, bad| {
            json!(Part::new(json!({"pages": []}), next.map(str::to_owned), CommitId(7), bad))
        };
        assert_eq!(told(None, Vec::new()), json!({"pages": [], "complete": true, "upto": 7}));
        assert_eq!(told(Some("x"), bad()), json!({"pages": [], "complete": false, "next": "x", "upto": 7}));
        let last = told(None, bad());
        assert_eq!((&last["complete"], &last["unreadable"][0]["key"]), (&json!(false), &json!("notes/bad")));
    }
}
