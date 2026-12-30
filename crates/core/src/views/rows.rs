//! The rows that a view reads, out of what its reader may read.
//!
//! This rule knows nothing of rights. Whoever calls it gives it only what the reader may read, and what is not there is
//! told in the same words, whether it is hidden or gone. Nothing is dropped in silence: a row that nobody can judge is
//! counted, with the reason.

use std::borrow::Cow;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    FieldKind, Given, Key, Property, ReadFrom, Test, Timestamp, ViewAsk, ViewFile, ViewRead, ViewSort,
};

use super::slots::{Days, Slot, alone, count_of_days, pieces, plain};
use super::source::{Meaning, Source, kind, kind_at_the_end, place, source};
use super::{RowsRead, ViewWorld, setting_problem};
use crate::collections::{compared, holds_on, words};
use crate::fields::{Field, FieldValue, Said, fits, said_of};
use crate::formula::{Got, Lack, LeadsTo, Worked};
use crate::plain::quoted;

const DAY: i64 = 24 * 60 * 60 * 1_000;

/// Something that can be a row: a page, a task, a line of the journal or a fact.
#[derive(Clone, Debug)]
pub struct ViewThing {
    /// Where it stands. A line of the journal has the key of what it is about.
    pub key: Key,
    /// The word of its kind, if it is a page and has one.
    pub kind: Option<String>,
    /// What each one of its sort has, by the words of the view, such as `title` and `page.changed`.
    pub fixed: Vec<Field>,
    /// What stands in the page itself.
    pub fields: Vec<Field>,
    /// What is worked out for the page, by the ids of the properties. One that is not in here is told as unclear, because
    /// what the page itself says of it never counts.
    ///
    /// **It is worked out for this reader alone.** A sum in it, and how many pages it left out, count only pages that the
    /// reader may read. A page that is hidden must not change either of them, or the answer would tell of it.
    pub worked: BTreeMap<String, Worked>,
}

/// All that the reader may read, and nothing else. In a past view, all of it is of that day.
#[derive(Clone, Copy)]
pub struct ViewLand<'a> {
    /// The pages.
    pub pages: &'a [ViewThing],
    /// The tasks.
    pub tasks: &'a [ViewThing],
    /// The journal.
    pub journal: &'a [ViewThing],
    /// The facts.
    pub facts: &'a [ViewThing],
    /// Where a page stands now that left this address. Say nothing of one that the reader may not read.
    pub now: &'a dyn Fn(&Key) -> Option<Key>,
    /// Where a link on a page leads, as everywhere else: by address, by title, or by what stands nearby. Say nothing if it
    /// leads to a page that the reader may not read, as if it led nowhere.
    pub leads: LeadsTo<'a>,
}

/// Who looks, and from where.
#[derive(Clone, Copy, Debug)]
pub struct ViewReader<'a> {
    /// Their page, such as `people/ana`.
    pub me: Option<&'a str>,
    /// The day on which they look, such as `2026-12-29`. In a past view it is the day of that view.
    pub today: &'a str,
    /// The page on which the view stands.
    pub this: Option<&'a Key>,
    /// What they or the page set. All else is as it starts.
    pub set: &'a BTreeMap<String, String>,
}

/// What a row has under one word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ViewCell {
    /// These values, by the words of now. A page or a person is the address where it stands now.
    Held(Vec<String>),
    /// What is worked out for the page, or why nothing is, with all that it left out. Whoever shows it says so.
    WorkedOut(Worked),
    /// There is none, for this reason.
    Lacks(ViewLack),
}

impl ViewCell {
    /// The values as people read them, or why there is none.
    ///
    /// # Errors
    ///
    /// The reason in short. A value that is worked out knows more about it.
    pub fn words(&self) -> Result<Vec<String>, ViewLack> {
        match self {
            Self::Held(words) => Ok(words.clone()),
            Self::Lacks(lack) => Err(*lack),
            Self::WorkedOut(Worked { value: Ok(Got::People(all)), .. }) => Ok(all.iter().cloned().collect()),
            Self::WorkedOut(Worked { value: Ok(got), .. }) => Ok(vec![got.to_string()]),
            Self::WorkedOut(Worked { value: Err(lacks), .. }) => {
                let is_empty =
                    |lack: &Lack| matches!(lack, Lack::Missing(_) | Lack::Nobody(_) | Lack::Gone(_));
                Err(if lacks.iter().all(is_empty) { ViewLack::Empty } else { ViewLack::Unclear })
            }
        }
    }
}

/// Why there is no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ViewLack {
    /// Nobody wrote one.
    Empty,
    /// Two are there and not the same, or it is none of its kind.
    Unclear,
    /// It stands on a page that is not there, or that the reader may not read. Nobody is told which.
    OutOfSight,
}

/// One row, with the page from which it came.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewRow {
    /// Where it came from.
    pub from: Key,
    /// What it has, in the order of `fields`.
    pub cells: Vec<ViewCell>,
}

/// What a read gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewRows {
    /// The rows, in their order.
    pub rows: Vec<ViewRow>,
    /// Whether these are all. Ask [`part_problem`](super::part_problem) before anything is worked out.
    pub read: RowsRead,
    /// How many are not in the rows because nobody can say whether they belong there: for each property and reason.
    /// Whoever shows a result of these rows says so beside it.
    pub left_out: BTreeMap<(String, ViewLack), usize>,
    /// The properties by whose sums some rows were judged, although these sums left out pages without a value. Such a row
    /// can be in the rows or not. Whoever shows a result of these rows says it once, by the names.
    pub judged_partly: BTreeSet<String>,
}

/// The rows of each read, by its name.
///
/// Ask [`view_faults`](super::view_faults) first: this only says that something is wrong, and not all of it.
///
/// # Errors
///
/// In a sentence for people, if the view cannot be read for this reader on this page.
pub fn view_rows(
    view: &ViewFile,
    world: &ViewWorld<'_>,
    land: &ViewLand<'_>,
    reader: &ViewReader<'_>,
) -> Result<BTreeMap<String, ViewRows>, String> {
    if view.read.len() > ViewFile::MOST_READS {
        return Err(format!("a view has at most {} reads", ViewFile::MOST_READS));
    }
    for (name, words) in reader.set {
        if let Some(says) = setting_problem(view, name, words) {
            return Err(says);
        }
    }
    let pages = land.pages.iter().map(|page| (&page.key, page)).collect();
    let reading = Reading { view, world, land, reader, pages };
    let mut found: BTreeMap<&str, Picked<'_>> = BTreeMap::new();
    // A read can take the rows of another one, so each round does those that have what they need.
    for _ in 0..view.read.len() {
        for (name, read) in
            view.read.iter().filter(|(name, _)| !found.contains_key(name.as_str())).collect::<Vec<_>>()
        {
            let before = match &read.read {
                Some(other) => match found.get(other.as_str()) {
                    Some(before) => Some(before),
                    None => continue,
                },
                None => None,
            };
            let picked = reading.pick(name, read, before)?;
            found.insert(name, picked);
        }
    }
    let mut all = BTreeMap::new();
    for (name, read) in &view.read {
        let picked = found.remove(name.as_str()).ok_or("the reads go in a circle")?;
        let of = reading.source(name)?;
        let words = read.fields.iter().map(|word| of.find(word)).collect::<Result<Vec<_>, _>>()?;
        let mut rows = Vec::new();
        for thing in picked.things {
            let cells = words.iter().map(|meaning| reading.cell(thing, meaning)).collect();
            rows.push(ViewRow { from: thing.key.clone(), cells });
        }
        let Picked { read, left_out, judged_partly, .. } = picked;
        all.insert(name.clone(), ViewRows { rows, read, left_out, judged_partly });
    }
    Ok(all)
}

/// What a read chose.
struct Picked<'a> {
    things: Vec<&'a ViewThing>,
    read: RowsRead,
    left_out: BTreeMap<(String, ViewLack), usize>,
    judged_partly: BTreeSet<String>,
}

/// Whether a row belongs to a read.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Judged {
    Yes,
    No,
    /// Nobody can say, because this property has no value.
    Open(String, ViewLack),
}

/// What came of a condition for one row.
struct Verdict {
    judged: Judged,
    /// The sums on which it hangs and that left something out. None, if it would be the same without them.
    partly: BTreeSet<String>,
}

impl Verdict {
    fn of(judged: Judged) -> Self {
        Self { judged, partly: BTreeSet::new() }
    }
}

/// A condition whose words in braces have their values.
enum Asked {
    Any(Vec<Asked>),
    One { meaning: Box<Meaning>, test: Test, wanted: Wanted },
}

/// What a condition compares with.
#[derive(Clone, Debug)]
enum Wanted {
    /// This. Without words nothing is like it, such as `{me}` where nobody looks.
    Words(Option<String>),
    /// A property of the open page that has no value.
    Lacks(String, ViewLack),
    /// What this property of the open page has, and that is a sum that left something out.
    Partly(String, String),
}

struct Reading<'a> {
    view: &'a ViewFile,
    world: &'a ViewWorld<'a>,
    land: &'a ViewLand<'a>,
    reader: &'a ViewReader<'a>,
    pages: BTreeMap<&'a Key, &'a ViewThing>,
}

impl<'a> Reading<'a> {
    fn source(&self, name: &str) -> Result<Source<'a>, String> {
        source(self.view, name, self.world)
            .ok_or_else(|| format!("nobody knows where the rows of {} come from", quoted(name)))
    }

    fn pick(&self, name: &str, read: &ViewRead, before: Option<&Picked<'a>>) -> Result<Picked<'a>, String> {
        let of = self.source(name)?;
        let only = read.only.iter().filter_map(|ask| self.asked(ask, &of).transpose());
        let only = only.collect::<Result<Vec<_>, _>>()?;
        let things = match before {
            Some(before) => before.things.clone(),
            None => self.things(read)?,
        };
        let mut left_out = before.map(|before| before.left_out.clone()).unwrap_or_default();
        let mut judged_partly = before.map(|before| before.judged_partly.clone()).unwrap_or_default();
        let mut kept = Vec::new();
        for thing in things {
            let verdict = all(only.iter().map(|one| self.judge(thing, one)));
            judged_partly.extend(verdict.partly);
            match verdict.judged {
                Judged::Yes => kept.push(thing),
                Judged::No => {}
                Judged::Open(property, lack) => *left_out.entry((property, lack)).or_insert(0) += 1,
            }
        }
        if let Some(sort) = &read.sort {
            self.sort(&mut kept, &of.find(&sort.property)?, sort);
        }
        let read = match before {
            Some(before) => before.read.kept(kept.len()),
            None => RowsRead::found(kept.len()),
        };
        kept.truncate(ViewFile::MOST_ROWS);
        Ok(Picked { things: kept, read, left_out, judged_partly })
    }

    /// What the read takes before its conditions, by title, so that the same pages always stand in the same order.
    fn things(&self, read: &ViewRead) -> Result<Vec<&'a ViewThing>, String> {
        let all = match read.from {
            None => self.land.pages,
            Some(ReadFrom::Tasks) => self.land.tasks,
            Some(ReadFrom::Journal) => self.land.journal,
            Some(ReadFrom::Facts) => self.land.facts,
        };
        let below = read.below.as_deref().map(place).filter(|place| !place.is_empty());
        let below = below.map(Key::parse).transpose().map_err(|wrong| wrong.to_string())?;
        let is_there = |thing: &&ViewThing| {
            read.kind.as_ref().is_none_or(|kind| thing.kind.as_ref() == Some(kind))
                && below.as_ref().is_none_or(|below| thing.key != *below && thing.key.is_within(below))
        };
        let mut things: Vec<&ViewThing> = all.iter().filter(is_there).collect();
        if read.from != Some(ReadFrom::Journal) {
            things.sort_by_cached_key(|thing| (title(thing), thing.key.clone()));
        }
        Ok(things)
    }

    /// Those with nothing there come last, whatever the order is.
    fn sort(&self, things: &mut Vec<&'a ViewThing>, by: &Meaning, sort: &ViewSort) {
        let kind = by.property.kind.unwrap_or(FieldKind::Words);
        let place = |word: &str| {
            let choices = &by.property.choices;
            choices.iter().position(|choice| choice.word == word).unwrap_or(choices.len())
        };
        let key = |thing: &'a ViewThing| match self.cell(thing, by).words() {
            Ok(words) => words.into_iter().next().map(|word| (place(&word), word)),
            Err(_) => None,
        };
        let mut all: Vec<_> = things.iter().map(|thing| (key(thing), *thing)).collect();
        all.sort_by(|(one, _), (two, _)| match (one, two) {
            (Some((place, one)), Some((other, two))) => {
                let order = place.cmp(other).then_with(|| compared(one, two, kind));
                if sort.down { order.reverse() } else { order }
            }
            (None, None) => Ordering::Equal,
            (one, two) => two.is_some().cmp(&one.is_some()),
        });
        *things = all.into_iter().map(|(_, thing)| thing).collect();
    }

    /// The condition for this reader. `None` if it asks for a setting that nobody set: then it does not count.
    fn asked(&self, ask: &ViewAsk, of: &Source<'_>) -> Result<Option<Asked>, String> {
        if !ask.any.is_empty() {
            let any = ask.any.iter().filter_map(|one| self.asked(one, of).transpose());
            let any = any.collect::<Result<Vec<_>, _>>()?;
            return Ok((!any.is_empty()).then_some(Asked::Any(any)));
        }
        let (Some(word), Some(test)) = (&ask.property, ask.test) else {
            return Err("a condition needs `property` and `test`".into());
        };
        let meaning = Box::new(of.find(word)?);
        let wanted = match &ask.value {
            None => Wanted::Words(None),
            Some(given) => match self.value(given, 0)? {
                Some(wanted) => wanted,
                None => return Ok(None),
            },
        };
        Ok(Some(Asked::One { meaning, test, wanted }))
    }

    /// What this means now for this reader. `None` for a setting that nobody set.
    fn value(&self, given: &Given, deep: usize) -> Result<Option<Wanted>, String> {
        let text = given.to_string();
        let known = |words: String| Ok(Some(Wanted::Words(Some(words))));
        let Some(slot) = alone(&pieces(&text)?) else { return known(plain(&text)) };
        match slot {
            Slot::Me => Ok(Some(Wanted::Words(self.reader.me.map(str::to_owned)))),
            Slot::This => known(self.this()?.key.to_string()),
            Slot::OfThis(word) => {
                let on = self.view.stands_on().and_then(|word| kind(word, self.world));
                let on = on.ok_or("nobody knows on which kind of page the view stands")?;
                let meaning = Source::of_kind(on, self.world).find(&word)?;
                let cell = self.cell(self.this()?, &meaning);
                Ok(Some(match cell.words() {
                    Err(lack) => Wanted::Lacks(word, lack),
                    Ok(words) if words.len() > 1 => Wanted::Lacks(word, ViewLack::Unclear),
                    Ok(mut words) if is_partly(&cell) && !words.is_empty() => {
                        Wanted::Partly(words.remove(0), word)
                    }
                    Ok(words) => Wanted::Words(words.into_iter().next()),
                }))
            }
            Slot::Today(None) => known(self.reader.today.to_owned()),
            Slot::Today(Some(Days::Fixed(days))) => known(self.day(days)?),
            Slot::Today(Some(Days::Setting { name, is_back })) => match self.setting(&name, deep)? {
                None => Ok(None),
                Some(Wanted::Words(Some(words))) => known(self.day_away(&words, is_back)?),
                Some(Wanted::Partly(words, name)) => {
                    Ok(Some(Wanted::Partly(self.day_away(&words, is_back)?, name)))
                }
                Some(other) => Ok(Some(other)),
            },
            Slot::Name(name) => self.setting(&name, deep),
        }
    }

    fn setting(&self, name: &str, deep: usize) -> Result<Option<Wanted>, String> {
        if let Some(words) = self.reader.set.get(name) {
            return Ok(Some(Wanted::Words(Some(words.clone()))));
        }
        let setting = self.view.can_set.get(name);
        let setting = setting.ok_or_else(|| format!("there is no setting {}", quoted(name)))?;
        // As many steps as there are settings are a circle.
        if deep > self.view.can_set.len() {
            return Err(format!("the setting {} goes in a circle", quoted(name)));
        }
        setting.start.as_ref().map_or(Ok(None), |start| self.value(start, deep + 1))
    }

    fn day_away(&self, words: &str, is_back: bool) -> Result<String, String> {
        let days = count_of_days(words).ok_or_else(|| format!("{} is no number of days", quoted(words)))?;
        self.day(if is_back { -days } else { days })
    }

    /// So many days after the day on which somebody looks.
    fn day(&self, days: i64) -> Result<String, String> {
        let today = Timestamp::end_of_day(self.reader.today, 0).map_err(|wrong| wrong.to_string())?;
        let day =
            Timestamp::from_millis(today.as_millis() + days * DAY).map_err(|wrong| wrong.to_string())?;
        Ok(crate::day_of(day))
    }

    fn this(&self) -> Result<&'a ViewThing, String> {
        let this = self.reader.this.and_then(|this| self.page(this));
        this.ok_or_else(|| "this view needs the page on which it stands, and there is none".into())
    }

    /// The page at this address, or the one that left it.
    fn page(&self, key: &Key) -> Option<&'a ViewThing> {
        self.pages.get(key).or_else(|| self.pages.get(&(self.land.now)(key)?)).copied()
    }

    /// The thing on which the property stands: this one, or the page to which it leads.
    fn holder(&self, thing: &'a ViewThing, meaning: &Meaning) -> Result<&'a ViewThing, ViewLack> {
        let Some(through) = &meaning.through else { return Ok(thing) };
        let words = self.cell(thing, through).words()?;
        let first = match words.as_slice() {
            [] => return Err(ViewLack::Empty),
            [one] => one,
            _ => return Err(ViewLack::Unclear),
        };
        let page = led_to(first).and_then(|key| self.page(&key)).ok_or(ViewLack::OutOfSight)?;
        // Of another kind, the same id would be another property.
        if page.kind.as_deref() != kind_at_the_end(&through.property) {
            return Err(ViewLack::Unclear);
        }
        Ok(page)
    }

    fn cell(&self, thing: &'a ViewThing, meaning: &Meaning) -> ViewCell {
        let holder = match self.holder(thing, meaning) {
            Ok(holder) => holder,
            Err(lack) => return ViewCell::Lacks(lack),
        };
        let property = &meaning.property;
        let fields = if meaning.is_fixed() {
            &holder.fixed
        } else if property.is_worked_out() {
            let worked = holder.worked.get(&property.id).cloned();
            return worked.map_or(ViewCell::Lacks(ViewLack::Unclear), ViewCell::WorkedOut);
        } else {
            &holder.fields
        };
        match said_of(property, fields) {
            Said::Missing | Said::Empty => ViewCell::Lacks(ViewLack::Empty),
            Said::Both(_) => ViewCell::Lacks(ViewLack::Unclear),
            Said::Held(FieldValue::AsIs(_)) => ViewCell::Lacks(ViewLack::Unclear),
            Said::Held(held) if is_link(property) => {
                ViewCell::Held(words(held).into_iter().map(|word| self.address(&holder.key, word)).collect())
            }
            Said::Held(held) => {
                ViewCell::Held(words(held).into_iter().map(|word| shown(property, word)).collect())
            }
        }
    }

    /// What a condition asks: the fields of the page, or for a value that is worked out a field that says it.
    fn fields(&self, thing: &'a ViewThing, meaning: &Meaning) -> Result<Cow<'a, [Field]>, ViewLack> {
        let holder = self.holder(thing, meaning)?;
        if meaning.is_fixed() {
            return Ok(Cow::Borrowed(&holder.fixed));
        }
        if !meaning.property.is_worked_out() {
            return Ok(Cow::Borrowed(&holder.fields));
        }
        let mut words = self.cell(thing, meaning).words()?;
        let held = if words.len() == 1 { FieldValue::One(words.remove(0)) } else { FieldValue::Many(words) };
        Ok(Cow::Owned(vec![Field { name: meaning.property.field.clone(), held }]))
    }

    fn judge(&self, thing: &'a ViewThing, asked: &Asked) -> Verdict {
        let (meaning, test, wanted) = match asked {
            Asked::Any(any) => return self.any(thing, any),
            Asked::One { meaning, test, wanted } => (meaning, *test, wanted),
        };
        let judged = self.compare(thing, meaning, test, wanted);
        let mut partly = BTreeSet::new();
        // Whether there is a sum at all is the same with and without the pages that it left out.
        if !matches!(test, Test::Filled | Test::Empty | Test::Missing) && !matches!(judged, Judged::Open(..))
        {
            if let Wanted::Partly(_, name) = wanted {
                partly.insert(name.clone());
            }
            if meaning.property.is_worked_out() && is_partly(&self.cell(thing, meaning)) {
                partly.insert(meaning.property.called().to_owned());
            }
        }
        Verdict { judged, partly }
    }

    fn compare(&self, thing: &'a ViewThing, meaning: &Meaning, test: Test, wanted: &Wanted) -> Judged {
        let property = &meaning.property;
        let open = |lack| Judged::Open(property.called().to_owned(), lack);
        let fields = match self.fields(thing, meaning) {
            Ok(fields) => fields,
            // Whoever is not there has no value on their page either.
            Err(ViewLack::Empty) => Cow::Borrowed(&[][..]),
            Err(lack) => return open(lack),
        };
        let wanted = match wanted {
            Wanted::Lacks(name, lack) => return Judged::Open(name.clone(), *lack),
            Wanted::Words(words) => words.as_deref(),
            Wanted::Partly(words, _) => Some(words.as_str()),
        };
        if matches!(test, Test::Over | Test::Under) {
            // Nothing is neither more nor less than something, and to drop it in silence would make a sum look whole.
            match said_of(property, &fields) {
                Said::Missing | Said::Empty => return open(ViewLack::Empty),
                Said::Held(held) if !fits(property, property.kind.unwrap_or(FieldKind::Words), held) => {
                    return open(ViewLack::Unclear);
                }
                Said::Held(_) | Said::Both(_) => {}
            }
        }
        let is_so = match (test, wanted) {
            (Test::Is | Test::IsNot, wanted) if is_link(property) => match said_of(property, &fields) {
                Said::Both(_) => None,
                Said::Missing | Said::Empty => Some(test == Test::IsNot),
                Said::Held(held) => {
                    // What is asked for stands on no page, and what is held stands on its own one.
                    let wanted = wanted.map(|wanted| self.end(None, wanted));
                    let from = self.holder(thing, meaning).ok().map(|holder| &holder.key);
                    let is_one = words(held).into_iter().any(|word| Some(self.end(from, word)) == wanted);
                    Some(is_one == (test == Test::Is))
                }
            },
            (Test::Is | Test::Has | Test::Over | Test::Under, None) => Some(false),
            (Test::IsNot, None) => Some(true),
            (_, wanted) => holds_on(&fields, property, test, wanted.unwrap_or_default()),
        };
        match is_so {
            Some(true) => Judged::Yes,
            Some(false) => Judged::No,
            None => open(ViewLack::Unclear),
        }
    }

    /// One that fits is enough. If none does and one is open, nobody can say.
    fn any(&self, thing: &'a ViewThing, any: &[Asked]) -> Verdict {
        one_decides(any.iter().map(|one| self.judge(thing, one)), &Judged::Yes, Judged::No)
    }

    /// The page that a word on a page means. Without brackets it is an address, and nothing else.
    fn led(&self, from: Option<&Key>, word: &str) -> Option<&'a ViewThing> {
        match from.filter(|_| is_in_brackets(word)) {
            Some(from) => self.pages.get(&(self.land.leads)(from, word)?).copied(),
            None => self.page(&led_to(word)?),
        }
    }

    /// The address that a link means, so that one page has one word however it is written. Words that lead nowhere stay.
    fn address(&self, from: &Key, word: &str) -> String {
        let page = self.led(Some(from), word).map(|page| page.key.to_string());
        let bare = || led_to(word).filter(|_| is_in_brackets(word)).map(|key| key.to_string());
        page.or_else(bare).unwrap_or_else(|| word.to_owned())
    }

    /// Where a link leads now, or the words as they are.
    fn end(&self, from: Option<&Key>, word: &str) -> String {
        let page = self.led(from, word).map(|page| page.key.to_string());
        let bare = || led_to(word).map(|key| key.to_string());
        page.or_else(bare).unwrap_or_else(|| word.to_owned())
    }
}

/// One that does not fit is enough. If all others do and one is open, nobody can say.
fn all(verdicts: impl Iterator<Item = Verdict>) -> Verdict {
    one_decides(verdicts, &Judged::No, Judged::Yes)
}

/// Many as one, where a single one that is `decides` is enough, and `else_it_is` holds if none is that and none is open.
fn one_decides(verdicts: impl Iterator<Item = Verdict>, decides: &Judged, else_it_is: Judged) -> Verdict {
    let mut found = Verdict::of(else_it_is);
    for one in verdicts {
        // It hangs on no sum that left something out, so nothing else matters.
        if one.judged == *decides && one.partly.is_empty() {
            return one;
        }
        found.partly.extend(one.partly);
        let is_open = matches!(found.judged, Judged::Open(..));
        if one.judged == *decides
            || (matches!(one.judged, Judged::Open(..)) && !is_open && found.judged != *decides)
        {
            found.judged = one.judged;
        }
    }
    found
}

/// Whether it is a sum that left something out.
fn is_partly(cell: &ViewCell) -> bool {
    matches!(cell, ViewCell::WorkedOut(worked) if worked.value.is_ok() && !worked.partly.is_empty())
}

/// The page that a value names, with brackets or without.
fn led_to(word: &str) -> Option<Key> {
    let word = word.trim();
    let inside = word.strip_prefix("[[").and_then(|word| word.strip_suffix("]]")).unwrap_or(word);
    let to = inside.split(['|', '#']).next().unwrap_or(inside).trim().trim_start_matches('/');
    Key::parse(to.strip_suffix(".md").unwrap_or(to)).ok()
}

fn is_in_brackets(word: &str) -> bool {
    word.trim().starts_with("[[")
}

fn is_link(property: &Property) -> bool {
    matches!(property.kind, Some(FieldKind::Page | FieldKind::Who))
}

fn shown(property: &Property, word: &str) -> String {
    property.choice(word).map_or(word, |choice| &choice.word).to_owned()
}

fn title(thing: &ViewThing) -> String {
    let title = thing.fixed.iter().find(|field| field.name == super::source::TITLE);
    title.map(|title| words(&title.held).join(", ").to_lowercase()).unwrap_or_default()
}
