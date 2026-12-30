//! What a reader may not read, inside a kind that they may read.
//!
//! In its place stands [`CLOSED`], in the same words for a kind, a person, an agent and a sum. Whoever hands the file in
//! again must leave it, and then what is stored there goes on.

use std::collections::BTreeMap;

use factkeep_contract::{
    AddUp, Collection, FromPages, HandedKind, Key, PageKind, Pointer, Property, Sentence, Then, Whom,
};

use super::reading::{Place, place_in, problem_at};
use super::{FileProblem, KindFiles};
use crate::plain::short;

/// What stands in a file in place of what is closed to whoever reads it.
pub const CLOSED: &str = "something here is closed to you";

/// It holds the place in what is stored, where nobody can have an address like this.
const MARK: &str = "sys/closed";

pub(super) fn mark() -> Key {
    Key::parse(MARK).expect("the mark is an address")
}

/// Whether this stands in the place of something that is closed to the reader.
#[must_use]
pub fn is_mark(key: &Key) -> bool {
    key.as_str() == MARK
}

/// The address as it stands in a file.
pub(super) fn in_a_file(key: &Key) -> &str {
    if is_mark(key) { CLOSED } else { key.as_str() }
}

/// A sum of which nothing is said.
pub(super) fn closed_sum() -> FromPages {
    let kind = Pointer { id: None, key: mark() };
    FromPages { kind, through: String::new(), how: AddUp::Count, field: None, only: None }
}

pub(super) fn is_closed_sum(property: &Property) -> bool {
    property.from.as_ref().is_some_and(|from| is_mark(&from.kind.key))
}

fn leads_to_closed(property: &Property) -> bool {
    property.to.as_ref().is_some_and(|to| is_mark(&to.key))
}

fn whom_mut(one: &mut Sentence) -> Option<&mut Whom> {
    match &mut one.rule.as_mut()?.then {
        Then::Task { whom, .. } => whom.as_mut(),
        Then::Tell { whom, .. } => Some(whom),
    }
}

/// Whether a rule makes a task for somebody closed, or tells them.
pub(super) fn is_for_closed(one: &Sentence) -> bool {
    let whom = one.rule.as_ref().and_then(|rule| match &rule.then {
        Then::Task { whom, .. } => whom.as_ref(),
        Then::Tell { whom, .. } => Some(whom),
    });
    matches!(whom, Some(Whom::Is(key)) if is_mark(key))
}

/// These kinds as somebody sees them who may read only some addresses. Give this to [`write_kind`](super::write_kind) and
/// to [`read_kinds`](super::read_kinds), and what was read to [`with_closed`].
///
/// A whole kind that is closed is not there. What people wrote themselves, such as the words of a rule, stays as it is.
#[must_use]
pub fn kinds_as_seen(
    kinds: &BTreeMap<Key, Collection>,
    may_read: impl Fn(&Key) -> bool,
) -> BTreeMap<Key, Collection> {
    let open = kinds.iter().filter(|(key, _)| may_read(key));
    open.map(|(key, one)| (key.clone(), as_seen(one, &may_read))).collect()
}

fn as_seen(one: &Collection, may_read: &dyn Fn(&Key) -> bool) -> Collection {
    let mut one = one.clone();
    for property in &mut one.properties {
        if let Some(to) = property.to.as_mut().filter(|to| !may_read(&to.key)) {
            *to = Pointer { id: None, key: mark() };
        }
        if let Some(from) = property.from.as_mut().filter(|from| !may_read(&from.kind.key)) {
            *from = closed_sum();
        }
    }
    for who in one.kind.works.iter_mut().filter(|who| !may_read(who)) {
        *who = mark();
    }
    for sentence in &mut one.kind.does {
        if let Some(Whom::Is(key)) = whom_mut(sentence)
            && !may_read(key)
        {
            *key = mark();
        }
    }
    one
}

/// What was read from the files of somebody who does not see all, with what is stored in place of what is closed to them.
/// `stands` has all kinds as they are stored, and `may_read` is the same as in [`kinds_as_seen`].
///
/// # Errors
///
/// If something closed was edited or taken out, or stands where nothing closed was. It never says what is closed.
pub fn with_closed(
    read: BTreeMap<Key, Collection>,
    files: &BTreeMap<Key, KindFiles>,
    stands: &BTreeMap<Key, Collection>,
    may_read: impl Fn(&Key) -> bool,
) -> Result<BTreeMap<Key, Collection>, FileProblem> {
    let (nothing, no_files) = (Collection::default(), KindFiles::default());
    let one = |(key, mut now): (Key, Collection)| {
        let old = stands.get(&key);
        if old.is_some() && !may_read(&key) {
            return Err(FileProblem::taken(key));
        }
        let old = old.unwrap_or(&nothing);
        let around = Around { key: &key, files: files.get(&key).unwrap_or(&no_files) };
        let seen = as_seen(old, &may_read);
        around.works(&mut now, old, &seen)?;
        around.properties(&mut now, old, &seen)?;
        around.rules(&mut now, old, &seen)?;
        Ok((key, now))
    };
    read.into_iter().map(one).collect()
}

/// What a hand-in keeps of a kind: what whoever handed it in sees and said, with a mark for all that is closed to them.
/// `now` is how [`checked_kinds`](super::checked_kinds) gave it to them, and `stands` is all that is stored.
#[must_use]
pub fn kept_of_kind(now: &Collection, stands: &Collection, may_read: impl Fn(&Key) -> bool) -> HandedKind {
    let mut properties = now.properties.clone();
    // The type of what is closed says something of it too.
    properties.iter_mut().filter(|one| is_closed_sum(one)).for_each(|one| one.kind = None);
    let closed = stands.kind.works.iter().enumerate().filter(|(_, who)| !may_read(who));
    HandedKind {
        properties,
        does: now.kind.does.clone(),
        checks: now.kind.checks.clone(),
        works: now.kind.works.clone(),
        closed_works: closed.map(|(at, _)| at).collect(),
    }
}

/// The kind as it is after a yes: what was handed in, and in place of each mark what is stored there. Nothing if a mark
/// stands where nothing is stored, because then it was made from another version.
#[must_use]
pub fn filled(handed: &HandedKind, stands: &Collection) -> Option<Collection> {
    let HandedKind { properties, does, checks, works, closed_works } = handed;
    let (mut properties, mut does, mut works) = (properties.clone(), does.clone(), works.clone());
    for one in &mut properties {
        let (to, from) = (leads_to_closed(one), is_closed_sum(one));
        if !to && !from {
            continue;
        }
        let old = stands.properties.iter().find(|old| old.id == one.id)?;
        if to {
            one.to = Some(old.to.clone()?);
        }
        if from {
            one.from = Some(old.from.clone()?);
            one.kind = old.kind;
        }
    }
    for one in does.iter_mut().filter(|one| is_for_closed(one)) {
        let mut old = stands.kind.does.iter().find(|old| old.id == one.id)?.clone();
        whom_mut(one)?.clone_from(whom_mut(&mut old)?);
    }
    let marks: Vec<&mut Key> = works.iter_mut().filter(|who| is_mark(who)).collect();
    if marks.len() != closed_works.len() {
        return None;
    }
    for (mark, at) in marks.into_iter().zip(closed_works) {
        mark.clone_from(stands.kind.works.get(*at)?);
    }
    let kind = PageKind { does, checks: checks.clone(), works, ..stands.kind.clone() };
    Some(Collection { properties, kind, ..stands.clone() })
}

/// Whether something differs between two states of a kind that is closed to this reader. Then they cannot say yes to it.
#[must_use]
pub fn changes_closed(before: &Collection, after: &Collection, may_read: impl Fn(&Key) -> bool) -> bool {
    if closed_in(before, &may_read) != closed_in(after, &may_read) {
        return true;
    }
    // A rule whose words changed is a new thing for a person to agree to, and they cannot see whom it tells.
    after.kind.does.iter().any(|one| {
        let closed = match &one.rule.as_ref().map(|rule| &rule.then) {
            Some(Then::Task { whom: Some(Whom::Is(key)), .. })
            | Some(Then::Tell { whom: Whom::Is(key), .. }) => !may_read(key),
            _ => false,
        };
        closed && !before.kind.does.iter().any(|old| old == one)
    })
}

/// All that is closed in a kind, each with the place where it stands.
#[derive(PartialEq)]
struct ClosedIn<'a> {
    to: BTreeMap<&'a str, (&'a Pointer, bool)>,
    from: BTreeMap<&'a str, (&'a FromPages, bool)>,
    whom: BTreeMap<&'a str, &'a Key>,
    works: Vec<&'a Key>,
}

fn closed_in<'a>(one: &'a Collection, may_read: &dyn Fn(&Key) -> bool) -> ClosedIn<'a> {
    let to = one.properties.iter().filter_map(|one| Some((one.id.as_str(), (one.to.as_ref()?, one.removed))));
    let from =
        one.properties.iter().filter_map(|one| Some((one.id.as_str(), (one.from.as_ref()?, one.removed))));
    let whom = one.kind.does.iter().filter_map(|one| match &one.rule.as_ref()?.then {
        Then::Task { whom: Some(Whom::Is(key)), .. } | Then::Tell { whom: Whom::Is(key), .. } => {
            Some((one.id.as_str(), key))
        }
        _ => None,
    });
    ClosedIn {
        to: to.filter(|(_, (to, _))| !may_read(&to.key)).collect(),
        from: from.filter(|(_, (from, _))| !may_read(&from.kind.key)).collect(),
        whom: whom.filter(|(_, key)| !may_read(key)).collect(),
        works: one.kind.works.iter().filter(|key| !may_read(key)).collect(),
    }
}

/// The files of one kind, to say where something is wrong.
struct Around<'a> {
    key: &'a Key,
    files: &'a KindFiles,
}

type Done = Result<(), FileProblem>;

impl Around<'_> {
    fn edited(&self, file: &'static str, place: Place<'_>, called: &str) -> FileProblem {
        let what = format!("“{}” has a part that is closed to you", short(called));
        let why = format!("{what}: leave it as it was, with the words \"{CLOSED}\"");
        problem_at(self.key, self.files, file, place, why)
    }

    fn gone(&self, file: &'static str, called: &str) -> FileProblem {
        let why = format!(
            "“{}” has a part that is closed to you, and it is not here any more: put it back as you got it",
            short(called)
        );
        FileProblem { key: self.key.clone(), file, line: None, why }
    }

    fn unknown(&self, file: &'static str, place: Place<'_>, name: &str) -> FileProblem {
        let why = format!("nothing closed stood here: write in `{name}` what you mean, or take it out");
        problem_at(self.key, self.files, file, place, why)
    }

    fn works(&self, now: &mut Collection, old: &Collection, seen: &Collection) -> Done {
        let closed = |all: &[Key]| all.iter().filter(|who| is_mark(who)).count();
        let (many, wanted) = (closed(&now.kind.works), closed(&seen.kind.works));
        if many != wanted {
            let place = Place::Top("works");
            if wanted == 0 {
                return Err(self.unknown(KindFiles::KIND, place, "works"));
            }
            let why = format!("`works` has \"{CLOSED}\" {wanted} times: leave each of them");
            // If the line is gone there is none to name.
            let is_there = place_in(&self.files.kind, &place).is_some();
            let line =
                is_there.then(|| problem_at(self.key, self.files, KindFiles::KIND, place, String::new()));
            let line = line.and_then(|problem| problem.line);
            return Err(FileProblem { key: self.key.clone(), file: KindFiles::KIND, line, why });
        }
        let hidden = old.kind.works.iter().zip(&seen.kind.works).filter(|(_, seen)| is_mark(seen));
        let places = now.kind.works.iter_mut().filter(|who| is_mark(who));
        places.zip(hidden).for_each(|(place, (who, _))| place.clone_from(who));
        Ok(())
    }

    fn properties(&self, now: &mut Collection, old: &Collection, seen: &Collection) -> Done {
        let file = KindFiles::KIND;
        for one in &mut now.properties {
            let before = old.properties.iter().zip(&seen.properties).find(|(old, _)| old.id == one.id);
            for (name, is_closed) in [
                ("to", leads_to_closed as fn(&Property) -> bool),
                ("from", is_closed_sum as fn(&Property) -> bool),
            ] {
                let stood = before.filter(|(_, seen)| is_closed(seen)).map(|(old, _)| old);
                let place = Place::Property(&one.field, name);
                match (stood, is_closed(one)) {
                    (None, false) => {}
                    (None, true) => return Err(self.unknown(file, place, name)),
                    (Some(old), _) if one.removed && !old.removed => {
                        return Err(self.gone(file, old.called()));
                    }
                    // It was taken off before, and comes back as something else.
                    (Some(old), false) if old.removed => {}
                    (Some(old), false) => return Err(self.edited(file, place, old.called())),
                    (Some(old), true) if name == "to" => one.to.clone_from(&old.to),
                    (Some(old), true) => one.from.clone_from(&old.from),
                }
            }
        }
        Ok(())
    }

    fn rules(&self, now: &mut Collection, old: &Collection, seen: &Collection) -> Done {
        let file = KindFiles::RULES;
        let mut left: Vec<(&Sentence, &Sentence)> = old.kind.does.iter().zip(&seen.kind.does).collect();
        left.retain(|(_, seen)| is_for_closed(seen));
        for (at, one) in now.kind.does.iter_mut().enumerate() {
            let place = Place::Nth("rule", at, "then");
            let stood = left.iter().position(|(old, _)| old.id == one.id).map(|at| left.remove(at).0);
            match (stood, is_for_closed(one)) {
                (None, false) => {}
                (None, true) => return Err(self.unknown(file, place, "for")),
                (Some(old), false) => return Err(self.edited(file, place, &old.words)),
                (Some(old), true) => {
                    if let (Some(whom), Some(before)) = (whom_mut(one), whom_mut(&mut old.clone())) {
                        whom.clone_from(before);
                    }
                }
            }
        }
        left.first().map_or(Ok(()), |(old, _)| Err(self.gone(file, &old.words)))
    }
}
