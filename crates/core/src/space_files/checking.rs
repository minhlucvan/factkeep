//! What a change in the app is asked too, for all kinds of a folder together, and with the line.

use std::collections::BTreeMap;

use factkeep_contract::{Collection, Key, KindRule, Property, Sentence, Then};

use super::closed::{is_closed_sum, is_for_closed, is_mark};
use super::reading::{Place, problem_at};
use super::{FileProblem, KindFiles, whole};
use crate::formula::{KindOf, settled_anew};
use crate::kind_rules::kind_rule_problem;
use crate::plain::short;

/// What to store of these kinds, after all rules for a kind were asked. `read` is what [`read_kinds`](super::read_kinds)
/// gave, `stands` has all kinds as they are stored now, and `called` says what people call a kind.
///
/// Several kinds can change together, such as one with another unit and one that adds it up. What is closed to the reader is
/// no fault here, and only whoever sees all can say whether it still fits.
///
/// # Errors
///
/// Says what does not fit, with the file, and with the line if there is one.
pub fn checked_kinds(
    read: BTreeMap<Key, Collection>,
    files: &BTreeMap<Key, KindFiles>,
    stands: &BTreeMap<Key, Collection>,
    called: impl Fn(&Key) -> String,
) -> Result<BTreeMap<Key, Collection>, FileProblem> {
    let changed: Vec<Key> =
        read.iter().filter(|(key, one)| stands.get(*key) != Some(one)).map(|(key, _)| key.clone()).collect();
    let keys: Vec<Key> = read.keys().cloned().collect();
    let mut now = stands.clone();
    now.extend(read);
    let names: BTreeMap<Key, String> = now.keys().map(|key| (key.clone(), called(key))).collect();
    let settle = |key: &Key, now: &BTreeMap<Key, Collection>| settled_one(key, files, stands, now, &names);
    // One can wait for another one: a sum of a formula has a type only when the formula has one.
    let mut open = changed.clone();
    while !open.is_empty() {
        let before = open.len();
        let mut wrong = None;
        let mut waits = Vec::new();
        for key in open {
            match settle(&key, &now) {
                Ok(one) => drop(now.insert(key, one)),
                Err(problem) => {
                    wrong.get_or_insert(problem);
                    waits.push(key);
                }
            }
        }
        if let Some(wrong) = wrong.filter(|_| waits.len() == before) {
            return Err(wrong);
        }
        open = waits;
    }
    // Now that all of them stand, a circle through two of them is seen too.
    for key in &changed {
        let one = settle(key, &now)?;
        now.insert(key.clone(), one);
    }
    Ok(keys.into_iter().filter_map(|key| now.remove_entry(&key)).collect())
}

fn settled_one(
    key: &Key,
    files: &BTreeMap<Key, KindFiles>,
    stands: &BTreeMap<Key, Collection>,
    now: &BTreeMap<Key, Collection>,
    names: &BTreeMap<Key, String>,
) -> Result<Collection, FileProblem> {
    let (nothing, no_files) = (Collection::default(), KindFiles::default());
    let mut one = now.get(key).unwrap_or(&nothing).clone();
    let files = files.get(key).unwrap_or(&no_files);
    let wrong = |one: &Collection, why: String| {
        let (file, place) = about(one, &why);
        problem_at(key, files, file, place, why)
    };
    if let Some(why) = without_closed(&one).clash().or_else(|| one.kind.problem()) {
        return Err(wrong(&one, why));
    }
    let old = stands.get(key).unwrap_or(&nothing);
    let others: Vec<(&Key, &Collection, Vec<Property>)> = now
        .iter()
        .filter(|(other, _)| *other != key)
        .map(|(key, one)| (key, one, whole(key, &one.properties)))
        .collect();
    let others: Vec<KindOf<'_>> = others
        .iter()
        .map(|(key, one, properties)| KindOf {
            key,
            called: called(names, key),
            properties,
            checks: &one.kind.checks,
        })
        .collect();
    let (before, has) = (open_part(key, old), open_part(key, &one));
    let of = |properties, all| {
        let all: &Collection = all;
        KindOf { key, called: called(names, key), properties, checks: &all.kind.checks }
    };
    let settled = settled_anew(of(&before, old), of(&has, &one), &others).map_err(|why| wrong(&one, why))?;
    if let Some(settled) = settled {
        for property in one.properties.iter_mut().filter(|one| !is_closed_sum(one)) {
            if let Some(settled) = settled.properties.iter().find(|other| other.id == property.id) {
                property.clone_from(settled);
            }
        }
        one.kind.checks = settled.checks;
    }
    let has = whole(key, &one.properties);
    for (at, sentence) in one.kind.does.iter().enumerate() {
        let Some(rule) = asked(sentence) else { continue };
        if let Some(why) = kind_rule_problem(&rule, &has) {
            let why = format!("“{}”: {why}", short(&sentence.words));
            return Err(problem_at(key, files, KindFiles::RULES, Place::Nth("rule", at, "when"), why));
        }
    }
    one.format = one.format.max(one.needs());
    Ok(one)
}

/// The kind without what is closed. A mark is no address of a kind, and only whoever sees all can say whether it fits.
fn without_closed(one: &Collection) -> Collection {
    let mut one = one.clone();
    for property in &mut one.properties {
        property.from.take_if(|from| is_mark(&from.kind.key));
        property.to.take_if(|to| is_mark(&to.key));
    }
    one
}

/// All that the pages have. A sum that is closed is only a value here, with the type and the unit that are stored.
fn open_part(key: &Key, one: &Collection) -> Vec<Property> {
    let mut all = whole(key, &one.properties);
    all.iter_mut().filter(|one| is_closed_sum(one)).for_each(|one| one.from = None);
    all
}

/// The rule of a sentence, without somebody who is closed.
fn asked(one: &Sentence) -> Option<KindRule> {
    let mut rule = one.rule.clone()?;
    if is_for_closed(one) {
        let (Then::Task { words, .. } | Then::Tell { words, .. }) = rule.then;
        rule.then = Then::Task { words, whom: None };
    }
    Some(rule)
}

/// What a sentence about a kind names first, so that a person finds it in the file.
fn about<'a>(one: &'a Collection, why: &str) -> (&'static str, Place<'a>) {
    let check = one
        .kind
        .checks
        .iter()
        .position(|check| why.starts_with(&format!("the check “{}”", short(&check.words))));
    if let Some(at) = check {
        return (KindFiles::RULES, Place::Nth("check", at, "holds"));
    }
    let live = || one.properties.iter().filter(|one| !one.removed);
    let begins = |one: &&Property| why.starts_with(&format!("{}: ", short(one.called())));
    let named = |one: &&Property| why.contains(&format!("`{}`", one.field));
    match live().find(begins).or_else(|| live().find(named)) {
        Some(property) => (KindFiles::KIND, Place::Property(&property.field, "field")),
        None => (KindFiles::KIND, Place::Nowhere),
    }
}

fn called<'a>(names: &'a BTreeMap<Key, String>, key: &'a Key) -> &'a str {
    names.get(key).map_or(key.as_str(), String::as_str)
}
