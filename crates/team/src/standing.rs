//! How many things stand at once: what a person or a mandate said about the newest version of each, and which work gave it.

use std::collections::BTreeMap;

use factkeep_contract::{At, Dependency, Key, Record, Review, Ruling, Store, StoreError};
use factkeep_core::{Past, Standing, accepted_by, by_a_person, standing};

use crate::Error;
use crate::shapes::{Role, Stands, StandsAs, Stood, Who};
use crate::team::Team;

/// Of how many things all versions are read at once.
const FEW: usize = 50;

impl<S: Store> Team<S> {
    /// How each of these stands, and the tasks that gave their newest versions. What the team does not know, or nobody can
    /// read, is left out. Needs `read`.
    pub async fn how_things_stand(&self, who: &Who, keys: &[Key]) -> Result<Stands, Error> {
        self.may(who, Role::Read, "looking at how things stand")?;
        self.refresh().await?;
        self.look_up_decisions().await?;
        let (mut things, mut to_read) = (BTreeMap::new(), Vec::new());
        let waiting = {
            let index = self.index();
            let waiting = index.waiting();
            for key in keys {
                let Some(version) = index.newest(key) else { continue };
                match index.stands(key, version, waiting.contains(key)) {
                    Some(stood) => drop(things.insert(key.clone(), stood)),
                    None => to_read.push(key.clone()),
                }
            }
            waiting
        };
        for part in to_read.chunks(FEW) {
            for (key, [versions, decisions, rulings]) in part.iter().zip(self.pasts(part).await?) {
                let past = Past { versions: &versions, decisions: &decisions, rulings: &rulings };
                let now = |link: &Dependency| self.index().names.link(link).key;
                things.extend(stood(past, waiting.contains(key), now).map(|stood| (key.clone(), stood)));
            }
        }
        let index = self.index();
        for (key, stood) in &mut things {
            stood.task = index.maker(key, stood.version).cloned();
        }
        let given = things.values().filter_map(|stood| stood.task.as_ref());
        let tasks = given.filter_map(|task| Some((task.clone(), index.gave(task)?))).collect();
        Ok(Stands { things, tasks })
    }

    /// All versions of each of these, of the decisions about it, and of what mandates said. Nothing for what nobody can
    /// read.
    async fn pasts(&self, keys: &[Key]) -> Result<Vec<[Vec<Record>; 3]>, Error> {
        let all = |keys: &[Key]| -> Vec<Key> {
            keys.iter().flat_map(|key| [key.clone(), Review::decision_key(key), Ruling::key(key)]).collect()
        };
        let mut pasts = Vec::with_capacity(keys.len());
        let mut add = |histories: Vec<Vec<Record>>| {
            let mut histories = histories.into_iter();
            while let Some(versions) = histories.next() {
                pasts.push([
                    versions,
                    histories.next().unwrap_or_default(),
                    histories.next().unwrap_or_default(),
                ]);
            }
        };
        match self.store().history(&all(keys), At::Latest).await {
            Ok(histories) => add(histories),
            // One that nobody can read leaves the others as they are.
            Err(StoreError::Unreadable(_)) => {
                for key in keys {
                    match self.store().history(&all(std::slice::from_ref(key)), At::Latest).await {
                        Err(StoreError::Unreadable(_)) => add(vec![Vec::new(); 3]),
                        histories => add(histories?),
                    }
                }
            }
            Err(error) => return Err(error.into()),
        }
        Ok(pasts)
    }
}

/// The same from all that was ever said about it. `waits` tells whether something asks a person for a yes, and `now` where
/// a mandate stands today.
fn stood(past: Past<'_>, waits: bool, now: impl Fn(&Dependency) -> Key) -> Option<Stood> {
    let newest = past.versions.last()?;
    let version = newest.version;
    let counts = past.counts().map(|record| record.version).filter(|counts| *counts != version);
    let stand = standing(newest, past.versions, past.decisions, by_a_person);
    // The same rule as for a file outside, so that the page and its file never disagree.
    let (stands, by) = if past.has_a_yes(version) {
        let person = stand.decision.filter(|_| stand.standing == Standing::Approved);
        let mandate = || accepted_by(version, past).map(|(_, ruling)| now(&ruling.mandate).to_string());
        (StandsAs::Approved, person.and_then(|one| one.by.person.clone()).or_else(mandate))
    } else {
        let stands = match stand.standing {
            Standing::Refused => StandsAs::Refused,
            Standing::Waiting(_) if !waits && counts.is_none() => StandsAs::Nobody,
            _ => StandsAs::Waits,
        };
        (stands, None)
    };
    Some(Stood { version, stands, by, counts, task: None })
}
