use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use factkeep_contract::{Artifact, Dependency, Key, Record, State};

use super::disk::{Disk, Watched};
use super::list::{Entry, Is, OnDisk};
use super::words::{
    Brought, GIVEN, INSTRUCTIONS, OUTSIDE, PAGES, QUESTION, all_pages, all_tips, in_words, outside_in_words,
    page_in_words, question_in_words,
};
use super::{Desk, From, LARGEST, List, Stopped, Workspace};
use crate::artifact::{Laid, Source, lay};
use crate::files::Hash;
use crate::names;
use crate::shapes::Claimed;
use crate::under::answer_in_words;

/// What a pull did.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Pulled {
    /// The files that came.
    pub brought: Vec<String>,
    /// Files and artifacts that the agent has changed. They were left as they are.
    pub left: Vec<String>,
}

/// Where the bytes of each file come from.
type Sources = BTreeMap<String, Source>;

impl Workspace {
    /// Brings a claimed task into a folder. In a folder that has the task already, it brings what is missing and
    /// what a new claim changed.
    pub fn pull(
        desk: &dyn Desk,
        root: &Path,
        claimed: &Claimed,
        from: &From,
    ) -> Result<(Self, Pulled), Stopped> {
        fs::create_dir_all(root).map_err(|error| {
            Stopped::Folder(format!("the folder `{}` cannot be made: {error}", root.display()))
        })?;
        let disk = Disk::open(root)?;
        let before = match disk.list()? {
            Some(list) if list.held.task != claimed.held.task => {
                let other = &list.held.task;
                return Err(Stopped::Folder(format!(
                    "this folder holds `{other}`: pull into another folder"
                )));
            }
            None if !disk.is_empty()? => {
                return Err(Stopped::Folder(format!(
                    "there is something else in `{}`: pull into a new folder",
                    root.display()
                )));
            }
            before => before,
        };
        let mut left = BTreeSet::new();
        let (list, sources) = match before {
            Some(list) => {
                let mut workspace = Self { disk, list, words: None, order: None };
                workspace.recover(desk)?;
                let Self { disk, list: before, .. } = workspace;
                let (list, sources) = plan(desk, claimed, from)?;
                let list = join(&disk, before, list, &mut left)?;
                return bring(desk, disk, list, sources, left);
            }
            None => plan(desk, claimed, from)?,
        };
        bring(desk, disk, list, sources, left)
    }
}

/// The list of a new folder, without touching the disk.
fn plan(desk: &dyn Desk, claimed: &Claimed, from: &From) -> Result<(List, Sources), Stopped> {
    let task = &claimed.task;
    let agent = if let State::Claimed(claim) = &task.state { claim.agent.as_ref() } else { None };
    let mut wanted: Vec<_> = task.inputs.iter().map(|input| (input.key.clone(), input.version)).collect();
    wanted.extend(agent.map(|Dependency { key, version, .. }| (key.clone(), Some(*version))));
    // Last, so that they can be taken off again.
    let pages = wanted.len();
    wanted.extend(task.applies.iter().map(|page| (page.key.clone(), Some(page.version))));
    let mut records = desk.records(&wanted)?;
    if let Some(index) = records.iter().position(Option::is_none) {
        let (key, version) = &wanted[index];
        let version = version.map(|version| format!("version {} of ", version.0)).unwrap_or_default();
        return Err(Stopped::Folder(format!(
            "there is no {version}`{key}`, which the task names: give the task up and say so"
        )));
    }
    let pages: Vec<Record> = records.split_off(pages).into_iter().flatten().collect();
    let agent = if agent.is_some() { records.pop().flatten() } else { None };
    let mut sources = Sources::new();
    let mut taken = Taken::default();
    let mut inputs = Vec::new();
    let mut too_large = Vec::new();
    for record in records.into_iter().flatten() {
        let (is, entry) = lay_all(record)?;
        if let Some((path, size)) = is.too_large() {
            // Half of a folder would look like a whole one, so all of it stays away.
            too_large.push(TooLarge { key: entry.key, title: entry.title, path: path.to_owned(), size });
            continue;
        }
        let draft = task.drafts.iter().find(|draft| draft.key == entry.key);
        let name = draft.map_or(&entry.key, |draft| &draft.place);
        let path = taken.place("inputs", &names::path_of(name), &is.ending);
        inputs.push(is.settle(entry, path, &mut sources));
    }
    let agent = match agent {
        None => None,
        Some(record) => {
            let (is, entry) = lay_out(record)?;
            let name = names::path_of(&entry.key);
            let name = name.rsplit('/').next().unwrap_or_default();
            let path =
                if entry.kind == Is::Folder { "agent".into() } else { format!("agent/{name}{}", is.ending) };
            Some(is.settle(entry, path, &mut sources))
        }
    };
    let mut file = |path: &str, text: String| {
        let text = text.into_bytes();
        let file = OnDisk { path: path.into(), sha256: Hash::of(&text), size: text.len() as u64, was: None };
        sources.insert(file.path.clone(), Source::Here(text));
        file
    };
    let text = in_words(task, claimed, &Brought { inputs: &inputs, too_large: &too_large }, agent.is_some());
    let pages = pages.into_iter().zip(&task.applies).map(|(record, page)| page_in_words(record, page));
    let pages = pages.collect::<Result<Vec<_>, _>>()?;
    let pages = (!pages.is_empty()).then(|| file(PAGES, all_pages(&pages)));
    let more = task.tips.more;
    let tips = (!claimed.tips.is_empty()).then(|| file(GIVEN, all_tips(&claimed.tips, more)));
    let instructions = claimed.instructions.as_ref().map(|text| file(INSTRUCTIONS, text.clone()));
    let event = task.question.as_ref().and_then(|question| question.event.as_ref());
    let question = instructions.is_some().then(|| file(QUESTION, question_in_words(&task.goal, event)));
    let from_outside = claimed.from_outside.as_ref().map(|text| file(OUTSIDE, outside_in_words(text)));
    let file = file("TASK.md", text);
    let mut list = List {
        held: claimed.held.clone(),
        from: from.clone(),
        whole: false,
        finished: false,
        task: file,
        pages,
        tips,
        instructions,
        question,
        from_outside,
        inputs,
        agent,
        outputs: Vec::new(),
        going: Vec::new(),
        asides: Vec::new(),
        looked_at: BTreeMap::new(),
        drafts: BTreeMap::new(),
        told: BTreeSet::new(),
        sending: None,
    };
    list.know(&task.drafts);
    Ok((list, sources))
}

/// The files of a record, before they have a place.
pub(super) struct Loose {
    pub ending: String,
    files: Vec<(String, Source)>,
}

/// Something that stayed away because one of its files is too large.
pub(super) struct TooLarge {
    pub key: Key,
    pub title: String,
    /// Which file of a folder, or nothing.
    pub path: String,
    pub size: u64,
}

/// Turns a record into files, if all of them can be brought.
pub(super) fn lay_out(record: Record) -> Result<(Loose, Entry), Stopped> {
    let (loose, entry) = lay_all(record)?;
    if let Some((path, size)) = loose.too_large() {
        let of = if path.is_empty() { String::new() } else { format!("`{path}` in ") };
        return Err(Stopped::Folder(format!(
            "{of}version {} of `{}` has {size} bytes, and more than {LARGEST} are not brought",
            entry.version.0, entry.key
        )));
    }
    Ok((loose, entry))
}

/// Turns a record into files. The names of others are checked here, before anything is written.
fn lay_all(record: Record) -> Result<(Loose, Entry), Stopped> {
    let Record { key, version, .. } = &record;
    let bad = |problem: String| {
        Stopped::Folder(format!("version {} of `{key}` cannot be put into a folder: {problem}", version.0))
    };
    let mut entry = Entry {
        key: key.clone(),
        version: *version,
        path: String::new(),
        kind: Is::Fact,
        title: String::new(),
        cites: Vec::new(),
        files: Vec::new(),
    };
    if let Some(text) = answer_in_words(&record.fact) {
        "A question and its answer".clone_into(&mut entry.title);
        let files = vec![(String::new(), Source::Here(text.into_bytes()))];
        return Ok((Loose { ending: ".md".into(), files }, entry));
    }
    let Some(artifact) = Artifact::read(&record.fact) else {
        let mut text = serde_json::to_vec_pretty(&record).map_err(|error| bad(error.to_string()))?;
        text.push(b'\n');
        let files = vec![(String::new(), Source::Here(text))];
        return Ok((Loose { ending: ".fact.json".into(), files }, entry));
    };
    let artifact = artifact.map_err(|error| bad(error.to_string()))?;
    entry.title.clone_from(&artifact.title);
    entry.cites.clone_from(&artifact.cites);
    let loose = match lay(artifact.body).map_err(bad)? {
        Laid::One(ending, source) => {
            entry.kind = Is::File;
            Loose { ending, files: vec![(String::new(), source)] }
        }
        Laid::Folder(files) => {
            entry.kind = Is::Folder;
            Loose { ending: names::FOLDER.into(), files }
        }
    };
    Ok((loose, entry))
}

impl Loose {
    /// The first file that is too large to be brought, with its size.
    fn too_large(&self) -> Option<(&str, u64)> {
        self.files.iter().find_map(|(path, source)| match source {
            Source::Outside(_, size) if *size > LARGEST => Some((path.as_str(), *size)),
            _ => None,
        })
    }

    /// The text, if it is one file with a text.
    pub fn text(self) -> Option<String> {
        let [(_, Source::Here(bytes))] = <[_; 1]>::try_from(self.files).ok()? else { return None };
        String::from_utf8(bytes).ok()
    }

    /// Gives the files their place.
    pub fn settle(self, mut entry: Entry, path: String, sources: &mut Sources) -> Entry {
        for (inner, source) in self.files {
            let path = if entry.kind == Is::Folder { format!("{path}/{inner}") } else { path.clone() };
            let (sha256, size) = match &source {
                Source::Here(bytes) => (Hash::of(bytes), bytes.len() as u64),
                Source::Outside(sha256, size) => (*sha256, *size),
            };
            entry.files.push(OnDisk { path: path.clone(), sha256, size, was: None });
            sources.insert(path, source);
        }
        entry.path = path;
        entry
    }
}

/// The places that are given away, without regard to case.
#[derive(Default)]
struct Taken {
    files: BTreeSet<String>,
    folders: BTreeSet<String>,
}

impl Taken {
    /// A place that nothing else has. Where two would meet, the later one gets a `_`.
    fn place(&mut self, base: &str, path: &str, ending: &str) -> String {
        let mut place = base.to_owned();
        let parts: Vec<_> = path.split('/').collect();
        for (index, part) in parts.iter().enumerate() {
            let last = index + 1 == parts.len();
            let mut name = (*part).to_owned();
            let whole = |name: &str| format!("{place}/{name}{}", if last { ending } else { "" });
            while self.files.contains(&whole(&name).to_lowercase())
                || last && self.folders.contains(&whole(&name).to_lowercase())
            {
                name.push('_');
            }
            place = whole(&name);
            if last { &mut self.files } else { &mut self.folders }.insert(place.to_lowercase());
        }
        place
    }
}

/// Puts a new claim over what is there. What the agent changed stays, with the version that it came from.
fn join(disk: &Disk, before: List, mut now: List, left: &mut BTreeSet<String>) -> Result<List, Stopped> {
    let mut going = before.going;
    let mut old: Vec<Entry> = before.inputs;
    let mut inputs = Vec::new();
    for mut entry in now.inputs {
        if let Some(index) = old.iter().position(|old| old.key == entry.key) {
            entry = replace(disk, old.remove(index), entry, before.whole, &mut going, left)?;
        }
        inputs.push(entry);
    }
    // An input that the task no longer has stays where it is.
    inputs.extend(old);
    now.inputs = inputs;
    now.agent = match (before.agent, now.agent) {
        (Some(old), Some(new)) => Some(replace(disk, old, new, before.whole, &mut going, left)?),
        (old, new) => new.or(old),
    };
    let kept = |old: &OnDisk| -> Result<Option<Hash>, Stopped> {
        let there = disk.hash(&old.path, LARGEST)?.map(|kept| kept.sha256);
        Ok(there.filter(|there| *there == old.sha256 || Some(*there) == old.was))
    };
    now.task.was = kept(&before.task)?;
    for both in [
        (before.pages, &mut now.pages),
        (before.tips, &mut now.tips),
        (before.instructions, &mut now.instructions),
        (before.question, &mut now.question),
        (before.from_outside, &mut now.from_outside),
    ] {
        match both {
            (Some(old), Some(new)) => new.was = kept(&old)?,
            (Some(old), None) => going.push(old),
            (None, _) => {}
        }
    }
    let needed: BTreeSet<_> = files(&now).map(|file| file.path.clone()).collect();
    going.retain(|file| !needed.contains(&file.path));
    now.going = going;
    Ok(List {
        outputs: before.outputs,
        asides: before.asides,
        looked_at: before.looked_at,
        told: before.told,
        finished: before.finished,
        ..now
    })
}

fn replace(
    disk: &Disk,
    old: Entry,
    mut new: Entry,
    was_whole: bool,
    going: &mut Vec<OnDisk>,
    left: &mut BTreeSet<String>,
) -> Result<Entry, Stopped> {
    let mut there = Vec::new();
    for file in &old.files {
        there.push(disk.hash(&file.path, LARGEST)?.map(|kept| kept.sha256));
    }
    let ours = |(file, there): (&OnDisk, &Option<Hash>)| *there == Some(file.sha256) || *there == file.was;
    let mut changed = old.files.iter().zip(&there).any(|both| both.1.is_some() && !ours(both));
    if was_whole && old.kind == Is::Folder && there.iter().any(Option::is_some) {
        // In a folder, a file that went or came is a change too.
        let count = if old.path == "agent" { old.files.len() } else { disk.files(&old.path)?.len() };
        changed |= there.iter().any(Option::is_none) || count != old.files.len();
    }
    if changed && (was_whole || old.version != new.version) {
        left.insert(old.path.clone());
        return Ok(old);
    }
    for (file, there) in old.files.iter().zip(there) {
        match new.files.iter_mut().find(|new| new.path == file.path) {
            Some(new) => new.was = there.filter(|there| *there == file.sha256 || Some(*there) == file.was),
            None => going.push(file.clone()),
        }
    }
    Ok(new)
}

fn files(list: &List) -> impl Iterator<Item = &OnDisk> {
    let entries = list.inputs.iter().chain(&list.agent);
    std::iter::once(&list.task).chain(list.beside()).chain(entries.flat_map(|entry| &entry.files))
}

fn bring(
    desk: &dyn Desk,
    disk: Disk,
    mut list: List,
    sources: Sources,
    left: BTreeSet<String>,
) -> Result<(Workspace, Pulled), Stopped> {
    disk.tidy();
    disk.save(&list)?;
    let mut pulled = Pulled { brought: Vec::new(), left: Vec::new() };
    for file in files(&list) {
        if left.iter().any(|path| is_in(&file.path, path)) {
            continue;
        }
        let there = disk.hash(&file.path, LARGEST)?.map(|kept| kept.sha256);
        if there == Some(file.sha256) {
            continue;
        }
        if there.is_some() && there != file.was {
            pulled.left.push(file.path.clone());
            continue;
        }
        if let Some(source) = sources.get(&file.path) {
            fetch(desk, &disk, &file.path, source, there.is_some())?;
            pulled.brought.push(file.path.clone());
        }
    }
    for file in &list.going {
        let there = disk.hash(&file.path, LARGEST)?.map(|kept| kept.sha256);
        if there.is_some() && (there == Some(file.sha256) || there == file.was) {
            disk.remove(&file.path)?;
        }
    }
    for entry in list.inputs.iter().chain(&list.agent).filter(|entry| entry.kind == Is::Folder) {
        let there = disk.files(&entry.path)?;
        let is_there = |file: &OnDisk| there.iter().any(|name| file.path[entry.path.len() + 1..] == *name);
        let gone = entry.files.iter().find(|file| !is_there(file));
        if let Some(file) = gone.filter(|_| !left.contains(&entry.path)) {
            return Err(Stopped::Folder(format!(
                "`{}` and another file beside it have one name on this computer, so `{}` cannot be worked on here: \
                 use another computer, or ask for other names",
                file.path, entry.key
            )));
        }
    }
    disk.folder("outputs")?;
    list.going.clear();
    list.task.was = None;
    let beside =
        [&mut list.pages, &mut list.tips, &mut list.instructions, &mut list.question, &mut list.from_outside];
    beside.into_iter().flatten().for_each(|file| file.was = None);
    for entry in list.inputs.iter_mut().chain(&mut list.agent) {
        entry.files.iter_mut().for_each(|file| file.was = None);
    }
    list.whole = true;
    disk.save(&list)?;
    disk.tidy();
    pulled.left.extend(left);
    pulled.left.sort();
    Ok((Workspace { disk, list, words: None, order: None }, pulled))
}

pub(super) fn is_in(path: &str, folder: &str) -> bool {
    path.strip_prefix(folder).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// Writes one file from here or from the desk. Wrong and missing bytes get no name.
pub(super) fn fetch(
    desk: &dyn Desk,
    disk: &Disk,
    path: &str,
    source: &Source,
    over: bool,
) -> Result<(), Stopped> {
    disk.write(path, over, &mut |into| {
        let (sha256, size) = match source {
            Source::Here(bytes) => return into.write_all(bytes).map_err(super::disk::trouble(path)),
            Source::Outside(sha256, size) => (sha256, *size),
        };
        let mut hashing = crate::files::Hashing::new(into);
        let mut watched = Watched { into: &mut hashing, room: size, failed: None };
        let answer = desk.fetch(sha256, &mut watched);
        if let Some(error) = watched.failed {
            return Err(super::disk::trouble(path)(error));
        }
        answer?;
        let got = hashing.finish();
        if got != *sha256 {
            return Err(Stopped::Folder(format!(
                "`{path}` came with the SHA-256 {got}, not {sha256}: pull again, and if it stays so, tell who \
                 runs the server"
            )));
        }
        Ok(())
    })
}
