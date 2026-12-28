//! Which login keeps a folder outside in step, and so may say which file of it a page is.
//!
//! The program on that computer writes into files by what a page says. So nobody else may claim one, or change what a
//! page claims. A person approves who it is, with the rule of the folder.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    Act, Artifact, At, Expected, Fact, Folder, FromFile, Key, Record, Review, Store, StoreError, Version,
    Write,
};
use factkeep_core::{Approval, approval, part_of, rule_that_counts, takes_its_file_along, verdicts};

use crate::Error;
use crate::day::came_from;
use crate::index::by_a_person;
use crate::placing::is_draft;
use crate::shapes::{Role, Who};
use crate::team::{Team, is_ours, role};

/// Whether a round by this rule looks at this file and at the page that stands here.
pub fn is_looked_at(rule: &Folder, path: &str, page: &Key) -> bool {
    part_of(rule, path).is_some_and(|part| page.is_within(&part.to))
}

/// Who keeps a folder in step.
struct Keepers {
    /// The rule that counts now. It names who keeps the folder.
    now: Option<Folder>,
    /// By every version that a person approved and did not take back. What they brought came from the folder.
    ever: BTreeSet<String>,
    /// What must not have moved so that this still holds.
    unmoved: Expected,
}

impl<S: Store> Team<S> {
    /// The versions that the folder outside brought, each with its rule. The others came from here, or nobody can say.
    pub async fn brought(&self, versions: &[Record]) -> Result<BTreeMap<Version, Key>, Error> {
        let mut keepers: BTreeMap<Key, BTreeSet<String>> = BTreeMap::new();
        let mut brought = BTreeMap::new();
        for record in versions {
            let read = Artifact::read(&record.fact).and_then(Result::ok);
            let Some(folder) = read.as_ref().and_then(came_from) else { continue };
            if !keepers.contains_key(&folder) {
                keepers.insert(folder.clone(), self.keepers(&folder).await?.ever);
            }
            let by = record.by.agent.as_ref().or(record.by.person.as_ref());
            if by.is_some_and(|by| keepers[&folder].contains(by)) {
                brought.insert(record.version, folder);
            }
        }
        Ok(brought)
    }

    /// The rule of a folder that counts now, and which version of it that is.
    pub async fn rule_now(&self, folder: &Key) -> Result<Option<(Version, Folder)>, Error> {
        let both = [folder.clone(), Review::decision_key(folder)];
        let histories = self.store().history(&both, At::Latest).await?;
        let [versions, decisions] = histories.as_slice() else { return Ok(None) };
        let Approval::Version(version) = approval(versions, decisions, by_a_person) else { return Ok(None) };
        let record = versions.iter().find(|record| record.version == version);
        let rule = record.and_then(|record| Folder::read(&record.fact)).and_then(Result::ok);
        Ok(rule.map(|rule| (version, rule)))
    }

    async fn keepers(&self, folder: &Key) -> Result<Keepers, Error> {
        let decision = Review::decision_key(folder);
        let histories = self.store().history(&[folder.clone(), decision.clone()], At::Latest).await?;
        let (versions, decisions) = match histories.as_slice() {
            [versions, decisions] => (versions.as_slice(), decisions.as_slice()),
            _ => (&[][..], &[][..]),
        };
        let kept_by = |version| {
            let record = versions.iter().find(|record| record.version == version)?;
            Some(Folder::read(&record.fact)?.ok()?.kept_by)
        };
        let now = rule_that_counts(versions, decisions);
        let said = verdicts(versions, decisions, by_a_person);
        let approved = said.iter().filter(|(_, (act, _))| *act == Act::Approve);
        let ever = approved.filter_map(|(version, _)| kept_by(*version)).map(|name| name.to_string());
        let version = decisions.last().map(|record| record.version);
        Ok(Keepers { now, ever: ever.collect(), unmoved: Expected { key: decision, version } })
    }

    /// Refuses if one of these writes says of a page that it is another file outside than before, unless the login that
    /// keeps the folder says so. Else gives what the commit must expect, so that nobody makes it untrue in between.
    ///
    /// Whoever may approve can also say that a page is no file any more.
    pub(crate) async fn origins(
        &self,
        who: &Who,
        writes: &[Write],
        expected: &[Expected],
    ) -> Result<Vec<Expected>, Error> {
        // A page that moves is compared with what it was where it stood.
        let writes: BTreeMap<&Key, &Write> = writes
            .iter()
            .filter(|write| !is_ours(&write.key) || is_draft(&write.key))
            .map(|write| (write.from.as_ref().unwrap_or(&write.key), write))
            .collect();
        let (known, unreadable) = self.readable(writes.keys().map(|key| (*key).clone()).collect()).await?;
        let mut keepers = BTreeMap::new();
        for (key, write) in writes {
            if unreadable.iter().any(|one| one.key == *key) {
                continue;
            }
            let before = known.get(key);
            let version = before.map(|record| record.version);
            if !expected.iter().any(|one| one.key == *key && one.version == version) {
                // The writer did not see this version, or did not say so. The commit is refused, and says so better.
                continue;
            }
            let (old, new) = (before.and_then(|record| from_file(&record.fact)), from_file(&write.fact));
            // Its file goes along, whoever moves it and whatever else the write says.
            if let Some(FromFile { folder, path, .. }) = old.as_ref().filter(|_| write.from.is_some()) {
                if !keepers.contains_key(folder) {
                    keepers.insert(folder.clone(), self.keepers(folder).await?);
                }
                if let Some(rule) = &keepers[folder].now {
                    let goes = takes_its_file_along(rule, path, &write.key);
                    goes.map_err(|why| {
                        Error::Invalid(format!("`{key}` does not move to `{}`: {why}", write.key))
                    })?;
                }
            }
            if old == new || (new.is_none() && role(who) >= Role::Approve) {
                continue;
            }
            for FromFile { folder, .. } in [old, new].into_iter().flatten() {
                if !keepers.contains_key(&folder) {
                    keepers.insert(folder.clone(), self.keepers(&folder).await?);
                }
                if keepers[&folder].now.as_ref().map(|rule| &rule.kept_by) != Some(&who.name) {
                    return Err(Error::Invalid(format!(
                        "`{key}`: only the login that keeps `{folder}` in step may say which file a page is, and take that \
                         away: leave `from_file` as it was, or ask a person to approve a rule that names `{}` in `kept_by`",
                        who.name
                    )));
                }
            }
        }
        Ok(keepers.into_values().map(|keepers| keepers.unmoved).collect())
    }

    /// Who kept this folder in step by a rule that a person approved.
    pub(crate) async fn ever_kept(&self, folder: &Key) -> Result<BTreeSet<String>, Error> {
        match self.keepers(folder).await {
            // Its pages count as those of anyone then, and everyone else is not held up.
            Err(Error::Store(StoreError::Unreadable(_))) => Ok(BTreeSet::new()),
            keepers => Ok(keepers?.ever),
        }
    }

    /// Finds out who brought the pages of each folder, as far as that changed.
    pub(crate) async fn look_up_folders(&self) -> Result<(), Error> {
        let unsure = self.index().folders_to_read();
        for (folder, seen) in unsure {
            let ever = self.ever_kept(&folder).await?;
            self.index().learn_folder(folder, seen, ever);
        }
        Ok(())
    }
}

fn from_file(fact: &Fact) -> Option<FromFile> {
    Artifact::read(fact)?.ok()?.from_file
}
