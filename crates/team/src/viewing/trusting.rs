//! Trust in the scripts of one version: stored as a decision beside the page, with history and take-back.

use std::collections::BTreeMap;

use factkeep_contract::{
    Artifact, At, Body, Expected, Key, Page, Record, ScriptTrust, Store, StoreError, TrustFor, ViewFile,
    ViewRead, Write, view_name,
};
use factkeep_core::{TrustDecision, TrustRun, may_give, may_run, trust_standing};

use super::super::asking::is_agent;
use super::super::team::{ROUNDS, role};
use crate::Error;
use crate::shapes::{
    Role, ScriptKind, ScriptTrustAsk, ScriptTrustBy, ScriptTrustCan, ScriptTrustLine, ScriptTrustShown,
    TrustSet, Who,
};
use crate::team::Team;

impl<S: Store> Team<S> {
    /// What the scripts of one version are trusted for, and what its page says.
    pub async fn script_trust(
        &self,
        who: &Who,
        ask: &ScriptTrustAsk,
        switched_off: bool,
    ) -> Result<ScriptTrustShown, Error> {
        self.may(who, Role::Read, "looking at a page's scripts")?;
        self.refresh().await?;
        let versions = self.history(std::slice::from_ref(&ask.key)).await?.pop().unwrap_or_default();
        let record = match &ask.version {
            Some(version) => versions.iter().find(|record| record.version == *version),
            None => versions.last(),
        }
        .cloned()
        .ok_or_else(|| Error::NotFound(ask.key.clone()))?;
        if Artifact::is_trashed(&record.fact) || !self.opens(who, &ask.key, &record) {
            return Err(Error::NotFound(ask.key.clone()));
        }
        let artifact = Artifact::read(&record.fact)
            .and_then(Result::ok)
            .ok_or_else(|| Error::NotFound(ask.key.clone()))?;
        let is_view = view_name(&ask.key).is_some();
        let mut may_reach = Vec::new();
        let mut reads: BTreeMap<String, ViewRead> = BTreeMap::new();
        if let Body::Folder(files) = &artifact.body
            && let Some(file) = files.get("view.toml")
            && let Ok(bytes) = self.small_file(&file.sha256)
            && let Ok(text) = String::from_utf8(bytes)
            && let Ok(view) = super::from_toml::<ViewFile>(&text)
        {
            may_reach = view.may_reach;
            reads = view.read;
        }
        let rows = self.trust_rows(&ask.key).await?;
        let version = record.version;
        let mut decisions = Vec::with_capacity(rows.len());
        for (record, decision) in &rows {
            let person = record.by.person.is_some()
                && record.by.agent.is_none()
                && !decision.by.as_str().starts_with("agents/")
                && record.by.person.as_deref() == Some(decision.by.as_str());
            let may_approve =
                person && self.still_approves(&decision.by, record.recorded_at).unwrap_or(false);
            decisions.push(TrustDecision {
                by: decision.by.to_string(),
                version: decision.version,
                audience: decision.audience,
                trusted: decision.trusted,
                person,
                may_approve,
            });
        }
        let standing = trust_standing(&decisions, who.name.as_str(), version);
        let view_off = if is_view {
            self.view_kept(who, &ask.key).await?.is_some_and(|kept| kept.is_off)
        } else {
            false
        };
        let off = switched_off || view_off;
        let may_read = role(who) >= Role::Read && self.opens(who, &ask.key, &record);
        let runs = may_run(&TrustRun {
            viewer: who.name.as_str(),
            version,
            may_read,
            as_of: ask.as_of,
            scripts_off: off,
            decisions: &decisions,
        });
        let is_person = !is_agent(who);
        let can_approve = role(who) >= Role::Approve;
        let can = ScriptTrustCan {
            me: may_give(is_person, can_approve, TrustFor::Me),
            everybody: may_give(is_person, can_approve, TrustFor::Everybody),
        };
        let everybody = standing.everybody_by.as_deref().and_then(|by| {
            rows.iter().rev().find_map(|(record, decision)| {
                let person = record.by.person.is_some()
                    && record.by.agent.is_none()
                    && record.by.person.as_deref() == Some(decision.by.as_str());
                let may_approve =
                    person && self.still_approves(&decision.by, record.recorded_at).unwrap_or(false);
                (decision.version == version
                    && decision.audience == TrustFor::Everybody
                    && decision.trusted
                    && decision.by.as_str() == by
                    && person
                    && may_approve)
                    .then(|| ScriptTrustBy { by: decision.by.clone(), at: record.recorded_at })
            })
        });
        let lines = rows
            .iter()
            .filter(|(_, decision)| decision.version == version)
            .map(|(record, decision)| ScriptTrustLine {
                version: decision.version,
                by: decision.by.clone(),
                audience: decision.audience,
                trusted: decision.trusted,
                at: record.recorded_at,
            })
            .collect();
        Ok(ScriptTrustShown {
            key: ask.key.clone(),
            version,
            title: artifact.title,
            made_by: record.by.agent.clone().or_else(|| record.by.person.clone()),
            kind: if is_view { ScriptKind::View } else { ScriptKind::Page },
            may_reach,
            reads,
            scripts_off: off,
            can,
            mine: standing.mine,
            mine_for_everybody: standing.mine_for_everybody,
            everybody,
            runs,
            decisions: lines,
        })
    }

    /// Gives or takes back trust in the scripts of one exact version. Only a person can.
    pub async fn set_script_trust(
        &self,
        who: &Who,
        ask: &TrustSet,
        switched_off: bool,
    ) -> Result<ScriptTrustShown, Error> {
        if is_agent(who) {
            return Err(Error::OnlyPeople {
                agent: who.name.clone(),
                what: "trusting the scripts of a page",
            });
        }
        self.may(who, Role::Read, "trusting the scripts of a page")?;
        let can_approve = role(who) >= Role::Approve;
        if !may_give(true, can_approve, ask.audience) {
            return Err(Error::Forbidden {
                what: "trusting the scripts of a page for everybody",
                needs: Role::Approve,
                has: role(who),
            });
        }
        self.refresh().await?;
        let versions = self.history(std::slice::from_ref(&ask.key)).await?.pop().unwrap_or_default();
        let record = versions
            .iter()
            .find(|record| record.version == ask.version)
            .ok_or_else(|| Error::NotFound(ask.key.clone()))?;
        if Artifact::is_trashed(&record.fact) || !self.opens(who, &ask.key, record) {
            return Err(Error::NotFound(ask.key.clone()));
        }
        let key = ScriptTrust::key(&ask.key, &who.name);
        let new = ScriptTrust {
            version: ask.version,
            by: who.name.clone(),
            audience: ask.audience,
            trusted: ask.trusted,
        };
        for _ in 0..ROUNDS {
            let history = self.store().history(std::slice::from_ref(&key), At::Latest).await?;
            let latest = history.into_iter().next().and_then(|all| all.last().cloned());
            if latest.as_ref().and_then(|record| ScriptTrust::read(&record.fact)).as_ref() == Some(&new) {
                return self
                    .script_trust(
                        who,
                        &ScriptTrustAsk { key: ask.key.clone(), version: Some(ask.version), as_of: false },
                        switched_off,
                    )
                    .await;
            }
            let expected = vec![Expected { key: key.clone(), version: latest.map(|record| record.version) }];
            let written = self.commit(who, vec![Write::new(key.clone(), new.fact())], expected).await;
            match written {
                Ok(Some(_)) => {
                    return self
                        .script_trust(
                            who,
                            &ScriptTrustAsk {
                                key: ask.key.clone(),
                                version: Some(ask.version),
                                as_of: false,
                            },
                            switched_off,
                        )
                        .await;
                }
                Ok(None) | Err(Error::Store(StoreError::Conflict { .. })) => continue,
                Err(error) => return Err(error),
            }
        }
        Err(Error::Busy)
    }

    /// Every decision about the scripts of this page, oldest first.
    async fn trust_rows(&self, of: &Key) -> Result<Vec<(Record, ScriptTrust)>, Error> {
        let scope = ScriptTrust::place_of(of);
        let keys: Vec<Key> = self
            .store()
            .scan(Some(&scope), Page::first(1_000), At::Latest)
            .await?
            .into_iter()
            .filter(|key| ScriptTrust::by(key, of).is_some())
            .collect();
        let histories = self.store().history(&keys, At::Latest).await?;
        let mut rows = Vec::new();
        for (key, history) in keys.iter().zip(histories) {
            let Some(by) = ScriptTrust::by(key, of) else { continue };
            for record in history {
                let Some(decision) = ScriptTrust::read(&record.fact) else { continue };
                if decision.by == by {
                    rows.push((record, decision));
                }
            }
        }
        rows.sort_by_key(|(record, _)| (record.commit.0, record.version.0));
        Ok(rows)
    }
}
