//! Who a sentence means: a member by name, or a role that a line such as `Tester: checker` fills.

use std::collections::BTreeMap;
use std::ops::Range;

use factkeep_contract::{FactId, Key};

use crate::folder::loose;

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
    let (name, called) = (name.trim(), called.trim());
    let whole = |one: &&Someone| {
        one.called.to_lowercase() == called.to_lowercase()
            || names_of(one).is_some_and(|names| names_at(called, 0, &names) == Some(called.len()))
    };
    let mut who: Vec<Key> = members.iter().filter(whole).map(|one| one.key.clone()).collect();
    if who.is_empty() && !called.is_empty() {
        who = by_first_name(called, 0, members)
            .into_iter()
            .filter(|(end, _)| *end == called.len())
            .flat_map(|(_, who)| who)
            .collect();
    }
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
        let names = names_of(one);
        let is = |at| {
            name_at(&words, at, &one.called, false)
                .or_else(|| name_at(&words, at, &large, false))
                .or_else(|| names_at(&words, at, names.as_ref()?))
        };
        let Some(at) = first(&words, is) else { continue };
        match found.iter_mut().find(|other| other.role.is_none() && other.at == at) {
            Some(same) => same.who.push(one.key.clone()),
            None => found.push(Named { at, role: None, who: vec![one.key.clone()] }),
        }
    }
    // One who has the name alone was found above, and is meant.
    let is = |at| by_first_name(&words, at, members).map(|(end, _)| end);
    if let Some(at) = first(&words, is)
        && !found.iter().any(|one| one.role.is_none() && one.at.start == at.start)
        && let Some((_, who)) = by_first_name(&words, at.start, members)
    {
        found.push(Named { at, role: None, who });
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

/// The names of a person, such as `ana` and `berg`, as their key has them. An agent has one name.
fn names_of(one: &Someone) -> Option<Vec<String>> {
    let names = || loose(&one.called).split('-').map(str::to_owned).collect();
    one.key.as_str().starts_with("people/").then(names)
}

/// The word that begins here, if its first letter is large.
fn large_word(words: &str, at: usize) -> Option<&str> {
    let rest = &words[at..];
    let is_large = rest.chars().next().is_some_and(char::is_uppercase);
    is_large.then(|| rest.split(|letter: char| !is_of_word(letter)).next()).flatten()
}

/// Where the names of a person end, if all of them stand here as people write them: `Ana Berg` for `ana-berg`.
fn names_at(words: &str, at: usize, names: &[String]) -> Option<usize> {
    large_word(words, at)?;
    let mut end = at;
    for (place, name) in names.iter().enumerate() {
        if place > 0 {
            end += words[end..].chars().next().filter(|between| " -'’".contains(*between))?.len_utf8();
        }
        let word = words[end..].split(|letter: char| !is_of_word(letter)).next()?;
        if word.is_empty() || loose(word) != *name {
            return None;
        }
        end += word.len();
    }
    (!words[end..].chars().next().is_some_and(joins)).then_some(end)
}

/// Every person whose first name stands here, and where it ends. With another name after it, it is someone else.
fn by_first_name(words: &str, at: usize, members: &[Someone]) -> Option<(usize, Vec<Key>)> {
    let word = large_word(words, at)?;
    let end = at + word.len();
    let mut after = words[end..].chars();
    let next = after.next();
    if next.is_some_and(joins) || (next == Some(' ') && after.next().is_some_and(char::is_uppercase)) {
        return None;
    }
    let first = loose(word);
    let is = |one: &&Someone| names_of(one).is_some_and(|names| names.len() > 1 && names[0] == first);
    let who: Vec<Key> = members.iter().filter(is).map(|one| one.key.clone()).collect();
    (!who.is_empty()).then_some((end, who))
}

/// Whether this belongs to a word. The marks of a letter that is written in two parts do.
fn is_of_word(letter: char) -> bool {
    letter.is_alphanumeric() || matches!(letter, '\u{300}'..='\u{36f}')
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
