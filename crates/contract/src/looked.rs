//! What a person sees of a file for Excel, Word or PowerPoint, place by place, and what they do not see of it.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[allow(clippy::trivially_copy_pass_by_ref, reason = "serde asks for it")]
fn is_none(count: &usize) -> bool {
    *count == 0
}

#[allow(clippy::trivially_copy_pass_by_ref, reason = "serde asks for it")]
fn is_not(is: &bool) -> bool {
    !*is
}

/// What can be seen of one file. It holds words and never the file, so whoever shows it opens no Office file.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct FileLook {
    /// Its name or path, only to show.
    pub name: String,
    /// The SHA-256 of its bytes, if they are kept outside the fact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    /// How many bytes it has.
    pub size: u64,
    /// What it is.
    pub kind: LookedKind,
    /// Why nothing of it can be shown. Then only the download is left.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unopened: Option<Unopened>,
    /// The sheets of a workbook, in their order. Those that are gone come last.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sheets: Vec<LookedSheet>,
    /// The slides of a presentation, in the order of the show.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub slides: Vec<LookedSlide>,
    /// The sheet whose cells these are.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sheet: Option<String>,
    /// How many cells or paragraphs stand before the first one here.
    #[serde(default, skip_serializing_if = "is_none")]
    pub from: usize,
    /// The cells of the sheet that hold something, row by row.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cells: Vec<LookedCell>,
    /// The paragraphs of a document or of all slides, in order. Empty ones are left out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paragraphs: Vec<LookedParagraph>,
    /// Where the next part begins, for `from`. Nothing if this is the end.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<usize>,
    /// What the file has and nobody sees here. Name it before you ask for a yes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_shown: Vec<NotShown>,
    /// Whether it is signed.
    #[serde(default, skip_serializing_if = "is_not")]
    pub signed: bool,
    /// How much of its words a search finds.
    pub search: InSearch,
    /// Why nobody can say what changed, although somebody asked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub not_compared: Option<NotCompared>,
    /// What changed since the older version without a mark on a cell or a paragraph. Name it before you ask for a yes.
    /// It is empty if nothing else changed, and missing if nothing was compared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unseen_changes: Option<Vec<UnseenChange>>,
}

/// Something that changed and has no mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct UnseenChange {
    /// What it is.
    pub what: UnseenKind,
    /// Whether it is new, changed or gone. It is never `follows`.
    pub change: LookedChange,
    /// How many, for charts, pictures and files inside.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
}

/// The kinds of things that can change without a mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnseenKind {
    /// How something looks: bold, colours, the form of a number, widths, the place of a text box.
    Formatting,
    /// Whether a sheet, a row, a column or a slide is hidden.
    Hidden,
    /// Comments, or the words that they belong to.
    Comment,
    /// Tracked changes: what they took out, who made them, or that somebody accepted them.
    TrackedChange,
    /// A chart, or its place.
    Chart,
    /// A picture, a sound or a film, or its place.
    Picture,
    /// A shape, or its place.
    Drawing,
    /// A pivot table or its data.
    Pivot,
    /// Another file inside this one.
    FileInside,
    /// Macros.
    Macro,
    /// Where a link leads that goes out of the file.
    LinkOutside,
    /// Something else in the file, such as another order, or a chart that shows other rows.
    Other,
}

/// What a file is, by its content for Office files and by its name for all others.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LookedKind {
    /// An Excel workbook.
    Excel,
    /// A Word document. What is shown is a simple view: pictures, colours and places are missing.
    Word,
    /// A PowerPoint presentation, as a simple view too.
    #[serde(rename = "powerpoint")]
    PowerPoint,
    /// An Office file that could not be opened.
    Office,
    /// A PDF. The browser opens it, in a closed frame.
    Pdf,
    /// Something else, which other parts of the app show.
    Other,
}

/// Why a file was not opened.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct Unopened {
    /// The reason.
    pub why: UnopenedWhy,
    /// The same in words, with what to do next.
    pub says: String,
}

/// The reasons why a file is not opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnopenedWhy {
    /// It is over a limit.
    TooLarge,
    /// It needs a password.
    Locked,
    /// It is from before 2007, or a binary one.
    Old,
    /// It is damaged, or no Office file at all.
    Damaged,
}

/// How much of the words of a file a search finds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InSearch {
    /// All words that are shown here.
    All,
    /// Only those at the beginning, because there are too many.
    Beginning,
    /// None.
    Nothing,
}

/// Why two versions of a file were not compared.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotCompared {
    /// The older version of the page did not have this file.
    New,
    /// It was a file of another kind.
    OtherKind,
    /// The older one cannot be opened.
    OldUnopened,
}

/// A sheet of a workbook.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct LookedSheet {
    /// Its name.
    pub name: String,
    /// Whether Excel hides it. Its cells can be seen here.
    #[serde(default, skip_serializing_if = "is_not")]
    pub hidden: bool,
    /// How many cells hold something.
    pub cells: usize,
    /// How many of them hold a formula.
    #[serde(default, skip_serializing_if = "is_none")]
    pub formulas: usize,
    /// How many cells are new, changed or gone, without those that only follow from others.
    #[serde(default, skip_serializing_if = "is_none")]
    pub changed: usize,
    /// Whether only the older version has it.
    #[serde(default, skip_serializing_if = "is_not")]
    pub gone: bool,
}

/// A slide of a presentation.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct LookedSlide {
    /// Its number in the show, from 1.
    pub number: u32,
    /// Its title, if it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Whether the show leaves it out.
    #[serde(default, skip_serializing_if = "is_not")]
    pub hidden: bool,
}

/// What an older version had at a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LookedChange {
    /// Nothing stood there.
    New,
    /// Something else stood there, and `was` says what.
    Changed,
    /// The formula is the same and has another result, because something else changed.
    Follows,
    /// It is only in the older version, and `was` says what stood there.
    Gone,
}

/// A cell that holds something.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct LookedCell {
    /// Its address in the sheet, such as `B7`.
    pub at: String,
    /// Its row, from 1.
    pub row: u32,
    /// Its column, from 1.
    pub column: u32,
    /// What it shows. Nothing if it is a formula that nobody calculated yet, or if it is gone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shows: Option<String>,
    /// Whether that is a number, a date or the like, and no words.
    #[serde(default, skip_serializing_if = "is_not")]
    pub is_value: bool,
    /// Its formula, without the `=`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub formula: Option<String>,
    /// What changed here since the older version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change: Option<LookedChange>,
    /// What it showed in the older version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub was: Option<String>,
    /// The formula of the older version, if it was another one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub was_formula: Option<String>,
    /// Whether something of it is cut, because it is very long.
    #[serde(default, skip_serializing_if = "is_not")]
    pub cut: bool,
}

/// A paragraph with words.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct LookedParagraph {
    /// Where it stands, such as `paragraph 3` or `slide 2, paragraph 1`. One that is gone has its place in the older
    /// version, so two can have the same.
    pub at: String,
    /// The text that it belongs to.
    pub area: LookedArea,
    /// The slide that it stands on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slide: Option<u32>,
    /// Its level from 1, if it is a heading.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<u8>,
    /// The cell of a table that it stands in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub table: Option<InTable>,
    /// Its words. Nothing if it is gone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shows: Option<String>,
    /// What changed here since the older version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub change: Option<LookedChange>,
    /// Its words in the older version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub was: Option<String>,
    /// Whether something of it is cut, because it is very long.
    #[serde(default, skip_serializing_if = "is_not")]
    pub cut: bool,
}

/// The text of a file that a paragraph belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LookedArea {
    /// The text itself.
    Body,
    /// What stands above each page.
    Header,
    /// What stands below each page.
    Footer,
    /// The notes at the foot of a page.
    Footnotes,
    /// The notes at the end.
    Endnotes,
    /// A slide.
    Slide,
    /// The notes for whoever speaks.
    SlideNotes,
}

/// A cell of a table in a text. All numbers count from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, JsonSchema, Serialize, Deserialize)]
pub struct InTable {
    /// Which table of its text. One inside a cell belongs to the table around it.
    pub number: u32,
    /// The row.
    pub row: u32,
    /// The column. A cell that is wider than one has its first.
    pub column: u32,
}

/// Something that a file has and that is not shown.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub struct NotShown {
    /// What it is.
    pub what: NotShownKind,
    /// How many there are, if that can be told.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
    /// The parts of the package that hold it, at most ten.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<String>,
}

/// The kinds of things that are not shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotShownKind {
    /// Comments and notes that somebody put beside the text.
    Comment,
    /// Words that a tracked change took out. Those that one put in are shown as if they were accepted.
    TrackedChange,
    /// A chart.
    Chart,
    /// A picture, a sound or a film.
    Picture,
    /// Shapes, which can hold words.
    Drawing,
    /// A pivot table with its data. The cells that it filled are shown.
    Pivot,
    /// Another file inside this one.
    FileInside,
    /// Macros. They never run here.
    Macro,
    /// Formulas without a result, until Excel opens the file.
    NoResult,
    /// Links that lead out of the file. None is ever followed.
    LinkOutside,
    /// Other parts, which seldom hold words for people.
    Other,
}
