//! Where the pages stand that moved, so that a task, a run or a question from before still means the same page.

use std::collections::{BTreeSet, HashMap};

use factkeep_contract::{
    Address, CommitId, Dependency, Fact, FactId, Key, Kind, Meant, Record, Run, Status, StepOf, Task,
};

/// Every page that ever moved.
#[derive(Default)]
pub(crate) struct Names {
    /// The newest version of each, without its words.
    pages: HashMap<FactId, Record>,
    /// Which of them stands at an address.
    here: HashMap<Key, FactId>,
    /// Which of them left an address.
    left: HashMap<Key, BTreeSet<FactId>>,
}

impl Names {
    /// Takes in where a page stands. Gives the addresses that it left, if this is new.
    pub fn learn(&mut self, record: &Record) -> Vec<Address> {
        let Some(id) = record.id.as_ref().filter(|_| !record.addresses.is_empty()) else { return Vec::new() };
        for address in &record.addresses {
            self.left.entry(address.key.clone()).or_default().insert(id.clone());
        }
        let nothing = Fact::new(false, Kind::Asserted, Status::Supported);
        let page = Record { fact: nothing, made: None, ..record.clone() };
        let known = self.pages.insert(id.clone(), page);
        if let Some(known) = &known
            && self.here.get(&known.key) == Some(id)
        {
            self.here.remove(&known.key);
        }
        self.here.insert(record.key.clone(), id.clone());
        let old = known.map_or(0, |known| known.addresses.len());
        record.addresses.get(old..).unwrap_or_default().to_vec()
    }

    /// The page that came here from somewhere else, without its words.
    pub fn page(&self, key: &Key) -> Option<&Record> {
        self.pages.get(self.here.get(key)?)
    }

    fn that_left(&self, key: &Key) -> impl Iterator<Item = &Record> {
        self.left.get(key).into_iter().flatten().filter_map(|id| self.pages.get(id))
    }

    /// The same version at the address of now.
    pub fn link(&self, link: &Dependency) -> Dependency {
        let page = self.that_left(&link.key).find(|page| page.meant_by(link) == Meant::This);
        Dependency::new(page.map_or(&link.key, |page| &page.key).clone(), link.version)
    }

    /// Where all of them stand now that ever left this address.
    pub fn all_that_left(&self, key: &Key) -> Vec<Key> {
        self.that_left(key).map(|page| page.key.clone()).collect()
    }

    /// The page that was last at this address. Whoever asks knows that nothing stands there.
    pub fn went(&self, key: &Key) -> Option<&Record> {
        self.went_among(key, |_| true)
    }

    /// The same among the pages that `may` lets through, as if there were no others.
    pub fn went_among(&self, key: &Key, may: impl Fn(&FactId) -> bool) -> Option<&Record> {
        let when = |page: &&Record| {
            page.addresses.iter().filter(|address| address.key == *key).map(|address| address.commit).max()
        };
        let known = self.that_left(key).filter(|page| page.id.as_ref().is_some_and(&may));
        known.max_by_key(when).filter(|page| page.key != *key)
    }

    /// Where the page stands that was at this address after that commit, or came there first since.
    fn since(&self, key: &Key, commit: CommitId) -> Option<&Key> {
        let when = |page: &Record| {
            let left = page.addresses.iter().filter(|left| left.key == *key && left.commit > commit);
            left.map(|address| address.commit).min()
        };
        self.that_left(key).filter_map(|page| Some((when(page)?, &page.key))).min().map(|(_, now)| now)
    }

    /// What a decision or a comment is about, if it belongs to the page at this address.
    pub fn about(&self, of: &Key, rests_on: &[Dependency]) -> Option<Dependency> {
        rests_on.iter().map(|link| self.link(link)).find(|link| link.key == *of)
    }

    /// The same task with each page at its address of now, given the commit that wrote the task.
    ///
    /// Where only a key is named, it is the page that stood there when this version was written. The scope stays: it is a
    /// place, and a page that left it is outside. So does the place of a draft, where nothing stood, and the bundle of
    /// a question, because the place of the answer follows from it.
    pub fn task(&self, mut task: Task, commit: CommitId) -> Task {
        if self.pages.is_empty() {
            return task;
        }
        let page = |key: &mut Key| self.lead_on(key, commit);
        let link = |link: &mut Dependency| *link = self.link(link);
        for input in &mut task.inputs {
            match input.version {
                Some(version) => input.key = self.at(&input.key, version),
                None => page(&mut input.key),
            }
        }
        task.gives.iter_mut().for_each(|wanted| page(&mut wanted.key));
        task.given.iter_mut().chain(&mut task.locks).for_each(page);
        // Its own page and the one where it stands are pages, and go where people move them. The scope does not.
        task.page.iter_mut().chain(&mut task.own_page).for_each(page);
        let links = task.outputs.iter_mut().chain(&mut task.earlier);
        let links = links.chain(&mut task.tips.used).chain(&mut task.tips.learned);
        links.chain(task.drafts.iter_mut().filter_map(|draft| draft.stands.as_mut())).for_each(link);
        if let Some(order) = &mut task.order {
            link(&mut order.page);
        }
        if let Some(follows) = &mut task.follows {
            page(&mut follows.page);
        }
        if let Some(plan) = &mut task.plan {
            plan.page.iter_mut().for_each(page);
            plan.approved.iter_mut().for_each(|yes| link(&mut yes.page));
        }
        if let Some(planned) = &mut task.planned {
            link(&mut planned.plan);
            planned.places.iter_mut().for_each(page);
        }
        for given in task.tips.given.iter_mut().chain(&mut task.applies) {
            given.key = self.at(&given.key, given.version);
        }
        if let Some(step) = &mut task.step {
            self.step(step, commit);
        }
        if let Some(under) = &mut task.under {
            link(&mut under.page);
            under.answer.iter_mut().flat_map(|answer| &mut answer.rests_on).for_each(link);
        }
        task.locks.sort();
        task.locks.dedup();
        task
    }

    /// The same for a run.
    pub fn run(&self, mut run: Run, commit: CommitId) -> Run {
        run.playbook = self.link(&run.playbook);
        run.page.iter_mut().chain(&mut run.list).for_each(|page| *page = self.link(page));
        run.works_on.values_mut().for_each(|key| self.lead_on(key, commit));
        run
    }

    fn step(&self, step: &mut StepOf, commit: CommitId) {
        step.reads.iter_mut().chain(&mut step.gives).for_each(|key| self.lead_on(key, commit));
        step.earlier.iter_mut().for_each(|link| *link = self.link(link));
        for stays in &mut step.stays {
            stays.key = self.at(&stays.key, stays.version);
        }
    }

    fn at(&self, key: &Key, version: factkeep_contract::Version) -> Key {
        self.link(&Dependency::new(key.clone(), version)).key
    }

    fn lead_on(&self, key: &mut Key, commit: CommitId) {
        if let Some(now) = self.since(key, commit) {
            *key = now.clone();
        }
    }
}
