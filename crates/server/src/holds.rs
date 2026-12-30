//! Whether a page still holds: which of its values others changed, what changed since a person approved it, and the
//! word of a person that it is still right.

use std::collections::{BTreeMap, BTreeSet};

use axum::http::StatusCode;
use factkeep_app::{Facts, Reason, Seen};
use factkeep_contract::{
    Act, Artifact, At, Author, Body, CommitId, Dependency, Drafted, Expected, Key, Meant, Record, Review,
    Ruling, Status, Store, StoreError, Timestamp, Version, Write,
};
use factkeep_review::{
    Approval, Asked, Desk, FieldValue, HOW_WE_WORK, New, Past, Renewed, Stood, accepted_by, approval,
    artifacts, by_a_person, fields, is_all_their_own, quoted, renew, renewed, verdicts, with_new,
};
use factkeep_team::shapes::Role;
use pollster::block_on;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::Server;
use crate::app;
use crate::caller::Caller;
use crate::collection::{PropertyValue, told};
use crate::editor::{Opened, at, gone, history, opened, page, stands};
use crate::kept;
use crate::refused::Refused;
use crate::routes::is_here;
use crate::workspace::{Guarded, is_within};

/// For how long a value that changed has a mark, in milliseconds, if nobody waits for a new look at the page.
const MARKED: u64 = 7 * 24 * 60 * 60_000;
/// How many citations are followed, so that no page keeps the server busy for ever.
const MOST_CITES: usize = 1_000;

/// Something that a page rests on, and that has a newer version than the page used.
struct Moved {
    /// The address in the link and in the citations of the page.
    key: Key,
    /// The version in the link.
    version: Version,
    used: Option<Record>,
    /// Nothing, if it was taken out of the store.
    newest: Option<Record>,
}

impl Moved {
    /// Where it stands now.
    fn now(&self) -> &Key {
        self.newest.as_ref().map_or(&self.key, |newest| &newest.key)
    }

    fn is_of(&self, link: &Dependency) -> bool {
        (&link.key, link.version) == (&self.key, self.version)
    }
}

/// What became of the words that come from such a source.
struct News {
    /// Which citation.
    cite: usize,
    words: String,
    key: Key,
    renewed: Renewed,
}

/// What of the sources of this page has another version now, and where all of them stand.
fn moved(caller: &Caller, record: &Record) -> Result<(Vec<Moved>, Vec<Key>), Refused> {
    let links = &record.fact.rests_on;
    let names: Vec<Key> = links.iter().map(|link| link.key.clone()).collect();
    let mut there = caller.store().read(&names, At::Latest)?;
    // Another page can stand at that address now. The link still means the one that left it.
    let others = links.iter().zip(&there).enumerate().filter_map(|(at, (link, now))| {
        match now.as_ref()?.meant_by(link) {
            Meant::Other(id) => Some((at, id.address())),
            _ => None,
        }
    });
    let (places, ids): (Vec<usize>, Vec<Key>) = others.unzip();
    for (at, other) in places.into_iter().zip(caller.store().read(&ids, At::Latest)?) {
        there[at] = other;
    }
    let changed = links.iter().zip(there).map(|(link, newest)| Moved {
        key: link.key.clone(),
        version: link.version,
        used: None,
        newest,
    });
    let all: Vec<Moved> = changed.collect();
    let stand = all.iter().map(|one| one.now().clone()).collect();
    let is_same = |one: &Moved| one.newest.as_ref().is_some_and(|newest| newest.version == one.version);
    let mut changed: Vec<Moved> = all.into_iter().filter(|one| !is_same(one)).collect();
    let names: Vec<Key> = changed.iter().map(|one| one.now().clone()).collect();
    let histories = caller.store().read_history(&names, At::Latest)?;
    for (one, history) in changed.iter_mut().zip(histories) {
        one.used = history.into_iter().find(|record| record.version == one.version);
    }
    Ok((changed, stand))
}

/// What of this someone may read, and how much there is that they may not. Of that nothing is told, not even its name.
fn open(moved: Vec<Moved>, may_see: impl Fn(&Key) -> bool) -> (Vec<Moved>, usize) {
    let (open, closed): (Vec<_>, Vec<_>) = moved.into_iter().partition(|one| may_see(one.now()));
    (open, closed.len())
}

/// The words of this page whose source says something else now, or can.
fn news(artifact: &Artifact, text: &str, moved: &[Moved]) -> Vec<News> {
    let cites = &artifact.cites[..artifact.cites.len().min(MOST_CITES)];
    if moved.is_empty() {
        return Vec::new();
    }
    let found = cites.iter().zip(quoted(text, cites)).enumerate().filter_map(|(cite, (of, words))| {
        let source = moved.iter().find(|moved| moved.key == of.key)?;
        let words = words?;
        let renewed = match (&source.used, &source.newest) {
            (Some(used), Some(newest)) => renewed(&words, &used.fact, &newest.fact),
            _ => Renewed::Unclear,
        };
        (renewed != Renewed::Same).then(|| News { cite, words, key: of.key.clone(), renewed })
    });
    found.collect()
}

fn as_new(News { cite, renewed, .. }: &News) -> New {
    let now = match renewed {
        Renewed::New(new) => Some((new.at.clone(), new.now.clone())),
        _ => None,
    };
    New { cite: *cite, now }
}

/// The page without the fields above it.
pub(crate) fn body(text: &str) -> &str {
    let is_front = |part: &factkeep_review::Part| matches!(part.kind, factkeep_review::Kind::Front(_));
    let front = factkeep_review::parts(text).into_iter().next().filter(is_front);
    front.map_or(text, |front| &text[front.at.end..])
}

/// One field, and what it held before and after.
pub(crate) type Change = (String, FieldValue, FieldValue);

pub(crate) fn changes(before: &str, after: &str) -> Vec<Change> {
    let (mut old, new) = (fields(before), fields(after));
    let mut found = Vec::new();
    for field in new {
        let known = old.iter().position(|one| one.name == field.name).map(|known| old.swap_remove(known));
        let was = known.map_or(FieldValue::Nothing, |known| known.held);
        if was != field.held {
            found.push((field.name, was, field.held));
        }
    }
    found.extend(old.into_iter().map(|gone| (gone.name, gone.held, FieldValue::Nothing)));
    found.sort_by(|one, other| one.0.cmp(&other.0));
    found
}

/// Who approved which version last, and when. The index keeps it as JSON.
#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct Yes {
    pub(crate) version: Version,
    pub(crate) by: Option<String>,
    pub(crate) at: Timestamp,
}

fn decisions(caller: &Caller, newest: &Record) -> Result<Vec<Record>, Refused> {
    history(caller, &Review::decision_key(&newest.key))
}

/// The approval that counts, from all versions of a page and all decisions about it, and whether someone refused the
/// newest version.
pub(crate) fn yes(history: &[Record], decisions: &[Record]) -> (Option<Yes>, bool) {
    let Some(newest) = history.last() else { return (None, false) };
    let versions = artifacts(history);
    let said = verdicts(&versions, decisions, by_a_person);
    let is_refused = said.get(&newest.version).is_some_and(|(act, _)| *act == Act::Refuse);
    let Approval::Version(version) = approval(&versions, decisions, by_a_person) else {
        return (None, is_refused);
    };
    let decision =
        said.get(&version).and_then(|(_, commit)| decisions.iter().find(|one| one.commit == *commit));
    let yes = decision.map(|one| Yes { version, by: one.by.person.clone(), at: one.recorded_at });
    (yes, is_refused)
}

/// Whether agents work by the approved version of this page: the handbook that they start with, and the rules that come
/// with a task. Of every other page they get the newest version.
fn works_by_approved(key: &Key) -> bool {
    let name = key.as_str();
    name.starts_with("handbook/") || name.rsplit('/').next() == Some(HOW_WE_WORK)
}

/// What of a page still holds, and what a person should look at.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Holds {
    /// The words of the page whose source says something else now. The text has the new ones, each with a mark.
    values: Vec<NewValue>,
    /// What the page rests on, as far as whoever asks may read it.
    rests_on: Vec<Key>,
    /// What of that has moved.
    moved: Vec<MovedTo>,
    /// The same, with what each said when the page used it and what it says now.
    below: Vec<Below>,
    /// How much more of it has moved that whoever asks may not read. Their yes cannot cover it.
    #[serde(skip_serializing_if = "is_none")]
    closed: usize,
    /// The properties that someone else changed, and whoever asks has not seen yet.
    fields: Vec<ChangedField>,
    /// How the newest version stands.
    standing: Stood,
    /// The mandate that accepted it, if no person decided on it.
    #[serde(skip_serializing_if = "Option::is_none")]
    accepted: Option<Ruling>,
    /// Whether a person should look at it.
    waits: bool,
    /// Up to where whoever reads this has seen the page.
    upto: CommitId,
    may_approve: bool,
    /// It was a kind with approved rules, and stands where no kind can be. So they do nothing.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    rules_rest: bool,
    /// The approval that counts.
    #[serde(skip_serializing_if = "Option::is_none")]
    approved: Option<ApprovedPage>,
}

/// Words of a page that come from a fact with a newer version.
#[derive(JsonSchema, Serialize)]
pub(crate) struct NewValue {
    /// The number of the citation.
    cite: usize,
    /// The fact.
    key: Key,
    /// Its title, if it is a page.
    title: Option<String>,
    /// What the value is called there.
    name: Option<String>,
    was: String,
    /// Nothing, if nobody can tell.
    now: Option<String>,
    /// Who changed it.
    by: Option<Author>,
    at: Option<Timestamp>,
    /// The rule of the folder that brought it.
    #[serde(skip_serializing_if = "Option::is_none")]
    folder: Option<Key>,
}

/// Something that moved, and its version now. It has none if it was taken out of the store.
#[derive(JsonSchema, Serialize)]
pub(crate) struct MovedTo {
    key: Key,
    version: Option<Version>,
}

/// What a person compares before they say that a page is still right.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Below {
    /// Where it stands now.
    key: Key,
    /// The version that the page used.
    used: Version,
    /// The version now. Nothing, if it was taken out of the store.
    version: Option<Version>,
    /// Its title, if it is a page. Compare the two versions of it, because its words are not here.
    #[serde(skip_serializing_if = "Option::is_none")]
    title: Option<String>,
    /// The value then, if it is a plain fact and can still be read.
    #[serde(skip_serializing_if = "Option::is_none")]
    was: Option<Value>,
    /// The value now, if it is a plain fact.
    #[serde(skip_serializing_if = "Option::is_none")]
    now: Option<Value>,
    by: Option<Author>,
    at: Option<Timestamp>,
}

impl From<&Moved> for Below {
    fn from(one: &Moved) -> Self {
        let title = |record: &Record| Some(Artifact::read(&record.fact)?.ok()?.title);
        let plain = |record: &Option<Record>| {
            let record = record.as_ref().filter(|record| Artifact::read(&record.fact).is_none())?;
            Some(record.fact.value.clone())
        };
        let newest = one.newest.as_ref();
        Self {
            key: one.now().clone(),
            used: one.version,
            version: newest.map(|record| record.version),
            title: newest.and_then(title),
            was: plain(&one.used),
            now: plain(&one.newest),
            by: newest.map(|record| record.by.clone()),
            at: newest.map(|record| record.recorded_at),
        }
    }
}

/// A property that someone changed.
#[derive(JsonSchema, Serialize)]
pub(crate) struct ChangedField {
    name: String,
    was: PropertyValue,
    now: PropertyValue,
    by: Author,
    at: Timestamp,
    /// The rule of the folder that brought it.
    #[serde(skip_serializing_if = "Option::is_none")]
    folder: Option<Key>,
}

/// An approval, and what changed since.
#[derive(JsonSchema, Serialize)]
pub(crate) struct ApprovedPage {
    version: Version,
    by: Option<String>,
    at: Timestamp,
    /// Whether the words changed.
    words: bool,
    /// The properties that changed.
    fields: Vec<ValueChange>,
    /// Whether a person should look again.
    look: bool,
    /// Whether only whoever asks changed it.
    own: bool,
    /// The version that agents work by.
    agents_get: Version,
}

/// A property, with what it held before and what it holds after.
#[derive(JsonSchema, Serialize)]
pub(crate) struct ValueChange {
    name: String,
    was: PropertyValue,
    now: PropertyValue,
}

impl From<Change> for ValueChange {
    fn from((name, was, now): Change) -> Self {
        Self { name, was: told(&was), now: told(&now) }
    }
}

/// Says what still holds. The text gets the values as they are now, each with a mark.
pub(crate) fn add(
    server: &Server,
    caller: &Caller,
    history: &[Record],
    brought: &BTreeMap<Version, Key>,
    text_shown: &mut Value,
) -> Result<Option<Holds>, Refused> {
    let Some(newest) = history.last() else { return Ok(None) };
    let (artifact, text) = page(newest)?;
    let (moved, mut rests_on) = moved(caller, newest)?;
    let (moved, closed) = open(moved, |key| caller.may_see(key));
    rests_on.retain(|key| caller.may_see(key));
    let has_moved = closed > 0 || !moved.is_empty();
    let news = news(&artifact, &text, &moved);
    let decisions = decisions(caller, newest)?;
    let (yes, is_refused) = yes(history, &decisions);
    let is_brought = |version| brought.contains_key(&version);
    let own = !has_moved
        && is_all_their_own(history, &decisions, by_a_person, is_brought, caller.key.name.as_str());
    let from: Vec<Record> = moved.iter().filter_map(|one| one.newest.clone()).collect();
    let from = from.iter().map(|one| Ok((&one.key, folders(caller, std::slice::from_ref(one))?)));
    let from: BTreeMap<&Key, BTreeMap<Version, Key>> = from.collect::<Result<_, Refused>>()?;
    let (doc, shown) = with_new(&text, &artifact.cites, &news.iter().map(as_new).collect::<Vec<_>>());
    if !shown.is_empty() {
        *text_shown = doc;
    }
    let value = |one: &News| {
        let source = moved.iter().find(|moved| moved.key == one.key);
        let newest = source.and_then(|source| source.newest.as_ref());
        let title = newest.and_then(|record| Some(Artifact::read(&record.fact)?.ok()?.title));
        let (name, was, now) = match &one.renewed {
            Renewed::New(new) => (new.name.as_ref(), &one.words[new.at.clone()], Some(&new.now)),
            _ => (None, &one.words[..], None),
        };
        NewValue {
            cite: one.cite,
            key: source.map_or(&one.key, Moved::now).clone(),
            title,
            name: name.map(ToString::to_string),
            was: was.to_owned(),
            now: now.map(ToString::to_string),
            by: newest.map(|record| record.by.clone()),
            at: newest.map(|record| record.recorded_at),
            folder: newest
                .and_then(|newest| from.get(&newest.key))
                .and_then(|brought| brought.values().next())
                .cloned(),
        }
    };
    let since = yes.as_ref().map_or(Version(0), |yes| yes.version);
    let waits = yes.is_some() && !is_refused;
    let is_approved = yes.as_ref().is_some_and(|yes| yes.version == newest.version);
    let rulings = if is_approved || is_refused {
        Vec::new()
    } else {
        self::history(caller, &Ruling::key(&newest.key))?
    };
    let past = Past { versions: history, decisions: &decisions, rulings: &rulings };
    let accepted = accepted_by(newest.version, past).map(|(_, ruling)| ruling);
    let look = !is_refused && !own && yes.is_some() && (!is_approved && accepted.is_none() || has_moved);
    let needs = !own && !look && block_on(caller.workspace.team.needs_a_yes(&caller.who, &newest.key))?;
    let approved = yes.map(|yes| -> Result<ApprovedPage, Refused> {
        // What was approved can have been something else than a text.
        let (title, before) = page(at(history, yes.version)?)
            .map_or_else(|_| (None, String::new()), |(old, before)| (Some(old.title), before));
        let fields = changes(&before, &text);
        let is_other = |one: &str, other: &str| body(one) != body(other);
        let words = title.as_ref() != Some(&artifact.title)
            || is_other(&before, &text)
            || fields.is_empty() && before != text;
        Ok(ApprovedPage {
            version: yes.version,
            by: yes.by,
            at: yes.at,
            words,
            fields: fields.into_iter().map(ValueChange::from).collect(),
            look,
            own: own && !is_refused,
            agents_get: if works_by_approved(&newest.key) { yes.version } else { newest.version },
        })
    });
    let source =
        |one: &Moved| MovedTo { key: one.now().clone(), version: one.newest.as_ref().map(|one| one.version) };
    Ok(Some(Holds {
        values: news.iter().filter(|one| shown.contains(&one.cite)).map(value).collect(),
        rests_on,
        moved: moved.iter().map(source).collect(),
        below: moved.iter().map(Below::from).collect(),
        closed,
        fields: marks(server, caller, history, brought, if waits { since } else { newest.version })?,
        standing: if is_refused {
            Stood::Refused
        } else if is_approved {
            Stood::Approved
        } else if accepted.is_some() {
            Stood::Accepted
        } else {
            Stood::Waiting
        },
        accepted,
        waits: look || needs,
        upto: newest.commit,
        may_approve: caller.who.role >= Role::Approve,
        rules_rest: block_on(caller.workspace.team.rules_rest(&newest.key))?,
        approved: approved.transpose()?,
    }))
}

#[expect(clippy::trivially_copy_pass_by_ref, reason = "serde asks for it")]
fn is_none(count: &usize) -> bool {
    *count == 0
}

/// Whether this author is whoever asks.
pub(crate) fn is_own(caller: &Caller, by: &Author) -> bool {
    by.agent.as_deref().or(by.person.as_deref()) == Some(caller.key.name.as_str())
}

/// The fields of the page that someone else changed last. A mark goes when the person has seen it, or after a week if no
/// approval of a version up to `since` waits for a new look.
fn marks(
    server: &Server,
    caller: &Caller,
    history: &[Record],
    brought: &BTreeMap<Version, Key>,
    since: Version,
) -> Result<Vec<ChangedField>, Refused> {
    let name = kept_as(history);
    let seen = server.folder.keys().values_seen(&caller.key.workspace, &caller.key.name, &name)?;
    let now = (server.clock())().as_millis();
    let mut last: BTreeMap<String, (FieldValue, FieldValue, &Record)> = BTreeMap::new();
    let mut before: Option<String> = None;
    for record in history {
        // A version that is no text had no fields that anyone could have read.
        let Ok((_, text)) = page(record) else { continue };
        if let Some(before) = &before {
            for (name, was, now) in changes(before, &text) {
                last.insert(name, (was, now, record));
            }
        }
        before = Some(text);
    }
    let is_marked = |record: &Record| {
        let is_new = now.abs_diff(record.recorded_at.as_millis()) < MARKED;
        record.commit > seen && !is_own(caller, &record.by) && (is_new || record.version > since)
    };
    let marks = last.iter().filter(|(_, (.., record))| is_marked(record));
    let marks = marks.map(|(name, (was, now, record))| ChangedField {
        name: name.clone(),
        was: told(was),
        now: told(now),
        by: record.by.clone(),
        at: record.recorded_at,
        folder: brought.get(&record.version).cloned(),
    });
    Ok(marks.collect())
}

/// Which of these versions a folder outside brought, each with its rule.
pub(crate) fn folders(caller: &Caller, versions: &[Record]) -> Result<BTreeMap<Version, Key>, Refused> {
    Ok(block_on(caller.workspace.team.brought(versions))?)
}

/// What this page, which has versions, is called where it stands what a person has seen.
fn kept_as(history: &[Record]) -> Key {
    let one = &history[0];
    kept::name(one.id.as_ref(), &one.key)
}

/// What the page sends with a yes or a no, as far as it matters here.
#[derive(Deserialize)]
struct Decided {
    act: Act,
    key: Key,
    version: Version,
}

/// Whoever said yes to a version has seen its values, so nobody asks them a second time. What came after it stays new.
pub(crate) fn agreed(server: &Server, caller: &Caller, sent: &[u8]) {
    if let Ok(Decided { act: Act::Approve, key, version }) = serde_json::from_slice(sent) {
        take_marks(server, caller, &key, version);
    }
}

/// Takes the marks away after a yes. The yes is written by then, so what goes wrong here must not look like a refusal
/// of it. It gives the words for that.
pub(crate) fn take_marks(server: &Server, caller: &Caller, key: &Key, version: Version) -> Option<String> {
    let refused = read_until(server, caller, key, version).err()?;
    eprintln!("factkeep: the marks of a page stay after a yes: {}", refused.json());
    let help = "your yes counts. Only the marks of the values that you have seen could not be taken away, so they are \
                still there: do not say yes again";
    Some(help.into())
}

fn read_until(server: &Server, caller: &Caller, key: &Key, version: Version) -> Result<(), Refused> {
    let history = history(caller, key)?;
    let (upto, key) = (at(&history, version)?.commit, &kept_as(&history));
    let (keys, workspace, name) = (server.folder.keys(), &caller.key.workspace, &caller.key.name);
    if keys.values_seen(workspace, name, key)? < upto {
        keys.see_values(workspace, name, key, upto)?;
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SeenAsk {
    key: Key,
    /// As the page said it.
    upto: CommitId,
}

/// Takes the marks away from the values of a page, for this person alone.
pub(crate) fn seen(server: &Server, caller: &Caller, ask: &SeenAsk) -> Result<Value, Refused> {
    let history = history(caller, &ask.key)?;
    history.first().ok_or_else(|| gone(&ask.key))?;
    is_here(caller, ask.upto)?;
    if caller.key.is_agent() {
        return Err(Refused::invalid("only for a person is it kept what they have seen"));
    }
    server.folder.keys().see_values(&caller.key.workspace, &caller.key.name, &kept_as(&history), ask.upto)?;
    Ok(json!({}))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StillAsk {
    key: Key,
    /// The version that the person read.
    saw: Version,
    /// What it rests on and that has moved, each at the version whose value the person read.
    moved: Vec<Dependency>,
}

fn faster(key: &Key) -> Refused {
    let help =
        format!("`{key}`, or something under it, changed while you read: look at it again, and then decide");
    Refused::new(StatusCode::CONFLICT, "conflict", help)
}

/// A person says that the page is still right. If values under it moved, a new version of the page holds the new ones,
/// and exactly that version is approved. An approval never covers what the page does not say.
pub(crate) fn still(
    server: &Server,
    caller: &Caller,
    desk: &Desk<Guarded>,
    StillAsk { key, saw, moved: read }: &StillAsk,
) -> Result<Opened, Refused> {
    let version = confirmed(caller, desk, key, *saw, read)?;
    take_marks(server, caller, key, version);
    opened(server, caller, key, None)
}

/// The same, and says only which version is approved now.
pub(crate) fn confirmed(
    caller: &Caller,
    desk: &Desk<Guarded>,
    key: &Key,
    saw: Version,
    read: &[Dependency],
) -> Result<Version, Refused> {
    app::may_review(caller)?;
    let history = history(caller, key)?;
    let newest = history.last().ok_or_else(|| gone(key))?;
    if newest.version != saw {
        return Err(faster(key));
    }
    if Artifact::asks(&newest.fact).is_some() {
        let help = format!(
            "someone asks about `{key}` and the trash: say yes or no to that first, in Today or on the page"
        );
        return Err(Refused::invalid(help));
    }
    let (artifact, text) = page(newest)?;
    stands(key, &artifact)?;
    let (yes, is_refused) = yes(&history, &decisions(caller, newest)?);
    if yes.is_none() || is_refused {
        let help = format!(
            "nobody approved `{key}` before, or someone refused this version: decide on it on its own page"
        );
        return Err(Refused::invalid_as("not_approved", &help));
    }
    let (moved, now) = moved_as_read(caller, newest, read)?;
    let version = if moved.is_empty() {
        newest.version
    } else {
        renew_page(caller, newest, artifact, &text, &moved, &now)?
    };
    approve(caller, desk, key, version)?;
    Ok(version)
}

/// What moved below this page and where it is now, if the person was shown just that.
fn moved_as_read(
    caller: &Caller,
    newest: &Record,
    read: &[Dependency],
) -> Result<(Vec<Moved>, Vec<Dependency>), Refused> {
    let (moved, _) = moved(caller, newest)?;
    as_read(&newest.key, open(moved, |key| caller.may_see(key)), read)
}

fn as_read(
    page: &Key,
    (moved, closed): (Vec<Moved>, usize),
    read: &[Dependency],
) -> Result<(Vec<Moved>, Vec<Dependency>), Refused> {
    if closed > 0 {
        return Err(cannot("something that it rests on changed, and you may not read it"));
    }
    let now: Option<Vec<Dependency>> = moved
        .iter()
        .map(|one| Some(Dependency::new(one.now().clone(), one.newest.as_ref()?.version)))
        .collect();
    let now = now.ok_or_else(|| cannot("something that it rests on is not in the store any more"))?;
    if now != read { Err(faster(page)) } else { Ok((moved, now)) }
}

/// Makes the version that a yes to a page out of date is about: the same page, resting on what is below it now. The
/// person has seen the page as `shown` and what moved as `read`, or nothing is written. It gives that version, and what
/// a screen would show of it. The yes itself comes after this, with all of its checks.
pub(crate) fn brought_up(
    server: &Server,
    caller: &Caller,
    key: &Key,
    saw: Version,
    shown: Option<String>,
    read: &[Dependency],
) -> Result<(Version, Option<String>), Refused> {
    app::may_review(caller)?;
    let history = history(caller, key)?;
    let newest = history.last().ok_or_else(|| gone(key))?;
    if newest.version != saw {
        return Err(faster(key));
    }
    let desk = app::desk(caller);
    if let Some(shown) = &shown
        && on_screen(&desk, key, saw)? != *shown
    {
        return Err(faster(key));
    }
    // The answer is about the page as it stands, whatever moved below it.
    if Artifact::asks(&newest.fact).is_some() {
        return Ok((saw, shown));
    }
    let (moved, now) = moved_as_read(caller, newest, read)?;
    if moved.is_empty() {
        return Ok((saw, shown));
    }
    if is_within(key.as_str(), Drafted::SCOPE) {
        return Err(cannot("it is a draft of a task"));
    }
    let (artifact, text) = page(newest)?;
    stands(key, &artifact)?;
    // What rests on something out of date is out of date itself, and nobody was shown what is further down.
    let keys: Vec<Key> = now.iter().map(|one| one.key.clone()).collect();
    let below = block_on(Facts::new(caller.store(), server.clock().clone()).get(&keys))?;
    let is_stale = |one: &Seen| one.reasons.iter().any(|reason| matches!(reason, Reason::Stale { .. }));
    if let Some(one) = below.iter().flatten().find(|one| is_stale(one)) {
        return Err(cannot(&format!("`{}`, which it rests on, is out of date itself", one.record.key)));
    }
    let version = renew_page(caller, newest, artifact, &text, &moved, &now)?;
    Ok((version, Some(on_screen(&desk, key, version)?)))
}

/// What names all that a screen shows of this version.
fn on_screen(desk: &Desk<Guarded>, key: &Key, version: Version) -> Result<String, Refused> {
    let query = format!("key={}&version={}", key.as_str().replace('/', "%2F"), version.0);
    let view = block_on(desk.answer(Asked { post: false, path: "/api/artifact", query: &query, body: b"" }));
    Ok(said(&view.body, view.status)?["shown"].as_str().unwrap_or_default().to_owned())
}

fn cannot(why: &str) -> Refused {
    let help = format!(
        "this page cannot be confirmed as it is, because {why}: ask an agent to bring it up to date, or change it"
    );
    Refused::new(StatusCode::CONFLICT, "not_right", help)
}

/// Writes the page with the new values, resting on what is there now.
fn renew_page(
    caller: &Caller,
    newest: &Record,
    artifact: Artifact,
    text: &str,
    moved: &[Moved],
    now: &[Dependency],
) -> Result<Version, Refused> {
    let retired = |status| matches!(status, Status::Wrong | Status::Superseded | Status::Disputed);
    if moved.iter().filter_map(|one| one.newest.as_ref()).any(|one| retired(one.fact.status)) {
        return Err(cannot("something that it rests on is not right any more"));
    }
    if artifact.cites.len() > MOST_CITES {
        return Err(cannot("it has more citations than are followed"));
    }
    let news = news(&artifact, text, moved);
    if news.iter().any(|one| one.renewed == Renewed::Unclear) {
        return Err(cannot("nobody can tell what some of its words say now"));
    }
    let changes: Vec<New> = news.iter().map(as_new).collect();
    let (text, mut cites) = renew(text, &artifact.cites, &changes)
        .ok_or_else(|| cannot("a new value cannot stand where the old one stood"))?;
    // Each link gets the address of now, because the new version was never at another one. Its citations follow it.
    for cite in &mut cites {
        if let Some(source) = moved.iter().find(|one| one.key == cite.key) {
            cite.key = source.now().clone();
        }
    }
    let mut fact = newest.fact.clone();
    fact.value = Artifact { body: Body::Markdown(text), cites, ..artifact }.to_value();
    for link in &mut fact.rests_on {
        if let Some(at) = moved.iter().position(|one| one.is_of(link)) {
            *link = now[at].clone();
        }
    }
    // Two links can have meant one page, by its old address and its new one.
    let mut known = BTreeSet::new();
    fact.rests_on.retain(|link| known.insert(link.clone()));
    let as_read = |one: &Dependency| Expected { key: one.key.clone(), version: Some(one.version) };
    let mut expected: Vec<Expected> = now.iter().map(as_read).collect();
    expected.push(Expected { key: newest.key.clone(), version: Some(newest.version) });
    let write = Write::new(newest.key.clone(), fact);
    match block_on(caller.store().commit(vec![write], expected, Author::default())) {
        Err(StoreError::Conflict { .. }) => Err(faster(&newest.key)),
        done => Ok(done?.versions[0]),
    }
}

/// The same approval as on the page for decisions, with all of its checks.
fn approve(caller: &Caller, desk: &Desk<Guarded>, key: &Key, version: Version) -> Result<(), Refused> {
    let shown = on_screen(desk, key, version)?;
    let body = json!({"act": "approve", "key": key, "version": version, "shown": shown}).to_string();
    let decide = Asked { post: true, path: "/api/decide", query: "", body: body.as_bytes() };
    let done = app::review(caller, desk, decide)?;
    said(&done.body, done.status).map(|_| ())
}

fn said(body: &[u8], status: u16) -> Result<Value, Refused> {
    let said: Value = serde_json::from_slice(body).unwrap_or_default();
    if status < 400 {
        return Ok(said);
    }
    let words = said["problem"].as_str().unwrap_or("the page cannot be approved now");
    let status = StatusCode::from_u16(status).unwrap_or(StatusCode::CONFLICT);
    Err(Refused::new(status, "conflict", words))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

    use super::*;

    /// Scenario: decide-today: Something below is closed to the person
    #[test]
    fn what_a_person_may_not_read_is_counted_and_never_told() {
        let key = |text: &str| Key::parse(text).unwrap();
        let moved = || -> Vec<Moved> {
            let one = |name| Moved { key: key(name), version: Version(1), used: None, newest: None };
            ["prices/milk", "shut/wages"].map(one).into()
        };
        let may_see = |one: &Key| !one.is_within(&key("shut"));
        let (seen, closed) = open(moved(), may_see);
        assert_eq!((seen.iter().map(Moved::now).collect::<Vec<_>>(), closed), (vec![&key("prices/milk")], 1));

        let page = key("notes/shop");
        let read = [Dependency::new(key("prices/milk"), Version(2))];
        let refused = as_read(&page, open(moved(), may_see), &read).err().unwrap();
        assert!(refused.is("not_right"), "a yes cannot cover it");
        assert!(!refused.json().contains("wages"), "{}", refused.json());
    }
}
