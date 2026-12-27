//! The pages below one place as a collection: its views, and one property of a page.

use std::collections::{BTreeMap, BTreeSet};

use axum::http::StatusCode;
use factkeep_contract::{
    Artifact, At, Body, CommitId, FieldKind, Key, Layout, Record, Unreadable, Version, View, Views, views_of,
};
use factkeep_review::{
    Column, Field, FieldValue, Group, PageRow, arranged, columns, fields, repeats, with_field,
};
use factkeep_team::shapes::Role;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::api::lists::{Part, Question, few};
use crate::caller::Caller;
use crate::editor::{TRIES, gone, is_page, page, stands, write};
use crate::listing::{Line, PageLine, is_listed};
use crate::refused::Refused;
use crate::routes::may_write;

/// How many pages one group has at first, and in each further part.
const MOST_ROWS: usize = 50;
/// The same for a view without groups.
const MOST_IN_ONE: usize = 100;
/// How many pages of a group a program can ask for.
const MOST_ASKED: usize = 200;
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

/// What to look at, whichever way it was asked.
struct Wanted<'a> {
    place: Option<&'a Key>,
    /// A view that need not be saved. Without it, the first saved one.
    view: Option<&'a View>,
    kinds: Option<&'a BTreeMap<String, FieldKind>>,
    words: &'a str,
    month: Option<&'a str>,
    from: From<'a>,
    /// How many pages of each group. Without it, as many as the app shows.
    most: Option<usize>,
}

/// Where the answer begins.
enum From<'a> {
    /// With the first page of each group.
    Start,
    /// After so many pages of one group.
    Count(&'a More),
    /// Where the part before ended.
    Last(&'a GoOn),
}

/// Where a part of a collection ended.
#[derive(Deserialize, Serialize)]
pub(crate) struct GoOn {
    /// The kinds of the properties that the view uses. A new page must not change the order half way.
    kinds: BTreeMap<String, FieldKind>,
    month: Option<String>,
    /// The last group, and its last page if the group goes on.
    group: Option<String>,
    page: Option<LastRow>,
}

/// A page as it was when it was read. It holds the place in the order, also if the page changes or goes.
#[derive(Deserialize, Serialize)]
struct LastRow {
    key: Key,
    title: String,
    fields: Vec<(String, PropertyValue)>,
}

/// The pages of a collection in one view.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Rows {
    groups: Vec<RowGroup>,
    /// How many groups there are.
    many: usize,
    /// The month of a calendar that is shown.
    month: Option<String>,
    /// How many pages the collection has.
    all: usize,
    /// How many of them have the words. The view can leave out some of these.
    total: usize,
    columns: Vec<ColumnShown>,
    /// The version of the saved views, if there are some.
    saw: Option<Version>,
    view: View,
    /// The kinds that a person set.
    kinds: BTreeMap<String, FieldKind>,
    /// The saved views, or the plain one.
    views: Vec<View>,
    /// Whether whoever asks may change something here.
    writes: bool,
    /// Why the saved views are not shown.
    #[serde(skip_serializing_if = "Option::is_none")]
    problem: Option<String>,
}

/// Pages that stand together. A view without groups is one group without a name.
#[derive(JsonSchema, Serialize)]
pub(crate) struct RowGroup {
    /// The value that they share.
    name: Option<String>,
    /// How many there are.
    count: usize,
    rows: Vec<RowShown>,
    /// Give this as `cursor` to get what comes after these pages in this group. Without it, these are the last.
    #[serde(skip_serializing_if = "Option::is_none")]
    next: Option<String>,
}

/// One page of a collection.
#[derive(JsonSchema, Serialize)]
pub(crate) struct RowShown {
    key: Key,
    #[serde(flatten)]
    page: PageLine,
    fields: BTreeMap<String, PropertyValue>,
}

/// A property that pages of the collection have.
#[derive(JsonSchema, Serialize)]
pub(crate) struct ColumnShown {
    name: String,
    kind: FieldKind,
    /// Whether no page has a value there.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    empty: bool,
    /// The values to choose from, if they are few.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    values: Vec<String>,
}

/// The rows, and where each group and the list of groups goes on.
struct Arranged {
    rows: Rows,
    ends: Vec<Option<GoOn>>,
    next: Option<GoOn>,
    upto: CommitId,
    bad: Vec<Unreadable>,
}

pub(crate) fn look(caller: &Caller, look: &Look) -> Result<Value, Refused> {
    let saved = Saved::of(caller, look.place.as_ref())?;
    let named = || saved.views.views.iter().find(|view| Some(&view.name) == look.named.as_ref());
    let wanted = Wanted {
        place: look.place.as_ref(),
        view: look.view.as_ref().or_else(named),
        kinds: look.kinds.as_ref(),
        words: &look.words,
        month: look.month.as_deref(),
        from: look.more.as_ref().map_or(From::Start, From::Count),
        most: None,
    };
    Ok(json!(arrange(caller, &saved, &wanted)?.rows))
}

/// Which pages of a collection.
#[derive(Default, Deserialize, JsonSchema, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct RowsAsk {
    /// The pages below this place. Without it, all.
    #[serde(rename = "in")]
    place: Option<Key>,
    /// The name of a saved view. Without it, the first one.
    view: Option<String>,
    /// Only pages that have all these words.
    words: String,
    /// The month of a calendar, such as `2026-02`. Without it, the newest one.
    month: Option<String>,
    /// The `next` of a group, or of the answer. The answer has only what comes after it.
    cursor: Option<String>,
    /// How many of each group, 1 to 200. Without it, 50, or 100 if there is one group.
    limit: Option<usize>,
}

/// Which pages of a collection, in a view that need not be saved.
#[derive(Default, Deserialize, JsonSchema, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct AskRows {
    /// The pages below this place. Without it, all.
    #[serde(rename = "in")]
    place: Option<Key>,
    /// Without it, the first saved one.
    view: Option<View>,
    /// What the values of the properties are, instead of what is saved.
    kinds: Option<BTreeMap<String, FieldKind>>,
    /// Only pages that have all these words.
    words: String,
    /// The month of a calendar, such as `2026-02`. Without it, the newest one.
    month: Option<String>,
    /// The `next` of a group, or of the answer. The answer has only what comes after it.
    cursor: Option<String>,
    /// How many of each group, 1 to 200. Without it, 50, or 100 if there is one group.
    limit: Option<usize>,
}

pub(crate) fn named_part(caller: &Caller, ask: &RowsAsk) -> Result<Part<Rows>, Refused> {
    let saved = Saved::of(caller, ask.place.as_ref())?;
    let view = ask.view.as_ref().map(|name| {
        saved.views.views.iter().find(|view| view.name == *name).ok_or_else(|| {
            let help =
                format!("there is no saved view `{name}` here: `views` in an answer without it names them");
            Refused::new(StatusCode::NOT_FOUND, "not_found", help)
        })
    });
    let wanted = Wanted {
        place: ask.place.as_ref(),
        view: view.transpose()?,
        kinds: None,
        words: &ask.words,
        month: ask.month.as_deref(),
        from: From::Start,
        most: ask.limit,
    };
    in_parts(caller, &saved, wanted, ask.cursor.as_deref())
}

pub(crate) fn part(caller: &Caller, ask: &AskRows) -> Result<Part<Rows>, Refused> {
    let wanted = Wanted {
        place: ask.place.as_ref(),
        view: ask.view.as_ref(),
        kinds: ask.kinds.as_ref(),
        words: &ask.words,
        month: ask.month.as_deref(),
        from: From::Start,
        most: ask.limit,
    };
    in_parts(caller, &Saved::of(caller, ask.place.as_ref())?, wanted, ask.cursor.as_deref())
}

fn in_parts(
    caller: &Caller,
    saved: &Saved,
    wanted: Wanted<'_>,
    cursor: Option<&str>,
) -> Result<Part<Rows>, Refused> {
    // If someone saves the view anew, its order can be another one, and the word fits no more.
    let view = wanted.view.or(saved.views.views.first());
    let question = Question::new(
        "rows",
        &json!({"in": wanted.place, "view": view, "kinds": wanted.kinds, "words": wanted.words, "month": wanted.month}),
    )?;
    if let Some(limit) = wanted.most {
        few(Some(limit), limit, MOST_ASKED)?;
    }
    let from: Option<GoOn> = question.after(cursor)?;
    let wanted = Wanted { from: from.as_ref().map_or(From::Start, From::Last), ..wanted };
    let Arranged { mut rows, ends, next, upto, bad } = arrange(caller, saved, &wanted)?;
    for (group, end) in rows.groups.iter_mut().zip(ends) {
        group.next = end.map(|end| question.next(&end)).transpose()?;
    }
    let is_cut = rows.groups.iter().any(|group| group.next.is_some());
    let next = next.map(|next| question.next(&next)).transpose()?;
    let part = Part::new(rows, next, upto, bad);
    Ok(if is_cut { part.cut_inside() } else { part })
}

fn arrange(caller: &Caller, saved: &Saved, wanted: &Wanted<'_>) -> Result<Arranged, Refused> {
    let below = |key: &Key| wanted.place.is_none_or(|place| key != place && key.is_within(place));
    let views = if saved.views.views.is_empty() {
        let repeats = |pages: &BTreeMap<Key, Line>| {
            repeats(&pages.iter().filter(|(key, _)| below(key)).map(|one| row(&one)).collect::<Vec<_>>())
        };
        vec![plain(caller.workspace.listing.look(caller, repeats)?)]
    } else {
        saved.views.views.clone()
    };
    let view = wanted.view.unwrap_or(&views[0]).clone();
    let last = if let From::Last(last) = wanted.from { Some(last) } else { None };
    let mut kinds = wanted.kinds.unwrap_or(&saved.views.kinds).clone();
    kinds.extend(last.into_iter().flat_map(|last| last.kinds.clone()));
    let words = factkeep_app::plain(wanted.words);
    let words: BTreeSet<&str> = words.split_whitespace().collect();
    caller.workspace.listing.look_at(caller, |pages, moment| {
        let all: Vec<(&Key, &Line)> = pages.iter().filter(|(key, _)| below(key)).collect();
        let rows: Vec<PageRow<'_>> = all.iter().map(row).collect();
        let columns = columns(&rows, &kinds);
        let has_value = |field: &&Field| match &field.held {
            FieldValue::Nothing => false,
            FieldValue::Many(words) => !words.is_empty(),
            FieldValue::One(_) | FieldValue::AsIs(_) => true,
        };
        let filled: BTreeSet<&str> = rows
            .iter()
            .flat_map(|row| row.fields.iter().filter(has_value))
            .map(|field| &*field.name)
            .collect();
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
            let newest =
                || groups.iter().rev().find_map(|group| group.name.as_ref()?.get(..7).map(str::to_owned));
            let before = last.and_then(|last| last.month.clone());
            before.or_else(|| wanted.month.map(str::to_owned)).or_else(newest)
        });
        let month = month.flatten();
        if let Some(month) = &month {
            groups.retain(|group| is_month(group, month));
        }
        let many = groups.len();
        let is_one = many == 1 && groups[0].name.is_none();
        let most = wanted.most.unwrap_or(if is_one { MOST_IN_ONE } else { MOST_ROWS });
        let mut from = 0;
        match &wanted.from {
            From::Start => {}
            From::Count(more) => {
                groups.retain(|group| group.name == more.group);
                from = more.from;
            }
            From::Last(GoOn { group: name, page: Some(page), .. }) => {
                let later = after(page, name.as_ref(), &found, &view, &columns);
                groups.retain(|group| group.name == *name);
                for group in &mut groups {
                    group.rows.retain(|row| later.contains(row.key));
                }
            }
            From::Last(GoOn { group: name, page: None, .. }) => {
                // The groups stand in the order of their names, so the last one is found among them also if it is gone.
                let named = |name: &str| Field {
                    name: view.by.clone().unwrap_or_default(),
                    held: FieldValue::One(name.into()),
                };
                let fields = name.as_deref().map(named);
                let last = fields.as_ref().and_then(|field| {
                    let free = View { only: Vec::new(), ..view.clone() };
                    let key = found.first()?.key;
                    let gone = PageRow { key, title: "", fields: std::slice::from_ref(field) };
                    let rows: Vec<_> = found.iter().copied().chain([gone]).collect();
                    let names: Vec<_> =
                        arranged(&rows, &free, &columns).into_iter().map(|group| group.name).collect();
                    let at = names.iter().position(|one| one == name)?;
                    Some(names[..=at].iter().cloned().collect::<BTreeSet<_>>())
                });
                groups.retain(|group| last.as_ref().is_some_and(|before| !before.contains(&group.name)));
            }
        }
        let counts: BTreeMap<Option<String>, usize> = arranged(&found, &view, &columns)
            .into_iter()
            .map(|group| (group.name, group.rows.len()))
            .collect();
        let used = view.sort.iter().filter_map(|sort| sort.field.as_ref()).chain(&view.by);
        let used: BTreeSet<&String> = used.chain(view.only.iter().map(|only| &only.field)).collect();
        let go_on = |group: Option<String>, page: Option<&PageRow<'_>>| GoOn {
            kinds: columns
                .iter()
                .filter(|one| used.contains(&one.name))
                .map(|one| (one.name.clone(), one.kind))
                .collect(),
            month: month.clone(),
            group,
            page: page.map(|page| LastRow {
                key: page.key.clone(),
                title: page.title.to_owned(),
                fields: page
                    .fields
                    .iter()
                    .filter(|field| used.contains(&field.name))
                    .map(|field| (field.name.clone(), told(&field.held)))
                    .collect(),
            }),
        };
        let next = groups.get(MOST_GROUPS - 1).filter(|_| groups.len() > MOST_GROUPS);
        let next = next.map(|group| go_on(group.name.clone(), None));
        let hide = |field: &str| view.hide.iter().any(|hidden| hidden == field);
        let shown = |row: &PageRow<'_>| {
            let page = pages.get(row.key)?.told();
            let fields = row.fields.iter().filter(|field| !hide(&field.name));
            Some(RowShown {
                key: row.key.clone(),
                page,
                fields: fields.map(|field| (field.name.clone(), told(&field.held))).collect(),
            })
        };
        let (groups, ends) = groups
            .iter()
            .take(MOST_GROUPS)
            .map(|group| {
                let rows: Vec<&PageRow<'_>> = group.rows.iter().skip(from).take(most).collect();
                let more = group.rows.len() > from.saturating_add(rows.len());
                let end = rows.last().filter(|_| more).map(|last| go_on(group.name.clone(), Some(last)));
                let rows = rows.into_iter().filter_map(shown).collect();
                let count = counts.get(&group.name).copied().unwrap_or_default();
                (RowGroup { name: group.name.clone(), count, rows, next: None }, end)
            })
            .unzip();
        let columns = columns.iter().map(|column| ColumnShown {
            name: column.name.clone(),
            kind: column.kind,
            empty: !filled.contains(column.name.as_str()),
            values: column.values.clone(),
        });
        let rows = Rows {
            groups,
            many,
            month: month.clone(),
            all: all.len(),
            total: found.len(),
            columns: columns.collect(),
            saw: saved.version,
            view: view.clone(),
            kinds: saved.views.kinds.clone(),
            views,
            writes: caller.who.role >= Role::Work,
            problem: saved.problem.map(str::to_owned),
        };
        Arranged { rows, ends, next, upto: moment.upto, bad: moment.bad(|key| is_listed(key) && below(key)) }
    })
}

/// The pages of a group that come after this one. It is put in as it was, so it holds its place also if it changed.
fn after(
    last: &LastRow,
    group: Option<&String>,
    rows: &[PageRow<'_>],
    view: &View,
    columns: &[Column],
) -> BTreeSet<Key> {
    let fields: Vec<Field> =
        last.fields.iter().map(|(name, held)| Field { name: name.clone(), held: held.held() }).collect();
    let page = PageRow { key: &last.key, title: &last.title, fields: &fields };
    let mut rows: Vec<PageRow<'_>> = rows.iter().filter(|row| *row.key != last.key).copied().collect();
    let at = rows.partition_point(|row| *row.key < last.key);
    rows.insert(at, page);
    let groups = arranged(&rows, view, columns);
    let group = groups.iter().find(|one| one.name.as_ref() == group);
    let later =
        group.into_iter().flat_map(|group| group.rows.iter().skip_while(|row| *row.key != last.key).skip(1));
    later.map(|row| row.key.clone()).collect()
}

/// The fields of this page whose values are a choice in the place where it stands, such as `status`.
pub(crate) fn repeated(caller: &Caller, page: &Key, own: &[Field]) -> Result<BTreeSet<String>, Refused> {
    if own.is_empty() {
        return Ok(BTreeSet::new());
    }
    let place = page.as_str().rsplit_once('/').map(|(place, _)| Key::parse(place)).transpose();
    let place = place.map_err(|error| Refused::invalid(error.to_string()))?;
    let saved = Saved::of(caller, place.as_ref())?;
    caller.workspace.listing.look(caller, |pages| {
        let below = |key: &Key| place.as_ref().is_none_or(|place| key != place && key.is_within(place));
        let all: Vec<(&Key, &Line)> = pages.iter().filter(|(key, _)| below(key)).collect();
        let columns = columns(&all.iter().map(row).collect::<Vec<_>>(), &saved.views.kinds);
        let choices =
            columns.into_iter().filter(|one| matches!(one.kind, FieldKind::Choice | FieldKind::Many));
        choices.map(|one| one.name).filter(|name| own.iter().any(|field| field.name == *name)).collect()
    })
}

fn row<'a>((key, line): &(&'a Key, &'a Line)) -> PageRow<'a> {
    PageRow { key, title: &line.title, fields: &line.fields }
}

fn values<'a>(fields: impl Iterator<Item = &'a Field>) -> Value {
    fields.map(|field| (field.name.clone(), json!(told(&field.held)))).collect::<Map<_, _>>().into()
}

/// What a property holds.
#[derive(Deserialize, JsonSchema, PartialEq, Serialize)]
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

impl PropertyValue {
    fn held(&self) -> FieldValue {
        match self {
            Self::Nothing(()) => FieldValue::Nothing,
            Self::One(word) => FieldValue::One(word.clone()),
            Self::Many(words) => FieldValue::Many(words.clone()),
            Self::AsIs { as_is } => FieldValue::AsIs(as_is.clone()),
        }
    }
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

/// The views that a collection has.
struct Saved {
    /// The version of what is stored, if there is something.
    version: Option<Version>,
    views: Views,
    /// Why the views cannot be read. Nobody is locked out by what stands there.
    problem: Option<&'static str>,
}

impl Saved {
    fn of(caller: &Caller, place: Option<&Key>) -> Result<Self, Refused> {
        let Some(record) = newest(caller, &views_of(place))? else {
            return Ok(Self { version: None, views: Views::default(), problem: None });
        };
        let views = Views::read(&record.fact);
        let problem = views.is_none().then_some(
            "the saved views of this collection cannot be read, so here is the plain one: save a view to replace them",
        );
        Ok(Self { version: Some(record.version), views: views.unwrap_or_default(), problem })
    }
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
    let Saved { version: now, views: before, problem } = Saved::of(caller, place.as_ref())?;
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
