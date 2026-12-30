//! The doors of views: what there is to build with, a try, a draft, the yes, the switch, and what a reader sees.
//!
//! What a view says is `ViewFile` in `factkeep-contract`. Here nothing is worked out: every value was worked out for the one
//! who asked, with their rights, and the app only draws it.

use std::collections::BTreeMap;

use factkeep_contract::{Dependency, FieldKind, Given, Key, Look, Timestamp, TrustFor, Version, ViewRead};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::Held;

/// What there is to build a view with, for whoever asks. It names only kinds that they may read.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ViewGuide {
    /// How to write the file, in a few sentences.
    pub how: String,
    /// Each look, with the words that it takes.
    pub looks: BTreeMap<String, String>,
    /// Each kind by its name in the file, with its properties, such as `Stock (number, g)`.
    pub kinds: BTreeMap<String, Vec<String>>,
    /// Kinds whose properties had no room here, by their names in the file. Ask with one of them as `kind`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub more: Vec<String>,
    /// Whole files that work in any space.
    pub examples: Vec<String>,
}

/// Asks for a [`ViewGuide`].
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskViewGuide {
    /// Only this kind, by its name in the file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
}

/// Tries the text of a `view.toml` without storing it.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TryView {
    /// The text of the file.
    pub file: String,
    /// The view that it would change. Without it, it is a new one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<Key>,
    /// The page on which it would stand.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<Key>,
    /// What is set there, by the names in `can_set`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub set: BTreeMap<String, Given>,
    /// How many minutes the clock of the reader is ahead of UTC, -840 to 840. It says which day is today.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<i32>,
}

/// What came of a try. Nothing of it is stored.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct TriedView {
    /// What is wrong, each with its line and what would fit. Then there is nothing else.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub faults: Vec<String>,
    /// What would be seen, from the top down, such as `One number, 14, to order.`
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub in_words: Vec<String>,
    /// The same as a person would get it, with the first rows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shown: Option<ShownView>,
}

/// Stores a view, or a new version of one. It waits for a yes, whoever wrote it. Needs `work`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SaveView {
    /// Where it stands, such as `views/what-to-order`.
    pub view: Key,
    /// The newest version that whoever changes it read. Without it, it is a new view.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saw: Option<Version>,
    /// The text of `view.toml`. It is stored as it is, byte by byte.
    pub file: String,
    /// The text of `README.md`, which says in words what the view is for. Without it, the words that are there stay.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
    /// The task in which it was made. Whoever asked for that task sees the draft too. An agent cannot name a person itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held: Option<Held>,
    /// Whether this change belongs only to whoever makes it, on their own desk: it needs no yes, and nobody else sees
    /// it. `saw` is then the version of their own copy. Only a person can do this; an agent makes a draft for all.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub only_for_me: bool,
}

/// The version of a view that waits now.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct SavedView {
    /// The view.
    pub view: Key,
    /// The version that waits. It is the one that was there if nothing changed.
    pub version: Version,
}

/// Says yes to exactly one version of a view. From then on others see it. Needs `approve`, and only a person can.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApproveView {
    /// The view.
    pub view: Key,
    /// The version that they saw.
    pub version: Version,
}

/// Switches a view off everywhere at once, or on again. Needs `approve`, and only a person can.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SwitchView {
    /// The view.
    pub view: Key,
    /// Whether it is on after that.
    pub on: bool,
    /// Why, which everybody can read who may read the view.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub why: String,
}

/// Asks what a view shows now.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AskView {
    /// The view.
    pub view: Key,
    /// The page on which it stands, for `{this}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<Key>,
    /// What is set there, by the names in `can_set`. A name that is not there is refused.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub set: BTreeMap<String, Given>,
    /// The version that waits, in place of the approved one. For whoever may not see it, it is not there.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub draft: bool,
    /// What it showed at this moment, by when things were recorded. Never together with `public_by`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub as_of: Option<Timestamp>,
    /// What it could show of what was public by this moment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub public_by: Option<Timestamp>,
    /// Whether each look has all its rows, as many as one read gives, and not only its first ones.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub whole: bool,
    /// Whether the answer has the text of the file too.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub file: bool,
    /// How many minutes the clock of the reader is ahead of UTC, -840 to 840. It says which day is today.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<i32>,
    /// Whether to show the one for all, even for whoever keeps one only for themselves.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub for_all: bool,
}

/// The views that somebody may read, by title.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ViewList {
    /// One that only waits stands here for whoever may see the draft.
    pub views: Vec<ViewLine>,
}

/// One view in a list.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ViewLine {
    /// Its key.
    pub view: Key,
    /// What people call it.
    pub title: String,
    /// The approved version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub approved: Option<Version>,
    /// The version that waits, for whoever may see it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waits: Option<Version>,
    /// Whether somebody switched it off.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_off: bool,
    /// The kind on top of whose pages it stands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_of: Option<Key>,
    /// Whether this is the reader's own, kept only for them. Then "Yours" stands beside its title.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub yours: bool,
}

/// What one reader sees of a view, worked out with their rights.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ShownView {
    /// The view. A try of a new one has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<Dependency>,
    /// What people call it.
    pub title: String,
    /// When it was worked out.
    pub at: Timestamp,
    /// Whether somebody switched it off. Then nothing was read, and it is a plain link.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_off: bool,
    /// The version that waits, for whoever may see it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waits: Option<ViewWaits>,
    /// What can be turned here.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub can_set: Vec<ShownSetting>,
    /// What people see, from the top down. Nothing if it is off or does not work.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub show: Vec<Shown>,
    /// Each read of a view as a table, when the view has an `html` look. It is the fallback that is always there, for
    /// whoever cannot use the page and also before its scripts are trusted.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tables: Vec<Shown>,
    /// Why it does not work, in sentences for people, such as `This needs Stock, which was taken off Variety.`
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub problems: Vec<String>,
    /// The text of `view.toml`, if somebody asked for it: as it was written, with the names that properties have now.
    /// Whoever changes it hands in this text with the version of `view` as `saw`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// Whether this is the reader's own, kept only for them. Then "Yours" stands beside its title.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub yours: bool,
    /// Whether this reader keeps one of their own, so that they may look at it instead. It is true also when `yours`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_mine: bool,
    /// When the view for all changed after this personal one was made, if it did. Its owner may take it or keep theirs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub all_changed: Option<Timestamp>,
}

/// A version that waits, for whoever says yes.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ViewWaits {
    /// The version.
    pub version: Version,
    /// Who wrote it.
    pub by: String,
    /// When.
    pub at: Timestamp,
    /// What it reads, in one sentence.
    pub reads: String,
    /// What it reads that the approved one does not, such as `Supplier of Variety`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reads_more: Vec<String>,
}

/// A view that does not work any more, until somebody changes it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ViewInNeed {
    /// Which one.
    pub view: Key,
    /// What people call it.
    pub title: String,
    /// What it needs, in one sentence.
    pub why: String,
}

/// Something that a person can turn where the view stands.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ShownSetting {
    /// Its name in the file and in the link.
    pub name: String,
    /// What people read beside it.
    pub label: String,
    /// What its values are.
    #[serde(rename = "type")]
    pub kind: FieldKind,
    /// The unit of its numbers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// What there is to choose from.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<String>,
    /// What it is now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub now: Option<Given>,
}

/// One thing to draw. Its words are ready to read, and every `{...}` in them is filled in.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Shown {
    /// How it is drawn.
    pub look: Look,
    /// Words beside it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The number of `number` and `progress`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<ShownValue>,
    /// The whole of which `value` is a part.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub of: Option<ShownValue>,
    /// What each row has, in this order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub columns: Vec<ShownColumn>,
    /// Which of `columns` holds the days of a calendar or a line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<usize>,
    /// The rows, in their order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rows: Vec<ShownRow>,
    /// Each column of a board in its order, also one that is empty. `group` of a row is a place in this list.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<String>,
    /// How many more rows there are.
    #[serde(default, skip_serializing_if = "is_none_more")]
    pub more: usize,
    /// A limit that is drawn through bars or a line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mark: Option<ShownValue>,
    /// The words of `text`, in Markdown. What came from a page is written so that it can only be read as words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The other view of `view`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<Box<ShownView>>,
    /// The file of an `html` look.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// What stands in it.
    #[serde(default, rename = "in", skip_serializing_if = "Vec::is_empty")]
    pub inner: Vec<Shown>,
    /// What must be known to read it right.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<ShownNote>,
}

/// One thing that must be known to read a look right.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ShownNote {
    /// One short sentence, such as `2 pages have a newer value that waits.`
    pub words: String,
    /// The page that it is about, if it is about exactly one and this reader may open that.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<Key>,
}

#[allow(clippy::trivially_copy_pass_by_ref, reason = "serde gives a reference")]
fn is_none_more(more: &usize) -> bool {
    *more == 0
}

/// A property of rows.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ShownColumn {
    /// What people call it now.
    pub name: String,
    /// What its values are.
    #[serde(rename = "type")]
    pub kind: FieldKind,
    /// The unit of its numbers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

/// One row: a page, or a group.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ShownRow {
    /// The page that it opens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<Key>,
    /// The sign that somebody chose for that page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Its colour.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// One for each of `columns`.
    pub cells: Vec<ShownValue>,
    /// In which of `groups` it stands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<usize>,
}

/// One value. Without words it is empty.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ShownValue {
    /// The words. A number is written with a point, and a day as `2026-12-30`: whoever draws it writes it as people do.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub words: Vec<String>,
    /// The unit, if no column says it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// The page that each of the words leads to, if it leads to one that this reader may open.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub leads: Vec<Option<Key>>,
    /// Why there is no value, in words. It is the same for a page that is hidden and one that is not there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// Asks what the scripts of one version are trusted for, and what its page is.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScriptTrustAsk {
    /// The page or view whose scripts are asked about.
    pub key: Key,
    /// The version. Without it, the newest version that stands there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<Version>,
    /// Whether this is an as-of view, where only the viewer's own trust runs scripts.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub as_of: bool,
}

/// Gives or takes back trust in the scripts of one version. Only a person can.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrustSet {
    /// The page or view whose scripts are trusted.
    pub key: Key,
    /// The exact version that is trusted or taken back.
    pub version: Version,
    /// For whom: only me, or everybody who may read.
    #[serde(rename = "for")]
    pub audience: TrustFor,
    /// Whether this gives trust, or takes it back.
    pub trusted: bool,
}

/// What a page in HTML is: a page, or a view in HTML.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScriptKind {
    /// A page in HTML.
    Page,
    /// A view with an `html` look.
    View,
}

/// The trust that one person looks at, and what it lets run.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ScriptTrustShown {
    /// The page or view.
    pub key: Key,
    /// The version that was asked about.
    pub version: Version,
    /// What people call it.
    pub title: String,
    /// Who wrote this version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub made_by: Option<String>,
    /// Whether it is a page in HTML or a view.
    pub kind: ScriptKind,
    /// The addresses that its scripts may reach, or `anywhere`. Empty when there is none.
    pub may_reach: Vec<String>,
    /// What a view reads, by its names in `view.toml`. Empty for a page in HTML.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub reads: BTreeMap<String, ViewRead>,
    /// Whether whoever runs the server switched scripts off for this space or for all.
    pub scripts_off: bool,
    /// Who may trust this version, for themselves and for everybody.
    pub can: ScriptTrustCan,
    /// Whether the viewer gave trust for this version, for themselves or for everybody.
    pub mine: bool,
    /// Whether the viewer gave trust for this version for everybody.
    pub mine_for_everybody: bool,
    /// Who gave trust for everybody, if somebody did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub everybody: Option<ScriptTrustBy>,
    /// Whether the scripts run for this viewer now.
    pub runs: bool,
    /// The decisions about this version, the oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub decisions: Vec<ScriptTrustLine>,
}

/// Who may give trust in this version.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ScriptTrustCan {
    /// Whether this person may trust it for themselves.
    pub me: bool,
    /// Whether this person may trust it for everybody.
    pub everybody: bool,
}

/// Who trusted this version for everybody, and when.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ScriptTrustBy {
    /// The person who gave the trust.
    pub by: Key,
    /// When.
    pub at: Timestamp,
}

/// One decision about the scripts of a version.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ScriptTrustLine {
    /// The version it is about.
    pub version: Version,
    /// Who gave or took back trust.
    pub by: Key,
    /// For whom.
    #[serde(rename = "for")]
    pub audience: TrustFor,
    /// Whether it gives trust or takes it back.
    pub trusted: bool,
    /// When it was written.
    pub at: Timestamp,
}

/// What one named read of a view gives, with the reader's rights.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ViewReadShown {
    /// The view.
    pub view: Key,
    /// The exact version that was read.
    pub version: Version,
    /// The name of the read in `view.toml`.
    pub name: String,
    /// What each cell of a row is, in order.
    pub fields: Vec<ShownColumn>,
    /// The rows, each with the page it came from.
    pub rows: Vec<ShownRow>,
}

#[cfg(test)]
mod tests {
    use serde::de::DeserializeOwned;
    use serde_json::{Value, json};

    use super::*;

    fn same<T: DeserializeOwned + Serialize>(all: &Value, name: &str) {
        let examples = all[name].as_array().unwrap_or_else(|| panic!("no example `{name}`"));
        for example in examples {
            let read: T = serde_json::from_value(example.clone()).unwrap_or_else(|no| panic!("{name}: {no}"));
            assert_eq!(json!(read), *example, "{name}");
        }
    }

    #[test]
    fn the_examples_are_true() {
        let all: Value = serde_json::from_str(include_str!("views/examples.json")).unwrap();
        same::<ViewGuide>(&all, "answer of view.guide");
        same::<TryView>(&all, "POST /v1/ask/view_try");
        same::<TriedView>(&all, "answer of view.try");
        same::<SaveView>(&all, "POST /v1/do/view.save");
        same::<SavedView>(&all, "answer of view.save");
        same::<ApproveView>(&all, "POST /v1/do/view.approve");
        same::<SwitchView>(&all, "POST /v1/do/view.switch");
        same::<AskView>(&all, "POST /v1/ask/view");
        same::<ShownView>(&all, "answer of view.answer");
        same::<ViewList>(&all, "GET /v1/views");
    }
}
