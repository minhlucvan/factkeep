//! What needs a person, and what is new for one.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    Asks, CommitId, Dependency, FactId, Folder, Key, State, Steps, Version, is_type, place_of_views,
};
use factkeep_core::{is_asked_for, is_stuck};

use super::{Draft, Entry, Index, Page};
use crate::members::is_an_agent;
use crate::shapes::{NeedsYes, News, SeenBy, Wants};

impl Page {
    /// Whether it went to the trash, or should go there. One that should come back does not go again.
    fn leaves(&self) -> bool {
        match self.asks {
            Some(asks) => asks == Asks::Trash,
            None => self.trashed,
        }
    }
}

impl Index {
    /// The kinds that say something beside their pages.
    pub fn kinds(&self) -> Vec<Key> {
        self.versions.keys().filter_map(place_of_views).filter(is_type).collect()
    }

    /// Everything that a person must approve before something goes on. Each fact is there once.
    ///
    /// A proposal alone needs no yes, or each page of a folder and each fact of an agent would wait for one. The pages that
    /// all agents work by are the exception, unless a folder brought them.
    pub fn needs_a_person(&self) -> BTreeMap<Key, NeedsYes> {
        let mut all = BTreeMap::new();
        let tasks: BTreeSet<&Key> = self.promised.values().flatten().collect();
        for key in tasks {
            let Some(entry) = self.entry(key).filter(|entry| entry.state == State::Done) else {
                continue;
            };
            for gave in self.to_decide(entry) {
                if let Some(result) = self.result(key, entry, &gave) {
                    all.insert(gave.key, result);
                }
            }
        }
        all.extend(self.plans_that_wait().map(|one| (one.what.key.clone(), one)));
        for (_, key) in &self.drafts_by_age {
            if all.contains_key(key) {
                continue;
            }
            if let Some(one) = self.undecided_of(key) {
                all.insert(key.clone(), one);
            }
        }
        all
    }

    /// Whether this one is among them, without looking at all others.
    pub fn needs_a_yes(&self, key: &Key) -> bool {
        self.need(key).is_some()
    }

    /// This one, if it is among them.
    pub fn need(&self, key: &Key) -> Option<NeedsYes> {
        let result = |task: &Key| {
            let entry = self.entry(task).filter(|entry| entry.state == State::Done)?;
            let gave = self.to_decide(entry).into_iter().filter(|gave| gave.key == *key);
            gave.filter_map(|gave| self.result(task, entry, &gave)).next()
        };
        let tasks = self.promised.get(key).into_iter().flatten();
        let plan = || self.plans.get(key).and_then(|job| self.plan_that_waits(job));
        tasks.filter_map(result).next().or_else(plan).or_else(|| self.undecided_of(key))
    }

    /// A proposal that something waits for, and that nobody decided on.
    fn undecided_of(&self, key: &Key) -> Option<NeedsYes> {
        // Its job asks for the yes, or it is over. Whether a plan may go to the trash is asked here.
        if self.plans.contains_key(key) && self.asks(key).is_none() {
            return None;
        }
        let draft = self.drafts.get(key)?;
        let kind = self.wants(key, draft)?;
        if self.is_decided(key, draft).unwrap_or(false) {
            return None;
        }
        let title = self.pages.get(key).or_else(|| self.page_of_steps(key)).map(|page| page.title.clone());
        let name = || key.as_str().rsplit('/').next().unwrap_or_default().to_owned();
        Some(NeedsYes {
            kind,
            what: Dependency::new(key.clone(), draft.version),
            title: title.unwrap_or_else(name),
            by: draft.by.clone(),
            at: draft.at,
            task: self.maker(key, draft.version).cloned(),
            place: None,
            folder: self.pages.get(key).and_then(|page| self.came_from(page)).cloned(),
            trashed: self.pages.get(key).is_some_and(Page::leaves),
            asks: self.asks(key),
            why: None,
            checks: Vec::new(),
            steps: None,
            questions: None,
        })
    }

    /// The approved pages whose newest version this person wrote, if it is not known yet whether all since the approval
    /// is theirs. With the versions of the page and of the decision.
    pub fn maybe_their_own(&self, name: &str) -> Vec<(Key, Version, Version)> {
        let theirs = self.drafts.iter().filter(|(key, draft)| {
            draft.by.as_deref() == Some(name) && self.wants(key, draft) == Some(Wants::Page)
        });
        let found = theirs.filter_map(|(key, draft)| {
            let at = (draft.version, self.decided.get(key)?.version);
            let is_known = self.own.get(key).is_some_and(|(of, by, _)| (*of, *by) == at);
            (!is_known).then(|| (key.clone(), at.0, at.1))
        });
        found.collect()
    }

    pub fn looked_up_own(&mut self, key: Key, draft: Version, decision: Version, own: bool) {
        self.own.insert(key, (draft, decision, own));
    }

    /// Whether this waits only because this person changed what they approved themself. A page that goes to the trash
    /// is asked about all the same.
    pub fn is_all_their_own(&self, one: &NeedsYes, name: &str) -> bool {
        let key = &one.what.key;
        let at = (one.what.version, self.decided.get(key).map(|decision| decision.version));
        one.kind == Wants::Page
            && !one.trashed
            && one.asks.is_none()
            && one.by.as_deref() == Some(name)
            && self.own.get(key).is_some_and(|(of, by, own)| *own && (*of, Some(*by)) == at)
    }

    /// A result that waits. A person reads the newest version of it, because a yes to that one counts.
    fn result(&self, task: &Key, entry: &Entry, gave: &Dependency) -> Option<NeedsYes> {
        let newest = self.newest(&gave.key).unwrap_or(gave.version).max(gave.version);
        let is_refused =
            self.known(&gave.key).is_some_and(|(_, known)| is_stuck(gave.version, newest, &known.said));
        if is_refused {
            return None;
        }
        let page = self.pages.get(&gave.key);
        Some(NeedsYes {
            kind: Wants::Result,
            what: Dependency::new(gave.key.clone(), newest),
            title: page.map_or_else(|| entry.title.clone(), |page| page.title.clone()),
            by: match page {
                Some(page) => page.by.clone(),
                None => entry.held_by.last().map(|last| last.by.clone()),
            },
            at: page.map_or(entry.changed_at, |page| page.at),
            task: Some(task.clone()),
            place: entry
                .drafts
                .iter()
                .find(|draft| draft.key == gave.key && !draft.stays)
                .map(|draft| draft.place.clone()),
            folder: None,
            trashed: page.is_some_and(Page::leaves),
            asks: page.and_then(|page| page.asks),
            why: None,
            checks: Vec::new(),
            steps: None,
            questions: None,
        })
    }

    /// What a person calls a page.
    pub fn title(&self, key: &Key) -> Option<String> {
        self.pages.get(key).map(|page| page.title.clone())
    }

    /// What the page at this address is, wherever it stands.
    pub fn id(&self, key: &Key) -> Option<&FactId> {
        self.pages.get(key)?.id.as_ref()
    }

    /// Whether the newest version of a page is in the trash.
    pub fn is_trashed(&self, key: &Key) -> bool {
        self.pages.get(key).is_some_and(|page| page.trashed)
    }

    /// What someone wants for a page and only a person decides.
    pub fn asks(&self, key: &Key) -> Option<Asks> {
        self.pages.get(key)?.asks
    }

    /// The page whose steps lie at this key.
    fn page_of_steps(&self, key: &Key) -> Option<&Page> {
        let id = Steps::page(key)?;
        self.pages.values().find(|page| page.id.as_ref() == Some(&id))
    }

    fn wants(&self, key: &Key, draft: &Draft) -> Option<Wants> {
        // Also if the folder brought it: its keeper can be an agent, which says itself what the file holds.
        let was_approved = || self.decided.get(key).is_some_and(|decision| decision.approves);
        let asks = self.asks(key).is_some();
        if self.is_trashed(key) && !was_approved() && !asks {
            // It can go without a yes, because nobody gave it one.
            None
        } else if Folder::is_place(key) {
            Some(Wants::Folder)
        } else if Steps::page(key).is_some() {
            self.page_of_steps(key).filter(|page| !page.trashed).map(|_| Wants::Steps)
        } else if self.suggested.get(key).is_some_and(|is_folder| *is_folder) {
            Some(Wants::Mandate)
        } else if !draft.artifact {
            None
        } else if is_an_agent(key) {
            Some(Wants::Agent)
        } else if self.playbooks.contains(key) {
            Some(Wants::Playbook)
        } else if was_approved() || asks {
            Some(Wants::Page)
        } else {
            let page = self.pages.get(key).filter(|_| is_asked_for(key))?;
            self.came_from(page).is_none().then_some(Wants::Rule)
        }
    }

    /// Whether this person said yes or no to exactly this version. They read it then.
    fn has_decided(&self, name: &str, key: &Key, version: Version) -> bool {
        let decision = self.decided.get(key).filter(|decision| decision.about == Some(version));
        decision.is_some_and(|decision| decision.by.as_deref() == Some(name))
    }

    /// The folder outside that has a file for this page, if a person approved a rule for it.
    fn file_of<'a>(&self, page: &'a Page) -> Option<&'a Key> {
        page.file_of
            .as_ref()
            .filter(|folder| self.keepers.get(folder).is_some_and(|(_, ever)| !ever.is_empty()))
    }

    /// The pages of folders after this commit, with whether each was here at it. It is not known for all at first.
    fn since(&self, upto: CommitId) -> impl Iterator<Item = (&Key, &Page, Option<bool>)> {
        let after = self.pages_by_age.iter().rev().take_while(move |(commit, _)| *commit > upto);
        after.filter_map(move |(_, key)| {
            let page = self.pages.get(key).filter(|page| !page.trashed && self.file_of(page).is_some())?;
            let (without, with) = self.came.get(key).copied().unwrap_or_default();
            let was_here = if page.version.0 == 1 || upto == CommitId::default() || without >= Some(upto) {
                Some(false)
            } else {
                with.is_some_and(|with| with <= upto).then_some(true)
            };
            Some((key, page, was_here))
        })
    }

    /// Up to where a person has seen everything. After a backup the store can be behind that, and then it is nothing.
    fn looked(&self, seen: &SeenBy) -> CommitId {
        if seen.upto <= self.upto { seen.upto } else { CommitId::default() }
    }

    /// The pages of folders that it is not known of whether they are new since this person looked, and that commit.
    pub fn maybe_new(&self, seen: &SeenBy) -> (CommitId, Vec<Key>) {
        let upto = self.looked(seen);
        let unsure = self.since(upto).filter(|(.., was_here)| was_here.is_none());
        (upto, unsure.map(|(key, ..)| key.clone()).collect())
    }

    /// What to read to learn whether this page was here at an earlier commit. Its address can have been that of another one.
    pub fn at_any_time(&self, key: &Key) -> Key {
        let id = self.pages.get(key).and_then(|page| page.id.as_ref());
        id.map_or_else(|| key.clone(), FactId::address)
    }

    /// Whether this page was here at that commit. That never changes, so nobody looks it up again.
    pub fn looked_up_new(&mut self, key: Key, upto: CommitId, was_here: bool) {
        let (without, with) = self.came.entry(key).or_default();
        if was_here {
            *with = Some(with.map_or(upto, |with| with.min(upto)));
        } else {
            *without = (*without).max(Some(upto));
        }
    }

    /// The folders outside that someone suggested a rule for, and how many of the pages of each are here.
    pub fn folders(&self) -> BTreeMap<Key, usize> {
        let rules = self.versions.keys().filter(|key| Folder::is_place(key));
        let mut all: BTreeMap<Key, usize> = rules.map(|key| (key.clone(), 0)).collect();
        for page in self.pages.values().filter(|page| !page.trashed) {
            if let Some(count) = self.file_of(page).and_then(|folder| all.get_mut(folder)) {
                *count += 1;
            }
        }
        all
    }

    /// What others changed after what this person has seen, without what stands `apart`. All pages that came from one
    /// folder are one line. What this person did or decided themself is no news.
    ///
    /// The line of a folder counts all pages that it brought since this person looked, also those that they opened,
    /// approved or changed meanwhile. Else its number would fall with each page that they read.
    pub fn news(&self, name: &str, seen: &SeenBy, apart: &BTreeSet<Key>) -> Vec<News> {
        let (mut news, mut folders) = (Vec::new(), BTreeMap::new());
        let new: BTreeSet<&Key> = self
            .since(self.looked(seen))
            .filter(|(.., was_here)| *was_here == Some(false))
            .map(|(key, ..)| key)
            .collect();
        for (commit, key) in self.pages_by_age.iter().rev() {
            // Nothing older can be new, also not for a page that was seen later.
            if *commit <= seen.upto && seen.upto <= self.upto {
                break;
            }
            let Some(page) = self.pages.get(key) else { continue };
            let is_own = page.by.as_deref() == Some(name) || self.has_decided(name, key, page.version);
            if *commit <= seen.of(key, page.id.as_ref(), self.upto) || is_own || apart.contains(key) {
                continue;
            }
            match self.came_from(page) {
                Some(folder) => {
                    let (pages, changed, trashed, _) =
                        folders.entry(folder.clone()).or_insert((0, 0, 0, page.at));
                    if !new.contains(key) {
                        *pages += 1;
                        *changed += usize::from(!page.trashed);
                    }
                    *trashed += usize::from(page.trashed);
                }
                None => news.push(News::Page {
                    page: Dependency::new(key.clone(), page.version),
                    title: page.title.clone(),
                    by: page.by.clone(),
                    at: page.at,
                    trashed: page.trashed,
                    asks: page.asks,
                }),
            }
        }
        for key in new {
            let line = self.file_of(&self.pages[key]).and_then(|folder| folders.get_mut(folder));
            if let Some((pages, ..)) = line {
                *pages += 1;
            }
        }
        news.extend(folders.into_iter().map(|(folder, (pages, changed, trashed, at))| News::Folder {
            folder,
            pages,
            at,
            changed,
            trashed,
        }));
        let asked = self.asked_by.get(name).into_iter().flatten().map(|(.., key)| key);
        news.extend(asked.filter_map(|question| {
            let (page, by, at, commit) = self.entry(question)?.answered.clone()?;
            let id = self.pages.get(&page.key).and_then(|page| page.id.as_ref());
            let is_new = commit > seen.of(&page.key, id, self.upto);
            is_new.then(|| News::Answer { question: question.clone(), page, by, at })
        }));
        news
    }
}
