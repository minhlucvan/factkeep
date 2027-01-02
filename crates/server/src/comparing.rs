//! Two versions of a page as a person compares them: its properties under the names that the page shows, and what the
//! pages are called that it leads to.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{Artifact, Body, Face, FieldKind, Key, Property, Record};
use factkeep_review::{
    ArtifactShown, Desk, Field, FieldChange, FieldValue, Leads, field, field_changes, fields,
    link_as_written, links,
};
use factkeep_team::shapes::{CanvasPageShown, Role, Waiting};
use pollster::block_on;
use schemars::JsonSchema;
use serde::Serialize;

use crate::caller::Caller;
use crate::collection::{PropertyValue, told};
use crate::editor::{at, history};
use crate::faces::{Collections, look_of};
use crate::kinds::that_count;
use crate::listing::if_known;
use crate::properties::{by_now, meant};
use crate::refused::Refused;
use crate::workspace::Guarded;

/// A version of something with all that one needs to judge it, compared with an older one.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Compared {
    #[serde(flatten)]
    review: ArtifactShown,
    /// The properties of a page that changed, or all of them if there is no older version. With them, `blocks` has the
    /// lines above the text only if something changed there that no property says.
    #[serde(skip_serializing_if = "Option::is_none")]
    properties: Option<Vec<PropertyChanged>>,
    /// What the pages are called that the values and the text of the two versions lead to, by their key and by how the
    /// link names them. A page that is not there, or that whoever asks may not read, is left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    titles: Option<BTreeMap<String, String>>,
    /// The files that nobody can look into for keys and passwords, or not in all of them. An empty name is the page
    /// itself. Only whoever may approve is told.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    unseen: Vec<String>,
    /// What a page made from a canvas says of where it comes from, its approval and its tasks. Absent for other pages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) handoff: Option<CanvasPageShown>,
}

/// One property that two versions of a page do not share.
#[derive(JsonSchema, Serialize)]
pub(crate) struct PropertyChanged {
    /// The word that the page has for it.
    name: String,
    /// What people call it.
    called: String,
    /// What its values are, if somebody said so.
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    kind: Option<FieldKind>,
    /// The unit of its numbers.
    #[serde(skip_serializing_if = "Option::is_none")]
    unit: Option<String>,
    /// What it held. Nothing, if it was not there or empty.
    was: PropertyValue,
    now: PropertyValue,
}

/// The answer to the app, or nothing if the address asks for something that is not there. The desk says why.
pub(crate) fn asked(caller: &Caller, desk: &Desk<Guarded>, query: &str) -> Result<Option<Compared>, Refused> {
    let version =
        |name: &str| field(query, name).map(|text| text.parse().map(factkeep_contract::Version)).transpose();
    let key = field(query, "key").and_then(|key| Key::parse(&key).ok());
    let (Some(key), Ok(version), Ok(since)) = (key, version("version"), version("since")) else {
        return Ok(None);
    };
    match block_on(desk.artifact(&key, version, since)) {
        Ok(review) => {
            let mut found = named(caller, review)?;
            let shown = found.review.key.clone();
            let version = found.review.version;
            if caller.who.role >= Role::Approve && found.review.unreadable.is_none() {
                let versions = history(caller, &key)?;
                found.unseen = caller.workspace.team.unseen_in(at(&versions, found.review.version)?);
            }
            found.handoff = handoff_of(caller, &shown, Some(version));
            Ok(Some(found))
        }
        Err(_) => Ok(None),
    }
}

/// Adds the names. What is no text stays as it is, and so does what is too large to compare.
pub(crate) fn named(caller: &Caller, mut review: ArtifactShown) -> Result<Compared, Refused> {
    let versions = history(caller, &review.key)?;
    let new = at(&versions, review.version)?;
    let old = review.since.map(|since| at(&versions, since)).transpose()?;
    let (Some(text), Some(before)) = (text_of(new), old.map_or(Some(String::new()), text_of)) else {
        return Ok(Compared { review, properties: None, titles: None, unseen: Vec::new(), handoff: None });
    };
    if review.too_large.is_some() {
        return Ok(Compared { review, properties: None, titles: None, unseen: Vec::new(), handoff: None });
    }
    let (changes, is_all) = field_changes(&before, &text);
    if is_all && review.fields_first {
        // The other blocks keep their numbers, because comments and citations name them.
        if let Some(blocks) = &mut review.blocks {
            blocks.remove(0);
        }
    }
    let properties = properties(caller, &review.key, (&before, &text), changes)?;
    let titles = titles(caller, new, [&before, &text]);
    Ok(Compared {
        review,
        properties: Some(properties),
        titles: Some(titles),
        unseen: Vec::new(),
        handoff: None,
    })
}

/// What a page made from a canvas says of where it comes from, as a reader may see it.
pub(crate) fn handoff_of(
    caller: &Caller,
    key: &Key,
    version: Option<factkeep_contract::Version>,
) -> Option<CanvasPageShown> {
    block_on(caller.workspace.team.canvas_page_shown(&caller.who, key, version)).ok().flatten()
}

/// The text of a page. What is something else has none.
fn text_of(record: &Record) -> Option<String> {
    match Artifact::read(&record.fact)?.ok()?.body {
        Body::Markdown(text) => Some(text),
        _ => None,
    }
}

fn properties(
    caller: &Caller,
    page: &Key,
    (before, text): (&str, &str),
    changes: Vec<FieldChange>,
) -> Result<Vec<PropertyChanged>, Refused> {
    if changes.is_empty() {
        return Ok(Vec::new());
    }
    let names = PropertyNames::of(caller, page, [before, text])?;
    Ok(changes.into_iter().map(|one| names.changed(one)).collect())
}

/// What a page calls its properties.
pub(crate) struct PropertyNames {
    described: Vec<Property>,
    look: BTreeSet<String>,
}

impl PropertyNames {
    /// Of two versions of a page, by their text.
    pub(crate) fn of(caller: &Caller, page: &Key, [before, text]: [&str; 2]) -> Result<Self, Refused> {
        let (old, own) = (fields(before), fields(text));
        let described = that_count(caller, page, &own)?;
        let above = Collections::of(caller, page)?;
        let mut look: BTreeSet<&str> = look_of(caller, &above, page, &own)?.1;
        look.extend(look_of(caller, &above, page, &old)?.1);
        Ok(Self { described, look: look.into_iter().map(str::to_owned).collect() })
    }

    pub(crate) fn changed(&self, FieldChange { name, was, now }: FieldChange) -> PropertyChanged {
        let Some(property) = meant(&self.described, &name) else {
            let called = if self.look.contains(&name) { face_name(&name) } else { &name }.to_owned();
            return PropertyChanged {
                name,
                called,
                kind: None,
                unit: None,
                was: told(&was),
                now: told(&now),
            };
        };
        // The page shows a choice by its word of now. If that hides the change, the words of the file tell it.
        let (from, to) = (by_now(property, &was), by_now(property, &now));
        let (from, to) = if from == to { (was, now) } else { (from, to) };
        PropertyChanged {
            name,
            called: property.called().to_owned(),
            kind: property.kind,
            unit: property.unit.clone(),
            was: told(&from),
            now: told(&to),
        }
    }
}

/// Gives each property of what waits the name that its page shows.
pub(crate) fn name_changes(caller: &Caller, waiting: &mut Waiting) -> Result<(), Refused> {
    if waiting.changes.iter().all(|one| one.property.is_none()) {
        return Ok(());
    }
    let page = &waiting.one.what;
    let versions = history(caller, &page.key)?;
    let text = |version| Ok::<_, Refused>(text_of(at(&versions, version)?).unwrap_or_default());
    let before = waiting.before.map(text).transpose()?.unwrap_or_default();
    let names = PropertyNames::of(caller, &page.key, [&before, &text(page.version)?])?;
    for change in &mut waiting.changes {
        let Some(name) = change.property.clone() else { continue };
        let held = |word: &Option<String>| word.clone().map_or(FieldValue::Nothing, FieldValue::One);
        let one = FieldChange { name, was: held(&change.before), now: held(&change.after) };
        let word = |held: PropertyValue| match held {
            PropertyValue::One(word) => Some(word),
            _ => None,
        };
        let PropertyChanged { called, kind, unit, was, now, .. } = names.changed(one);
        (change.called, change.kind, change.unit) = (Some(called), kind, unit);
        (change.before, change.after) = (word(was), word(now));
    }
    Ok(())
}

/// What the app calls a word that only says how a page looks.
fn face_name(word: &str) -> &str {
    match word {
        Face::ICON => "Sign",
        Face::COLOR => "Colour",
        Face::COVER => "Cover",
        _ => word,
    }
}

fn titles(caller: &Caller, page: &Record, texts: [&str; 2]) -> BTreeMap<String, String> {
    let written: BTreeSet<String> = texts.into_iter().flat_map(written).collect();
    let mut titles = BTreeMap::new();
    if written.is_empty() {
        return titles;
    }
    let Some(known) = if_known(caller) else { return titles };
    let known = known.seen(|key| caller.may_see(key));
    let Some(from) = known.pages.get(&page.key).map(|line| line.froms()) else { return titles };
    let mut by_word = Vec::new();
    for word in written {
        let Some(link) = link_as_written(&word) else { continue };
        let Leads::To(to) = known.leads(&link, &from) else { continue };
        let Some(line) = known.pages.get(to) else { continue };
        titles.insert(to.to_string(), line.title.clone());
        // A heading would be lost behind the title.
        if link.heading.is_none() {
            let inner = word.strip_prefix("[[").and_then(|rest| rest.strip_suffix("]]")).unwrap_or(&word);
            let name = inner.split_once('|').map_or(inner, |(name, _)| name);
            by_word.push((name.to_owned(), line.title.clone()));
        }
    }
    // Where a link leads counts more than another page that has the same words for its key.
    titles.extend(by_word);
    titles
}

/// The links of a page as they are written, in its values and in its text.
fn written(text: &str) -> Vec<String> {
    let held = |field: Field| match field.held {
        FieldValue::Nothing => Vec::new(),
        FieldValue::One(word) | FieldValue::AsIs(word) => vec![word],
        FieldValue::Many(words) => words,
    };
    let values = fields(text).into_iter().flat_map(held).filter(|word| word.contains("[["));
    values.flat_map(|word| links(&word).into_keys()).chain(links(text).into_keys()).collect()
}
