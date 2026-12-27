//! The routes of the editor in the web app: opening a page and saving it.

use std::collections::BTreeMap;

use axum::http::StatusCode;
use factkeep_contract::{Artifact, At, Author, Body, Key, Record, Timestamp, Version};
use factkeep_review::{Clash, FieldValue, beside_fields, field, fields, from_editor, joined, to_editor};
use factkeep_team::Error;
use factkeep_team::shapes::{Made, Push, Role};
use pollster::block_on;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::Server;
use crate::caller::Caller;
use crate::collection::{repeated, told as told_value};
use crate::holds;
use crate::listing::{is_listed, leads};
use crate::refused::Refused;
use crate::routes::may_write;

/// How often to join anew if someone else saves in the same moment.
pub(crate) const TRIES: usize = 20;
/// For so many milliseconds do the versions of one person count as one change.
const AT_ONCE: u64 = 10 * 60_000;

/// The page at one version, or the newest one.
pub(crate) fn open(server: &Server, caller: &Caller, query: &str) -> Result<Value, Refused> {
    let key = field(query, "key").unwrap_or_default();
    let key = Key::parse(&key).map_err(|error| Refused::invalid(error.to_string()))?;
    let version = field(query, "version").map(|version| version.parse().map(Version));
    let version = version.transpose().map_err(|_| Refused::invalid("`version` is a number"))?;
    opened(server, caller, &key, version)
}

pub(crate) fn opened(
    server: &Server,
    caller: &Caller,
    key: &Key,
    version: Option<Version>,
) -> Result<Value, Refused> {
    let history = history(caller, key)?;
    let newest = history.iter().map(|record| record.version).max().ok_or_else(|| gone(key))?;
    let mut page = shown(caller, at(&history, version.unwrap_or(newest))?, newest)?;
    page["trashed"] = is_trashed(at(&history, newest)?).into();
    let brought = holds::folders(caller, &history)?;
    page["history"] = json!(told(&history, &brought));
    let record = at(&history, version.unwrap_or(newest))?;
    let from = Artifact::read(&record.fact).and_then(Result::ok).and_then(|artifact| artifact.from_file);
    let is_only = from.is_some_and(|from| record.fact.text == from.words());
    page["only_words_of_folder"] = (is_only && brought.contains_key(&record.version)).into();
    if page["version"] == page["newest"] && page["trashed"] == false {
        holds::add(server, caller, &history, &brought, &mut page)?;
    }
    Ok(page)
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
pub(crate) fn back(server: &Server, caller: &Caller, ask: &Back) -> Result<Value, Refused> {
    turn(server, caller, ask, false)
}

/// Moves a page to the trash, as a new version. If it is a file of a folder, the program there moves that file too.
pub(crate) fn trash(server: &Server, caller: &Caller, ask: &Back) -> Result<Value, Refused> {
    turn(server, caller, ask, true)
}

fn turn(server: &Server, caller: &Caller, Back { key, saw }: &Back, trashed: bool) -> Result<Value, Refused> {
    may_write(&caller.who)?;
    is_page(key)?;
    let history = history(caller, key)?;
    let newest = history.iter().max_by_key(|record| record.version).ok_or_else(|| gone(key))?;
    let faster = || {
        let help = format!("`{key}` changed since you looked at it: open it again");
        Refused::new(StatusCode::CONFLICT, "conflict", help)
    };
    if newest.version != *saw {
        return Err(faster());
    }
    let (artifact, _) = page(newest)?;
    if artifact.trashed == trashed {
        let is = if trashed { "in the trash already" } else { "not in the trash" };
        return Err(Refused::invalid(format!("`{key}` is {is}")));
    }
    let artifact = Artifact { trashed, ..artifact };
    let version = write(caller, key, Some(*saw), &artifact)?.ok_or_else(faster)?;
    opened(server, caller, key, Some(version))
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
    may_write(&caller.who)?;
    is_page(key)?;
    for _ in 0..TRIES {
        let history = history(caller, key)?;
        let newest = history.iter().max_by_key(|record| record.version);
        let (mut artifact, base) = match (saw, newest) {
            (Some(saw), Some(newest)) => (page(newest)?.0, page(at(&history, *saw)?)?.1),
            (Some(_), None) => return Err(gone(key)),
            (None, Some(_)) => {
                let help = format!("there is already a page `{key}`: open it, or choose another name");
                return Err(Refused::new(StatusCode::CONFLICT, "exists", help));
            }
            (None, None) => {
                let title = key.to_string();
                let body = Body::Markdown(String::new());
                (Artifact { title, body, cites: Vec::new(), from_file: None, trashed: false }, String::new())
            }
        };
        stands(key, &artifact)?;
        let mine = from_editor(&base, left).map_err(Refused::invalid)?;
        let now = newest.map(|newest| newest.version);
        let stored = if let Body::Markdown(text) = &artifact.body { text.clone() } else { String::new() };
        let faster = now != *saw;
        let text =
            if faster { joined(&base, &mine, &stored).map_err(|clashes| both(&clashes, now))? } else { mine };
        let title = title.as_ref().unwrap_or(&artifact.title).clone();
        if let Some(newest) = newest.filter(|_| text == stored && title == artifact.title) {
            return Ok(answer(shown(caller, newest, newest.version)?, false, faster));
        }
        (artifact.title, artifact.body) = (title, Body::Markdown(text));
        if let Some(written) = write(caller, key, now, &artifact)? {
            let history = self::history(caller, key)?;
            let newest = history.iter().map(|record| record.version).max().ok_or_else(|| gone(key))?;
            return Ok(answer(shown(caller, at(&history, written)?, newest)?, true, faster));
        }
    }
    Err(Refused::busy("many people save this page at this moment: save it again"))
}

/// Refuses what we keep for ourselves.
pub(crate) fn is_page(key: &Key) -> Result<(), Refused> {
    if is_listed(key) {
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
    let push = Push {
        held: None,
        used: Vec::new(),
        artifacts: vec![Made { key: key.clone(), saw, artifact: artifact.to_value() }],
        edits: Vec::new(),
        facts: Vec::new(),
        done: false,
        note: String::new(),
        stays: BTreeMap::new(),
        next: Vec::new(),
        dry_run: false,
    };
    match block_on(caller.workspace.team.push(&caller.who, &push)) {
        Err(Error::Conflict(_)) => Ok(None),
        Err(error) => Err(error.into()),
        Ok(pushed) => Ok(Some(pushed.written.first().ok_or_else(|| gone(key))?.version)),
    }
}

fn answer(mut page: Value, written: bool, joined: bool) -> Value {
    page["written"] = written.into();
    page["joined"] = joined.into();
    page
}

/// Both changed the same part. The page stays as it is, and the person chooses.
fn both(clashes: &[Clash], newest: Option<Version>) -> Refused {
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

pub(crate) fn history(caller: &Caller, key: &Key) -> Result<Vec<Record>, Refused> {
    Ok(caller.store().read_history(std::slice::from_ref(key), At::Latest)?.pop().unwrap_or_default())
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

fn shown(caller: &Caller, record: &Record, newest: Version) -> Result<Value, Refused> {
    let (artifact, text) = page(record)?;
    let mut links = leads(caller, &record.key, &artifact, &text)?;
    let properties = fields(&text);
    for field in &properties {
        let words = match &field.held {
            FieldValue::One(word) => std::slice::from_ref(word),
            FieldValue::Many(words) => words,
            FieldValue::Nothing | FieldValue::AsIs(_) => &[],
        };
        // Each value is read alone, so none can change what another one says.
        for word in words.iter().filter(|word| word.contains("[[")) {
            if let (Some(links), Value::Object(more)) =
                (links.as_object_mut(), leads(caller, &record.key, &artifact, word)?)
            {
                links.extend(more);
            }
        }
    }
    let repeated = repeated(caller, &record.key, &properties)?;
    let list = properties.iter().map(|field| {
        let mut told = json!({"name": field.name, "held": told_value(&field.held)});
        if repeated.contains(&field.name) {
            told["choice"] = true.into();
        }
        told
    });
    let properties = json!({"list": list.collect::<Vec<_>>(), "beside": beside_fields(&text)});
    Ok(json!({
        "key": record.key, "version": record.version, "newest": newest, "title": artifact.title,
        "by": record.by, "at": record.recorded_at, "from_file": artifact.from_file,
        "writes": caller.who.role >= Role::Work, "doc": to_editor(&text), "links": links,
        "properties": properties,
    }))
}
