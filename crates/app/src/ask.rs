use std::collections::BTreeSet;

use factkeep_contract::{
    Artifact, Dependency, Key, Record, Status, Store, StoreError, Unreadable, Version, is_kept, is_views,
};
use factkeep_core::Sources;

use crate::load::Wanted;
use crate::plain;
use crate::words::holds_all;
use crate::{
    AnyStore, Check, Dependent, Error, Explanation, Facts, Finding, Found, Place, Problem, Read, Reason,
    Search, Seen, SourceSeen, View,
};

/// How many facts folders may give at once. They come in full, and more would flood the reader.
const MOST_IN_FOLDERS: usize = 50;

/// Whether a fact belongs in an answer about a scope. A fact of ours can be loaded because another rests on it.
fn is_about(scope: Option<&Key>, key: &Key) -> bool {
    scope.map_or_else(|| !is_kept(key), |scope| key.is_within(scope))
}

/// Whether a list shows it. What is in the trash, and how people look at a collection, is read only by who names it.
fn is_listed(seen: &Seen) -> bool {
    !is_views(&seen.record.key) && !Artifact::is_trashed(&seen.record.fact)
}

impl<S: Store> Facts<S> {
    /// Reads facts in the order asked, with `None` for each that the view does not hold.
    pub async fn get(&self, keys: &[Key]) -> Result<Vec<Option<Seen>>, Error> {
        let loaded = self.load(Wanted::Keys(keys), false, 0).await?;
        Ok(keys.iter().map(|key| loaded.find(key).cloned()).collect())
    }

    /// Reads the facts in some places, all from one moment. Without a place, it reads every fact.
    pub async fn read_places(&self, places: &[Place]) -> Result<Read, Error> {
        let one = |place: &Place| if let Place::One(key) = place { Some(key.clone()) } else { None };
        let keys: Vec<Key> = places.iter().filter_map(one).collect();
        let wanted = match places {
            [Place::Folder(scope)] => Wanted::Scope(Some(scope)),
            [_, ..] if keys.len() == places.len() => Wanted::Keys(&keys),
            [] => Wanted::Theirs,
            _ => Wanted::Scope(None),
        };
        let loaded = self.load(wanted, false, 0).await?;
        if let Some((key, problem)) = keys.iter().find_map(|key| loaded.unreadable.get_key_value(key)) {
            let bad = Unreadable { key: key.clone(), problem: problem.clone() };
            return Err(StoreError::Unreadable(vec![bad]).into());
        }
        let folder = |place: &Place| if let Place::Folder(key) = place { Some(key.clone()) } else { None };
        let folders: Vec<Key> = places.iter().filter_map(folder).collect();
        let in_folders = |key: &Key| {
            (places.is_empty() && !is_kept(key)) || folders.iter().any(|folder| key.is_within(folder))
        };

        let mut unreadable = loaded.unreadable(None);
        unreadable.retain(|finding| in_folders(&finding.key));
        let in_folders = |seen: &Seen| in_folders(&seen.record.key) && (places.is_empty() || is_listed(seen));
        let many = loaded.facts.values().filter(|seen| in_folders(seen)).count();
        if many > MOST_IN_FOLDERS {
            let scope =
                if let [folder] = &folders[..] { format!(" --scope {folder}") } else { String::new() };
            return Err(Error::Invalid(format!(
                "that is {many} facts, and `get` shows at most {MOST_IN_FOLDERS} from folders: list them with \
                 `factkeep find{scope}`, then get those you need"
            )));
        }

        let at = |place: &Place| match place {
            Place::One(name) => loaded.find(name).map(|seen| seen.record.key.clone()),
            Place::Folder(_) => None,
        };
        let stands: Vec<Option<Key>> = places.iter().map(at).collect();
        let mut left = loaded.facts;
        let mut facts = Vec::new();
        let mut missing = Vec::new();
        for (place, now) in places.iter().zip(&stands) {
            let fits = |key: &Key| match place {
                Place::One(one) => key == now.as_ref().unwrap_or(one),
                Place::Folder(folder) => key.is_within(folder),
            };
            let is_shown = |seen: &Seen| matches!(place, Place::One(_)) || is_listed(seen);
            let known = facts.iter().any(|seen: &Seen| fits(&seen.record.key));
            let before = facts.len();
            facts.extend(left.extract_if(.., |key, seen| fits(key) && is_shown(seen)).map(|(_, seen)| seen));
            if !known && facts.len() == before && !unreadable.iter().any(|finding| fits(&finding.key)) {
                missing.push(place.clone());
            }
        }
        if places.is_empty() {
            facts.extend(left.into_values().filter(|seen| !is_kept(&seen.record.key)));
        }
        match missing.first() {
            Some(first) if missing.len() == places.len() => Err(Error::NotFound(first.clone().into_key())),
            _ => {
                let total = (keys.len() < places.len() || places.is_empty()).then_some(facts.len());
                Ok(Read { facts, missing, total, unreadable })
            }
        }
    }

    /// Finds facts, at most `limit` of them.
    pub async fn find(&self, search: &Search, limit: usize) -> Result<Found, Error> {
        if limit == 0 {
            return Err(Error::Invalid("a limit of 0 finds nothing: use 1 or more".into()));
        }
        let words: Vec<String> = plain(&search.words).split_whitespace().map(str::to_owned).collect();
        let loaded = self.load(Wanted::about(search.scope.as_ref()), false, 0).await?;
        let unreadable =
            if search.after.is_none() { loaded.unreadable(search.scope.as_ref()) } else { Vec::new() };
        let by = search.by.as_deref().map(plain);
        let fits = |seen: &Seen| {
            let Record { key, fact, .. } = &seen.record;
            let moved = || seen.reasons.iter().any(|reason| matches!(reason, Reason::Stale { .. }));
            is_about(search.scope.as_ref(), key)
                && is_listed(seen)
                && search.after.as_ref().is_none_or(|after| key > after)
                && search.kind.is_none_or(|kind| kind == fact.kind)
                && search
                    .status
                    .is_none_or(|status| status == fact.status || (status == Status::Stale && moved()))
                && by.as_ref().is_none_or(|by| {
                    seen.record
                        .by
                        .names()
                        .iter()
                        .any(|(_, name)| name.is_some_and(|name| plain(name).contains(by)))
                })
                && holds_all(key, fact, &words)
        };
        let mut facts: Vec<Seen> = loaded.facts.into_values().filter(fits).collect();
        let total = facts.len();
        facts.truncate(limit);
        let next = facts.last().filter(|_| total > limit).map(|seen| seen.record.key.clone());
        Ok(Found { facts, total, next, unreadable })
    }

    /// Shows what a fact was built from and what is built on it.
    pub async fn explain(&self, key: &Key) -> Result<Explanation, Error> {
        let loaded = self.load(Wanted::Scope(None), true, 0).await?;
        if let Some(problem) = loaded.unreadable.get(key) {
            let bad = Unreadable { key: key.clone(), problem: problem.clone() };
            return Err(StoreError::Unreadable(vec![bad]).into());
        }
        let fact = loaded.find(key).cloned().ok_or_else(|| Error::NotFound(key.clone()))?;
        // Only the newest version says where a fact stood, so it answers for the older ones.
        let all: Vec<&Seen> = loaded.facts.values().collect();
        let sources = Sources::new(all.iter().map(|seen| &seen.record).collect());
        let version = |key: &Key, version: Version| {
            loaded.versions.get(key)?.iter().find(|record| record.version == version)
        };

        let mut rests_on = Vec::new();
        let mut listed = BTreeSet::from([(fact.record.key.clone(), fact.record.version)]);
        let mut open: Vec<_> = fact.record.fact.rests_on.iter().rev().map(|link| (1, link)).collect();
        while let Some((depth, link)) = open.pop() {
            let now = sources.nearest(link).map(|place| all[place]);
            let key = now.map_or(&link.key, |now| &now.record.key);
            let used = version(key, link.version).map(|record| &record.fact);
            let below = used.map(|fact| fact.rests_on.as_slice()).unwrap_or_default();
            let first = listed.insert((key.clone(), link.version));
            if first {
                open.extend(below.iter().rev().map(|link| (depth + 1, link)));
            }
            let unreadable = loaded.unreadable.get(key);
            let unreadable = unreadable.map(|problem| Reason::Unreadable { problem: problem.clone() });
            rests_on.push(SourceSeen {
                depth,
                key: key.clone(),
                used: link.version,
                current: now.map(|now| now.record.version),
                not_here: now.is_none() && loaded.is_outside(link),
                fact: used.cloned().map(|mut fact| {
                    fact.text.clear();
                    fact
                }),
                reasons: now.map_or_else(|| unreadable.into_iter().collect(), |now| now.reasons.clone()),
                repeated: !first && !below.is_empty(),
            });
        }

        let used_by = all.iter().filter_map(|seen| {
            let is_this = |link: &&Dependency| {
                sources.nearest(link).is_some_and(|place| all[place].record.key == fact.record.key)
            };
            let link = seen.record.fact.rests_on.iter().find(is_this)?;
            let reasons = seen.reasons.clone();
            Some(Dependent { key: seen.record.key.clone(), used: link.version, reasons })
        });
        let used_by = used_by.collect();
        Ok(Explanation { fact, rests_on, used_by, unreadable: loaded.unreadable(None) })
    }

    /// Lists the versions of a fact that the view may show, oldest first.
    pub async fn history(&self, key: &Key) -> Result<Vec<Record>, Error> {
        let mut loaded = self.load(Wanted::Keys(std::slice::from_ref(key)), true, 0).await?;
        let now = loaded.find(key).map(|seen| seen.record.key.clone());
        let shown = now.and_then(|now| loaded.versions.remove(&now));
        shown.ok_or_else(|| Error::NotFound(key.clone()))
    }

    /// Lists the facts in a scope that need attention.
    pub async fn review(&self, scope: Option<&Key>) -> Result<Vec<Finding>, Error> {
        Ok(self.findings(scope, 0).await?.1)
    }

    /// Lists the facts in a scope whose date to look again has come, or comes within this many days. A fact that
    /// cannot be read is listed too, because its date is unknown.
    pub async fn due(&self, scope: Option<&Key>, within_days: u32) -> Result<Vec<Finding>, Error> {
        let (_, mut findings) = self.findings(scope, within_days).await?;
        let due = |reason: &Reason| matches!(reason, Reason::Due { .. } | Reason::Unreadable { .. });
        findings.retain(|finding| finding.reasons.iter().any(due));
        Ok(findings)
    }

    /// Says how many facts of the scope it looked at, and which need attention.
    async fn findings(&self, scope: Option<&Key>, within_days: u32) -> Result<(usize, Vec<Finding>), Error> {
        let loaded = self.load(Wanted::about(scope), false, within_days).await?;
        let mut findings = loaded.unreadable(scope);
        let inside = |seen: &Seen| is_about(scope, &seen.record.key) && is_listed(seen);
        let mut found: Vec<Seen> = loaded.facts.into_values().filter(inside).collect();
        let checked = findings.len() + found.len();
        found.retain(|seen| !seen.reasons.is_empty());
        findings
            .extend(found.into_iter().map(|seen| Finding { key: seen.record.key, reasons: seen.reasons }));
        findings.sort_by(|a, b| a.key.cmp(&b.key));
        Ok((checked, findings))
    }
}

impl Facts<AnyStore> {
    /// Reviews the facts in a scope and, for the latest view of a vault, every note.
    pub async fn check(&self, scope: Option<&Key>) -> Result<Check, Error> {
        let problems = self.problems()?;
        let (checked, findings) = self.findings(scope, 0).await?;
        let files = self.behind().await?;
        // Nobody corrects a note of a copy there, so what is wrong with its links is no work for anyone.
        let edge = self.edge().await?;
        let problems = problems.filter(|_| edge.is_none());
        Ok(Check { checked, problems, edge, findings, files })
    }

    /// What is wrong with the notes of a vault. `None` if there are no notes to judge.
    pub fn problems(&self) -> Result<Option<Vec<Problem>>, Error> {
        Ok(match (&*self.store, self.view) {
            // The notes on disk are the present, so a past view must not show them.
            (AnyStore::Vault(vault), View::Latest) => Some(vault.problems()?),
            _ => None,
        })
    }
}
