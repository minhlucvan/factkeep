//! One round: look at both sides, then send what changed in the folder and write what counts in the space.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use factkeep_contract::{
    Artifact, At, Author, CommitId, Folder, Key, Part, Record, Store, StoreError, Timestamp, Version,
    is_views,
};
use factkeep_core::{
    Held, Step, folder_problem, gives_orders, goes_back, held_content, held_name, imports, is_page_of,
    joined_lines, looks_like_a_key, loose, page_key, page_path, part_of, step, too_many, too_many_gone,
    twins,
};

use crate::Error;
use crate::disk::{Disk, Walk, Wrote, hash};
use crate::error::failed;
use crate::ignored::Ignored;
use crate::index::{Follows, Joining, Kept, Known, Last, Recent, Seen, Stood, What};
use crate::judging::is_about;
use crate::looked::Looked;
use crate::moving::There;
use crate::page::{Content, Files, is_a_text, is_gone, path_of};
use crate::rule::{Approved, approved, rule_key};
use crate::send::{Coming, Goes, PAGES};

const MOST: u64 = 20 * 1024 * 1024;
/// How many files with orders take in one another, one after the other.
const HOPS: usize = 5;
/// How long something counts as one with what comes after it, in milliseconds.
const DAY: i64 = 24 * 3_600_000;

/// Which folder is kept in step with which space.
#[derive(Clone, Copy, Debug)]
pub struct Place<'a> {
    /// The name of the folder in the space. Its rule is at `sys/folders/NAME`.
    pub name: &'a str,
    /// The folder of the person.
    pub root: &'a Path,
    /// A folder of ours beside the settings of the person, for this folder alone.
    pub state: &'a Path,
    /// The space, as a text that no other space has, such as its address.
    pub space: &'a str,
}

/// How to do a round.
#[derive(Clone, Copy, Debug)]
pub struct How {
    /// The time now.
    pub now: Timestamp,
    /// Only say what would happen. Nothing changes on either side.
    pub dry: bool,
    /// So many files or pages are gone at once, and a person said that this is right.
    pub gone: Option<usize>,
    /// So many files get another text from the space, and a person said that this is right.
    pub changed: Option<usize>,
    /// If the space went back to an earlier state, begin as on the first day. Else it does nothing.
    pub anew: bool,
}

/// What a round did, or would do, and what it left alone. Every path is that of a file in the folder.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Round {
    /// The version of the rule that counted.
    pub rule: Option<Version>,
    /// A newer version of the rule, which nobody approved yet.
    pub rule_waiting: Option<Version>,
    /// Files that are a new version of their page now.
    pub sent: Vec<String>,
    /// Files that have the text of their page now.
    pub written: Vec<String>,
    /// Files whose changes were joined with those of their page.
    pub joined: Vec<String>,
    /// Files that are gone, so that their pages are in the trash now.
    pub pages_away: Vec<String>,
    /// Files that went to the trash of this computer, because their pages are in the trash.
    pub files_away: Vec<String>,
    /// Files that have another path now, because their pages moved: the old path and the new one.
    pub files_moved: Vec<(String, String)>,
    /// Texts that a stopped round had left beside a file. They are in the trash of this computer now, because one could
    /// be the last thing that a person typed.
    pub saved: Vec<String>,
    /// Files and folders that stay where they are, and why. The reason never repeats what stands in them.
    pub held: BTreeMap<String, String>,
    /// Pages that changed, and whose file is never written. A person can copy the text.
    pub suggested: Vec<(String, Key)>,
    /// What a person must look at.
    pub waits: Vec<Waits>,
    /// How many files or pages are gone at once, if a person must say whether that is right.
    pub many_gone: Option<usize>,
    /// How many files would get another text from the space, if a person must say whether that is right.
    pub many_changed: Option<usize>,
    /// Files that moved while the round ran. The next one looks again.
    pub again: Vec<String>,
    /// How many files are the same as their page.
    pub in_step: usize,
    /// Files that keep the approved text while a change of their page waits for a yes, each with its page.
    pub kept_back: BTreeMap<String, Key>,
    /// Files with a text that nobody approved, though their page has or had a yes. A person typed it, or nobody knows who
    /// did, so it stays. Each has its page.
    pub not_approved: BTreeMap<String, Key>,
    /// The commit up to which the space was read.
    pub upto: CommitId,
    /// Where the pages stand that are not the same as their file now, or of which that is not known, without those in
    /// `kept_back` and `not_approved`. It is more than what these and `in_step` leave out, because that one has files that
    /// are held back and were the same before.
    pub apart: BTreeSet<Key>,
    /// The space is no longer what this folder was in step with, as after a backup was brought back. Nothing changed on
    /// either side, and the rest says what a first round would do.
    pub went_back: bool,
}

impl Round {
    /// Whether anything changed on one of the sides.
    pub fn is_news(&self) -> bool {
        let is_any = [&self.sent, &self.written, &self.joined, &self.pages_away, &self.files_away]
            .iter()
            .any(|paths| !paths.is_empty())
            || !self.files_moved.is_empty();
        is_any && !self.went_back
    }
}

/// A file and a page that a round left as they are.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waits {
    /// The file.
    pub path: String,
    /// Its page.
    pub key: Option<Key>,
    /// Why, and what to do.
    pub why: String,
}

pub(crate) struct Side<'a, S, F> {
    pub store: &'a S,
    pub files: &'a F,
    pub rule: Folder,
    pub rule_key: Key,
    pub by: Author,
    pub how: How,
    pub disk: Disk,
    pub kept: Kept,
    pub round: Round,
}

/// Does one round, by the newest version of the rule that a person approved.
///
/// It can stop at any moment. What it did until then is whole, and the next round goes on.
pub async fn round<S: Store, F: Files>(
    store: &S,
    files: &F,
    place: &Place<'_>,
    by: &Author,
    how: How,
) -> Result<Round, Error> {
    let Approved { rule, version, waiting } = approved(store, place.name).await?;
    if let Some(problem) = folder_problem(&rule) {
        return Err(Error::Wrong(problem));
    }
    if by.agent.as_deref() != Some(rule.kept_by.as_str()) {
        return Err(Error::NotKeeper(format!(
            "`{0}` keeps this folder in step, and nobody else may, so nothing was done: run `factkeep login --as {0}`, \
             and then this again with FACTKEEP_AGENT={0}. For another login, hand in the rule again under its name",
            rule.kept_by
        )));
    }
    let trash = place.state.join("trash").join(how.now.as_millis().to_string());
    let disk = Disk::open(place.root, trash)?;
    let mut kept = Kept::open(place.state, &disk, place.space)?;
    let state = place.state.canonicalize().map_err(failed(place.state.display().to_string()))?;
    if kept.index.rule != Some(version) {
        // A page of a new part can be older than the last look.
        kept.index.rule = Some(version);
        kept.index.upto = CommitId(0);
        kept.index.refused.clear();
    }
    // Nobody knows who typed in the folder, so no version says that it was a person.
    let by = Author { person: None, ..by.clone() };
    let round = Round { rule: Some(version), rule_waiting: waiting, ..Round::default() };
    let rule_key = rule_key(place.name)?;
    let ignored = Ignored::new(disk.root(), &state);
    let disk = disk.marked(&kept.index.mark);
    let mut side = Side { store, files, rule, rule_key, by, how, disk, kept, round: round.clone() };
    if !side.go(&ignored).await? {
        // What the index says is about another history. Without it, whatever differs is left as it is and named.
        side.kept.begin_anew();
        if how.anew && !how.dry {
            // A round that is stopped from here on goes on like this too.
            side.kept.save()?;
            side.round = round;
        } else {
            side.how.dry = true;
            side.round = Round { went_back: true, ..round };
        }
        if !side.go(&ignored).await? {
            return Err(Error::Wrong("the space changed its history just now: try again".into()));
        }
    }
    Ok(side.round)
}

/// The newest thing that happened to one of these facts, or what is newer.
fn newest_of(newest: Option<Stood>, records: &[Record]) -> Option<Stood> {
    records.iter().filter_map(Stood::of).chain(newest).max_by_key(|stood| stood.commit)
}

/// The hash of each file that can be a page. The others are held back.
pub(crate) fn read_all(
    disk: &Disk,
    walk: &Walk,
    office: bool,
    looked: &mut Looked,
    held: &mut BTreeMap<String, String>,
) -> BTreeMap<String, String> {
    let mut there = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for path in &walk.files {
        let why = match disk.read(path) {
            // The rules can get stricter with a newer program, so this looks at old files too.
            Ok(Some(bytes)) => {
                let sha256 = hash(&bytes);
                seen.insert(sha256.clone());
                match looked.held(office, path, &bytes) {
                    Some(why) => why,
                    None => {
                        there.insert(path.clone(), sha256);
                        continue;
                    }
                }
            }
            // It went away or was changed at this moment.
            Ok(None) => "it changed at this moment".into(),
            Err(error) => format!("it cannot be read: {error}"),
        };
        held.insert(path.clone(), why);
    }
    looked.keep_only(|sha256| seen.contains(sha256));
    there
}

pub(crate) fn held_twins<'a>(
    paths: impl IntoIterator<Item = &'a str>,
) -> impl Iterator<Item = (String, String)> {
    twins(paths).into_iter().map(|(path, first)| (path, Held::Twin(first).to_string()))
}

const BOTH: &str =
    "the file and its page both changed in the same place. Neither was touched: make them the same";
const NEITHER: &str = "the file and a page with its name differ, and neither was touched: make them the same";

/// What is about to happen to the files or pages of one part.
struct Many {
    what: What,
    part: Part,
    now: BTreeSet<String>,
    /// How many others had the same within a day.
    before: usize,
    all: usize,
}

impl Many {
    fn is_over(&self) -> bool {
        let count = self.now.len() + self.before;
        !self.now.is_empty()
            && match self.what {
                What::Text => too_many(self.all, count),
                What::PageAway | What::FileAway => too_many_gone(self.all, count),
            }
    }

    fn why(&self, option: &str, many: usize) -> String {
        let Self { now, before, all, .. } = self;
        let now = now.len();
        let more = if *before == 0 { String::new() } else { format!(", after {before} more within a day") };
        let what = match self.what {
            What::PageAway => format!(
                "{now} of {all} files are gone here{more}, and nothing moved to the trash. If a disk is missing, bring \
                 it back"
            ),
            What::FileAway => format!(
                "{now} of {all} pages are gone in the space{more}, and nothing moved to the trash. If someone did harm \
                 there, bring the pages back"
            ),
            What::Text => format!(
                "{now} of {all} files would get another text from the space{more}, and nothing was written. If someone \
                 did harm there, bring back the older versions"
            ),
        };
        format!("{what}. If a person says that it is right: `factkeep folder sync NAME {option} {many}`")
    }
}

/// How a file stands to its page.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stands {
    /// It is the newest version, and that counts. Or both are gone.
    Same,
    /// It has the approved text, and a change of its page waits.
    KeptBack,
    /// It has a text that nobody approved, and the page has or had a yes.
    NotApproved,
    /// It should have another text.
    Apart,
}

impl Stands {
    fn of(known: &Known) -> Self {
        let (file, page, counts) = (known.last(), known.newest(), known.counts());
        let Some(follows) = known.follows.as_ref().filter(|_| known.both.is_some()) else {
            return Self::Apart;
        };
        // A round that wrote nothing, because a person must agree first, leaves files that should have another text.
        let is_done = step(file, page, known.left(), counts) == Step::Nothing;
        match counts {
            _ if !is_done => Self::Apart,
            _ if file.is_none() || *follows == Follows::Newest => {
                if file == page {
                    Self::Same
                } else {
                    Self::Apart
                }
            }
            Some(counts) if counts.text == file => {
                if file == page {
                    Self::Same
                } else {
                    Self::KeptBack
                }
            }
            _ => Self::NotApproved,
        }
    }
}

impl<S: Store, F: Files> Side<'_, S, F> {
    /// Gives `false` if the space has another history than the index. Then nothing was touched.
    async fn go(&mut self, ignored: &Ignored) -> Result<bool, Error> {
        let walk = self.disk.walk(&self.rule, ignored)?;
        let there =
            read_all(&self.disk, &walk, self.rule.office, &mut self.kept.index.looked, &mut self.round.held);
        self.written_before(&walk, &there);
        let Some(mut unreadable) = self.news(&there).await? else { return Ok(false) };
        if !self.how.dry {
            for left in &walk.left {
                self.disk.rescue_left(left)?;
                self.round.saved.push(left.clone());
            }
        }
        self.moved_before(&walk, &there);
        self.joined_before();
        unreadable.extend(self.judge(&unreadable).await?);
        self.round.held.extend(walk.held.clone());
        self.same_names(&walk);

        let known = self.kept.index.files.keys().cloned();
        let paths: BTreeSet<String> = known.chain(there.keys().cloned()).collect();
        let (mut send, mut write, mut join) = (Vec::new(), Vec::new(), Vec::new());
        let (mut pages_away, mut files_away) = (Vec::new(), Vec::new());
        for path in paths {
            // What is held back is not gone, and what is in it stays as it is.
            if walk.holds(&path) || self.round.held.contains_key(&path) || unreadable.contains(&path) {
                continue;
            }
            let known = self.kept.index.files.get(&path);
            if let Some(out) = known.and_then(|known| known.out.as_ref()) {
                let part = part_of(&self.rule, &path).map(|part| format!(" at or below `{}`", part.to));
                let why = format!(
                    "its page stands at `{out}` now, where this part of the folder has no page. Neither was touched: move \
                     the page back to a place{}",
                    part.unwrap_or_default()
                );
                self.wait(&path, &why);
                continue;
            }
            let file = there.get(&path);
            let page = known.and_then(Known::newest);
            let left = known.and_then(Known::left);
            let step = step(file, page, left, known.and_then(Known::counts));
            if let Some(trouble) = known.and_then(|known| known.trouble.clone())
                // A new version from the file sets this right.
                && !(step == Step::Send && page.is_some())
            {
                self.wait(&path, &trouble);
                continue;
            }
            match step {
                Step::Nothing => self.agree(&path, file),
                Step::Send => send.push(path),
                Step::Write => write.push(path),
                Step::Join => join.push(path),
                Step::TrashPage => pages_away.push(path),
                Step::TrashFile => files_away.push(path),
                Step::Ask if left.is_none_or(|left| left.text.is_none()) => self.wait(&path, NEITHER),
                Step::Ask => self.wait(
                    &path,
                    "one side is gone and the other changed. Neither was touched: bring one back, or take the other \
                     away",
                ),
            }
        }
        let orders = orders(&self.disk, &self.rule, &walk);
        // Only the file of a page that nobody ever approved gets the joined text at once.
        let gets_it = |path: &String| {
            let known = self.kept.index.files.get(path);
            known.is_some_and(|known| known.follows == Some(Follows::Newest))
        };
        let (mut join, only_sent): (Vec<_>, Vec<_>) = join.into_iter().partition(gets_it);
        let mut moving = self.moving(&walk, &there, &orders);
        let mut leaving: Vec<String> = moving.keys().cloned().collect();
        let lists = [
            (What::PageAway, &mut pages_away),
            (What::FileAway, &mut files_away),
            (What::FileAway, &mut leaving),
            (What::Text, &mut write),
            (What::Text, &mut join),
        ];
        self.stop_if_many(lists, &orders)?;
        let moving =
            leaving.into_iter().filter_map(|path| moving.remove(&path).map(|to| (path, to))).collect();
        if self.how.dry {
            let (back, not) = write.into_iter().partition(|path| may_write(path, &orders));
            self.round.written = back;
            self.suggest(not);
            self.join([join, only_sent].concat(), &orders).await?;
            self.round.sent = send;
            (self.round.pages_away, self.round.files_away) = (pages_away, files_away);
            self.round.files_moved = moving;
        } else {
            self.send(send, Goes::New).await?;
            self.send(pages_away, Goes::Away).await?;
            self.kept.save()?;
            let joined = self.join([join, only_sent].concat(), &orders).await?;
            self.kept.save()?;
            // A mandate can have accepted what was just sent.
            self.judge(&unreadable).await?;
            write.extend(joined.into_iter().filter(|path| self.gets_another(path)));
            self.kept.save()?;
            self.take_away(files_away, &orders)?;
            self.write(write, &orders).await?;
            // What is in them is right by now, and written down.
            self.move_files(moving)?;
        }
        self.round.upto = self.kept.index.upto;
        self.sort(&walk, &there);
        if !self.how.dry {
            self.kept.save()?;
        }
        Ok(true)
    }

    /// Sorts the pages by whether their files are the same. Whoever is told of it takes every other page for the same, so
    /// whatever is not known is apart.
    fn sort(&mut self, walk: &Walk, there: &There) {
        let (index, round) = (&self.kept.index, &self.round);
        // Two pages can say that they are one file, and only one of them waits. So the page counts here, and not the path.
        let waits: BTreeSet<&Key> = round.waits.iter().filter_map(|one| one.key.as_ref()).collect();
        let suggested = round.suggested.iter().map(|(path, _)| path);
        let named: BTreeSet<&String> = suggested.chain(&round.again).chain(round.held.keys()).collect();
        // The round had these in its hands for longer than a moment, and someone can type meanwhile.
        let touched: BTreeSet<&String> =
            [&round.sent, &round.written, &round.joined].into_iter().flatten().collect();
        let has_changed = |path: &String, known: &Known| {
            touched.contains(path) && {
                let there = self.disk.read(path).ok().flatten().map(|bytes| hash(&bytes));
                there.as_ref() != known.last()
            }
        };
        // Until a person agrees that many files are gone, the record still has the text of each.
        let moved: BTreeSet<&String> = round.files_moved.iter().map(|(_, to)| to).collect();
        let is_gone = |path: &String, known: &Known| {
            known.has_file() && !there.contains_key(path) && !touched.contains(path) && !moved.contains(path)
        };
        let (mut in_step, mut apart) = (0, BTreeSet::new());
        let (mut kept_back, mut not_approved) = (BTreeMap::new(), BTreeMap::new());
        for (path, known) in &index.files {
            let stands = Stands::of(known);
            let is_gone = is_gone(path, known) && !walk.holds(path) && !named.contains(path);
            in_step += usize::from(stands == Stands::Same && known.has_file() && !is_gone);
            let is_open = is_gone
                || known.out.is_some()
                || waits.contains(&known.key)
                || named.contains(path)
                || walk.holds(path)
                || has_changed(path, known);
            match stands {
                Stands::Same if !is_open => {}
                Stands::KeptBack if !is_open => _ = kept_back.insert(path.clone(), known.key.clone()),
                Stands::NotApproved if !is_open => _ = not_approved.insert(path.clone(), known.key.clone()),
                _ => _ = apart.insert(known.out.as_ref().unwrap_or(&known.key).clone()),
            }
        }
        apart.extend(index.refused.keys().cloned());
        let round = &mut self.round;
        (round.in_step, round.apart) = (in_step, apart);
        (round.kept_back, round.not_approved) = (kept_back, not_approved);
    }

    /// Whether this file gets another text now, or goes, if it still has what this round left in it.
    fn gets_another(&self, path: &str) -> bool {
        self.kept.index.files.get(path).is_some_and(|known| {
            let step = step(known.last(), known.newest(), known.left(), known.counts());
            step == Step::Write
        })
    }

    /// Reads what changed in the space since the last round. Gives the paths of pages that nobody can read, or `None` if
    /// the space has another history than the index.
    async fn news(&mut self, there: &There) -> Result<Option<BTreeSet<String>>, Error> {
        let (index, rule) = (&mut self.kept.index, &self.rule);
        index
            .files
            .retain(|path, known| part_of(rule, path).is_some_and(|part| known.key.is_within(&part.to)));
        let mut by_key: BTreeMap<Key, String> =
            index.files.iter().map(|(path, known)| (known.key.clone(), path.clone())).collect();
        let mut upto = index.upto;
        let mut unreadable = BTreeSet::new();
        // New pages where the page of a file stood that is still there.
        let mut early: Vec<(Record, Option<Last>)> = Vec::new();
        // The pages about which someone decided.
        let mut decided: BTreeSet<Key> = BTreeSet::new();
        let mut newest: Option<Stood> = None;
        loop {
            let part = match self.store.changed(upto, PAGES).await {
                Err(StoreError::UnknownCommit(_)) => return Ok(None),
                part => part?,
            };
            newest = newest_of(newest, &part.records);
            for bad in part.unreadable {
                if let Some(path) = by_key.get(&bad.key).filter(|path| unreadable.insert((*path).clone())) {
                    let why = format!("its page cannot be read: {}", bad.problem);
                    self.kept.index.refused.insert(bad.key.clone(), (path.clone(), why));
                }
            }
            for record in part.records {
                decided.extend(is_about(&record.key));
                let was = self.went(&record, &mut by_key, there);
                let is_inside = self.rule.parts.iter().any(|part| record.key.is_within(&part.to));
                // How people look at a collection is no page, so nobody hears about it either.
                if is_inside && !is_views(&record.key) && !self.hear(&record, &was, &mut by_key, there) {
                    early.push((record, was));
                }
            }
            upto = part.upto;
            if part.upto >= part.last {
                break;
            }
        }
        // Only now, so that a space that went back while it was read is noticed too.
        if !self.is_the_same_history().await? {
            return Ok(None);
        }
        if newest.is_none() && self.kept.index.stood.is_none() && upto > CommitId(0) {
            // The index is from before it said this.
            let last = self.store.changed(CommitId(upto.0 - 1), 1).await?;
            newest = newest_of(newest, &last.records);
        }
        self.stands_at(newest);
        for (record, was) in early {
            if !self.hear(&record, &was, &mut by_key, there) {
                // The next round hears of it again, when the file has moved.
                upto = upto.min(CommitId(record.commit.0.saturating_sub(1)));
            }
        }
        self.kept.index.upto = upto;
        for path in decided.iter().filter_map(|key| by_key.get(key)) {
            if let Some(known) = self.kept.index.files.get_mut(path) {
                known.follows = None;
            }
        }
        for (key, (path, why)) in &self.kept.index.refused {
            self.round.waits.push(Waits { path: path.clone(), key: Some(key.clone()), why: why.clone() });
        }
        Ok(Some(unreadable))
    }

    /// Whether the newest thing that the index knows is still there.
    async fn is_the_same_history(&self) -> Result<bool, Error> {
        let Some(stood) = &self.kept.index.stood else { return Ok(true) };
        match self.store.history(std::slice::from_ref(&stood.fact), At::Latest).await {
            Ok(there) => Ok(there.iter().any(|history| stood.is_in(history))),
            // One damaged fact elsewhere in the space says nothing about this, and stops no folder.
            Err(StoreError::Unreadable(_)) => Ok(true),
            Err(error) => Err(error.into()),
        }
    }

    /// Remembers this if it is newer than what the index knows.
    pub(crate) fn stands_at(&mut self, newest: Option<Stood>) {
        let stood = &mut self.kept.index.stood;
        let known = stood.as_ref().map(|stood| stood.commit);
        if let Some(newest) = newest.filter(|newest| Some(newest.commit) > known) {
            *stood = Some(newest);
        }
    }

    /// Takes in the newest version of one page. Gives `false` if its file still belongs to a page that moved away. `was`
    /// says who took the file away, if the page moved without one.
    fn hear(
        &mut self,
        record: &Record,
        was: &Option<Last>,
        by_key: &mut BTreeMap<Key, String>,
        there: &There,
    ) -> bool {
        if self.is_of_another(record, by_key) {
            return false;
        }
        // Its file lies in another part, and the round names it there.
        if !record.addresses.is_empty()
            && self.kept.index.files.values().any(|known| known.out.as_ref() == Some(&record.key))
        {
            return true;
        }
        self.kept.index.refused.remove(&record.key);
        let (content, gone) = (Content::of(&record.fact), is_gone(&record.fact));
        let is_page = content.is_some();
        let seen = content.map(|content| Seen { version: record.version, sha256: content.sha256() });
        let says = path_of(&self.rule_key, &record.fact);
        let was_its = says.as_ref().is_some_and(|says| self.was_its(record, says));
        if let Some(path) = by_key.get(&record.key) {
            if let Some(known) = self.kept.index.files.get_mut(path) {
                known.version = Some(record.version);
                known.out = None;
                // The decisions about it are read again.
                known.follows = None;
                known.trouble = if !is_page {
                    Some("its page is no page any more. Nothing was touched: bring the page back".into())
                } else {
                    // Only its case can differ, if a person wrote the name of the file in another way.
                    says.filter(|says| !was_its && says != path && twins([&**path, &**says]).is_empty()).map(|says| {
                        format!(
                            "its page says now that it is the file {says:?}. Nothing was written: bring back an older \
                             version of the page, or change the file"
                        )
                    })
                };
                known.page = seen.filter(|_| !gone);
            }
            return true;
        }
        let Some(seen) = seen else {
            // Such as one that names a file with `..`. It has no path that could be shown.
            if let Some(Err(problem)) = Artifact::read(&record.fact) {
                let why = format!("nothing was written: its page cannot be read: {problem}");
                self.refuse(record.key.clone(), record.key.as_str(), &why);
            }
            return true;
        };
        let mut known = Known::new(record.key.clone(), Some(record.version));
        if gone {
            // If the file here is what the page had before the trash, it goes there too, once the trash counts.
            let before = Version(seen.version.0.saturating_sub(1));
            known.both = Some(Last::typed(before, Some(seen.sha256)));
        } else {
            known.page = Some(seen);
        }
        if was.is_some() {
            known.both.clone_from(was);
        }
        let Some((path, is_first)) = self.path_for(record, gone, there) else { return true };
        if self.is_leaving(&path) {
            return false;
        }
        let other = self.kept.index.files.get(&path).map(|other| (other.key.clone(), other.has_file()));
        if let Some((other, is_in_step)) = other {
            let is_ours = is_in_step || !is_first;
            let loser = if is_ours { record.key.clone() } else { other.clone() };
            if !gone {
                self.refuse(loser, &path, "another page has this file already, so this one has none");
            }
            if is_ours {
                return true;
            }
            by_key.remove(&other);
        }
        by_key.insert(record.key.clone(), path.clone());
        self.kept.index.files.insert(path, known);
        true
    }

    fn refuse(&mut self, key: Key, path: &str, why: &str) {
        self.kept.index.refused.insert(key, (path.to_owned(), why.to_owned()));
    }

    /// Where the file of a page would be, and whether a file with this path would choose this key first. The rule and the
    /// key decide that: what the page says of itself only tells capitals, spaces and the like. Without a place that the
    /// rule allows, it gets none.
    fn path_for(&mut self, record: &Record, is_gone: bool, there: &There) -> Option<(String, bool)> {
        let part = self.rule.parts.iter().find(|part| record.key.is_within(&part.to))?;
        let says = path_of(&self.rule_key, &record.fact);
        let moved =
            says.as_ref().filter(|says| !is_page_of(part, &record.key, says) && self.was_its(record, says));
        let path_now = moved.and_then(|says| self.path_after(record, says, there));
        let has_moved = path_now.is_some();
        let path = match path_now.or(says) {
            Some(path) => path,
            None => page_path(part, &record.key, is_a_text(&record.fact))?,
        };
        let why = if let Some(why) = held_name(&path) {
            Some(why.to_string())
        } else if looks_like_a_key(&path) {
            Some("its name looks like a key".into())
        } else if part_of(&self.rule, &path) != Some(part) {
            Some("its file would lie outside the part of the folder that its place belongs to".into())
        } else if !has_moved && !is_page_of(part, &record.key, &path) {
            Some("the page says that it is this file, and its place is that of another one".into())
        } else {
            None
        };
        let Some(why) = why else {
            let is_first = page_key(part, &path, false) == record.key;
            return Some((path, is_first));
        };
        if !is_gone {
            self.refuse(record.key.clone(), &path, &format!("nothing was written: {why}"));
        }
        None
    }

    /// Two names that some computers take for one. The file that is in step already keeps its page, and the other one
    /// stays where it is.
    fn same_names(&mut self, walk: &Walk) {
        let files = &mut self.kept.index.files;
        // Whoever writes a page can choose its name, so what is in step comes first, and then what is in the folder.
        let in_step = files.iter().filter(|(_, known)| known.has_file()).map(|(path, _)| path);
        let names: Vec<String> = in_step.chain(&walk.files).chain(files.keys()).cloned().collect();
        for (path, first) in twins(names.iter().map(|path| &**path)) {
            let is_new = |path: &str| walk.files.contains(path) && !files.contains_key(path);
            let is_away =
                |path: &str| files.contains_key(path) && !walk.files.contains(path) && !walk.holds(path);
            // The same file, and a person wrote its name in another way.
            let renamed = [(&first, &path), (&path, &first)];
            let renamed = renamed.into_iter().find(|(old, new)| is_away(old) && is_new(new));
            if let Some((old, new)) = renamed
                && let Some(known) = files.remove(old)
            {
                files.insert(new.clone(), known);
            } else {
                self.round.held.insert(path, Held::Twin(first).to_string());
            }
        }
    }

    /// Nothing is to be done with this file. Writes down what stands in it, and of which version it is.
    fn agree(&mut self, path: &str, file: Option<&String>) {
        let Some(known) = self.kept.index.files.get_mut(path) else { return };
        let newest = known.version.filter(|_| known.newest() == file);
        let counts = known.counts().filter(|counts| counts.text == file).map(|counts| counts.version);
        match &mut known.both {
            Some(last) if last.sha256.as_ref() == file => {
                // The same text counts again, whoever wrote it.
                if let Some(version) = counts.filter(|version| *version > last.version) {
                    (last.version, last.text) = (version, None);
                }
            }
            // A person or another computer was here.
            both => {
                if let Some(version) = newest.max(counts) {
                    *both = Some(Last::typed(version, file.cloned()));
                }
            }
        }
    }

    /// Writes down what these files are about to get, before any of them is touched.
    fn is_about_to(&mut self, paths: &[String]) -> Result<(), Error> {
        for path in paths {
            if let Some(known) = self.kept.index.files.get_mut(path) {
                known.coming = known.counts().map(|counts| Last::ours(counts.version, counts.text.cloned()));
            }
        }
        self.kept.save()
    }

    /// Finishes what a stopped round began: if a file has just what it was about to get, this program wrote it.
    fn written_before(&mut self, walk: &Walk, there: &There) {
        for (path, known) in &mut self.kept.index.files {
            // What cannot be read now is looked at in a later round.
            if known.coming.is_none() || walk.holds(path) || self.round.held.contains_key(path) {
                continue;
            }
            let coming = known.coming.take();
            if let Some(coming) = coming.filter(|coming| coming.sha256.as_ref() == there.get(path)) {
                known.both = Some(coming);
            }
        }
    }

    /// This program wrote what the file follows.
    fn has_followed(&mut self, path: &str) {
        if let Some(known) = self.kept.index.files.get_mut(path)
            && let Some(coming) = known.coming.take()
        {
            known.both = Some(coming);
        }
    }

    /// Whatever was not done with these files is not about to come any more.
    fn is_past(&mut self, paths: &[String]) {
        for path in paths {
            if let Some(known) = self.kept.index.files.get_mut(path) {
                known.coming = None;
            }
        }
    }

    pub(crate) fn wait(&mut self, path: &str, why: &str) {
        let key = self.kept.index.files.get(path).map(|known| known.key.clone());
        self.wait_for(path, key, why);
    }

    pub(crate) fn wait_for(&mut self, path: &str, key: Option<Key>, why: &str) {
        self.round.waits.push(Waits { path: path.to_owned(), key, why: why.to_owned() });
    }

    /// If much of a part would go or change, a disk may be missing, or someone does harm in the space. Then none of it
    /// happens before a person says so. What happened within a day counts too, else small steps would never be asked.
    fn stop_if_many(
        &mut self,
        lists: [(What, &mut Vec<String>); 5],
        orders: &BTreeSet<String>,
    ) -> Result<(), Error> {
        let since = self.how.now.as_millis().saturating_sub(DAY);
        self.kept.index.recent.retain(|recent| recent.at > since);
        if self.round.went_back {
            // Nothing happens in this round, so there is nothing to agree to yet.
            return Ok(());
        }
        let mut over = Vec::new();
        for part in &self.rule.parts {
            for what in [What::PageAway, What::FileAway, What::Text] {
                let coming =
                    lists.iter().filter(|(kind, _)| *kind == what).flat_map(|(_, paths)| paths.iter());
                let one = self.many(what, part, coming, orders);
                if one.is_over() {
                    over.push(one);
                } else if !self.how.dry {
                    // It is written down before it happens, so a round that stops in the middle forgets nothing.
                    let at = self.how.now.as_millis();
                    let recent = one.now.into_iter().map(|path| Recent { what, path, at });
                    self.kept.index.recent.extend(recent);
                }
            }
        }
        for is_text in [false, true] {
            let of_kind: Vec<&Many> = over.iter().filter(|one| (one.what == What::Text) == is_text).collect();
            let many: usize = of_kind.iter().map(|one| one.now.len()).sum();
            if many == 0 {
                continue;
            }
            let (option, said) =
                if is_text { ("--changed", self.how.changed) } else { ("--gone", self.how.gone) };
            if said == Some(many) {
                // The count begins again.
                let rule = &self.rule;
                self.kept.index.recent.retain(|recent| {
                    let is_in = |one: &&Many| part_of(rule, &recent.path) == Some(&one.part);
                    !of_kind.iter().any(|one| one.what == recent.what && is_in(one))
                });
                continue;
            }
            *(if is_text { &mut self.round.many_changed } else { &mut self.round.many_gone }) = Some(many);
            for one in of_kind {
                self.wait_for(&one.part.path, Some(one.part.to.clone()), &one.why(option, many));
            }
        }
        let is_out = |what: What, path: &str| {
            let is_asked = if what == What::Text { self.round.many_changed } else { self.round.many_gone };
            is_asked.is_some() && over.iter().any(|one| one.what == what && one.now.contains(path))
        };
        for (what, paths) in lists {
            paths.retain(|path| !is_out(what, path));
        }
        if self.how.dry { Ok(()) } else { self.kept.save() }
    }

    /// Counts what is about to happen in one part, and what happened there not long ago.
    fn many<'a>(
        &self,
        what: What,
        part: &Part,
        coming: impl Iterator<Item = &'a String>,
        orders: &BTreeSet<String>,
    ) -> Many {
        let files = &self.kept.index.files;
        let had = |path: &str| files.get(path).is_some_and(Known::has_file);
        let is_in = |path: &str| part_of(&self.rule, path) == Some(part);
        // A new file takes nothing away, and a file that is never written stays as it is.
        let counts =
            |path: &str| is_in(path) && had(path) && (what == What::PageAway || may_write(path, orders));
        let now: BTreeSet<String> = coming.filter(|path| counts(path)).cloned().collect();
        let recent = self.kept.index.recent.iter().filter(|recent| recent.what == what);
        let recent = recent.map(|recent| &*recent.path).filter(|path| is_in(path) && !now.contains(*path));
        let before: BTreeSet<&str> = recent.collect();
        let all = files.keys().filter(|path| is_in(path) && had(path)).count();
        let all = all + before.iter().filter(|path| !had(path)).count();
        Many { what, part: part.clone(), now, before: before.len(), all }
    }

    /// Joins the changes of both sides in the page. Gives the files that have another text than the page now. The result
    /// has what waits, so whether they get it is for [`Side::judge`] to say.
    async fn join(&mut self, paths: Vec<String>, orders: &BTreeSet<String>) -> Result<Vec<String>, Error> {
        let mut write = Vec::new();
        for path in paths {
            if !may_write(&path, orders) {
                self.wait(
                    &path,
                    "the file and its page both changed, and this file is never written: join them yourself",
                );
                continue;
            }
            let Some(known) = self.kept.index.files.get(&path).cloned() else { continue };
            let Some(bytes) = self.disk.read(&path).map_err(failed(&path))? else {
                self.round.again.push(path);
                continue;
            };
            let versions = self.store.history(std::slice::from_ref(&known.key), At::Latest).await?.pop();
            let versions = versions.unwrap_or_default();
            let with = |sha256: &str| {
                let content = |record: &Record| Content::of(&record.fact);
                let found =
                    versions.iter().rev().filter_map(content).find(|content| content.sha256() == sha256);
                found.and_then(|content| String::from_utf8(content.bytes(self.files, MOST).ok()?).ok())
            };
            // The text that both had is the one with the hash in our own record, whatever a page says.
            let both = known.both.as_ref();
            let both = both.and_then(|both| both.text.clone().or_else(|| with(both.sha256.as_ref()?)));
            let texts = both.zip(known.newest().and_then(|page| with(page)));
            let result = texts.zip(std::str::from_utf8(&bytes).ok());
            let result =
                result.and_then(|((both, page), file)| Some((joined_lines(&both, file, &page)?, page)));
            let Some((text, page)) =
                result.filter(|(text, _)| held_content(&path, text.as_bytes()).is_none())
            else {
                self.wait(&path, BOTH);
                continue;
            };
            let (new, file) = (hash(text.as_bytes()), hash(&bytes));
            if let Some(known) = self.kept.index.files.get_mut(&path) {
                // If this program is stopped after the commit, the next round knows what is in the page.
                let text = String::from_utf8(bytes).ok();
                known.joining = Some(Joining { page: new.clone(), file: file.clone(), text });
            }
            if self.how.dry {
                self.round.joined.push(path);
                continue;
            }
            if text == page {
                self.joined_before();
            } else {
                self.kept.save()?;
                let coming = Coming {
                    path: path.clone(),
                    key: known.key,
                    bytes: Some(text.into_bytes()),
                    file: file.clone(),
                };
                let waits = self.round.waits.len();
                if !self.commit(&[coming]).await? {
                    self.round.again.push(path);
                    continue;
                }
                if self.round.waits.len() > waits {
                    // The page did not take it, so the file stays as it is too.
                    continue;
                }
                self.joined_before();
                self.round.sent.retain(|sent| *sent != path);
            }
            self.round.joined.push(path.clone());
            if new != file {
                write.push(path);
            }
        }
        Ok(write)
    }

    /// Finishes what [`Side::join`] began: if the page has the joined text, what a person typed is in it now.
    pub(crate) fn joined_before(&mut self) {
        for known in self.kept.index.files.values_mut() {
            let Some(Joining { page: new, file, text }) = known.joining.take() else { continue };
            if let Some(page) = known.page.as_ref().filter(|page| page.sha256 == new) {
                known.both = Some(if new == file {
                    Last::typed(page.version, Some(file))
                } else {
                    // The page has more, so this version is newer than what stands in the file.
                    let before = Version(page.version.0.saturating_sub(1));
                    Last { text, ..Last::typed(before, Some(file)) }
                });
            }
        }
    }

    /// Moves files whose page is in the trash to the trash of this computer.
    fn take_away(&mut self, paths: Vec<String>, orders: &BTreeSet<String>) -> Result<(), Error> {
        self.is_about_to(&paths)?;
        for path in &paths {
            if !may_write(path, orders) {
                self.wait(
                    path,
                    "its page is in the trash. This file is never changed from the space: take it away yourself",
                );
                continue;
            }
            let last = self.kept.index.files.get(path).and_then(|known| known.last().cloned());
            let Some(last) = last else { continue };
            match self.disk.take_away(path, &last)? {
                Wrote::Done => {
                    self.has_followed(path);
                    self.round.files_away.push(path.clone());
                }
                Wrote::Moved => self.round.again.push(path.clone()),
                Wrote::Refused(why) => self.wait(path, &format!("its page is in the trash, and {why}")),
            }
        }
        self.is_past(&paths);
        Ok(())
    }

    fn suggest(&mut self, paths: Vec<String>) {
        for path in paths {
            if let Some(known) = self.kept.index.files.get(&path) {
                self.round.suggested.push((path, known.key.clone()));
            }
        }
    }

    async fn write(&mut self, paths: Vec<String>, orders: &BTreeSet<String>) -> Result<(), Error> {
        let (good, not): (Vec<String>, _) = paths.into_iter().partition(|path| may_write(path, orders));
        self.suggest(not);
        for some in good.chunks(PAGES) {
            self.is_about_to(some)?;
            let known = some.iter().filter_map(|path| Some((path, self.kept.index.files.get(path)?.clone())));
            let known: Vec<(&String, Known)> = known.collect();
            let keys: Vec<Key> = known.iter().map(|(_, known)| known.key.clone()).collect();
            let records = self.store.get_many(&keys, At::Latest).await?;
            for ((path, known), record) in known.iter().zip(records) {
                let version = known.counts().map(|counts| counts.version);
                let record = match record {
                    Some(record) if Some(record.version) == version => Some(record),
                    // What was approved is an older version. If someone changed another page since it was read, the next
                    // round looks again.
                    Some(newer)
                        if Some(newer.version) > version && known.follows != Some(Follows::Newest) =>
                    {
                        let versions =
                            self.store.history(std::slice::from_ref(&known.key), At::Latest).await?;
                        versions.into_iter().flatten().find(|record| Some(record.version) == version)
                    }
                    _ => None,
                };
                self.write_one(path, known, record)?;
            }
            self.is_past(some);
            self.kept.save()?;
        }
        Ok(())
    }

    fn write_one(&mut self, path: &str, known: &Known, record: Option<Record>) -> Result<(), Error> {
        let content = record.and_then(|record| Content::of(&record.fact));
        let sha256 = known.counts().and_then(|counts| counts.text);
        let Some(content) = content.filter(|content| Some(&content.sha256()) == sha256) else {
            self.round.again.push(path.to_owned());
            return Ok(());
        };
        let bytes = match content.bytes(self.files, MOST) {
            Ok(bytes) => bytes,
            Err(why) => {
                self.wait(path, &format!("nothing was written: {why}"));
                return Ok(());
            }
        };
        if let Some(why) = held_content(path, &bytes) {
            self.wait(path, &format!("nothing was written, because of what is in the page: {why}"));
            return Ok(());
        }
        let before = known.last().map(String::as_str);
        match self.disk.write(path, before, &bytes)? {
            Wrote::Done => {
                self.has_followed(path);
                self.round.written.push(path.to_owned());
            }
            Wrote::Moved => self.round.again.push(path.to_owned()),
            Wrote::Refused(why) => self.wait(path, &format!("nothing was written: {why}")),
        }
        Ok(())
    }
}

/// Whether the text of a page may go into this file. `orders` are the files that files with orders take in.
pub(crate) fn may_write(path: &str, orders: &BTreeSet<String>) -> bool {
    goes_back(path) && !orders.contains(&loose(path))
}

/// The files that files with orders take in. They are orders too.
pub(crate) fn orders(disk: &Disk, rule: &Folder, walk: &Walk) -> BTreeSet<String> {
    const NAMES: [&str; 4] = ["CLAUDE.md", "CLAUDE.local.md", "AGENTS.md", ".claude/CLAUDE.md"];
    let mut folders = BTreeSet::from([""]);
    for path in walk.files.iter().chain(rule.parts.iter().map(|part| &part.path)) {
        folders.extend(path.match_indices('/').map(|(end, _)| &path[..end]));
    }
    folders.extend(rule.parts.iter().map(|part| &*part.path).filter(|path| *path != "."));
    let beside = folders.iter().flat_map(|folder| {
        NAMES.map(|name| if folder.is_empty() { name.to_owned() } else { format!("{folder}/{name}") })
    });
    let mut open: Vec<String> = beside.collect();
    open.extend(walk.files.iter().filter(|path| gives_orders(path)).cloned());
    let by_name: BTreeMap<String, &String> = walk.files.iter().map(|path| (loose(path), path)).collect();
    let mut found = BTreeSet::new();
    for _ in 0..HOPS {
        let mut next = Vec::new();
        for path in open {
            let Ok(Some(bytes)) = disk.read(&path) else { continue };
            for named in imports(&path, &String::from_utf8_lossy(&bytes)) {
                if found.insert(named.clone()) {
                    next.extend(by_name.get(&named).map(|path| (*path).clone()));
                }
            }
        }
        open = next;
    }
    found
}
