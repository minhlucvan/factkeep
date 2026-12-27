//! The pages below one place as a collection: its views, and one property of a page.

use std::collections::{BTreeMap, BTreeSet};

use axum::http::StatusCode;
use factkeep_contract::{
    At, Body, Collection, FieldKind, Key, Layout, Property, Record, SavedView, Version, View, Views,
};
use factkeep_review::{
    Field, FieldValue, Group, PageRow, Said, Seen, answered, fields, fits, repeats, said_of, seen,
    with_field, without,
};
use factkeep_team::shapes::Role;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::caller::Caller;
use crate::editor::Property as OnPage;
use crate::editor::{TRIES, gone, is_page, page, stands, write};
use crate::listing::Line;
use crate::properties::{
    above, by_now, in_words, is_unfit, joined, kept, meant, names, others, row, store, told_gone, with_kinds,
    with_words,
};
use crate::refused::Refused;
use crate::routes::may_write;

/// How many pages one group has at first, and in each further part.
const MOST_ROWS: usize = 50;
/// The same for a view without groups.
const MOST_IN_ONE: usize = 100;
/// How many groups an answer has.
const MOST_GROUPS: usize = 100;

/// What a person looks at.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Look {
    #[serde(rename = "in")]
    place: Option<Key>,
    /// The view, also one that is not saved. Without it, the first saved one. One with an `id` names properties by
    /// their ids, and one without by the words of the files.
    view: Option<Value>,
    /// The name of a saved view.
    named: Option<String>,
    /// Kinds that are not saved yet.
    kinds: Option<BTreeMap<String, FieldKind>>,
    /// Only pages that have all these words.
    #[serde(default)]
    words: String,
    /// The month of a calendar, such as `2026-02`.
    month: Option<String>,
    /// More of one group.
    more: Option<More>,
    /// Leaves out what the view asks for and is gone. A person pressed for it.
    #[serde(default)]
    without: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct More {
    group: Option<String>,
    from: usize,
}

pub(crate) fn look(caller: &Caller, look: &Look) -> Result<Value, Refused> {
    let kept = kept(caller, look.place.as_ref())?;
    let (mut now, mut problem) = (kept.now.clone(), kept.problem.clone());
    let below = |key: &Key| look.place.as_ref().is_none_or(|place| key != place && key.is_within(place));
    if now.views.is_empty() {
        let repeats = |pages: &BTreeMap<Key, Line>| {
            let below = pages.iter().filter(|(key, _)| below(key));
            repeats(&below.map(|(key, line)| row(key, line)).collect::<Vec<_>>())
        };
        let plain = plain(caller.workspace.listing.look(caller, repeats)?);
        now.views = vec![joined(&plain, None, &now.properties)];
    }
    let named = || now.views.iter().find(|view| Some(&view.name) == look.named.as_ref());
    let mut view = match &look.view {
        Some(sent) => asked(sent, &now)?,
        None => named().unwrap_or(&now.views[0]).clone(),
    };
    if let Some(kinds) = &look.kinds {
        with_kinds(&mut now.properties, kinds);
    }
    let mut gone = factkeep_review::gone(&view, &now.properties);
    if look.without {
        view = without(&view, &gone);
        gone.clear();
    }
    let worded = in_words(&view, &now.properties);
    if worded.has_more && gone.is_empty() && problem.is_none() {
        let more = "this view asks or sorts by more than this page can show. All of it counts, and stays when you save";
        problem = Some(more.into());
    }
    let words = factkeep_app::plain(&look.words);
    let words: BTreeSet<&str> = words.split_whitespace().collect();
    let table = |pages: &BTreeMap<Key, Line>| {
        let all: Vec<(&Key, &Line)> = pages.iter().filter(|(key, _)| below(key)).collect();
        let rows: Vec<PageRow<'_>> = all.iter().map(|(key, line)| row(key, line)).collect();
        let seen = seen(&rows, &now.properties);
        let shown = Shown::new(&view, &seen, pages);
        let columns = shown.columns(&rows);
        let found: Vec<PageRow<'_>> = if words.is_empty() {
            rows
        } else {
            all.iter().filter(|(key, line)| line.has(key, &words)).map(|(key, line)| row(key, line)).collect()
        };
        // An empty table would look like an answer, and so would a number.
        let Ok(answer) = answered(&found, &view, &seen, &now.properties) else {
            return json!({"groups": [], "many": 0, "month": null, "all": all.len(), "total": null, "columns": columns});
        };
        let mut groups = answer.groups;
        let is_month = |group: &Group<'_>, month: &str| {
            group.name.as_ref().is_none_or(|day| day.get(..7) == Some(month))
        };
        let month = (view.layout == Layout::Calendar).then(|| {
            let newest =
                || groups.iter().rev().find_map(|group| group.name.as_ref()?.get(..7).map(str::to_owned));
            look.month.clone().or_else(newest)
        });
        let month = month.flatten();
        if let Some(month) = &month {
            groups.retain(|group| is_month(group, month));
        }
        let from = look.more.as_ref().map_or(0, |more| more.from);
        if let Some(more) = &look.more {
            groups.retain(|group| group.name == more.group);
        }
        let many = groups.len();
        let most = if many == 1 && groups[0].name.is_none() { MOST_IN_ONE } else { MOST_ROWS };
        let groups = groups.iter().take(MOST_GROUPS).map(|group| {
            let rows: Vec<Value> =
                group.rows.iter().skip(from).take(most).map(|row| shown.row(row)).collect();
            json!({"name": group.name, "count": group.rows.len(), "rows": rows})
        });
        let mut told = json!({
            "groups": groups.collect::<Vec<_>>(), "many": many, "month": month, "all": all.len(),
            "total": found.len(), "columns": columns,
        });
        if !answer.unclear.is_empty() {
            let rows: Vec<Value> = answer.unclear.iter().take(MOST_ROWS).map(|row| shown.row(row)).collect();
            told["unclear"] = json!({"count": answer.unclear.len(), "rows": rows});
        }
        told
    };
    let mut answer = caller.workspace.listing.look(caller, table)?;
    if !gone.is_empty() {
        let gone = told_gone(caller, look.place.as_ref(), &gone)?;
        let line = |gone: &Value| {
            let by = gone["by"]["person"].as_str().or_else(|| gone["by"]["agent"].as_str());
            let by = by.map(|by| format!(" ({by} removed it)")).unwrap_or_default();
            format!("{}{by}", gone["message"].as_str().unwrap_or_default())
        };
        problem = Some(gone.iter().map(line).collect::<Vec<_>>().join(". "));
        answer["gone"] = json!(gone);
    }
    answer["saw"] = json!(kept.saw);
    answer["view"] = json!(worded.view);
    answer["kinds"] = json!(kinds(&kept.now.properties));
    answer["views"] = now.views.iter().map(|view| json!(in_words(view, &now.properties).view)).collect();
    answer["collection"] = json!(kept.now);
    answer["writes"] = (caller.who.role >= Role::Work).into();
    if let Some(problem) = problem {
        answer["problem"] = problem.into();
    }
    Ok(answer)
}

/// A view that a person has not saved.
fn asked(sent: &Value, now: &Collection) -> Result<SavedView, Refused> {
    let odd = |error: serde_json::Error| Refused::invalid(format!("this is no view: {error}"));
    let view = if sent.get("id").is_some() {
        SavedView::deserialize(sent).map_err(odd)?
    } else {
        let view = View::deserialize(sent).map_err(odd)?;
        joined(&view, now.views.iter().find(|one| one.name == view.name), &now.properties)
    };
    let alone = Collection { views: vec![view.clone()], ..Collection::default() };
    alone.problem().map_or(Ok(view), |problem| Err(Refused::invalid(problem)))
}

/// The types that a person set, by the words of the files.
fn kinds(properties: &[Property]) -> BTreeMap<&str, FieldKind> {
    let used = properties.iter().filter(|one| !one.removed);
    used.filter_map(|one| Some((one.field.as_str(), one.kind?))).collect()
}

/// How the pages of a view are told.
struct Shown<'a> {
    view: &'a SavedView,
    seen: &'a [Seen],
    pages: &'a BTreeMap<Key, Line>,
    /// Which property each word in the pages means.
    places: BTreeMap<&'a str, usize>,
}

impl<'a> Shown<'a> {
    fn new(view: &'a SavedView, seen: &'a [Seen], pages: &'a BTreeMap<Key, Line>) -> Self {
        let mut places: BTreeMap<&str, usize> = BTreeMap::new();
        for (at, one) in seen.iter().enumerate() {
            places.insert(&one.property.field, at);
        }
        for (at, one) in seen.iter().enumerate() {
            for word in &one.property.was {
                places.entry(word).or_insert(at);
            }
        }
        Self { view, seen, pages, places }
    }

    fn columns(&self, rows: &[PageRow<'_>]) -> Vec<Value> {
        let mut filled = BTreeSet::new();
        for field in rows.iter().flat_map(|row| row.fields) {
            let Some(at) = self.places.get(field.name.as_str()) else { continue };
            let said = said_of(&self.seen[*at].property, std::slice::from_ref(field));
            if matches!(said, Said::Held(_)) {
                filled.insert(*at);
            }
        }
        let told = |(at, Seen { property, kind, values, unfit }): (usize, &Seen)| {
            let mut told =
                json!({"name": property.field, "id": property.id, "called": property.called(), "kind": kind});
            if !filled.contains(&at) {
                told["empty"] = true.into();
            }
            if !values.is_empty() {
                told["values"] = json!(values);
            }
            if !property.choices.is_empty() {
                told["choices"] =
                    property.choices.iter().filter(|one| !one.removed).map(|one| json!(one)).collect();
            }
            if *unfit > 0 {
                told["unfit"] = json!(unfit);
            }
            told
        };
        self.seen.iter().enumerate().map(told).collect()
    }

    /// A page with its values under the words of now. A property that it does not name is not there, and one that is
    /// empty on purpose is `null`.
    fn row(&self, row: &PageRow<'_>) -> Value {
        let mut told_row = json!(self.pages.get(row.key).map(Line::told));
        let (mut values, mut both, mut unfit) = (Map::new(), Map::new(), Vec::new());
        for field in row.fields {
            let Some(at) = self.places.get(field.name.as_str()) else { continue };
            let Seen { property, kind, .. } = &self.seen[*at];
            let word = &property.field;
            if values.contains_key(word) || self.view.hide.iter().any(|id| names(id, property)) {
                continue;
            }
            if let Said::Both(all) = said_of(property, row.fields) {
                // The page of today can only show it as text that nobody changes there.
                let text = |field: &&Field| format!("{}: {}", field.name, in_line(&field.held));
                values.insert(
                    word.clone(),
                    json!({"as_is": all.iter().map(text).collect::<Vec<_>>().join(", ")}),
                );
                let all = all.iter().map(|one| json!({"name": one.name, "held": told(&one.held)}));
                both.insert(word.clone(), all.collect());
                continue;
            }
            if !fits(property, *kind, &field.held) {
                unfit.push(word);
            }
            values.insert(word.clone(), json!(told(&by_now(property, &field.held))));
        }
        told_row["key"] = json!(row.key);
        told_row["fields"] = values.into();
        if !both.is_empty() {
            told_row["both"] = both.into();
        }
        if !unfit.is_empty() {
            told_row["unfit"] = json!(unfit);
        }
        told_row
    }
}

fn in_line(held: &FieldValue) -> String {
    match held {
        FieldValue::Nothing => String::new(),
        FieldValue::One(word) | FieldValue::AsIs(word) => word.clone(),
        FieldValue::Many(words) => words.join(", "),
    }
}

/// The properties of a page in the editor, by the words of the page, with what the place says of them.
pub(crate) fn on_page(caller: &Caller, page: &Key, own: &[Field]) -> Result<Vec<OnPage>, Refused> {
    if own.is_empty() {
        return Ok(Vec::new());
    }
    let properties = above(caller, page)?;
    let place = page.as_str().rsplit_once('/').map(|(place, _)| Key::parse(place)).transpose();
    let place = place.map_err(|error| Refused::invalid(error.to_string()))?;
    let seen = caller.workspace.listing.look(caller, |pages| {
        let below = |key: &Key| place.as_ref().is_none_or(|place| key != place && key.is_within(place));
        let rows = pages.iter().filter(|(key, _)| below(key)).map(|(key, line)| row(key, line));
        seen(&rows.collect::<Vec<_>>(), &properties)
    })?;
    let told_field = |field: &Field| {
        // The values of the pages beside it can suggest that it is one of a few.
        let is_choice = |one: &Seen| {
            one.property.has(&field.name)
                && matches!(one.kind, FieldKind::Choice | FieldKind::Many | FieldKind::Status)
        };
        let mut told_field = OnPage {
            name: field.name.clone(),
            called: None,
            held: told(&field.held),
            choice: seen.iter().any(is_choice),
            unfit: false,
            both: Vec::new(),
        };
        let Some(property) = meant(&properties, &field.name) else { return told_field };
        told_field.held = told(&by_now(property, &field.held));
        told_field.called = Some(property.called().to_owned()).filter(|called| *called != field.name);
        told_field.unfit = is_unfit(property, &field.held);
        told_field.both = others(property, own, &field.name).into_iter().map(str::to_owned).collect();
        told_field
    };
    Ok(own.iter().map(told_field).collect())
}

/// What a property holds.
#[derive(JsonSchema, PartialEq, Serialize)]
#[serde(untagged)]
pub(crate) enum PropertyValue {
    Nothing(()),
    One(String),
    Many(Vec<String>),
    /// Something that only the text of the page can say.
    AsIs {
        /// As it is written.
        as_is: String,
    },
}

pub(crate) fn told(held: &FieldValue) -> PropertyValue {
    match held {
        FieldValue::Nothing => PropertyValue::Nothing(()),
        FieldValue::One(word) => PropertyValue::One(word.clone()),
        FieldValue::Many(words) => PropertyValue::Many(words.clone()),
        FieldValue::AsIs(text) => PropertyValue::AsIs { as_is: text.clone() },
    }
}

/// What everybody sees before anyone made a view.
fn plain(hide: Vec<String>) -> View {
    View { name: "All".into(), layout: Layout::Table, by: None, only: Vec::new(), sort: None, hide }
}

fn newest(caller: &Caller, key: &Key) -> Result<Option<Record>, Refused> {
    Ok(caller.store().read(std::slice::from_ref(key), At::Latest)?.pop().flatten())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Save {
    #[serde(rename = "in")]
    place: Option<Key>,
    /// The version of the views that the person changed.
    saw: Option<Version>,
    views: Views,
}

/// Keeps the views of a collection, for everybody. They come in the words of the files, and what these cannot say stays.
pub(crate) fn save(caller: &Caller, Save { place, saw, views }: &Save) -> Result<Value, Refused> {
    may_write(&caller.who)?;
    if views.views.is_empty() {
        return Err(Refused::invalid("a collection has at least one view"));
    }
    let kept = kept(caller, place.as_ref())?;
    kept.may_change(*saw)?;
    let after = with_words(&kept.now, views);
    if kept.saw.is_some() && kept.problem.is_none() && after == kept.now {
        return Ok(json!({"saw": kept.saw}));
    }
    let (written, _) = store(caller, place.as_ref(), kept.saw, after)?;
    Ok(json!({"saw": written}))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SetField {
    key: Key,
    name: String,
    /// The place whose collection the person looks at. Without it, the nearest one above the page counts.
    #[serde(default, rename = "in")]
    place: Option<Key>,
    /// What the person saw there: nothing, one value, or several.
    #[serde(default)]
    was: Value,
    #[serde(default)]
    now: Value,
}

/// Puts another value in one property. Every other byte of the page stays.
pub(crate) fn set_field(
    caller: &Caller,
    SetField { key, name, place, was, now }: &SetField,
) -> Result<Value, Refused> {
    may_write(&caller.who)?;
    is_page(key)?;
    let wanted = match now {
        Value::Null => FieldValue::Nothing,
        Value::String(word) => FieldValue::One(word.clone()),
        Value::Array(words) => {
            let words = words.iter().map(|word| word.as_str().map(str::to_owned));
            FieldValue::Many(
                words.collect::<Option<_>>().ok_or_else(|| Refused::invalid("a list holds only words"))?,
            )
        }
        _ => return Err(Refused::invalid("`now` is nothing, one text, or a list of texts")),
    };
    let properties = match place {
        Some(place) => kept(caller, Some(place))?.now.properties,
        None => above(caller, key)?,
    };
    let undescribed = Property::by_word(name);
    let property = meant(&properties, name).unwrap_or(&undescribed);
    for _ in 0..TRIES {
        let record = newest(caller, key)?.ok_or_else(|| gone(key))?;
        let (mut artifact, text) = page(&record)?;
        stands(key, &artifact)?;
        let own = fields(&text);
        let used: Vec<&Field> = own.iter().filter(|field| property.has(&field.name)).collect();
        // An older page keeps its word. If it has two, the one that was named counts, and `was` says if that was meant.
        let field = used.iter().find(|field| field.name == *name).or_else(|| used.first());
        let word = field.map_or(&property.field, |field| &field.name);
        let held = field.map_or(FieldValue::Nothing, |field| field.held.clone());
        let new =
            with_field(&text, word, &wanted).map_err(|problem| Refused::invalid(problem.to_string()))?;
        let mut version = Some(record.version);
        let mut stored = &text;
        if held != wanted && by_now(property, &held) != wanted {
            let stands = json!(told(&by_now(property, &held)));
            if stands != *was && json!(told(&held)) != *was {
                let message =
                    "someone else changed this value while you did: look at theirs, and choose again";
                return Err(Refused::with(StatusCode::CONFLICT, "both", message, json!({"now": stands})));
            }
            artifact.body = Body::Markdown(new.clone());
            version = write(caller, key, version, &artifact)?;
            stored = &new;
        }
        if let Some(version) = version {
            return Ok(
                json!({"key": key, "version": version, "fields": by_words(&fields(stored), &properties)}),
            );
        }
    }
    Err(Refused::busy("many people change this page at this moment: try it again"))
}

/// The values of a page under the words of now, and under its own.
fn by_words(own: &[Field], properties: &[Property]) -> Value {
    let mut all = Map::new();
    for field in own {
        let property = meant(properties, &field.name);
        let held = json!(told(
            &property.map_or_else(|| field.held.clone(), |property| by_now(property, &field.held))
        ));
        if let Some(property) = property.filter(|property| property.field != field.name) {
            all.entry(property.field.clone()).or_insert_with(|| held.clone());
        }
        all.insert(field.name.clone(), held);
    }
    all.into()
}
