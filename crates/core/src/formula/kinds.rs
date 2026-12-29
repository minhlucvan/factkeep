//! The worked-out values and the checks of a whole kind, before they are stored.
//!
//! Whoever stores a kind stores what [`settled`] gives: formulas name properties by their ids, and each worked-out
//! property says its kind and its unit as every other one does. So whoever reads a value needs to know nothing of formulas.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{AddUp, FieldKind, FromPages, Key, KindCheck, Property};

use super::reading::{self, Unread, kind_of};
use super::{Formula, same_unit};
use crate::kind_rules::can_ask;
use crate::page_kinds::named_through;
use crate::plain::short;

/// A kind, with all that its pages have. Give those that come with Factkeep too: see [`with_standard`](crate::with_standard).
#[derive(Clone, Copy, Debug)]
pub struct KindOf<'a> {
    /// Where it stands, such as `types/variety`.
    pub key: &'a Key,
    /// What people call one page of it.
    pub called: &'a str,
    /// What its pages have, also what was taken off.
    pub properties: &'a [Property],
    /// What must hold on each of its pages.
    pub checks: &'a [KindCheck],
}

/// What to store of a kind.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settled {
    /// Its properties.
    pub properties: Vec<Property>,
    /// Its checks.
    pub checks: Vec<KindCheck>,
}

/// What to store of this kind, given all other kinds as they will stand after the same write.
///
/// # Errors
///
/// Says which property or check cannot be, and why: a name that nothing has, two units, a circle, also one through other
/// pages, or a change that another kind cannot follow.
pub fn settled(kind: KindOf<'_>, others: &[KindOf<'_>]) -> Result<Settled, String> {
    let mut now = kind.properties.to_vec();
    let is_worked = |one: &&Property| !one.removed && one.is_worked_out();
    let mut open: BTreeSet<String> = now.iter().filter(is_worked).map(|one| one.id.clone()).collect();
    while !open.is_empty() {
        let mut waits = BTreeMap::new();
        for id in open.clone() {
            let Some(at) = now.iter().position(|one| one.id == id) else { continue };
            let property = &now[at];
            match worked(property, &kind, &now, others, &open) {
                Ok(done) => {
                    now[at] = done;
                    open.remove(&id);
                }
                Err(Unread::Wrong(why)) => return Err(format!("{}: {why}", short(property.called()))),
                Err(Unread::Waits(other)) => drop(waits.insert(id, other)),
            }
        }
        // Each of them waits for another one of them, so following that comes back.
        if waits.len() == open.len() {
            let mut path: Vec<&String> = waits.keys().take(1).collect();
            while let Some(next) = path.last().and_then(|last| waits.get(*last)) {
                if let Some(start) = path.iter().position(|one| *one == next) {
                    let nodes: Vec<_> = path[start..].iter().map(|id| (kind.key, id.as_str())).collect();
                    return Err(in_a_circle(&nodes, KindOf { properties: &now, ..kind }, others));
                }
                path.push(next);
            }
        }
    }
    let settled = KindOf { properties: &now, ..kind };
    if let Some(circle) = circle_through(settled, others) {
        return Err(circle);
    }
    for other in others {
        for property in other.properties.iter().filter(is_worked) {
            let Some(from) = property.from.as_ref().filter(|from| from.kind.key == *kind.key) else {
                continue;
            };
            let name = format!("{} of {}", short(property.called()), short(other.called));
            let (is, unit) = added_from(from, other.key, &settled, &BTreeSet::new()).map_err(|why| {
                let (Unread::Wrong(why) | Unread::Waits(why)) = why;
                format!("{name} is added up from these pages, and could not be any more: {why}")
            })?;
            let is_same = property.kind.is_none_or(|kind| kind == is)
                && (from.how == AddUp::Count || same_unit(unit.as_deref(), property.unit.as_deref()));
            if !is_same {
                let said = |kind: FieldKind, unit: Option<&str>| match unit {
                    Some(unit) => format!("a {} in {}", kind.word(), short(unit)),
                    None => format!("a {} without a unit", kind.word()),
                };
                let was = said(property.kind.unwrap_or(is), property.unit.as_deref());
                let is = said(is, unit.as_deref());
                return Err(format!("{name} is {was}, and this would make it {is}: change both together"));
            }
        }
    }
    let checks = kind.checks.iter().map(|one| {
        let read = settled_check(one, &now);
        read.map_err(|why| format!("the check \u{201c}{}\u{201d}: {why}", short(&one.words)))
    });
    let checks = checks.collect::<Result<_, _>>()?;
    Ok(Settled { properties: now, checks })
}

/// The same for a change of a kind that was wrong before, such as one that adds up pages of a kind that is gone. What is
/// worked out stays as it was then, and `None` says that nothing was settled. So people can still change the rest.
///
/// # Errors
///
/// Says what this change makes wrong.
pub fn settled_anew(
    before: KindOf<'_>,
    now: KindOf<'_>,
    others: &[KindOf<'_>],
) -> Result<Option<Settled>, String> {
    let worked = |kind: &KindOf<'_>| -> Vec<Property> {
        kind.properties.iter().filter(|one| !one.removed && one.is_worked_out()).cloned().collect()
    };
    match settled(now, others) {
        Ok(settled) => Ok(Some(settled)),
        Err(why) => {
            let is_same = worked(&before) == worked(&now) && before.checks == now.checks;
            let was_wrong = || settled(before, others).err().as_ref() == Some(&why);
            if is_same && was_wrong() { Ok(None) } else { Err(why) }
        }
    }
}

/// A worked-out property as it is stored.
fn worked(
    property: &Property,
    kind: &KindOf<'_>,
    now: &[Property],
    others: &[KindOf<'_>],
    open: &BTreeSet<String>,
) -> Result<Property, Unread> {
    if let Some(from) = &property.from {
        let own = KindOf { properties: now, ..*kind };
        let pages_of = std::iter::once(&own).chain(others).find(|one| *one.key == from.kind.key);
        let pages_of =
            pages_of.ok_or_else(|| Unread::Wrong(format!("there is no kind `{}`", from.kind.key)))?;
        let nothing = BTreeSet::new();
        let open = if pages_of.key == kind.key { open } else { &nothing };
        let (is, unit) = added_from(from, kind.key, pages_of, open)?;
        let wanted = property.unit.as_deref().map(str::trim).filter(|unit| !unit.is_empty());
        let unit = match wanted {
            Some(wanted) if from.how == AddUp::Count => Some(wanted.to_owned()),
            Some(_) if is != FieldKind::Number => {
                return Err(Unread::Wrong("only a number has a unit".into()));
            }
            Some(wanted) if !same_unit(Some(wanted), unit.as_deref()) => {
                let has = unit
                    .as_deref()
                    .map_or_else(|| "without a unit".into(), |unit| format!("in {}", short(unit)));
                let why = format!("this gives a number {has}, and not in {}", short(wanted));
                return Err(Unread::Wrong(why));
            }
            Some(wanted) => Some(wanted.to_owned()),
            None => unit,
        };
        return Ok(Property { kind: Some(is), unit, ..property.clone() });
    }
    let text = property.formula.as_deref().unwrap_or_default();
    let formula = Formula::read_beside(text, now, open)?;
    let unit = formula.unit_for(property.unit.as_deref()).map_err(Unread::Wrong)?;
    Ok(Property { kind: Some(formula.kind()), unit, formula: Some(formula.stored()), ..property.clone() })
}

/// The kind and the unit of what is added up from the pages of `pages_of` that lead to pages of `to`.
fn added_from(
    from: &FromPages,
    to: &Key,
    pages_of: &KindOf<'_>,
    open: &BTreeSet<String>,
) -> Result<(FieldKind, Option<String>), Unread> {
    let wrong = |why: String| Err(Unread::Wrong(why));
    let find = |id: &str| {
        let kind = short(pages_of.called);
        let found = pages_of.properties.iter().find(|one| one.id == id);
        let found =
            found.ok_or_else(|| Unread::Wrong(format!("{kind} has nothing with the id `{}`", short(id))))?;
        let name = short(found.called());
        if found.removed {
            return Err(Unread::Wrong(format!("\u{201c}{name}\u{201d} was taken off {kind}")));
        }
        if open.contains(id) { Err(Unread::Waits(id.to_owned())) } else { Ok(found) }
    };
    let through = find(&from.through)?;
    let name = short(through.called());
    if through.kind != Some(FieldKind::Page) {
        return wrong(format!("{name} leads to no page, so nobody knows which pages belong to this one"));
    }
    if through.to.as_ref().is_some_and(|other| other.key != *to) {
        return wrong(format!("{name} leads to pages of another kind"));
    }
    for ask in from.only.as_ref().map(|only| only.asks()).unwrap_or_default() {
        let property = find(&ask.property)?;
        match &ask.choice {
            Some(id) if !property.choices.iter().any(|one| one.id == *id && !one.removed) => {
                return wrong(format!(
                    "{} has no choice with the id `{}`",
                    short(property.called()),
                    short(id)
                ));
            }
            Some(_) => {}
            None => can_ask(property, ask.test, &ask.value).map_err(Unread::Wrong)?,
        }
    }
    let Some(field) = from.field.as_deref().filter(|_| from.how != AddUp::Count) else {
        return if from.how == AddUp::Count {
            Ok((FieldKind::Number, None))
        } else {
            wrong("it does not say which property of these pages is added up".into())
        };
    };
    let field = find(field)?;
    let name = short(field.called());
    match (kind_of(field), from.how) {
        (Some(FieldKind::Number), _) => Ok((FieldKind::Number, field.unit.clone())),
        (Some(kind @ (FieldKind::Date | FieldKind::DateTime)), AddUp::Smallest | AddUp::Largest) => {
            Ok((kind, None))
        }
        (_, AddUp::Smallest | AddUp::Largest) => {
            wrong(format!("{name} is no number and no day, so none of them is the first or the last"))
        }
        _ => wrong(format!("{name} is no number, so nothing can be added")),
    }
}

fn settled_check(check: &KindCheck, now: &[Property]) -> Result<KindCheck, String> {
    let formula = Formula::read(&check.holds, now)?;
    if formula.kind() != FieldKind::Check {
        return Err("a check gives yes or no, such as Ends > Begins".into());
    }
    let is_from_others = |id: &str| {
        let all = named_through([id], now);
        now.iter().any(|one| one.from.is_some() && all.contains(&one.id))
    };
    if let Some(named) = formula.uses().into_iter().find(|id| is_from_others(id)) {
        let name = now.iter().find(|one| one.id == named).map_or(named, Property::called);
        return Err(format!(
            "{} is added up from other pages, and a check asks only what its own page says, or a write to one page could \
             break another: let a rule wait for it instead",
            short(name)
        ));
    }
    Ok(KindCheck { holds: formula.stored(), ..check.clone() })
}

/// A property of a kind.
type Node<'a> = (&'a Key, &'a str);

/// The properties that this one is worked out from, by what is stored.
fn needs<'a>((key, id): Node<'a>, kinds: &[KindOf<'a>]) -> Vec<(Key, String)> {
    let kind = kinds.iter().find(|one| one.key == key);
    let property = kind.and_then(|kind| kind.properties.iter().find(|one| one.id == id && !one.removed));
    let Some(property) = property else { return Vec::new() };
    if let Some(from) = &property.from {
        let asked = from.only.as_ref().map(|only| only.asks()).unwrap_or_default();
        let asked = asked.into_iter().map(|ask| &ask.property);
        return from.field.iter().chain(asked).map(|id| (from.kind.key.clone(), id.clone())).collect();
    }
    let ids = property.formula.as_deref().map(reading::ids_in).unwrap_or_default();
    ids.into_iter().map(|id| (key.clone(), id)).collect()
}

/// A circle that leads from this kind through others and back, or nothing.
fn circle_through(kind: KindOf<'_>, others: &[KindOf<'_>]) -> Option<String> {
    let kinds: Vec<KindOf<'_>> = std::iter::once(kind).chain(others.iter().copied()).collect();
    // From each property of this kind, everything that it needs. Only what comes back to it is a circle of this write.
    for start in kind.properties.iter().filter(|one| !one.removed && one.is_worked_out()) {
        let start = (kind.key.clone(), start.id.clone());
        let mut from: BTreeMap<(Key, String), (Key, String)> = BTreeMap::new();
        let mut left = vec![start.clone()];
        while let Some(node) = left.pop() {
            for next in needs((&node.0, &node.1), &kinds) {
                if next == start {
                    let mut path = vec![&node];
                    while let Some(before) = path.last().and_then(|last| from.get(*last)) {
                        path.push(before);
                    }
                    path.reverse();
                    let path: Vec<Node<'_>> = path.into_iter().map(|(key, id)| (key, id.as_str())).collect();
                    return Some(in_a_circle(&path, kind, others));
                }
                if !from.contains_key(&next) {
                    from.insert(next.clone(), node.clone());
                    left.push(next);
                }
            }
        }
    }
    None
}

/// The properties of a kind by their names, and those of others with the name of their kind.
fn in_a_circle(path: &[Node<'_>], kind: KindOf<'_>, others: &[KindOf<'_>]) -> String {
    let name = |(key, id): Node<'_>| {
        let of = std::iter::once(&kind).chain(others).find(|one| one.key == key);
        let property = of.and_then(|of| of.properties.iter().find(|one| one.id == id));
        let name = short(property.map_or(id, Property::called));
        match of.filter(|of| of.key != kind.key) {
            Some(of) => format!("{name} of {}", short(of.called)),
            None => name,
        }
    };
    super::circle_in_words(&path.iter().map(|node| name(*node)).collect::<Vec<_>>())
}

/// A stored formula with the names of now. One that nobody can read any more stays as it is.
#[must_use]
pub fn formula_in_words(stored: &str, properties: &[Property]) -> String {
    Formula::read(stored, properties)
        .map_or_else(|_| stored.to_owned(), |formula| formula.in_words(properties))
}

/// What is added up, for people. `called` and `properties` are those of the kind whose pages lead here.
#[must_use]
pub fn added_in_words(from: &FromPages, called: &str, properties: &[Property]) -> String {
    let name = |id: &str| {
        let found = properties.iter().find(|one| one.id == id);
        found.map_or_else(|| "something that is gone".into(), |one| short(one.called()))
    };
    let (kind, through) = (short(called), name(&from.through));
    let of = from.field.as_deref().map(name).unwrap_or_default();
    let what = match from.how {
        AddUp::Count => format!("how many {kind} pages lead here in {through}"),
        AddUp::Sum => format!("the sum of {of} of each {kind} that leads here in {through}"),
        AddUp::Average => format!("the average {of} of each {kind} that leads here in {through}"),
        AddUp::Smallest => format!("the smallest {of} of each {kind} that leads here in {through}"),
        AddUp::Largest => format!("the largest {of} of each {kind} that leads here in {through}"),
    };
    if from.only.is_some() { format!("{what}, but not of all of them") } else { what }
}

#[cfg(test)]
mod tests;
