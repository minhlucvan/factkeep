//! What someone does with one page: writing it, judging it, and putting an answer into it.
//!
//! A page is named by its `id` or by its `key`. If both come, they must mean the same page.

use factkeep_contract::{Act, Dependency, Face, FactId, Key, Place, Version};
use schemars::JsonSchema;
use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use super::{Edit, LockedPage, StepAt, Unfit};

/// The words of [`address`] before the address itself. Whoever reads them can look for the page that was meant.
pub const NO_ADDRESS: &str = "no page can have the address `";

/// Reads the address of a page that is there already. If none can be like that, it says so in words of its own,
/// because people take over accents and capitals from the title.
///
/// # Errors
/// If it is no text, or no address.
pub fn address<'de, D: Deserializer<'de>>(from: D) -> Result<Option<Key>, D::Error> {
    let Some(text) = Option::<String>::deserialize(from)? else { return Ok(None) };
    Key::parse(&text).map(Some).map_err(|_| {
        let start: String = text.chars().take(LONGEST).collect();
        D::Error::custom(format!("{NO_ADDRESS}{start}`"))
    })
}

/// The most letters of a wrong address that are said again.
const LONGEST: usize = 200;

/// One page, at one version.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct PageAt {
    /// What the page is, wherever it stands.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<FactId>,
    /// Where it stands now.
    pub key: Key,
    /// The version.
    pub version: Version,
}

/// Writes a page. Exactly one of `text`, `parts` and `edits` says what stands there.
#[derive(Clone, Debug, Default, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavePage {
    /// What the page is.
    #[serde(default)]
    pub id: Option<FactId>,
    /// Where it stands, or where a new one shall stand.
    #[serde(default)]
    pub key: Option<Key>,
    /// The version that was read, or nothing for a new page.
    #[serde(default)]
    pub saw: Option<Version>,
    /// A new title. Without it the page keeps its own. It does not go with `edits`.
    #[serde(default)]
    pub title: Option<String>,
    /// The whole text in Markdown. If someone else saved meanwhile, both changes are joined, or both are shown.
    #[serde(default)]
    pub text: Option<String>,
    /// The same from the editor of the app: for each part, `same` or what stands there now.
    #[serde(default)]
    pub parts: Option<Value>,
    /// Old words and new words. The page must still be at the version that was read.
    #[serde(default)]
    pub edits: Option<Vec<Edit>>,
}

/// A page that was saved.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct SavedPage {
    /// The page as it is now.
    #[serde(flatten)]
    pub page: PageAt,
    /// Whether there is a new version. If the page said this already, there is none.
    pub written: bool,
    /// Whether someone else had saved it meanwhile, so that the page holds both changes.
    pub joined: bool,
    /// Who locked the page, if an agent wrote it all the same. Nothing is refused for it: tell a person about the change,
    /// or take it back if nobody asked for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locked: Option<LockedPage>,
    /// The values that the kind of the page does not take. The page keeps the value that stood there before, and all else
    /// is saved.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_taken: Vec<Unfit>,
}

/// A yes or a no.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    /// Yes, to exactly this version.
    Approve,
    /// No.
    Refuse,
}

impl From<Verdict> for Act {
    fn from(verdict: Verdict) -> Self {
        match verdict {
            Verdict::Approve => Self::Approve,
            Verdict::Refuse => Self::Refuse,
        }
    }
}

/// Decides on one exact version of a page, or of a draft, which a yes puts in its place.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecidePage {
    /// What the page is.
    #[serde(default)]
    pub id: Option<FactId>,
    /// Where it stands. A draft has a key of its own.
    #[serde(default, deserialize_with = "address")]
    pub key: Option<Key>,
    /// The version that was read.
    pub saw: Version,
    /// Yes or no.
    pub act: Verdict,
    /// The words. A yes needs none, and neither does a no if the same person has an open comment on that version.
    #[serde(default)]
    pub text: String,
    /// What was on the screen, as `review.shown` of the page says. With it, the decision holds only if that version is
    /// the newest and nothing that was shown has changed. Send it if a person decides on what they see.
    #[serde(default)]
    pub shown: Option<String>,
    /// Only with a yes to a page that is out of date: what moved below it, each at the version that was shown, as
    /// `moved` of the page says. The yes then also says that the page is still right. It is refused if anything else
    /// moved. Without it, such a page stays out of date.
    #[serde(default)]
    pub moved: Option<Vec<Dependency>>,
    /// Where a draft goes with this yes. Without it, where its agent suggested.
    #[serde(default)]
    pub place: Option<Key>,
    /// Whether an approved draft stays with its task and goes nowhere.
    #[serde(default)]
    pub leave: bool,
}

/// What a decision did.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct DecidedPage {
    /// What was decided on.
    #[serde(flatten)]
    pub page: PageAt,
    /// The decision, or nothing if it was decided like that already.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decision: Option<Dependency>,
    /// The page that this yes made of a draft.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stands: Option<PageAt>,
    /// The steps that this no opened again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub opened: Vec<StepAt>,
    /// The steps that had begun already, so nothing was opened again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub begun: Vec<StepAt>,
    /// The other tasks that this no opened again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub opened_tasks: Vec<Key>,
    /// The tasks that had begun already, so the one before them was not opened again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub begun_tasks: Vec<Key>,
    /// The mandates that this yes to a plugin handed in. Each waits for a yes of its own.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mandates: Vec<PageAt>,
    /// What did not work after the decision. The decision counts all the same.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
}

/// The version that is approved now.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct ConfirmedPage {
    /// Which one it is.
    #[serde(flatten)]
    pub page: PageAt,
    /// What did not work after the yes. The yes counts all the same.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub problem: Option<String>,
}

/// Says something about one exact version of a page.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommentPage {
    /// What the page is.
    #[serde(default)]
    pub id: Option<FactId>,
    /// Where it stands.
    #[serde(default, deserialize_with = "address")]
    pub key: Option<Key>,
    /// The version that was read.
    pub saw: Version,
    /// The words.
    pub text: String,
    /// Where in the page, if it is about one place.
    #[serde(default)]
    pub at: Option<Place>,
    /// What was on the screen, as `review.shown` of the page says. With it, a page that changed in place is refused.
    #[serde(default)]
    pub shown: Option<String>,
}

/// A comment that was made.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct CommentedPage {
    /// What it is about.
    #[serde(flatten)]
    pub page: PageAt,
    /// The key of the comment. Name it to settle it.
    pub comment: Key,
}

/// Closes a comment.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettleComment {
    /// Its key.
    pub comment: Key,
}

/// Says that an approved page is still right, though something under it moved.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StillRight {
    /// What the page is.
    #[serde(default)]
    pub id: Option<FactId>,
    /// Where it stands.
    #[serde(default, deserialize_with = "address")]
    pub key: Option<Key>,
    /// The version that was read.
    pub saw: Version,
    /// What it rests on and that has moved, each at the version whose value was read.
    pub moved: Vec<Dependency>,
}

/// Moves a page to the trash, or takes it out again.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TurnPage {
    /// What the page is.
    #[serde(default)]
    pub id: Option<FactId>,
    /// Where it stands.
    #[serde(default, deserialize_with = "address")]
    pub key: Option<Key>,
    /// The version that was read.
    pub saw: Version,
}

/// Moves a page or a folder with all that lies below it, and with the comments, decisions and views of each page.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MovePlace {
    /// Where it stands.
    pub key: Key,
    /// Its whole new address. Nothing may stand there, or below it, also not in the trash.
    pub to: Key,
}

/// What moved.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct MovedPlace {
    /// Each page at its new address. None of them has a new version.
    pub moved: Vec<PageAt>,
    /// Those whose yes does not count at the new address, because agents work by what stands there.
    pub needs_yes: Vec<Key>,
    /// Open tasks that belong at the old address or below it. The place of a task never follows, so whoever does one
    /// writes there.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tasks: Vec<Key>,
    /// Mandates that work for one of these pages now and did not before: agents may do more with it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mandates_new: Vec<Key>,
    /// Mandates that worked for one of these pages before and do not now.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mandates_gone: Vec<Key>,
    /// The files of a folder outside that some of these pages are. They move too, when that folder is next in step.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<String>,
    /// Pages that somebody wrote at the old address while this went on. They are there still.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stayed: Vec<Key>,
}

/// Puts a page or a folder with all that lies below it into the trash.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrashPlace {
    /// Where it stands.
    pub key: Key,
}

/// Takes pages out of the trash together, such as all that one action put there.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RestorePlace {
    /// Each page, at the version that was read.
    pub pages: Vec<PageAt>,
}

/// The pages that went to the trash, or came out of it, each at its new version.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct TurnedPlace {
    /// They are in the order of their addresses.
    pub pages: Vec<PageAt>,
    /// Those that stay where they are until a person says yes in Today, each at the version that asks.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waits: Vec<PageAt>,
}

/// One page that went to the trash, or came out of it, at its new version.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct TurnedPage {
    /// The page.
    #[serde(flatten)]
    pub page: PageAt,
    /// Whether it stays where it is until a person says yes in Today. This version only asks for it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub waits: bool,
}

/// Gives a page another sign, colour and cover. Every other byte of it stays.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetLook {
    /// What the page is.
    #[serde(default)]
    pub id: Option<FactId>,
    /// Where it stands.
    #[serde(default, deserialize_with = "address")]
    pub key: Option<Key>,
    /// How it looked when it was read. If it looks different now, it is refused as `both`.
    #[serde(default)]
    pub was: Face,
    /// The whole look from now on. For what is missing, the rule of the app counts again.
    pub now: Face,
}

/// Puts another value in one property of a page. Every other byte of it stays.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetProperty {
    /// What the page is.
    #[serde(default)]
    pub id: Option<FactId>,
    /// Where it stands.
    #[serde(default, deserialize_with = "address")]
    pub key: Option<Key>,
    /// The property.
    pub name: String,
    /// The place whose collection is looked at. Without it, the nearest one above the page counts.
    #[serde(default, rename = "in")]
    pub place: Option<Key>,
    /// What stood there when it was read: nothing, one value, or several. If something else stands there now, it is
    /// refused as `both`.
    #[serde(default)]
    pub was: Value,
    /// What shall stand there: nothing, one text, or a list of texts.
    #[serde(default)]
    pub now: Value,
    /// From what the value comes, in your own words, such as `the count of 3 February`. People read it beside the value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
}

/// Asks for a page of HTML, or an image, to show it in a closed frame.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShowPage {
    /// What the page is.
    #[serde(default)]
    pub id: Option<FactId>,
    /// Where it stands.
    #[serde(default, deserialize_with = "address")]
    pub key: Option<Key>,
    /// The version to show.
    pub version: Version,
    /// The file, if it is a folder.
    #[serde(default)]
    pub path: Option<String>,
}

/// Where a frame finds what it shows.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Framed {
    /// An address in this space. It ends once many others were asked for.
    pub frame: String,
}

/// Keeps a page or a folder at hand, or lets it go. Only for a person with their own key or browser.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeepAtHand {
    /// What the page is.
    #[serde(default)]
    pub id: Option<FactId>,
    /// Where the page or the folder stands.
    #[serde(default, deserialize_with = "address")]
    pub key: Option<Key>,
    /// Whether to keep it.
    pub keep: bool,
}

/// Puts the answer to a question into its page, as a new version by whoever asks. Only a person does this.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeepAnswer {
    /// The question.
    pub question: Key,
    /// Its version.
    pub saw: Version,
    /// The version of the page that was read.
    pub page: Version,
    /// The whole new text of the page. Without it, the answer goes to the end, and all that stands there stays as it is.
    #[serde(default)]
    pub text: Option<String>,
}
