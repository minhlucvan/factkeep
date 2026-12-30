//! What a view works out of its rows. How values become one says [`added`], and nothing here adds by itself.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{AddUp, Each, Property, ViewFile, ViewWork, WorkHow};

use super::over::ViewTold;
use super::rows::{ViewCell, ViewLack, ViewRows};
use super::source::source;
use super::{RowsRead, ViewWorld, part_problem};
use crate::fields::{Field, FieldValue};
use crate::formula::{Got, Lack, Worked, added, share, written};
use crate::plain::quoted;

/// What came of one thing that a view works out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewResult {
    /// The value or the values, or in a sentence why nobody works them out of these rows.
    pub gives: Result<ViewGives, String>,
    /// The unit of each value.
    pub unit: Option<String>,
    /// How many rows are not in it because nobody can say whether they belong there, as in [`ViewRows::left_out`]. Whoever
    /// shows the result says so beside it.
    pub left_out: BTreeMap<(String, ViewLack), usize>,
    /// By which sums that left something out some rows were judged, as in [`ViewRows::judged_partly`].
    pub judged_partly: BTreeSet<String>,
    /// What stands below rows of several days, as in [`ViewRows::told`].
    pub told: Option<ViewTold>,
}

/// One value, or one for each group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ViewGives {
    /// One of all rows.
    One(ViewAdded),
    /// One for each group.
    Groups {
        /// Days in the order of time, choices in their own order, all else by its words. Rows without a group come last.
        /// A group without rows is not there.
        groups: Vec<ViewGroup>,
        /// How many rows are in more than one group, because they have several values. Then the groups together are more
        /// than the whole.
        in_several: usize,
    },
}

/// A group of rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewGroup {
    /// What its rows have in common, or why they have nothing there. A week is its Monday, a month is such as `2026-12`.
    pub of: Result<String, ViewLack>,
    /// What came of its rows.
    pub added: ViewAdded,
}

/// What came of some rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewAdded {
    /// The value, or why there is none.
    pub worked: Worked,
    /// How many rows there are.
    pub rows: usize,
    /// How many of them have no value, for each reason. The value is that of all others.
    pub without: BTreeMap<ViewLack, usize>,
}

/// What a view works out, by its names. `rows` are those that [`view_rows`](super::view_rows) gave for the same view.
///
/// # Errors
///
/// In a sentence for people, if the view asks for something that is not read.
pub fn view_results(
    view: &ViewFile,
    world: &ViewWorld<'_>,
    rows: &BTreeMap<String, ViewRows>,
) -> Result<BTreeMap<String, ViewResult>, String> {
    let mut all = BTreeMap::new();
    for (name, work) in &view.work {
        let read = rows.get(&work.of).ok_or_else(|| format!("there is no read {}", quoted(&work.of)))?;
        all.insert(name.clone(), one(view, world, work, read)?);
    }
    Ok(all)
}

/// A property of a read, and its place in each row.
struct Column {
    property: Property,
    place: usize,
}

fn one(
    view: &ViewFile,
    world: &ViewWorld<'_>,
    work: &ViewWork,
    read: &ViewRows,
) -> Result<ViewResult, String> {
    let column = |word: &String| {
        let fields = view.read.get(&work.of).map(|read| read.fields.as_slice()).unwrap_or_default();
        let place = fields.iter().position(|field| field == word);
        let place = place.ok_or_else(|| format!("{} is not read", quoted(word)))?;
        let from = source(view, &work.of, world)
            .ok_or_else(|| format!("nobody knows where the rows of {} come from", quoted(&work.of)))?;
        Ok::<_, String>(Column { property: from.find(word)?.property, place })
    };
    let field = work.field.as_ref().map(column).transpose()?;
    let by = work.by.as_ref().map(column).transpose()?;
    let how = match work.how {
        WorkHow::Count => AddUp::Count,
        WorkHow::Share if field.is_none() => AddUp::Count,
        WorkHow::Sum | WorkHow::Share => AddUp::Sum,
        WorkHow::Average => AddUp::Average,
        WorkHow::Smallest => AddUp::Smallest,
        WorkHow::Largest => AddUp::Largest,
    };
    let unit = match (work.how, &field) {
        (WorkHow::Share, _) => Some("%".to_owned()),
        (WorkHow::Count, _) | (_, None) => None,
        (_, Some(field)) => field.property.unit.clone(),
    };
    let result = |gives| {
        let (left_out, judged_partly) = (read.left_out.clone(), read.judged_partly.clone());
        ViewResult { gives, unit, left_out, judged_partly, told: read.told.clone() }
    };
    if let Some(says) = part_problem(work, read.read) {
        return Ok(result(Err(says)));
    }
    let all: Vec<&[ViewCell]> = read.rows.iter().map(|row| row.cells.as_slice()).collect();
    let Some(by) = by else {
        let mut added = add(how, field.as_ref(), &all);
        // Of more rows than are kept, the number is known.
        if let RowsRead::Part(Some(there)) = read.read {
            let counted = crate::added(how, "", (0..there).map(|_| (anything(), None)));
            (added.worked, added.rows) = (counted.worked, counted.pages);
        }
        return Ok(result(Ok(ViewGives::One(added))));
    };
    let mut groups: BTreeMap<Group, Vec<&[ViewCell]>> = BTreeMap::new();
    let mut in_several = 0;
    for cells in &all {
        let of = groups_of(&by, work.each, &cells[by.place]);
        in_several += usize::from(of.len() > 1);
        for group in of {
            groups.entry(group).or_default().push(cells);
        }
    }
    // The whole is that of the rows, because one row can be in two groups.
    let whole = (work.how == WorkHow::Share).then(|| add(how, field.as_ref(), &all).worked);
    let group = |(of, rows): (Group, Vec<&[ViewCell]>)| {
        let mut added = add(how, field.as_ref(), &rows);
        if let Some(whole) = &whole {
            added.worked = share(&added.worked, whole);
        }
        ViewGroup { of: of.word(), added }
    };
    let groups = groups.into_iter().map(group).collect();
    Ok(result(Ok(ViewGives::Groups { groups, in_several })))
}

fn add(how: AddUp, field: Option<&Column>, rows: &[&[ViewCell]]) -> ViewAdded {
    let mut without = BTreeMap::new();
    let mut value = |cells: &&[ViewCell]| {
        let Some(field) = field else {
            return anything();
        };
        let (value, lack) = worth(&field.property, &cells[field.place]);
        if let Some(lack) = lack {
            *without.entry(lack).or_insert(0) += 1;
        }
        value
    };
    let name = field.map_or("", |field| field.property.called());
    let unit = field.and_then(|field| field.property.unit.as_deref());
    let added = added(how, name, rows.iter().map(|cells| (value(cells), unit)));
    ViewAdded { worked: added.worked, rows: added.pages, without }
}

/// For a count, which asks for no value.
fn anything() -> Worked {
    Worked { value: Ok(Got::YesNo(true)), partly: BTreeMap::new(), rounded: false }
}

/// The value of a cell to reckon with, and why there is none.
fn worth(property: &Property, cell: &ViewCell) -> (Worked, Option<ViewLack>) {
    let lacks = |why: ViewLack| {
        let name = property.called().to_owned();
        let lack = if why == ViewLack::Empty { Lack::Missing(name) } else { Lack::Unreadable(name) };
        Worked { value: Err(BTreeSet::from([lack])), partly: BTreeMap::new(), rounded: false }
    };
    match cell {
        ViewCell::WorkedOut(worked) => (worked.clone(), cell.words().err()),
        ViewCell::Lacks(why) => (lacks(*why), Some(*why)),
        ViewCell::Held(words) => {
            let held = match words.as_slice() {
                [one] => FieldValue::One(one.clone()),
                many => FieldValue::Many(many.to_vec()),
            };
            let worked = written(property, &[Field { name: property.field.clone(), held }]);
            let lack = worked.value.is_err().then_some(ViewLack::Unclear);
            (worked, lack)
        }
    }
}

/// A group in its place.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Group {
    /// The place of a choice, and the word.
    Of(usize, String),
    None(ViewLack),
}

impl Group {
    fn word(self) -> Result<String, ViewLack> {
        match self {
            Self::Of(_, word) => Ok(word),
            Self::None(lack) => Err(lack),
        }
    }
}

impl Ord for Group {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Of(place, word), Self::Of(other_place, other)) => place
                .cmp(other_place)
                .then_with(|| word.to_lowercase().cmp(&other.to_lowercase()))
                .then_with(|| word.cmp(other)),
            (Self::None(one), Self::None(two)) => one.cmp(two),
            (Self::Of(..), Self::None(_)) => Ordering::Less,
            (Self::None(_), Self::Of(..)) => Ordering::Greater,
        }
    }
}

impl PartialOrd for Group {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The groups to which a row belongs. Each of them once, and at least one.
fn groups_of(by: &Column, each: Option<Each>, cell: &ViewCell) -> BTreeSet<Group> {
    if let Some(each) = each {
        let (worked, lack) = worth(&by.property, cell);
        let day = match (worked.value, each) {
            (Ok(Got::Day(day)), Each::Day) => Group::Of(0, day.day()),
            (Ok(Got::Day(day)), Each::Week) => Group::Of(0, day.week()),
            (Ok(Got::Day(day)), Each::Month) => Group::Of(0, day.month()),
            (Ok(Got::Day(day)), Each::Year) => Group::Of(0, day.year()),
            _ => Group::None(lack.unwrap_or(ViewLack::Unclear)),
        };
        return BTreeSet::from([day]);
    }
    let choices = &by.property.choices;
    let place = |word: &str| choices.iter().position(|one| one.word == word).unwrap_or(choices.len());
    match cell.words() {
        Ok(words) if words.is_empty() => BTreeSet::from([Group::None(ViewLack::Empty)]),
        Ok(words) => words.into_iter().map(|word| Group::Of(place(&word), word)).collect(),
        Err(lack) => BTreeSet::from([Group::None(lack)]),
    }
}
