//! The pages below one place as a collection: its views, and one property of a page.

use std::collections::{BTreeMap, BTreeSet};

use axum::http::StatusCode;
use factkeep_contract::{Artifact, At, Body, FieldKind, Key, Layout, Record, Version, View, Views, views_of};
use factkeep_review::{
    Column, Field, FieldValue, Group, PageRow, arranged, columns, fields, repeats, with_field,
};
use factkeep_team::shapes::Role;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::caller::Caller;
use crate::editor::{TRIES, gone, is_page, page, stands, write};
use crate::listing::Line;
use crate::refused::Refused;
use crate::routes::may_write;

/// How many pages one group has at first, and in each further part.
const MOST_ROWS: usize = 50;
/// The same for a view without groups.
const MOST_IN_ONE: usize = 100;
/// How many groups an answer has.
const MOST_GROUPS: usize = 100;
const MOST_VIEWS: usize = 50;
const MOST_NAME: usize = 100;

/// What a person looks at.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Look {
    #[serde(rename = "in")]
    place: Option<Key>,
    /// The view, also one that is not saved. Without it, the first saved one.
    view: Option<View>,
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
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct More {
    group: Option<String>,
    from: usize,
}

pub(crate) fn look(caller: &Caller, look: &Look) -> Result<Value, Refused> {
    let (saw, saved, problem) = saved(caller, look.place.as_ref())?;
    let named = || saved.views.iter().find(|view| Some(&view.name) == look.named.as_ref());
    let below = |key: &Key| look.place.as_ref().is_none_or(|place| key != place && key.is_within(place));
    let views = if saved.views.is_empty() {
        let repeats = |pages: &BTreeMap<Key, Line>| {
            repeats(&pages.iter().filter(|(key, _)| below(key)).map(|one| row(&one)).collect::<Vec<_>>())
        };
        vec![plain(caller.workspace.listing.look(caller, repeats)?)]
    } else {
        saved.views.clone()
    };
    let view = look.view.as_ref().or_else(named).unwrap_or(&views[0]).clone();
    let kinds = look.kinds.as_ref().unwrap_or(&saved.kinds);
    let words = factkeep_app::plain(&look.words);
    let words: BTreeSet<&str> = words.split_whitespace().collect();
    let mut answer = caller.workspace.listing.look(caller, |pages| {
        let all: Vec<(&Key, &Line)> = pages.iter().filter(|(key, _)| below(key)).collect();
        let rows: Vec<PageRow<'_>> = all.iter().map(row).collect();
        let columns = columns(&rows, kinds);
        let has_value = |field: &&Field| match &field.held {
            FieldValue::Nothing => false,
            FieldValue::Many(words) => !words.is_empty(),
            FieldValue::One(_) | FieldValue::AsIs(_) => true,
        };
        let filled: BTreeSet<&str> =
            rows.iter().flat_map(|row| row.fields.iter().filter(has_value)).map(|field| &*field.name).collect();
        let found: Vec<PageRow<'_>> = if words.is_empty() {
            rows
        } else {
            all.iter().filter(|(key, line)| line.has(key, &words)).map(row).collect()
        };
        let mut groups = arranged(&found, &view, &columns);
        let is_month = |group: &Group<'_>, month: &str| {
            group.name.as_ref().is_none_or(|day| day.get(..7) == Some(month))
        };
        let month = (view.layout == Layout::Calendar).then(|| {
            let newest = || groups.iter().rev().find_map(|group| group.name.as_ref()?.get(..7).map(str::to_owned));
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
        let hide = |field: &str| view.hide.iter().any(|hidden| hidden == field);
        let told = |row: &PageRow<'_>| {
            let mut told = json!(pages.get(row.key).map(Line::told));
            told["key"] = json!(row.key);
            told["fields"] = values(row.fields.iter().filter(|field| !hide(&field.name)));
            told
        };
        let groups = groups.iter().take(MOST_GROUPS).map(|group| {
            let rows: Vec<Value> = group.rows.iter().skip(from).take(most).map(told).collect();
            json!({"name": group.name, "count": group.rows.len(), "rows": rows})
        });
        json!({
            "groups": groups.collect::<Vec<_>>(), "many": many, "month": month, "all": all.len(), "total": found.len(),
            "columns": columns.iter().map(|column| told_column(column, !filled.contains(column.name.as_str()))).collect::<Vec<_>>(),
        })
    })?;
    answer["saw"] = json!(saw);
    answer["view"] = json!(view);
    answer["kinds"] = json!(saved.kinds);
    answer["views"] = json!(views);
    answer["writes"] = (caller.who.role >= Role::Work).into();
    if let Some(problem) = problem {
        answer["problem"] = problem.into();
    }
    Ok(answer)
}

/// The fields of this page whose values are a choice in the place where it stands, such as `status`.
pub(crate) fn repeated(caller: &Caller, page: &Key, own: &[Field]) -> Result<BTreeSet<String>, Refused> {
    if own.is_empty() {
        return Ok(BTreeSet::new());
    }
    let place = page.as_str().rsplit_once('/').map(|(place, _)| Key::parse(place)).transpose();
    let place = place.map_err(|error| Refused::invalid(error.to_string()))?;
    let (_, saved, _) = saved(caller, place.as_ref())?;
    caller.workspace.listing.look(caller, |pages| {
        let below = |key: &Key| place.as_ref().is_none_or(|place| key != place && key.is_within(place));
        let all: Vec<(&Key, &Line)> = pages.iter().filter(|(key, _)| below(key)).collect();
        let columns = columns(&all.iter().map(row).collect::<Vec<_>>(), &saved.kinds);
        let choices =
            columns.into_iter().filter(|one| matches!(one.kind, FieldKind::Choice | FieldKind::Many));
        choices.map(|one| one.name).filter(|name| own.iter().any(|field| field.name == *name)).collect()
    })
}

fn row<'a>((key, line): &(&'a Key, &'a Line)) -> PageRow<'a> {
    PageRow { key, title: &line.title, fields: &line.fields }
}

fn told_column(column: &Column, empty: bool) -> Value {
    let mut told = json!({"name": column.name, "kind": column.kind});
    if empty {
        told["empty"] = true.into();
    }
    if !column.values.is_empty() {
        told["values"] = json!(column.values);
    }
    told
}

fn values<'a>(fields: impl Iterator<Item = &'a Field>) -> Value {
    fields.map(|field| (field.name.clone(), json!(told(&field.held)))).collect::<Map<_, _>>().into()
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

/// The version of the views, the views, and why they cannot be read. Nobody is locked out by what stands there.
fn saved(
    caller: &Caller,
    place: Option<&Key>,
) -> Result<(Option<Version>, Views, Option<&'static str>), Refused> {
    let Some(record) = newest(caller, &views_of(place))? else { return Ok((None, Views::default(), None)) };
    let views = Views::read(&record.fact);
    let problem = views.is_none().then_some(
        "the saved views of this collection cannot be read, so here is the plain one: save a view to replace them",
    );
    Ok((Some(record.version), views.unwrap_or_default(), problem))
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

/// Keeps the views of a collection, for everybody.
pub(crate) fn save(caller: &Caller, Save { place, saw, views }: &Save) -> Result<Value, Refused> {
    may_write(&caller.who)?;
    if views.views.is_empty() || views.views.len() > MOST_VIEWS {
        return Err(Refused::invalid(format!(
            "a collection has at least one view, and at most {MOST_VIEWS}"
        )));
    }
    if views.views.iter().any(|view| view.name.trim().is_empty() || view.name.chars().count() > MOST_NAME) {
        return Err(Refused::invalid(format!("give each view a name of at most {MOST_NAME} letters")));
    }
    let names: BTreeSet<&str> = views.views.iter().map(|view| view.name.as_str()).collect();
    if names.len() < views.views.len() {
        return Err(Refused::invalid("two views have the same name: give one of them another"));
    }
    let key = views_of(place.as_ref());
    let faster = || {
        let help =
            "someone else changed the views of this collection: look at them again, and then change them";
        Refused::new(StatusCode::CONFLICT, "conflict", help)
    };
    let (now, before, problem) = saved(caller, place.as_ref())?;
    if now != *saw {
        return Err(faster());
    }
    if now.is_some() && problem.is_none() && before == *views {
        return Ok(json!({"saw": now}));
    }
    let title = format!("The views of {}", place.as_ref().map_or("the space", Key::as_str));
    let body = Body::Json(json!(views));
    let artifact = Artifact { title, body, cites: Vec::new(), from_file: None, trashed: false };
    let written = write(caller, &key, now, &artifact)?.ok_or_else(faster)?;
    Ok(json!({"saw": written}))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SetField {
    key: Key,
    name: String,
    /// What the person saw there: nothing, one value, or several.
    #[serde(default)]
    was: Value,
    #[serde(default)]
    now: Value,
}

/// Puts another value in one property. Every other byte of the page stays.
pub(crate) fn set_field(
    caller: &Caller,
    SetField { key, name, was, now }: &SetField,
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
    for _ in 0..TRIES {
        let record = newest(caller, key)?.ok_or_else(|| gone(key))?;
        let (mut artifact, text) = page(&record)?;
        stands(key, &artifact)?;
        let held = fields(&text).into_iter().find(|field| field.name == *name);
        let held = held.map_or(FieldValue::Nothing, |field| field.held);
        let new =
            with_field(&text, name, &wanted).map_err(|problem| Refused::invalid(problem.to_string()))?;
        let mut version = Some(record.version);
        if held != wanted {
            let stands = json!(told(&held));
            if stands != *was {
                let message =
                    "someone else changed this value while you did: look at theirs, and choose again";
                return Err(Refused::with(StatusCode::CONFLICT, "both", message, json!({"now": stands})));
            }
            artifact.body = Body::Markdown(new.clone());
            version = write(caller, key, version, &artifact)?;
        }
        if let Some(version) = version {
            return Ok(json!({"key": key, "version": version, "fields": values(fields(&new).iter())}));
        }
    }
    Err(Refused::busy("many people change this page at this moment: try it again"))
}
