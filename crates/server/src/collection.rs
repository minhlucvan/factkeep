//! The pages below one place as a collection: its views, and one property of a page.

use std::collections::{BTreeMap, BTreeSet};

use axum::http::StatusCode;
use factkeep_contract::{
    At, Body, Choice, Collection, CommitId, Condition, FieldKind, Key, Layout, Property, Recipe, Record,
    SavedView, Unreadable, Version, View, Views, is_today, is_type,
};
use factkeep_review::{
    Field, FieldValue, Gone, Group, PageRow, Said, Seen, answered, face_columns, fields, fits, repeats,
    said_of, seen, with_field, without,
};
use factkeep_team::shapes::Role;
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::api::lists::{Part, Question, few};
use crate::api::unknown::{misread, unknown};
use crate::caller::Caller;
use crate::editor::Property as OnPage;
use crate::editor::{TRIES, stands, write_from};
use crate::faces::Collections;
use crate::index::Line;
use crate::kinds::{Kinds, OfPage, with_worked};
use crate::listing::{Having, PageLine, Searched, having, if_known, is_listed, look as look_at_pages};
use crate::properties::{
    GoneShown, Kept, above, by_now, faster, in_words, is_unfit, joined, kept, meant, names, others, row,
    store, told_gone, with_kinds, with_words, without_order,
};
use crate::refused::Refused;
use crate::routes::may_write;
use crate::today::{may_change, not_begun, stands_now};

/// How many pages one group has at first, and in each further part.
const MOST_ROWS: usize = 50;
/// The same for a view without groups.
const MOST_IN_ONE: usize = 100;
/// How many pages of a group a program can ask for.
const MOST_ASKED: usize = 200;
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
    /// Only pages that have all these words. It finds what `find` finds.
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

/// The view that is looked at, and what the properties mean there.
struct Viewed {
    kept: Kept,
    /// The same with the plain view, if none is saved, and with the kinds that were asked for.
    now: Collection,
    view: SavedView,
    /// What the view asks for and nobody can answer.
    gone: Vec<Gone>,
    /// The one kind that was asked for.
    kind: Option<Key>,
    /// The rows, if a kind decides them. If the place is a kind, those are its pages, wherever they stand.
    of_kind: Option<BTreeSet<Key>>,
}

impl Viewed {
    fn of(
        caller: &Caller,
        (place, only): (Option<&Key>, Option<&str>),
        (sent, named): (Option<&Value>, Option<&str>),
        kinds: Option<&BTreeMap<String, FieldKind>>,
        is_without: bool,
    ) -> Result<Self, Refused> {
        let kept = kept(caller, place)?;
        let mut now = kept.now.clone();
        let (mut of_kind, mut kind) = (None, None);
        let own = place.filter(|place| is_type(place));
        if own.is_some() || now.gives.is_some() || only.is_some() {
            let kinds = Kinds::all(caller)?;
            now.properties = kinds.of_place(place, &now.properties);
            of_kind = own.map(|own| kinds.pages(own));
            kind = only.map(|only| kinds.named(only)).transpose()?;
            if let Some(kind) = &kind {
                let mut pages = kinds.pages(kind);
                pages.retain(|key| {
                    of_kind.as_ref().map_or_else(|| is_below(key, place), |of| of.contains(key))
                });
                of_kind = Some(pages);
            }
        }
        if now.views.is_empty() {
            let repeats = |pages: &BTreeMap<Key, Line>| {
                let below = pages.iter().filter(|(key, line)| is_row(key, line, place, of_kind.as_ref()));
                repeats(&below.map(|(key, line)| row(key, line)).collect::<Vec<_>>())
            };
            let plain = plain(look_at_pages(caller, repeats)?);
            now.views = vec![joined(&plain, None, &now.properties)];
        }
        let mut view = match sent {
            Some(sent) => asked(sent, &now)?,
            None => now.views.iter().find(|view| Some(&*view.name) == named).unwrap_or(&now.views[0]).clone(),
        };
        if let Some(kinds) = kinds {
            with_kinds(&mut now.properties, kinds);
        }
        let mut gone = factkeep_review::gone(&view, &now.properties);
        if is_without {
            view = without(&view, &gone);
            gone.clear();
        }
        Ok(Self { kept, now, view, gone, kind, of_kind })
    }

    /// The ids of the properties that the order needs, and of all that decide something.
    fn used(&self) -> (BTreeSet<&str>, BTreeSet<&str>) {
        fn asks<'a>(condition: &'a Condition, all: &mut BTreeSet<&'a str>) {
            match condition {
                Condition::All(inner) | Condition::Any(inner) => inner.iter().for_each(|one| asks(one, all)),
                Condition::Not(inner) => asks(inner, all),
                Condition::One(ask) => {
                    all.insert(&ask.property);
                }
            }
        }
        let sort = self.view.sort.iter().filter_map(|sort| sort.property.as_deref());
        let order: BTreeSet<&str> = sort.chain(self.view.by.as_deref()).collect();
        let mut all = order.clone();
        self.view.only.iter().for_each(|only| asks(only, &mut all));
        (order, all)
    }
}

/// Whether this page is a row of the collection. The page of a part only shows the others.
fn is_row(key: &Key, line: &Line, place: Option<&Key>, of_kind: Option<&BTreeSet<Key>>) -> bool {
    let is_here = of_kind.map_or_else(|| is_below(key, place), |pages| pages.contains(key));
    is_here && line.whole.is_none()
}

fn is_below(key: &Key, place: Option<&Key>) -> bool {
    place.is_none_or(|place| key != place && key.is_within(place))
}

/// Which of the pages in the view are wanted.
struct Wanted<'a> {
    place: Option<&'a Key>,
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
    /// The kinds of the properties that the view uses, by id. A new page must not change the order half way.
    kinds: BTreeMap<String, FieldKind>,
    month: Option<String>,
    last: Last,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Last {
    /// This page in this group.
    Page(Option<String>, LastRow),
    /// The whole group of a page that has nothing but its value.
    Group(LastRow),
    /// This page among those of which nobody can say whether they belong here.
    Unclear(Key),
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
    /// Empty if something is gone that the view asks for.
    groups: Vec<RowGroup>,
    /// How many groups there are.
    many: usize,
    /// The month of a calendar that is shown.
    month: Option<String>,
    /// How many pages the collection has.
    all: usize,
    /// How many of them have the words. The view can leave out some of these. Nothing if something is gone that the
    /// view asks for.
    total: Option<usize>,
    #[serde(flatten)]
    searched: Searched,
    /// The pages of which nobody can say whether they are in the view, because two of their fields are one property
    /// and say different things.
    #[serde(skip_serializing_if = "Option::is_none")]
    unclear: Option<Unclear>,
    /// What the view asks for and is gone.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    gone: Vec<GoneShown>,
    columns: Vec<ColumnShown>,
    /// The version of the collection, if something is saved.
    saw: Option<Version>,
    /// The view that is shown.
    view: SavedView,
    /// What is saved: the properties, and the views in their order.
    collection: Collection,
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

/// Pages that may be in the view.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Unclear {
    /// How many there are.
    count: usize,
    rows: Vec<RowShown>,
    /// Give this as `cursor` to get what comes after these. Without it, these are the last.
    #[serde(skip_serializing_if = "Option::is_none")]
    next: Option<String>,
}

/// One page of a collection.
#[derive(JsonSchema, Serialize)]
pub(crate) struct RowShown {
    key: Key,
    #[serde(flatten)]
    page: PageLine,
    /// The values under the words of now. A property that the page does not name is not there, and one that is empty on
    /// purpose is `null`.
    fields: BTreeMap<String, PropertyValue>,
    /// The properties for which the page has two words that say different things, with both.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    both: BTreeMap<String, Vec<FieldShown>>,
    /// The properties whose value here is not of their kind.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    unfit: Vec<String>,
}

/// One field as the page has it.
#[derive(JsonSchema, Serialize)]
pub(crate) struct FieldShown {
    name: String,
    held: PropertyValue,
}

/// A property that pages of the collection have, or that somebody described.
#[derive(JsonSchema, Serialize)]
pub(crate) struct ColumnShown {
    /// Its word in the pages.
    name: String,
    /// Its id. One that nobody described has its word there.
    id: String,
    /// What people call it.
    called: String,
    kind: FieldKind,
    /// Whether no page has a value there.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    empty: bool,
    /// The values to choose from, if they are few.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    values: Vec<String>,
    /// The choices that somebody described.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    choices: Vec<Choice>,
    /// How many pages have a value that is not of this kind.
    #[serde(skip_serializing_if = "is_none_unfit")]
    unfit: usize,
    /// The unit of its numbers.
    #[serde(skip_serializing_if = "Option::is_none")]
    unit: Option<String>,
    /// Whether its values are worked out, so that nobody writes them.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    worked_out: bool,
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde gives a reference")]
fn is_none_unfit(unfit: &usize) -> bool {
    *unfit == 0
}

/// The rows, and where each list in them goes on.
struct Arranged {
    rows: Rows,
    ends: Vec<Option<GoOn>>,
    unclear: Option<GoOn>,
    next: Option<GoOn>,
    upto: CommitId,
    bad: Vec<Unreadable>,
}

/// The same for the page of today, which knows a view by the words of the files.
pub(crate) fn look(caller: &Caller, look: &Look) -> Result<Value, Refused> {
    let place = look.place.as_ref();
    let which = (look.view.as_ref(), look.named.as_deref());
    let viewed = Viewed::of(caller, (place, None), which, look.kinds.as_ref(), look.without)?;
    let wanted = Wanted {
        place,
        words: &look.words,
        month: look.month.as_deref(),
        from: look.more.as_ref().map_or(From::Start, From::Count),
        most: None,
    };
    let rows = arrange(caller, &viewed, &wanted)?.rows;
    let Viewed { kept, now, view, .. } = &viewed;
    let worded = in_words(view, &now.properties);
    let mut answer = json!(rows);
    if !rows.gone.is_empty() {
        let line = |gone: &GoneShown| {
            let by = json!(gone.by);
            let by = by["person"].as_str().or_else(|| by["agent"].as_str());
            let by = by.map(|by| format!(" ({by} removed it)")).unwrap_or_default();
            format!("{}{by}", gone.message)
        };
        answer["problem"] = rows.gone.iter().map(line).collect::<Vec<_>>().join(". ").into();
    } else if worded.has_more && rows.problem.is_none() {
        let more = "this view asks or sorts by more than this page can show. All of it counts, and stays when you save";
        answer["problem"] = more.into();
    }
    answer["view"] = json!(worded.view);
    answer["kinds"] = json!(kinds(&kept.now.properties));
    answer["views"] = now.views.iter().map(|view| json!(in_words(view, &now.properties).view)).collect();
    Ok(answer)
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
    /// Only pages that have all these words. It finds what `find` finds.
    words: String,
    /// The month of a calendar, such as `2026-02`. Without it, the newest one.
    month: Option<String>,
    /// The `next` of a group, of `unclear` or of the answer. The answer has only what comes after it.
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
    /// Only pages of this kind, by the word that a page has for it, such as `variety`, or by its address,
    /// `types/variety`.
    kind: Option<String>,
    /// The view. One with an `id`, which may be empty, names properties by their ids, and one without by the words of
    /// the files. Without a view, the first saved one.
    #[schemars(schema_with = "either_view")]
    view: Option<Value>,
    /// What the values of the properties are, by the words of the files, instead of what is saved.
    kinds: Option<BTreeMap<String, FieldKind>>,
    /// Leaves out what the view asks for and is gone. Without it, such a view shows no pages.
    without: bool,
    /// Only pages that have all these words. It finds what `find` finds.
    words: String,
    /// The month of a calendar, such as `2026-02`. Without it, the newest one.
    month: Option<String>,
    /// The `next` of a group, of `unclear` or of the answer. The answer has only what comes after it.
    cursor: Option<String>,
    /// How many of each group, 1 to 200. Without it, 50, or 100 if there is one group.
    limit: Option<usize>,
}

fn either_view(made: &mut SchemaGenerator) -> Schema {
    let (saved, words) = (made.subschema_for::<SavedView>(), made.subschema_for::<View>());
    json_schema!({"anyOf": [saved, words, {"type": "null"}]})
}

pub(crate) fn named_part(caller: &Caller, ask: &RowsAsk) -> Result<Part<Rows>, Refused> {
    let place = ask.place.as_ref();
    let viewed = Viewed::of(caller, (place, None), (None, ask.view.as_deref()), None, false)?;
    if let Some(name) = &ask.view
        && !viewed.kept.now.views.iter().any(|view| view.name == *name)
    {
        let known = viewed.kept.now.views.iter().map(|view| &*view.name);
        let help = "`collection` in an answer without it names them, if there are some";
        return Err(unknown(StatusCode::NOT_FOUND, "view", name, known, help));
    }
    let (words, month) = (&*ask.words, ask.month.as_deref());
    let wanted = Wanted { place, words, month, from: From::Start, most: ask.limit };
    in_parts(caller, &viewed, wanted, ask.cursor.as_deref())
}

pub(crate) fn part(caller: &Caller, ask: &AskRows) -> Result<Part<Rows>, Refused> {
    let place = ask.place.as_ref();
    let (which, only) = ((ask.view.as_ref(), None), ask.kind.as_deref());
    let viewed = Viewed::of(caller, (place, only), which, ask.kinds.as_ref(), ask.without)?;
    has_all(caller, ask, &viewed)?;
    let (words, month) = (&*ask.words, ask.month.as_deref());
    let wanted = Wanted { place, words, month, from: From::Start, most: ask.limit };
    in_parts(caller, &viewed, wanted, ask.cursor.as_deref())
}

fn in_parts(
    caller: &Caller,
    viewed: &Viewed,
    wanted: Wanted<'_>,
    cursor: Option<&str>,
) -> Result<Part<Rows>, Refused> {
    // If someone saves the view anew, or another order of the choices, the word fits no more. What is hidden moves no
    // page.
    let view = SavedView { hide: Vec::new(), order: Vec::new(), ..viewed.view.clone() };
    let (_, used) = viewed.used();
    let properties: Vec<&Property> =
        viewed.now.properties.iter().filter(|one| used.iter().any(|id| names(id, one))).collect();
    let question = Question::new(
        "rows",
        &json!({
            "in": wanted.place, "kind": viewed.kind, "view": view, "properties": properties, "words": wanted.words,
            "month": wanted.month,
        }),
    )?;
    if let Some(limit) = wanted.most {
        few(Some(limit), limit, MOST_ASKED)?;
    }
    let from: Option<GoOn> = question.after(cursor)?;
    let wanted = Wanted { from: from.as_ref().map_or(From::Start, From::Last), ..wanted };
    let Arranged { mut rows, ends, unclear, next, upto, bad } = arrange(caller, viewed, &wanted)?;
    let word = |end: Option<GoOn>| end.map(|end| question.next(&end)).transpose();
    for (group, end) in rows.groups.iter_mut().zip(ends) {
        group.next = word(end)?;
    }
    if let Some(shown) = &mut rows.unclear {
        shown.next = word(unclear)?;
    }
    let is_cut = rows.groups.iter().any(|group| group.next.is_some())
        || rows.unclear.as_ref().is_some_and(|unclear| unclear.next.is_some())
        || rows.searched.common
        // No page at all would look like an answer.
        || !rows.gone.is_empty();
    let part = Part::new(rows, word(next)?, upto, bad);
    Ok(if is_cut { part.cut_inside() } else { part })
}

/// Refuses a view in words that asks for a property that no page has and nobody described. It would only look like an
/// answer.
fn has_all(caller: &Caller, ask: &AskRows, viewed: &Viewed) -> Result<(), Refused> {
    let view = ask.view.as_ref().filter(|view| view.get("id").is_none());
    let view = view.map(View::deserialize).transpose();
    let view = view.map_err(|error| misread("this is no view", &error.to_string()))?;
    // A page may lose a property between two parts, and what was begun goes on.
    if ask.cursor.is_some() {
        return Ok(());
    }
    let mut words: Vec<String> = ask.kinds.iter().flat_map(BTreeMap::keys).cloned().collect();
    if let Some(View { by, only, sort, hide, .. }) = view {
        words.extend(by);
        words.extend(only.into_iter().map(|only| only.field));
        words.extend(sort.and_then(|sort| sort.field));
        words.extend(hide);
    }
    look_at_pages(caller, |pages| {
        let below = || {
            pages.iter().filter(|(key, line)| is_row(key, line, ask.place.as_ref(), viewed.of_kind.as_ref()))
        };
        if below().next().is_none() {
            return Ok(());
        }
        let used = viewed.now.properties.iter().filter(|one| !one.removed);
        let mut known: BTreeSet<&str> =
            used.flat_map(|one| one.was.iter().chain([&one.field])).map(String::as_str).collect();
        known.extend(below().flat_map(|(_, line)| &line.fields).map(|field| &*field.name));
        let Some(word) = words.iter().find(|word| !known.contains(word.as_str())) else { return Ok(()) };
        Err(unknown(StatusCode::NOT_FOUND, "property", word, known, "look for its name in a page"))
    })?
}

fn arrange(caller: &Caller, viewed: &Viewed, wanted: &Wanted<'_>) -> Result<Arranged, Refused> {
    let Viewed { kept, now, view, gone, .. } = viewed;
    let last = if let From::Last(last) = wanted.from { Some(last) } else { None };
    let gone = if gone.is_empty() { Vec::new() } else { told_gone(caller, wanted.place, gone)? };
    let (order, used) = viewed.used();
    let Having { known, keys: having, searched } = having(caller, wanted.words)?;
    let pages = &known.pages;
    {
        let all: Vec<(&Key, &Line)> = pages
            .iter()
            .filter(|(key, line)| is_row(key, line, wanted.place, viewed.of_kind.as_ref()))
            .collect();
        // What is worked out stands in its row as if somebody had written it, so it is shown, sorted and filtered too.
        let worked = with_worked(caller, &known, all.iter().map(|(key, _)| *key))?;
        let rows: Vec<PageRow<'_>> = all
            .iter()
            .map(|&(key, line)| PageRow {
                fields: worked.get(key).map_or(&line.fields[..], |fields| &fields[..]),
                ..row(key, line)
            })
            .collect();
        let mut seen = seen(&rows, &now.properties);
        for one in &mut seen {
            if let Some(kind) = last.and_then(|last| last.kinds.get(&one.property.id)) {
                one.kind = *kind;
            }
        }
        let above = Collections::above(caller, all.iter().copied())?;
        // The view may ask for a word that nobody described, and then its column is there.
        let asked = Collection { views: vec![view.clone()], ..now.clone() };
        let is_taken = |word: &str| asked.takes(word) || above.takes(word);
        let looks = face_columns(rows.iter().map(|row| row.fields), &is_taken);
        seen.retain(|one| !looks.contains(&*one.property.field));
        let shown = Shown::new(view, &seen, pages, &above);
        let columns = shown.columns(&rows);
        let found: Vec<PageRow<'_>> = match having {
            None => rows,
            Some(having) => rows.into_iter().filter(|row| having.contains(row.key)).collect(),
        };
        // An empty table would look like an answer, and so would a number.
        let answer = answered(&found, view, &seen, &now.properties).ok();
        let total = answer.as_ref().map(|_| found.len());
        let answer = answer.unwrap_or_default();
        let (mut groups, mut maybe) = (answer.groups, answer.unclear);
        let count_unclear = maybe.len();
        let is_month = |group: &Group<'_>, month: &str| {
            group.name.as_ref().is_none_or(|day| day.get(..7) == Some(month))
        };
        let month = (view.layout == Layout::Calendar && total.is_some()).then(|| {
            let newest =
                || groups.iter().rev().find_map(|group| group.name.as_ref()?.get(..7).map(str::to_owned));
            let before = last.and_then(|last| last.month.clone());
            before.or_else(|| wanted.month.map(str::to_owned)).or_else(newest)
        });
        let month = month.flatten();
        if let Some(month) = &month {
            groups.retain(|group| is_month(group, month));
        }
        let mut from = 0;
        if let From::Count(more) = wanted.from {
            groups.retain(|group| group.name == more.group);
            from = more.from;
        }
        let many = groups.len();
        let is_one = many == 1 && groups[0].name.is_none();
        let most = wanted.most.unwrap_or(if is_one { MOST_IN_ONE } else { MOST_ROWS });
        let counts: BTreeMap<Option<String>, usize> =
            groups.iter().map(|group| (group.name.clone(), group.rows.len())).collect();
        // With the last page put in as it was, it holds its place also if it changed. The condition stays away from
        // it, so it needs only the values that the order needs.
        let free = SavedView { only: None, ..view.clone() };
        let with = |last: &LastRow, is_page: bool| {
            let held = last.fields.iter().map(|(name, held)| Field { name: name.clone(), held: held.held() });
            let fields: Vec<Field> = held.collect();
            let mut rows: Vec<PageRow<'_>> =
                found.iter().filter(|row| !is_page || *row.key != last.key).copied().collect();
            let at = rows.partition_point(|row| *row.key < last.key);
            rows.insert(at, PageRow { key: &last.key, title: &last.title, fields: &fields });
            let groups = answered(&rows, &free, &seen, &now.properties).unwrap_or_default().groups;
            let keys = |group: Group<'_>| {
                let after = group.rows.iter().skip_while(|row| *row.key != last.key).skip(1);
                (group.name, after.map(|row| row.key.clone()).collect::<BTreeSet<Key>>())
            };
            groups.into_iter().map(keys).collect::<Vec<_>>()
        };
        match last.map(|last| &last.last) {
            None => {}
            Some(Last::Page(name, page)) => {
                let later = with(page, true).into_iter().find(|(one, _)| one == name);
                let later = later.map(|(_, keys)| keys).unwrap_or_default();
                groups.retain(|group| group.name == *name);
                for group in &mut groups {
                    group.rows.retain(|row| later.contains(row.key));
                }
                maybe.clear();
            }
            Some(Last::Group(page)) => {
                // The groups have an order, so the last one is found among them also if it is gone.
                let names: Vec<_> = with(page, false).into_iter().map(|(name, _)| name).collect();
                let name = page.fields.iter().find_map(|(_, held)| match held {
                    PropertyValue::One(name) => Some(name),
                    _ => None,
                });
                let at = names.iter().position(|one| one.as_ref() == name).map_or(0, |at| at + 1);
                let before: BTreeSet<_> = names.into_iter().take(at).collect();
                groups.retain(|group| !before.contains(&group.name));
                maybe.clear();
            }
            Some(Last::Unclear(key)) => {
                groups.clear();
                maybe.retain(|row| row.key > key);
            }
        }
        let go_on = |last: Last| {
            let kinds = seen.iter().filter(|one| used.iter().any(|id| names(id, &one.property)));
            let kinds = kinds.map(|one| (one.property.id.clone(), one.kind)).collect();
            GoOn { kinds, month: month.clone(), last }
        };
        let is_ordered = |field: &&Field| {
            seen.iter()
                .any(|one| one.property.has(&field.name) && order.iter().any(|id| names(id, &one.property)))
        };
        let as_it_was = |row: &PageRow<'_>| LastRow {
            key: row.key.clone(),
            title: row.title.to_owned(),
            fields: row
                .fields
                .iter()
                .filter(is_ordered)
                .map(|one| (one.name.clone(), told(&one.held)))
                .collect(),
        };
        let next = groups.get(MOST_GROUPS - 1).filter(|_| groups.len() > MOST_GROUPS).and_then(|group| {
            let by = seen.iter().find(|one| view.by.as_ref().is_some_and(|by| names(by, &one.property)))?;
            // Any key does: the group alone counts.
            let key = found.first()?.key.clone();
            let name = PropertyValue::One(group.name.clone()?);
            let page = LastRow { key, title: String::new(), fields: vec![(by.property.field.clone(), name)] };
            Some(go_on(Last::Group(page)))
        });
        let (groups, ends) = groups
            .iter()
            .take(MOST_GROUPS)
            .map(|group| {
                let rows: Vec<&PageRow<'_>> = group.rows.iter().skip(from).take(most).collect();
                let more = group.rows.len() > from.saturating_add(rows.len());
                let end = rows.last().filter(|_| more);
                let end = end.map(|last| go_on(Last::Page(group.name.clone(), as_it_was(last))));
                let rows = rows.into_iter().filter_map(|row| shown.row(row)).collect();
                let count = counts.get(&group.name).copied().unwrap_or_default();
                (RowGroup { name: group.name.clone(), count, rows, next: None }, end)
            })
            .unzip();
        let few = wanted.most.unwrap_or(MOST_ROWS);
        let end = maybe.get(few.saturating_sub(1)).filter(|_| maybe.len() > few);
        let end = end.map(|row| go_on(Last::Unclear(row.key.clone())));
        let unclear = (!maybe.is_empty()).then(|| Unclear {
            count: count_unclear,
            rows: maybe.iter().take(few).filter_map(|row| shown.row(row)).collect(),
            next: None,
        });
        let rows = Rows {
            groups,
            many,
            month: month.clone(),
            all: all.len(),
            total,
            searched,
            unclear,
            gone,
            columns,
            saw: kept.saw,
            view: view.clone(),
            collection: without_order(&kept.now),
            writes: caller.who.role >= Role::Work,
            problem: kept.problem.clone(),
        };
        let bad = known.bad(|key| is_listed(key) && is_below(key, wanted.place));
        Ok(Arranged { rows, ends, unclear: end, next, upto: known.upto, bad })
    }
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
    above: &'a Collections,
    /// Which property each word in the pages means.
    places: BTreeMap<&'a str, usize>,
}

impl<'a> Shown<'a> {
    fn new(
        view: &'a SavedView,
        seen: &'a [Seen],
        pages: &'a BTreeMap<Key, Line>,
        above: &'a Collections,
    ) -> Self {
        let mut places: BTreeMap<&str, usize> = BTreeMap::new();
        for (at, one) in seen.iter().enumerate() {
            places.insert(&one.property.field, at);
        }
        for (at, one) in seen.iter().enumerate() {
            for word in &one.property.was {
                places.entry(word).or_insert(at);
            }
        }
        Self { view, seen, pages, above, places }
    }

    fn columns(&self, rows: &[PageRow<'_>]) -> Vec<ColumnShown> {
        let mut filled = BTreeSet::new();
        for field in rows.iter().flat_map(|row| row.fields) {
            let Some(at) = self.places.get(field.name.as_str()) else { continue };
            let said = said_of(&self.seen[*at].property, std::slice::from_ref(field));
            if matches!(said, Said::Held(_)) {
                filled.insert(*at);
            }
        }
        let told = |(at, Seen { property, kind, values, unfit }): (usize, &Seen)| ColumnShown {
            name: property.field.clone(),
            id: property.id.clone(),
            called: property.called().to_owned(),
            kind: *kind,
            empty: !filled.contains(&at),
            values: values.clone(),
            choices: property.choices.iter().filter(|one| !one.removed).cloned().collect(),
            unfit: *unfit,
            unit: property.unit.clone(),
            worked_out: property.is_worked_out(),
        };
        self.seen.iter().enumerate().map(told).collect()
    }

    /// A page with its values under the words of now.
    fn row(&self, row: &PageRow<'_>) -> Option<RowShown> {
        let (mut values, mut both, mut unfit) = (BTreeMap::new(), BTreeMap::new(), Vec::new());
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
                let as_is = all.iter().map(text).collect::<Vec<_>>().join(", ");
                values.insert(word.clone(), PropertyValue::AsIs { as_is });
                let all = all.iter().map(|one| FieldShown { name: one.name.clone(), held: told(&one.held) });
                both.insert(word.clone(), all.collect());
                continue;
            }
            if !fits(property, *kind, &field.held) {
                unfit.push(word.clone());
            }
            values.insert(word.clone(), told(&by_now(property, &field.held)));
        }
        Some(RowShown {
            key: row.key.clone(),
            page: self.above.line(row.key, self.pages.get(row.key)?),
            fields: values,
            both,
            unfit,
        })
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
pub(crate) fn on_page(
    caller: &Caller,
    page: &Key,
    own: &[Field],
    of: Option<&OfPage>,
) -> Result<Vec<OnPage>, Refused> {
    let kind = of.and_then(|of| of.kind.as_ref()).map(|has| &has.kind.at);
    if own.is_empty() && kind.is_none() {
        return Ok(Vec::new());
    }
    let properties = match of {
        Some(of) => of.kinds.of_page(page, kind),
        None => above(caller, page)?,
    };
    let place = page.as_str().rsplit_once('/').map(|(place, _)| Key::parse(place)).transpose();
    let place = place.map_err(|error| Refused::invalid(error.to_string()))?;
    let below = |key: &Key| place.as_ref().is_none_or(|place| key != place && key.is_within(place));
    // Without the other pages it only lacks what their values suggest, and the page opens all the same.
    let known = if_known(caller);
    let pages = known.iter().flat_map(|known| &known.pages);
    let rows = pages.filter(|(key, _)| below(key)).map(|(key, line)| row(key, line));
    let seen = seen(&rows.collect::<Vec<_>>(), &properties);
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
            has: None,
            fits: None,
            missing: false,
            by: None,
            at: None,
            waits: None,
            worked: None,
        };
        let Some(property) = meant(&properties, &field.name) else { return told_field };
        told_field.held = told(&by_now(property, &field.held));
        told_field.called = Some(property.called().to_owned()).filter(|called| *called != field.name);
        told_field.unfit = is_unfit(property, &field.held);
        told_field.has = of.map(|of| of.kinds.thing_of_page(kind, property));
        told_field.fits = of.and_then(|of| of.kinds.unfit(page, property, &field.held));
        told_field.unfit |= told_field.fits.is_some();
        told_field.both = others(property, own, &field.name).into_iter().map(str::to_owned).collect();
        told_field
    };
    let mut all: Vec<OnPage> = own.iter().map(told_field).collect();
    let Some((of, kind)) = of.zip(kind) else { return Ok(all) };
    let is_there = |property: &Property| own.iter().any(|field| property.has(&field.name));
    // What Factkeep needs of a task or a mandate does not stand in the text.
    let is_missing = |one: &&Property| !one.removed && !is_there(one) && !of.kinds.is_locked(kind, &one.id);
    let of_kind = of.kinds.properties(kind);
    all.extend(of_kind.iter().filter(is_missing).map(|property| OnPage {
        name: property.field.clone(),
        called: Some(property.called().to_owned()).filter(|called| *called != property.field),
        held: PropertyValue::Nothing(()),
        choice: matches!(property.kind, Some(FieldKind::Choice | FieldKind::Many | FieldKind::Status)),
        unfit: false,
        both: Vec::new(),
        has: Some(of.kinds.thing_of_page(Some(kind), property)),
        fits: None,
        missing: true,
        by: None,
        at: None,
        waits: None,
        worked: None,
    }));
    Ok(all)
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

pub(crate) fn newest(caller: &Caller, key: &Key) -> Result<Option<Record>, Refused> {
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
    let (written, _) = store(caller, place.as_ref(), kept.saw, after)?.ok_or_else(faster)?;
    Ok(json!({"saw": written}))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SetField {
    pub(crate) key: Key,
    pub(crate) name: String,
    /// The place whose collection the person looks at. Without it, the nearest one above the page counts.
    #[serde(default, rename = "in")]
    pub(crate) place: Option<Key>,
    /// What the person saw there: nothing, one value, or several.
    #[serde(default)]
    pub(crate) was: Value,
    #[serde(default)]
    pub(crate) now: Value,
    /// From what the value comes, in the words of whoever writes it.
    #[serde(default)]
    pub(crate) from: Option<String>,
}

/// Puts another value in one property. Every other byte of the page stays.
pub(crate) fn set_field(caller: &Caller, ask: &SetField) -> Result<Value, Refused> {
    let Put { version, text, properties } = put_field(caller, ask)?;
    Ok(json!({"key": ask.key, "version": version, "fields": by_words(&fields(&text), &properties)}))
}

/// A page after one of its properties was changed.
pub(crate) struct Put {
    pub(crate) version: Version,
    text: String,
    properties: Vec<Property>,
}

pub(crate) fn put_field(
    caller: &Caller,
    SetField { key, name, place, was, now, from }: &SetField,
) -> Result<Put, Refused> {
    may_write(&caller.who)?;
    may_change(caller, key)?;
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
    let from = from.as_ref().map(|words| Recipe::Formula { words: words.trim().to_owned() });
    if from.is_some() && is_today(key) {
        return Err(Refused::invalid("your Today keeps no sources: leave `from` out"));
    }
    let properties = meant_there(caller, key, place.as_ref())?;
    let undescribed = Property::by_word(name);
    let property = meant(&properties, name).unwrap_or(&undescribed);
    for _ in 0..TRIES {
        let (mut version, mut artifact, text) = stands_now(caller, key)?;
        stands(key, &artifact)?;
        let is_canvas = matches!(&artifact.body, Body::Canvas(_));
        let own = fields(&text);
        let used: Vec<&Field> = own.iter().filter(|field| property.has(&field.name)).collect();
        // An older page keeps its word. If it has two, the one that was named counts, and `was` says if that was meant.
        let field = used.iter().find(|field| field.name == *name).or_else(|| used.first());
        let word = field.map_or(&property.field, |field| &field.name);
        let held = field.map_or(FieldValue::Nothing, |field| field.held.clone());
        let new =
            with_field(&text, word, &wanted).map_err(|problem| Refused::invalid(problem.to_string()))?;
        let mut stored = &text;
        if held != wanted && by_now(property, &held) != wanted {
            let stands = json!(told(&by_now(property, &held)));
            if stands != *was && json!(told(&held)) != *was {
                let message =
                    "someone else changed this value while you did: look at theirs, and choose again";
                return Err(Refused::with(StatusCode::CONFLICT, "both", message, json!({"now": stands})));
            }
            // A page writes its own text. A canvas keeps its front matter in its body and stays a canvas.
            if is_canvas {
                if let Body::Canvas(canvas) = &mut artifact.body {
                    canvas.properties = new.clone();
                }
            } else {
                artifact.body = Body::Markdown(new.clone());
            }
            version = write_from(caller, key, version, &artifact, from.as_ref())?;
            stored = &new;
        } else if version.is_none() {
            return Err(not_begun());
        }
        if let Some(version) = version {
            let text = stored.clone();
            return Ok(Put { version, text, properties });
        }
    }
    Err(Refused::busy("many people change this page at this moment: try it again"))
}

/// What the words of a page mean, as a place shows it or as the page itself does.
pub(crate) fn meant_there(caller: &Caller, key: &Key, place: Option<&Key>) -> Result<Vec<Property>, Refused> {
    let stored = place.map(|place| kept(caller, Some(place))).transpose()?.map(|kept| kept.now);
    // Without the lists nobody can say its kind, and the value is written all the same.
    if if_known(caller).is_none() {
        return stored.map_or_else(|| above(caller, key), |now| Ok(now.properties));
    }
    let kinds = Kinds::for_change(caller, key, place)?;
    if let Some(now) = stored {
        return Ok(kinds.of_place(place, &now.properties));
    }
    let own = kinds.line(key).map(|line| line.fields.clone()).unwrap_or_default();
    let kind = kinds.kind(key, &own).map(|has| has.kind.at);
    Ok(kinds.of_page(key, kind.as_ref()))
}

/// The same for a page that says this, which it may not say yet.
pub(crate) fn meant_with(caller: &Caller, key: &Key, own: &[Field]) -> Result<Vec<Property>, Refused> {
    if if_known(caller).is_none() {
        return above(caller, key);
    }
    let kinds = Kinds::for_change(caller, key, None)?;
    let kind = kinds.kind(key, own).map(|has| has.kind.at);
    Ok(kinds.of_page(key, kind.as_ref()))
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
