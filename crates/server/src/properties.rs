//! What the properties of a collection are: the words of today's page for them, and each change of one.
//!
//! No change here writes a page. A name, a word, a type and a choice stand in the collection alone.

use std::collections::{BTreeMap, BTreeSet};

use axum::http::StatusCode;
use factkeep_contract::{
    Artifact, At, Author, Body, Choice, Collection, Condition, FactId, FieldKind, GivenType, Key, Only,
    Pointer, Property, SavedView, Sort, Timestamp, Version, View, Views, is_type, views_of,
};
use factkeep_review::{
    Field, FieldValue, Gone, PageRow, Said, Seen, fits, is_standard, put_after, said_of, seen, with_field,
    word_for,
};
use factkeep_team::shapes::{
    ChangeCollection, ChangedCollection, CollectionChange, FrameChange, PropertyFit, WorkOut,
};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::{Number, json};

use crate::api::unknown::unknown;
use crate::caller::Caller;
use crate::editor::{TRIES, history};
use crate::faces::is_an_agent;
use crate::index::Line;
use crate::keys::random;
use crate::kinds::changing::with_page;
use crate::kinds::{Kinds, no_kind};
use crate::listing::look;
use crate::refused::Refused;
use crate::routes::may_write;

const MOST_VIEWS: usize = 50;
const MOST_NAME: usize = 100;

/// What is kept for one place.
#[derive(Default)]
pub(crate) struct Kept {
    /// Its version, if there is one.
    pub(crate) saw: Option<Version>,
    pub(crate) now: Collection,
    /// Why it cannot be read. Then `now` is empty, and nobody is locked out by what stands there.
    pub(crate) problem: Option<String>,
    /// Whether a save would lose what stands there.
    is_locked: bool,
}

pub(crate) fn kept(caller: &Caller, place: Option<&Key>) -> Result<Kept, Refused> {
    let record = caller.store().read(&[views_of(place)], At::Latest)?.pop().flatten();
    let Some(record) = record else { return Ok(Kept::default()) };
    let saw = Some(record.version);
    let problem = match Collection::read(&record.fact) {
        Some(Ok(now)) => return Ok(Kept { saw, now, ..Kept::default() }),
        Some(Err(problem)) => problem.to_string(),
        None => "it holds something else".to_owned(),
    };
    // The first format has no such word, so whoever wrote it knew properties, and maybe more than we do.
    let is_locked = matches!(Artifact::read(&record.fact), Some(Ok(Artifact { body: Body::Json(data), .. })) if data.get("format").is_some());
    let help = if is_locked {
        "here is the plain view, and nothing can be saved here until it can be read again"
    } else {
        "here is the plain view: save a view to replace them"
    };
    let problem = format!("the saved views of this collection cannot be read ({problem}), so {help}");
    Ok(Kept { saw, now: Collection::default(), problem: Some(problem), is_locked })
}

impl Kept {
    /// Refuses if someone else was faster, or if a save would lose something.
    pub(crate) fn may_change(&self, saw: Option<Version>) -> Result<(), Refused> {
        if self.saw != saw {
            return Err(faster());
        }
        match &self.problem {
            Some(problem) if self.is_locked => {
                Err(Refused::new(StatusCode::CONFLICT, "unreadable", problem.clone()))
            }
            _ => Ok(()),
        }
    }
}

pub(crate) fn faster() -> Refused {
    let help = "someone else changed the views of this collection: look at them again, and then change them";
    Refused::new(StatusCode::CONFLICT, "conflict", help)
}

/// Where the collections above a page are kept, the nearest one first.
pub(crate) fn kept_above(page: &Key) -> Result<Vec<Key>, Refused> {
    let mut places = Vec::new();
    let mut rest = page.as_str();
    while let Some((place, _)) = rest.rsplit_once('/') {
        let place = Key::parse(place).map_err(|error| Refused::invalid(error.to_string()))?;
        places.push(views_of(Some(&place)));
        rest = &rest[..place.as_str().len()];
    }
    places.push(views_of(None));
    Ok(places)
}

/// The properties that count for a page: those of the nearest place above it that describes some.
pub(crate) fn above(caller: &Caller, page: &Key) -> Result<Vec<Property>, Refused> {
    let places = kept_above(page)?;
    let found = caller.store().read(&places, At::Latest)?;
    let collections = found.into_iter().flatten().filter_map(|record| Collection::read(&record.fact)?.ok());
    Ok(collections.map(|one| one.properties).find(|all| !all.is_empty()).unwrap_or_default())
}

/// The property that this word in a page means.
pub(crate) fn meant<'a>(properties: &'a [Property], word: &str) -> Option<&'a Property> {
    let used = || properties.iter().filter(|one| !one.removed);
    used().find(|one| one.field == word).or_else(|| used().find(|one| one.has(word)))
}

/// A value by the words of now, where a choice has a new one.
pub(crate) fn by_now(property: &Property, held: &FieldValue) -> FieldValue {
    let word = |word: &String| property.choice(word).map_or(word, |choice| &choice.word).clone();
    match held {
        FieldValue::One(one) => FieldValue::One(word(one)),
        FieldValue::Many(all) => FieldValue::Many(all.iter().map(word).collect()),
        FieldValue::Nothing | FieldValue::AsIs(_) => held.clone(),
    }
}

/// Whether a person said what the values are, and this one is something else.
pub(crate) fn is_unfit(property: &Property, held: &FieldValue) -> bool {
    let by_choices = || property.choices.iter().any(|one| !one.removed).then_some(FieldKind::Choice);
    property.kind.or_else(by_choices).is_some_and(|kind| !fits(property, kind, held))
}

/// Whether a view means this property by this id, or by this word if nobody described it.
pub(crate) fn names(id: &str, property: &Property) -> bool {
    Property::word_in(id).map_or(property.id == id, |word| property.has(word))
}

/// A view in the words of the files, which is all that today's page can show and save.
pub(crate) struct Worded {
    pub(crate) view: View,
    /// Whether the view asks or sorts by more than these words can say.
    pub(crate) has_more: bool,
}

/// Not a precedent: it goes when the new client of the app reads views by their ids.
pub(crate) fn in_words(view: &SavedView, properties: &[Property]) -> Worded {
    let word = |id: &String| match Property::word_in(id) {
        Some(word) => Some(word.to_owned()),
        None => properties.iter().find(|one| one.id == *id && !one.removed).map(|one| one.field.clone()),
    };
    let one = |condition: &Condition| {
        let Condition::One(ask) = condition else { return None };
        let field = word(&ask.property)?;
        let value = match &ask.choice {
            None => ask.value.clone(),
            Some(id) => {
                let property = properties.iter().find(|one| one.id == ask.property)?;
                property.choices.iter().find(|one| one.id == *id && !one.removed)?.word.clone()
            }
        };
        Some(Only { field, test: ask.test, value })
    };
    let only = match &view.only {
        None => Some(Vec::new()),
        Some(Condition::All(all)) => all.iter().map(one).collect(),
        Some(condition) => one(condition).map(|only| vec![only]),
    };
    let sort = view.sort.first().map(|first| match &first.property {
        None => Some(Sort { field: None, down: first.down }),
        Some(id) => word(id).map(|field| Sort { field: Some(field), down: first.down }),
    });
    let has_more = only.is_none() || view.sort.len() > 1 || sort.as_ref().is_some_and(Option::is_none);
    let view = View {
        name: view.name.clone(),
        layout: view.layout,
        by: view.by.as_ref().and_then(word),
        only: only.unwrap_or_default(),
        sort: sort.flatten(),
        hide: view.hide.iter().filter_map(word).collect(),
    };
    Worded { view, has_more }
}

/// A view that came in the words of the files. What the person did not change there stays as it is stored, also what
/// these words cannot say.
pub(crate) fn joined(sent: &View, stored: Option<&SavedView>, properties: &[Property]) -> SavedView {
    let from = Collection::from(Views { kinds: BTreeMap::new(), views: vec![sent.clone()] });
    let [mut new]: [SavedView; 1] =
        from.views.try_into().unwrap_or_else(|_| unreachable!("one view went in"));
    let Some(stored) = stored else { return new };
    let before = in_words(stored, properties).view;
    new.id.clone_from(&stored.id);
    new.order.clone_from(&stored.order);
    if sent.by == before.by {
        new.by.clone_from(&stored.by);
    }
    if sent.sort == before.sort {
        new.sort.clone_from(&stored.sort);
    }
    if sent.hide == before.hide {
        new.hide.clone_from(&stored.hide);
    }
    if sent.only == before.only {
        new.only.clone_from(&stored.only);
    } else if let (Some(asked), true) = (&stored.only, before.only.is_empty()) {
        // The page showed none of what is asked, so the person can only have added something.
        let added = new.only.take();
        let mut all = match asked {
            Condition::All(all) => all.clone(),
            other => vec![other.clone()],
        };
        match added {
            Some(Condition::All(added)) => all.extend(added),
            added => all.extend(added),
        }
        new.only = Some(Condition::All(all));
    }
    new
}

/// The stored view that one from the page was before: the one with its name, or the one that stood in its place and
/// whose name is gone.
fn before<'a>(at: usize, sent: &[View], stored: &'a [SavedView]) -> Option<&'a SavedView> {
    let is_kept = |one: &SavedView| sent.iter().any(|view| view.name == one.name);
    let named = stored.iter().find(|one| one.name == sent[at].name);
    named.or_else(|| stored.get(at).filter(|one| !is_kept(one)))
}

/// Everything from the page at once.
pub(crate) fn with_words(now: &Collection, Views { kinds, views }: &Views) -> Collection {
    let each = views.iter().enumerate();
    let views = each.map(|(at, view)| joined(view, before(at, views, &now.views), &now.properties)).collect();
    let mut after = Collection { views, ..now.clone() };
    with_kinds(&mut after.properties, kinds);
    after
}

/// Sets the types, by the words of the files. A property that is not named has none.
pub(crate) fn with_kinds(properties: &mut Vec<Property>, kinds: &BTreeMap<String, FieldKind>) {
    for property in properties.iter_mut().filter(|one| !one.removed) {
        property.kind = kinds.get(&property.field).copied();
    }
    for (word, kind) in kinds {
        if meant(properties, word).is_none() {
            properties.push(Property { kind: Some(*kind), ..Property::by_word(word) });
        }
    }
}

/// Ids that were never used: a part by chance, and a number for each one after another.
struct Ids(String, usize);

impl Ids {
    fn new() -> Result<Self, Refused> {
        Ok(Self(random()?[..12].to_owned(), 0))
    }

    fn next(&mut self) -> String {
        self.1 += 1;
        format!("{}-{}", self.0, self.1)
    }
}

/// Writes the collection in the format of now, with an id for each word that it names. `None` if someone else was faster.
pub(crate) fn store(
    caller: &Caller,
    place: Option<&Key>,
    saw: Option<Version>,
    now: Collection,
) -> Result<Option<(Version, Collection)>, Refused> {
    let (artifact, now) = as_page(place, now)?;
    let written = with_page(caller, place, saw, artifact)?;
    Ok(written.map(|written| (written, now)))
}

/// The collection in the format of now, as it is written.
pub(crate) fn as_page(place: Option<&Key>, mut now: Collection) -> Result<(Artifact, Collection), Refused> {
    let mut ids = Ids::new()?;
    now.describe(|| ids.next());
    let has_no_name = |view: &SavedView| view.name.trim().is_empty() || view.name.chars().count() > MOST_NAME;
    if now.views.len() > MOST_VIEWS {
        return Err(Refused::invalid(format!("a collection has at most {MOST_VIEWS} views")));
    }
    if now.views.iter().any(has_no_name) {
        return Err(Refused::invalid(format!("give each view a name of at most {MOST_NAME} letters")));
    }
    let names: BTreeSet<&str> = now.views.iter().map(|view| view.name.as_str()).collect();
    if names.len() < now.views.len() {
        return Err(Refused::invalid("two views have the same name: give one of them another"));
    }
    if let Some(problem) = now.problem().or_else(|| now.clash()) {
        return Err(Refused::invalid(problem));
    }
    now.format = now.needs();
    if let Some(problem) = now.kind.problem() {
        return Err(Refused::invalid(problem));
    }
    let title = format!("The views of {}", place.map_or("the space", Key::as_str));
    let body = Body::Json(json!(now));
    let artifact = Artifact { title, body, cites: Vec::new(), from_file: None, trashed: false, asks: None };
    Ok((artifact, now))
}

/// Changes the collection, or tries it, and says how many values fit before and after.
pub(crate) fn change(caller: &Caller, ask: &ChangeCollection) -> Result<ChangedCollection, Refused> {
    may_write(&caller.who)?;
    // Where a page goes is said by the page before it, and one setting of a page leaves the others. Both fit any version,
    // so if someone else is faster, it is done anew.
    let is_free = matches!(ask.what, CollectionChange::Put { .. } | CollectionChange::Page(_));
    if let CollectionChange::Page(_) = ask.what {
        only_a_person(caller)?;
    }
    if ask.saw.is_none() && is_free {
        for _ in 0..TRIES {
            let kept = kept(caller, ask.place.as_ref())?;
            if let Some(problem) = &kept.problem {
                let help = format!("{problem}. Until then this cannot be changed either");
                return Err(Refused::new(StatusCode::CONFLICT, "unreadable", help));
            }
            if let Some(changed) = changed(caller, ask, &kept)? {
                return Ok(changed);
            }
        }
        return Err(Refused::busy("many people change this collection at this moment: try it again"));
    }
    let kept = kept(caller, ask.place.as_ref())?;
    kept.may_change(ask.saw)?;
    changed(caller, ask, &kept)?.ok_or_else(faster)
}

/// How a page is shown is for people, with their own key. The team refuses agents too, in every other way that writes.
pub(crate) fn only_a_person(caller: &Caller) -> Result<(), Refused> {
    if caller.key.is_own() {
        return Ok(());
    }
    let help = "how a page is shown is for a person alone: ask one to do it in the app";
    Err(Refused::new(StatusCode::FORBIDDEN, "forbidden", help))
}

/// The change of what is kept, or `None` if someone else was faster.
fn changed(
    caller: &Caller,
    ChangeCollection { place, is_try, what, .. }: &ChangeCollection,
    kept: &Kept,
) -> Result<Option<ChangedCollection>, Refused> {
    let mut ids = Ids::new()?;
    let kind = place.as_ref().filter(|place| is_type(place));
    // Most places have nothing to do with kinds.
    let needs = kind.is_some() || kept.now.gives.is_some();
    let kinds = needs.then(|| Kinds::all(caller)).transpose()?;
    let kinds = kinds.as_ref();
    if let Some(kind) =
        kind.filter(|kind| !is_standard(kind) && kinds.is_none_or(|all| all.line(kind).is_none()))
    {
        return Err(no_kind(kind));
    }
    let of_kind = kind.zip(kinds).map(|(kind, kinds)| kinds.pages(kind));
    let stored = kept;
    let kept = &Kept {
        now: Collection {
            properties: kinds.map_or_else(
                || kept.now.properties.clone(),
                |kinds| kinds.of_kind(kind, &kept.now.properties),
            ),
            ..kept.now.clone()
        },
        ..Kept::default()
    };
    let (mut after, before_fit, after_fit) = look(caller, |pages| {
        if let CollectionChange::Put { page, after } = what {
            let pages = placed(pages, place.as_ref(), &kept.now.pages, page, after.as_ref())?;
            return Ok((Collection { pages, ..kept.now.clone() }, None, None));
        }
        if let CollectionChange::Page(change) = what {
            let there = place.as_ref().filter(|place| pages.keys().any(|key| key.is_within(place)));
            let help = "name in `in` the page or the folder that shall look like this: there is none at this address";
            there.ok_or_else(|| Refused::not_found(help))?;
            if let FrameChange::Program(Some(name)) = change {
                let is_fit = name.trim() == name
                    && (1..=MOST_NAME).contains(&name.chars().count())
                    && !name.contains(char::is_control);
                if !place.as_ref().is_some_and(is_an_agent) || !is_fit {
                    return Err(Refused::invalid(format!(
                        "`program` is for an agent: name one in `in`, and the program in one line of at most \
                         {MOST_NAME} letters"
                    )));
                }
            }
            let mut now = kept.now.clone();
            change.clone().set(&mut now.page);
            return Ok((now, None, None));
        }
        if let CollectionChange::Gives { kind } = what {
            let place = place.as_ref().filter(|place| !is_type(place));
            place.ok_or_else(|| Refused::invalid("name in `in` a place that is no kind"))?;
            let gives = kind.as_ref().map(|kind| known_kind(pages, kind).map(GivenType::Type)).transpose()?;
            return Ok((Collection { gives, ..kept.now.clone() }, None, None));
        }
        if let Some(kinds) = kinds.filter(|_| kind.is_none()) {
            let all = kinds.of_place(place.as_ref(), &kept.now.properties);
            if let CollectionChange::Views(views) = what {
                // A view of a place can ask for what the kind of its pages has.
                let mut after = Collection { properties: all, ..kept.now.clone() };
                with_views(&mut after, views)?;
                return Ok((Collection { properties: kept.now.properties.clone(), ..after }, None, None));
            }
            let is_named = |one: &&Property| what.property() == Some(&one.id);
            let own = || kept.now.properties.iter().any(|one| is_named(&one));
            if let Some(one) = all.iter().find(is_named).filter(|_| !own()) {
                let gives = kinds.given(place.as_ref()).map(|kind| format!(" `{kind}`")).unwrap_or_default();
                let help =
                    format!("{} belongs to the kind of these pages{gives}: change it there", one.called());
                return Err(Refused::invalid(help));
            }
        }
        let below = |key: &Key| match &of_kind {
            Some(pages) => pages.contains(key),
            None => place.as_ref().is_none_or(|place| key != place && key.is_within(place)),
        };
        let rows: Vec<PageRow<'_>> =
            pages.iter().filter(|(key, _)| below(key)).map(|(key, line)| row(key, line)).collect();
        let seen_before = seen(&rows, &kept.now.properties);
        let mut after = kept.now.clone();
        if let CollectionChange::LeadsTo { kind: Some(kind), .. } = what {
            known_kind(pages, kind)?;
        }
        let Some(at) = with(&mut after, what, &seen_before, &mut ids)? else {
            return Ok::<_, Refused>((after, None, None));
        };
        let property = &after.properties[at];
        let was = kept.now.properties.get(at).map_or_else(
            || seen_before.iter().find(|one| property.has(&one.property.field)),
            |property| seen_before.iter().find(|one| one.property == *property),
        );
        let seen_after = seen(&rows, &after.properties);
        let is = seen_after.iter().find(|one| one.property == *property);
        let [was, is] = [was, is].map(|one| one.map(|one| counted(&rows, one)));
        Ok((after, was, is))
    })??;
    let is_worked_out = |one: &Property| !one.removed && one.is_worked_out();
    if kind.is_none() && after.properties.iter().any(is_worked_out) {
        let help = "only a kind has values that are worked out: name in `in` the page of the kind, such as `types/variety`";
        return Err(Refused::invalid(help));
    }
    if let Some((kind, kinds)) = kind.zip(kinds) {
        let is_other = |one: &&Property| kinds.is_locked(kind, &one.id) && !after.properties.contains(one);
        if let Some(one) = kept.now.properties.iter().find(is_other) {
            let help = format!(
                "Factkeep itself needs {}, so it stays as it is. You can add other things",
                one.called()
            );
            return Err(Refused::invalid(help));
        }
        // A formula names ids, so the properties that have none yet get theirs first.
        if after.needs() == Collection::WORKED {
            after.describe(|| ids.next());
        }
        // A try says it too, and not only the save.
        if let Some(problem) = after.problem() {
            return Err(Refused::invalid(problem));
        }
        kinds.settle(kind, &kept.now, &mut after)?;
    }
    let mut answer = ChangedCollection {
        saw: stored.saw,
        tried: *is_try,
        before: before_fit,
        after: after_fit,
        collection: None,
    };
    if !is_try && after != kept.now {
        let Some((written, now)) = store(caller, place.as_ref(), stored.saw, after)? else { return Ok(None) };
        answer.saw = Some(written);
        answer.collection = Some(without_order(&now));
    }
    Ok(Some(answer))
}

/// The kind at this address, as others lead to it.
fn known_kind(pages: &BTreeMap<Key, Line>, kind: &Key) -> Result<Pointer, Refused> {
    let id = pages.get(kind).filter(|_| is_type(kind)).map(|line| line.id.clone());
    if id.is_none() && !is_standard(kind) {
        return Err(Refused::not_found("there is no such kind: choose one of those on the page Kinds"));
    }
    Ok(Pointer { id, key: kind.clone() })
}

/// A collection as an answer has it. The order of the pages is the order of `pages`, and the ids here could name one that
/// this reader does not see.
pub(crate) fn without_order(now: &Collection) -> Collection {
    Collection { pages: Vec::new(), ..now.clone() }
}

/// The order of the pages directly below a place, after one of them went somewhere else.
fn placed(
    pages: &BTreeMap<Key, Line>,
    place: Option<&Key>,
    order: &[String],
    page: &FactId,
    after: Option<&FactId>,
) -> Result<Vec<String>, Refused> {
    let is_child =
        |key: &&Key| key.as_str().rsplit_once('/').map(|(place, _)| place) == place.map(Key::as_str);
    let ids: Vec<String> =
        pages.iter().filter(|(key, _)| is_child(key)).map(|(_, line)| line.id.to_string()).collect();
    let by_name: Vec<&str> = ids.iter().map(String::as_str).collect();
    let after = after.map(ToString::to_string);
    put_after(order, &by_name, &page.to_string(), after.as_deref()).ok_or_else(|| {
        Refused::not_found("one of these two is no page directly below this place, or both are the same: read the list again")
    })
}

pub(crate) fn row<'a>(key: &'a Key, line: &'a Line) -> PageRow<'a> {
    PageRow { key, title: &line.title, fields: &line.fields }
}

/// How many pages have the property, a value that does not fit, and two words that say different things.
fn counted(rows: &[PageRow<'_>], seen: &Seen) -> PropertyFit {
    let (mut pages, mut both) = (0, 0);
    for row in rows {
        let said = said_of(&seen.property, row.fields);
        pages += usize::from(said != Said::Missing);
        both += usize::from(matches!(said, Said::Both(_)));
    }
    PropertyFit { kind: seen.kind, pages, unfit: seen.unfit, both }
}

/// Does one change, and says where the property stands that it was about.
fn with(
    all: &mut Collection,
    what: &CollectionChange,
    seen: &[Seen],
    ids: &mut Ids,
) -> Result<Option<usize>, Refused> {
    let at = match what {
        CollectionChange::Put { .. } | CollectionChange::Page(_) | CollectionChange::Gives { .. } => {
            return Ok(None);
        }
        CollectionChange::Add { name, kind } => {
            let name = said(name)?;
            let field = new_word(&name, &all.properties, seen);
            let name = Some(name).filter(|name| *name != field);
            all.properties.push(Property {
                id: ids.next(),
                name,
                field,
                kind: Some(*kind),
                ..Property::default()
            });
            all.properties.len() - 1
        }
        CollectionChange::AddWorkedOut { name, how } => {
            let name = said(name)?;
            let field = new_word(&name, &all.properties, seen);
            let name = Some(name).filter(|name| *name != field);
            let mut property = Property { id: ids.next(), name, field, ..Property::default() };
            worked_out(&mut property, Some(how));
            all.properties.push(property);
            all.properties.len() - 1
        }
        CollectionChange::BringBack { property } => {
            let at = all.properties.iter().position(|one| one.id == *property);
            at.ok_or_else(|| Refused::not_found("this collection never had such a property"))?
        }
        CollectionChange::Views(views) => {
            with_views(all, views)?;
            return Ok(None);
        }
        CollectionChange::Rename { property, .. }
        | CollectionChange::Word { property, .. }
        | CollectionChange::Type { property, .. }
        | CollectionChange::Choice { property, .. }
        | CollectionChange::AddChoice { property, .. }
        | CollectionChange::RemoveChoice { property, .. }
        | CollectionChange::Choices { property, .. }
        | CollectionChange::WorkOut { property, .. }
        | CollectionChange::Unit { property, .. }
        | CollectionChange::Needed { property, .. }
        | CollectionChange::Limits { property, .. }
        | CollectionChange::LeadsTo { property, .. }
        | CollectionChange::Remove { property } => find(all, property, seen)?,
    };
    let property = &mut all.properties[at];
    match what {
        CollectionChange::Rename { name, .. } => {
            let name = name.trim();
            property.name = if name.is_empty() || name == property.field { None } else { Some(said(name)?) };
        }
        CollectionChange::Word { field, .. } => {
            let field = said(field)?;
            let try_it = with_field("", &field, &FieldValue::One("x".into()));
            try_it.map_err(|problem| Refused::invalid(problem.to_string()))?;
            renamed(&mut property.field, &mut property.was, field);
        }
        CollectionChange::Type { .. } if property.is_worked_out() => {
            let help = "what this gives says its type: change its formula, or let people write it by hand again first";
            return Err(Refused::invalid(help));
        }
        CollectionChange::Type { kind, .. } => property.kind = *kind,
        CollectionChange::WorkOut { how, .. } => worked_out(property, how.as_ref()),
        CollectionChange::Unit { unit: Some(_), .. }
            if property.kind.is_some_and(|kind| kind != FieldKind::Number) =>
        {
            return Err(Refused::invalid("only a number has a unit: give it the type number first"));
        }
        CollectionChange::Unit { unit, .. } => property.unit = unit.as_deref().map(said).transpose()?,
        CollectionChange::Choice { choice, word, .. } => {
            describe_choices(property, seen, ids);
            let choice = choice_of(property, choice)?;
            renamed(&mut choice.word, &mut choice.was, said(word)?);
        }
        CollectionChange::AddChoice { word, .. } => {
            describe_choices(property, seen, ids);
            property.choices.push(Choice { id: ids.next(), word: said(word)?, ..Choice::default() });
        }
        CollectionChange::RemoveChoice { choice, .. } => {
            describe_choices(property, seen, ids);
            choice_of(property, choice)?.removed = true;
        }
        CollectionChange::Remove { .. } => property.removed = true,
        CollectionChange::BringBack { .. } => property.removed = false,
        CollectionChange::Needed { is, .. } => property.needed = *is,
        CollectionChange::Limits { min, max, .. } => {
            let number = |one: &Option<Number>| one.as_ref().and_then(Number::as_f64);
            if number(min).zip(number(max)).is_some_and(|(min, max)| min > max) {
                return Err(Refused::invalid("the least is more than the most: turn them round"));
            }
            (property.min, property.max) = (min.clone(), max.clone());
        }
        CollectionChange::Choices { words, .. } => {
            describe_choices(property, seen, ids);
            with_choices(property, words, ids)?;
        }
        CollectionChange::LeadsTo { kind, .. } => {
            property.to = kind.clone().map(|key| Pointer { id: None, key });
        }
        CollectionChange::Put { .. }
        | CollectionChange::Page(_)
        | CollectionChange::Views(_)
        | CollectionChange::Gives { .. }
        | CollectionChange::AddWorkedOut { .. }
        | CollectionChange::Add { .. } => {}
    }
    // A try says it too, and not only the save.
    all.clash().map_or(Ok(Some(at)), |clash| Err(Refused::invalid(clash)))
}

/// Says where the values come from. The unit of another formula goes with it, and one that a person chose stays: 90 % must
/// not stand there as 90 kg.
fn worked_out(property: &mut Property, how: Option<&WorkOut>) {
    if property.is_worked_out() && how.is_some() {
        property.unit = None;
    }
    (property.formula, property.from) = match how {
        Some(WorkOut::Formula(text)) => (Some(text.clone()), None),
        Some(WorkOut::From(from)) => (None, Some(from.clone())),
        None => (None, None),
    };
}

/// Offers these words in this order. One that is there keeps its id, and one that is missing is offered no longer.
fn with_choices(property: &mut Property, words: &[String], ids: &mut Ids) -> Result<(), Refused> {
    let mut old = std::mem::take(&mut property.choices);
    for word in words {
        let word = said(word)?;
        if property.choices.iter().any(|one| one.word == word) {
            continue;
        }
        let known = old.iter().position(|one| one.word == word);
        property.choices.push(match known {
            Some(at) => Choice { removed: false, ..old.remove(at) },
            None => Choice { id: ids.next(), word, ..Choice::default() },
        });
    }
    property.choices.extend(old.into_iter().map(|one| Choice { removed: true, ..one }));
    Ok(())
}

/// A word in the pages for a new property with this name, which means nothing else there.
fn new_word(name: &str, properties: &[Property], seen: &[Seen]) -> String {
    let is_taken = |word: &str| {
        properties.iter().any(|one| one.has(word)) || seen.iter().any(|one| one.property.has(word))
    };
    word_for(name, is_taken)
}

/// Puts another word in the place of one. The one of before still counts.
fn renamed(now: &mut String, was: &mut Vec<String>, new: String) {
    if *now == new {
        return;
    }
    was.retain(|word| *word != new);
    was.push(std::mem::replace(now, new));
}

fn find(all: &mut Collection, named: &str, seen: &[Seen]) -> Result<usize, Refused> {
    let Some(word) = Property::word_in(named) else { return find_id(all, named) };
    let known = meant(&all.properties, word).map(|found| found.id.clone());
    if let Some(id) = known {
        return find_id(all, &id);
    }
    // A slip must not make a property that no page has.
    if !seen.iter().any(|one| one.property.field == word) {
        let known = seen.iter().map(|one| &*one.property.field);
        return Err(unknown(StatusCode::NOT_FOUND, "property", word, known, "look for its name in a page"));
    }
    all.properties.push(Property::by_word(word));
    Ok(all.properties.len() - 1)
}

fn find_id(all: &Collection, id: &str) -> Result<usize, Refused> {
    let place = all.properties.iter().position(|one| one.id == id && !one.removed);
    place.ok_or_else(|| {
        Refused::not_found("this collection has no such property, or it was removed: look at it again")
    })
}

/// Gives each value that there is to choose an entry, before the first of them is changed. Else the others would no
/// longer be choices.
fn describe_choices(property: &mut Property, seen: &[Seen], ids: &mut Ids) {
    if !property.choices.is_empty() {
        return;
    }
    let values = seen.iter().find(|one| one.property.field == property.field).map(|one| &one.values);
    let choice = |word: &String| Choice { id: ids.next(), word: word.clone(), ..Choice::default() };
    property.choices = values.into_iter().flatten().map(choice).collect();
}

fn choice_of<'a>(property: &'a mut Property, named: &str) -> Result<&'a mut Choice, Refused> {
    let used = || property.choices.iter().filter(|one| !one.removed);
    let is_it = |one: &Choice| !one.removed && (one.id == named || one.word == named);
    if !used().any(is_it) {
        let known = used().map(|one| &*one.word);
        let help = "look at the property again, because it may have been removed";
        return Err(unknown(StatusCode::NOT_FOUND, "choice", named, known, help));
    }
    let found = property.choices.iter_mut().find(|one| is_it(one));
    found.ok_or_else(|| Refused::broken("a choice was there and is not"))
}

/// One line that a person can read.
fn said(word: &str) -> Result<String, Refused> {
    let word = word.trim();
    if word.is_empty() || word.chars().count() > MOST_NAME || word.chars().any(char::is_control) {
        return Err(Refused::invalid(format!("write one line with 1 to {MOST_NAME} letters")));
    }
    Ok(word.to_owned())
}

/// Takes these views. One that changed can only ask for what is there.
fn with_views(all: &mut Collection, views: &[SavedView]) -> Result<(), Refused> {
    if views.is_empty() {
        return Err(Refused::invalid("a collection has at least one view"));
    }
    for view in views.iter().filter(|view| !all.views.contains(view)) {
        if !view.id.is_empty() && !all.views.iter().any(|one| one.id == view.id) {
            let help =
                format!("there is no view with the id of `{}`: leave it empty for a new view", view.name);
            return Err(Refused::invalid(help));
        }
        if let Some(gone) = factkeep_review::gone(view, &all.properties).first() {
            return Err(Refused::invalid(gone.to_string()));
        }
    }
    let after = Collection { views: views.to_vec(), ..all.clone() };
    if let Some(problem) = after.problem() {
        return Err(Refused::invalid(problem));
    }
    *all = after;
    Ok(())
}

/// Something that a view asks for and is gone.
#[derive(JsonSchema, Serialize)]
pub(crate) struct GoneShown {
    /// What it is, and what to do.
    pub(crate) message: String,
    /// Who removed it, if that is known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) by: Option<Author>,
    /// When.
    #[serde(skip_serializing_if = "Option::is_none")]
    at: Option<Timestamp>,
}

/// What is gone, in words, and who removed it.
pub(crate) fn told_gone(
    caller: &Caller,
    place: Option<&Key>,
    gone: &[Gone],
) -> Result<Vec<GoneShown>, Refused> {
    let history = history(caller, &views_of(place))?;
    let told = gone.iter().map(|gone| {
        let mut told = GoneShown { message: gone.to_string(), by: None, at: None };
        // The first of the last versions without it is the one that took it away.
        let without = history.iter().rev().take_while(|record| {
            Collection::read(&record.fact).and_then(Result::ok).is_some_and(|then| is_removed(&then, gone))
        });
        if let Some(record) = without.last() {
            told.by = Some(record.by.clone());
            told.at = Some(record.recorded_at);
        }
        told
    });
    Ok(told.collect())
}

fn is_removed(then: &Collection, gone: &Gone) -> bool {
    let find = |id: &str| then.properties.iter().find(|one| one.id == id);
    match gone {
        Gone::Property { id, .. } => find(id).is_some_and(|one| one.removed),
        Gone::Choice { id, property, .. } => {
            find(property).is_some_and(|one| one.choices.iter().any(|one| one.id == *id && one.removed))
        }
        Gone::Double { .. } => false,
    }
}

/// The other fields of a page that are the same property and say something else.
pub(crate) fn others<'a>(property: &Property, own: &'a [Field], name: &str) -> Vec<&'a str> {
    match said_of(property, own) {
        Said::Both(all) => all.into_iter().map(|one| one.name.as_str()).filter(|one| *one != name).collect(),
        Said::Missing | Said::Empty | Said::Held(_) => Vec::new(),
    }
}
