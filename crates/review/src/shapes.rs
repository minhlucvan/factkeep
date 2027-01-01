//! What the pages of the app get, as types, so that a server can describe them too.

use std::collections::BTreeMap;

use factkeep_contract::{
    Act, Canvas, CommitId, Dependency, Evidence, FactId, How, Key, Kind, Period, Place, Ruling, Status,
    Timestamp, Version,
};
use schemars::JsonSchema;
use serde::Serialize;

/// What waits for a person, and what may have to be looked at again.
#[derive(Debug, JsonSchema, Serialize)]
pub struct Home {
    /// It changes with whatever is stored.
    pub mark: String,
    /// Who looks.
    pub by: String,
    /// How many minutes their days are ahead of UTC.
    pub utc_offset: i32,
    /// Each artifact that is not in the trash.
    pub artifacts: Vec<ArtifactLine>,
    /// The first facts that need attention.
    pub facts: Vec<FactLine>,
    /// How many facts need attention.
    pub facts_total: usize,
    /// The first facts that wait for a yes.
    pub waiting: Vec<WaitingFact>,
    /// How many facts wait for a yes.
    pub waiting_total: usize,
    /// The first facts that cannot be read.
    pub cannot_read: Vec<CannotRead>,
    /// How many facts cannot be read.
    pub cannot_read_total: usize,
}

/// One artifact, and how it stands.
#[derive(Debug, JsonSchema, Serialize)]
pub struct ArtifactLine {
    /// What it is, wherever it stands.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<FactId>,
    /// Its name.
    pub key: Key,
    /// Its title, if it can be read.
    pub title: Option<String>,
    /// What it is.
    pub kind: Form,
    /// The newest version.
    pub version: Version,
    /// When that was written.
    pub recorded_at: Timestamp,
    /// Whether a person approved this version.
    pub standing: Stood,
    /// The version that was approved before, if this one waits.
    pub before: Option<Version>,
    /// Whether it came from a folder and nobody ever approved it, so that it counts as it is.
    pub needs_no_yes: bool,
    /// How many decisions could not be trusted.
    pub ignored: usize,
    /// What it rests on and that has moved.
    pub moved: Vec<Key>,
    /// What it rests on and that is wrong or in dispute.
    pub weak: Vec<Key>,
    /// Whether something about it could not be read, so that more can be wrong.
    pub unchecked: bool,
    /// Why it does not count any more.
    pub aside: Option<Status>,
    /// How many comments are open.
    pub open: usize,
}

/// A fact that needs attention.
#[derive(Debug, JsonSchema, Serialize)]
pub struct FactLine {
    /// What it is, wherever it stands.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<FactId>,
    /// Its name.
    pub key: Key,
    /// The newest version.
    pub version: Version,
    /// Its value, cut if it is long.
    pub value: String,
    /// Why it needs attention.
    pub reasons: Vec<String>,
}

/// A fact that waits for a yes.
#[derive(Debug, JsonSchema, Serialize)]
pub struct WaitingFact {
    /// What it is, wherever it stands.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<FactId>,
    /// Its name.
    pub key: Key,
    /// The newest version.
    pub version: Version,
    /// Its value, cut if it is long.
    pub value: String,
    /// When it was written.
    pub recorded_at: Timestamp,
}

/// A fact that cannot be read.
#[derive(Debug, JsonSchema, Serialize)]
pub struct CannotRead {
    /// Its name.
    pub key: Key,
    /// What is wrong, and what to do.
    pub problem: String,
}

/// What a fact holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Form {
    /// A plain value.
    Fact,
    /// Something that cannot be read.
    Unreadable,
    /// A text in Markdown.
    Document,
    /// A page in HTML.
    Page,
    /// A table.
    Table,
    /// JSON.
    Data,
    /// One file.
    File,
    /// A folder of files.
    Folder,
    /// A canvas.
    Canvas,
}

/// How a version stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Stood {
    /// Nobody decided on it.
    Waiting,
    /// A mandate accepted it. No person approved it.
    Accepted,
    /// A person approved it.
    Approved,
    /// A person let work go on with it, and it is not signed yet.
    LetOn,
    /// A person refused it.
    Refused,
}

/// Where the versions of an artifact stand together.
#[derive(Debug, JsonSchema, Serialize)]
pub struct Standings {
    /// Its name.
    pub key: Key,
    /// Its title, if it can be read.
    pub title: Option<String>,
    /// The newest version.
    pub version: Version,
    /// When that was written.
    pub recorded_at: Timestamp,
    /// How the newest version stands.
    pub standing: Stood,
    /// The newest approved version.
    pub approved: Option<Version>,
    /// Whether a person took back every approval.
    pub taken_back: bool,
}

/// Whoever wrote a version said this of themselves: what it is, and the name. Anyone can claim any name.
pub type Wrote = Vec<(String, String)>;

/// One version of a fact, with everything that a person needs to judge it.
#[derive(Debug, JsonSchema, Serialize)]
pub struct ArtifactShown {
    /// Its name.
    pub key: Key,
    /// It changes with everything that is shown here.
    pub mark: String,
    /// Who looks.
    pub by: String,
    /// How many minutes their days are ahead of UTC.
    pub utc_offset: i32,
    /// Whether something underneath could not be read.
    pub unchecked: bool,
    /// Whether it was taken out of the store.
    pub gone: bool,
    /// The title of an artifact, cut if it is long.
    pub title: Option<String>,
    /// Whether the title was cut.
    pub title_cut: bool,
    /// What it is.
    pub kind: Form,
    /// The version that is shown.
    pub version: Version,
    /// The newest version.
    pub latest: Version,
    /// When the shown version was written.
    pub recorded_at: Timestamp,
    /// What it says about itself.
    pub terms: Terms,
    /// How its writer says that it was made. The text does not show that. Nothing proves it, and a yes does not cover it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub made: Option<MadeShown>,
    /// Names exactly what is shown here. A decision names it too, so that it is about nothing else.
    pub shown: String,
    /// How this version stands.
    pub standing: Stood,
    /// The version that was approved before, if this one waits.
    pub before: Option<Version>,
    /// The newest decision that counts.
    pub decision: Option<Decision>,
    /// If it is a mandate: what a yes to it means, in one sentence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lets_through: Option<String>,
    /// What a mandate said about this version: that it accepts it, or why it waits for a person.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ruling: Option<Ruling>,
    /// How many decisions could not be trusted.
    pub ignored: usize,
    /// What it rests on and that has moved.
    pub moved: Vec<Key>,
    /// What it rests on and that is wrong or in dispute.
    pub weak: Vec<Key>,
    /// When it should have been looked at again.
    pub due: Option<Timestamp>,
    /// Each version, the newest first.
    pub versions: Vec<VersionShown>,
    /// The first facts that it rests on, by name.
    pub sources: BTreeMap<Key, SourceShown>,
    /// How many facts it rests on.
    pub sources_total: usize,
    /// What stands behind it outside of the store.
    pub evidence: Vec<Evidence>,
    /// The value of a plain fact, cut if it is long.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// Whether that value was cut.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_cut: Option<bool>,
    /// What stands beside an artifact in words.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The older version that it is compared with.
    pub since: Option<Version>,
    /// What differs from that version besides the content.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub also: Option<Vec<Differs>>,
    /// The first facts here that cannot be read.
    pub cannot_read: Vec<CannotRead>,
    /// How many of them cannot be read.
    pub cannot_read_total: usize,
    /// Why the content cannot be read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unreadable: Option<String>,
    /// How many bytes it has, if that is too much to show.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub too_large: Option<u64>,
    /// Why not all changes are marked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_compared: Option<String>,
    /// Words of the source that the blocks do not show.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left_out: Option<Vec<String>>,
    /// The content, with what changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocks: Option<Vec<BlockShown>>,
    /// Whether the first of these blocks is the fields above the text, as they are or as they were.
    #[serde(skip)]
    pub fields_first: bool,
    /// Whether it is a page that a closed frame can show.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub frame: bool,
    /// What changed in the source of such a page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<SourceChanges>,
    /// The file, if it is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<FileInfo>,
    /// The canvas, if it is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub canvas: Option<Canvas>,
    /// Where the first cited facts stand in the content.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cites: Option<Vec<CiteShown>>,
    /// How many citations are not listed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cites_hidden: Option<usize>,
    /// What is wrong with the citations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problems: Option<Vec<String>>,
    /// The comments. Those of the person are always there.
    pub comments: Vec<CommentShown>,
    /// How many comments of agents are left out.
    pub comments_hidden: usize,
}

/// What a fact says about itself besides its value. An approval covers it.
#[derive(Debug, JsonSchema, Serialize)]
pub struct Terms {
    /// How it came to be known.
    pub kind: Kind,
    /// Whether it can be relied on.
    pub status: Status,
    /// When it is true.
    pub valid: Option<Period>,
    /// When it became public.
    pub public_at: Option<Timestamp>,
    /// When to look at it again.
    pub due: Option<Timestamp>,
}

/// A decision of a person.
#[derive(Debug, JsonSchema, Serialize)]
pub struct Decision {
    /// Yes or no.
    pub act: Option<Act>,
    /// The version that it is about.
    pub version: Option<Version>,
    /// Who decided.
    pub by: Option<String>,
    /// When.
    pub recorded_at: Timestamp,
    /// What they said.
    pub words: String,
}

/// One version in the history.
#[derive(Debug, JsonSchema, Serialize)]
pub struct VersionShown {
    /// Which.
    pub version: Version,
    /// When it was written.
    pub recorded_at: Timestamp,
    /// The last decision on it.
    pub act: Option<Act>,
    /// Who decided.
    pub act_by: Option<String>,
    /// Who wrote it.
    pub wrote: Wrote,
}

/// A fact that something rests on: the version that was used, and what it is now.
#[derive(Debug, JsonSchema, Serialize)]
pub struct SourceShown {
    /// What it is, wherever it stands. Missing if that version is not there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<FactId>,
    /// Its name in the page that rests on it.
    pub key: Key,
    /// Where it stands now. It can have moved since.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stands: Option<Key>,
    /// The version that was used.
    pub version: Version,
    /// Whether that version is not there.
    pub missing: bool,
    /// Why it cannot be read.
    pub problem: Option<String>,
    /// Whether the fact was taken out of the store.
    pub gone: bool,
    /// The newest version.
    pub latest: Option<Version>,
    /// Whether the newest version can be relied on.
    pub status: Option<Status>,
    /// The newest value, cut if it is long.
    pub latest_value: Option<String>,
    /// When that was written.
    pub latest_recorded_at: Option<Timestamp>,
    /// Whether it changed since, or something under it.
    pub moved: bool,
    /// What was used.
    #[serde(flatten)]
    pub used: Option<UsedShown>,
}

/// How a version was made, as its writer says.
#[derive(Debug, JsonSchema, Serialize)]
pub struct MadeShown {
    /// The kind of it.
    pub how: How,
    /// The formula, the query, or the name of the step.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub words: Option<String>,
    /// When the query asked a source outside.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<Timestamp>,
    /// Up to which commit the query saw this store.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commit: Option<CommitId>,
    /// The file that holds the script.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// The fact that holds the script, or the playbook.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by: Option<MadeBy>,
}

/// The script or the playbook that made a version.
#[derive(Debug, JsonSchema, Serialize)]
pub struct MadeBy {
    /// Where it stands now.
    pub key: Key,
    /// The version that was used.
    pub version: Version,
    /// Whether there is a newer version. That makes nothing stale.
    pub newer: bool,
}

/// The version of a fact that was used.
#[derive(Debug, JsonSchema, Serialize)]
pub struct UsedShown {
    /// Who wrote it.
    pub wrote: Wrote,
    /// Its value, or the title of an artifact.
    pub value: String,
    /// What it says about itself.
    pub terms: Terms,
    /// What it says in words, cut if it is long.
    pub text: String,
    /// Whether it is an artifact.
    pub artifact: bool,
    /// When it was written.
    pub recorded_at: Timestamp,
    /// What stands behind it outside of the store.
    pub evidence: Vec<Evidence>,
    /// What it rests on itself.
    pub rests_on: Vec<Dependency>,
}

/// Something that is not the same in two versions.
#[derive(Debug, JsonSchema, Serialize)]
pub struct Differs {
    /// What it is, in words.
    pub name: String,
    /// What it was.
    pub was: String,
    /// What it is.
    pub now: String,
}

/// What became of a part since the older version. A part without it is the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Change {
    /// It was not there.
    New,
    /// It is not there any more.
    Gone,
    /// It is another.
    Changed,
}

/// The place of a look in a text: where it starts and ends in units of UTF-16, what it is, and where a link leads.
#[derive(Debug, JsonSchema, Serialize)]
#[serde(untagged)]
pub enum MarkShown {
    /// `strong`, `em`, `code` or `s`.
    Look(usize, usize, &'static str),
    /// `link`, and the address.
    Link(usize, usize, &'static str, String),
}

/// A text with its looks.
#[derive(Debug, JsonSchema, Serialize)]
pub struct TextShown {
    /// The words.
    pub text: String,
    /// How parts of them look.
    pub marks: Vec<MarkShown>,
}

/// One block of the content, such as a paragraph or a table.
#[derive(Debug, JsonSchema, Serialize)]
pub struct BlockShown {
    /// Its number in this version. A block that is gone has none.
    pub n: Option<usize>,
    /// Its words.
    #[serde(flatten)]
    pub text: TextShown,
    /// What it is.
    #[serde(flatten)]
    pub shape: ShapeShown,
    /// What became of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change: Option<Change>,
    /// What changed in it, if it is a table.
    #[serde(flatten)]
    pub table: Option<TableChange>,
    /// What changed in it, if it is a chart.
    #[serde(flatten)]
    pub chart: Option<ChartChange>,
    /// What changed in it, if it is a text.
    #[serde(flatten)]
    pub words: Option<WordsChange>,
}

/// What a block is.
#[derive(Debug, JsonSchema, Serialize)]
#[serde(tag = "shape", rename_all = "snake_case")]
pub enum ShapeShown {
    /// A heading.
    Heading {
        /// From 1 to 6.
        level: u8,
    },
    /// A paragraph.
    Paragraph,
    /// An item of a list.
    Item {
        /// How far in it is, from 1.
        depth: usize,
        /// The bullet or number. It is empty for a further paragraph of the same item.
        marker: String,
    },
    /// A quotation.
    Quote,
    /// Text exactly as it is written.
    Code {
        /// Why it is shown as text, if it was meant to be a chart.
        problem: Option<String>,
    },
    /// A line across.
    Rule,
    /// A table.
    Table {
        /// The nearest heading above it.
        heading: Option<String>,
        /// The names of the columns.
        columns: Vec<String>,
        /// The rows. The first cell is the name of the row.
        rows: Vec<Vec<String>>,
    },
    /// A chart of a table.
    Chart {
        /// A line through the points. Otherwise there is one bar for each row.
        line: bool,
        /// The column that names each point.
        label: String,
        /// The column with the numbers.
        value: String,
        /// The number of the block with the table.
        table: usize,
        /// The label and the number of each row.
        points: Vec<(String, f64)>,
    },
}

/// What changed in a table.
#[derive(Debug, JsonSchema, Serialize)]
pub struct TableChange {
    /// The row and the column of each cell that changed, and what stood there before.
    pub cells: Vec<(usize, usize, String)>,
    /// The rows that are new.
    pub new_rows: Vec<usize>,
    /// The rows that are gone.
    pub gone_rows: Vec<Vec<String>>,
    /// The columns that are new.
    pub new_columns: Vec<usize>,
    /// The names of the columns that are gone.
    pub gone_columns: Vec<String>,
    /// What stands in another order: rows, columns or both.
    pub reordered: Option<&'static str>,
}

/// What only a chart shows and not its table.
#[derive(Debug, JsonSchema, Serialize)]
pub struct ChartChange {
    /// Whether it shows another table.
    pub other_table: bool,
    /// How it was drawn before, in words.
    pub drawn_before: Option<&'static str>,
}

/// What changed in a text. Each part is given by its start and its end in units of UTF-16.
#[derive(Debug, JsonSchema, Serialize)]
pub struct WordsChange {
    /// The new parts.
    pub ins: Vec<[usize; 2]>,
    /// The text before.
    pub was: TextBefore,
}

/// A text as it was before.
#[derive(Debug, JsonSchema, Serialize)]
pub struct TextBefore {
    /// The words then.
    #[serde(flatten)]
    pub text: TextShown,
    /// The parts that are gone.
    pub del: Vec<[usize; 2]>,
}

/// The first lines of a source that changed.
#[derive(Debug, JsonSchema, Serialize)]
pub struct SourceChanges {
    /// The lines.
    pub lines: Vec<BlockShown>,
    /// How many lines changed.
    pub total: usize,
}

/// How a file can be shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ShownAs {
    /// As an image.
    Image,
    /// In a closed frame.
    Frame,
    /// As blocks of text.
    Text,
    /// Not at all: it can only be saved.
    None,
}

/// A file.
#[derive(Debug, JsonSchema, Serialize)]
pub struct FileInfo {
    /// Its name.
    pub name: String,
    /// The type that its writer named.
    pub media: String,
    /// How many bytes it has.
    pub size: u64,
    /// How it can be shown.
    pub show: ShownAs,
    /// Whether nothing but its bytes differs from the older version. Whoever can mark that in the file itself needs no
    /// warning in `not_compared`.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub only_bytes: bool,
}

/// A cited fact, and where it stands.
#[derive(Debug, JsonSchema, Serialize)]
pub struct CiteShown {
    /// The fact.
    pub key: Key,
    /// The place as the writer named it.
    pub at: Place,
    /// The place in the blocks, if it is found.
    pub spot: Option<SpotShown>,
}

/// A place in the blocks.
#[derive(Clone, Debug, JsonSchema, Serialize)]
#[serde(untagged)]
pub enum SpotShown {
    /// Some words of a block.
    Words {
        /// The number of the block.
        block: usize,
        /// Where they start, in units of UTF-16.
        start: usize,
        /// Where they end.
        end: usize,
    },
    /// One cell of a table.
    Cell {
        /// The number of the block.
        block: usize,
        /// The number of the row.
        row: usize,
        /// The number of the column.
        column: usize,
    },
    /// A part of a page.
    Element {
        /// It is always `true`.
        element: bool,
    },
}

/// A comment, as it was first written.
#[derive(Debug, JsonSchema, Serialize)]
pub struct CommentShown {
    /// Its name.
    pub key: Key,
    /// The person who wrote it. An agent has none.
    pub by: Option<String>,
    /// Whether a person wrote it.
    pub yours: bool,
    /// What it says.
    pub words: String,
    /// The version that it is about.
    pub version: Version,
    /// When it was written.
    pub recorded_at: Timestamp,
    /// Who wrote it.
    pub wrote: Wrote,
    /// Whether it still waits for something.
    pub open: bool,
    /// The place as it was named.
    pub at: Option<Place>,
    /// Where that place is.
    #[serde(flatten)]
    pub found: Option<PlaceShown>,
}

/// Where the place of a comment is in the version that is shown.
#[derive(Debug, JsonSchema, Serialize)]
pub struct PlaceShown {
    /// Whether it is not there any more.
    pub lost: bool,
    /// What stood there.
    pub then: Option<String>,
    /// What stands there.
    pub now: Option<String>,
    /// The place in the blocks.
    pub spot: Option<SpotShown>,
}

/// One file of a folder, and how it differs from an older version.
#[derive(Debug, JsonSchema, Serialize)]
pub struct FileShown {
    /// Where it stands in the folder.
    pub path: String,
    /// How many bytes it has.
    pub size: u64,
    /// What became of it since the older version.
    pub change: Option<Change>,
    /// How it can be shown.
    pub show: ShownAs,
    /// Whether it is too large to show.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub too_large: bool,
    /// Words of the source that the blocks do not show.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub left_out: Option<Vec<String>>,
    /// The content of a text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocks: Option<Vec<BlockShown>>,
    /// What changed in the source of a page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<SourceChanges>,
    /// Why not all changes are marked.
    pub not_compared: Option<String>,
}
