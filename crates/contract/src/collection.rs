//! A folder of pages as a collection: how it is looked at, and where that is kept.

use std::collections::{BTreeMap, BTreeSet};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
    AddUp, Artifact, Body, Face, Fact, InvalidShape, Key, Means, PageKind, Pointer, Property, is_type,
};

/// What a person set for one collection, in the first format. [`Collection`] reads it too, and is what gets written.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Views {
    /// The kinds that a person set. Any other field has the kind that its values suggest.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub kinds: BTreeMap<String, FieldKind>,
    /// The views, in their order.
    pub views: Vec<View>,
}

impl Views {
    /// Reads the views in a fact. `None` means that it holds something else.
    #[must_use]
    pub fn read(fact: &Fact) -> Option<Self> {
        match Artifact::read(fact)?.ok()?.body {
            Body::Json(data) => serde_json::from_value(data).ok(),
            _ => None,
        }
    }
}

/// One way to look at a collection.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct View {
    /// What a person calls it.
    pub name: String,
    /// How it is drawn.
    pub layout: Layout,
    /// The field that makes the groups, or the days of a calendar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    /// Which pages are in it. All of these must hold.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub only: Vec<Only>,
    /// The order. Without it the pages stand by their keys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort: Option<Sort>,
    /// The fields that are not shown.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hide: Vec<String>,
}

/// How a view is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    /// Rows and columns.
    Table,
    /// One column for each group.
    Board,
    /// Cards.
    Gallery,
    /// One line for each page.
    List,
    /// The days of a month.
    Calendar,
}

/// A condition on one field.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Only {
    /// The field.
    pub field: String,
    /// What must hold.
    pub test: Test,
    /// What it is compared with. `filled` and `empty` need nothing.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub value: String,
}

/// What a condition asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Test {
    /// The same, or one of several.
    Is,
    /// Anything else, also nothing.
    IsNot,
    /// The words are somewhere in it.
    Has,
    /// Something stands there.
    Filled,
    /// Nothing stands there, or the property is not there at all.
    Empty,
    /// The property is not there at all, so nobody ever said.
    Missing,
    /// What stands there is no value of the type.
    Unfit,
    /// More, or later.
    Over,
    /// Less, or earlier.
    Under,
}

/// The order of a view.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sort {
    /// The field, or nothing for the title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    /// Whether the largest comes first.
    #[serde(default)]
    pub down: bool,
}

/// What the values of a field are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldKind {
    /// Any words.
    Words,
    /// Numbers.
    Number,
    /// Days, such as `2026-02-06`.
    Date,
    /// Yes or no.
    Check,
    /// One of a few.
    Choice,
    /// Several of a few.
    Many,
    /// A link to a page, such as `[[suppliers/Saltwater]]`.
    Page,
    /// One of a few that say how far something is.
    Status,
    /// A day with a time, such as `2026-02-06 14:30`.
    DateTime,
    /// A person or an agent, such as `people/ana`.
    Who,
    /// The path of a file.
    File,
}

impl FieldKind {
    /// The word for it in the file.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Words => "words",
            Self::Number => "number",
            Self::Date => "date",
            Self::Check => "check",
            Self::Choice => "choice",
            Self::Many => "many",
            Self::Page => "page",
            Self::Status => "status",
            Self::DateTime => "date_time",
            Self::Who => "who",
            Self::File => "file",
        }
    }
}

/// How the pages of one place are looked at, and what their properties mean. It is the data of an artifact, so it has
/// versions like any page.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Collection {
    /// [`Collection::FORMAT`], or a later one if it says what only that one knows: see [`Collection::needs`]. A program
    /// refuses one that it does not know.
    pub format: u64,
    /// What the fields of the pages mean. A field without an entry is shown as it is.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub properties: Vec<Property>,
    /// The views, in their order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub views: Vec<SavedView>,
    /// The ids of pages below this place, in the order that people gave them. All others come after them by name. What is no
    /// id of a page here does nothing, so it never makes the views unreadable. The rows of a view do not follow it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pages: Vec<String>,
    /// The type that the pages below this place have, if they do not say one themselves. Without it, the next place above
    /// that says something counts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gives: Option<GivenType>,
    /// How the page at this place is shown.
    #[serde(default, skip_serializing_if = "Frame::is_plain")]
    pub page: Frame,
    /// What a kind says beside its properties. Only the views of a type have it.
    #[serde(default, skip_serializing_if = "PageKind::is_empty")]
    pub kind: PageKind,
}

/// How a page is shown to everybody. It stands beside the page and not in it, so no yes is lost. Only a person changes it.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Frame {
    /// The font, if it is not the one of the app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font: Option<Font>,
    /// Whether it takes the full width.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub wide: bool,
    /// Whether its text is small.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub small: bool,
    /// Whether the app keeps people from writing in it by accident. It is no right, and nothing is refused for it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub locked: bool,
    /// The sign, the colour and the cover of an agent. All other pages say that themselves. The folder of an agent cannot,
    /// because each change of it waits for a yes.
    #[serde(skip_serializing_if = "Face::is_plain")]
    pub look: Face,
    /// The program in whose window an agent works, as a person said it, such as `claude-code`. It is told and nothing is
    /// held to it. What runs an agent by itself stands in its folder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub program: Option<String>,
}

/// A font that a person can choose for a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Font {
    /// With serifs.
    Serif,
    /// Each sign as wide as the others.
    Mono,
}

impl Frame {
    /// Whether nobody chose anything.
    #[must_use]
    pub fn is_plain(&self) -> bool {
        *self == Self::default()
    }

    /// What the views in this fact say about their page. Views in the trash, and those that cannot be read, say nothing.
    #[must_use]
    pub fn of(fact: &Fact) -> Self {
        let read = Collection::read(fact).filter(|_| !Artifact::is_trashed(fact));
        read.and_then(Result::ok).map(|one| one.page).unwrap_or_default()
    }
}

/// What a place gives the pages below it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum GivenType {
    /// This type.
    Type(Pointer),
    /// No type, whatever a place above it gives.
    Nothing,
}

impl Default for Collection {
    fn default() -> Self {
        Self {
            format: Self::FORMAT,
            properties: Vec::new(),
            views: Vec::new(),
            pages: Vec::new(),
            gives: None,
            page: Frame::default(),
            kind: PageKind::default(),
        }
    }
}

/// One way to look at a collection. It names properties by their ids, so a new name changes nothing here.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedView {
    /// Never changes. It is empty in a view of the first format.
    pub id: String,
    /// What a person calls it.
    pub name: String,
    /// How it is drawn.
    pub layout: Layout,
    /// The property that makes the groups, or the days of a calendar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    /// Which pages are in it. Without it, all of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub only: Option<Condition>,
    /// The order. The second one counts where the first says that two pages are alike.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sort: Vec<Order>,
    /// The properties that are not shown.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hide: Vec<String>,
    /// The properties that come first, in this order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub order: Vec<String>,
}

/// Which pages are in a view.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Condition {
    /// Each of these holds.
    All(Vec<Condition>),
    /// At least one of these holds.
    Any(Vec<Condition>),
    /// This does not hold.
    Not(Box<Condition>),
    /// One property is as wanted.
    #[serde(untagged)]
    One(Ask),
}

/// What one property shall be.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[schemars(rename = "ConditionAsk")]
pub struct Ask {
    /// The id of the property.
    pub property: String,
    /// What must hold.
    pub test: Test,
    /// What it is compared with, if the test needs something.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub value: String,
    /// The id of the choice that it is compared with, instead of a value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub choice: Option<String>,
}

/// One part of the order of a view.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Order {
    /// The id of the property, or nothing for the title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub property: Option<String>,
    /// Whether the largest comes first.
    #[serde(default)]
    pub down: bool,
}

impl Collection {
    /// The format that this program writes, as long as it says all that is there.
    pub const FORMAT: u64 = 2;
    /// The format with what makes a kind. A program from before says to update, and never drops a part of it.
    pub const KINDS: u64 = 3;
    /// The format with values that are worked out, and with checks. A program from before would let people write such a
    /// value by hand.
    pub const WORKED: u64 = 4;
    /// The format with the look and the program of an agent.
    pub const LOOKS: u64 = 5;
    /// The most conditions in one view.
    pub const MOST_ASKED: usize = 50;
    /// How deep "and", "or" and "not" may stand in each other.
    pub const MOST_LEVELS: usize = 4;
    /// The most pages that an order names.
    pub const MOST_PAGES: usize = 1_000;

    /// Reads the views in a fact, also those of the first format. `None` means that the fact holds no data of this kind.
    /// Two properties with one id are read, because a person may have written them. See [`Self::clash`].
    ///
    /// # Errors
    ///
    /// If a newer program wrote it, a view asks for too much, or it has another shape.
    #[must_use]
    pub fn read(fact: &Fact) -> Option<Result<Self, InvalidShape>> {
        let Body::Json(data) = Artifact::read(fact)?.ok()?.body else { return None };
        Some(Self::from_data(data).map_err(|problem| InvalidShape { mark: VIEWS, problem }))
    }

    fn from_data(data: Value) -> Result<Self, String> {
        let read = match data.get("format") {
            None => serde_json::from_value::<Views>(data).map(Self::from),
            Some(format)
                if [Self::FORMAT, Self::KINDS, Self::WORKED, Self::LOOKS]
                    .iter()
                    .any(|one| *format == *one) =>
            {
                serde_json::from_value(data)
            }
            Some(format) => {
                return Err(format!(
                    "it has the format {format}, and this program knows only {} and those before: update Factkeep",
                    Self::LOOKS
                ));
            }
        };
        let read = read.map_err(|error| error.to_string())?;
        read.problem().map_or(Ok(read), Err)
    }

    /// The oldest format that says all that is here, so that programs of before read what they can.
    #[must_use]
    pub fn needs(&self) -> u64 {
        if !self.page.look.is_plain() || self.page.program.is_some() {
            return Self::LOOKS;
        }
        if !self.kind.checks.is_empty() || self.properties.iter().any(Property::is_worked_out) {
            return Self::WORKED;
        }
        let is_new = !self.kind.is_empty() || self.properties.iter().any(|one| one.needed);
        if is_new { Self::KINDS } else { Self::FORMAT }
    }

    /// Why a view cannot be asked, or nothing.
    #[must_use]
    pub fn problem(&self) -> Option<String> {
        self.views.iter().find_map(|view| {
            let size = view.only.as_ref()?.size();
            let why = if size.asked > Self::MOST_ASKED {
                format!("has {} conditions, and at most {} can be asked", size.asked, Self::MOST_ASKED)
            } else if size.levels > Self::MOST_LEVELS {
                format!(
                    "has {} levels of \"and\", \"or\" and \"not\", and at most {} are possible",
                    size.levels,
                    Self::MOST_LEVELS
                )
            } else if size.has_empty {
                "has a group without a condition: fill it or take it out".into()
            } else {
                return None;
            };
            Some(format!("the view `{}` {why}", view.name))
        })
    }

    /// Why nobody can say which property, choice or view is meant, or nothing. Whoever writes refuses it.
    ///
    /// What was removed keeps its id for ever, and gives its words free.
    #[must_use]
    pub fn clash(&self) -> Option<String> {
        let twice = |what: &str, ids: Vec<&str>| {
            let mut seen = BTreeSet::new();
            let twice = ids.into_iter().find(|id| !seen.insert(*id))?;
            Some(format!("{what} `{twice}` is there twice: give one of them another"))
        };
        fn words<'a>(first: &'a str, was: &'a [String]) -> impl Iterator<Item = &'a str> {
            std::iter::once(first).chain(was.iter().map(String::as_str))
        }
        let used = self.properties.iter().filter(|one| !one.removed);
        twice("the id of a property", self.properties.iter().map(|one| one.id.as_str()).collect())
            .or_else(|| twice("the field", used.flat_map(|one| words(&one.field, &one.was)).collect()))
            .or_else(|| twice("the id of a view", self.views.iter().map(|one| one.id.as_str()).collect()))
            .or_else(|| {
                self.properties.iter().find_map(|property| {
                    let all = &property.choices;
                    let used = all.iter().filter(|one| !one.removed);
                    twice("the id of a choice", all.iter().map(|one| one.id.as_str()).collect()).or_else(
                        || twice("the choice", used.flat_map(|one| words(&one.word, &one.was)).collect()),
                    )
                })
            })
            .or_else(|| self.unclear_meaning())
            .or_else(|| self.unclear_type())
            .or_else(|| self.unclear_worked())
            .or_else(|| {
                let many = self.pages.len();
                (many > Self::MOST_PAGES).then(|| {
                    format!(
                        "the order names {many} pages, and at most {} can have a place of their own: put pages nearer to the top",
                        Self::MOST_PAGES
                    )
                })
            })
    }

    fn unclear_meaning(&self) -> Option<String> {
        let mut seen: BTreeMap<Means, &Property> = BTreeMap::new();
        for property in self.properties.iter().filter(|one| !one.removed) {
            let Some(means) = property.means else { continue };
            let (word, field) = (means.word(), &property.field);
            if !property.does_mean(means) {
                let kinds: Vec<String> =
                    means.kinds().iter().map(|kind| format!("`{}`", kind.word())).collect();
                return Some(format!(
                    "the property `{field}` cannot mean `{word}`: give it the type {}",
                    kinds.join(" or ")
                ));
            }
            if let Some(first) = seen.insert(means, property) {
                return Some(format!(
                    "`{}` and `{field}` both mean `{word}`: take it from one of them",
                    first.field
                ));
            }
        }
        None
    }

    /// What a value cannot be beside being worked out. Whether its formula can be says `settled` in `factkeep-core`.
    fn unclear_worked(&self) -> Option<String> {
        self.properties.iter().filter(|one| !one.removed && one.is_worked_out()).find_map(|one| {
            let has_limits = one.min.is_some() || one.max.is_some();
            let asks = one.needed || one.only_one || has_limits || !one.choices.is_empty() || one.to.is_some();
            let from = one.from.as_ref();
            let why = if one.formula.is_some() && from.is_some() {
                "has a formula and is added up from other pages: choose one of them"
            } else if asks {
                "is worked out, so nobody can be asked for its value: take off its limits, its choices and that it is \
                 needed, and write a check instead"
            } else if from.is_some_and(|from| !is_type(&from.kind.key)) {
                "is added up from pages of a kind, and this is none: a kind stands at an address such as `types/batch`"
            } else if from.is_some_and(|from| (from.how == AddUp::Count) == from.field.is_some()) {
                "is added up from a property of other pages: name one, and for a count of the pages name none"
            } else {
                let size = from.and_then(|from| from.only.as_ref()).map(Condition::size).unwrap_or_default();
                let is_too_much = size.asked > Self::MOST_ASKED || size.levels > Self::MOST_LEVELS;
                (is_too_much || size.has_empty).then_some("asks too much of these pages, or has an empty group")?
            };
            Some(format!("the property `{}` {why}", one.field))
        })
    }

    fn unclear_type(&self) -> Option<String> {
        let no_type = |to: &Pointer| {
            let help = "a type stands at an address such as `types/product`";
            (!is_type(&to.key)).then(|| format!("`{}` is no type: {help}", to.key))
        };
        let of_property = |property: &Property| {
            let to = property.to.as_ref()?;
            let is_link = property.kind == Some(FieldKind::Page);
            let help =
                || format!("the property `{}` cannot lead to pages: give it the type `page`", property.field);
            no_type(to).or_else(|| (!is_link).then(help))
        };
        let given = match &self.gives {
            Some(GivenType::Type(to)) => no_type(to),
            Some(GivenType::Nothing) | None => None,
        };
        given.or_else(|| self.properties.iter().filter(|one| !one.removed).find_map(of_property))
    }

    /// The property with this meaning. `None` also if two have it, or if its kind does not fit: then nobody can say what
    /// counts.
    #[must_use]
    pub fn meaning(&self, means: Means) -> Option<&Property> {
        let mut all = self.properties.iter().filter(|one| !one.removed && one.means == Some(means));
        all.next().filter(|one| all.next().is_none() && one.does_mean(means))
    }

    /// Whether a word in the pages is a property here: somebody described it, or a view asks for it. Whoever only hides
    /// it does not ask for it, and an entry that a save made for that says nothing of it.
    #[must_use]
    pub fn takes(&self, word: &str) -> bool {
        let is_bare = |one: &Property| {
            *one == Property { id: one.id.clone(), field: one.field.clone(), ..Property::default() }
        };
        let own: Vec<&Property> =
            self.properties.iter().filter(|one| !one.removed && one.has(word)).collect();
        let is_it = |id: &str| Property::word_in(id) == Some(word) || own.iter().any(|one| one.id == id);
        let is_asked = |view: &SavedView| {
            let mut found = false;
            SavedView { hide: Vec::new(), ..view.clone() }.each_property(&mut |id| found |= is_it(id));
            found
        };
        own.iter().any(|one| !is_bare(one)) || self.views.iter().any(is_asked)
    }

    /// Gives an entry and an id to each field that a view names by its word, and an id to each view without one.
    /// `new_id` makes ids that were never used.
    pub fn describe(&mut self, mut new_id: impl FnMut() -> String) {
        let Self { properties, views, .. } = self;
        for property in properties.iter_mut().filter(|one| Property::word_in(&one.id).is_some()) {
            property.id = new_id();
        }
        for view in views {
            if view.id.is_empty() {
                view.id = new_id();
            }
            view.each_property(&mut |id| {
                let Some(word) = Property::word_in(id) else { return };
                let known = properties.iter().find(|one| !one.removed && one.has(word));
                *id = known.map(|one| one.id.clone()).unwrap_or_else(|| {
                    let property = Property { id: new_id(), ..Property::by_word(word) };
                    properties.push(property.clone());
                    property.id
                });
            });
        }
    }
}

impl SavedView {
    /// Does this with everything that the view asks, however deep it stands in its condition.
    ///
    /// Here, and only here, stands what a view compares with. If its property leads to other pages, the `value` names one,
    /// in the words in which a page would name it.
    pub fn each_ask(&mut self, mut change: impl FnMut(&mut Ask)) {
        if let Some(only) = &mut self.only {
            only.each_ask(&mut change);
        }
    }

    /// Does this with the id of each property that the view names.
    fn each_property(&mut self, change: &mut impl FnMut(&mut String)) {
        self.by.iter_mut().for_each(&mut *change);
        if let Some(only) = &mut self.only {
            only.each_ask(&mut |ask| change(&mut ask.property));
        }
        self.sort.iter_mut().filter_map(|one| one.property.as_mut()).for_each(&mut *change);
        self.hide.iter_mut().chain(&mut self.order).for_each(change);
    }
}

/// How much a condition asks.
#[derive(Default)]
struct Size {
    asked: usize,
    levels: usize,
    /// Whether a group is there that says nothing.
    has_empty: bool,
}

impl Condition {
    /// Each single thing that it asks.
    #[must_use]
    pub fn asks(&self) -> Vec<&Ask> {
        match self {
            Self::All(inner) | Self::Any(inner) => inner.iter().flat_map(Self::asks).collect(),
            Self::Not(inner) => inner.asks(),
            Self::One(ask) => vec![ask],
        }
    }

    fn each_ask(&mut self, change: &mut impl FnMut(&mut Ask)) {
        match self {
            Self::All(inner) | Self::Any(inner) => inner.iter_mut().for_each(|one| one.each_ask(change)),
            Self::Not(inner) => inner.each_ask(change),
            Self::One(ask) => change(ask),
        }
    }

    fn size(&self) -> Size {
        let inner = match self {
            Self::One(_) => return Size { asked: 1, ..Size::default() },
            Self::All(inner) | Self::Any(inner) => inner.as_slice(),
            Self::Not(inner) => std::slice::from_ref(&**inner),
        };
        let start = Size { has_empty: inner.is_empty(), ..Size::default() };
        let all = inner.iter().map(Self::size).fold(start, |all, one| Size {
            asked: all.asked + one.asked,
            levels: all.levels.max(one.levels),
            has_empty: all.has_empty || one.has_empty,
        });
        Size { levels: all.levels + 1, ..all }
    }
}

/// The first format names a field by its word, and so does the result, until [`Collection::describe`] gives ids.
impl From<Views> for Collection {
    fn from(Views { kinds, views }: Views) -> Self {
        let id = |word: String| Property::by_word(&word).id;
        let ask = |Only { field, test, value }| {
            Condition::One(Ask { property: id(field), test, value, choice: None })
        };
        let view = |View { name, layout, by, only, sort, hide }| {
            let mut only: Vec<Condition> = only.into_iter().map(ask).collect();
            SavedView {
                id: String::new(),
                name,
                layout,
                by: by.map(id),
                only: if only.len() > 1 { Some(Condition::All(only)) } else { only.pop() },
                sort: sort
                    .map(|Sort { field, down }| Order { property: field.map(id), down })
                    .into_iter()
                    .collect(),
                hide: hide.into_iter().map(id).collect(),
                order: Vec::new(),
            }
        };
        let properties =
            kinds.into_iter().map(|(field, kind)| Property { kind: Some(kind), ..Property::by_word(&field) });
        Self {
            properties: properties.collect(),
            views: views.into_iter().map(view).collect(),
            ..Self::default()
        }
    }
}

/// The last part of the key.
const VIEWS: &str = "collection.views";

/// The key of the views of a place, or of the whole space.
#[must_use]
pub fn views_of(place: Option<&Key>) -> Key {
    Key::known(place.map_or_else(|| VIEWS.to_owned(), |place| format!("{place}/{VIEWS}")))
}

/// The place whose views are kept at this key, or `None` for the whole space.
#[must_use]
pub fn place_of_views(key: &Key) -> Option<Key> {
    key.as_str().strip_suffix(VIEWS)?.strip_suffix('/').map(|place| Key::known(place.to_owned()))
}

/// Whether the views of a collection are kept at this key. They are no page and no file, so no list, no search and no
/// folder outside shows them.
#[must_use]
pub fn is_views(key: &Key) -> bool {
    key.as_str().rsplit('/').next() == Some(VIEWS)
}

/// Whether this is no page but one of the two files beside one, its views or its rule.
#[must_use]
pub fn is_beside(key: &Key) -> bool {
    is_views(key) || crate::is_rules(key)
}

#[cfg(test)]
mod tests;
