//! What kinds of pages do by themselves, once a person said yes.
//!
//! It works like a trigger of a bundle, and with the same brakes: how far each rule is stands in one fact, which is
//! written in the same commit as its tasks. So one case acts once, also with two runners or after a restart, and the key
//! of a task follows from the case and says it a second time.
//!
//! A rule writes tasks and nothing else. It acts with the right of whoever said yes, sees only the pages that they may
//! read, and does nothing for what the work on its own tasks changes.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_app::{
    Yeses, approved_checks, checks_now, has_of_kind, has_what_it_approves, kinds_of_pages, text_of,
    yeses_of_kind,
};
use factkeep_contract::{
    Artifact, At, Collection, CommitId, Dependency, Expected, FactId, Input, Key, KindCheck, Mark, Marks,
    Page, Property, Record, RuleYes, Sentence, Store, StoreError, Task, Then, Timestamp, Version, When, Whom,
    Write, is_type, place_of_views, views_of,
};
use factkeep_core::{
    ApprovedCheck, Field, FieldValue, MOST_DEPTH, MOST_FAILURES, MOST_PER_DAY, Stop, checks_that_count,
    counting, day_of, fields, is_of_a_bundle, kind_rule_day, kind_rule_happens, kind_rule_problem, stop,
    visible,
};
use serde_json::{Value, json};

use crate::Error;
use crate::asking::{Origin, event_reason, is_agent};
use crate::error::Moved;
use crate::index::is_below;
use crate::mandates::name_in_words;
use crate::shapes::{ApproveRule, KindsActed, NeedsYes, NewTask, Role, Wants, Who};
use crate::team::{ROUNDS, Team, is_ours, role};
use crate::triggering::{BEHIND, TOLD, approves, decided};

mod worked;

use worked::Causes;
pub(crate) use worked::Seen as SeenByRules;

/// So many pages are read at once.
const PART: usize = 1_000;
const DAY: i64 = 24 * 60 * 60_000;

/// The views of a kind at each version, the oldest first.
struct Kept {
    kind: Key,
    versions: Vec<(Record, Collection)>,
    /// What people call the kind.
    name: String,
}

impl Kept {
    fn newest(&self) -> Option<&(Record, Collection)> {
        self.versions.last()
    }

    fn at(&self, version: Version) -> Option<&Collection> {
        self.versions.iter().find(|(record, _)| record.version == version).map(|(_, one)| one)
    }

    /// The sentence that counts now, and since when it has counted without a break.
    fn counts(&self, id: &str, mark: &Mark, yes: &RuleYes) -> Option<(&Sentence, Since)> {
        let approved = self.at(mark.approval)?;
        let counted = |now| counting(now, Some(approved)).into_iter().find(|one| one.id == id);
        let sentence = counted(&self.newest()?.1)?;
        let run = self.versions.iter().rev().take_while(|(_, all)| counted(all).is_some());
        let first = run.last().map(|(record, _)| record)?;
        let is_older = first.version <= mark.approval;
        let at = if is_older { yes.at } else { first.recorded_at };
        let after = if is_older { mark.upto } else { first.commit.max(mark.upto) };
        Some((sentence, Since { at: at.max(yes.at), after }))
    }

    /// The version in which this check became what it is now, with all that it asks.
    fn written(&self, id: &str) -> Option<&Record> {
        let now = &self.newest()?.1;
        let is_same = |then: &Collection| checks_that_count(now, Some(then)).iter().any(|one| one.id == id);
        let run = self.versions.iter().rev().take_while(|(_, then)| is_same(then));
        run.last().map(|(record, _)| record)
    }

    /// The checks that wait for a yes, as one line of what waits for a person.
    fn asks(&self, approved: &BTreeMap<String, Collection>) -> Option<NeedsYes> {
        let (newest, now) = self.newest()?;
        let stands = checks_now(now, approved);
        let counts = |check: &KindCheck| {
            let is_it = |one: &ApprovedCheck| match one {
                ApprovedCheck::Holds(held) => held.is_newest && held.check.id == check.id,
                ApprovedCheck::Rests { .. } => false,
            };
            stands.iter().any(is_it)
        };
        let waiting: Vec<&KindCheck> = now.kind.checks.iter().filter(|check| !counts(check)).collect();
        let written: Vec<&Record> = waiting.iter().filter_map(|check| self.written(&check.id)).collect();
        let oldest = written.iter().min_by_key(|record| record.version)?;
        let latest = written.iter().map(|record| record.version).max()?;
        let by = |record: &Record| record.by.agent.clone().or_else(|| record.by.person.clone());
        // Nobody wrote all of them, if two did.
        let is_of_one = written.iter().all(|record| by(record) == by(oldest));
        Some(NeedsYes {
            kind: Wants::Check,
            // Another change of the kind is nothing new to whoever put these aside.
            what: Dependency::new(newest.key.clone(), latest),
            title: self.name.clone(),
            by: by(oldest).filter(|_| is_of_one),
            at: oldest.recorded_at,
            task: None,
            place: None,
            folder: None,
            trashed: false,
            asks: None,
            why: None,
            checks: waiting.iter().map(|check| check.words.clone()).collect(),
            steps: None,
            questions: None,
        })
    }
}

/// Lets those that were left behind go on with what comes after this commit, and with nothing before it.
fn go_on(yeses: &mut Yeses, upto: CommitId, today: &str) {
    for id in std::mem::take(&mut yeses.left) {
        if let Some(mark) = yeses.marks.0.get_mut(&id) {
            mark.upto = upto.max(mark.upto);
            mark.time = Some(today.to_owned());
        }
    }
}

/// From where on something is news to a rule.
#[derive(Clone, Copy)]
struct Since {
    at: Timestamp,
    after: CommitId,
}

impl Since {
    fn is_news(self, record: &Record) -> bool {
        record.commit > self.after && record.recorded_at >= self.at
    }
}

/// A page of the kind that may have news.
struct Seen {
    versions: Vec<Record>,
    fields: Vec<Field>,
}

impl Seen {
    fn newest(&self) -> Option<&Record> {
        self.versions.last()
    }
}

/// Something that a rule waited for.
struct Case {
    record: Record,
    fields: Vec<Field>,
    /// What makes it this case and no other one.
    is: Value,
    origin: Option<Origin>,
    /// What changed a worked-out value. Nothing for a written one: the page itself did.
    causes: Causes,
}

#[derive(Default)]
struct Plan {
    writes: Vec<Write>,
    expected: Vec<Expected>,
    made: Vec<Key>,
    stopped: Vec<Key>,
    quiet: BTreeMap<String, String>,
    /// Something was handled, so it must be remembered.
    moved: bool,
}

/// A rule at work.
struct Works<'a> {
    kept: &'a Kept,
    sentence: &'a Sentence,
    has: &'a [Property],
    giver: Who,
}

impl<S: Store> Team<S> {
    /// Says yes to the rule of a sentence, exactly as it was read. Needs `approve`, and no agent has that.
    pub async fn approve_rule(&self, who: &Who, ask: &ApproveRule) -> Result<(), Error> {
        self.may(who, Role::Approve, "saying yes to what a kind does")?;
        if ask.id.starts_with(Mark::CHECK) {
            let help =
                "this sentence has an id that belongs to a check, so nobody can say yes to it: make it anew";
            return Err(Error::Invalid(help.into()));
        }
        self.say_yes(who, ask, &ask.id, |now| {
            let sentence =
                now.kind.does.iter().find(|one| one.id == ask.id).ok_or_else(|| {
                    Error::Invalid("this kind has no such sentence: look at it again".into())
                })?;
            let Some(rule) = &sentence.rule else {
                let help = "this sentence has no rule yet, so there is nothing to say yes to: ask an agent to make one";
                return Err(Error::Invalid(help.into()));
            };
            kind_rule_problem(rule, &now.properties).map_or(Ok(()), |problem| Err(Error::Invalid(problem)))
        })
        .await
    }

    /// Says yes to a check of a kind, exactly as it was read. From then on every write to a page of this kind is held to it.
    /// Needs `approve`, and no agent has that.
    pub async fn approve_check(&self, who: &Who, ask: &ApproveRule) -> Result<(), Error> {
        self.may(who, Role::Approve, "saying yes to a check of a kind")?;
        self.say_yes(who, ask, &Mark::of_check(&ask.id), |now| {
            let is_there = now.kind.checks.iter().any(|one| one.id == ask.id);
            let help = || Error::Invalid("this kind has no such check: look at it again".into());
            is_there.then_some(()).ok_or_else(help)
        })
        .await
    }

    /// Keeps a yes under this name, if what a person read is still what stands there.
    async fn say_yes(
        &self,
        who: &Who,
        ApproveRule { key: kind, saw, .. }: &ApproveRule,
        id: &str,
        may_have_one: impl Fn(&Collection) -> Result<(), Error>,
    ) -> Result<(), Error> {
        for _ in 0..ROUNDS {
            let kept = self.kind(kind).await?.ok_or_else(|| Error::NotFound(kind.clone()))?;
            let Some((record, now)) = kept.newest() else { return Err(Error::NotFound(kind.clone())) };
            if record.version != *saw {
                let (key, now) = (record.key.clone(), Some(record.version));
                return Err(Error::Conflict(vec![Moved { key, saw: Some(*saw), now }]));
            }
            may_have_one(now)?;
            let at = Marks::key(kind);
            let mut yeses = self.yeses(kind).await?;
            // What stands there already is no news.
            let (_, upto) = self.news(record.commit, |_| false).await?;
            let now = self.now();
            let today = day_of(now);
            go_on(&mut yeses, upto, &today);
            let Yeses { mut marks, version, .. } = yeses;
            let asked = marks.0.get(id).filter(|mark| mark.day == today).map_or(0, |mark| mark.asked);
            let mark = Mark {
                upto,
                time: None,
                day: today,
                asked,
                approval: *saw,
                last: Vec::new(),
                yes: Some(RuleYes { by: who.name.clone(), at: now }),
            };
            marks.0.insert(id.to_owned(), mark);
            // What is gone needs none any more. Its id is never used again.
            marks.0.retain(|id, _| kept.newest().is_some_and(|(_, now)| has_what_it_approves(now, id)));
            let expected = vec![
                Expected { key: record.key.clone(), version: Some(*saw) },
                Expected { key: at.clone(), version },
            ];
            if self.commit(who, vec![Write::new(at, marks.fact())], expected).await?.is_some() {
                return Ok(());
            }
        }
        Err(Error::Busy)
    }

    /// The yes to those rules and checks of a kind that this version of it makes, or makes another one. It goes into the
    /// same commit. Whatever stood there before and waits goes on waiting: the person who says yes now was not asked about
    /// it. `upto` is what they know already.
    pub(crate) async fn yes_to_kind(
        &self,
        who: &Who,
        kind: &Key,
        now: &Collection,
        version: Version,
        upto: CommitId,
    ) -> Result<Option<(Write, Expected)>, Error> {
        let kept = self.kind(kind).await?;
        let before = kept.as_ref().and_then(Kept::newest).map(|(_, before)| before);
        let has = has_of_kind(kind, now.properties.clone());
        let mut ids = Vec::new();
        for one in &now.kind.does {
            let is_same =
                |old: &Sentence| (&old.id, &old.words, &old.rule) == (&one.id, &one.words, &one.rule);
            let was_there = before.is_some_and(|before| before.kind.does.iter().any(is_same));
            let Some(rule) = one.rule.as_ref().filter(|_| !was_there) else { continue };
            if one.id.starts_with(Mark::CHECK) {
                return Err(Error::Invalid(
                    "a sentence has an id that belongs to a check: make it anew".into(),
                ));
            }
            if let Some(problem) = kind_rule_problem(rule, &has) {
                return Err(Error::Invalid(problem));
            }
            ids.push(one.id.clone());
        }
        let is_new = |one: &&KindCheck| before.is_none_or(|before| !before.kind.checks.contains(one));
        ids.extend(now.kind.checks.iter().filter(is_new).map(|one| Mark::of_check(&one.id)));
        if ids.is_empty() {
            return Ok(None);
        }
        let mut yeses = self.yeses(kind).await?;
        let at = self.now();
        let today = day_of(at);
        go_on(&mut yeses, upto, &today);
        let Yeses { mut marks, version: stands, .. } = yeses;
        for id in ids {
            let asked = marks.0.get(&id).filter(|mark| mark.day == today).map_or(0, |mark| mark.asked);
            let yes = Some(RuleYes { by: who.name.clone(), at });
            let mark = Mark {
                upto,
                time: None,
                day: today.clone(),
                asked,
                approval: version,
                last: Vec::new(),
                yes,
            };
            marks.0.insert(id, mark);
        }
        marks.0.retain(|id, _| has_what_it_approves(now, id));
        let key = Marks::key(kind);
        Ok(Some((Write::new(key.clone(), marks.fact()), Expected { key, version: stands })))
    }

    /// The sentences of these kinds whose rule has a yes that counts, by their ids. One that is switched off is among them,
    /// because it goes on without another yes. Beside each stands the last task that it made.
    pub async fn approved_rules(
        &self,
        kinds: &[Key],
    ) -> Result<BTreeMap<Key, BTreeMap<String, Option<Key>>>, Error> {
        let mut all = BTreeMap::new();
        for kind in kinds {
            let marks = self.yeses(kind).await?.marks;
            let Some(kept) = self.kind(kind).await?.filter(|_| !marks.0.is_empty()) else { continue };
            let Some((_, now)) = kept.newest() else { continue };
            let mut now = now.clone();
            now.kind.does.iter_mut().for_each(|one| one.on = true);
            let counts = |id: &String, mark: &Mark| {
                let Some(yes) = &mark.yes else { return false };
                counting(&now, kept.at(mark.approval)).iter().any(|one| one.id == *id)
                    && self.still_approves(&yes.by, yes.at) == Ok(true)
            };
            let ids = marks.0.iter().filter(|(id, mark)| counts(id, mark));
            let ids = ids.map(|(id, mark)| (id.clone(), mark.last.last().cloned()));
            all.insert(kind.clone(), ids.collect());
        }
        Ok(all)
    }

    /// The kinds with checks that wait for a yes, by where they are kept.
    pub(crate) async fn checks_that_ask(&self) -> Result<BTreeMap<Key, NeedsYes>, Error> {
        let kinds: BTreeSet<Key> = self.index().kinds().iter().map(|kind| views_of(Some(kind))).collect();
        let mut all = BTreeMap::new();
        for (at, record) in self.newest(kinds).await? {
            // Few kinds have any, and only for those the versions are read.
            let has_some = Collection::read(&record.fact)
                .and_then(Result::ok)
                .is_some_and(|one| !one.kind.checks.is_empty());
            let Some(kind) = place_of_views(&at).filter(|_| has_some) else { continue };
            let Some(kept) = self.kind(&kind).await? else { continue };
            let asks = kept.asks(&approved_checks(self.store(), &kind).await?);
            all.extend(asks.map(|one| (at, one)));
        }
        Ok(all)
    }

    /// How the approved checks of these kinds stand, as every write asks them.
    pub async fn checks_now(&self, kinds: &[Key]) -> Result<BTreeMap<Key, Vec<ApprovedCheck>>, Error> {
        let mut all = BTreeMap::new();
        for kind in kinds {
            let approved = approved_checks(self.store(), kind).await?;
            let Some(kept) = self.kind(kind).await?.filter(|_| !approved.is_empty()) else { continue };
            let Some((_, now)) = kept.newest() else { continue };
            all.insert(kind.clone(), checks_now(now, &approved));
        }
        Ok(all)
    }

    /// Refuses if someone who may not approve takes away a check that a person approved, or something without which it
    /// cannot be worked out. A changed one goes on as it was approved, so anybody who may write may change it. Gives what
    /// the commit must expect, so that no yes comes in between.
    pub(crate) async fn checks_stay(&self, who: &Who, writes: &[Write]) -> Result<Vec<Expected>, Error> {
        // An agent changes no check at all, whoever approved it.
        if role(who) >= Role::Approve || is_agent(who) {
            return Ok(Vec::new());
        }
        // What moves says the same as before, and only a person who may approve moves a kind.
        let here = writes.iter().filter(|write| write.from.is_none());
        let kinds = here.filter_map(|write| {
            let views = place_of_views(&write.key).filter(is_type);
            Some((views.or_else(|| Some(write.key.clone()).filter(is_type))?, write))
        });
        let mut expected = BTreeMap::new();
        for (kind, write) in kinds {
            let before =
                self.checks_now(std::slice::from_ref(&kind)).await?.remove(&kind).unwrap_or_default();
            let at = Marks::key(&kind);
            let now = self.newest([at.clone(), write.key.clone()].into()).await?;
            expected.extend([at, write.key.clone()].map(|key| {
                let version = now.get(&key).map(|record| record.version);
                (key, version)
            }));
            if before.is_empty() {
                continue;
            }
            let approved = approved_checks(self.store(), &kind).await?;
            let after = if write.key == kind {
                // Without its page there is no kind, and nothing holds its pages.
                let is_page = matches!(Artifact::read(&write.fact), Some(Ok(page)) if !page.trashed);
                if is_page { before.clone() } else { Vec::new() }
            } else {
                let after = Collection::read(&write.fact).and_then(Result::ok).map(|mut after| {
                    after.properties = has_of_kind(&kind, after.properties);
                    checks_now(&after, &approved)
                });
                after.unwrap_or_default()
            };
            // One that rests may stay so. Whoever puts back what it asks finds it again.
            let stays = |one: &ApprovedCheck| {
                let mut same = after.iter().filter(|other| other.check().id == one.check().id);
                let rests = |one: &ApprovedCheck| matches!(one, ApprovedCheck::Rests { .. });
                same.any(|other| rests(one) || !rests(other))
            };
            if let Some(gone) = before.iter().find(|one| !stays(one)) {
                return Err(StoreError::NotAllowed(format!(
                    "a person approved the check “{}”, and this would switch it off: only a person who may approve does \
                     that. Ask one, or change the check instead: the approved one goes on until the new one has a yes",
                    visible(&gone.check().words)
                ))
                .into());
            }
        }
        Ok(expected.into_iter().map(|(key, version)| Expected { key, version }).collect())
    }

    /// Does what the rules of all kinds do, for all that happened since the last time.
    ///
    /// The program that keeps a space calls it. It writes with the name and the right of whoever said yes to each rule, and
    /// never two of them in one commit.
    pub async fn act_for_kinds(&self) -> Result<KindsActed, Error> {
        let mut done = KindsActed::default();
        self.refresh().await?;
        let mut kinds = BTreeSet::new();
        for key in self.all_below(Marks::SCOPE).await? {
            let kind = key.as_str().strip_prefix(Marks::SCOPE);
            let kind = kind.and_then(|key| Key::parse(key.trim_start_matches('/')).ok());
            let Some(kind) = kind.filter(is_type) else { continue };
            let went = self.index().names.all_that_left(&views_of(Some(&kind)));
            kinds.extend(went.iter().filter_map(place_of_views));
            kinds.insert(kind);
        }
        for kind in kinds {
            if !is_type(&kind) {
                for id in self.yeses(&kind).await?.marks.0.into_keys() {
                    let why = format!(
                        "its page is at `{kind}` now, and a kind stands right below `types`: move it back there"
                    );
                    done.quiet.insert(format!("{kind} {id}"), why);
                }
                continue;
            }
            self.take_up(&kind).await?;
            for giver in self.givers(&kind).await? {
                let plan = self.act_for(&kind, &giver).await?;
                done.made.extend(plan.made);
                done.stopped.extend(plan.stopped);
                done.quiet.extend(plan.quiet);
            }
        }
        Ok(done)
    }

    /// Who said yes to a rule of this kind.
    async fn givers(&self, kind: &Key) -> Result<BTreeSet<Key>, Error> {
        let marks = self.yeses(kind).await?.marks;
        Ok(marks.0.into_values().filter_map(|mark| Some(mark.yes?.by)).collect())
    }

    /// What people said yes to in the kind that stands here now.
    async fn yeses(&self, kind: &Key) -> Result<Yeses, Error> {
        Ok(yeses_of_kind(self.store(), kind).await?)
    }

    /// Whether this page was a kind with approved rules, and stands where no kind can be. Then the rules do nothing until it
    /// comes back.
    pub async fn rules_rest(&self, page: &Key) -> Result<bool, Error> {
        if is_type(page) {
            return Ok(false);
        }
        self.refresh().await?;
        // Almost no page ever was a kind, and this needs no look into the store.
        let was_a_kind = self.index().names.page(&views_of(Some(page))).is_some_and(|views| {
            views.addresses.iter().filter_map(|left| place_of_views(&left.key)).any(|place| is_type(&place))
        });
        Ok(was_a_kind && self.yeses(page).await?.marks.0.values().any(|mark| mark.yes.is_some()))
    }

    /// What people said yes to in the kinds that these writes move, for their new addresses. It goes into the same commit,
    /// so nothing that happens after it is missed.
    pub(crate) async fn yes_along(&self, writes: &[Write]) -> Result<(Vec<Write>, Vec<Expected>), Error> {
        let (mut along, mut unmoved) = (Vec::new(), BTreeMap::new());
        for write in writes {
            let from = write.from.as_ref().and_then(place_of_views);
            let to = place_of_views(&write.key).filter(is_type);
            let Some((from, to)) = from.zip(to) else { continue };
            let mut yeses = self.yeses(&from).await?;
            if yeses.marks.0.is_empty() {
                continue;
            }
            if !yeses.left.is_empty() {
                let (upto, today) = (self.last_commit(&yeses.marks).await?, day_of(self.now()));
                go_on(&mut yeses, upto, &today);
            }
            let at = Marks::key(&to);
            let there = self.newest([at.clone()].into()).await?.remove(&at).map(|one| one.version);
            unmoved.insert(Marks::key(&from), yeses.version);
            unmoved.insert(at.clone(), there);
            along.push(Write::new(at, yeses.marks.fact()));
        }
        let unmoved = unmoved.into_iter().map(|(key, version)| Expected { key, version });
        Ok((along, unmoved.collect()))
    }

    /// Takes up what people said yes to before the kind came here, if the move itself did not bring it, as in 0.2.
    ///
    /// Nobody did anything by it since, and nobody was told. So it goes on with what happens from now on: else a person
    /// would get a heap of tasks about days that are long over.
    async fn take_up(&self, kind: &Key) -> Result<(), Error> {
        for _ in 0..ROUNDS {
            let mut yeses = self.yeses(kind).await?;
            let by = yeses.left.iter().find_map(|id| Some(yeses.marks.0.get(id)?.yes.as_ref()?.by.clone()));
            let Some(by) = by else { return Ok(()) };
            let upto = self.last_commit(&yeses.marks).await?;
            go_on(&mut yeses, upto, &day_of(self.now()));
            let at = Marks::key(kind);
            let expected = vec![Expected { key: at.clone(), version: yeses.version }];
            let writes = vec![Write::new(at, yeses.marks.fact())];
            if self.commit(&as_giver(&by, "the rules of a kind"), writes, expected).await?.is_some() {
                return Ok(());
            }
        }
        Err(Error::Busy)
    }

    /// The newest commit there is.
    async fn last_commit(&self, marks: &Marks) -> Result<CommitId, Error> {
        let known = marks.0.values().map(|mark| mark.upto).max().unwrap_or(CommitId(0));
        Ok(self.news(known, |_| false).await?.1)
    }

    async fn act_for(&self, kind: &Key, giver: &Key) -> Result<Plan, Error> {
        let who = as_giver(giver, "the rules of a kind");
        for _ in 0..ROUNDS {
            let mut plan = self.plan_for(kind, giver).await?;
            if !plan.moved {
                return Ok(plan);
            }
            let (writes, expected) = (std::mem::take(&mut plan.writes), std::mem::take(&mut plan.expected));
            if self.commit(&who, writes, expected).await?.is_some() {
                return Ok(plan);
            }
        }
        Err(Error::Busy)
    }

    async fn plan_for(&self, kind: &Key, giver: &Key) -> Result<Plan, Error> {
        let mut plan = Plan::default();
        let at = Marks::key(kind);
        let Yeses { mut marks, version, .. } = self.yeses(kind).await?;
        let Some(kept) = self.kind(kind).await? else { return Ok(plan) };
        let Some((views, now)) = kept.newest() else { return Ok(plan) };
        let mut rules = Vec::new();
        for (id, mark) in &marks.0 {
            let Some(yes) = mark.yes.as_ref().filter(|yes| yes.by == *giver) else { continue };
            let Some((sentence, since)) = kept.counts(id, mark, yes) else { continue };
            let why = match self.still_approves(&yes.by, yes.at) {
                Ok(true) => None,
                Ok(false) => Some("may no longer approve here, or could not for a time since".to_owned()),
                Err(why) => Some(format!("may approve here or not, and nobody can tell now: {why}")),
            };
            if let Some(why) = why {
                let says = format!("{}, who said yes to it, {why}", name_in_words(&yes.by));
                plan.quiet.insert(format!("{kind} {id}"), says);
                continue;
            }
            rules.push((id.clone(), sentence, since, yes.by.clone()));
        }
        if rules.is_empty() {
            return Ok(plan);
        }
        let today = day_of(self.now());
        let is_worked_out = |rule: &Sentence| {
            let of = when(rule).map(property_of).unwrap_or_default();
            now.properties.iter().any(|one| one.id == of && !one.removed && one.is_worked_out())
        };
        // Written values are read from the pages that changed. All others need more: see `worked_cases`.
        let is_written = rules.iter().any(|(_, rule, ..)| !is_worked_out(rule));
        let waits_for_a_day =
            |rule: &Sentence| matches!(when(rule), Some(When::Before { .. } | When::Quiet { .. }));
        let looks_at_all = rules.iter().any(|(id, rule, ..)| {
            waits_for_a_day(rule) && !is_worked_out(rule) && marks.0[id].time.as_ref() != Some(&today)
        });
        let since = rules.iter().map(|(_, _, since, _)| since.after).min().unwrap_or(views.commit);
        let is_about_yes = rules.iter().any(|(_, rule, ..)| matches!(when(rule), Some(When::Approved)));
        let is_wanted = |record: &Record| {
            is_written && may_be_of_a_kind(&record.key)
                || is_about_yes && decided(&record.key).is_some_and(|key| may_be_of_a_kind(&key))
        };
        let (news, upto) = self.news(since, is_wanted).await?;
        // After the news, so that every task is known that made some of them.
        self.refresh().await?;
        let mut wanted: BTreeSet<Key> = BTreeSet::new();
        for record in &news {
            wanted.insert(decided(&record.key).unwrap_or_else(|| record.key.clone()));
        }
        if looks_at_all {
            wanted.extend(self.all_below("").await?.into_iter().filter(may_be_of_a_kind));
        }
        let pages = self.pages_of(kind, wanted).await?;
        for (id, sentence, since, by) in rules {
            let giver = as_giver(&by, &format!("rule {id}"));
            let works = Works { kept: &kept, sentence, has: &now.properties, giver };
            let Some(mark) = marks.0.get_mut(&id) else { continue };
            if mark.day != today {
                (mark.day, mark.asked) = (today.clone(), 0);
            }
            let (cases, upto) = if is_worked_out(sentence) {
                let found = self.worked_cases(&works, mark, since, upto, &today).await?;
                plan.moved |= found.is_worth_a_commit;
                (found.cases, found.upto)
            } else {
                (self.cases(&works, mark, since, &pages, &news, &today).await?, upto)
            };
            self.act_on(&works, mark, cases, &mut plan).await?;
            if waits_for_a_day(sentence) && mark.time.as_ref() != Some(&today) {
                mark.time = Some(today.clone());
                plan.moved = true;
            }
            plan.moved |= upto.0.saturating_sub(mark.upto.0) > BEHIND;
            mark.upto = upto.max(mark.upto);
        }
        if plan.moved {
            plan.expected.push(Expected { key: at.clone(), version });
            plan.expected.push(Expected { key: views.key.clone(), version: Some(views.version) });
            plan.writes.push(Write::new(at, marks.fact()));
        }
        Ok(plan)
    }

    /// What happened that this rule waits for, the oldest first.
    async fn cases(
        &self,
        works: &Works<'_>,
        mark: &Mark,
        since: Since,
        pages: &BTreeMap<Key, Seen>,
        news: &[Record],
        today: &str,
    ) -> Result<Vec<Case>, Error> {
        let Some(when) = when(works.sentence) else { return Ok(Vec::new()) };
        let mut cases = Vec::new();
        for seen in pages.values() {
            let Some(newest) = seen.newest() else { continue };
            // They hear of no page that they may not read.
            if !newest.id.as_ref().is_some_and(|id| self.reads_page(&works.giver, id)) {
                continue;
            }
            match when {
                When::Becomes { .. } | When::Changes { .. } => {
                    let texts: Vec<Vec<Field>> = seen.versions.iter().map(fields_of).collect();
                    for (at, record) in seen.versions.iter().enumerate().filter(|(_, one)| since.is_news(one))
                    {
                        let before = at.checked_sub(1).map(|at| &texts[at][..]).unwrap_or_default();
                        if !kind_rule_happens(when, works.has, before, &texts[at]) {
                            continue;
                        }
                        let Some(origin) = self.led_by(record).await? else { continue };
                        let is = json!(record.version);
                        cases.push(Case {
                            record: record.clone(),
                            fields: texts[at].clone(),
                            is,
                            origin,
                            causes: Causes::default(),
                        });
                    }
                }
                When::Approved => {
                    let yes = news.iter().filter(|said| since.is_news(said)).filter_map(|said| {
                        let (key, version) = approves(said, &self.index().names)?;
                        (key == newest.key).then_some(version)
                    });
                    for version in yes.collect::<Vec<_>>() {
                        let Some(record) = seen.versions.iter().find(|one| one.version == version) else {
                            continue;
                        };
                        let is = json!(["yes", version]);
                        // A person decided it, so no chain goes on by itself.
                        cases.push(Case {
                            record: record.clone(),
                            fields: fields_of(record),
                            is,
                            origin: None,
                            causes: Causes::default(),
                        });
                    }
                }
                When::Before { .. } | When::Quiet { .. } => {
                    let day = |record: &Record, fields: &[Field]| {
                        kind_rule_day(when, works.has, fields, record.recorded_at)
                    };
                    let Some(due) = day(newest, &seen.fields).filter(|due| due.as_str() <= today) else {
                        continue;
                    };
                    let comes_now = due > last_day(mark, since);
                    // Somebody wrote a day whose time to tell is over, and that is still ahead.
                    let is_near = || {
                        let was = seen.versions.iter().rev().find(|one| !since.is_news(one));
                        let is_new = seen.versions.iter().any(|one| since.is_news(one))
                            && was.and_then(|was| day(was, &fields_of(was))).as_ref() != Some(&due);
                        let ends = When::Before { property: property_of(when).into(), days: 0 };
                        let end = kind_rule_day(&ends, works.has, &seen.fields, newest.recorded_at);
                        is_new && end.is_some_and(|end| end.as_str() >= today)
                    };
                    if comes_now || is_near() {
                        let is = json!(["day", due]);
                        cases.push(Case {
                            record: newest.clone(),
                            fields: seen.fields.clone(),
                            is,
                            origin: None,
                            causes: Causes::default(),
                        });
                    }
                }
            }
        }
        cases.sort_by_key(|case| case.record.commit);
        Ok(cases)
    }

    /// What a case comes from, or nothing if it comes from the work on a task that a rule of a kind made, this one or another.
    /// So no rule sets off a rule, and two of them never go in a circle.
    async fn led_by(&self, record: &Record) -> Result<Option<Option<Origin>>, Error> {
        let (makers, depth, known) = {
            let index = self.index();
            let makers: Vec<Key> = index.makers(record).into_iter().cloned().collect();
            let depth = makers.iter().filter_map(|task| index.depth(task)).max();
            (makers, depth, index.maker(&record.key, record.version).cloned())
        };
        let by_a_rule = format!("{},", event_reason(&json!(["kind"])).trim_end_matches(']'));
        let mut above: BTreeSet<Key> = makers.into_iter().collect();
        for _ in 0..=MOST_DEPTH {
            if above.is_empty() {
                break;
            }
            let tasks = self.newest(std::mem::take(&mut above)).await?;
            for task in tasks.values().filter_map(|task| Task::read(&task.fact)) {
                if task.reason.is_some_and(|why| why.starts_with(&by_a_rule)) {
                    return Ok(None);
                }
                above.extend(task.parent);
            }
        }
        Ok(Some(depth.map(|depth| Origin { key: known, depth, asked: 0, step: None, planned: None })))
    }

    /// Makes a task for each case, until the rule must stop.
    async fn act_on(
        &self,
        works: &Works<'_>,
        mark: &mut Mark,
        cases: Vec<Case>,
        plan: &mut Plan,
    ) -> Result<(), Error> {
        if cases.is_empty() {
            return Ok(());
        }
        let (ended, why) = self.ended(mark).await?;
        for case in cases {
            plan.moved = true;
            let above = case.origin.as_ref().map(|origin| origin.depth);
            if let Some(stopped) = stop(&ended, mark.asked, None, above) {
                self.tell_stop(works, mark, stopped, &why, plan).await?;
                if stopped == Stop::Depth {
                    continue;
                }
                // The same holds for all that came after it.
                break;
            }
            let new = self.task_for(works, &case);
            let making = self.make_from(&works.giver, &[new], case.origin, None).await?;
            let Some(task) = making.keys.last().filter(|key| !making.known.contains(key)) else { continue };
            // Two writes on one day can mean the same.
            if plan.made.contains(task) {
                continue;
            }
            mark.asked += 1;
            mark.last.push(task.clone());
            plan.made.push(task.clone());
            plan.writes.extend(making.writes);
            plan.expected.extend(making.expected);
        }
        Ok(())
    }

    fn task_for(&self, works: &Works<'_>, case: &Case) -> NewTask {
        let may_read = |who: &Key, id: &FactId| {
            let who = Who {
                name: who.clone(),
                role: Role::Read,
                instance: String::new(),
                chosen: true,
                model: None,
            };
            self.reads_page(&who, id)
        };
        let reads = |who: &Key| case.record.id.as_ref().is_some_and(|id| may_read(who, id));
        let named = |whom: &Whom| match whom {
            Whom::Is(key) => Some(key.clone()),
            Whom::Property(id) => {
                let has = works.has.iter().find(|one| one.id == *id && !one.removed)?;
                let held = case.fields.iter().find(|one| has.has(&one.name)).map(|one| &one.held)?;
                let word = match held {
                    FieldValue::One(word) => word,
                    FieldValue::Many(words) => words.first()?,
                    FieldValue::Nothing | FieldValue::AsIs(_) => return None,
                };
                let word = word.trim().trim_start_matches("[[").trim_end_matches("]]");
                Key::parse(word).ok().filter(|key| is_below(key, "people") || is_below(key, "agents"))
            }
        };
        let (words, agent, is_told) = match works.sentence.rule.as_ref().map(|rule| &rule.then) {
            Some(Then::Task { words, whom }) => {
                (words.trim(), whom.as_ref().and_then(named).filter(reads), false)
            }
            Some(Then::Tell { words, whom }) => {
                // Nobody stands there, or they may not read the page: then whoever said yes hears of it.
                let whom = named(whom).filter(reads).unwrap_or_else(|| works.giver.name.clone());
                (words.trim(), Some(whom), true)
            }
            None => ("", None, false),
        };
        let ends = if is_told { "It only tells you: move it to done when you have read it.\n\n" } else { "" };
        let from = quoted(&format!("{}: {}", works.kept.name, works.sentence.words));
        let page = Input { key: case.record.key.clone(), version: Some(case.record.version), newest: false };
        // Whoever gets the task may read less than whoever said yes.
        let named =
            case.causes.named.iter().filter(|one| agent.as_ref().is_none_or(|who| may_read(who, &one.id)));
        let named: Vec<&worked::Cause> = named.collect();
        let others = named.iter().filter(|one| one.is_page && one.key != page.key);
        let others =
            others.map(|one| Input { key: one.key.clone(), version: Some(one.version), newest: false });
        let inputs = std::iter::once(page.clone()).chain(others).collect();
        let changes: Vec<_> =
            named.iter().map(|one| format!("version {} of `{}`", one.version.0, one.key)).collect();
        let why = match (&changes[..], case.causes.of_many) {
            ([], 0) => String::new(),
            ([], many) => format!("{many} changes came together, and at least one of them did it.\n\n"),
            ([one], _) => format!("This change did it: {one}.\n\n"),
            (all, _) => format!("These changes did it: {}.\n\n", all.join(", ")),
        };
        NewTask {
            name: "rule".into(),
            title: words.to_owned(),
            goal: format!("{words}\n\n{ends}{why}It comes from what the kind of the page says:\n\n{from}"),
            agent,
            page: Some(case.record.key.clone()),
            inputs,
            reason: Some(works.reason(&json!([case.record.id, case.is]))),
            ..empty()
        }
    }

    /// Leaves one task that says to whoever said yes why their rule stopped. For each stop there is one.
    async fn tell_stop(
        &self,
        works: &Works<'_>,
        mark: &Mark,
        stopped: Stop,
        why: &str,
        plan: &mut Plan,
    ) -> Result<(), Error> {
        let (of, words) = match stopped {
            Stop::Failures => {
                let of = mark.yes.as_ref().map(|yes| yes.at.to_string());
                (
                    json!(["failures", of]),
                    format!(
                        "its last {MOST_FAILURES} tasks were dropped. It does nothing more until you say yes again"
                    ),
                )
            }
            Stop::Day => (
                json!(["day", mark.day]),
                format!(
                    "it made {MOST_PER_DAY} tasks on {}, and no rule makes more on one day. It goes on with what happens on \
                 the next",
                    mark.day
                ),
            ),
            Stop::Depth => (
                json!(["depth", mark.day]),
                format!(
                    "tasks led to each other {MOST_DEPTH} deep, so it made no other one. See whether two rules start each other"
                ),
            ),
        };
        let last = match stopped {
            Stop::Failures => {
                format!("\n\nThe last time:\n\n{}", quoted(&why.chars().take(TOLD).collect::<String>()))
            }
            Stop::Day | Stop::Depth => String::new(),
        };
        let new = NewTask {
            name: "rule-stopped".into(),
            title: "A rule stopped".into(),
            goal: format!(
                "A rule of a kind stopped: {words}. This only tells you: move it to done when you have read it.\n\n\
                 What the kind says:\n\n{}{last}",
                quoted(&format!("{}: {}", works.kept.name, works.sentence.words)),
            ),
            agent: Some(works.giver.name.clone()),
            reason: Some(works.reason(&of)),
            ..empty()
        };
        let mut making = self.make_from(&works.giver, &[new], None, None).await?;
        if !making.writes.is_empty() && !plan.stopped.contains(&making.keys[0]) {
            plan.stopped.append(&mut making.keys);
            plan.writes.append(&mut making.writes);
            plan.expected.append(&mut making.expected);
        }
        Ok(())
    }

    /// A kind with all that it has, or nothing if nobody made anything of it.
    async fn kind(&self, kind: &Key) -> Result<Option<Kept>, Error> {
        if !is_type(kind) {
            return Ok(None);
        }
        let views = views_of(Some(kind));
        let mut histories = self.history(&[views, kind.clone()]).await?;
        let page = histories.pop().unwrap_or_default().pop();
        let page = page.and_then(|page| factkeep_contract::Artifact::read(&page.fact)?.ok());
        if page.as_ref().is_some_and(|page| page.trashed) {
            return Ok(None);
        }
        let name = page.map_or_else(
            || kind.as_str().rsplit('/').next().unwrap_or_default().to_owned(),
            |page| page.title,
        );
        let versions = histories.pop().unwrap_or_default().into_iter().filter_map(|record| {
            let mut all = Collection::read(&record.fact)?.ok()?;
            all.properties = has_of_kind(kind, all.properties);
            Some((record, all))
        });
        Ok(Some(Kept { kind: kind.clone(), versions: versions.collect(), name }))
    }

    /// Those of these pages that are of this kind, with all their versions. What is in the trash is none.
    async fn pages_of(&self, kind: &Key, keys: BTreeSet<Key>) -> Result<BTreeMap<Key, Seen>, Error> {
        let keys: Vec<Key> = keys.into_iter().collect();
        let mut found = BTreeMap::new();
        for part in keys.chunks(PART) {
            let known = self.newest(part.iter().cloned().collect()).await?;
            let pages: Vec<(Key, Vec<Field>)> = known
                .into_iter()
                .filter_map(|(key, record)| Some((key, fields(text_of(&record.fact)?))))
                .collect();
            let of = kinds_of_pages(self.store(), pages.clone()).await?;
            let own = pages.into_iter().zip(of).filter(|(_, of)| of.as_ref() == Some(kind));
            let (own, fields): (Vec<Key>, Vec<Vec<Field>>) = own.map(|(page, _)| page).unzip();
            let histories = self.history(&own).await?;
            for ((key, versions), fields) in own.into_iter().zip(histories).zip(fields) {
                found.insert(key, Seen { versions, fields });
            }
        }
        Ok(found)
    }

    /// The keys of everything below this place, or of everything there is.
    pub(crate) async fn all_below(&self, place: &str) -> Result<Vec<Key>, Error> {
        let scope = Key::parse(place).ok();
        let (mut all, mut after) = (Vec::new(), None);
        loop {
            let page = Page { after, limit: PART, which: factkeep_contract::Which::default() };
            let keys = self.store().scan(scope.as_ref(), page, At::Latest).await?;
            let is_last = keys.len() < PART;
            after = keys.last().cloned();
            all.extend(keys);
            if is_last {
                return Ok(all);
            }
        }
    }
}

impl Works<'_> {
    /// Why a task is there. The same case never makes a second one.
    fn reason(&self, case: &Value) -> String {
        event_reason(&json!(["kind", self.kept.kind, self.sentence.id, case]))
    }
}

/// Words that nobody approved, or that others wrote, as one quoted line. So none of them can pass for the task itself.
fn quoted(words: &str) -> String {
    format!("> {}", words.split_whitespace().map(visible).collect::<Vec<_>>().join(" "))
}

/// Whoever said yes, with the right that this needed.
fn as_giver(name: &Key, instance: &str) -> Who {
    Who { name: name.clone(), role: Role::Approve, instance: instance.into(), chosen: true, model: None }
}

fn empty() -> NewTask {
    NewTask {
        name: String::new(),
        title: String::new(),
        goal: String::new(),
        agent: None,
        page: None,
        until: None,
        after: Vec::new(),
        inputs: Vec::new(),
        scope: None,
        locks: Vec::new(),
        needs_tip: false,
        needs_yes: false,
        gives: Vec::new(),
        reason: None,
    }
}

/// The last day of which this rule told everything. The day of the yes itself still counts.
fn last_day(mark: &Mark, since: Since) -> String {
    let before_the_yes = day_of(before(since.at));
    mark.time.clone().map_or(before_the_yes.clone(), |last| last.max(before_the_yes))
}

fn when(sentence: &Sentence) -> Option<&When> {
    sentence.rule.as_ref().map(|rule| &rule.when)
}

fn property_of(when: &When) -> &str {
    match when {
        When::Becomes { property, .. } | When::Changes { property } | When::Before { property, .. } => {
            property
        }
        When::Approved | When::Quiet { .. } => "",
    }
}

/// Whether a page can stand here that has a kind. What stands below a kind is about the kind itself.
fn may_be_of_a_kind(key: &Key) -> bool {
    !is_ours(key) && !is_of_a_bundle(key) && !is_below(key, "types")
}

fn fields_of(record: &Record) -> Vec<Field> {
    text_of(&record.fact).map(fields).unwrap_or_default()
}

/// The same time on the day before.
fn before(moment: Timestamp) -> Timestamp {
    Timestamp::from_millis(moment.as_millis() - DAY).unwrap_or(moment)
}
