//! What mandates there are, and what they said.

use std::collections::BTreeMap;
use std::sync::Arc;

use factkeep_contract::{
    Artifact, Dependency, Key, Record, Ruling, State, Status, StoppedBy, Timestamp, Version,
};
use factkeep_core::accepts_at;

use super::following::Signer;
use super::{Index, Ruled, Seen, chain};
use crate::mandates::Given;
use crate::shapes::{AcceptedFact, LeftFact, NeedsYes, Sampled, Wants};

impl Index {
    pub(super) fn take_ruling(&mut self, of: Key, record: &Record) {
        let about = self.names.about(&of, &record.fact.rests_on).map(|about| about.version);
        match Ruling::read(&record.fact) {
            Some(ruling) => self
                .ruled
                .insert(of, Ruled { version: record.version, about, at: record.recorded_at, ruling }),
            None => self.ruled.remove(&of),
        };
    }

    /// Whether a mandate accepted this version and its word counts where it stands. A person can have refused it since.
    /// Whether it has a yes at all, [`Past::has_a_yes`](factkeep_core::Past::has_a_yes) says, from all that was ever said.
    pub(super) fn is_accepted(&self, key: &Key, version: Version) -> bool {
        self.ruling(key, version).is_some_and(|ruling| accepts_at(ruling, key))
    }

    /// What a mandate said about this version, if nothing newer came after that.
    pub fn ruling(&self, key: &Key, version: Version) -> Option<&Ruling> {
        self.ruled.get(key).filter(|ruled| ruled.about == Some(version)).map(|ruled| &ruled.ruling)
    }

    /// The newest versions of a mandate and of the decision about it.
    pub fn mandate_seen(&self, key: &Key) -> Seen {
        self.seen(key)
    }

    /// The mandates that anybody suggested.
    pub fn mandates_suggested(&self) -> impl Iterator<Item = &Key> {
        self.suggested.keys()
    }

    /// The mandates about which something changed since they were read.
    pub fn mandates_to_read(&self) -> Vec<(Key, Seen)> {
        let all = self.mandates_suggested().map(|key| (key.clone(), self.seen(key)));
        let is_lost = |given: &Given| given.says.as_ref().is_err_and(|unread| unread.is_lost);
        all.filter(|(key, seen)| {
            self.mandates
                .get(key)
                .is_none_or(|(then, given)| then != seen || given.as_deref().is_some_and(is_lost))
        })
        .collect()
    }

    pub fn learn_mandate(&mut self, key: Key, seen: Seen, given: Option<Arc<Given>>) {
        self.mandates.insert(key, (seen, given));
    }

    /// Those that a person gave, by name.
    pub fn mandates_given(&self) -> Vec<Arc<Given>> {
        self.mandates.values().filter_map(|(_, given)| given.clone()).collect()
    }

    /// What must be read to learn whether people corrected this version. `None` if that is known.
    pub fn correction_to_read(&self, one: &Dependency) -> Option<Seen> {
        let seen = self.seen(&one.key);
        let is_untouched = seen == (Some(one.version), None);
        // What was corrected once stays so.
        let is_known = self.corrected.get(one).is_some_and(|(then, is_one)| *is_one || *then == seen);
        (!is_untouched && !is_known).then_some(seen)
    }

    pub fn learn_correction(&mut self, one: Dependency, seen: Seen, is_one: bool) {
        self.corrected.insert(one, (seen, is_one));
    }

    pub fn is_corrected(&self, one: &Dependency) -> bool {
        self.corrected.get(one).is_some_and(|(_, is_one)| *is_one)
    }

    /// Every address at which something stands.
    pub fn keys(&self) -> impl Iterator<Item = &Key> {
        self.versions.keys()
    }

    /// Whether this newest version of a mandate waits for a yes, beside the approved one. After a no it does not.
    pub fn mandate_waits(&self, approved: Option<Version>, newest: &Record) -> bool {
        let decision = self.decided.get(&newest.key);
        let is_refused = decision.is_some_and(|one| one.about == Some(newest.version) && !one.approves);
        Some(newest.version) > approved
            && !is_refused
            && !matches!(newest.fact.status, Status::Wrong | Status::Superseded)
            && !Artifact::is_trashed(&newest.fact)
    }

    /// What a person calls it.
    pub fn title_or_name(&self, key: &Key) -> String {
        self.title(key).unwrap_or_else(|| key.as_str().rsplit('/').next().unwrap_or_default().to_owned())
    }

    /// The facts about which this mandate can have said something, in order. Only the newest answers are known here.
    pub fn ever_ruled(&self, mandate: &Key) -> Vec<Key> {
        let can_be = |ruled: &Ruled| ruled.version.0 > 1 || self.is_under(&ruled.ruling, mandate);
        let mut keys: Vec<Key> =
            self.ruled.iter().filter(|(_, ruled)| can_be(ruled)).map(|(key, _)| key.clone()).collect();
        keys.sort();
        keys
    }

    /// Whether this mandate accepted it, alone or together with others.
    fn is_under(&self, ruling: &Ruling, mandate: &Key) -> bool {
        ruling.accepting().any(|one| self.names.link(one).key == *mandate)
    }

    /// The accepted versions that stand there, each with its answer. One that a person refused since is none.
    fn accepted_now(&self) -> impl Iterator<Item = (&Key, Version, &Ruled)> {
        self.ruled.iter().filter_map(|(key, ruled)| {
            let version = ruled.about.filter(|about| self.newest(key) == Some(*about))?;
            let decision = self.decided.get(key).filter(|decision| decision.about == Some(version));
            let is_refused = decision.is_some_and(|decision| !decision.approves);
            (accepts_at(&ruled.ruling, key) && !is_refused).then_some((key, version, ruled))
        })
    }

    pub fn accepted_under(&self, mandate: &Key, since: Option<Timestamp>) -> Vec<AcceptedFact> {
        let is_one = |ruled: &Ruled| {
            self.is_under(&ruled.ruling, mandate) && since.is_none_or(|since| ruled.at >= since)
        };
        let found = self.accepted_now().filter(|(.., ruled)| is_one(ruled));
        found
            .map(|(key, version, ruled)| AcceptedFact {
                what: Dependency::new(key.clone(), version),
                title: self.title_or_name(key),
                at: ruled.at,
                checks: ruled.ruling.checks.clone(),
                moved: None,
            })
            .collect()
    }

    /// Whether this belongs to work in which a person still has to say yes, now or later: a task gives it or gave it, or
    /// whoever writes has claimed one.
    pub fn is_before_a_yes(&self, key: &Key, writer: &str) -> bool {
        let promised = self.promised.get(key).into_iter().flatten();
        let gave = self.made.get(key).map(|(_, task)| task);
        // Also if the time of the claim is over. Else what was written late would count.
        let claimed = self.claimed_by.get(writer).into_iter().flatten().map(|(.., task)| task);
        promised.chain(gave).chain(claimed).any(|task| self.leads_to_a_yes(task))
    }

    /// Whether this task, one whose work asked for it, or one that comes after these, waits for a yes.
    fn leads_to_a_yes(&self, task: &Key) -> bool {
        let next = |task: &Key| {
            let above = self.entry(task).and_then(|entry| entry.parent.as_ref());
            let below = self.below.get(task).into_iter().flatten().map(|(.., below)| below);
            let comes_after =
                |below: &&Key| self.entry(below).is_some_and(|entry| entry.after.contains(task));
            above.into_iter().chain(below.filter(comes_after)).collect()
        };
        let Some((task, _)) = self.tasks.get_key_value(task) else { return false };
        let (later, is_cut) = chain(task, next);
        // What was not followed to its end can hold a yes.
        is_cut || std::iter::once(task).chain(&later).any(|task| self.wants_a_yes(task))
    }

    fn wants_a_yes(&self, task: &Key) -> bool {
        let Some(entry) = self.entry(task) else { return false };
        if matches!(self.signer(task), Some(Signer::Later(_))) {
            // In work that follows a page, the yes is a step of its own.
            return true;
        }
        let asks = entry.needs_yes || entry.step.as_ref().is_some_and(|step| step.needs_yes);
        asks && match entry.state {
            State::Dropped(_) => false,
            State::Done => !self.waits_for_yes(entry).is_empty(),
            _ => true,
        }
    }

    /// What a check, or an earlier yes of a person, stopped, and what nobody has decided since.
    pub fn stopped(&self) -> Vec<NeedsYes> {
        let stopped =
            self.held_changes().filter(|(.., by)| matches!(by, StoppedBy::Check | StoppedBy::Person));
        let one = |(key, ruled, _): (&Key, &Ruled, _)| {
            let draft = self.drafts.get(key)?;
            Some(NeedsYes {
                kind: Wants::Stopped,
                what: Dependency::new(key.clone(), draft.version),
                title: self.title_or_name(key),
                by: draft.by.clone(),
                at: draft.at,
                task: self.maker(key, draft.version).cloned(),
                place: None,
                folder: self.pages.get(key).and_then(|page| self.came_from(page)).cloned(),
                trashed: self.is_trashed(key),
                asks: None,
                why: ruled.ruling.stopped.as_ref().map(|stopped| stopped.why.clone()),
                checks: Vec::new(),
                steps: None,
                questions: None,
            })
        };
        stopped.filter_map(one).collect()
    }

    /// How many wait only because a mandate had no room, was paused, was over or lost who gave it, or because another one was in the way.
    pub fn held_back(&self) -> BTreeMap<Key, usize> {
        let mut counts = BTreeMap::new();
        for (_, ruled, by) in self.held_changes() {
            let is_held = |by| {
                use StoppedBy::{Day, End, Giver, Nested, Pause};
                matches!(by, Day | Pause | End | Giver | Nested)
            };
            if !is_held(by) {
                continue;
            }
            // Each mandate that had no room for it has a line, and it waits in all of them.
            let Ruling { mandate, also, .. } = &ruled.ruling;
            let others = also.iter().filter(|other| is_held(other.stopped.by)).map(|other| &other.mandate);
            for mandate in std::iter::once(mandate).chain(others) {
                *counts.entry(self.names.link(mandate).key).or_default() += 1;
            }
        }
        counts
    }

    /// What waits because of this mandate, for any reason, each with its own one.
    pub fn left_by(&self, mandate: &Key) -> Vec<LeftFact> {
        let one = |(key, ruled, _): (&Key, &Ruled, _)| {
            let Ruling { mandate: first, stopped, also, .. } = &ruled.ruling;
            let others = also.iter().map(|other| (&other.mandate, &other.stopped));
            let mut all = stopped.iter().map(|stopped| (first, stopped)).chain(others);
            let (_, stopped) = all.find(|(by, _)| self.names.link(by).key == *mandate)?;
            Some(LeftFact {
                what: Dependency::new(key.clone(), ruled.about?),
                title: self.title_or_name(key),
                at: ruled.at,
                stopped: stopped.clone(),
                moved: None,
            })
        };
        self.held_changes().filter_map(one).collect()
    }

    /// What a mandate covers and did not accept, and nobody decided about.
    pub(super) fn held_changes(&self) -> impl Iterator<Item = (&Key, &Ruled, StoppedBy)> {
        self.ruled.iter().filter_map(|(key, ruled)| {
            let by = ruled.ruling.stopped.as_ref()?.by;
            let draft = self.drafts.get(key).filter(|draft| ruled.about == Some(draft.version))?;
            (!self.is_decided(key, draft).unwrap_or(false)).then_some((key, ruled, by))
        })
    }

    /// The sample of what was accepted after this moment, each with whether someone looked at it since, and with the others
    /// that accepted it too.
    pub fn sample(&self, after: Timestamp) -> Vec<(Sampled, bool, Vec<Key>)> {
        let one = |(key, ruled): (&Key, &Ruled)| {
            let about = ruled.about.filter(|_| ruled.ruling.sample && accepts_at(&ruled.ruling, key))?;
            let is_decided = self.decided.get(key).is_some_and(|decision| decision.about == Some(about));
            let sampled = Sampled {
                what: Dependency::new(key.clone(), about),
                title: self.title_or_name(key),
                at: ruled.at,
                mandate: self.names.link(&ruled.ruling.mandate).key,
                under: String::new(),
            };
            let around = ruled.ruling.around.iter().map(|one| self.names.link(one).key).collect();
            Some((sampled, is_decided || self.newest(key) != Some(about), around))
        };
        self.ruled.iter().filter(|(_, ruled)| ruled.at > after).filter_map(one).collect()
    }

    /// The pages whose newest version a mandate accepted. They are told in one line, and not one by one.
    pub fn accepted_keys(&self) -> impl Iterator<Item = &Key> {
        self.accepted_now().map(|(key, ..)| key)
    }

    /// The open tasks that were made with this name, the oldest first.
    pub fn named(&self, name: &str) -> Vec<(Key, Timestamp, Option<Key>)> {
        let is_open = |state: &State| !matches!(state, State::Done | State::Dropped(_));
        let ones = self.tasks.iter().filter(|(key, task)| {
            key.as_str().rsplit('/').next().is_some_and(|one| one.starts_with(name)) && is_open(&task.state)
        });
        let mut ones: Vec<_> =
            ones.map(|(key, task)| (key.clone(), task.asked_at, task.agent.clone())).collect();
        ones.sort_by_key(|(_, at, _)| *at);
        ones
    }
}
