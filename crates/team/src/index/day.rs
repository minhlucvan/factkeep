//! What needs a person, and what is new for one.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{Dependency, Folder, Key, State, Version};
use factkeep_core::is_stuck;

use super::{Draft, Entry, Index};
use crate::members::is_an_agent;
use crate::shapes::{NeedsYes, News, SeenBy, Wants};

impl Index {
    /// Everything that a person must approve before something goes on. Each fact is there once.
    ///
    /// A proposal alone needs no yes, or each page of a folder and each fact of an agent would wait for one.
    pub fn needs_a_person(&self) -> BTreeMap<Key, NeedsYes> {
        let mut all = BTreeMap::new();
        let tasks: BTreeSet<&Key> = self.promised.values().flatten().collect();
        for key in tasks {
            let Some(entry) = self.tasks.get(key).filter(|entry| entry.state == State::Done) else {
                continue;
            };
            for gave in self.to_decide(entry) {
                if let Some(result) = self.result(key, entry, &gave) {
                    all.insert(gave.key, result);
                }
            }
        }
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
        let is_result = |task: &Key| {
            let entry = self.tasks.get(task).filter(|entry| entry.state == State::Done);
            entry.is_some_and(|entry| {
                self.to_decide(entry)
                    .iter()
                    .any(|gave| gave.key == *key && self.result(task, entry, gave).is_some())
            })
        };
        self.promised.get(key).is_some_and(|tasks| tasks.iter().any(is_result))
            || self.undecided_of(key).is_some()
    }

    /// A proposal that something waits for, and that nobody decided on.
    fn undecided_of(&self, key: &Key) -> Option<NeedsYes> {
        let draft = self.drafts.get(key)?;
        let kind = self.wants(key, draft)?;
        if self.is_decided(key, draft).unwrap_or(false) {
            return None;
        }
        let title = self.pages.get(key).map(|page| page.title.clone());
        let name = || key.as_str().rsplit('/').next().unwrap_or_default().to_owned();
        Some(NeedsYes {
            kind,
            what: Dependency { key: key.clone(), version: draft.version },
            title: title.unwrap_or_else(name),
            by: draft.by.clone(),
            at: draft.at,
            task: self.maker(key, draft.version).cloned(),
            place: None,
            trashed: self.is_trashed(key),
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
            what: Dependency { key: gave.key.clone(), version: newest },
            title: page.map_or_else(|| entry.title.clone(), |page| page.title.clone()),
            by: match page {
                Some(page) => page.by.clone(),
                None => entry.held_by.last().map(|last| last.by.clone()),
            },
            at: page.map_or(entry.changed_at, |page| page.at),
            task: Some(task.clone()),
            place: entry.drafts.iter().find(|draft| draft.key == gave.key).map(|draft| draft.place.clone()),
            trashed: page.is_some_and(|page| page.trashed),
        })
    }

    /// Whether the newest version of a page is in the trash.
    pub fn is_trashed(&self, key: &Key) -> bool {
        self.pages.get(key).is_some_and(|page| page.trashed)
    }

    fn wants(&self, key: &Key, draft: &Draft) -> Option<Wants> {
        // Also if the folder brought it: its keeper can be an agent, which says itself what the file holds.
        let was_approved = || self.decided.get(key).is_some_and(|decision| decision.approves);
        if self.is_trashed(key) && !was_approved() {
            // It can go without a yes, because nobody gave it one.
            None
        } else if Folder::is_place(key) {
            Some(Wants::Folder)
        } else if !draft.artifact {
            None
        } else if is_an_agent(key) {
            Some(Wants::Agent)
        } else if self.playbooks.contains(key) {
            Some(Wants::Playbook)
        } else {
            was_approved().then_some(Wants::Page)
        }
    }

    /// What others changed after what this person has seen, without what stands `apart`. All pages that came from one
    /// folder are one line.
    pub fn news(&self, name: &str, seen: &SeenBy, apart: &BTreeSet<Key>) -> Vec<News> {
        let (mut news, mut folders) = (Vec::new(), BTreeMap::new());
        for (commit, key) in self.pages_by_age.iter().rev() {
            // Nothing older can be new, also not for a page that was seen later.
            if *commit <= seen.upto && seen.upto <= self.upto {
                break;
            }
            let Some(page) = self.pages.get(key) else { continue };
            if *commit <= seen.of(key, self.upto) || page.by.as_deref() == Some(name) || apart.contains(key) {
                continue;
            }
            match self.came_from(page) {
                Some(folder) => {
                    let (pages, trashed, _) = folders.entry(folder.clone()).or_insert((0, 0, page.at));
                    *pages += 1;
                    *trashed += usize::from(page.trashed);
                }
                None => news.push(News::Page {
                    page: Dependency { key: key.clone(), version: page.version },
                    title: page.title.clone(),
                    by: page.by.clone(),
                    at: page.at,
                    trashed: page.trashed,
                }),
            }
        }
        let folders = folders.into_iter();
        news.extend(folders.map(|(folder, (pages, trashed, at))| News::Folder {
            folder,
            pages,
            at,
            trashed,
        }));
        let asked = self.asked_by.get(name).into_iter().flatten().map(|(.., key)| key);
        news.extend(asked.filter_map(|question| {
            let (page, by, at, commit) = self.tasks.get(question)?.answered.clone()?;
            let is_new = commit > seen.of(&page.key, self.upto);
            is_new.then(|| News::Answer { question: question.clone(), page, by, at })
        }));
        news
    }
}
