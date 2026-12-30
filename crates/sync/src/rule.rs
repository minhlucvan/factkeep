//! The rule of a folder. Only a version that a person approved counts.

use factkeep_contract::{At, Folder, Key, Review, Store, Version};
use factkeep_core::{Approval, approval, by_a_person};

use crate::Error;

/// The rule that counts now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Approved {
    /// The rule.
    pub rule: Folder,
    /// Its version.
    pub version: Version,
    /// A newer version that nobody approved. It changes nothing until then.
    pub waiting: Option<Version>,
}

/// Where the rule of a folder is.
pub fn rule_key(name: &str) -> Result<Key, Error> {
    let key = Key::parse(&format!("{}/{name}", Folder::SCOPE)).ok().filter(Folder::is_place);
    key.ok_or_else(|| {
        Error::Wrong(format!(
            "{name:?} cannot be the name of a folder: use letters from a to z, digits and `-`"
        ))
    })
}

/// Reads the rule of a folder from the space: the newest version that a person approved and did not take back.
pub async fn approved<S: Store>(store: &S, name: &str) -> Result<Approved, Error> {
    let key = rule_key(name)?;
    let both = store.history(&[key.clone(), Review::decision_key(&key)], At::Latest).await?;
    let [versions, decisions] = &both[..] else {
        return Err(Error::Wrong("the space gave no answer".into()));
    };
    let Some(newest) = versions.last().map(|record| record.version) else {
        return Err(Error::NotApproved(format!(
            "there is no rule at `{key}`: hand one in with `factkeep folder suggest {name}`, and then a person \
             approves it"
        )));
    };
    let Approval::Version(version) = approval(versions, decisions, by_a_person) else {
        return Err(Error::NotApproved(format!(
            "no person has approved what comes in from this folder, so nothing was sent: ask one to read version {0} \
             of `{key}` and to say yes in the app or with `factkeep approve {key} --saw {0}`",
            newest.0
        )));
    };
    let fact = versions.iter().find(|record| record.version == version).map(|record| &record.fact);
    let rule = match fact.and_then(Folder::read) {
        Some(Ok(rule)) => rule,
        // Never an older version instead: it could let more in than the person wants now.
        Some(Err(problem)) => {
            return Err(Error::Wrong(format!(
                "`{key}`: {problem}. Nothing was sent or written. If a newer program handed this rule in, update the \
                 one on this computer"
            )));
        }
        None => return Err(Error::Wrong(format!("`{key}` is no rule of a folder: hand one in again"))),
    };
    Ok(Approved { rule, version, waiting: (newest > version).then_some(newest) })
}
