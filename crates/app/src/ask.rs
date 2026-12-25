use std::collections::BTreeSet;

use factkeep_contract::{Key, Record, Status, Store, StoreError, Unreadable, Version};
use factkeep_core::public_by;

use crate::load::{Wanted, flat};
use crate::words::{holds_all, plain};
use crate::{
    AnyStore, Check, Dependent, Error, Explanation, Facts, Finding, Found, Reason, Search, Seen, SourceSeen,
    View,
};

impl<S: Store> Facts<S> {
    /// Reads facts in the order asked, with `None` for each that the view does not hold.
    pub async fn get(&self, keys: &[Key]) -> Result<Vec<Option<Seen>>, Error> {
        let loaded = self.load(Wanted::Keys(keys), false, 0).await?;
        Ok(keys.iter().map(|key| loaded.facts.get(key).cloned()).collect())
    }

    /// Finds facts, at most `limit` of them.
    pub async fn find(&self, search: &Search, limit: usize) -> Result<Found, Error> {
        if limit == 0 {
            return Err(Error::Invalid("a limit of 0 finds nothing: use 1 or more".into()));
        }
        let words: Vec<String> = plain(&search.words).split_whitespace().map(str::to_owned).collect();
        let loaded = self.load(Wanted::Scope(search.scope.as_ref()), false, 0).await?;
        let unreadable =
            if search.after.is_none() { loaded.unreadable(search.scope.as_ref()) } else { Vec::new() };
        let by = search.by.as_deref().map(plain);
        let fits = |seen: &Seen| {
            let Record { key, fact, .. } = &seen.record;
            let moved = || seen.reasons.iter().any(|reason| matches!(reason, Reason::Stale { .. }));
            search.scope.as_ref().is_none_or(|scope| key.is_within(scope))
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
        let fact = loaded.facts.get(key).cloned().ok_or_else(|| Error::NotFound(key.clone()))?;
        let version = |key: &Key, version: Version| {
            loaded.versions.get(key)?.iter().find(|record| record.version == version)
        };

        let mut rests_on = Vec::new();
        let mut listed = BTreeSet::from([(key.clone(), fact.record.version)]);
        let mut open: Vec<_> = fact.record.fact.rests_on.iter().rev().map(|source| (1, source)).collect();
        while let Some((depth, source)) = open.pop() {
            let used = version(&source.key, source.version).map(|record| &record.fact);
            let below = used.map(|fact| fact.rests_on.as_slice()).unwrap_or_default();
            let first = listed.insert((source.key.clone(), source.version));
            if first {
                open.extend(below.iter().rev().map(|source| (depth + 1, source)));
            }
            let now = loaded.facts.get(&source.key);
            let unreadable = loaded.unreadable.get(&source.key);
            let unreadable = unreadable.map(|problem| Reason::Unreadable { problem: problem.clone() });
            rests_on.push(SourceSeen {
                depth,
                key: source.key.clone(),
                used: source.version,
                current: now.map(|now| now.record.version),
                fact: used.cloned().map(|mut fact| {
                    fact.text.clear();
                    fact
                }),
                reasons: now.map_or_else(|| unreadable.into_iter().collect(), |now| now.reasons.clone()),
                repeated: !first && !below.is_empty(),
            });
        }

        let used_by = loaded.facts.values().filter_map(|seen| {
            let source = seen.record.fact.rests_on.iter().find(|source| source.key == *key)?;
            let reasons = seen.reasons.clone();
            Some(Dependent { key: seen.record.key.clone(), used: source.version, reasons })
        });
        let used_by = used_by.collect();
        Ok(Explanation { fact, rests_on, used_by, unreadable: loaded.unreadable(None) })
    }

    /// Lists the versions of a fact that the view may show, oldest first.
    pub async fn history(&self, key: &Key) -> Result<Vec<Record>, Error> {
        let mut loaded = self.load(Wanted::Keys(std::slice::from_ref(key)), true, 0).await?;
        let shown = match self.view {
            // The rule names the newest version that qualifies. Take that one away and ask again for the one before.
            View::PublicBy(date) => {
                let mut all = flat(&loaded.versions);
                let mut shown = Vec::new();
                while let Some(newest) = public_by(&all, date).into_iter().find(|record| record.key == *key) {
                    all.retain(|record| record.key != *key || record.version < newest.version);
                    shown.push(newest);
                }
                shown.reverse();
                shown
            }
            _ => loaded.versions.remove(key).unwrap_or_default(),
        };
        if shown.is_empty() { Err(Error::NotFound(key.clone())) } else { Ok(shown) }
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
        let loaded = self.load(Wanted::Scope(scope), false, within_days).await?;
        let mut findings = loaded.unreadable(scope);
        let inside = |seen: &Seen| scope.is_none_or(|scope| seen.record.key.is_within(scope));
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
        let problems = match (&*self.store, self.view) {
            // The notes on disk are the present, so a past view must not show them.
            (AnyStore::Vault(vault), View::Latest) => Some(vault.problems()?),
            _ => None,
        };
        let (checked, findings) = self.findings(scope, 0).await?;
        let files = self.behind().await?;
        Ok(Check { checked, problems, findings, files })
    }
}
