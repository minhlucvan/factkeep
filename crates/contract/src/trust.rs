//! A person's trust in the scripts of one version, stored beside the page with history and take-back.
//!
//! It is a decision, not an approval: a trusted page may still wait for a yes, and an approved page is not trusted.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::reserved::{TRUST, TRUSTS};
use crate::{Fact, Key, Kind, Status, Version};

/// For whom a person trusts the scripts of one version.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrustFor {
    /// Only the person who gave it.
    Me,
    /// Everybody who may read the page.
    Everybody,
}

/// One decision about the scripts of one version.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScriptTrust {
    /// The exact version whose scripts are trusted.
    pub version: Version,
    /// The person who gave or took back the trust.
    pub by: Key,
    /// For whom it is.
    #[serde(rename = "for")]
    pub audience: TrustFor,
    /// Whether this decision gives trust, or takes it back.
    pub trusted: bool,
}

impl ScriptTrust {
    /// Where all trust decisions are kept.
    pub const SCOPE: &'static str = TRUSTS;

    /// The place of all decisions about one page.
    #[must_use]
    pub fn place_of(of: &Key) -> Key {
        Key::known(format!("{TRUSTS}/{of}"))
    }

    /// Where one person's decisions about a page are kept. Its history is the decisions in order.
    #[must_use]
    pub fn key(of: &Key, by: &Key) -> Key {
        Key::known(format!("{TRUSTS}/{of}/{by}"))
    }

    /// The person of a decision about `of`, if the key is such a decision.
    #[must_use]
    pub fn by(key: &Key, of: &Key) -> Option<Key> {
        let rest = key.as_str().strip_prefix(&format!("{TRUSTS}/{of}/"))?;
        Key::parse(rest).ok()
    }

    /// Whether a key is in the place of trust decisions.
    #[must_use]
    pub fn is_place(key: &Key) -> bool {
        key.is_within(&Key::known(TRUSTS.into()))
    }

    /// Reads what a fact holds, if it is this.
    #[must_use]
    pub fn read(fact: &Fact) -> Option<Self> {
        let fields = fact.value.as_object().filter(|fields| fields.len() == 1)?;
        Self::deserialize(fields.get(TRUST)?).ok()
    }

    /// The fact to store.
    #[must_use]
    pub fn fact(&self) -> Fact {
        Fact::new(json!({TRUST: self}), Kind::Asserted, Status::Supported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_decision_keeps_its_place_and_comes_back() {
        let page = Key::parse("views/seed-map").unwrap();
        let ana = Key::parse("people/ana").unwrap();
        let key = ScriptTrust::key(&page, &ana);
        assert_eq!(key.as_str(), "sys/trusts/views/seed-map/people/ana");
        assert_eq!(ScriptTrust::by(&key, &page), Some(ana.clone()));
        assert!(ScriptTrust::is_place(&key));
        let decision =
            ScriptTrust { version: Version(3), by: ana, audience: TrustFor::Everybody, trusted: true };
        assert_eq!(ScriptTrust::read(&decision.fact()), Some(decision.clone()));
        assert_eq!(decision.fact().status, Status::Supported);
    }
}
