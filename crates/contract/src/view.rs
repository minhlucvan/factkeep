//! A view as its file says it: what it reads, what it works out, and how it looks. Nothing in it is code.
//!
//! It is the `view.toml` of the folder below `views/`. Whether it can be says `view_faults` in `factkeep-core`.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Number;

use crate::{FieldKind, Test};

/// The file of a view.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewFile {
    /// [`ViewFile::FORMAT`].
    pub view: u64,
    /// What people call it.
    pub title: String,
    /// The kind on top of whose pages it stands, such as `variety`. Then `{this.Stock}` is the Stock of the open page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top_of: Option<String>,
    /// The kind of the pages on which people put it by hand, one by one. It says the same as `top_of` of `{this.Stock}`, and
    /// puts the view nowhere. `{this}` alone needs neither.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<String>,
    /// What a person can turn where it stands, by a name that is free.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub can_set: BTreeMap<String, ViewSetting>,
    /// What it reads, by a name that is free.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub read: BTreeMap<String, ViewRead>,
    /// What it works out, by a name that is free.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub work: BTreeMap<String, ViewWork>,
    /// What people see, from the top down.
    pub show: Vec<Show>,
    /// The addresses that the scripts of this view may reach. Nothing if it is missing. `"anywhere"` means any address.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub may_reach: Vec<String>,
}

/// Something that a person can turn.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewSetting {
    /// What its values are.
    #[serde(rename = "type")]
    pub kind: FieldKind,
    /// What people read beside it. Without it they read its name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The unit of its numbers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// What there is to choose from.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<String>,
    /// Its value until somebody turns it. Without one, a condition that asks for it does not count until then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<Given>,
}

/// One read. It names where the rows come from: a kind, a place, both of these, `from`, or another read.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewRead {
    /// Pages of this kind, such as `variety`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Only what stands below this place. `/` is the whole space.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub below: Option<String>,
    /// Something else than pages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<ReadFrom>,
    /// The rows of another read of this view.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read: Option<String>,
    /// How these pages went over time. Then a row is one page on one day, and `page.day` is that day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub over: Option<ViewOver>,
    /// Which rows. All of these must hold.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub only: Vec<ViewAsk>,
    /// The order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort: Option<ViewSort>,
    /// What it gives of each row, by the words that people read. It gives nothing else.
    pub fields: Vec<String>,
}

/// The days on which a read looks at its pages.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewOver {
    /// How far the days are apart.
    pub every: Every,
    /// How many days, such as `12` or `"{months}"`. The last one is today, and each one before it is the end of a day, a
    /// week or a month.
    pub last: Given,
}

/// How far two days of a chart over time are apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Every {
    /// Each day.
    Day,
    /// The end of each week, a Sunday.
    Week,
    /// The end of each month.
    Month,
}

/// What a read takes that is no page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReadFrom {
    /// Things to do.
    Tasks,
    /// What was done, by whom and when.
    Journal,
    /// Facts below a place, each with its value and its day.
    Facts,
}

impl ReadFrom {
    /// The word for it in the file.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Tasks => "tasks",
            Self::Journal => "journal",
            Self::Facts => "facts",
        }
    }
}

/// A condition: one property is as wanted, or `any` of several is.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewAsk {
    /// The property, by the word that people read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub property: Option<String>,
    /// What must hold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub test: Option<Test>,
    /// What it is compared with. It can be something that the view knows, such as `{below}`, `{this}` or `{today+30}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<Given>,
    /// At least one of these holds. Then nothing else stands here.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub any: Vec<ViewAsk>,
}

/// The order of a read.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewSort {
    /// The property, by the word that people read.
    pub property: String,
    /// Whether the largest comes first.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub down: bool,
}

/// One thing that is worked out: a number, or one for each group if there is a `by`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewWork {
    /// The read whose rows count.
    pub of: String,
    /// What is worked out.
    pub how: WorkHow,
    /// The property that is added up, by the word that people read. A count needs none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    /// The property that makes the groups.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    /// How long a group is, if `by` is a day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub each: Option<Each>,
}

/// What can be worked out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkHow {
    /// How many rows.
    Count,
    /// All together.
    Sum,
    /// The sum by the number of rows that have a value.
    Average,
    /// The least, or the first day.
    Smallest,
    /// The most, or the last day.
    Largest,
    /// How much of the whole each group is, in percent. The whole is the sum of `field`, or the number of rows.
    Share,
}

impl WorkHow {
    /// The word for it in the file.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Count => "count",
            Self::Sum => "sum",
            Self::Average => "average",
            Self::Smallest => "smallest",
            Self::Largest => "largest",
            Self::Share => "share",
        }
    }
}

/// How long a group of days is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Each {
    /// One day.
    Day,
    /// From Monday to Sunday.
    Week,
    /// One month.
    Month,
    /// One year.
    Year,
}

/// One thing that people see. Which of these words a look has says `view_faults` in `factkeep-core`. It is one shape and
/// not one for each look, so that a wrong word is told with its line.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Show {
    /// How it is drawn.
    pub look: Look,
    /// Words beside it. They may hold something that the view knows, such as `{days}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The number, such as `{count}` or `{this.Stock}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// The whole of which `value` is a part.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub of: Option<Given>,
    /// The read, or what was worked out for each group.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rows: Option<String>,
    /// What to show of each row, in this order. Without it, all that the read gives. For bars and a line it is the number.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<String>,
    /// The property that makes the columns of a board, or the days of a calendar or a line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    /// How many rows at most. Those left out are counted below, and never left out of a sum.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub most: Option<u32>,
    /// A limit that is drawn through bars or a line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mark: Option<Given>,
    /// Words of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The file of an `html` look, such as `index.html`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// The name of another view.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view: Option<String>,
    /// What is set in the other view.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub set: BTreeMap<String, Given>,
    /// What stands in it.
    #[serde(default, rename = "in", skip_serializing_if = "Vec::is_empty")]
    pub inner: Vec<Show>,
}

/// A way to draw something. We make them all.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Look {
    /// One number or day, large.
    Number,
    /// Rows and columns.
    Table,
    /// One column for each group.
    Board,
    /// Cards.
    Cards,
    /// One line for each row.
    List,
    /// The days of a month.
    Calendar,
    /// One bar for each row or group.
    Bars,
    /// A line through days.
    Line,
    /// How much of a whole.
    Progress,
    /// Words.
    Text,
    /// Others side by side.
    Columns,
    /// Others below each other.
    Stack,
    /// Another view.
    View,
    /// A page in HTML from a file of the view.
    Html,
}

impl Look {
    /// The word for it in the file.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Number => "number",
            Self::Table => "table",
            Self::Board => "board",
            Self::Cards => "cards",
            Self::List => "list",
            Self::Calendar => "calendar",
            Self::Bars => "bars",
            Self::Line => "line",
            Self::Progress => "progress",
            Self::Text => "text",
            Self::Columns => "columns",
            Self::Stack => "stack",
            Self::View => "view",
            Self::Html => "html",
        }
    }
}

/// A value in a file, written as whoever writes it finds natural: `100`, `"100"`, `true` or `"{below}"`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(untagged, expecting = "expected words, a number, `true` or `false`; a day stands in quotes")]
pub enum Given {
    /// Yes or no.
    Check(bool),
    /// A number.
    Number(Number),
    /// Words, a day, or something that the view knows.
    Words(String),
}

impl std::fmt::Display for Given {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Check(is) => is.fmt(f),
            Self::Number(number) => number.fmt(f),
            Self::Words(words) => words.fmt(f),
        }
    }
}

/// Which property each word of a view meant when it was stored: first the kind or the place, then the word. It is kept
/// beside the file, so a view goes on when people call a property something else.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewNames {
    /// By the name of the kind, such as `variety`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub kinds: BTreeMap<String, BTreeMap<String, ViewNamed>>,
    /// By the place. A kind and a place can have one name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub places: BTreeMap<String, BTreeMap<String, ViewNamed>>,
}

/// The property that a word meant.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewNamed {
    /// Its id.
    pub id: String,
    /// What was meant of the page that it leads to, as in `Grower.Hours`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub there: Option<ViewNamedThere>,
}

/// A property of the page that another one leads to.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewNamedThere {
    /// The kind of that page. Two kinds can have properties with one id.
    pub kind: String,
    /// The id of the property.
    pub id: String,
}

impl ViewFile {
    /// The format that this program writes and reads.
    pub const FORMAT: u64 = 1;
    /// The most reads in one view.
    pub const MOST_READS: usize = 8;
    /// The most reads of a view with all that stand in it.
    pub const MOST_READS_IN_ALL: usize = 24;
    /// The most properties that one read gives.
    pub const MOST_FIELDS: usize = 100;
    /// The most settings, and the most things that are worked out.
    pub const MOST_NAMES: usize = 50;
    /// The most words that a setting offers.
    pub const MOST_CHOICES: usize = 200;
    /// The most days before or after today: a hundred years.
    pub const MOST_DAYS: u32 = 36_500;
    /// The most rows of one read.
    pub const MOST_ROWS: usize = 10_000;
    /// How many views may stand in each other, with the outermost.
    pub const MOST_DEEP: usize = 3;
    /// The most looks in one view, with those of all views that stand in it.
    pub const MOST_LOOKS: usize = 50;
    /// How deep looks may stand in each other.
    pub const MOST_LEVELS: usize = 4;
    /// The most conditions in one read.
    pub const MOST_ASKED: usize = 50;
    /// The most reads with `over` in one view, with those of all views that stand in it.
    pub const MOST_OVER: usize = 2;
    /// The most days that such a read looks at.
    pub const MOST_POINTS: usize = 60;
    /// The most pages that it follows.
    pub const MOST_FOLLOWED: usize = 500;
    /// The most versions of these pages, and of what describes them, that this reader may open.
    pub const MOST_VERSIONS: usize = 5_000;
    /// The same in a view of what was public.
    pub const MOST_PUBLIC_VERSIONS: usize = 1_000;
    /// So many times as many records are read at most of the pages that this reader may read, with all that was decided
    /// about them. In a past view only what it shows counts. What they rest on does not, and neither does a kind that is hidden from this reader.
    pub const READ_PER_VERSION: usize = 4;

    /// The kind of the page on which it stands, if it says one.
    #[must_use]
    pub fn stands_on(&self) -> Option<&str> {
        self.top_of.as_deref().or(self.on.as_deref())
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn what_to_order() -> serde_json::Value {
        json!({
            "view": 1,
            "title": "What to order",
            "can_set": { "below": { "type": "number", "unit": "g", "start": 100 } },
            "read": { "low": {
                "kind": "variety",
                "only": [{ "property": "Stock", "test": "under", "value": "{below}" }],
                "sort": { "property": "Stock" },
                "fields": ["title", "Stock", "Supplier"],
            } },
            "work": { "count": { "of": "low", "how": "count" } },
            "show": [
                { "look": "number", "value": "{count}", "label": "to order" },
                { "look": "columns", "in": [{ "look": "table", "rows": "low" }] },
            ],
        })
    }

    #[test]
    fn a_view_is_read_and_written_as_the_same() {
        let read: ViewFile = serde_json::from_value(what_to_order()).unwrap();
        assert_eq!(read.can_set["below"].start, Some(Given::Number(100.into())));
        assert_eq!(read.show[1].inner[0].look, Look::Table);
        assert_eq!(serde_json::to_value(&read).unwrap(), what_to_order());
    }

    /// A word that nobody knows would else do nothing, and whoever wrote it would wonder.
    #[test]
    fn a_word_that_no_view_has_is_refused_with_those_that_there_are() {
        let said = |place: &str, word: &str, value: serde_json::Value| {
            let mut data = what_to_order();
            data.pointer_mut(place).unwrap()[word] = value;
            serde_json::from_value::<ViewFile>(data).unwrap_err().to_string()
        };
        for (place, wanted) in [("", "`read`"), ("/read/low", "`fields`"), ("/show/0", "`rows`")] {
            let said = said(place, "script", json!("run()"));
            assert!(said.contains("unknown field `script`") && said.contains(wanted), "{said}");
        }
        let pie = said("/show/0", "look", json!("pie"));
        assert!(pie.contains("`pie`") && pie.contains("`bars`"), "{pie}");
        let list = said("/read/low/only/0", "value", json!([1]));
        assert!(list.contains("expected words, a number"), "{list}");
    }

    #[test]
    fn the_word_of_each_look_is_the_one_in_the_file() {
        let looks = "number table board cards list calendar bars line progress text columns stack view";
        for word in looks.split(' ') {
            assert_eq!(serde_json::from_value::<Look>(json!(word)).unwrap().word(), word);
        }
        for word in ["count", "sum", "average", "smallest", "largest", "share"] {
            assert_eq!(serde_json::from_value::<WorkHow>(json!(word)).unwrap().word(), word);
        }
        for word in ["tasks", "journal", "facts"] {
            assert_eq!(serde_json::from_value::<ReadFrom>(json!(word)).unwrap().word(), word);
        }
    }
}
