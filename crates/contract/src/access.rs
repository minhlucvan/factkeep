use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::artifact::{unwrap, wrap};
use crate::{Fact, FactId, Key, Kind, Status};

const ACCESS: &str = "_access";

/// What someone may do in a space. Each level may do what the ones before it may.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    /// Reads.
    Read,
    /// Writes and does tasks. An agent has at most this.
    Work,
    /// Says yes and no.
    Approve,
    /// Changes the members, and shares a page.
    Manage,
}

/// Who reads a page and all below it. It is the value of the fact `sys/access/` and the id of the page, under the name
/// `_access`. The newest version counts, and one that says nothing opens the page again.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Access {
    /// The members of a space, for a page at the top. Nobody else sees anything of it.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub members: BTreeMap<Key, Level>,
    /// The other spaces whose members read this page, for a page inside a space.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shared: Vec<FactId>,
}

/// Why something cannot say who reads a page.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum WrongAccess {
    /// It has other fields or words.
    #[error("it cannot be read: {0}")]
    Unreadable(String),
    /// A member is neither a person nor an agent.
    #[error("`{0}` is no member: name a person as `people/NAME` or an agent as `agents/NAME`")]
    Nobody(Key),
    /// An agent would decide.
    #[error("`{0}` is an agent, which can read or work and not more: give it the level `work`")]
    Agent(Key),
    /// Nobody could change the members any more.
    #[error("nobody would look after the space: give one person the level `manage` first")]
    Alone,
    /// A space and a shared page at once.
    #[error("a space has members and is not shared: add the others as members, or share a page inside it")]
    Both,
}

impl Access {
    /// Every fact about access is below this key.
    pub const SCOPE: &str = "sys/access";

    /// Where the fact about a page is.
    pub fn key(item: &FactId) -> Key {
        Key::known(format!("{}/{}", Self::SCOPE, item.as_str().to_lowercase()))
    }

    /// The page that a fact at this key is about. `None` if it is not the key of such a fact.
    pub fn item(key: &Key) -> Option<FactId> {
        FactId::parse(&key.as_str().strip_prefix(Self::SCOPE)?.strip_prefix('/')?.to_uppercase()).ok()
    }

    /// Reads what a fact holds, if it is one about access.
    pub fn read(fact: &Fact) -> Option<Result<Self, WrongAccess>> {
        let read = unwrap::<Self>(&fact.value, ACCESS)?;
        Some(read.map_err(|error| WrongAccess::Unreadable(error.to_string())).and_then(|access| {
            access.check()?;
            Ok(access)
        }))
    }

    /// The fact to store.
    pub fn fact(&self) -> Fact {
        Fact::new(wrap(self, ACCESS), Kind::Asserted, Status::Supported)
    }

    /// Refuses what would close a space for everybody, and an agent that decides.
    pub fn check(&self) -> Result<(), WrongAccess> {
        for (name, level) in &self.members {
            match name.as_str().split_once('/') {
                Some(("people", name)) if !name.contains('/') => {}
                Some(("agents", name)) if !name.contains('/') && *level <= Level::Work => {}
                Some(("agents", part)) if !part.contains('/') => {
                    return Err(WrongAccess::Agent(name.clone()));
                }
                _ => return Err(WrongAccess::Nobody(name.clone())),
            }
        }
        if self.members.is_empty() {
            Ok(())
        } else if !self.shared.is_empty() {
            Err(WrongAccess::Both)
        } else if !self.members.values().any(|level| *level == Level::Manage) {
            Err(WrongAccess::Alone)
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::{CommitId, Timestamp};

    fn id() -> FactId {
        FactId::begun(CommitId(7), Timestamp::from_millis(0).unwrap(), &Key::parse("buyers/plans").unwrap())
    }

    fn read(value: &Value) -> Result<Access, WrongAccess> {
        Access::read(&Fact::new(json!({ "_access": value }), Kind::Asserted, Status::Supported)).unwrap()
    }

    #[test]
    fn who_reads_a_page_is_read_as_it_was_written() {
        let space =
            json!({"members": {"people/ana": "manage", "people/ben": "approve", "agents/writer": "work"}});
        let access = read(&space).unwrap();
        assert_eq!(access.members[&Key::parse("agents/writer").unwrap()], Level::Work);
        assert_eq!(Access::read(&access.fact()), Some(Ok(access)));
        let id = id();
        let shared = Access { shared: vec![id.clone()], ..Access::default() };
        assert_eq!(Access::read(&shared.fact()), Some(Ok(shared)));
        assert_eq!(read(&json!({})), Ok(Access::default()), "a page is opened again");
        assert_eq!(Access::item(&Access::key(&id)), Some(id));
        for other in ["sys/access", "sys/access/ana", "sys/accessories/x", "teas"] {
            assert_eq!(Access::item(&Key::parse(other).unwrap()), None, "{other}");
        }
        assert_eq!(Access::read(&Fact::new(1, Kind::Asserted, Status::Supported)), None);
    }

    /// Scenario: access: An agent asks for more
    /// Scenario: access: The last one who looks after a space
    #[test]
    fn nobody_gets_more_than_they_may_have() {
        let ana = |more: Value| {
            let mut members = json!({"people/ana": "manage"});
            members.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
            read(&json!({ "members": members })).unwrap_err()
        };
        for level in ["approve", "manage"] {
            assert!(matches!(ana(json!({ "agents/writer": level })), WrongAccess::Agent(_)));
        }
        for name in ["people", "teas/green", "people/ana/desk", "agents/writer/desk"] {
            assert!(matches!(ana(json!({ name: "read" })), WrongAccess::Nobody(_)), "{name}");
        }
        assert_eq!(read(&json!({"members": {"people/ana": "approve"}})), Err(WrongAccess::Alone));
        let both = json!({"members": {"people/ana": "manage"}, "shared": [id()]});
        assert_eq!(read(&both), Err(WrongAccess::Both));
        for wrong in [json!({"members": {"people/ana": "own"}}), json!({"right": 1}), json!(1)] {
            assert!(matches!(read(&wrong), Err(WrongAccess::Unreadable(_))), "{wrong}");
        }
    }
}
