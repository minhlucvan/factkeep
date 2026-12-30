//! What Factkeep keeps of a view beside its file. The file belongs to people and stays as they wrote it, byte by byte.

use std::collections::BTreeSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::reserved::{VIEW, VIEW_SWITCH, VIEWS_KEPT};
use crate::{Fact, FactId, Key, Kind, Status, ViewNames};

/// What the words of one file meant when it was stored, and who asked for it.
///
/// It is kept by the hash of the file, so each version of a view finds its own, and one that is there never changes what
/// it means.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeptView {
    /// Which property each word meant.
    pub names: ViewNames,
    /// Who asked for it, as the tasks say in which it was made. They see it before the yes.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub asked_by: BTreeSet<Key>,
}

/// Whether a view is off everywhere. It is no version of the view, so no version and no yes switches it on.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewSwitch {
    /// Whether it is on.
    pub on: bool,
    /// Who said so.
    pub by: Key,
    /// Why.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub why: String,
}

impl KeptView {
    /// All that is kept of views is below this key.
    pub const SCOPE: &str = VIEWS_KEPT;

    /// Where that of a file is, for the view at this address.
    #[must_use]
    pub fn key(view: &Key, sha256: &str) -> Key {
        Key::known(format!("{VIEWS_KEPT}/files/{view}/{sha256}"))
    }

    /// Reads what a fact holds, if it is this.
    #[must_use]
    pub fn read(fact: &Fact) -> Option<Self> {
        let fields = fact.value.as_object().filter(|fields| fields.len() == 1)?;
        Self::deserialize(fields.get(VIEW)?).ok()
    }

    /// The fact to store.
    #[must_use]
    pub fn fact(&self) -> Fact {
        Fact::new(json!({VIEW: self}), Kind::Asserted, Status::Supported)
    }
}

impl ViewSwitch {
    /// Where that of a view is. It goes by what the view is, so a view that moves stays off.
    #[must_use]
    pub fn key(view: &FactId) -> Key {
        Key::known(format!("{VIEWS_KEPT}/switches/{}", view.to_string().to_lowercase()))
    }

    /// Reads what a fact holds, if it is this.
    #[must_use]
    pub fn read(fact: &Fact) -> Option<Self> {
        let fields = fact.value.as_object().filter(|fields| fields.len() == 1)?;
        Self::deserialize(fields.get(VIEW_SWITCH)?).ok()
    }

    /// The fact to store.
    #[must_use]
    pub fn fact(&self) -> Fact {
        Fact::new(json!({VIEW_SWITCH: self}), Kind::Asserted, Status::Supported)
    }
}

/// The place of all views.
pub const VIEWS: &str = "views";

/// The name of the view at this address, as another view names it. `None` if a view cannot stand there: it stands right
/// below `views/`.
#[must_use]
pub fn view_name(key: &Key) -> Option<&str> {
    let name = key.as_str().strip_prefix(VIEWS)?.strip_prefix('/')?;
    (!name.contains('/') && !crate::is_beside(key)).then_some(name)
}

/// Where the view with this name stands.
#[must_use]
pub fn view_at(name: &str) -> Option<Key> {
    let key = Key::parse(&format!("{VIEWS}/{name}")).ok()?;
    view_name(&key).is_some().then_some(key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_view_stands_right_below_views() {
        let name = |key: &str| view_name(&Key::parse(key).unwrap()).map(str::to_owned);
        assert_eq!(name("views/what-to-order"), Some("what-to-order".into()));
        for key in ["views", "views/a/b", "notes/views/a", "viewsa"] {
            assert_eq!(name(key), None, "{key}");
        }
        assert_eq!(view_at("low").unwrap().as_str(), "views/low");
        assert_eq!(view_at("a/b"), None);
    }

    #[test]
    fn what_is_kept_comes_back_and_is_never_taken_for_the_other() {
        let kept = KeptView { asked_by: [Key::parse("people/ana").unwrap()].into(), ..KeptView::default() };
        let off = ViewSwitch { on: false, by: Key::parse("people/ana").unwrap(), why: "Old.".into() };
        assert_eq!(KeptView::read(&kept.fact()), Some(kept.clone()));
        assert_eq!(ViewSwitch::read(&off.fact()), Some(off.clone()));
        assert_eq!((KeptView::read(&off.fact()), ViewSwitch::read(&kept.fact())), (None, None));
    }
}
