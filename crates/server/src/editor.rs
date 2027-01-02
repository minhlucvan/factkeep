//! The routes of the editor in the web app: opening a page and saving it.

use std::collections::BTreeMap;

use axum::http::StatusCode;
use factkeep_contract::{
    Artifact, Asks, At, Author, Body, CommitId, Face, Fact, Frame, FromFile, Key, Kind,
    Property as Described, Recipe, Record, Status, Timestamp, Version, is_desk, is_today, views_of,
};
use factkeep_review::{
    Clash, FieldValue, Worked, beside_fields, field, fields, from_editor, joined, to_editor, with_field,
    with_fields_of,
};
use factkeep_team::Error;
use factkeep_team::shapes::{
    CanvasPageShown, KindOfPage, KindProperty, LedHere, LockedPage, Made, PageOfJob, Push, Pushed, Role,
    Unfit, ValueWaits, WorkPage,
};
use pollster::block_on;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::Server;
use crate::caller::Caller;
use crate::collection::{PropertyValue, meant_with, on_page};
use crate::faces::{Collections, look_of};
use crate::holds::{self, Holds};
use crate::in_step::{self, PageRound};
use crate::kinds::changing::standard_page;
use crate::kinds::{self, OfPage};
use crate::listing::{LeadsTo, is_build, is_listed, leads};
use crate::properties::{above, meant};
use crate::refused::Refused;
use crate::routes::may_write;
use crate::today::{begun, may_change, not_begun, own_today};
use crate::values::{Texts, waiting};

/// How often to join anew if someone else saves in the same moment.
pub(crate) const TRIES: usize = 20;
/// For so many milliseconds do the versions of one person count as one change.
const AT_ONCE: u64 = 10 * 60_000;

/// The page at one version, or the newest one.
pub(crate) fn open(server: &Server, caller: &Caller, query: &str) -> Result<InApp, Refused> {
    let key = field(query, "key").unwrap_or_default();
    let key = Key::parse(&key).map_err(|error| Refused::invalid(error.to_string()))?;
    let version = field(query, "version").map(|version| version.parse().map(Version));
    let version = version.transpose().map_err(|_| Refused::invalid("`version` is a number"))?;
    let page = opened(server, caller, &key, version)?;
    let job = block_on(caller.workspace.team.job_of_page(&caller.who, &page.shown.key))?;
    let work = block_on(caller.workspace.team.page_of_work(&caller.who, &page.shown.key))?;
    let view_on_top = view_on_top(caller, &page)?;
    Ok(InApp { page, job, work, view_on_top })
}

/// The view that stands on top of this page. The view is the one of now, so an old version and the trash have none.
pub(crate) fn view_on_top(caller: &Caller, page: &Opened) -> Result<Option<Key>, Refused> {
    let is_now = page.shown.version == page.shown.newest && !page.trashed;
    match page.shown.kind.as_ref().filter(|_| is_now) {
        Some(kind) => Ok(block_on(caller.workspace.team.view_on_top(&caller.who, &kind.key))?),
        None => Ok(None),
    }
}

pub(crate) fn opened(
    server: &Server,
    caller: &Caller,
    key: &Key,
    version: Option<Version>,
) -> Result<Opened, Refused> {
    let history = history(caller, key)?;
    if let Some(record) = unwritten(caller, key).filter(|_| history.is_empty() && version.is_none()) {
        return Ok(Opened {
            shown: shown(caller, &record, record.version, &[])?,
            round: None,
            trashed: false,
            asks: None,
            history: Vec::new(),
            only_words_of_folder: false,
            holds: None,
        });
    }
    let newest = history.iter().map(|record| record.version).max().ok_or_else(|| gone(key))?;
    let record = at(&history, version.unwrap_or(newest))?;
    let mut shown = shown(caller, record, newest, &history)?;
    // An older version says where it was written.
    if let Some(newest) = history.last() {
        shown.key.clone_from(&newest.key);
    }
    let brought = holds::folders(caller, &history)?;
    let is_only = shown.from_file.as_ref().is_some_and(|from| record.fact.text == from.words());
    let trashed = is_trashed(at(&history, newest)?);
    let asks = Artifact::asks(&at(&history, newest)?.fact);
    // Nobody is asked for a yes to a Today, and a canvas page keeps no holds of text: only its properties are read.
    let is_canvas = matches!(Artifact::read(&record.fact), Some(Ok(Artifact { body: Body::Canvas(_), .. })));
    let holds = if shown.version == newest && !trashed && !is_today(key) && !is_canvas {
        holds::add(server, caller, &history, &brought, shown.doc.get_or_insert_default())?
    } else {
        None
    };
    let round = match &shown.from_file {
        Some(from) if shown.version == newest && !trashed => {
            in_step::of(server, caller, record, from, brought.get(&newest) == Some(&from.folder))?
        }
        _ => None,
    };
    Ok(Opened {
        shown,
        round,
        trashed,
        asks,
        history: told(&history, &brought),
        only_words_of_folder: is_only && brought.contains_key(&record.version),
        holds,
    })
}

/// A page that nobody wrote yet and that everybody can open: that of a kind with Factkeep. It is version 0, and the first
/// words make version 1.
fn unwritten(caller: &Caller, key: &Key) -> Option<Record> {
    let page = caller.may_see(key).then(|| standard_page(key))??;
    Some(Record {
        id: None,
        key: key.clone(),
        version: Version(0),
        commit: CommitId(0),
        recorded_at: Timestamp::from_millis(0).ok()?,
        by: Author::default(),
        made: None,
        trashed: false,
        since: Vec::new(),
        addresses: Vec::new(),
        before: Vec::new(),
        fact: Fact::new(page.to_value(), Kind::Asserted, Status::Proposed),
    })
}

/// The same page, with its text as it is stored.
pub(crate) fn with_text(
    server: &Server,
    caller: &Caller,
    key: &Key,
    version: Version,
) -> Result<(String, Opened), Refused> {
    let (_, text) = page(at(&history(caller, key)?, version)?)?;
    Ok((text, opened(server, caller, key, Some(version))?))
}

/// A page as the app opens it: with what it is for the work, in one answer.
#[derive(Serialize)]
pub(crate) struct InApp {
    #[serde(flatten)]
    page: Opened,
    /// The job that it belongs to, if it is the page of one or its plan.
    #[serde(skip_serializing_if = "Option::is_none")]
    job: Option<PageOfJob>,
    /// What it says of its work, if a task was opened as this page.
    #[serde(skip_serializing_if = "Option::is_none")]
    work: Option<WorkPage>,
    /// The view that stands on top of the pages of its kind.
    #[serde(skip_serializing_if = "Option::is_none")]
    view_on_top: Option<Key>,
}

/// A page in Markdown, open to be read and changed.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Opened {
    #[serde(flatten)]
    pub(crate) shown: Shown,
    /// Whether the page is in the trash.
    trashed: bool,
    /// What someone wants for the page and a person has yet to answer. It has not happened.
    #[serde(skip_serializing_if = "Option::is_none")]
    asks: Option<Asks>,
    /// The versions, the newest first.
    history: Vec<VersionLine>,
    /// Whether the newest version is the same as the file that it came from, by the last round of its folder that ended.
    /// Nothing, if nobody told of one.
    #[serde(skip_serializing_if = "Option::is_none")]
    round: Option<PageRound>,
    /// Whether nobody but a program that keeps a folder said something about this version.
    only_words_of_folder: bool,
    /// What still holds. Only the newest version of a page that is not in the trash has it.
    #[serde(flatten)]
    holds: Option<Holds>,
}

/// One version of a page in Markdown.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Shown {
    key: Key,
    version: Version,
    /// The newest version.
    pub(crate) newest: Version,
    title: String,
    /// Who wrote this version.
    by: Author,
    at: Timestamp,
    /// The file that it came from, if it came from a folder.
    from_file: Option<FromFile>,
    /// Whether whoever asks may change it.
    writes: bool,
    /// The text as the editor of the app holds it, a document of ProseMirror.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) doc: Option<Value>,
    /// Where each link leads, by how it is written.
    links: BTreeMap<String, LeadsTo>,
    /// Whether nobody can say yet where the links lead, because the lists of the space are being prepared. Then `links`
    /// is empty.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    links_unknown: bool,
    /// The sign, the colour and the cover that somebody chose. They are no properties.
    look: Face,
    /// The font, the width and the size of the text that a person chose. They are those of now, also for an old version.
    frame: Frame,
    /// Who locked it, if it is. The app then keeps people from writing in it by accident, and the server refuses nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    locked: Option<LockedPage>,
    properties: Properties,
    /// Which kind of page it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) kind: Option<KindOfPage>,
    /// Whether nobody can say yet what kind it is and which pages lead here, because the lists are being prepared.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    kind_unknown: bool,
    /// The pages that lead here by a property of their kind.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    led_here: Vec<LedHere>,
    /// What a page made from a canvas says of where it comes from, its approval and its tasks. Absent for other pages.
    #[serde(skip_serializing_if = "Option::is_none")]
    handoff: Option<CanvasPageShown>,
}

/// What stands above the text of a page.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Properties {
    list: Vec<Property>,
    /// The lines there that are no property.
    beside: Vec<String>,
}

/// One property of a page.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Property {
    /// The word that the page has for it.
    pub(crate) name: String,
    /// What people call it, if that is something else.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) called: Option<String>,
    pub(crate) held: PropertyValue,
    /// Whether the pages of its folder choose from the same few values.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(crate) choice: bool,
    /// Whether the value is something else than a person said that the values are.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(crate) unfit: bool,
    /// The other words here that mean the same property and say something else.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) both: Vec<String>,
    /// What somebody said about it: its kind of values, its choices, its limits, and whether it is needed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) has: Option<KindProperty>,
    /// What fits, in a sentence, if this value does not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) fits: Option<String>,
    /// Whether the kind of the page has it and the page does not.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(crate) missing: bool,
    /// Who wrote this value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) by: Option<Author>,
    /// When.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) at: Option<Timestamp>,
    /// The newest value that waits there for a yes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) waits: Option<ValueWaits>,
    /// What is worked out there for whoever reads. What the page itself says of such a property does not count. Only the
    /// newest version has it, because it is worked out from what is there now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) worked: Option<WorkedValue>,
}

/// A value that nobody wrote: a formula over the page, or a sum over the pages that lead to it.
#[derive(JsonSchema, Serialize)]
pub(crate) struct WorkedValue {
    /// The value. A number has no unit in it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) value: Option<String>,
    /// Its unit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) unit: Option<String>,
    /// Why there is no value, in a few words.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) why: Option<String>,
    /// The pages that do not count in it, for each property that is missing there. Only pages that the reader may see are
    /// in these numbers.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) left_out: Vec<PagesLeftOut>,
    /// Whether a value in it had no end, such as a third, and was rounded.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(crate) rounded: bool,
}

/// How many pages do not count in a value.
#[derive(JsonSchema, Serialize)]
pub(crate) struct PagesLeftOut {
    /// What people call the property.
    pub(crate) name: String,
    /// On so many it is empty.
    pub(crate) empty: usize,
    /// On so many something stands there that nobody can read.
    pub(crate) unread: usize,
}

impl WorkedValue {
    pub(crate) fn of(worked: &Worked, unit: Option<&str>) -> Self {
        let (value, why) = match &worked.value {
            Ok(got) => (Some(got.to_string()), None),
            Err(lacks) => {
                (None, Some(lacks.iter().map(ToString::to_string).collect::<Vec<_>>().join(", and ")))
            }
        };
        let left_out = worked.partly.iter().map(|(name, out)| PagesLeftOut {
            name: name.clone(),
            empty: out.empty,
            unread: out.unread,
        });
        Self {
            unit: unit.filter(|_| value.is_some()).map(str::to_owned),
            left_out: left_out.collect(),
            rounded: worked.rounded,
            value,
            why,
        }
    }
}

fn is_trashed(record: &Record) -> bool {
    matches!(Artifact::read(&record.fact), Some(Ok(Artifact { trashed: true, .. })))
}

/// Nobody changes a page in the trash without noticing where it is.
pub(crate) fn stands(key: &Key, artifact: &Artifact) -> Result<(), Refused> {
    if !artifact.trashed {
        return Ok(());
    }
    let help = format!("`{key}` is in the trash: bring it back first, and then change it");
    Err(Refused::new(StatusCode::CONFLICT, "trashed", help))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Back {
    key: Key,
    saw: Version,
}

/// Takes a page out of the trash, as a new version.
pub(crate) fn back(server: &Server, caller: &Caller, ask: &Back) -> Result<Opened, Refused> {
    turn(server, caller, ask, false)
}

/// Moves a page to the trash, as a new version. If it is a file of a folder, the program there moves that file too.
pub(crate) fn trash(server: &Server, caller: &Caller, ask: &Back) -> Result<Opened, Refused> {
    turn(server, caller, ask, true)
}

fn turn(
    server: &Server,
    caller: &Caller,
    Back { key, saw }: &Back,
    trashed: bool,
) -> Result<Opened, Refused> {
    let version = turned(caller, key, *saw, trashed)?.version;
    opened(server, caller, key, Some(version))
}

/// A page that someone put into the trash, or took out of it.
pub(crate) struct Turned {
    pub(crate) version: Version,
    /// It stays where it is until a person says yes, and this version asks for that.
    pub(crate) waits: bool,
}

/// Writes the version that is in the trash, or out of it, or the one that asks for it.
pub(crate) fn turned(caller: &Caller, key: &Key, saw: Version, trashed: bool) -> Result<Turned, Refused> {
    may_write(&caller.who)?;
    is_page(key)?;
    let history = history(caller, key)?;
    let newest = history.iter().max_by_key(|record| record.version).ok_or_else(|| gone(key))?;
    let faster = || {
        let help = format!("`{key}` changed since you looked at it: open it again");
        Refused::new(StatusCode::CONFLICT, "conflict", help)
    };
    if newest.version != saw {
        return Err(faster());
    }
    let (artifact, _) = page(newest)?;
    if artifact.trashed == trashed {
        let is = if trashed { "in the trash already" } else { "not in the trash" };
        return Err(Refused::invalid(format!("`{key}` is {is}")));
    }
    let artifact = Artifact { trashed, ..artifact };
    turn_to(caller, key, saw, &artifact)?.ok_or_else(faster)
}

/// Writes the page as it should be. `None` means that someone was faster.
pub(crate) fn turn_to(
    caller: &Caller,
    key: &Key,
    saw: Version,
    artifact: &Artifact,
) -> Result<Option<Turned>, Refused> {
    let Some(pushed) = push_one(caller, key, Some(saw), artifact, None)? else { return Ok(None) };
    let version = pushed.written.first().ok_or_else(|| gone(key))?.version;
    Ok(Some(Turned { version, waits: !pushed.waits.is_empty() }))
}

/// The versions of a page, the newest first.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Versions {
    versions: Vec<VersionLine>,
}

/// What one person saved within a short time.
#[derive(JsonSchema, Serialize)]
pub(crate) struct VersionLine {
    /// The last of these versions.
    version: Version,
    /// The first of them, often the same.
    from: Version,
    by: Author,
    at: Timestamp,
    /// The rule of the folder that brought it.
    #[serde(skip_serializing_if = "Option::is_none")]
    folder: Option<Key>,
}

pub(crate) fn versions(caller: &Caller, key: &Key) -> Result<Versions, Refused> {
    let history = history(caller, key)?;
    if history.is_empty() {
        return Err(gone(key));
    }
    Ok(Versions { versions: told(&history, &holds::folders(caller, &history)?) })
}

/// The versions, the newest first. What one person saved within a short time is one line. What a folder brought says so.
fn told(history: &[Record], brought: &BTreeMap<Version, Key>) -> Vec<VersionLine> {
    // The same person in another window is still the same person.
    let same = |one: &Author, two: &Author| one.person == two.person && one.agent == two.agent;
    let mut lines: Vec<(&Record, Version)> = Vec::new();
    for record in history.iter().rev() {
        let near = |newest: &Record| {
            newest.recorded_at.as_millis().abs_diff(record.recorded_at.as_millis()) <= AT_ONCE
        };
        match lines.last_mut() {
            Some((newest, from))
                if same(&newest.by, &record.by)
                    && near(newest)
                    && brought.get(&newest.version) == brought.get(&record.version) =>
            {
                *from = record.version;
            }
            _ => lines.push((record, record.version)),
        }
    }
    let lines = lines.into_iter().map(|(newest, from)| VersionLine {
        version: newest.version,
        from,
        by: newest.by.clone(),
        at: newest.recorded_at,
        folder: brought.get(&newest.version).cloned(),
    });
    lines.collect()
}

/// What a person left in the editor.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Save {
    key: Key,
    /// The version that was opened, or nothing for a new page.
    #[serde(default)]
    saw: Option<Version>,
    /// A new title. Without it the page keeps its own.
    #[serde(default)]
    title: Option<String>,
    /// For each part, `same` or what stands there now.
    left: Value,
}

/// Saves a page. If someone else saved it meanwhile, both changes are joined, or both are shown.
pub(crate) fn save(caller: &Caller, Save { key, saw, title, left }: &Save) -> Result<Value, Refused> {
    let Saved { record, newest, written, joined, not_taken } =
        saved(caller, key, *saw, title.as_deref(), &Now::Parts(left))?;
    let mut answer = answer(shown(caller, &record, newest, &history(caller, key)?)?, written, joined);
    if !not_taken.is_empty() {
        answer["not_taken"] = json!(not_taken);
    }
    Ok(answer)
}

/// What shall stand on a page.
pub(crate) enum Now<'a> {
    /// What the editor of the app gave.
    Parts(&'a Value),
    /// All of it, in Markdown.
    Text(&'a str),
}

/// A page after it was saved.
pub(crate) struct Saved {
    pub(crate) record: Record,
    newest: Version,
    pub(crate) written: bool,
    pub(crate) joined: bool,
    /// The values that its kind does not take. It has what stood there before.
    pub(crate) not_taken: Vec<Unfit>,
}

/// The one way in which a whole text is saved, whoever sends it.
pub(crate) fn saved(
    caller: &Caller,
    key: &Key,
    saw: Option<Version>,
    title: Option<&str>,
    now_there: &Now<'_>,
) -> Result<Saved, Refused> {
    may_write(&caller.who)?;
    may_change(caller, key)?;
    for _ in 0..TRIES {
        let history = history(caller, key)?;
        let newest = history.iter().max_by_key(|record| record.version);
        let mut before = None;
        let (mut artifact, base) = match (saw, newest) {
            (Some(saw), Some(newest)) => {
                let (opened, text) = page(at(&history, saw)?)?;
                before = Some(opened.title);
                (page(newest)?.0, text)
            }
            (Some(_), None) => return Err(gone(key)),
            (None, Some(_)) => {
                let help = format!("there is already a page `{key}`: open it, or choose another name");
                return Err(Refused::new(StatusCode::CONFLICT, "exists", help));
            }
            (None, None) if is_today(key) => (begun(), String::new()),
            (None, None) if let Some(first) = unwritten(caller, key) => page(&first)?,
            (None, None) => {
                let title = key.to_string();
                let body = Body::Markdown(String::new());
                (
                    Artifact { title, body, cites: Vec::new(), from_file: None, trashed: false, asks: None },
                    String::new(),
                )
            }
        };
        stands(key, &artifact)?;
        let mine = match now_there {
            Now::Parts(left) => from_editor(&base, left).map_err(Refused::invalid)?,
            Now::Text(text) => (*text).to_owned(),
        };
        let now = newest.map(|newest| newest.version);
        let stored = if let Body::Markdown(text) = &artifact.body { text.clone() } else { String::new() };
        let faster = now != saw;
        let text =
            if faster { joined(&base, &mine, &stored).map_err(|clashes| both(&clashes, now))? } else { mine };
        // Whoever gives back the title that they read wants no other one.
        let title =
            title.filter(|title| before.as_deref() != Some(*title)).unwrap_or(&artifact.title).to_owned();
        if let Some(before) =
            before.filter(|before| faster && *before != artifact.title && title != artifact.title)
        {
            // Whoever is slower is asked about a title as about any other part.
            return Err(both(&[Clash { before, mine: title, theirs: artifact.title }], now));
        }
        if let Some(newest) = newest.filter(|_| text == stored && title == artifact.title) {
            let (record, newest) = (newest.clone(), newest.version);
            return Ok(Saved { record, newest, written: false, joined: faster, not_taken: Vec::new() });
        }
        if newest.is_none() && is_today(key) && text.is_empty() && title == artifact.title {
            return Err(not_begun());
        }
        let is_same_title = title == artifact.title;
        (artifact.title, artifact.body) = (title, Body::Markdown(text.clone()));
        let (wrote, not_taken) = match write(caller, key, now, &artifact) {
            Err(refused) if !refused.unfit().is_empty() => {
                // A bad value costs nobody their words. If it is all that was brought, there is nothing to save.
                let not_taken = refused.unfit();
                let properties = meant_with(caller, key, &fields(&text))?;
                let text = with_those_of(&text, &stored, &not_taken, &properties);
                let Some(text) = text else { return Err(refused) };
                if text == stored && is_same_title && newest.is_some() {
                    return Err(refused);
                }
                artifact.body = Body::Markdown(text);
                (write(caller, key, now, &artifact)?, not_taken)
            }
            wrote => (wrote?, Vec::new()),
        };
        if let Some(written) = wrote {
            let history = self::history(caller, key)?;
            let newest = history.iter().map(|record| record.version).max().ok_or_else(|| gone(key))?;
            let record = at(&history, written)?.clone();
            return Ok(Saved { record, newest, written: true, joined: faster, not_taken });
        }
    }
    Err(Refused::busy("many people save this page at this moment: save it again"))
}

/// The text with these values as the page has them, each under the word and in the lines that stand there. Nothing, if
/// that would change more.
fn with_those_of(text: &str, stored: &str, values: &[Unfit], properties: &[Described]) -> Option<String> {
    values.iter().try_fold(text.to_owned(), |text, Unfit { name, .. }| {
        let property = meant(properties, name);
        let is_one = |word: &str| property.map_or(word == name, |property| property.has(word));
        // A page that never had one keeps the word, with nothing behind it.
        let is_new = !fields(stored).iter().any(|field| is_one(&field.name));
        let empty = is_new.then(|| with_field(&text, name, &FieldValue::Nothing).ok()).flatten();
        empty.or_else(|| with_fields_of(&text, stored, is_one))
    })
}

/// Refuses what we keep for ourselves.
pub(crate) fn is_page(key: &Key) -> Result<(), Refused> {
    if is_listed(key) || is_build(key) {
        return Ok(());
    }
    Err(Refused::invalid(format!(
        "`{key}` is no page that anyone changes here: a draft waits for a yes or a sentence, and the views of a \
         collection are changed where they are shown"
    )))
}

/// Writes a new version. `None` means that someone was faster between our look and our write.
pub(crate) fn write(
    caller: &Caller,
    key: &Key,
    saw: Option<Version>,
    artifact: &Artifact,
) -> Result<Option<Version>, Refused> {
    write_from(caller, key, saw, artifact, None)
}

/// The same, with what whoever writes says of where it comes from.
pub(crate) fn write_from(
    caller: &Caller,
    key: &Key,
    saw: Option<Version>,
    artifact: &Artifact,
    from: Option<&Recipe>,
) -> Result<Option<Version>, Refused> {
    if is_today(key) {
        // The team takes the place from the name of whoever writes, so it is their own.
        return Ok(block_on(caller.workspace.team.write_today(&caller.who, saw, artifact))?);
    }
    let Some(pushed) = push_one(caller, key, saw, artifact, from)? else { return Ok(None) };
    Ok(Some(pushed.written.first().ok_or_else(|| gone(key))?.version))
}

/// A push of this page alone. `None` means that someone was faster.
fn push_one(
    caller: &Caller,
    key: &Key,
    saw: Option<Version>,
    artifact: &Artifact,
    from: Option<&Recipe>,
) -> Result<Option<Pushed>, Refused> {
    let push = Push {
        held: None,
        used: Vec::new(),
        artifacts: vec![Made { key: key.clone(), saw, artifact: artifact.to_value() }],
        edits: Vec::new(),
        rests_on: std::collections::BTreeMap::new(),
        facts: Vec::new(),
        done: false,
        note: String::new(),
        stays: BTreeMap::new(),
        next: Vec::new(),
        words: None,
        order: None,
        seen: Vec::new(),
        dry_run: false,
    };
    match block_on(caller.workspace.team.push_from(&caller.who, &push, from)) {
        Err(Error::Conflict(_)) => Ok(None),
        Err(error) => Err(error.into()),
        Ok(pushed) => Ok(Some(pushed)),
    }
}

fn answer(page: Shown, written: bool, joined: bool) -> Value {
    let mut page = json!(page);
    page["written"] = written.into();
    page["joined"] = joined.into();
    page
}

/// Both changed the same part. The page stays as it is, and the person chooses.
pub(crate) fn both(clashes: &[Clash], newest: Option<Version>) -> Refused {
    let clashes = clashes
        .iter()
        .map(|Clash { before, mine, theirs }| json!({"before": before, "mine": mine, "theirs": theirs}));
    let message =
        "someone else changed the same part while you did: nothing is saved yet. Look at both, and choose";
    let more = json!({"newest": newest, "clashes": clashes.collect::<Vec<_>>()});
    Refused::with(StatusCode::CONFLICT, "both", message, more)
}

pub(crate) fn gone(key: &Key) -> Refused {
    Refused::not_found(format!("there is no page `{key}`: look for its name in the list of pages"))
}

/// The versions of a page. The Today of somebody else has none, like a page that was never there.
pub(crate) fn history(caller: &Caller, key: &Key) -> Result<Vec<Record>, Refused> {
    // A desk is nobody's page to open, also not its owner's: the doors of views read what only they keep.
    if is_desk(key) {
        return Ok(Vec::new());
    }
    if is_today(key) && !own_today(caller, key) {
        return Ok(Vec::new());
    }
    let mut history =
        caller.store().read_history(std::slice::from_ref(key), At::Latest)?.pop().unwrap_or_default();
    if let Some(newest) = history.last_mut() {
        newest.key = newest.now().clone();
        // It can be asked for by what it is, too.
        if is_today(&newest.key) && !own_today(caller, &newest.key) {
            return Ok(Vec::new());
        }
    }
    Ok(history)
}

pub(crate) fn at(history: &[Record], version: Version) -> Result<&Record, Refused> {
    history
        .iter()
        .find(|record| record.version == version)
        .ok_or_else(|| Refused::invalid(format!("this page has no version {}: open it again", version.0)))
}

/// The page and its text.
pub(crate) fn page(record: &Record) -> Result<(Artifact, String), Refused> {
    match Artifact::read(&record.fact) {
        Some(Ok(artifact)) => match &artifact.body {
            Body::Markdown(text) => {
                let text = text.clone();
                Ok((artifact, text))
            }
            _ => {
                let help = format!(
                    "`{}` is no page of text, so the editor cannot open it: look at it below “Artifacts”",
                    record.key
                );
                Err(Refused::invalid_as("no_text", &help))
            }
        },
        Some(Err(problem)) => Err(Refused::invalid(format!("`{}` cannot be read: {problem}", record.key))),
        None => Err(gone(&record.key)),
    }
}

/// The text that holds the fields of a page: the text of a page, or the front matter that a canvas keeps for its
/// properties. A canvas stays a canvas: only its properties are read and written through it.
pub(crate) fn field_text(record: &Record) -> Result<(Artifact, String), Refused> {
    match Artifact::read(&record.fact) {
        Some(Ok(artifact)) => {
            let text = match &artifact.body {
                Body::Markdown(text) => text.clone(),
                Body::Canvas(canvas) => canvas.properties.clone(),
                _ => {
                    let help = format!(
                        "`{}` is no page of text, so the editor cannot open it: look at it below “Artifacts”",
                        record.key
                    );
                    return Err(Refused::invalid_as("no_text", &help));
                }
            };
            Ok((artifact, text))
        }
        Some(Err(problem)) => Err(Refused::invalid(format!("`{}` cannot be read: {problem}", record.key))),
        None => Err(gone(&record.key)),
    }
}

/// Says of each value who wrote it, and of the newest page what waits there.
fn tell_who(
    caller: &Caller,
    record: &Record,
    newest: Version,
    history: &[Record],
    of: Option<&OfPage>,
    list: &mut [Property],
) -> Result<(), Refused> {
    if list.is_empty() {
        return Ok(());
    }
    let page = record.now();
    let kind = of.and_then(|of| of.kind.as_ref()).map(|has| &has.kind.at);
    let meant_here = match of {
        Some(of) => of.kinds.of_page(page, kind),
        None => above(caller, page)?,
    };
    let means = |name: &str| meant(&meant_here, name).cloned().unwrap_or_else(|| Described::by_word(name));
    let until = history.iter().position(|one| one.version == record.version).map_or(0, |at| at + 1);
    let versions = Texts::of(&history[..until]);
    for one in list.iter_mut() {
        let wrote = versions.wrote(&means(&one.name));
        one.by = wrote.map(|record| record.by.clone());
        one.at = wrote.map(|record| record.recorded_at);
    }
    if record.version == newest {
        let all: Vec<Described> = list.iter().map(|one| means(&one.name)).collect();
        let mut waiting = waiting(caller, page, &all)?;
        for (one, means) in list.iter_mut().zip(&all) {
            one.waits = waiting.remove(&means.field).and_then(|all| all.into_iter().next());
        }
    }
    Ok(())
}

fn shown(caller: &Caller, record: &Record, newest: Version, history: &[Record]) -> Result<Shown, Refused> {
    let (artifact, text) = field_text(record)?;
    let mut links = leads(caller, record, &artifact, &text);
    let properties = fields(&text);
    for field in &properties {
        let words = match &field.held {
            FieldValue::One(word) => std::slice::from_ref(word),
            FieldValue::Many(words) => words,
            FieldValue::Nothing | FieldValue::AsIs(_) => &[],
        };
        // Each value is read alone, so none can change what another one says.
        for word in words.iter().filter(|word| word.contains("[[")) {
            let more = leads(caller, record, &artifact, word);
            links = links.zip(more).map(|(mut links, more)| {
                links.extend(more);
                links
            });
        }
    }
    let above = Collections::of(caller, &record.key)?;
    let (look, words) = look_of(caller, &above, record.now(), &properties)?;
    let of = kinds::of_page(caller, record.now(), &properties)?;
    let mut list = on_page(caller, record.now(), &properties, of.as_ref())?;
    list.retain(|one| !words.contains(&*one.name));
    if let Some(of) = of.as_ref().filter(|_| record.version == newest) {
        for one in &mut list {
            let has = one.has.as_ref();
            let worked = has.and_then(|has| Some((of.worked.get(&has.id)?, has.unit.as_deref())));
            one.worked = worked.map(|(worked, unit)| WorkedValue::of(worked, unit));
        }
    }
    tell_who(caller, record, newest, history, of.as_ref(), &mut list)?;
    let views = self::history(caller, &views_of(Some(record.now())))?;
    Ok(Shown {
        frame: views.last().map(|views| Frame::of(&views.fact)).unwrap_or_default(),
        locked: LockedPage::read(record.now(), &views),
        key: record.key.clone(),
        version: record.version,
        newest,
        by: record.by.clone(),
        at: record.recorded_at,
        writes: caller.who.role >= Role::Work,
        // A canvas shows its board in its own editor; only its properties are read as a page.
        doc: if matches!(&artifact.body, Body::Canvas(_)) { None } else { Some(to_editor(&text)) },
        links_unknown: links.is_none(),
        links: links.unwrap_or_default(),
        look,
        properties: Properties { list, beside: beside_fields(&text) },
        title: artifact.title,
        from_file: artifact.from_file,
        kind_unknown: of.is_none(),
        kind: of.as_ref().and_then(|of| Some(of.kinds.told(of.kind.as_ref()?))),
        led_here: of.map(|of| of.led_here).unwrap_or_default(),
        handoff: crate::comparing::handoff_of(caller, record.now(), Some(record.version)),
    })
}
