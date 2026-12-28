//! The map of a space: what is there, how much of it a person approved, and which rules hold. It never grows with the
//! space, so an agent can read it before anything else.
//!
//! Nothing here is made up. The line about a place is the first sentence of its own page, and a place without one is
//! told as that, so that someone writes it.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{Artifact, At, Body, Key, Mandate, Record, Store, Timestamp, Version};
use factkeep_review::{
    Field, FieldValue, HOW_WE_WORK, Holds, covers_in_words, fields, first_sentence, holds_now, in_one_line,
    is_rule_for,
};
use factkeep_team::shapes::MandateLine;
use pollster::block_on;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::caller::Caller;
use crate::index::{Known, Line};
use crate::listing::known;
use crate::refused::Refused;

/// How many places a map names.
const PLACES: usize = 40;
/// How many rules it names.
const RULES: usize = 20;
/// How many mandates it names.
const MANDATES: usize = 3;
/// How many types it names.
const TYPES: usize = 20;
/// The longest title or word that it shows, in letters.
const LONGEST: usize = 80;

/// Which part of the space to show.
#[derive(Default, Deserialize, JsonSchema, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct MapAsk {
    /// Only this place. Without it, the whole space.
    #[serde(rename = "in")]
    pub(crate) place: Option<Key>,
}

/// What is in a space or in one place of it.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Map {
    #[serde(flatten)]
    counts: Counts,
    /// What stands directly below, by name.
    places: Vec<PlaceOnMap>,
    /// How many more places there are.
    more_places: usize,
    /// The words that pages have as their `type`, with how many have each, the most first.
    types: Vec<TypeOnMap>,
    /// The approved rules that hold here today. The nearest place comes first.
    rules: Vec<RuleOnMap>,
    /// How many more rules hold here.
    more_rules: usize,
    /// The mandates by which changes here can count without a person, at most three. The nearest place comes first.
    mandates: Vec<MandateOnMap>,
    /// How many more there are.
    more_mandates: usize,
    /// How to see what is left out, if something is.
    #[serde(skip_serializing_if = "Option::is_none")]
    how_to_see_more: Option<&'static str>,
}

/// A mandate that is given, not paused and not over. Its limits do not stand here.
#[derive(JsonSchema, Serialize)]
struct MandateOnMap {
    key: Key,
    /// Whose changes it is about, and where.
    covers: String,
}

/// How much there is, and how far it can be trusted.
#[derive(Clone, Copy, Default, JsonSchema, Serialize)]
struct Counts {
    /// How many pages there are.
    pages: usize,
    /// How many of them have a version that a person approved.
    approved: usize,
    /// How many of the approved ones have a newer version that nobody approved.
    newer_waits: usize,
    /// How many pages rest on something that has changed since.
    stale: usize,
}

/// A place on the map.
#[derive(JsonSchema, Serialize)]
struct PlaceOnMap {
    key: Key,
    /// The first sentence of its own page.
    about: Option<String>,
    /// Whether nobody wrote what this place is for.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    says_nothing: bool,
    /// Whether nobody approved the words in `about`.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    about_is_open: bool,
    #[serde(flatten)]
    counts: Counts,
}

/// A type on the map.
#[derive(JsonSchema, Serialize)]
struct TypeOnMap {
    name: String,
    pages: usize,
}

/// A rule that holds.
#[derive(JsonSchema, Serialize)]
pub(crate) struct RuleOnMap {
    pub(crate) key: Key,
    /// The version that a person approved.
    version: Version,
    title: String,
    /// Its first sentence. Read the whole of it before you go by it.
    about: Option<String>,
    /// Whether a newer version waits for a yes. Until then, this one holds.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    newer_waits: bool,
    /// Whether something that it rests on has changed.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    stale: bool,
    /// For whom it is, in its own words, if that is not everyone here.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    only_for: Vec<String>,
    /// The property `from` or `until` that is no day, so that nobody can say whether the rule still holds.
    #[serde(skip_serializing_if = "Option::is_none")]
    unclear: Option<&'static str>,
}

impl Counts {
    fn add(&mut self, line: &Line) {
        self.pages += 1;
        self.approved += usize::from(line.yes.is_some());
        self.newer_waits += usize::from(newer_waits(line));
        self.stale += usize::from(line.has_moved);
    }
}

/// Whether a person approved the newest version.
fn is_approved(line: &Line) -> bool {
    line.yes.as_ref().is_some_and(|yes| yes.version == line.version)
}

/// Whether someone still has to say something about the newest version, after a yes to an earlier one.
fn newer_waits(line: &Line) -> bool {
    line.yes.is_some() && !is_approved(line) && !line.is_refused
}

/// Draws the map as of now.
pub(crate) fn map(caller: &Caller, ask: &MapAsk, now: Timestamp) -> Result<Map, Refused> {
    let known = known(caller)?;
    let place = ask.place.as_ref();
    let start = place.map_or(0, |place| place.as_str().len() + 1);
    let (mut counts, mut found) = (Counts::default(), BTreeMap::<&str, Counts>::new());
    let mut types = BTreeMap::<&str, usize>::new();
    for (key, line) in known.pages.iter().filter(|(key, _)| place.is_none_or(|place| key.is_within(place))) {
        counts.add(line);
        if let Some(name) = type_of(&line.fields) {
            *types.entry(name).or_default() += 1;
        }
        if let Some(rest) = key.as_str().get(start..) {
            let end = rest.find('/').map_or(key.as_str().len(), |end| start + end);
            found.entry(&key.as_str()[..end]).or_default().add(line);
        }
    }
    if let Some(place) = place.filter(|_| counts.pages == 0) {
        return Err(Refused::not_found(format!(
            "there is nothing in `{place}`: ask for the map without a place"
        )));
    }
    let more_places = found.len().saturating_sub(PLACES);
    let places = places(caller, &known, found.into_iter().take(PLACES))?;
    let (rules, more_rules) = rules(caller, &known, place, now, |_| true)?;
    let mut types: Vec<_> = types.into_iter().collect();
    types.sort_by_key(|(_, pages)| Reverse(*pages));
    let is_more = more_places > 0 || more_rules > 0;
    let (mandates, more_mandates) = mandates(caller, place)?;
    Ok(Map {
        counts,
        places,
        more_places,
        types: types.into_iter().take(TYPES).map(|(name, pages)| TypeOnMap { name: short(name), pages }).collect(),
        rules,
        more_rules,
        mandates,
        more_mandates,
        how_to_see_more: is_more.then_some(
            "ask for the map of one place, or list all with `find` and a `scope`, or with `GET /v1/pages?in=PLACE`",
        ),
    })
}

/// Those by which a change can count now. One that is stopped, over or unreadable holds all that stands inside it. One
/// that nobody can read could be about anything, so it holds those around it too, with all that is in them.
fn working(all: Vec<MandateLine>) -> impl Iterator<Item = MandateLine> {
    let mut held = BTreeSet::new();
    for line in all.iter().filter(|line| line.approved.is_some()) {
        if line.problem.is_some() {
            held.extend(line.around.iter().cloned());
        }
        if line.problem.is_some() || line.paused.is_some() || line.over || line.without_giver.is_some() {
            held.insert(line.mandate.clone());
        }
    }
    let works = move |line: &MandateLine| {
        line.approved.is_some()
            && !held.contains(&line.mandate)
            && !line.around.iter().any(|key| held.contains(key))
    };
    all.into_iter().filter(works)
}

/// The mandates about this place, about one above it or about one in it.
fn mandates(caller: &Caller, place: Option<&Key>) -> Result<(Vec<MandateOnMap>, usize), Refused> {
    let all = block_on(caller.workspace.team.mandates(&caller.who))?.mandates;
    let mut found: Vec<_> = working(all)
        .filter_map(|line| Some((line.mandate, line.says?)))
        .filter(|(_, says)| match (&says.covers.scope, place) {
            (Some(scope), Some(place)) => place.is_within(scope) || scope.is_within(place),
            _ => true,
        })
        .collect();
    let depth = |says: &Mandate| says.covers.scope.as_ref().map_or(0, |scope| scope.as_str().len());
    // What is only about a part of the place comes after what is about all of it.
    let is_part = |says: &Mandate| {
        says.covers.scope.as_ref().is_some_and(|scope| place.is_none_or(|place| !place.is_within(scope)))
    };
    found.sort_by_key(|(_, says)| (is_part(says), Reverse(depth(says))));
    let more = found.len().saturating_sub(MANDATES);
    let first = found.into_iter().take(MANDATES);
    let one = |(key, says): (Key, Mandate)| MandateOnMap {
        key,
        covers: short(&in_one_line(&covers_in_words(&says))),
    };
    Ok((first.map(one).collect(), more))
}

/// The first places, each with what its own page says.
fn places<'a>(
    caller: &Caller,
    known: &Known,
    found: impl Iterator<Item = (&'a str, Counts)>,
) -> Result<Vec<PlaceOnMap>, Refused> {
    let found: Vec<(Key, Counts)> =
        found.filter_map(|(name, counts)| Some((Key::parse(name).ok()?, counts))).collect();
    let keys: Vec<Key> = found.iter().map(|(key, _)| key.clone()).collect();
    // The texts of the same moment as the counts.
    let records = block_on(caller.workspace.store.get_many(&keys, At::Commit(known.upto)))?;
    let place = |((key, counts), record): ((Key, Counts), Option<Record>)| {
        // Only what a list shows says something here, and nothing that is in the trash.
        let line = known.pages.get(&key);
        let about = line.and(record).and_then(|record| first_sentence(&text_of(&record)));
        let is_approved = line.is_some_and(is_approved);
        PlaceOnMap {
            says_nothing: about.is_none(),
            about_is_open: about.is_some() && !is_approved,
            key,
            about,
            counts,
        }
    };
    Ok(found.into_iter().zip(records).map(place).collect())
}

/// The same rules for whoever begins with work in a place, apart from those that they have already.
pub(crate) fn rules_for(
    caller: &Caller,
    place: Option<&Key>,
    now: Timestamp,
    is_wanted: impl Fn(&Key) -> bool,
) -> Result<(Vec<RuleOnMap>, usize), Refused> {
    rules(caller, &*known(caller)?, place, now, is_wanted)
}

/// The first rules that hold for a place on this day, and how many more there are. Only an approved version counts, with
/// the words and the properties that it had when a person approved it.
fn rules(
    caller: &Caller,
    known: &Known,
    place: Option<&Key>,
    now: Timestamp,
    is_wanted: impl Fn(&Key) -> bool,
) -> Result<(Vec<RuleOnMap>, usize), Refused> {
    let today = &now.to_string()[..10];
    let store = &caller.workspace.store;
    // Whoever puts a rule into the trash only suggests that. It holds until a person says yes to it.
    let all = known.pages.iter().chain(&known.trash);
    let rules = all.filter(|(key, _)| is_rule_for(key, place) && is_wanted(key));
    let mut approved: Vec<_> =
        rules.filter_map(|(key, line)| Some((key, line, line.yes.as_ref()?.version))).collect();
    // The nearest page about how work is done, up to that of the space, and then the handbook.
    let depth = |key: &Key| key.as_str().matches('/').count();
    let is_near = |key: &Key| key.as_str().rsplit('/').next() == Some(HOW_WE_WORK);
    approved.sort_by_key(|(key, ..)| (!is_near(key), Reverse(if is_near(key) { depth(key) } else { 0 })));
    // For most rules, the newest version is the approved one, and the list knows its properties.
    let older: Vec<Key> = approved
        .iter()
        .filter(|(_, line, version)| line.version != *version)
        .map(|(key, ..)| (*key).clone())
        .collect();
    let (mut texts, mut older_ones) = (BTreeMap::new(), BTreeMap::new());
    for (key, versions) in older.iter().zip(block_on(store.history(&older, At::Commit(known.upto)))?) {
        let version = approved.iter().find(|(one, ..)| *one == key).map(|(.., version)| *version);
        if let Some(record) = versions.iter().find(|record| Some(record.version) == version) {
            older_ones.insert(key.clone(), Artifact::read(&record.fact).and_then(Result::ok));
            texts.insert(key.clone(), text_of(record));
        }
    }
    let is_place = |key: &Key| {
        let from_here = known.pages.range(key.clone()..).map(|(key, _)| key);
        from_here.take_while(|one| one.as_str().starts_with(key.as_str())).any(|one| one.is_within(key))
    };
    let mut holding = Vec::new();
    for (key, line, version) in approved {
        let older = older_ones.get(key).and_then(Option::as_ref);
        // A person said that it goes, and someone else took it out again.
        if older.map_or(line.trashed, |older| older.trashed) {
            continue;
        }
        let own = texts.get(key).map(|text| fields(text));
        let (only_for, unclear, for_all) =
            match holds_now(own.as_deref().unwrap_or(&line.fields), place, today, is_place) {
                Holds::Yes { only_for, for_all } => (only_for, None, for_all),
                Holds::Unclear(name) => (Vec::new(), Some(name), true),
                Holds::Elsewhere | Holds::NotYet | Holds::Ended => continue,
            };
        // What is only for some comes before what is for everyone, because whoever it is for misses it more easily.
        let place = (!is_near(key), for_all);
        holding.push((
            place,
            RuleOnMap {
                key: key.clone(),
                version,
                title: short(older.map_or(&line.title, |older| &older.title)),
                about: None,
                newer_waits: newer_waits(line),
                stale: line.has_moved,
                only_for: only_for.iter().map(|word| short(word)).collect(),
                unclear,
            },
        ));
    }
    holding.sort_by_key(|(place, _)| *place);
    let mut holding: Vec<RuleOnMap> = holding.into_iter().map(|(_, rule)| rule).collect();
    let more = holding.len().saturating_sub(RULES);
    holding.truncate(RULES);
    let plain: Vec<Key> =
        holding.iter().filter(|rule| !texts.contains_key(&rule.key)).map(|rule| rule.key.clone()).collect();
    let records = block_on(store.get_many(&plain, At::Commit(known.upto)))?;
    texts.extend(plain.into_iter().zip(records).filter_map(|(key, record)| Some((key, text_of(&record?)))));
    for rule in &mut holding {
        rule.about = texts.get(&rule.key).and_then(|text| first_sentence(text));
    }
    Ok((holding, more))
}

/// The word that a page has as its type.
fn type_of(fields: &[Field]) -> Option<&str> {
    let held = fields.iter().find(|field| field.name == "type").map(|field| &field.held);
    match held {
        Some(FieldValue::One(name)) if !name.trim().is_empty() => Some(name.trim()),
        _ => None,
    }
}

fn text_of(record: &Record) -> String {
    match Artifact::read(&record.fact) {
        Some(Ok(Artifact { body: Body::Markdown(text), .. })) => text,
        _ => String::new(),
    }
}

fn short(words: &str) -> String {
    if words.chars().count() <= LONGEST {
        return words.to_owned();
    }
    words.chars().take(LONGEST - 1).chain(['…']).collect()
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    /// The names of those that work. `a/b` stands inside `a`.
    fn names(all: &[(&str, Value)]) -> Vec<String> {
        let line = |(name, more): &(&str, Value)| {
            let above = name.match_indices('/').map(|(end, _)| format!("mandates/{}", &name[..end]));
            let around: Vec<_> = above.rev().collect();
            let mut line = json!({
                "mandate": format!("mandates/{name}"), "approved": 1, "around": around,
                "today": 0, "accepted": 0, "stopped": 0, "corrected": 0, "of_last": 0,
            });
            line.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
            serde_json::from_value(line).unwrap()
        };
        let works = working(all.iter().map(line).collect());
        works.map(|line| line.mandate.as_str()["mandates/".len()..].to_owned()).collect()
    }

    #[test]
    fn one_that_stopped_holds_what_is_inside_it() {
        let paused = json!({"paused": {"at": "2026-01-01T00:00:00Z", "why": "too much"}});
        for stopped in [paused, json!({"over": true}), json!({"problem": "it cannot be read"})] {
            let all = [("a", stopped.clone()), ("a/b", json!({})), ("a/b/c", json!({})), ("d", json!({}))];
            assert_eq!(names(&all), ["d"], "{stopped}");
        }
        // One without a yes says nothing about others.
        let open = json!({"approved": null, "problem": "it cannot be read"});
        assert_eq!(names(&[("a", open), ("a/b", json!({}))]), ["a/b"]);
    }

    #[test]
    fn an_inner_one_holds_those_around_it_only_if_nobody_can_read_it() {
        let with =
            |inner: Value| names(&[("a", json!({})), ("a/b", inner), ("a/c", json!({})), ("d", json!({}))]);
        assert_eq!(with(json!({"over": true})), ["a", "a/c", "d"]);
        assert_eq!(with(json!({"problem": "it cannot be read"})), ["d"]);
        assert_eq!(with(json!({"held": [{"text": "It covers less."}]})), ["a", "a/b", "a/c", "d"]);
    }
}
