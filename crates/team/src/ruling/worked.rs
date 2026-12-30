//! Rules that wait for a value that is worked out, such as a sum over other pages.
//!
//! No such value is ever kept. The marks of the rules only say up to which commit each of them looked, and the values of
//! then and of now are worked out anew, both with the rights that whoever said yes has at this moment. So nothing of what
//! they may not read comes through, and a right that comes or goes is no change.
//!
//! What a rule sees goes commit by commit, as with a written value. If too many came together, some of them count as one.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use factkeep_contract::{
    Address, Artifact, At, Collection, CommitId, FactId, Key, Mark, Property, Record, Store, Timestamp,
    Version, When, is_views,
};
use factkeep_core::{Field, KnownPage, KnownPages, as_if_written, kind_rule_day, kind_rule_happens};
use serde_json::json;

use super::{Case, PART, Since, Works, last_day, property_of, when};
use crate::Error;
use crate::asking::Origin;
use crate::team::{Team, is_ours};

/// Into so many steps the commits of one look are put, or twice as many if the work of rules lies between them. For each,
/// all values of the kind are worked out once.
const MOST_STEPS: usize = 20;
/// Of so many pages that changed in one commit it is found out whether a value can come from them.
const MOST_FOLLOWED: usize = 50;
/// So many changes are named in a task.
const MOST_NAMED: usize = 3;

/// The pages of the space as the rules saw them last, for everybody alike. It holds what pages say and nothing that is
/// worked out, because that is different for each reader.
#[derive(Default)]
pub(crate) struct Seen {
    upto: CommitId,
    there: BTreeMap<FactId, There>,
    /// Up to where a rule looked and saw nothing. That is not worth a commit, and after a restart it looks again.
    pub(super) quiet: BTreeMap<(Key, String), CommitId>,
}

/// One fact at one moment.
#[derive(Clone)]
struct There {
    key: Key,
    /// The commit that changed or moved it last.
    touched: CommitId,
    version: Version,
    says: Says,
}

#[derive(Clone)]
enum Says {
    Page(Arc<KnownPage>),
    /// What stands beside a place.
    Views(Arc<Collection>),
    /// Nothing that a value can be worked out from.
    Nothing,
}

impl There {
    /// A version of a fact while it stood here, with the addresses that it had left by then.
    fn read(record: &Record, key: Key, left: &[Address], touched: CommitId) -> Self {
        let says = if is_views(&key) {
            let views = Collection::read(&record.fact).and_then(Result::ok);
            views.map_or(Says::Nothing, |views| Says::Views(Arc::new(views)))
        } else {
            let left = left.iter().map(|left| (left.key.clone(), left.version)).collect();
            let page = KnownPage::read(record, key.clone(), left);
            page.map_or(Says::Nothing, |page| Says::Page(Arc::new(page)))
        };
        Self { key, touched, version: record.version, says }
    }

    /// The same fact at an earlier moment, given all its versions. Nothing if it was not there yet.
    fn at(versions: &[Record], moment: CommitId) -> Option<Self> {
        let newest = versions.last()?;
        let record = versions.iter().rev().find(|one| one.commit <= moment)?;
        let gone = newest.addresses.iter().take_while(|left| left.commit <= moment).count();
        let (left, later) = newest.addresses.split_at(gone);
        let key = later.first().map_or_else(|| newest.now().clone(), |later| later.key.clone());
        Some(Self::read(record, key, left, moment))
    }

    fn says_the_same(&self, other: &Self) -> bool {
        match (&self.says, &other.says) {
            (Says::Page(one), Says::Page(other)) => one.says_the_same(other),
            (Says::Views(one), Says::Views(two)) => self.key == other.key && one == two,
            (Says::Nothing, Says::Nothing) => true,
            _ => false,
        }
    }

    fn put(&self, all: &mut KnownPages) {
        match &self.says {
            Says::Page(page) => all.put(Arc::clone(page)),
            Says::Views(views) => all.put_beside(self.key.clone(), Some(Arc::clone(views))),
            Says::Nothing => {}
        }
    }

    fn take(&self, all: &mut KnownPages) {
        match &self.says {
            Says::Page(page) => all.take(page),
            Says::Views(_) => all.put_beside(self.key.clone(), None),
            Says::Nothing => {}
        }
    }
}

impl Seen {
    fn take_in(&mut self, record: &Record) {
        let key = record.now();
        let Some(id) = record.id.clone().filter(|_| !is_ours(key)) else { return };
        self.there.insert(id, There::read(record, key.clone(), &record.addresses, record.touched()));
    }
}

/// What one commit did to one fact.
struct Change {
    id: FactId,
    before: Option<There>,
    after: Option<There>,
    /// What it comes from, or nothing if it comes from the work on a task of a rule. See `led_by`.
    origin: Option<Option<Origin>>,
}

/// Changes that a rule sees as one: those of a commit, or of several one after the other.
struct Step {
    upto: CommitId,
    commits: usize,
    changes: Vec<Change>,
    origin: Option<Option<Origin>>,
}

/// A page that changed, and with it a value of another page or its own.
pub(super) struct Cause {
    pub id: FactId,
    /// Where it stands now.
    pub key: Key,
    pub version: Version,
    /// Whether an agent can read it as a page.
    pub is_page: bool,
}

/// What made a worked-out value what it is.
#[derive(Default)]
pub(super) struct Causes {
    pub named: Vec<Cause>,
    /// If they are too many to name, so many changes came together.
    pub of_many: usize,
}

/// What a rule found.
pub(super) struct Found {
    pub cases: Vec<Case>,
    /// Up to where it looked.
    pub upto: CommitId,
    /// Whether this look must be remembered, also after a restart.
    pub is_worth_a_commit: bool,
}

/// The pages of a kind, with their fields as if everything were written.
type Values = BTreeMap<FactId, (Arc<KnownPage>, Vec<Field>)>;

impl<S: Store> Team<S> {
    /// What happened to a worked-out value that this rule waits for, the oldest first.
    pub(super) async fn worked_cases(
        &self,
        works: &Works<'_>,
        mark: &Mark,
        since: Since,
        upto: CommitId,
        today: &str,
    ) -> Result<Found, Error> {
        let mut seen = self.seen.lock().await;
        self.look_around(&mut seen).await?;
        let rule = (works.kept.kind.clone(), works.sentence.id.clone());
        let after = seen.quiet.get(&rule).map_or(since.after, |quiet| since.after.max(*quiet));
        let mut found = Found { cases: Vec::new(), upto, is_worth_a_commit: false };
        let Some(when) = when(works.sentence) else { return Ok(found) };
        let waits_for_a_day = matches!(when, When::Before { .. });
        let is_new_day = waits_for_a_day && mark.time.as_deref() != Some(today);
        let changed = self.versions_since(&seen, after).await?;
        let may_read = |id: &FactId| self.reads_page(&works.giver, id);
        let mut steps = self.steps_since(&changed, after, upto, &may_read).await?;
        if steps.is_empty() && !is_new_day {
            seen.quiet.insert(rule, upto);
            return Ok(found);
        }
        let mut all = KnownPages::default();
        let unchanged = seen.there.iter().filter(|(id, _)| !changed.contains_key(*id));
        let then = changed.iter().filter_map(|(id, versions)| Some((id, There::at(versions, after)?)));
        unchanged.filter(|(id, _)| may_read(id)).for_each(|(_, one)| one.put(&mut all));
        then.filter(|(id, _)| may_read(id)).for_each(|(_, one)| one.put(&mut all));

        let has = as_if_written(works.has);
        let kind = &works.kept.kind;
        let first = all.of_kind(kind);
        let hits = if waits_for_a_day {
            steps.iter().for_each(|step| step.go(&mut all));
            let last = all.of_kind(kind);
            days(when, &has, (&first, &last), (&last_day(mark, since), today))
        } else {
            // What is too much for one look waits for the next.
            if steps.len() > 2 * MOST_STEPS {
                steps.truncate(2 * MOST_STEPS);
                found.upto = steps[2 * MOST_STEPS - 1].upto;
                found.is_worth_a_commit = true;
            }
            walk(when, &has, kind, (&mut all, first), &steps)
        };
        if hits.is_empty() {
            seen.quiet.insert(rule, found.upto);
        } else {
            found.is_worth_a_commit = true;
        }
        let standing = |id: &FactId| seen.there.get(id).map(|one| one.key.clone());
        let now = self.newest(hits.iter().filter_map(|hit| standing(&hit.page)).collect()).await?;
        for hit in hits {
            let record = standing(&hit.page).and_then(|key| now.get(&key));
            let is_there = |record: &&Record| {
                record.id.as_ref() == Some(&hit.page)
                    && matches!(Artifact::read(&record.fact), Some(Ok(page)) if !page.trashed)
            };
            let Some(record) = record.filter(is_there) else { continue };
            let mut causes = hit.causes;
            causes.named.iter_mut().for_each(|one| one.key = standing(&one.id).unwrap_or(one.key.clone()));
            found.cases.push(Case {
                record: record.clone(),
                fields: hit.fields,
                is: hit.is,
                origin: hit.origin,
                causes,
            });
        }
        Ok(found)
    }

    /// Takes in what anybody wrote since the last look.
    async fn look_around(&self, seen: &mut Seen) -> Result<(), Error> {
        loop {
            let news = self.store().changed(seen.upto, PART).await?;
            news.records.iter().for_each(|record| seen.take_in(record));
            let is_all = news.upto >= news.last || news.upto == seen.upto;
            seen.upto = news.upto;
            if is_all {
                return Ok(());
            }
        }
    }

    /// Every version of each fact that changed after this commit.
    async fn versions_since(
        &self,
        seen: &Seen,
        after: CommitId,
    ) -> Result<BTreeMap<FactId, Vec<Record>>, Error> {
        let changed: Vec<FactId> =
            seen.there.iter().filter(|(_, one)| one.touched > after).map(|(id, _)| id.clone()).collect();
        let mut found = BTreeMap::new();
        for part in changed.chunks(PART) {
            let keys: Vec<Key> = part.iter().map(FactId::address).collect();
            let histories = self.store().history(&keys, At::Latest).await?;
            found.extend(part.iter().cloned().zip(histories));
        }
        Ok(found)
    }

    /// What changed after one commit and up to another one, for a reader who may read these facts.
    async fn steps_since(
        &self,
        changed: &BTreeMap<FactId, Vec<Record>>,
        after: CommitId,
        upto: CommitId,
        may_read: &impl Fn(&FactId) -> bool,
    ) -> Result<Vec<Step>, Error> {
        let mut commits: BTreeMap<CommitId, Vec<Change>> = BTreeMap::new();
        for (id, versions) in changed.iter().filter(|(id, _)| may_read(id)) {
            let Some(newest) = versions.last() else { continue };
            let written = versions.iter().map(|one| one.commit);
            let moved = newest.addresses.iter().map(|left| left.commit);
            let when: BTreeSet<CommitId> =
                written.chain(moved).filter(|at| *at > after && *at <= upto).collect();
            let mut before = There::at(versions, after);
            for at in when {
                let now = There::at(versions, at);
                let is_same = match (&before, &now) {
                    (Some(before), Some(now)) => before.says_the_same(now),
                    (before, now) => before.is_none() && now.is_none(),
                };
                if is_same {
                    continue;
                }
                let origin = self.led_by(&written_by(versions, newest, at)).await?;
                let change = Change { id: id.clone(), before, after: now.clone(), origin };
                commits.entry(at).or_default().push(change);
                before = now;
            }
        }
        let most = commits.len().div_ceil(MOST_STEPS);
        let mut steps: Vec<Step> = Vec::new();
        for (at, changes) in commits {
            let is_by_a_rule = changes.iter().any(|change| change.origin.is_none());
            let origins = changes.iter().filter_map(|change| change.origin.clone().flatten());
            let deepest = origins.max_by_key(|origin| origin.depth);
            let last =
                steps.last_mut().filter(|last| last.commits < most && last.origin.is_none() == is_by_a_rule);
            if let Some(last) = last {
                (last.upto, last.commits) = (at, last.commits + 1);
                last.changes.extend(changes);
                if let Some(origin) = &mut last.origin {
                    *origin = origin.take().into_iter().chain(deepest).max_by_key(|origin| origin.depth);
                }
            } else {
                let origin = (!is_by_a_rule).then_some(deepest);
                steps.push(Step { upto: at, commits: 1, changes, origin });
            }
        }
        Ok(steps)
    }
}

/// The version that this commit wrote, or for a move whoever moved it. A move writes none, so that it does not pass for the
/// work that wrote the page.
fn written_by(versions: &[Record], newest: &Record, at: CommitId) -> Record {
    if let Some(record) = versions.iter().find(|one| one.commit == at) {
        return Record { key: newest.now().clone(), ..record.clone() };
    }
    let mut record = Record { key: newest.now().clone(), version: Version(0), commit: at, ..newest.clone() };
    if let Some(left) = newest.addresses.iter().find(|left| left.commit == at) {
        (record.by, record.recorded_at) = (left.by.clone(), left.moved_at);
    }
    record
}

impl Step {
    fn go(&self, all: &mut KnownPages) {
        // Several commits can lie in one step, so one page can change more than once.
        let mut from = 0;
        while from < self.changes.len() {
            let mut now = BTreeSet::new();
            let same = self.changes[from..].iter().take_while(|change| now.insert(&change.id)).count();
            let part = &self.changes[from..from + same];
            // First all go away: two pages can change places.
            part.iter().filter_map(|change| change.before.as_ref()).for_each(|there| there.take(all));
            part.iter().filter_map(|change| change.after.as_ref()).for_each(|there| there.put(all));
            from += same;
        }
    }

    /// The pages that each change can reach, over the links in properties. Nothing if they are too many to follow.
    fn reach(&self, all: &KnownPages) -> Vec<BTreeSet<FactId>> {
        if self.commits > 1 || self.changes.len() > MOST_FOLLOWED {
            return Vec::new();
        }
        let of = |change: &Change| {
            let keys = [&change.before, &change.after].into_iter().flatten().map(|there| &there.key);
            keys.flat_map(|key| all.reached_from(key)).collect()
        };
        self.changes.iter().map(of).collect()
    }

    /// What made a value of this page different.
    fn causes(&self, page: &FactId, reach: &[Vec<BTreeSet<FactId>>; 2]) -> Causes {
        let many = Causes { named: Vec::new(), of_many: self.changes.len() };
        if reach[0].len() != self.changes.len() {
            return many;
        }
        // What a kind has counts for every page of it.
        let is_views = |change: &Change| {
            let mut both = [&change.before, &change.after].into_iter().flatten();
            both.any(|there| matches!(there.says, Says::Views(_)))
        };
        let all = self.changes.iter().enumerate();
        let near =
            all.filter(|(at, change)| is_views(change) || reach.iter().any(|all| all[*at].contains(page)));
        let mut near: Vec<&Change> = near.map(|(_, change)| change).collect();
        if near.is_empty() {
            near = self.changes.iter().collect();
        }
        if near.len() > MOST_NAMED {
            return many;
        }
        let named = near.into_iter().filter_map(|change| {
            let there = change.after.as_ref().or(change.before.as_ref())?;
            let is_page = matches!(&there.says, Says::Page(page) if !page.trashed);
            Some(Cause { id: change.id.clone(), key: there.key.clone(), version: there.version, is_page })
        });
        Causes { named: named.collect(), of_many: 0 }
    }
}

/// A page for which the rule happened.
struct Hit {
    page: FactId,
    fields: Vec<Field>,
    is: serde_json::Value,
    origin: Option<Origin>,
    causes: Causes,
}

const NOTHING: &[Field] = &[];

fn of<'a>(values: &'a Values, id: &FactId) -> &'a [Field] {
    values.get(id).map_or(NOTHING, |(_, fields)| fields)
}

/// Goes through the steps, and gives each page for which the rule happens.
fn walk(
    when: &When,
    has: &[Property],
    kind: &Key,
    (all, mut before): (&mut KnownPages, Values),
    steps: &[Step],
) -> Vec<Hit> {
    let mut hits = Vec::new();
    for step in steps {
        let reached = step.reach(all);
        step.go(all);
        let after = all.of_kind(kind);
        // What the work on a task of a rule changed is known from now on, and wakes nobody.
        if let Some(origin) = &step.origin {
            let happens =
                |id: &FactId, fields: &[Field]| kind_rule_happens(when, has, of(&before, id), fields);
            let mut now: Vec<_> = after.iter().filter(|(id, (_, fields))| happens(id, fields)).collect();
            now.sort_by_key(|(_, (page, _))| &page.key);
            let reach = if now.is_empty() { Default::default() } else { [reached, step.reach(all)] };
            hits.extend(now.into_iter().map(|(id, (_, fields))| Hit {
                page: id.clone(),
                fields: fields.clone(),
                is: json!(["worked", step.upto]),
                origin: origin.clone(),
                causes: step.causes(id, &reach),
            }));
        }
        before = after;
    }
    hits
}

/// The pages whose worked-out day comes now, or is near and was another one before.
fn days(
    when: &When,
    has: &[Property],
    (then, now): (&Values, &Values),
    (last, today): (&str, &str),
) -> Vec<Hit> {
    // A day that somebody waits for does not ask when the page was written.
    let day =
        |when: &When, fields: &[Field]| kind_rule_day(when, has, fields, Timestamp::from_millis(0).ok()?);
    let itself = When::Before { property: property_of(when).into(), days: 0 };
    let hit = |(id, (_, fields)): (&FactId, &(Arc<KnownPage>, Vec<Field>))| {
        let due = day(when, fields).filter(|due| due.as_str() <= today)?;
        let is_new = || day(when, of(then, id)).as_ref() != Some(&due);
        let is_ahead = || day(&itself, fields).is_some_and(|end| end.as_str() >= today);
        (due.as_str() > last || is_new() && is_ahead()).then(|| Hit {
            page: id.clone(),
            fields: fields.clone(),
            is: json!(["day", due]),
            origin: None,
            causes: Causes::default(),
        })
    };
    now.iter().filter_map(hit).collect()
}
