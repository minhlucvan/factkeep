//! How everything in a space hangs together: its things, and the lines between them.
//!
//! What this reader may not see is taken out in one place, [`Told::see`], before any line is chosen.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{Artifact, At, FactId, Key, Mandate, Record, Status, Version};
use factkeep_review::{Leads, link_as_written, stale_through, value_in_words};
use factkeep_team::shapes::{Stands, StandsAs, Stood};
use pollster::block_on;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::api::lists::Part;
use crate::caller::Caller;
use crate::faces::Collections;
use crate::index::{Known, Line as PageLine, Ties, Value, writer};
use crate::listing::{asked, known};
use crate::refused::Refused;

/// How many things one answer has. The browser is the limit: it lays these out in under three seconds.
const MOST: usize = 2_000;
/// Of how many values all versions are read at once.
const FEW: usize = 50;

/// Which part of the space to show.
#[derive(Default, Deserialize, JsonSchema, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct GraphAsk {
    /// Only this place, with what its things are tied to elsewhere. Without it, the whole space.
    #[serde(rename = "in")]
    place: Option<Key>,
}

/// The things of a space or of one place of it, and the lines between them. If there are more than fit, there are none, and
/// `complete` says so: ask for one place then.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Graph {
    things: Vec<Thing>,
    lines: Vec<Line>,
    /// How many things there are. If none are given, values that turned out wrong count too.
    total: usize,
}

/// A page, a value or a mandate, or a task, an agent or a person that made or approved one.
#[derive(JsonSchema, Serialize)]
struct Thing {
    key: Key,
    /// What it is, wherever it stands. A person or an agent without a page has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<FactId>,
    /// The newest version, which `standing` is about. A yes goes to this one.
    #[serde(skip_serializing_if = "Option::is_none")]
    version: Option<Version>,
    title: String,
    kind: Kind,
    /// The first part of its key.
    place: String,
    /// The sign that somebody chose for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    icon: Option<String>,
    /// How it stands. Tasks, and whoever has no page, do not say it.
    #[serde(skip_serializing_if = "Option::is_none")]
    standing: Option<StandsAs>,
    /// Whether something below it, at any level, has a newer version than what rests on it knows. That says nothing about
    /// `standing`.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    out_of_date: bool,
    /// The value that counts, cut if it is long. Only a value has it, and not if none counts yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    value: Option<String>,
    /// The value that waits for a person.
    #[serde(skip_serializing_if = "Option::is_none")]
    waits_value: Option<String>,
}

/// What a thing is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Page,
    Value,
    Task,
    Agent,
    Person,
    Mandate,
}

/// That one thing hangs together with another one.
#[derive(Debug, PartialEq, Eq, JsonSchema, Serialize)]
struct Line {
    /// The place of a thing in `things`, from 0.
    from: usize,
    /// The place of the other one.
    to: usize,
    kind: Tie,
    /// Whether `from` holds an older version of `to` than the newest.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    behind: bool,
}

/// What `from` has to do with `to`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, JsonSchema, Serialize)]
#[serde(rename_all = "snake_case")]
enum Tie {
    /// It rests on it.
    Rests,
    /// It has a link to it.
    Links,
    /// It was made by it, or in it. Who made a task is whoever worked on it last.
    Made,
    /// It was approved by it.
    Approved,
}

/// Lines by their ends and kind, each with whether it is behind.
type Lines = BTreeMap<(Key, Key, Tie), bool>;

/// All that is known of a space before anything is chosen.
struct Told {
    /// Everything that can be in the answer.
    things: BTreeMap<Key, Kind>,
    lines: Lines,
}

impl Told {
    fn new(known: &Known, values: &[Value], ties: &Ties, stands: &Stands) -> Self {
        let mut told = Self { things: BTreeMap::new(), lines: BTreeMap::new() };
        let pages = known.pages.iter().map(|(key, line)| (key.clone(), kind(key, line)));
        told.things.extend(pages.chain(values.iter().map(|value| (value.key.clone(), Kind::Value))));
        told.tie_what_rests(ties);
        told.tie_links(known, ties);
        for (key, line) in &known.pages {
            told.tie_name(key, line_writer(line).as_ref(), Tie::Made, known);
        }
        for value in values {
            told.tie_name(&value.key, value.by.as_ref(), Tie::Made, known);
        }
        for (key, stood) in &stands.things {
            told.tie_stood(key, stood, stands, known);
        }
        told
    }

    fn tie(&mut self, from: &Key, to: &Key, kind: Tie, is_behind: bool) {
        if from != to {
            *self.lines.entry((from.clone(), to.clone(), kind)).or_default() |= is_behind;
        }
    }

    fn tie_what_rests(&mut self, ties: &Ties) {
        for rests in &ties.rests {
            let ends = (ties.keys.get(&rests.thing), rests.source.and_then(|source| ties.keys.get(&source)));
            if let (Some(from), Some(to)) = ends {
                self.tie(from, to, Tie::Rests, rests.is_behind);
            }
        }
    }

    /// A link leads where the page itself says that it leads.
    fn tie_links(&mut self, known: &Known, ties: &Ties) {
        let mut froms = None;
        for (thing, written) in &ties.links {
            let Some((key, line)) = ties.keys.get(thing).and_then(|key| known.pages.get_key_value(key))
            else {
                continue;
            };
            let Some(link) = link_as_written(written) else { continue };
            // The links of one page come one after the other.
            if froms.as_ref().is_none_or(|(of, _)| of != thing) {
                froms = Some((*thing, line.froms()));
            }
            let from = froms.as_ref().map_or(&[][..], |(_, froms)| froms);
            if let Leads::To(to) = known.leads(&link, from) {
                self.tie(key, to, Tie::Links, false);
            }
        }
    }

    /// Ties something to an agent or a person, who comes into the graph by that.
    fn tie_name(&mut self, key: &Key, name: Option<&Key>, tie: Tie, known: &Known) {
        let Some(name) = name.filter(|name| !known.trash.contains_key(*name)) else { return };
        let kind = if name.as_str().starts_with("agents/") { Kind::Agent } else { Kind::Person };
        self.things.entry(name.clone()).or_insert(kind);
        self.tie(key, name, tie, false);
    }

    fn tie_stood(&mut self, key: &Key, stood: &Stood, stands: &Stands, known: &Known) {
        if let Some(by) = stood.by.as_deref().and_then(|by| Key::parse(by).ok()) {
            if Mandate::is_place(&by) {
                self.tie(key, &by, Tie::Approved, false);
            } else {
                self.tie_name(key, Some(&by), Tie::Approved, known);
            }
        }
        let Some((task, gave)) = stood.task.as_ref().and_then(|task| stands.tasks.get_key_value(task)) else {
            return;
        };
        self.things.insert(task.clone(), Kind::Task);
        self.tie(key, task, Tie::Made, false);
        self.tie_name(task, writer(gave.by.as_deref().into_iter()).as_ref(), Tie::Made, known);
    }

    /// The one gate: leaves only what this reader may see, and only lines between that.
    fn see(&mut self, may_see: impl Fn(&Key) -> bool) {
        self.things.retain(|key, _| may_see(key));
        let things = &self.things;
        self.lines.retain(|(from, to, _), _| things.contains_key(from) && things.contains_key(to));
    }

    /// Chooses what stands in this place, and what that is tied to elsewhere. Never a part of the place itself.
    fn choose(&self, place: Option<&Key>, most: usize) -> Chosen {
        let is_here = |key: &Key| place.is_none_or(|place| key.is_within(place));
        let here: BTreeSet<&Key> = self.things.keys().filter(|key| is_here(key)).collect();
        if here.len() > most {
            return Chosen { keys: BTreeSet::new(), total: here.len(), is_whole: false };
        }
        let tied = self.lines.keys().filter(|(from, to, _)| here.contains(from) || here.contains(to));
        let all: BTreeSet<&Key> = tied.flat_map(|(from, to, _)| [from, to]).chain(here.clone()).collect();
        let is_whole = all.len() <= most;
        let keys: BTreeSet<Key> = if is_whole { all } else { here }.into_iter().cloned().collect();
        Chosen { total: keys.len(), keys, is_whole }
    }
}

/// Takes out what came along only with things that were left out since, first the tasks and then who worked on them.
/// `is_own` says what stands in the graph by itself.
fn without_loose_ends(
    keys: &mut BTreeSet<Key>,
    told: &Told,
    is_here: impl Fn(&Key) -> bool,
    is_own: impl Fn(&Key) -> bool,
) {
    for _ in 0..2 {
        let is_line = |from, to| keys.contains(from) && keys.contains(to) && (is_here(from) || is_here(to));
        let lines = told.lines.keys().filter(|(from, to, _)| is_line(from, to));
        // Who worked on a task does not keep it.
        let ends = lines.flat_map(|(from, to, _)| {
            let from = Some(from).filter(|from| told.things.get(*from) != Some(&Kind::Task));
            from.into_iter().chain([to])
        });
        let tied: BTreeSet<Key> = ends.cloned().collect();
        keys.retain(|key| tied.contains(key) || is_here(key) && is_own(key));
    }
}

struct Chosen {
    keys: BTreeSet<Key>,
    /// How many there are, also if none were chosen.
    total: usize,
    is_whole: bool,
}

/// What people call a page like this one.
fn kind(key: &Key, line: &PageLine) -> Kind {
    let is_folder = !line.opens && !line.is_table;
    match key.as_str().split_once('/') {
        Some(("agents", name)) if !name.contains('/') => Kind::Agent,
        Some(("people", name)) if !name.contains('/') => Kind::Person,
        _ if is_folder && Mandate::is_place(key) => Kind::Mandate,
        _ => Kind::Page,
    }
}

fn line_writer(line: &PageLine) -> Option<Key> {
    writer([&line.by.agent, &line.by.person].into_iter().filter_map(|name| name.as_deref()))
}

/// Everything that rests, at any level, on something that has a newer version now.
fn out_of_date(ties: &Ties) -> BTreeSet<&Key> {
    let rests = ties.rests.iter().filter_map(|rests| Some((rests.thing, rests.source?)));
    let behind = ties.rests.iter().filter(|rests| rests.is_behind).map(|rests| rests.thing);
    stale_through(rests, behind.collect()).iter().filter_map(|thing| ties.keys.get(thing)).collect()
}

/// The things of a space or of one place, and the lines between them.
pub(crate) fn graph(caller: &Caller, ask: &GraphAsk) -> Result<Part<Graph>, Refused> {
    graph_of(caller, ask.place.as_ref(), MOST)
}

fn graph_of(caller: &Caller, place: Option<&Key>, most: usize) -> Result<Part<Graph>, Refused> {
    let is_here = |key: &Key| caller.may_see(key) && place.is_none_or(|place| key.is_within(place));
    let pages = known(caller)?.pages.keys().filter(|key| is_here(key)).count();
    // Whoever asks for too much must not make the server read all of it.
    let (known, (values, ties)) = asked(caller, |index| {
        let values = index.values()?;
        let here = pages + values.iter().filter(|value| is_here(&value.key)).count();
        let ties = if here > most { Err(here) } else { Ok(index.ties()?) };
        Ok((values, ties))
    })?;
    let bad = || known.bad(|key| crate::listing::is_listed(key) && is_here(key));
    let too_many = |total| {
        let graph = Graph { things: Vec::new(), lines: Vec::new(), total };
        Part::new(graph, None, known.upto, bad()).cut_inside()
    };
    let ties = match ties {
        Ok(ties) => ties,
        Err(total) => return Ok(too_many(total)),
    };
    let keys: Vec<Key> = known.pages.keys().chain(values.iter().map(|value| &value.key)).cloned().collect();
    let stands = block_on(caller.workspace.team.how_things_stand(&caller.who, &keys))?;
    let mut told = Told::new(&known, &values, &ties, &stands);
    told.see(|key| caller.may_see(key));
    let mut chosen = told.choose(place, most);
    if let Some(place) = place.filter(|_| chosen.total == 0) {
        return Err(factkeep_team::Error::NotFound(place.clone()).into());
    }
    if chosen.keys.is_empty() && !chosen.is_whole {
        return Ok(too_many(chosen.total));
    }
    let of_values = chosen.keys.iter().filter(|key| told.things[*key] == Kind::Value).cloned().collect();
    let mut shown = shown_values(caller, of_values, &stands, &known)?;
    // Only their records tell that these are wrong, or were pages.
    chosen.keys.retain(|key| told.things[key] != Kind::Value || shown.contains_key(key));
    without_loose_ends(&mut chosen.keys, &told, is_here, |key| {
        known.pages.contains_key(key) || shown.contains_key(key)
    });
    let above =
        Collections::above(caller, chosen.keys.iter().filter_map(|key| known.pages.get_key_value(key)))?;
    let old = out_of_date(&ties);
    let things: Vec<Thing> = chosen
        .keys
        .iter()
        .map(|key| {
            let (kind, page) = (told.things[key], known.pages.get(key));
            let value = shown.remove(key);
            let stood = stands.things.get(key);
            let name = || key.as_str().rsplit('/').next().unwrap_or_default().to_owned();
            let task = stands.tasks.get(key).map(|task| task.title.clone());
            let (id, version) = match (page, &value) {
                (Some(line), _) => (Some(line.id.clone()), Some(line.version)),
                (None, Some(value)) => (value.id.clone(), Some(value.version)),
                (None, None) => (None, None),
            };
            let (value, waits_value) = value.map_or((None, None), |value| (value.counts, value.waits));
            Thing {
                title: page.map(|line| line.title.clone()).or(task).unwrap_or_else(name),
                id,
                version: version.map(|version| stood.map_or(version, |stood| stood.version)),
                kind,
                place: key.as_str().split('/').next().unwrap_or_default().to_owned(),
                icon: page.and_then(|line| above.look(key, line).icon),
                standing: stood.map(|stood| stood.stands),
                out_of_date: old.contains(key),
                value,
                waits_value,
                key: key.clone(),
            }
        })
        .collect();
    let at: BTreeMap<&Key, usize> = things.iter().enumerate().map(|(at, thing)| (&thing.key, at)).collect();
    let is_line = |(from, to, _): &&(Key, Key, Tie)| is_here(from) || is_here(to);
    let lines =
        told.lines.iter().filter(|(ends, _)| is_line(ends)).filter_map(|((from, to, kind), behind)| {
            Some(Line { from: *at.get(from)?, to: *at.get(to)?, kind: *kind, behind: *behind })
        });
    let lines = lines.collect();
    let total = things.len();
    let part = Part::new(Graph { things, lines, total }, None, known.upto, bad());
    Ok(if chosen.is_whole { part } else { part.cut_inside() })
}

/// A value as the graph tells it.
struct Shown {
    id: Option<FactId>,
    version: Version,
    counts: Option<String>,
    waits: Option<String>,
}

/// These values in words. One that is wrong, or that was a page, is left out.
fn shown_values(
    caller: &Caller,
    keys: Vec<Key>,
    stands: &Stands,
    known: &Known,
) -> Result<BTreeMap<Key, Shown>, Refused> {
    let mut shown = BTreeMap::new();
    let mut to_read = Vec::new();
    let records = caller.store().read(&keys, At::Commit(known.upto))?;
    for (key, record) in keys.into_iter().zip(records) {
        let Some(record) = record.filter(is_value) else { continue };
        let is_plain = stands.things.get(&key).is_none_or(|stood| {
            stood.version == record.version && matches!(stood.stands, StandsAs::Approved | StandsAs::Nobody)
        });
        if is_plain {
            let counts = Some(in_words(&record));
            shown.insert(key, Shown { id: record.id, version: record.version, counts, waits: None });
        } else {
            to_read.push(key);
        }
    }
    for part in to_read.chunks(FEW) {
        let histories = caller.store().read_history(part, At::Latest)?;
        for (key, history) in part.iter().zip(histories) {
            let Some(stood) = stands.things.get(key) else { continue };
            let at = |version| history.iter().find(|record| record.version == version);
            let Some(now) = at(stood.version).filter(|record| is_value(record)) else { continue };
            let (counts, waits) = match stood.stands {
                StandsAs::Approved | StandsAs::Nobody => (Some(now), None),
                StandsAs::Waits => (stood.counts.and_then(at), Some(now)),
                StandsAs::Refused => (stood.counts.and_then(at), None),
            };
            let (counts, waits) = (counts.map(in_words), waits.map(in_words));
            shown.insert(key.clone(), Shown { id: now.id.clone(), version: now.version, counts, waits });
        }
    }
    Ok(shown)
}

fn is_value(record: &Record) -> bool {
    !matches!(record.fact.status, Status::Wrong | Status::Superseded)
        && Artifact::read(&record.fact).is_none()
}

fn in_words(record: &Record) -> String {
    value_in_words(&record.fact.value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(name: &str) -> Key {
        Key::parse(name).unwrap()
    }

    /// Things by name, and lines that rest.
    fn told(things: &[&str], lines: &[(&str, &str)]) -> Told {
        let things = things.iter().map(|name| (key(name), Kind::Page)).collect();
        let lines = lines.iter().map(|(from, to)| ((key(from), key(to), Tie::Rests), false)).collect();
        Told { things, lines }
    }

    fn names(chosen: &Chosen) -> Vec<&str> {
        chosen.keys.iter().map(Key::as_str).collect()
    }

    /// Scenario: space-graph: There are too many things
    /// Scenario: space-graph: A place is tied to too much
    #[test]
    fn a_part_is_never_shown_as_if_it_were_all() {
        let all =
            told(&["a/1", "a/2", "b/1", "b/2", "c/1"], &[("a/1", "b/1"), ("b/2", "a/2"), ("b/1", "c/1")]);
        let whole = all.choose(None, 5);
        assert_eq!((names(&whole).len(), whole.total, whole.is_whole), (5, 5, true));
        let too_many = all.choose(None, 4);
        assert_eq!((names(&too_many).len(), too_many.total, too_many.is_whole), (0, 5, false));
        let place = key("a");
        let fits = all.choose(Some(&place), 4);
        assert_eq!((names(&fits), fits.is_whole), (vec!["a/1", "a/2", "b/1", "b/2"], true));
        let tied_to_more = all.choose(Some(&place), 3);
        assert_eq!((names(&tied_to_more), tied_to_more.is_whole), (vec!["a/1", "a/2"], false));
    }

    #[test]
    fn what_nobody_may_see_takes_its_lines_along() {
        let mut all = told(&["a/1", "b/1", "c/1"], &[("a/1", "b/1"), ("b/1", "c/1"), ("a/1", "c/1")]);
        all.see(|key| key.as_str() != "b/1");
        assert_eq!(
            all.lines.keys().map(|(from, to, _)| (from, to)).collect::<Vec<_>>(),
            [(&key("a/1"), &key("c/1"))]
        );
        let chosen = all.choose(None, 5);
        assert_eq!((names(&chosen), chosen.total), (vec!["a/1", "c/1"], 2));
    }
}
