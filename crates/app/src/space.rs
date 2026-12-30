//! A space as files: what stands in them, how they are put together with what changed in the space since, and what is wrong
//! with them. It writes nothing, neither to the store nor to a disk.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    Artifact, At, Body, Collection, Face, FileRef, HandedKind, HandedNow, HandedPart, KeptView, Key, Mandate,
    Page, PageKind, Property, Record, Store, Then, Version, ViewFile, ViewNames, Whom, beginning_of, is_type,
    is_views, kind_of_beginning, place_of_views, type_at, type_name, view_name, views_of,
};
use factkeep_core::{
    Difference, KindDiffers, KindFiles, NamedKind, ViewSource, ViewWorld, added_key,
    changes_closed as changes_closed_in, checked_kinds, filled_kind, is_closed_mark, joined_lines,
    kept_of_kind, kind_differences, kinds_as_seen, mandate_problem, read_kinds, standard,
    standard_page_problem, visible, with_closed, with_face, write_kind,
};
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::views::{view_from_text, view_text_now};
use crate::{Error, from_toml};

/// The text of each file, by its path in the folder, such as `types/variety/kind.toml`.
pub type SpaceText = BTreeMap<String, String>;

/// Where kinds stand, in the space and in the folder.
const TYPES: &str = "types";
/// What a kind is, for people.
const ABOUT: &str = "README.md";
/// The text that a new page of a kind begins with.
const BEGINS: &str = "begins.md";
/// What says that a folder is a space.
const SPACE: &str = "space.toml";
/// The form of the files that this program writes.
const FORM: u64 = 1;
/// So many keys are listed at once.
const PART: usize = 1_000;
/// The most letters of a title.
const MOST_TITLE: usize = 100;

/// What a view or a mandate keeps beside its files.
const VIEW_TOML: &str = "view.toml";
const MANDATE_TOML: &str = "mandate.toml";

/// A space as one reader sees it now.
#[derive(Clone, Debug, Default)]
pub struct SpaceNow {
    kinds: BTreeMap<Key, KindNow>,
    /// All that is stored of each kind.
    stored: BTreeMap<Key, Collection>,
    /// The same without what is closed to the reader.
    seen: BTreeMap<Key, Collection>,
    trashed: BTreeSet<Key>,
    /// The views that stand here, each with its file as it is now.
    views: BTreeMap<Key, ViewNow>,
    /// The mandates that stand here, each with its files.
    mandates: BTreeMap<Key, MandateNow>,
    /// The places that have properties of their own, for the world that a view asks.
    places: Vec<(String, String, Vec<Property>)>,
    /// What people call the pages, people and agents that a kind names.
    names: BTreeMap<Key, String>,
    closed: BTreeSet<Key>,
}

/// One view as the files of a space give it.
#[derive(Clone, Debug, Default)]
struct ViewNow {
    /// Its stored text, with the words of now.
    text: String,
    /// Its words for people, byte for byte.
    readme: Option<String>,
    /// What its file needs and is gone.
    problems: Vec<SpaceProblem>,
    /// The version of the stored view.
    version: Option<Version>,
}

/// One mandate as the files of a space give it.
#[derive(Clone, Debug, Default)]
struct MandateNow {
    /// Its files, byte for byte.
    files: BTreeMap<String, String>,
    /// The version of the stored mandate.
    version: Option<Version>,
}

/// The pages of one kind.
#[derive(Clone, Debug, Default)]
struct KindNow {
    title: String,
    /// Its text. Nothing if it is no text, or if nobody wrote one.
    about: Option<String>,
    begins: Option<String>,
    /// Its page as it is stored, and the text for new pages, unless that is in the trash.
    pages: [Option<Artifact>; 2],
    saw: Saw,
}

/// The version of each part of a kind that somebody saw. Nothing if it was not there.
#[derive(Clone, Copy, Debug, Default)]
struct Saw {
    about: Option<Version>,
    begins: Option<Version>,
    has: Option<Version>,
}

/// Files after both sides were put together.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpaceJoined {
    /// Each file as it should be. One that both sides changed in the same place is as it stands in the folder.
    pub files: SpaceText,
    /// Those that both sides changed in the same place, with the text of the space. It is empty if the file is gone there.
    pub both: SpaceText,
    /// Those that the space changed since the folder was got, and that fit together.
    pub came: Vec<String>,
    /// Those of the space that are not in the folder. They stay as they are.
    pub left: Vec<String>,
}

/// Something that is wrong with a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpaceProblem {
    /// The path of the file, or of the folder.
    pub file: String,
    /// The line, from 1, if there is one.
    pub line: Option<usize>,
    /// What is wrong and what to do.
    pub why: String,
}

impl SpaceProblem {
    fn new(file: impl Into<String>, line: Option<usize>, why: impl Into<String>) -> Self {
        Self { file: file.into(), line, why: why.into() }
    }
}

/// What a folder would change.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpaceCheck {
    /// Both sides put together.
    pub joined: SpaceJoined,
    /// What is wrong. If there is something, nobody says what would be different.
    pub wrong: Vec<SpaceProblem>,
    /// What would be different.
    pub differs: Vec<Difference>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SpaceFile {
    form: u64,
    #[allow(dead_code, reason = "a name for people")]
    name: String,
}

/// The first file of a folder, which says what it is.
#[must_use]
pub fn space_file(name: &str) -> (String, String) {
    let name = serde_json::Value::from(visible(name)).to_string();
    (SPACE.into(), format!("form = {FORM}\nname = {name}\n"))
}

/// Where one side begins, where the other one begins, and where it ends. No file with them can be handed in.
const MARKS: [&str; 3] = ["<<<<<<< in this folder", "=======", ">>>>>>> in the space"];

fn is_mark_of_two(line: &str) -> bool {
    line == MARKS[0] || line == MARKS[2]
}

/// One text with both sides, each between marks, for a file that both changed in the same place. What is the same at the
/// beginning and at the end stands there once.
#[must_use]
pub fn both_sides(here: &str, space: &str) -> String {
    let (one, other): (Vec<&str>, Vec<&str>) = (here.lines().collect(), space.lines().collect());
    let first = one.iter().zip(&other).take_while(|(one, other)| one == other).count();
    let (one, other) = (&one[first..], &other[first..]);
    let last = one.iter().rev().zip(other.iter().rev()).take_while(|(one, other)| one == other).count();
    let start = here.lines().take(first);
    let mut all: Vec<&str> = start.chain([MARKS[0]]).collect();
    all.extend(&one[..one.len() - last]);
    all.push(MARKS[1]);
    all.extend(&other[..other.len() - last]);
    all.push(MARKS[2]);
    all.extend(&one[one.len() - last..]);
    all.join("\n") + "\n"
}

fn text_in(record: &Record) -> Option<String> {
    match Artifact::read(&record.fact)?.ok()?.body {
        Body::Markdown(text) => Some(text),
        _ => None,
    }
}

/// The text of the page of a kind with Factkeep as long as nobody wrote it.
fn standard_text(kind: &Key) -> Option<String> {
    let one = standard().into_iter().find(|one| one.key == *kind)?;
    let look = Face { icon: Some(one.icon.into()), color: Some(one.color), ..Face::default() };
    with_face(&format!("{}\n", one.about), &look, &|_| false).ok()
}

fn is_trashed(record: &Record) -> bool {
    record.trashed || Artifact::is_trashed(&record.fact)
}

fn ends(one: &Property) -> impl Iterator<Item = &Key> {
    let from = one.from.as_ref().map(|from| &from.kind.key);
    one.to.iter().map(|to| &to.key).chain(from)
}

/// Every address that a kind names: other kinds, people, agents and mandates.
fn led_to(one: &Collection) -> Vec<&Key> {
    let whom = one.kind.does.iter().filter_map(|one| match &one.rule.as_ref()?.then {
        Then::Task { whom: Some(Whom::Is(key)), .. } | Then::Tell { whom: Whom::Is(key), .. } => Some(key),
        _ => None,
    });
    one.properties.iter().flat_map(ends).chain(whom).chain(&one.kind.works).collect()
}

impl SpaceNow {
    /// Reads the kinds of a space. `is_closed` says what the reader may not read although the store gave it.
    ///
    /// # Errors
    ///
    /// If the store does not answer, or if a kind there cannot be read.
    pub async fn read<S: Store>(store: &S, is_closed: impl Fn(&Key) -> bool) -> Result<Self, Error> {
        Self::read_with_files(store, |_| Err("the files of this space are not here".into()), is_closed).await
    }

    /// The same, with the files that a view or a mandate keeps outside the store, by the SHA-256 of each.
    ///
    /// # Errors
    ///
    /// If the store does not answer, or if a kind there cannot be read.
    pub async fn read_with_files<S: Store>(
        store: &S,
        read_file: impl Fn(&str) -> Result<Vec<u8>, String>,
        is_closed: impl Fn(&Key) -> bool,
    ) -> Result<Self, Error> {
        let types = Key::parse(TYPES).ok();
        let (mut after, mut keys) = (None, Vec::new());
        loop {
            let part = store.scan(types.as_ref(), Page::next(after, PART), At::Latest).await?;
            let Some(last) = part.last().cloned() else { break };
            keys.extend(part);
            after = Some(last);
        }
        let kind_of = |key: &Key| {
            let beside = place_of_views(key).or_else(|| kind_of_beginning(key));
            Some(key).cloned().filter(is_type).or_else(|| beside.filter(is_type))
        };
        keys.retain(|key| kind_of(key).is_some());
        let mut space = Self::default();
        let mut found: BTreeMap<Key, Record> = BTreeMap::new();
        for part in keys.chunks(PART) {
            let records = store.get_many(part, At::Latest).await?;
            // One that left its address since is read where it is now, or not at all.
            let records = part.iter().zip(records).filter_map(|(key, record)| {
                record.filter(|record| record.key == *key).map(|record| (key.clone(), record))
            });
            found.extend(records);
        }
        for key in found.keys().filter_map(kind_of).collect::<BTreeSet<_>>() {
            let page = found.get(&key);
            if page.is_some_and(is_trashed) {
                // Nobody hears that something is there which is closed to them.
                if !is_closed(&key) {
                    space.trashed.insert(key);
                }
                continue;
            }
            let known = standard().into_iter().find(|one| one.key == key).map(|one| one.name.to_owned());
            let stored = page.and_then(|page| Artifact::read(&page.fact)?.ok()).map(|page| page.title);
            // A text for new pages without its kind is no kind.
            let Some(title) = stored.or(known) else { continue };
            let begins = beginning_of(&key).and_then(|key| found.get(&key));
            let has = found.get(&views_of(Some(&key)));
            let version = |one: Option<&Record>| one.map(|one| one.version);
            let saw = Saw { about: version(page), begins: version(begins), has: version(has) };
            let begins_trashed = begins.is_some_and(is_trashed);
            let begins = begins.filter(|page| !is_trashed(page));
            if begins_trashed {
                space.trashed.insert(key.clone());
            }
            let all = match has.and_then(|record| Collection::read(&record.fact)) {
                Some(Ok(all)) => all,
                Some(Err(why)) => {
                    return Err(Error::Invalid(format!("the kind `{key}` cannot be read: {why}")));
                }
                None => Collection::default(),
            };
            space.stored.insert(key.clone(), all);
            let now = KindNow {
                title,
                about: page.map_or_else(|| standard_text(&key), text_in),
                begins: begins.and_then(text_in),
                pages: [page, begins].map(|one| one.and_then(|one| Artifact::read(&one.fact)?.ok())),
                saw,
            };
            space.kinds.insert(key, now);
        }
        space.lead_on(store).await?;
        let named = space.stored.values().flat_map(led_to).chain(space.stored.keys());
        space.closed = named.filter(|key| is_closed(key)).cloned().collect();
        space.seen = kinds_as_seen(&space.stored, |key| !space.closed.contains(key));
        space.kinds.retain(|key, _| space.seen.contains_key(key));
        space.read_folders(store, &read_file, &is_closed).await?;
        Ok(space)
    }

    /// Reads the views, mandates and places that a folder can hold.
    async fn read_folders<S: Store>(
        &mut self,
        store: &S,
        read_file: &impl Fn(&str) -> Result<Vec<u8>, String>,
        is_closed: &impl Fn(&Key) -> bool,
    ) -> Result<(), Error> {
        let mut after = None;
        let mut keys = Vec::new();
        loop {
            let part = store.scan(None, Page::next(after.clone(), PART), At::Latest).await?;
            let Some(last) = part.last().cloned() else { break };
            keys.extend(part);
            after = Some(last);
        }
        let wanted: Vec<Key> = keys
            .into_iter()
            .filter(|key| view_name(key).is_some() || Mandate::is_place(key) || is_views(key))
            .collect();
        let mut found: BTreeMap<Key, Record> = BTreeMap::new();
        for part in wanted.chunks(PART) {
            let records = store.get_many(part, At::Latest).await?;
            let records = part.iter().zip(records).filter_map(|(key, record)| {
                record.filter(|record| record.key == *key).map(|record| (key.clone(), record))
            });
            found.extend(records);
        }
        let trashed_of = |record: &Record| {
            record.trashed || Artifact::read(&record.fact).is_some_and(|one| one.is_ok_and(|one| one.trashed))
        };
        let mut raw_views: BTreeMap<Key, (String, Option<String>, ViewNames, Option<Version>)> =
            BTreeMap::new();
        for (key, record) in &found {
            if is_closed(key) {
                continue;
            }
            if let Some(place) = place_of_views(key).filter(|place| !is_type(place)) {
                if !self.seen.contains_key(&place)
                    && let Some(Ok(all)) = Collection::read(&record.fact)
                    && !trashed_of(record)
                {
                    let called = self.called(&place);
                    self.places.push((place.to_string(), called, all.properties.clone()));
                }
                continue;
            }
            if trashed_of(record) {
                self.trashed.insert(key.clone());
                continue;
            }
            let Some(Ok(artifact)) = Artifact::read(&record.fact) else { continue };
            let Body::Folder(files) = &artifact.body else { continue };
            if view_name(key).is_some() {
                let Some(view_ref) = files.get(VIEW_TOML) else { continue };
                let Some(text) =
                    read_file(&view_ref.sha256).ok().and_then(|bytes| String::from_utf8(bytes).ok())
                else {
                    continue;
                };
                let readme = files.get("README.md").and_then(|file| {
                    read_file(&file.sha256).ok().and_then(|bytes| String::from_utf8(bytes).ok())
                });
                let kept_key = KeptView::key(key, &view_ref.sha256);
                let kept = store.get_many(std::slice::from_ref(&kept_key), At::Latest).await?;
                let names = kept
                    .into_iter()
                    .flatten()
                    .find_map(|record| KeptView::read(&record.fact))
                    .map(|kept| kept.names)
                    .unwrap_or_default();
                raw_views.insert(key.clone(), (text, readme, names, Some(record.version)));
            } else if Mandate::is_place(key) {
                let mut texts = BTreeMap::new();
                for name in [Mandate::FILE, Mandate::WORDS] {
                    if let Some(file) = files.get(name)
                        && let Some(text) =
                            read_file(&file.sha256).ok().and_then(|bytes| String::from_utf8(bytes).ok())
                    {
                        texts.insert(name.to_owned(), text);
                    }
                }
                if texts.contains_key(Mandate::FILE) {
                    self.mandates
                        .insert(key.clone(), MandateNow { files: texts, version: Some(record.version) });
                }
            }
        }
        let parsed: BTreeMap<String, ViewFile> = raw_views
            .iter()
            .filter_map(|(key, (text, ..))| {
                Some((view_name(key)?.to_owned(), from_toml::<ViewFile>(text).ok()?))
            })
            .collect();
        let calleds: Vec<String> = self.seen.keys().map(|key| self.called(key)).collect();
        let sources: Vec<ViewSource<'_>> = self
            .seen
            .iter()
            .zip(&calleds)
            .filter_map(|((key, one), called)| {
                Some(ViewSource {
                    word: type_name(key)?,
                    called: called.as_str(),
                    properties: &one.properties,
                })
            })
            .collect();
        let place_sources: Vec<ViewSource<'_>> = self
            .places
            .iter()
            .map(|(word, called, properties)| ViewSource { word, called, properties })
            .collect();
        for (key, (text, readme, names, version)) in raw_views {
            let world = ViewWorld {
                kinds: &sources,
                places: &place_sources,
                view: &|name| parsed.get(name).cloned(),
            };
            let now = view_text_now(&text, &names, &world);
            let name = view_name(&key).unwrap_or_default();
            let file = format!("views/{name}/{VIEW_TOML}");
            let mut problems: Vec<SpaceProblem> = now
                .problems
                .into_iter()
                .map(|one| SpaceProblem::new(file.clone(), one.line, one.why))
                .collect();
            if let Err(faults) = view_from_text(name, &now.text, &world) {
                for fault in faults {
                    let one = words_problem(&file, fault);
                    if !problems.iter().any(|p| p.line == one.line && p.why == one.why) {
                        problems.push(one);
                    }
                }
            }
            self.views.insert(key, ViewNow { text: now.text, readme, problems, version });
        }
        Ok(())
    }

    /// Finds what the kinds name, where it stands now, and what people call it.
    async fn lead_on<S: Store>(&mut self, store: &S) -> Result<(), Error> {
        let keys: BTreeSet<Key> = self.stored.values().flat_map(led_to).cloned().collect();
        let keys: Vec<Key> = keys.into_iter().collect();
        let mut went = BTreeMap::new();
        for part in keys.chunks(PART) {
            for (key, record) in part.iter().zip(store.get_many(part, At::Latest).await?) {
                let Some(record) = record else { continue };
                if let Some(Ok(page)) = Artifact::read(&record.fact) {
                    self.names.insert(record.key.clone(), page.title);
                }
                if record.key != *key {
                    went.insert(key.clone(), record.key);
                }
            }
        }
        for one in self.stored.values_mut().flat_map(|one| &mut one.properties) {
            let from = one.from.as_mut().map(|from| &mut from.kind);
            for to in one.to.iter_mut().chain(from) {
                if let Some(now) = went.get(&to.key) {
                    to.key.clone_from(now);
                }
            }
        }
        Ok(())
    }

    /// What people call it.
    fn called(&self, key: &Key) -> String {
        let name = self.kinds.get(key).map(|one| &one.title).or_else(|| self.names.get(key));
        name.cloned().unwrap_or_else(|| key.as_str().rsplit('/').next().unwrap_or_default().to_owned())
    }

    /// The files of the space. With those from before, what is the same stays letter by letter, with its comments.
    #[must_use]
    pub fn files(&self, before: &SpaceText) -> SpaceText {
        let mut files = SpaceText::new();
        for (key, one) in &self.kinds {
            let old = |name: &str| before.get(&path(key, name));
            let both = old(KindFiles::KIND).map(|kind| KindFiles {
                kind: kind.clone(),
                rules: old(KindFiles::RULES).cloned().unwrap_or_default(),
            });
            let Some(kind) = write_kind(key, Some(&one.title), &self.seen, both.as_ref()) else { continue };
            let rules = Some(kind.rules).filter(|rules| !rules.is_empty());
            let texts = [
                (ABOUT, one.about.clone()),
                (BEGINS, one.begins.clone()),
                (KindFiles::KIND, Some(kind.kind)),
                (KindFiles::RULES, rules),
            ];
            files.extend(texts.into_iter().filter_map(|(name, text)| Some((path(key, name), text?))));
        }
        for (key, one) in &self.views {
            let Some(name) = view_name(key) else { continue };
            files.insert(format!("views/{name}/{VIEW_TOML}"), one.text.clone());
            if let Some(readme) = &one.readme {
                files.insert(format!("views/{name}/README.md"), readme.clone());
            }
        }
        for (key, one) in &self.mandates {
            for (name, text) in &one.files {
                files.insert(format!("{key}/{name}"), text.clone());
            }
        }
        files
    }

    /// What the views that stand here need and is gone, each with its file and its line.
    #[must_use]
    pub fn problems(&self) -> Vec<SpaceProblem> {
        self.views.values().flat_map(|one| one.problems.clone()).collect()
    }

    /// Puts a folder together with what changed in the space. `got` has the files as they were got, and `here` as they are
    /// now.
    #[must_use]
    pub fn joined(&self, got: &SpaceText, here: &SpaceText) -> SpaceJoined {
        let now = self.files(got);
        let mut all = SpaceJoined::default();
        for (path, now) in now.iter().filter(|(path, _)| !here.contains_key(*path)) {
            all.files.insert(path.clone(), now.clone());
            all.left.push(path.clone());
        }
        for (path, mine) in here {
            let (base, now) = (got.get(path), now.get(path));
            let text = match (base, now) {
                // It says what the folder is, and the space knows nothing of it.
                _ if path == SPACE => mine.clone(),
                _ if now == Some(mine) || (now.is_none() && base.is_none()) => mine.clone(),
                // Nobody touched it here, so it goes as it does in the space.
                (Some(base), None) if base == mine => continue,
                (Some(base), Some(now)) if base == mine => {
                    all.came.push(path.clone());
                    now.clone()
                }
                (Some(base), Some(now)) if base == now => mine.clone(),
                _ => {
                    let whole = base.zip(now).and_then(|(base, now)| joined_lines(base, mine, now));
                    if whole.is_some() {
                        all.came.push(path.clone());
                    } else {
                        all.both.insert(path.clone(), now.cloned().unwrap_or_default());
                    }
                    whole.unwrap_or_else(|| mine.clone())
                }
            };
            all.files.insert(path.clone(), text);
        }
        all
    }

    /// What this folder would change, and what is wrong with it. It writes nothing.
    #[must_use]
    pub fn check(&self, got: &SpaceText, here: &SpaceText) -> SpaceCheck {
        let (joined, changed, mut wrong) = self.looked_at(got, here);
        wrong.extend(self.unchanged_problems(&changed));
        if wrong.is_empty() {
            match self.changed(&joined.files, &changed) {
                Ok(differs) => return SpaceCheck { joined, wrong, differs },
                Err(problem) => wrong.push(problem),
            }
        }
        SpaceCheck { joined, wrong, differs: Vec::new() }
    }

    /// What unchanged views need and is gone, which the files themselves still say.
    fn unchanged_problems(&self, changed: &Changed) -> Vec<SpaceProblem> {
        self.views
            .iter()
            .filter(|(key, _)| !changed.views.contains(*key))
            .flat_map(|(_, one)| one.problems.clone())
            .collect()
    }

    /// The kinds that this folder makes, as far as the reader knows. Something that is closed to them can stand there.
    #[must_use]
    pub fn new_kinds(&self, got: &SpaceText, here: &SpaceText) -> Vec<Key> {
        let (_, changed, _) = self.looked_at(got, here);
        changed.kinds.into_iter().filter(|key| !self.kinds.contains_key(key)).collect()
    }

    /// Both sides together, what says something else than the space, and what is wrong with any file.
    fn looked_at(&self, got: &SpaceText, here: &SpaceText) -> (SpaceJoined, Changed, Vec<SpaceProblem>) {
        let joined = self.joined(got, here);
        let mut wrong = Vec::new();
        for (path, theirs) in &joined.both {
            let why = if theirs.is_empty() {
                "it is gone in the space, and it changed here: get the space again, or take it out here"
            } else {
                "somebody changed the same lines in the space: get the space again, and look at both"
            };
            wrong.push(SpaceProblem::new(path, None, why));
        }
        let now = self.files(got);
        let mut changed = Changed::default();
        for (path, text) in &joined.files {
            let stood = now.get(path);
            if stood == Some(text) {
                continue;
            }
            if let Some(at) = text.lines().position(is_mark_of_two) {
                let why = "both sides still stand here: keep what is right, and take the three marks out";
                wrong.push(SpaceProblem::new(path, Some(at + 1), why));
                continue;
            }
            if let Some(line) = added_key(stood.map_or("", String::as_str), text) {
                let why = "this looks like a key or a password: take it out of the file";
                wrong.push(SpaceProblem::new(path, Some(line), why));
            }
            match kind_of_path(path) {
                Ok(InFolder::Space) => wrong.extend(space_problem(text)),
                Ok(InFolder::Kind(key)) if self.trashed.contains(&key) => {
                    let why = "this kind is in the trash: a person can bring it back, or give the folder another name";
                    wrong.push(SpaceProblem::new(path, None, why));
                }
                Ok(InFolder::Kind(key)) => {
                    changed.kinds.insert(key);
                }
                Ok(InFolder::View(key)) => {
                    changed.views.insert(key);
                }
                Ok(InFolder::Mandate(key)) => {
                    changed.mandates.insert(key);
                }
                Err(why) => wrong.push(SpaceProblem::new(path, None, why)),
            }
        }
        (joined, changed, wrong)
    }

    /// What these kinds are as their files say, after everything was asked of them that the reader can see.
    fn asked(
        &self,
        files: &SpaceText,
        changed: &Changed,
        new_id: impl FnMut() -> String,
    ) -> Result<Asked, SpaceProblem> {
        let text = |key: &Key, name: &str| files.get(&path(key, name)).cloned();
        let mut read = BTreeMap::new();
        let mut titles = BTreeMap::new();
        for key in &changed.kinds {
            let kind = text(key, KindFiles::KIND).ok_or_else(|| {
                let why = "a new kind needs this file, with a `title` and with what its pages have";
                SpaceProblem::new(path(key, KindFiles::KIND), None, why)
            })?;
            let one = KindFiles { kind, rules: text(key, KindFiles::RULES).unwrap_or_default() };
            titles.insert(key.clone(), one.title());
            read.insert(key.clone(), one);
        }
        let after = read_kinds(&read, &self.seen, new_id).map_err(told)?;
        for (key, title) in &titles {
            self.may_be_called(key, title.as_deref())
                .map_err(|why| SpaceProblem::new(path(key, KindFiles::KIND), None, why))?;
        }
        let titles: BTreeMap<Key, String> =
            titles.into_iter().map(|(key, title)| (key, title.unwrap_or_default())).collect();
        // Whoever sees only a part gets the words for it first, and all else is asked of what they see.
        let whole = with_closed(after.clone(), &read, &self.stored, |key| !self.closed.contains(key));
        let whole = whole.map_err(told)?;
        let called = |key: &Key| titles.get(key).cloned().unwrap_or_else(|| self.called(key));
        let seen = checked_kinds(after, &read, &self.seen, called).map_err(told)?;
        // The world that a view asks, as far as this reader may see it.
        let mut all_seen = self.seen.clone();
        all_seen.extend(seen.iter().map(|(key, one)| (key.clone(), one.clone())));
        let calleds: Vec<String> = all_seen.keys().map(&called).collect();
        let sources: Vec<ViewSource<'_>> = all_seen
            .iter()
            .zip(&calleds)
            .filter_map(|((key, one), called)| {
                Some(ViewSource {
                    word: type_name(key)?,
                    called: called.as_str(),
                    properties: &one.properties,
                })
            })
            .collect();
        let place_sources: Vec<ViewSource<'_>> = self
            .places
            .iter()
            .map(|(word, called, properties)| ViewSource { word, called, properties })
            .collect();
        let view_keys: BTreeSet<Key> = self.views.keys().chain(&changed.views).cloned().collect();
        let parsed_views: BTreeMap<String, ViewFile> = view_keys
            .iter()
            .filter_map(|key| {
                let name = view_name(key)?;
                let text = files.get(&format!("views/{name}/{VIEW_TOML}"))?;
                Some((name.to_owned(), from_toml::<ViewFile>(text).ok()?))
            })
            .collect();
        let world = ViewWorld {
            kinds: &sources,
            places: &place_sources,
            view: &|name| parsed_views.get(name).cloned(),
        };
        let mut views = BTreeMap::new();
        for key in &view_keys {
            let name = view_name(key).ok_or_else(|| {
                SpaceProblem::new(key.to_string(), None, "a view stands right below `views/`")
            })?;
            let file = format!("views/{name}/{VIEW_TOML}");
            let body = files.get(&file).ok_or_else(|| {
                SpaceProblem::new(
                    file.clone(),
                    None,
                    "a view needs this file, with `view = 1`, a title and what it shows",
                )
            })?;
            let view = view_from_text(name, body, &world)
                .map_err(|faults| words_problem(&file, faults.first().cloned().unwrap_or_default()))?;
            if changed.views.contains(key) {
                let mut folder = BTreeMap::new();
                let prefix = format!("views/{name}/");
                for (path, text) in files.iter().filter(|(path, _)| path.starts_with(&prefix)) {
                    folder.insert(path[prefix.len()..].to_owned(), text.clone());
                }
                if !folder.contains_key("README.md") && !self.views.contains_key(key) {
                    folder.insert("README.md".into(), format!("# {}\n", view.title));
                }
                views.insert(key.clone(), FolderFiles { title: view.title, files: folder });
            }
        }
        let mandate_keys: BTreeSet<Key> = self.mandates.keys().chain(&changed.mandates).cloned().collect();
        let mut mandates = BTreeMap::new();
        for key in &mandate_keys {
            let prefix = format!("{key}/");
            let folder: BTreeMap<String, String> = files
                .iter()
                .filter(|(path, _)| path.starts_with(&prefix))
                .map(|(path, text)| (path[prefix.len()..].to_owned(), text.clone()))
                .collect();
            let file = format!("{key}/{}", Mandate::FILE);
            let body = folder.get(Mandate::FILE).ok_or_else(|| {
                SpaceProblem::new(
                    file.clone(),
                    None,
                    "a mandate needs this file, with what it covers and until when",
                )
            })?;
            let mandate: Mandate = from_toml(body).map_err(|why| words_problem(&file, why))?;
            if let Some(why) = mandate_problem(key, &mandate) {
                return Err(SpaceProblem::new(file, None, why));
            }
            if changed.mandates.contains(key) {
                let words = folder.get(Mandate::WORDS).map(String::as_str).unwrap_or_default();
                let title = words
                    .lines()
                    .find_map(|line| line.strip_prefix("# ").map(str::trim))
                    .filter(|title| !title.is_empty())
                    .map_or_else(|| called_name(key), str::to_owned);
                mandates.insert(key.clone(), FolderFiles { title, files: folder });
            }
        }
        Ok(Asked { read, titles, seen, whole, views, mandates })
    }

    /// Why a kind cannot be called this, or nothing. One that has no name yet can stay so.
    fn may_be_called(&self, key: &Key, title: Option<&str>) -> Result<(), String> {
        if title.is_some_and(|title| self.kinds.get(key).is_some_and(|one| one.title == title)) {
            return Ok(());
        }
        let title = title.unwrap_or_default();
        let is_name = !title.trim().is_empty()
            && title.chars().count() <= MOST_TITLE
            && !title.chars().any(char::is_control);
        if !is_name {
            return Err(format!(
                "say what people call it: `title = \"Order\"`, one line of at most {MOST_TITLE} letters"
            ));
        }
        standard_page_problem(key, None, Some(&text_page(title, String::new()))).map_or(Ok(()), Err)
    }

    /// What differs after these kinds are as their files say.
    fn changed(&self, files: &SpaceText, changed: &Changed) -> Result<Vec<Difference>, SpaceProblem> {
        let text = |key: &Key, name: &str| files.get(&path(key, name)).cloned();
        let mut last = 0;
        let new_id = || {
            last += 1;
            format!("new-{last}")
        };
        let Asked { titles, seen: after, views, mandates, .. } = self.asked(files, changed, new_id)?;
        let called = |key: &Key| titles.get(key).cloned().unwrap_or_else(|| self.called(key));
        let mut differs = self.told_apart(&self.seen, after, &called, &text);
        for (key, one) in &views {
            let stood = self.views.contains_key(key);
            differs.push(Difference {
                how: if stood { KindDiffers::Changed } else { KindDiffers::New },
                key: key.clone(),
                says: if stood {
                    format!("The view {} changes.", visible(&one.title))
                } else {
                    format!("A new view: {}.", visible(&one.title))
                },
                more: Vec::new(),
                look: false,
            });
        }
        for (key, one) in &mandates {
            let stood = self.mandates.contains_key(key);
            differs.push(Difference {
                how: if stood { KindDiffers::Changed } else { KindDiffers::New },
                key: key.clone(),
                says: if stood {
                    format!("The mandate {} changes, and asks for its own yes.", visible(&one.title))
                } else {
                    format!("A new mandate: {}. It asks for its own yes.", visible(&one.title))
                },
                more: Vec::new(),
                look: true,
            });
        }
        Ok(differs)
    }

    /// What differs for a reader, if these kinds come in place of those before. `text` gives the texts after that.
    fn told_apart(
        &self,
        before: &BTreeMap<Key, Collection>,
        after: BTreeMap<Key, Collection>,
        called: &dyn Fn(&Key) -> String,
        text: &dyn Fn(&Key, &str) -> Option<String>,
    ) -> Vec<Difference> {
        let named = |all: &'_ BTreeMap<Key, Collection>| -> BTreeMap<Key, (String, Collection)> {
            all.iter().map(|(key, one)| (key.clone(), (called(key), one.clone()))).collect()
        };
        let mut whole = before.clone();
        let kinds: Vec<Key> = after.keys().cloned().collect();
        whole.extend(after);
        let (now, mut old) = (named(&whole), named(before));
        old.iter_mut().for_each(|(key, one)| one.0 = self.called(key));
        let mut differs = kind_differences(&shown(&old), &shown(&now), called);
        for key in &kinds {
            let stood = self.kinds.get(key);
            let title = visible(&called(key));
            let texts = [
                (ABOUT, stood.and_then(|one| one.about.as_ref()), format!("The text of {title}")),
                (
                    BEGINS,
                    stood.and_then(|one| one.begins.as_ref()),
                    format!("The text that a new {title} begins with"),
                ),
            ];
            for (name, stood, what) in texts {
                let now = text(key, name);
                if now.as_ref() == stood {
                    continue;
                }
                let stood = self.kinds.contains_key(key);
                let how = if stood { KindDiffers::Changed } else { KindDiffers::New };
                let says = format!("{what} {}.", if stood { "changes" } else { "is new" });
                // An agent goes by the text that its page begins with, so a person reads it.
                differs.push(Difference {
                    how,
                    key: key.clone(),
                    says,
                    more: Vec::new(),
                    look: name == BEGINS,
                });
            }
        }
        differs
    }

    /// Everything that a yes to this folder would write, each with the version that whoever hands it in saw. It is empty if
    /// nothing is different. `new_id` gives an id that was never used.
    ///
    /// What is closed to whoever hands it in is only a mark in it: see [`HandedKind`](factkeep_contract::HandedKind).
    ///
    /// # Errors
    ///
    /// All that is wrong, as [`SpaceNow::check`] says it.
    pub fn handed(
        &self,
        got: &SpaceText,
        here: &SpaceText,
        new_id: impl FnMut() -> String,
    ) -> Result<Vec<HandedPart>, Vec<SpaceProblem>> {
        let (joined, changed, wrong) = self.looked_at(got, here);
        let mut wrong = wrong;
        wrong.extend(self.unchanged_problems(&changed));
        if !wrong.is_empty() {
            return Err(wrong);
        }
        self.parts(&joined.files, &changed, new_id).map_err(|problem| vec![problem])
    }

    fn parts(
        &self,
        files: &SpaceText,
        changed: &Changed,
        new_id: impl FnMut() -> String,
    ) -> Result<Vec<HandedPart>, SpaceProblem> {
        let Asked { read, titles, seen, whole, views, mandates } = self.asked(files, changed, new_id)?;
        let called = |key: &Key| titles.get(key).cloned().unwrap_or_else(|| self.called(key));
        // All that the reader sees fits. What does not fit now is about something else, and that is all they hear.
        let hidden = |problem: factkeep_core::FileProblem| {
            let problem = told(problem);
            if self.closed.is_empty() {
                return problem;
            }
            let why = "this does not fit something that is closed to you: ask a person who can see it";
            SpaceProblem::new(problem.file, None, why)
        };
        let whole = checked_kinds(whole, &read, &self.stored, called).map_err(hidden)?;
        let (nothing, no_kind) = (KindNow::default(), Collection::default());
        let mut parts = Vec::new();
        for (key, has) in whole {
            let stood = self.kinds.get(&key).unwrap_or(&nothing);
            let title = called(&key);
            let text = |name: &str| files.get(&path(&key, name)).cloned();
            let is_first = stood.saw.about.is_none();
            let about = text(ABOUT).or_else(|| is_first.then(|| standard_text(&key)).flatten());
            let [_, begins] = &stood.pages;
            if about != stood.about || title != stood.title || is_first {
                let now = HandedNow::Page { title: title.clone(), text: about };
                parts.push(HandedPart { key: key.clone(), saw: stood.saw.about, now });
            }
            let first = text(BEGINS).filter(|now| Some(now) != stood.begins.as_ref());
            let first = first.filter(|now| !now.is_empty() || begins.is_some());
            if let Some((at, first)) = beginning_of(&key).zip(first) {
                let now = HandedNow::Page { title: title.clone(), text: Some(first) };
                parts.push(HandedPart { key: at, saw: stood.saw.begins, now });
            }
            let old = self.stored.get(&key).unwrap_or(&no_kind);
            // A newer form alone is no change.
            if *old != (Collection { format: old.format, ..has }) {
                let Some(seen) = seen.get(&key) else { continue };
                let now = HandedNow::Kind(kept_of_kind(seen, old, |key| !self.closed.contains(key)));
                parts.push(HandedPart { key: views_of(Some(&key)), saw: stood.saw.has, now });
            }
        }
        for (key, one) in views {
            let saw = self.views.get(&key).and_then(|one| one.version);
            if let Some(old) = self.views.get(&key)
                && old.text == one.files.get(VIEW_TOML).map_or("", String::as_str)
                && old.readme == one.files.get("README.md").cloned()
            {
                continue;
            }
            parts.push(HandedPart { key, saw, now: HandedNow::Files { title: one.title, files: one.files } });
        }
        for (key, one) in mandates {
            let saw = self.mandates.get(&key).and_then(|one| one.version);
            if self.mandates.get(&key).is_some_and(|old| old.files == one.files) {
                continue;
            }
            parts.push(HandedPart { key, saw, now: HandedNow::Files { title: one.title, files: one.files } });
        }
        Ok(parts)
    }
}

impl SpaceNow {
    /// The keys that a yes must still find as this reader saw them, besides the pages that it writes. A change here
    /// changes what a rule does, what a sum adds up, or whom it tells.
    #[must_use]
    pub fn depended_on(&self, parts: &[HandedPart]) -> BTreeSet<Key> {
        let mut keys = BTreeSet::new();
        for HandedPart { key, now, .. } in parts {
            if let Some(place) = Place::of(key) {
                keys.insert(place.kind.clone());
                keys.insert(views_of(Some(&place.kind)));
                if let Some(begins) = beginning_of(&place.kind) {
                    keys.insert(begins);
                }
            }
            if let HandedNow::Files { files, .. } = now {
                if view_name(key).is_some() {
                    if let Some(parsed) =
                        files.get(VIEW_TOML).and_then(|text| from_toml::<ViewFile>(text).ok())
                    {
                        let words = parsed
                            .read
                            .values()
                            .filter_map(|one| one.kind.as_deref())
                            .chain(parsed.stands_on());
                        for word in words {
                            if let Ok(kind) = Key::parse(&format!("{TYPES}/{word}")) {
                                keys.insert(kind);
                            }
                        }
                    }
                    keys.insert(key.clone());
                } else if Mandate::is_place(key) {
                    keys.insert(key.clone());
                    if let Some(home) = Mandate::home(key) {
                        keys.insert(home);
                    }
                }
            }
            if let HandedNow::Kind(HandedKind { properties, does, works, .. }) = now {
                let kind = PageKind { does: does.clone(), works: works.clone(), ..PageKind::default() };
                let one = Collection { properties: properties.clone(), kind, ..Collection::default() };
                keys.extend(led_to(&one).into_iter().cloned());
            }
        }
        for one in self.stored.values() {
            keys.extend(led_to(one).into_iter().cloned());
        }
        let kinds: Vec<Key> = keys.iter().filter(|key| is_type(key)).cloned().collect();
        for kind in kinds {
            keys.insert(views_of(Some(&kind)));
        }
        keys
    }

    /// What a yes to these parts stores, with what is stored now in place of each mark. Whoever says yes may read what
    /// `may_read` says.
    ///
    /// Read the space with nothing closed for this, and store all in one commit that expects each version.
    ///
    /// # Errors
    ///
    /// Why nobody can say yes to it now, or why this person cannot.
    pub fn to_write(
        &self,
        parts: &[HandedPart],
        may_read: impl Fn(&Key) -> bool,
    ) -> Result<Vec<ToWrite>, HandedProblem> {
        let after = self.after(parts, &may_read)?;
        if after.changes_closed {
            return Err(HandedProblem::Closed);
        }
        let called = |key: &Key| after.titles.get(key).cloned().unwrap_or_else(|| self.called(key));
        let is_open = self.stored.keys().chain(self.stored.values().flat_map(led_to)).all(&may_read);
        let unfit = |why: String| {
            let closed = "it does not fit something that is closed to you: ask a person who can see it";
            HandedProblem::DoesNotFit(if is_open { why } else { closed.into() })
        };
        for (key, title) in &after.titles {
            self.may_be_called(key, Some(title)).map_err(unfit)?;
        }
        let kinds = checked_kinds(after.kinds, &BTreeMap::new(), &self.stored, called)
            .map_err(|problem| unfit(problem.to_string()))?;
        let mut all = Vec::new();
        for HandedPart { key, saw, now } in parts {
            let place = Place::of(key).ok_or_else(|| no_place(key))?;
            let (page, files) = match now {
                HandedNow::Page { title, text } => {
                    (with_text(self.page_at(&place).as_ref(), title, text.clone()), BTreeMap::new())
                }
                HandedNow::Kind(_) => {
                    let has = kinds.get(&place.kind).ok_or_else(|| no_place(key))?;
                    let body = Body::Json(serde_json::json!(has));
                    (
                        Artifact {
                            body,
                            ..text_page(&format!("The views of {}", place.kind), String::new())
                        },
                        BTreeMap::new(),
                    )
                }
                HandedNow::Files { title, files } => {
                    let refs: BTreeMap<String, FileRef> = files
                        .iter()
                        .map(|(name, text)| {
                            let sha256: String =
                                Sha256::digest(text.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
                            (name.clone(), FileRef { sha256, size: text.len() as u64 })
                        })
                        .collect();
                    let page = Artifact {
                        title: title.clone(),
                        body: Body::Folder(refs),
                        cites: Vec::new(),
                        from_file: None,
                        trashed: false,
                        asks: None,
                    };
                    (page, files.clone())
                }
            };
            all.push(ToWrite { key: key.clone(), saw: *saw, page, files });
        }
        Ok(all)
    }

    /// What a reader learns of these parts: what will be different, and only that there is something closed if there is.
    ///
    /// Read the space with nothing closed for this.
    ///
    /// # Errors
    ///
    /// If something was changed since it was handed in.
    pub fn shown(
        &self,
        parts: &[HandedPart],
        may_read: impl Fn(&Key) -> bool,
    ) -> Result<HandedShown, HandedProblem> {
        let after = self.after(parts, &may_read)?;
        let called = |key: &Key| after.titles.get(key).cloned().unwrap_or_else(|| self.called(key));
        let text = |kind: &Key, name: &str| {
            let handed = parts.iter().find_map(|part| {
                Place::of(&part.key).filter(|place| place.kind == *kind && place.file == name)?;
                if let HandedNow::Page { text, .. } = &part.now { text.clone() } else { None }
            });
            let stood = self.kinds.get(kind);
            handed.or_else(|| {
                stood.and_then(|one| if name == ABOUT { one.about.clone() } else { one.begins.clone() })
            })
        };
        let before = kinds_as_seen(&self.stored, &may_read);
        let kinds = kinds_as_seen(&after.kinds, &may_read);
        let mut differs = self.told_apart(&before, kinds, &called, &text);
        let mut texts = Vec::new();
        for HandedPart { key, now, .. } in parts {
            if let HandedNow::Files { title, .. } = now {
                if !may_read(key) {
                    continue;
                }
                let (stood, what) = if view_name(key).is_some() {
                    (self.views.contains_key(key), "view")
                } else {
                    (self.mandates.contains_key(key), "mandate")
                };
                let says = match (what, stood) {
                    ("view", false) => format!("A new view: {}.", visible(title)),
                    ("view", true) => format!("The view {} changes.", visible(title)),
                    (_, false) => format!("A new mandate: {}. It asks for its own yes.", visible(title)),
                    (_, true) => {
                        format!("The mandate {} changes, and asks for its own yes.", visible(title))
                    }
                };
                differs.push(Difference {
                    how: if stood { KindDiffers::Changed } else { KindDiffers::New },
                    key: key.clone(),
                    says,
                    more: Vec::new(),
                    look: what == "mandate",
                });
                continue;
            }
            let (Some(place), HandedNow::Page { text: Some(now), .. }) = (Place::of(key), now) else {
                continue;
            };
            if !may_read(&place.kind) {
                continue;
            }
            let title = called(&place.kind);
            let what = if place.file == ABOUT {
                format!("The text of {title}")
            } else {
                format!("The text that a new {title} begins with")
            };
            let stood = self.kinds.get(&place.kind);
            let stood = stood
                .and_then(|one| if place.file == ABOUT { one.about.clone() } else { one.begins.clone() });
            if stood.as_ref() != Some(now) {
                texts.push(HandedText { what, before: stood, now: now.clone() });
            }
        }
        // Whoever handed it in could see all that it names, and its title can say so.
        let is_open = names_in(parts).iter().all(&may_read);
        Ok(HandedShown {
            differs,
            texts,
            closed: after.changes_closed,
            basis: self.basis_for(parts, &may_read),
            is_open,
        })
    }

    /// The kinds after these parts, with all that is closed to anybody in its place.
    fn after(&self, parts: &[HandedPart], may_read: &dyn Fn(&Key) -> bool) -> Result<After, HandedProblem> {
        let (mut titles, mut kinds) = (BTreeMap::new(), BTreeMap::new());
        let (mut moved, mut changes_closed) = (BTreeSet::new(), false);
        let (nothing, no_kind) = (Saw::default(), Collection::default());
        for HandedPart { key, saw, now } in parts {
            let place = Place::of(key).ok_or_else(|| no_place(key))?;
            if view_name(&place.kind).is_some() || Mandate::is_place(&place.kind) {
                let version = if view_name(&place.kind).is_some() {
                    self.views.get(&place.kind).and_then(|one| one.version)
                } else {
                    self.mandates.get(&place.kind).and_then(|one| one.version)
                };
                if version != *saw || self.trashed.contains(&place.kind) {
                    moved.insert(key.clone());
                    continue;
                }
                changes_closed |= !may_read(&place.kind);
                match now {
                    HandedNow::Files { title, .. } => {
                        titles.insert(place.kind.clone(), title.clone());
                    }
                    _ => return Err(no_place(key)),
                }
                continue;
            }
            let stands = self.kinds.get(&place.kind).map_or(&nothing, |one| &one.saw);
            let version = match place.file {
                ABOUT => stands.about,
                BEGINS => stands.begins,
                _ => stands.has,
            };
            if version != *saw || self.trashed.contains(&place.kind) {
                moved.insert(key.clone());
                continue;
            }
            changes_closed |= !may_read(&place.kind);
            let old = self.stored.get(&place.kind).unwrap_or(&no_kind);
            match (now, place.file) {
                (HandedNow::Page { title, .. }, ABOUT) => {
                    titles.insert(place.kind.clone(), title.clone());
                    kinds.entry(place.kind).or_insert_with(|| old.clone());
                }
                (HandedNow::Page { .. }, BEGINS) => {
                    kinds.entry(place.kind).or_insert_with(|| old.clone());
                }
                (HandedNow::Kind(handed), KindFiles::KIND) => {
                    let Some(whole) = filled_kind(handed, old) else {
                        moved.insert(key.clone());
                        continue;
                    };
                    changes_closed |= changes_closed_in(old, &whole, may_read);
                    kinds.insert(place.kind, whole);
                }
                _ => return Err(no_place(key)),
            }
        }
        if !moved.is_empty() {
            // It can be out of date because of something that this reader must not hear of.
            return Err(HandedProblem::OutOfDate(moved.into_iter().filter(may_read).collect()));
        }
        Ok(After { titles, kinds, changes_closed })
    }

    /// What the question rests on, besides the parts themselves: the kinds it names, their properties, and the names of
    /// people and kinds. A change here is a change to what a person agreed to. Only what this reader may read counts.
    fn basis_for(&self, parts: &[HandedPart], may_read: &impl Fn(&Key) -> bool) -> String {
        let mut rows = Vec::new();
        for key in self.depended_on(parts) {
            if !may_read(&key) {
                rows.push(serde_json::json!({"closed": true}));
                continue;
            }
            if let Some(kind) = place_of_views(&key) {
                rows.push(serde_json::json!({"key": key, "stored": self.stored.get(&kind)}));
            } else if let Some(view) = self.views.get(&key) {
                rows.push(serde_json::json!({
                    "key": key,
                    "text": view.text,
                    "readme": view.readme,
                    "version": view.version,
                    "trashed": self.trashed.contains(&key),
                }));
            } else if let Some(mandate) = self.mandates.get(&key) {
                rows.push(serde_json::json!({
                    "key": key,
                    "files": mandate.files,
                    "version": mandate.version,
                    "trashed": self.trashed.contains(&key),
                }));
            } else if is_type(&key) {
                rows.push(serde_json::json!({"key": key, "stored": self.stored.get(&key)}));
                if let Some(one) = self.kinds.get(&key) {
                    rows.push(serde_json::json!({
                        "key": key,
                        "title": one.title,
                        "about": one.about,
                        "begins": one.begins,
                        "trashed": self.trashed.contains(&key),
                    }));
                }
            } else if let Some(kind) = kind_of_beginning(&key) {
                if let Some(one) = self.kinds.get(&kind) {
                    rows.push(serde_json::json!({
                        "key": key,
                        "kind": kind,
                        "title": one.title,
                        "begins": one.begins,
                        "trashed": self.trashed.contains(&kind),
                    }));
                }
            } else {
                rows.push(serde_json::json!({
                    "key": key,
                    "name": self.names.get(&key),
                    "closed": self.closed.contains(&key),
                }));
            }
        }
        let text = serde_json::to_string(&rows).unwrap_or_default();
        // A small hash, so that what crosses the wire is short and tells no more than the reader may see.
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for byte in text.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        format!("{hash:016x}")
    }

    fn page_at(&self, place: &Place) -> Option<Artifact> {
        let [page, begins] = &self.kinds.get(&place.kind)?.pages;
        if place.file == ABOUT { page.clone() } else { begins.clone() }
    }
}

/// One thing that a yes stores.
#[derive(Clone, Debug, PartialEq)]
pub struct ToWrite {
    /// Where.
    pub key: Key,
    /// The version that must still stand there. Nothing if there must be none.
    pub saw: Option<Version>,
    /// What.
    pub page: Artifact,
    /// The files of a folder body, by their name, so that they can be kept beside the fact.
    pub files: BTreeMap<String, String>,
}

/// What a reader learns of a hand-in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HandedShown {
    /// What will be different.
    pub differs: Vec<Difference>,
    /// Whether it changes something that is closed to them. Say so in the words of [`CLOSED`](factkeep_core::CLOSED), and
    /// nothing else.
    pub closed: bool,
    /// The texts that it writes. Agents go by them, so nobody says yes without having them.
    pub texts: Vec<HandedText>,
    /// What the question rests on, besides the parts themselves.
    pub basis: String,
    /// Whether this reader may read all that the hand-in names. If not, its title is not for them either.
    pub is_open: bool,
}

/// A text that a hand-in writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandedText {
    /// Which text it is, in words.
    pub what: String,
    /// As it stands now. Nothing if there is none.
    pub before: Option<String>,
    /// As it is after the yes.
    pub now: String,
}

/// Every address that these parts name: where they stand, and other kinds, people, agents and mandates.
#[must_use]
pub fn names_in(parts: &[HandedPart]) -> BTreeSet<Key> {
    let mut all = BTreeSet::new();
    for HandedPart { key, now, .. } in parts {
        all.insert(Place::of(key).map_or_else(|| key.clone(), |place| place.kind));
        if let HandedNow::Files { files, .. } = now
            && let Some(view) = files.get(VIEW_TOML).and_then(|text| from_toml::<ViewFile>(text).ok())
        {
            let kinds = view.read.values().filter_map(|one| one.kind.as_deref()).chain(view.stands_on());
            for word in kinds {
                if let Ok(kind) = Key::parse(&format!("{TYPES}/{word}")) {
                    all.insert(kind);
                }
            }
        }
        if let HandedNow::Kind(HandedKind { properties, does, works, .. }) = now {
            let kind = PageKind { does: does.clone(), works: works.clone(), ..PageKind::default() };
            let one = Collection { properties: properties.clone(), kind, ..Collection::default() };
            all.extend(led_to(&one).into_iter().filter(|key| !is_closed_mark(key)).cloned());
        }
    }
    all
}

/// Why a hand-in cannot be approved.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum HandedProblem {
    /// Something changed since it was made. These are the places that the reader may read, and there can be none.
    #[error("this was changed since it was handed in: ask whoever handed it in to get the space again")]
    OutOfDate(Vec<Key>),
    /// It changes something that is closed to this person.
    #[error("it changes something that is closed to you: ask a person who can see it")]
    Closed,
    /// It cannot stand like this.
    #[error("{0}")]
    DoesNotFit(String),
}

fn no_place(key: &Key) -> HandedProblem {
    HandedProblem::DoesNotFit(format!("a hand-in cannot write at `{key}`"))
}

/// Where a part of a hand-in stands: the kind, and the file that it is in a folder.
struct Place {
    kind: Key,
    file: &'static str,
}

impl Place {
    fn of(key: &Key) -> Option<Self> {
        if view_name(key).is_some() {
            return Some(Self { kind: key.clone(), file: VIEW_TOML });
        }
        if Mandate::is_place(key) {
            return Some(Self { kind: key.clone(), file: MANDATE_TOML });
        }
        if is_type(key) {
            return Some(Self { kind: key.clone(), file: ABOUT });
        }
        if let Some(kind) = place_of_views(key).filter(is_type) {
            return Some(Self { kind, file: KindFiles::KIND });
        }
        kind_of_beginning(key).map(|kind| Self { kind, file: BEGINS })
    }
}

/// The kinds that a hand-in changes, as they are after it.
struct After {
    titles: BTreeMap<Key, String>,
    kinds: BTreeMap<Key, Collection>,
    /// Whether it changes something that is closed to whoever asks.
    changes_closed: bool,
}

/// What the files of some kinds say.
struct Asked {
    read: BTreeMap<Key, KindFiles>,
    titles: BTreeMap<Key, String>,
    /// As whoever wrote them sees them.
    seen: BTreeMap<Key, Collection>,
    /// With what is closed to them, and not asked yet.
    whole: BTreeMap<Key, Collection>,
    /// The changed views and mandates, as their files say.
    views: BTreeMap<Key, FolderFiles>,
    mandates: BTreeMap<Key, FolderFiles>,
}

/// What a changed folder of a view or a mandate says.
struct FolderFiles {
    title: String,
    files: BTreeMap<String, String>,
}

/// What says something else than the space.
#[derive(Default)]
struct Changed {
    kinds: BTreeSet<Key>,
    views: BTreeSet<Key>,
    mandates: BTreeSet<Key>,
}

/// What to say if something stands or stood at the address of a new kind, or beside it. It is the same for all of it.
#[must_use]
pub fn taken(key: &Key) -> SpaceProblem {
    if let Some(name) = view_name(key) {
        let why = "no new view can stand at this address: give the folder another name";
        return SpaceProblem::new(format!("views/{name}/{VIEW_TOML}"), None, why);
    }
    if Mandate::is_place(key) {
        let why = "no new mandate can stand at this address: give the folder another name";
        return SpaceProblem::new(format!("{key}/{}", Mandate::FILE), None, why);
    }
    let kind = Place::of(key).map_or_else(|| key.clone(), |place| place.kind);
    told(factkeep_core::FileProblem::taken(kind))
}

/// Splits a line that begins with `line 7: ` into its file and its line.
fn words_problem(file: &str, words: String) -> SpaceProblem {
    if let Some(rest) = words.strip_prefix("line ")
        && let Some((number, why)) = rest.split_once(": ")
        && let Ok(line) = number.parse::<usize>()
    {
        return SpaceProblem::new(file, Some(line), why);
    }
    SpaceProblem::new(file, None, words)
}

/// The name of something in words, when its file has no title: `small-orders` is "Small orders".
fn called_name(key: &Key) -> String {
    let words = key.as_str().rsplit('/').next().unwrap_or_default().replace('-', " ");
    let mut letters = words.trim().chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

fn told(problem: factkeep_core::FileProblem) -> SpaceProblem {
    SpaceProblem::new(path(&problem.key, problem.file), problem.line, problem.why)
}

fn text_page(title: &str, text: String) -> Artifact {
    Artifact {
        title: title.into(),
        body: Body::Markdown(text),
        cites: Vec::new(),
        from_file: None,
        trashed: false,
        asks: None,
    }
}

/// The page with this title and text. Whatever else it holds stays, and so does a body that is no text.
fn with_text(page: Option<&Artifact>, title: &str, text: Option<String>) -> Artifact {
    let mut page = page.cloned().unwrap_or_else(|| text_page(title, String::new()));
    title.clone_into(&mut page.title);
    if let Some(text) = text {
        page.body = Body::Markdown(text);
    }
    page
}

fn shown(all: &BTreeMap<Key, (String, Collection)>) -> BTreeMap<Key, NamedKind<'_>> {
    all.iter().map(|(key, (called, all))| (key.clone(), NamedKind { called, all })).collect()
}

fn path(kind: &Key, name: &str) -> String {
    format!("{TYPES}/{}/{name}", type_name(kind).unwrap_or_default())
}

/// What a file of the folder belongs to.
enum InFolder {
    Space,
    Kind(Key),
    View(Key),
    Mandate(Key),
}

/// The thing that a file belongs to.
fn kind_of_path(path: &str) -> Result<InFolder, String> {
    if path == SPACE {
        return Ok(InFolder::Space);
    }
    let names = [ABOUT, BEGINS, KindFiles::KIND, KindFiles::RULES];
    let parts: Vec<&str> = path.split('/').collect();
    match parts[..] {
        [TYPES, kind, file] if names.contains(&file) => type_at(kind).map(InFolder::Kind).ok_or_else(|| {
            "the name of this folder cannot be that of a kind: use small letters from a to z, digits and `-`".into()
        }),
        [TYPES, ..] => {
            Err(format!("nobody reads this file: a kind is a folder such as `types/order` with {}", names.join(", ")))
        }
        ["views", name, file] if [VIEW_TOML, "README.md"].contains(&file) => {
            let key = Key::parse(&format!("views/{name}")).ok().filter(|key| view_name(key).is_some());
            key.map(InFolder::View).ok_or_else(|| {
                "the name of this folder cannot be that of a view: use small letters from a to z, digits and `-`".into()
            })
        }
        ["views", ..] => Err(format!(
            "nobody reads this file: a view is a folder such as `views/what-to-order` with {VIEW_TOML}, README.md"
        )),
        [.., file]
            if [Mandate::FILE, Mandate::WORDS].contains(&file)
                && (path.starts_with("mandates/") || path.contains("/mandates/")) =>
        {
            let folder = path.rsplit_once('/').map(|(folder, _)| folder).unwrap_or_default();
            let key = Key::parse(folder).ok().filter(Mandate::is_place);
            key.map(InFolder::Mandate).ok_or_else(|| {
                "the name of this folder cannot be that of a mandate: use small letters from a to z, digits and `-`"
                    .into()
            })
        }
        ["mandates" | "logic" | "pages", ..] => {
            Err("this program cannot hand in this folder yet: take it out".into())
        }
        [..] if path.starts_with("mandates/") || path.contains("/mandates/") => Err(format!(
            "nobody reads this file: a mandate holds only {} and {}",
            Mandate::FILE,
            Mandate::WORDS
        )),
        _ => Err("nobody reads this file: take it out, or give it a name that begins with a dot".into()),
    }
}

fn space_problem(text: &str) -> Option<SpaceProblem> {
    let why = match from_toml::<SpaceFile>(text) {
        Ok(SpaceFile { form: FORM, .. }) => return None,
        Ok(SpaceFile { form, .. }) => {
            format!("it has the form {form}, and this program knows only {FORM}: update Factkeep")
        }
        Err(why) => why,
    };
    Some(SpaceProblem::new(SPACE, None, why))
}
