//! Who a sentence means: a member by name, or a role that a line such as `Tester: checker` fills.

use std::collections::BTreeMap;
use std::ops::Range;

use factkeep_contract::{FactId, Key};

use super::language::is_article;
use super::sentences::Sentence;
use super::{LinkedPage, Someone};

/// How long the name of a role is, in characters.
const ROLE: std::ops::RangeInclusive<usize> = 2..=24;

/// A role, and who has it.
pub(super) struct Role {
    pub name: String,
    /// More than one if several members have the name that stands there.
    pub who: Vec<Key>,
    /// The page that says so, if it is another one.
    pub from: Option<FactId>,
}

/// Whom a sentence names first.
pub(super) struct Named<'a> {
    /// Where the name stands.
    pub at: Range<usize>,
    pub role: Option<&'a Role>,
    pub who: Vec<Key>,
}

/// Reads a line that only says who has a role.
pub(super) fn role(line: &Sentence, members: &[Someone], from: Option<&FactId>) -> Option<Role> {
    let (name, called) = line.says.trim_end_matches('.').split_once(':')?;
    let (name, called) = (name.trim(), called.trim().to_lowercase());
    let who = members.iter().filter(|one| one.called.to_lowercase() == called);
    let who: Vec<Key> = who.map(|one| one.key.clone()).collect();
    let fits = is_role(name) && !who.is_empty();
    fits.then(|| Role { name: name.to_owned(), who, from: from.cloned() })
}

fn is_role(name: &str) -> bool {
    ROLE.contains(&name.chars().count()) && !name.contains('.')
}

/// The role that a sentence begins with, such as `Tester: tries it`.
pub(super) fn begins_with_role(says: &str) -> Option<&str> {
    let (name, _) = says.split_once(": ")?;
    (is_role(name) && name.starts_with(char::is_uppercase)).then_some(name)
}

/// Whom a sentence names first. Of two names that begin at one place, the longer one counts, and then the role.
pub(super) fn named<'a>(
    sentence: &Sentence,
    members: &[Someone],
    roles: &'a [Role],
    linked: &BTreeMap<String, LinkedPage>,
) -> Option<Named<'a>> {
    let words = sentence.outside();
    let mut found: Vec<Named<'a>> = Vec::new();
    for role in roles {
        // A role is often a common word. So it counts as it is written there, or after "the".
        let is = |at: usize| name_at(&words, at, &role.name, is_after_the(&words[..at]));
        found.extend(first(&words, is).map(|at| Named { at, role: Some(role), who: role.who.clone() }));
    }
    for one in members {
        let mut letters = one.called.chars();
        let large: String = letters.next().into_iter().flat_map(char::to_uppercase).chain(letters).collect();
        let is = |at| name_at(&words, at, &one.called, false).or_else(|| name_at(&words, at, &large, false));
        let Some(at) = first(&words, is) else { continue };
        match found.iter_mut().find(|other| other.role.is_none() && other.at == at) {
            Some(same) => same.who.push(one.key.clone()),
            None => found.push(Named { at, role: None, who: vec![one.key.clone()] }),
        }
    }
    for (at, to) in &sentence.links {
        let of = linked.get(to).and_then(|page| page.of.clone());
        found.extend(of.map(|who| Named { at: at.clone(), role: None, who: vec![who] }));
    }
    found.into_iter().min_by_key(|one| (one.at.start, std::cmp::Reverse(one.at.end)))
}

/// Whether the last word before a name is one such as "the". It looks at no more than that word, because it is asked at each
/// word of a line, and a line can be long.
fn is_after_the(before: &str) -> bool {
    let word = before.strip_suffix(' ').and_then(|before| before.rsplit(|letter| !joins(letter)).next());
    word.is_some_and(is_article)
}

/// Where a name first stands by itself.
fn first(words: &str, is: impl Fn(usize) -> Option<usize>) -> Option<Range<usize>> {
    let mut before = None;
    for (at, letter) in words.char_indices() {
        if before.is_none_or(|before| !joins(before))
            && let Some(end) = is(at)
        {
            return Some(at..end);
        }
        before = Some(letter);
    }
    None
}

/// Where this name ends, if it stands here and nothing goes on after it.
fn name_at(words: &str, at: usize, name: &str, any_case: bool) -> Option<usize> {
    let mut rest = words[at..].chars();
    for letter in name.chars() {
        let here = rest.next()?;
        let same = here == letter || (any_case && here.to_lowercase().eq(letter.to_lowercase()));
        if !same {
            return None;
        }
    }
    let end = words.len() - rest.as_str().len();
    (!name.is_empty() && !rest.next().is_some_and(joins)).then_some(end)
}

/// Whether this letter makes one word with its neighbour, so that `writer` is not in `rewriter` or `writer-in-chief`.
fn joins(letter: char) -> bool {
    letter.is_alphanumeric() || matches!(letter, '-' | '_')
}
