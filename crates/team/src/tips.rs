//! What agents learned: which tips come with a task, what they did so far, and which results they put in doubt.

use std::collections::BTreeSet;

use factkeep_contract::{
    Act, Applied, Dependency, Expected, Key, Review, Store, StoreError, Task, Tip, Tips,
};
use factkeep_core::{FADES_AFTER, Fitting, MOST_TIPS, Outcome, fades, tip_places, version_for, words};

use crate::Error;
use crate::asking::{count, is_agent};
use crate::index::{Index, Known, Seen, is_below};
use crate::shapes::{Count, Doubt, Given, Reach, Role, TipLine, TipList, TipsAsk, Who};
use crate::team::Team;

/// How many facts are read at once, each with its decisions.
const PART: usize = 500;
/// How many tips one push names.
const MOST_USED: usize = 100;

impl<S: Store> Team<S> {
    /// Every tip, or those of a scope and of all below it: who gets it, why, and how it did. Needs `read`.
    pub async fn tips(&self, who: &Who, ask: &TipsAsk) -> Result<TipList, Error> {
        self.may(who, Role::Read, "looking at tips")?;
        self.refresh().await?;
        let keys = self.index().all_books(ask.scope.as_ref());
        let keys = self.read_books(keys).await?;
        let index = self.index();
        Ok(TipList { tips: keys.into_iter().filter_map(|key| line(&index, key)).collect() })
    }

    /// The tips that come with a task, and what must not have moved so that they still do.
    pub(crate) async fn fitting(
        &self,
        who: &Who,
        task: &Task,
    ) -> Result<(Vec<Given>, u32, Vec<Expected>), Error> {
        // What lies in its own folder comes with each task, whatever its scope is.
        let own = is_agent(who).then(|| Tip::place(Some(&who.name)));
        let mut places = tip_places(task.scope.as_ref());
        places.extend(own.clone().filter(|own| !places.contains(own)));
        let keys = self.index().books_in(&places);
        let keys = self.read_books(keys).await?;
        let index = self.index();
        let wanted = words(&format!("{} {}", task.title, task.goal));
        let mut fitting = Vec::new();
        for key in keys {
            let Some((seen, known)) = index.known(&key) else { continue };
            let is_for_it = own.as_ref().is_some_and(|own| is_below(&key, own.as_str()));
            let is_own = |by: &Option<String>| {
                let by = by.as_deref().unwrap_or_default();
                by == who.name.as_str() || is_for_it && by.starts_with("people/")
            };
            let versions: Vec<_> =
                known.books.iter().map(|(version, by, _)| (*version, is_own(by))).collect();
            let Some((version, approved)) = version_for(&versions, &known.said) else { continue };
            let outcomes = index.outcomes(&key);
            if fades(&outcomes, &known.said) {
                continue;
            }
            let Some((.., tip)) = known.books.iter().find(|book| book.0 == version) else { continue };
            let about = words(&format!("{} {}", tip.title, tip.when));
            let count = counted(&outcomes);
            let Count { helped, judged } = count;
            let shared = wanted.intersection(&about).count();
            let place = Fitting { key: key.clone(), approved, shared, helped, judged }.place();
            fitting.push((place, *seen, Given { key, version, approved, count, tip: tip.clone() }));
        }
        fitting.sort_by(|one, other| one.0.cmp(&other.0));
        let more = count(fitting.len().saturating_sub(MOST_TIPS));
        fitting.truncate(MOST_TIPS);
        let unmoved = fitting.iter().flat_map(|(_, seen, given)| unmoved(&given.key, *seen)).collect();
        Ok((fitting.into_iter().map(|(.., given)| given).collect(), more, unmoved))
    }

    /// The tips that a task was given, for who holds it and asks again.
    pub(crate) async fn given(&self, task: &Tips) -> Result<Vec<Given>, Error> {
        self.read_books(task.given.iter().map(|one| one.key.clone()).collect()).await?;
        let index = self.index();
        let given = |Applied { key, version, approved }: &Applied| {
            let (_, known) = index.known(key)?;
            let (.., tip) = known.books.iter().find(|book| book.0 == *version)?;
            let (key, count) = (key.clone(), counted(&index.outcomes(key)));
            Some(Given { key, version: *version, approved: *approved, count, tip: tip.clone() })
        };
        Ok(task.given.iter().filter_map(given).collect())
    }

    /// Every result that a person should look at again, because a tip behind it was refused. Needs `read`.
    pub async fn doubted(&self, who: &Who) -> Result<Vec<Doubt>, Error> {
        self.may(who, Role::Read, "looking at results in doubt")?;
        self.refresh().await?;
        self.doubts().await
    }

    /// The results that a person should look at again, because a tip behind them was refused.
    pub(crate) async fn doubts(&self) -> Result<Vec<Doubt>, Error> {
        let books = self.index().judged_books();
        let books = self.read_books(books).await?;
        let doubts = self.index().doubts(&books);
        Ok(doubts.into_iter().map(|(result, because)| Doubt { result, because }).collect())
    }

    /// Refuses a tip or a version that does not exist. Gives each of the others once.
    pub(crate) async fn used(&self, used: &[Dependency]) -> Result<Vec<Dependency>, Error> {
        if used.len() > MOST_USED {
            return Err(Error::Invalid(format!(
                "one push names at most {MOST_USED} tips: name those that made a difference"
            )));
        }
        let used: Vec<_> = used.iter().collect::<BTreeSet<_>>().into_iter().cloned().collect();
        let keys: Vec<Key> = used.iter().map(|one| one.key.clone()).collect();
        let histories = self.history(&keys).await?;
        for (one, versions) in used.iter().zip(histories) {
            let record = versions.iter().find(|record| record.version == one.version);
            if !record.is_some_and(|record| matches!(Tip::read(&record.fact), Some(Ok(_)))) {
                return Err(Error::Invalid(format!(
                    "there is no tip `{}@{}`, so it was not used: name those that came with the task, with \
                     their versions",
                    one.key, one.version.0
                )));
            }
        }
        Ok(used)
    }

    /// Reads what changed about these tips and about the results of tasks that used them. Gives those that can be
    /// read. One that cannot helps nobody, and it holds no limit, so it stops no task either.
    async fn read_books(&self, keys: Vec<Key>) -> Result<Vec<Key>, Error> {
        let lost = self.read_all(keys.clone()).await?;
        let keys: Vec<Key> = keys.into_iter().filter(|key| !lost.contains(key)).collect();
        let results = self.index().judged_results(&keys);
        self.read_all(results).await?;
        Ok(keys)
    }

    /// Reads what is not known of these facts, with the decisions about them. Gives those that nobody can read.
    pub(crate) async fn read_all(&self, keys: Vec<Key>) -> Result<BTreeSet<Key>, Error> {
        let mut lost = BTreeSet::new();
        let unread = self.index().unread(keys);
        for part in unread.chunks(PART) {
            let mut part = part.to_vec();
            while !part.is_empty() {
                let both: Vec<Key> =
                    part.iter().flat_map(|key| [key.clone(), Review::decision_key(key)]).collect();
                let histories = match self.history(&both).await {
                    Err(StoreError::Unreadable(bad)) => {
                        let is_bad = |key: &Key| {
                            bad.iter().any(|one| one.key == *key || one.key == Review::decision_key(key))
                        };
                        let (gone, rest): (Vec<Key>, Vec<Key>) = part.into_iter().partition(is_bad);
                        if gone.is_empty() {
                            return Err(StoreError::Unreadable(bad).into());
                        }
                        lost.extend(gone);
                        part = rest;
                        continue;
                    }
                    histories => histories?,
                };
                let mut index = self.index();
                for (key, both) in part.drain(..).zip(histories.chunks(2)) {
                    let [versions, decisions] = both else { continue };
                    let last = |all: &[factkeep_contract::Record]| all.last().map(|record| record.version);
                    let seen = (last(versions), last(decisions));
                    index.remember(key, seen, Known::new(versions, decisions));
                }
            }
        }
        // What was read before, and cannot be read now, must not be taken for the truth.
        self.index().forget_read(&lost);
        Ok(lost)
    }
}

/// Refuses knowledge that an agent writes into the folder of another one, which would get it without a yes.
pub(crate) fn no_tip_for_another(who: &Who, key: &Key) -> Result<(), Error> {
    let folder = key.as_str().strip_suffix(key.as_str().rsplit('/').next().unwrap_or_default());
    let agent = folder.and_then(|folder| folder.strip_suffix("/tips/"));
    match agent {
        Some(agent) if is_agent(who) && agent.starts_with("agents/") && agent != who.name.as_str() => {
            Err(Error::Invalid(format!(
                "`{key}` lies in the folder of `{agent}`, and only that agent and people write there: write what you \
                 learned below the scope of your task, and suggest to a person that `{agent}` gets it"
            )))
        }
        _ => Ok(()),
    }
}

/// The tip and the decision about it, as they were read.
fn unmoved(key: &Key, (version, decision): Seen) -> [Expected; 2] {
    [Expected { key: key.clone(), version }, Expected { key: Review::decision_key(key), version: decision }]
}

fn counted(outcomes: &[Outcome]) -> Count {
    Count { helped: outcomes.iter().filter(|one| one.helped).count(), judged: outcomes.len() }
}

fn line(index: &Index, key: Key) -> Option<TipLine> {
    let (_, known) = index.known(&key)?;
    let newest = known.books.last()?;
    let last = |act| known.said.iter().rev().find(|(_, said)| said.0 == act).map(|(version, _)| *version);
    let (approved, refused) = (last(Act::Approve), last(Act::Refuse));
    let (version, by, tip) = known.books.iter().find(|book| Some(book.0) == approved).unwrap_or(newest);
    let waits = (Some(newest.0) > approved.max(refused)).then_some(newest.0);
    let outcomes = index.outcomes(&key);
    let (reach, why) = if fades(&outcomes, &known.said) {
        (Reach::Retired, Some(format!("its last {FADES_AFTER} uses that a person judged did not help")))
    } else if approved.is_some() {
        (Reach::Proven, None)
    } else if waits.is_some() {
        (Reach::Shadow, None)
    } else {
        (Reach::Retired, refused.map(|version| format!("a person refused version {}", version.0)))
    };
    Some(TipLine {
        version: *version,
        reach,
        why,
        waits: waits.filter(|waits| waits != version),
        by: by.clone(),
        count: counted(&outcomes),
        used_by: index.used_by(&key),
        tip: tip.clone(),
        key,
    })
}
