//! The words and rows that the app draws, out of what a view gave its reader. Nothing is read or worked out here.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;

use factkeep_app::{ViewAnswer, ViewGround};
use factkeep_contract::{Each, FieldKind, Given, Key, Look, Property, Show, Timestamp, ViewFile, WorkHow};
use factkeep_core::{
    RowsRead, ViewAdded, ViewCell, ViewGives, ViewGroup, ViewLack, ViewPiece, ViewResult, ViewRows, ViewTold,
    ViewValue, day_of, markdown,
};

use crate::shapes::{Shown, ShownColumn, ShownNote, ShownRow, ShownSetting, ShownValue, ShownView};

/// How many rows a look has if the view says nothing and nobody pressed for all.
const FIRST: usize = 50;
/// The most cards of a calendar.
const IN_CALENDAR: usize = 1_000;
/// The most steps between the first and the last group of a line.
const MOST_STEPS: usize = 1_000;
const DAY: i64 = 24 * 60 * 60 * 1_000;

/// What people see, from the top down. `inner` are the other views in it, in the order in which they stand.
pub(super) fn draw(
    answer: &ViewAnswer,
    ground: &ViewGround,
    inner: &mut impl Iterator<Item = ShownView>,
    whole: bool,
) -> Vec<Shown> {
    let drawing = Drawing { answer, ground, whole };
    answer.view.show.iter().map(|show| drawing.one(show, inner)).collect()
}

/// Whether any look in this view is a page in HTML, also one inside `columns` or `stack`.
pub(super) fn has_html(shows: &[Show]) -> bool {
    shows.iter().any(|show| show.look == Look::Html || has_html(&show.inner))
}

/// Each read of a view as a table, for whoever cannot use its page in HTML.
pub(super) fn tables(answer: &ViewAnswer, ground: &ViewGround, whole: bool) -> Vec<Shown> {
    let drawing = Drawing { answer, ground, whole };
    answer
        .rows
        .keys()
        .map(|name| {
            let show = Show {
                look: Look::Table,
                label: Some(name.clone()),
                rows: Some(name.clone()),
                value: None,
                of: None,
                fields: Vec::new(),
                by: None,
                most: None,
                mark: None,
                text: None,
                file: None,
                view: None,
                set: BTreeMap::new(),
                inner: Vec::new(),
            };
            let mut shown = blank(Look::Table);
            if let Some(rows) = answer.rows.get(name) {
                drawing.rows(&show, name, rows, &mut shown);
            }
            shown.label = Some(name.clone());
            shown
        })
        .collect()
}

/// What can be turned here, as it is now.
pub(super) fn settings(answer: &ViewAnswer, set: &BTreeMap<String, Given>) -> Vec<ShownSetting> {
    let one = |(name, setting): (&String, &factkeep_contract::ViewSetting)| {
        // It can start with something that the view knows, such as the day of today.
        let start = || match setting.start.as_ref()? {
            Given::Words(words) => joined(answer.said.get(words)?).map(Given::Words),
            given => Some(given.clone()),
        };
        ShownSetting {
            name: name.clone(),
            label: setting.label.clone().unwrap_or_else(|| name.clone()),
            kind: setting.kind,
            unit: setting.unit.clone(),
            choices: setting.choices.clone(),
            now: set.get(name).cloned().or_else(start),
        }
    };
    answer.view.can_set.iter().map(one).collect()
}

/// The value of a text of the view, such as `{count}` or `{this.Stock}`.
pub(super) fn value_of(text: &str, answer: &ViewAnswer, ground: &ViewGround) -> ShownValue {
    match answer.said.get(text).map(Vec::as_slice) {
        Some([ViewPiece::Value(value)]) => {
            let mut shown = cell(&value.cell, &value.property, ground);
            shown.unit = value.property.unit.clone().filter(|_| !shown.words.is_empty());
            if shown.words.is_empty() {
                shown.why = value.why.clone().or(shown.why).or_else(|| Some(is_missing(&value.property)));
            }
            shown
        }
        Some(pieces) => ShownValue { words: joined(pieces).into_iter().collect(), ..ShownValue::default() },
        None => ShownValue { words: vec![text.to_owned()], ..ShownValue::default() },
    }
}

/// The same in sentences, for whoever tries a view and sees no screen.
pub(super) fn in_words(shown: &[Shown]) -> Vec<String> {
    shown.iter().flat_map(words_for).collect()
}

fn words_for(shown: &Shown) -> Vec<String> {
    let label = shown.label.as_ref().map(|label| format!(", {label}")).unwrap_or_default();
    let value = |value: &Option<ShownValue>| {
        let Some(value) = value else { return "nothing".to_owned() };
        if value.words.is_empty() {
            return value.why.clone().unwrap_or_else(|| "nothing".into());
        }
        let unit = value.unit.as_ref().map(|unit| format!(" {unit}")).unwrap_or_default();
        format!("{}{unit}", value.words.join(", "))
    };
    let rows = shown.rows.len() + shown.more;
    let of = |what: &str, one: &str| vec![format!("{what} of {}{label}.", many(rows, one))];
    match shown.look {
        Look::Number => vec![format!("One number, {}{label}.", value(&shown.value))],
        Look::Progress => {
            vec![format!("A part, {} of {}{label}.", value(&shown.value), value(&shown.of))]
        }
        Look::Table => of("A table", "row"),
        Look::Board => vec![format!(
            "A board of {} in {}{label}.",
            many(rows, "card"),
            many(shown.groups.len(), "column")
        )],
        Look::Cards => of("Cards", "row"),
        Look::List => of("A list", "row"),
        Look::Calendar => of("A calendar", "page"),
        Look::Bars => of("A chart", "bar"),
        Look::Line => of("A line", "point"),
        Look::Text => vec![format!("Words: {}", shown.text.clone().unwrap_or_default())],
        Look::Html => vec![format!(
            "A page in HTML, {}.",
            shown.file.clone().unwrap_or_else(|| "a file of the view".into())
        )],
        Look::Columns | Look::Stack => in_words(&shown.inner),
        Look::View => shown
            .view
            .iter()
            .flat_map(|view| {
                std::iter::once(format!("The view {}:", view.title))
                    .chain(view.problems.iter().cloned())
                    .chain(in_words(&view.show))
            })
            .collect(),
    }
}

struct Drawing<'a> {
    answer: &'a ViewAnswer,
    ground: &'a ViewGround,
    whole: bool,
}

fn blank(look: Look) -> Shown {
    Shown {
        look,
        label: None,
        value: None,
        of: None,
        columns: Vec::new(),
        by: None,
        rows: Vec::new(),
        groups: Vec::new(),
        more: 0,
        mark: None,
        text: None,
        view: None,
        file: None,
        inner: Vec::new(),
        notes: Vec::new(),
    }
}

/// A column of a look, and its place in the rows of the read. The name of a page can stand in no read, and has none.
struct Column {
    property: Property,
    place: Option<usize>,
}

impl Drawing<'_> {
    fn one(&self, show: &Show, inner: &mut impl Iterator<Item = ShownView>) -> Shown {
        let mut shown = blank(show.look);
        shown.label = show.label.as_ref().and_then(|label| self.words(label));
        match show.look {
            Look::Number | Look::Progress => {
                shown.value = show.value.as_ref().map(|text| self.value(text, &mut shown.notes));
                shown.of = show.of.as_ref().map(|given| self.value(&given.to_string(), &mut shown.notes));
                let unit = shown.value.as_ref().and_then(|value| value.unit.clone());
                with_unit(&mut shown.of, unit.as_ref());
                let unit = shown.of.as_ref().and_then(|value| value.unit.clone());
                with_unit(&mut shown.value, unit.as_ref());
            }
            Look::Text => shown.text = show.text.as_ref().map(|text| self.markdown(text)),
            Look::Html => shown.file = show.file.clone(),
            Look::Columns | Look::Stack => {
                shown.inner = show.inner.iter().map(|show| self.one(show, inner)).collect();
            }
            Look::View => shown.view = inner.next().map(Box::new),
            _ => {
                let name = show.rows.as_deref().unwrap_or_default();
                if let Some(rows) = self.answer.rows.get(name) {
                    self.rows(show, name, rows, &mut shown);
                } else if let Some(result) = self.answer.results.get(name) {
                    self.groups(show, name, result, &mut shown);
                }
                shown.mark = show.mark.as_ref().map(|mark| self.value(&mark.to_string(), &mut shown.notes));
                let unit = shown.columns.iter().rev().find_map(|column| column.unit.clone());
                with_unit(&mut shown.mark, unit.as_ref());
            }
        }
        let mut told = BTreeSet::new();
        shown.notes.retain(|note| told.insert(note.words.clone()));
        shown
    }

    /// The words of a label. What has no value is a sign that something is missing, and never left out in silence.
    fn words(&self, text: &str) -> Option<String> {
        match self.answer.said.get(text) {
            Some(pieces) => {
                let one = |piece: &ViewPiece| match piece {
                    ViewPiece::Words(words) => words.clone(),
                    ViewPiece::Value(value) => self.in_a_line(value),
                };
                Some(pieces.iter().map(one).collect())
            }
            None => Some(text.to_owned()),
        }
    }

    /// The same for words that are read as Markdown. What came from a page can only be read as words there.
    fn markdown(&self, text: &str) -> String {
        let Some(pieces) = self.answer.said.get(text) else { return text.to_owned() };
        let one = |piece: &ViewPiece| match piece {
            ViewPiece::Words(words) => words.clone(),
            ViewPiece::Value(value) => markdown(&self.in_a_line(value)),
        };
        pieces.iter().map(one).collect()
    }

    fn in_a_line(&self, value: &ViewValue) -> String {
        let shown = cell(&value.cell, &value.property, self.ground);
        if shown.words.is_empty() {
            return "–".into();
        }
        let unit = value.property.unit.as_ref().map(|unit| format!(" {unit}")).unwrap_or_default();
        format!("{}{unit}", shown.words.join(", "))
    }

    fn value(&self, text: &str, notes: &mut Vec<ShownNote>) -> ShownValue {
        for piece in self.answer.said.get(text).into_iter().flatten() {
            let ViewPiece::Value(value) = piece else { continue };
            left_out_of(&value.cell, &value.property, notes);
            let work = value.work.as_ref();
            if let Some((name, result)) = work.and_then(|name| self.answer.results.get_key_value(name)) {
                self.notes_of(name, result, notes);
            }
        }
        value_of(text, self.answer, self.ground)
    }

    /// The rows of a read.
    fn rows(&self, show: &Show, name: &str, read: &ViewRows, shown: &mut Shown) {
        let Some(columns) = self.answer.columns.get(name) else { return };
        let fields = self.answer.view.read.get(name).map(|read| read.fields.as_slice()).unwrap_or_default();
        let column = |word: &String| {
            let place = fields.iter().position(|field| field == word)?;
            Some(Column { property: columns.fields.get(place)?.clone(), place: Some(place) })
        };
        let own = Property {
            name: Some(columns.called.clone()),
            kind: Some(FieldKind::Words),
            ..Property::default()
        };
        // The name of the row is always the first one.
        let first = column(&"title".to_owned()).unwrap_or(Column { property: own, place: None });
        // A line finds its day itself if the view does not say which one.
        let is_day = |word: &&String| {
            column(word)
                .is_some_and(|one| matches!(one.property.kind, Some(FieldKind::Date | FieldKind::DateTime)))
        };
        let day = || fields.iter().find(is_day).filter(|_| show.look == Look::Line);
        let by = show.by.as_ref().or_else(day).and_then(column);
        let mut all = vec![first];
        if matches!(show.look, Look::Calendar | Look::Line) {
            shown.by = by.as_ref().map(|_| all.len());
            all.extend(by.as_ref().map(|by| Column { property: by.property.clone(), place: by.place }));
        }
        let chosen = if show.fields.is_empty() { fields } else { &show.fields };
        for one in chosen.iter().filter_map(column) {
            if all.iter().all(|known| known.place != one.place) {
                all.push(one);
            }
        }
        shown.columns = all.iter().map(|one| as_column(&one.property)).collect();
        let most = self.most(show, read.rows.len());
        shown.more = read.rows.len().saturating_sub(most);
        let mut groups = by.as_ref().filter(|_| show.look == Look::Board).map(Groups::new);
        for row in read.rows.iter().take(most) {
            let face = self.ground.face(&row.from);
            let title = face.as_ref().map(|face| face.title.clone()).unwrap_or_default();
            let cells = all.iter().map(|one| match one.place.and_then(|place| row.cells.get(place)) {
                Some(held) => {
                    left_out_of(held, &one.property, &mut shown.notes);
                    cell(held, &one.property, self.ground)
                }
                None => ShownValue { words: vec![title.clone()], ..ShownValue::default() },
            });
            let cells = cells.collect();
            let group = groups.as_mut().zip(by.as_ref()).and_then(|(groups, by)| {
                let held = row.cells.get(by.place?)?;
                Some(groups.place(cell(held, &by.property, self.ground).words.first()))
            });
            shown.rows.push(ShownRow {
                page: face.as_ref().map(|face| face.key.clone()),
                icon: face.as_ref().and_then(|face| face.icon.clone()),
                color: face.and_then(|face| face.color),
                cells,
                group,
            });
        }
        shown.groups = groups.map(|groups| groups.names).unwrap_or_default();
        self.notes(&read.left_out, Some(read), &read.judged_partly, read.told.as_ref(), &mut shown.notes);
        if let RowsRead::Part(_) = read.read {
            note(&mut shown.notes, format!("Only the first {} rows are here.", ViewFile::MOST_ROWS));
        }
    }

    /// One row for each group of what was worked out.
    fn groups(&self, show: &Show, name: &str, result: &ViewResult, shown: &mut Shown) {
        self.notes_of(name, result, &mut shown.notes);
        let Some(work) = self.answer.view.work.get(name) else { return };
        let of = |word: &Option<String>| {
            let read = self.answer.view.read.get(&work.of)?;
            let place = read.fields.iter().position(|field| Some(field) == word.as_ref())?;
            self.answer.columns.get(&work.of)?.fields.get(place).cloned()
        };
        let by = of(&work.by).unwrap_or_default();
        let field = of(&work.field);
        let called = |other: &str| field.as_ref().map_or(other.to_owned(), |one| one.called().to_owned());
        let amount = Property {
            name: Some(match work.how {
                WorkHow::Count => "Count".to_owned(),
                WorkHow::Share => "Share".to_owned(),
                _ => called("Amount"),
            }),
            kind: match work.how {
                WorkHow::Smallest | WorkHow::Largest => field.as_ref().and_then(|field| field.kind),
                _ => Some(FieldKind::Number),
            },
            unit: result.unit.clone(),
            ..Property::default()
        };
        shown.columns = vec![as_column(&by), as_column(&amount)];
        shown.by = (show.look == Look::Line).then_some(0);
        let groups = match &result.gives {
            Ok(ViewGives::Groups { groups, .. }) => groups,
            Ok(ViewGives::One(_)) => return,
            Err(says) => return note(&mut shown.notes, sentence(says)),
        };
        let row = |of: ShownValue, added: Option<&ViewAdded>| {
            let worked = added.map(|added| ViewCell::WorkedOut(added.worked.clone()));
            let value = worked.map(|worked| cell(&worked, &amount, self.ground)).unwrap_or_default();
            // A group of a page opens it.
            let page = of.leads.first().cloned().flatten();
            let face = page.as_ref().and_then(|page| self.ground.face(page));
            let (icon, color) = face.map(|face| (face.icon, face.color)).unwrap_or_default();
            ShownRow { page: None, icon, color, cells: vec![of, value], group: None }
        };
        let mut rows = Vec::new();
        // A month without rows is no group, and in a line its place stays free. Else two that are far apart would look like
        // neighbours.
        let steps =
            if show.look == Look::Line { steps(groups, work.each, result.told.as_ref()) } else { None };
        if let Some(steps) = steps {
            for step in steps {
                let group = groups.iter().find(|group| group.of.as_ref() == Ok(&step));
                let of = ShownValue { words: vec![step], ..ShownValue::default() };
                rows.push(row(of, group.map(|group| &group.added)));
            }
        } else {
            for group in groups {
                let of = match &group.of {
                    Ok(words) => cell(&ViewCell::Held(vec![words.clone()]), &by, self.ground),
                    Err(lack) => ShownValue {
                        words: vec![format!("No {}", by.called())],
                        why: why(*lack, &by),
                        ..ShownValue::default()
                    },
                };
                rows.push(row(of, Some(&group.added)));
            }
        }
        for group in groups {
            left_out_of(&ViewCell::WorkedOut(group.added.worked.clone()), &amount, &mut shown.notes);
        }
        let most = self.most(show, rows.len());
        shown.more = rows.len().saturating_sub(most);
        rows.truncate(most);
        shown.rows = rows;
    }

    /// How many rows a look shows.
    fn most(&self, show: &Show, there: usize) -> usize {
        match (show.look, show.most) {
            (Look::Line, _) => there,
            (Look::Calendar, _) => IN_CALENDAR,
            _ if self.whole => there,
            (_, Some(most)) => usize::try_from(most).unwrap_or(there),
            _ => FIRST,
        }
    }

    /// What must be known to read a result right.
    fn notes_of(&self, name: &str, result: &ViewResult, notes: &mut Vec<ShownNote>) {
        let work = self.answer.view.work.get(name);
        let read = work.and_then(|work| self.answer.rows.get(&work.of));
        self.notes(&result.left_out, read, &result.judged_partly, result.told.as_ref(), notes);
        let mut without: BTreeMap<ViewLack, usize> = BTreeMap::new();
        let mut add = |added: &ViewAdded| {
            for (lack, rows) in &added.without {
                *without.entry(*lack).or_insert(0) += rows;
            }
        };
        match &result.gives {
            Ok(ViewGives::One(added)) => add(added),
            Ok(ViewGives::Groups { groups, in_several }) => {
                groups.iter().for_each(|group| add(&group.added));
                if *in_several > 0 {
                    let is = if *in_several == 1 { "is" } else { "are" };
                    let words = format!("{} {is} in more than one group.", many(*in_several, "row"));
                    note(notes, words);
                }
            }
            Err(_) => {}
        }
        let field = work.and_then(|work| work.field.as_ref()).and_then(|word| {
            let read = &work?.of;
            let place = self.answer.view.read.get(read)?.fields.iter().position(|field| field == word)?;
            Some(self.answer.columns.get(read)?.fields.get(place)?.called().to_owned())
        });
        for (lack, rows) in without {
            note(notes, lacking(rows, "row", field.as_deref().unwrap_or("value"), lack));
        }
    }

    fn notes(
        &self,
        left_out: &BTreeMap<(String, ViewLack), usize>,
        read: Option<&ViewRows>,
        judged_partly: &BTreeSet<String>,
        told: Option<&ViewTold>,
        notes: &mut Vec<ShownNote>,
    ) {
        for (what, pages) in left_out {
            let one = read.filter(|_| *pages == 1).and_then(|read| read.one_left_out.get(what));
            let page = one.and_then(|page| self.ground.face(page)).map(|face| face.key.clone());
            notes.push(ShownNote { words: lacking(*pages, "page", &what.0, what.1), page });
        }
        if !judged_partly.is_empty() {
            let names: Vec<String> = judged_partly.iter().cloned().collect();
            // Without a number, because that would tell of pages that nobody asked about.
            note(notes, format!("Some rows were chosen by {}, which does not have all values.", and(&names)));
        }
        let Some(told) = told else { return };
        note(notes, "Each point is as it was recorded by that day.".into());
        if told.waits > 0 {
            let have = if told.waits == 1 { "has" } else { "have" };
            note(notes, format!("{} {have} a newer value that waits.", many(told.waits, "page")));
        }
        for other in &told.other_units {
            let unit = other.unit.as_ref().map_or("without a unit".to_owned(), |unit| format!("in {unit}"));
            let day = day_in_words(&other.until);
            note(notes, format!("Before {day} {} was {unit}, and is not drawn.", other.property));
        }
    }
}

/// The columns of a board: the choices of its property in their order, and what else stands in the pages.
struct Groups {
    names: Vec<String>,
    without: String,
}

impl Groups {
    fn new(by: &Column) -> Self {
        let choices = by.property.choices.iter().filter(|choice| !choice.removed);
        Self {
            names: choices.map(|choice| choice.word.clone()).collect(),
            without: format!("No {}", by.property.called()),
        }
    }

    fn place(&mut self, name: Option<&String>) -> usize {
        let name = name.unwrap_or(&self.without);
        if let Some(place) = self.names.iter().position(|known| known == name) {
            return place;
        }
        self.names.push(name.clone());
        self.names.len() - 1
    }
}

pub(super) fn as_column(property: &Property) -> ShownColumn {
    ShownColumn {
        name: property.called().to_owned(),
        kind: property.kind.unwrap_or(FieldKind::Words),
        unit: property.unit.clone(),
    }
}

/// One value. A page that this reader may open has its title and leads there. Any other keeps the word that stands in the
/// page they read, whether it is hidden or not there.
pub(super) fn cell(held: &ViewCell, property: &Property, ground: &ViewGround) -> ShownValue {
    let words = match held.words() {
        Ok(words) => words,
        Err(lack) => {
            let worked =
                if let ViewCell::WorkedOut(worked) = held { worked.value.as_ref().err() } else { None };
            let all =
                worked.map(|lacks| lacks.iter().map(ToString::to_string).collect::<Vec<_>>().join(", and "));
            return ShownValue { why: all.or_else(|| why(lack, property)), ..ShownValue::default() };
        }
    };
    if !matches!(property.kind, Some(FieldKind::Page | FieldKind::Who)) {
        return ShownValue { words, ..ShownValue::default() };
    }
    let lead = |word: String| {
        let page = Key::parse(&word).ok();
        match page.as_ref().and_then(|page| ground.face(page)) {
            Some(face) => (face.title, Some(face.key.clone())),
            None => (word, None),
        }
    };
    let (words, leads): (Vec<_>, Vec<_>) = words.into_iter().map(lead).unzip();
    ShownValue { words, leads, ..ShownValue::default() }
}

/// Why nothing stands there. A place where nobody wrote anything is only empty.
fn why(lack: ViewLack, property: &Property) -> Option<String> {
    let called = property.called();
    match lack {
        ViewLack::Empty => None,
        ViewLack::Unclear => Some(format!("{called} cannot be read")),
        ViewLack::OutOfSight => Some(format!("the page that has {called} is not there")),
        ViewLack::OtherUnit => Some(format!("{called} was in another unit")),
    }
}

fn is_missing(property: &Property) -> String {
    format!("{} is missing", property.name.as_deref().unwrap_or("The value"))
}

/// Says which sums within a value left something out.
fn left_out_of(held: &ViewCell, property: &Property, notes: &mut Vec<ShownNote>) {
    let ViewCell::WorkedOut(worked) = held else { return };
    if worked.partly.is_empty() || worked.value.is_err() {
        return;
    }
    let parts: Vec<String> = worked.partly.keys().cloned().collect();
    note(notes, format!("{} leaves out pages without {}.", property.called(), and(&parts)));
}

/// So many pages or rows that have no value, such as `1 page has no Stock.`
fn lacking(many_of: usize, what: &str, property: &str, lack: ViewLack) -> String {
    let all = many(many_of, what);
    match lack {
        ViewLack::Empty => {
            format!("{all} {} no {property}.", if many_of == 1 { "has" } else { "have" })
        }
        ViewLack::Unclear => format!("{property} cannot be read on {all}."),
        ViewLack::OutOfSight => format!("The page that has {property} is not there for {all}."),
        ViewLack::OtherUnit => format!("{property} was in another unit on {all}."),
    }
}

fn note(notes: &mut Vec<ShownNote>, words: String) {
    notes.push(ShownNote { words, page: None });
}

/// A number that stands in the file has the unit of what is beside it.
fn with_unit(value: &mut Option<ShownValue>, unit: Option<&String>) {
    let Some(value) = value.as_mut().filter(|value| value.unit.is_none() && !value.words.is_empty()) else {
        return;
    };
    value.unit = unit.cloned();
}

/// The words of a text without what it cannot fill in. `None` if nothing is left.
fn joined(pieces: &[ViewPiece]) -> Option<String> {
    let one = |piece: &ViewPiece| match piece {
        ViewPiece::Words(words) => words.clone(),
        ViewPiece::Value(value) => value.cell.words().unwrap_or_default().join(", "),
    };
    Some(pieces.iter().map(one).collect::<String>()).filter(|words| !words.is_empty())
}

/// Every day, week, month or year from the first group to the last one, or each day that was looked at. `None` if the groups
/// are none of these.
fn steps(groups: &[ViewGroup], each: Option<Each>, told: Option<&ViewTold>) -> Option<Vec<String>> {
    if let Some(told) = told {
        return Some(told.days.clone());
    }
    let mut known = groups.iter().filter_map(|group| group.of.as_ref().ok());
    let first = known.next()?;
    let last = known.next_back().unwrap_or(first);
    let each = each.unwrap_or(Each::Day);
    let mut all = vec![first.clone()];
    while all.last()? != last {
        let next = after(all.last()?, each)?;
        // Words that are no days have no steps between them.
        if next > *last || all.len() >= MOST_STEPS {
            return None;
        }
        all.push(next);
    }
    Some(all)
}

/// The group after this one.
fn after(group: &str, each: Each) -> Option<String> {
    match each {
        Each::Day | Each::Week => {
            let days = if each == Each::Week { 7 } else { 1 };
            let day: Timestamp = format!("{group}T00:00:00Z").parse().ok()?;
            Some(day_of(Timestamp::from_millis(day.as_millis() + days * DAY).ok()?))
        }
        Each::Month => {
            let (year, month) = group.split_once('-')?;
            let (year, month): (u32, u32) = (year.parse().ok()?, month.parse().ok()?);
            let (year, month) = if month == 12 { (year + 1, 1) } else { (year, month + 1) };
            Some(format!("{year:04}-{month:02}"))
        }
        Each::Year => Some(format!("{:04}", group.parse::<u32>().ok()? + 1)),
    }
}

/// A day such as `3 March 2026`.
fn day_in_words(day: &str) -> String {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let words = || {
        let mut parts = day.splitn(3, '-');
        let (year, month, day) = (parts.next()?, parts.next()?, parts.next()?);
        let month = MONTHS.get(month.parse::<usize>().ok()?.checked_sub(1)?)?;
        Some(format!("{} {month} {year}", day.parse::<u32>().ok()?))
    };
    words().unwrap_or_else(|| day.to_owned())
}

/// The names in one line, such as `Stock, Zone and Supplier`.
pub(super) fn and<T: Display>(names: &[T]) -> String {
    match names {
        [] => String::new(),
        [one] => one.to_string(),
        [first @ .., last] => {
            let first: Vec<String> = first.iter().map(ToString::to_string).collect();
            format!("{} and {last}", first.join(", "))
        }
    }
}

fn many(number: usize, what: &str) -> String {
    format!("{number} {what}{}", if number == 1 { "" } else { "s" })
}

/// A sentence that begins and ends as people write it.
fn sentence(says: &str) -> String {
    let mut signs = says.trim_end_matches('.').chars();
    let first = signs.next().map(|first| first.to_uppercase().to_string()).unwrap_or_default();
    format!("{first}{}.", signs.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_keeps_the_place_of_a_month_without_rows() {
        let next = |group: &str, each| after(group, each).unwrap();
        assert_eq!(next("2026-12", Each::Month), "2027-01");
        assert_eq!(next("2026-02-28", Each::Day), "2026-03-01");
        assert_eq!(next("2026-12-28", Each::Week), "2027-01-04");
        assert_eq!(next("2026", Each::Year), "2027");
        assert_eq!(after("Fernhill Seeds", Each::Day), None);
    }

    #[test]
    fn what_was_left_out_is_said_as_people_say_it() {
        assert_eq!(lacking(1, "page", "Stock", ViewLack::Empty), "1 page has no Stock.");
        assert_eq!(lacking(2, "row", "Stock", ViewLack::Unclear), "Stock cannot be read on 2 rows.");
        assert_eq!(and(&["Stock", "Zone", "Supplier"]), "Stock, Zone and Supplier");
        assert_eq!(day_in_words("2026-03-03"), "3 March 2026");
        assert_eq!(sentence("only some rows are read"), "Only some rows are read.");
    }
}
