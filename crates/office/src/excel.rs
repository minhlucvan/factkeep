//! Workbooks: reading cells.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::ops::Range;
use std::sync::Arc;

use factkeep_contract::CellBlock;

use crate::look::{self, Look};
use crate::package::Package;
use crate::relations::{File, Link, links};
use crate::xml::{Event, Reader, Space, Tag};
use crate::{Card, Cell, Content, Piece, Place, Reading, Refusal, Sheet};

pub struct Listed {
    pub name: Arc<str>,
    hidden: bool,
    /// `None` for a sheet without cells, such as a chart.
    pub part: Option<String>,
}

pub struct Book {
    pub sheets: Vec<Listed>,
    pub since_1904: bool,
    /// It asks for a password before a change.
    pub closed: bool,
    /// Where the mark to calculate goes, and what is written there.
    pub calculate: (Range<usize>, String),
    /// The part that lists the sheets.
    pub text: String,
    looks: Vec<Look>,
    shared: Vec<String>,
    read: Vec<String>,
}

impl Book {
    pub fn open(file: &File) -> Result<Self, Refusal> {
        let text = file.package.text(&file.main)?;
        let links = links(&file.package, &file.main)?;
        let part =
            |kind: &str| links.iter().find(|link| link.kind == kind).map(|link| link.part()).transpose();
        let mut read = vec![file.main.clone()];
        let looks = match part("styles")? {
            Some(part) => looks(&part, &file.package.text(&part)?)?,
            None => Vec::new(),
        };
        let shared = match part("sharedStrings")? {
            Some(part) => {
                read.push(part.clone());
                shared(&part, &file.package)?
            }
            None => Vec::new(),
        };
        let mut reader = Reader::new(&file.main, &text)?;
        let mut sheets: Vec<Listed> = Vec::new();
        // There can be very many sheets and links, so nothing here goes through all of them for each.
        let mut by_id: HashMap<&str, &Link> = HashMap::new();
        for link in &links {
            by_id.entry(&link.id).or_insert(link);
        }
        let (mut names, mut parts) = (HashSet::new(), HashSet::new());
        let (mut since_1904, mut closed) = (false, false);
        // The mark comes behind these, in the order that Excel demands.
        let before = ["sheets", "functionGroups", "externalReferences", "definedNames"];
        let (mut calculate, mut calculate_text, mut found) = (0..0, String::new(), false);
        while let Some(event) = reader.next()? {
            let tag = match event {
                Event::Start(tag) if tag.space == Space::Sheet => tag,
                Event::End(Space::Sheet, name, at)
                    if !found && reader.depth() == 1 && before.contains(&name) =>
                {
                    calculate = at.end..at.end;
                    continue;
                }
                _ => continue,
            };
            match tag.name {
                "workbook" => calculate_text = format!("<{}calcPr fullCalcOnLoad=\"1\"/>", tag.prefix),
                "workbookPr" => since_1904 = tag.yes("date1904", false),
                "fileSharing" => closed = tag.find("hashValue").or(tag.find("reservationPassword")).is_some(),
                "sheet" => {
                    let link = tag.get_in(Space::Link, "id");
                    let link = link.and_then(|id| by_id.get(id.as_str()));
                    let link = link.ok_or_else(|| reader.broken("a sheet leads to no part"))?;
                    let name = tag.get("name").ok_or_else(|| reader.broken("a sheet has no name"))?;
                    let part = if link.kind == "worksheet" { Some(link.part()?) } else { None };
                    // Its name is kept three times, and its part too.
                    let words = 3 * (name.len() + part.as_ref().map_or(0, String::len));
                    file.package.room.take_one::<(Listed, Sheet, [String; 4])>(words)?;
                    if part.as_ref().is_some_and(|part| !parts.insert(part.to_ascii_lowercase())) {
                        return Err(reader.broken("two sheets are one part"));
                    }
                    if !names.insert(name.clone()) {
                        return Err(reader.broken("two sheets have the same name"));
                    }
                    sheets.push(Listed {
                        name: name.into(),
                        hidden: tag.get("state").is_some_and(|state| state != "visible"),
                        part,
                    });
                }
                "calcPr" => {
                    found = true;
                    match tag.find("fullCalcOnLoad") {
                        Some(old) => calculate = old.at.clone(),
                        None => {
                            let at = tag.at.start + 1 + tag.prefix.len() + tag.name.len();
                            calculate = at..at;
                        }
                    }
                    calculate_text = " fullCalcOnLoad=\"1\"".into();
                }
                _ => {}
            }
        }
        read.extend(sheets.iter().filter_map(|sheet| sheet.part.clone()));
        Ok(Self {
            sheets,
            since_1904,
            closed,
            calculate: (calculate, calculate_text),
            text,
            looks,
            shared,
            read,
        })
    }

    pub fn look(&self, tag: Option<usize>) -> Look {
        self.looks.get(tag.unwrap_or_default()).copied().unwrap_or_default()
    }

    /// What a cell holds. `None` if that is nothing.
    pub fn content(&self, reader_at: &str, found: &Found) -> Result<Option<Content>, Refusal> {
        let broken = |problem: String| Refusal::Broken { at: reader_at.to_owned(), problem };
        let kind = found.tag.get("t");
        let value = found.value.as_ref().map(|(value, _)| value.as_str());
        let held = match (kind.as_deref().unwrap_or("n"), value) {
            ("inlineStr", _) => found.inline.clone().map(Content::Words),
            (_, None) => None,
            ("s", Some(index)) => {
                let words = index.trim().parse().ok().and_then(|index: usize| self.shared.get(index));
                let words = words
                    .ok_or_else(|| broken(format!("{} names shared words that are not there", found.cell)))?;
                Some(Content::Words(words.clone()))
            }
            ("str", Some(words)) => Some(Content::Words(words.to_owned())),
            ("b", Some(yes)) => Some(Content::Value(if yes.trim() == "1" { "TRUE" } else { "FALSE" }.into())),
            ("e" | "d", Some(value)) => Some(Content::Value(value.to_owned())),
            ("n", Some(value)) if value.trim().is_empty() => None,
            ("n", Some(value)) => {
                let number: f64 =
                    value.trim().parse().ok().filter(|number: &f64| number.is_finite()).ok_or_else(|| {
                        broken(format!("{} holds a number that cannot be read", found.cell))
                    })?;
                Some(Content::Value(look::shown(number, self.look(found.look), self.since_1904)))
            }
            (kind, Some(_)) => {
                return Err(broken(format!("{} holds something unknown: `{kind}`", found.cell)));
            }
        };
        Ok(match (&found.formula, held) {
            (Some(formula), held) => {
                Some(Content::Formula { formula: formula.clone(), result: held.map(|held| held.to_string()) })
            }
            (None, Some(Content::Words(words))) if words.is_empty() => None,
            (None, held) => held,
        })
    }
}

/// The look of each kind of cell, by its number.
fn looks(part: &str, text: &str) -> Result<Vec<Look>, Refusal> {
    let mut reader = Reader::new(part, text)?;
    let mut codes: HashMap<u32, Look> = HashMap::new();
    let mut looks = Vec::new();
    let mut inside = "";
    while let Some(event) = reader.next()? {
        match event {
            Event::Start(tag) if tag.space == Space::Sheet => {
                let id = tag.get("numFmtId").and_then(|id| id.parse().ok()).unwrap_or(0);
                match (reader.depth(), tag.name, inside) {
                    (2, name, _) => inside = name,
                    (3, "numFmt", "numFmts") => {
                        codes.insert(id, Look::of(&tag.get("formatCode").unwrap_or_default()));
                    }
                    (3, "xf", "cellXfs") => {
                        looks.push(codes.get(&id).copied().unwrap_or_else(|| Look::built_in(id)))
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
    Ok(looks)
}

/// The words that cells share, by their number.
fn shared(part: &str, package: &Package) -> Result<Vec<String>, Refusal> {
    let text = package.text(part)?;
    let mut reader = Reader::new(part, &text)?;
    let mut all = Vec::new();
    while let Some(event) = reader.next()? {
        if let Event::Start(tag) = event
            && tag.is(Space::Sheet, "si")
        {
            let words = rich(&mut reader)?;
            package.room.take_one::<String>(words.len())?;
            all.push(words);
        }
    }
    Ok(all)
}

/// The words inside `si` or `is`, in all their looks, without the help for reading Japanese.
fn rich(reader: &mut Reader) -> Result<String, Refusal> {
    let outside = reader.depth().saturating_sub(1);
    let mut words = String::new();
    loop {
        match reader.next()? {
            Some(Event::Start(tag)) if tag.is(Space::Sheet, "rPh") => {
                reader.skip()?;
            }
            Some(Event::Start(tag)) if tag.is(Space::Sheet, "t") => words += &reader.words()?.0,
            Some(Event::End(..)) if reader.depth() == outside => return Ok(words),
            Some(_) => {}
            None => return Err(reader.broken("it ends too early")),
        }
    }
}

/// A cell as it stands in the file.
pub struct Found<'a> {
    pub cell: Cell,
    pub tag: Tag<'a>,
    /// All its bytes.
    pub at: Range<usize>,
    pub look: Option<usize>,
    pub formula: Option<String>,
    /// The cell whose array formula fills this one.
    pub filled_by: Option<Cell>,
    pub value: Option<(String, Range<usize>)>,
    pub inline: Option<String>,
    /// It has a part that this reader does not know.
    pub strange: bool,
}

/// What a walk through a sheet meets.
pub enum Met<'a, 'b> {
    /// A tag that belongs to no cell.
    Tag(&'b Tag<'a>),
    Cell(Found<'a>),
    /// A row after its cells: its tag and the bytes of its end.
    Row(u32, &'b Tag<'a>, Range<usize>),
    /// All rows: their tag and the bytes of its end.
    Rows(&'b Tag<'a>, Range<usize>),
}

/// The array formulas that reach into the row that is read. They never overlap, so one search finds the right one.
#[derive(Default)]
struct Arrays(BTreeMap<u32, (CellBlock, Cell)>);

impl Arrays {
    fn over(&mut self, cell: Cell) -> Option<Cell> {
        loop {
            let (column, (block, master)) = self.0.range(..=cell.column()).next_back()?;
            if block.last().row() >= cell.row() {
                return block.holds(cell).then_some(*master);
            }
            let column = *column;
            self.0.remove(&column);
        }
    }

    /// `None` if it meets another one.
    fn add(&mut self, block: CellBlock, master: Cell) -> Option<()> {
        while let Some((column, (known, _))) = self.0.range(..=block.last().column()).next_back() {
            if known.last().column() < block.first().column() {
                break;
            }
            if known.last().row() >= block.first().row() {
                return None;
            }
            let column = *column;
            self.0.remove(&column);
        }
        self.0.insert(block.first().column(), (block, master));
        Some(())
    }
}

/// Walks through a sheet. Rows and cells must be in order, as Excel demands.
pub fn walk<'a>(
    part: &'a str,
    text: &'a str,
    meet: &mut dyn FnMut(Met<'a, '_>) -> Result<(), Refusal>,
) -> Result<(), Refusal> {
    let mut reader = Reader::new(part, text)?;
    let mut arrays = Arrays::default();
    let mut shared: HashMap<String, Cell> = HashMap::new();
    let mut rows: Option<Tag> = None;
    let mut row: Option<(u32, Tag)> = None;
    let (mut last_row, mut last_column) = (0, 0);
    while let Some(event) = reader.next()? {
        match event {
            Event::Start(tag) if tag.is(Space::Sheet, "sheetData") => {
                if rows.replace(tag).is_some() {
                    return Err(reader.broken("it has rows inside of rows"));
                }
            }
            Event::Start(tag) if rows.is_none() => meet(Met::Tag(&tag))?,
            Event::Start(tag) if tag.is(Space::Sheet, "row") && row.is_none() => {
                let number = match tag.get("r") {
                    Some(number) => number.parse().ok(),
                    None => Some(last_row + 1),
                };
                let number = number.filter(|number| *number > last_row && Cell::new(1, *number).is_some());
                last_row = number.ok_or_else(|| reader.broken("its rows are not in order"))?;
                last_column = 0;
                row = Some((last_row, tag));
            }
            Event::Start(tag) if tag.is(Space::Sheet, "c") && row.is_some() => {
                let cell = match tag.get("r") {
                    Some(cell) => cell.parse().ok(),
                    None => Cell::new(last_column + 1, last_row),
                };
                let cell = cell.filter(|cell: &Cell| cell.row() == last_row && cell.column() > last_column);
                let cell = cell.ok_or_else(|| reader.broken("its cells are not in order"))?;
                last_column = cell.column();
                meet(Met::Cell(found(&mut reader, tag, cell, &mut arrays, &mut shared)?))?;
            }
            // Something of a later Excel, between the cells. It stays as it is.
            Event::Start(_) => {
                reader.skip()?;
            }
            Event::End(Space::Sheet, "row", at) => {
                if let Some((number, tag)) = row.take() {
                    meet(Met::Row(number, &tag, at))?;
                }
            }
            Event::End(Space::Sheet, "sheetData", at) => {
                if let Some(tag) = rows.take() {
                    meet(Met::Rows(&tag, at))?;
                }
            }
            _ => {}
        }
    }
    Ok(())
}

fn found<'a>(
    reader: &mut Reader<'a>,
    tag: Tag<'a>,
    cell: Cell,
    arrays: &mut Arrays,
    shared: &mut HashMap<String, Cell>,
) -> Result<Found<'a>, Refusal> {
    let mut found = Found {
        cell,
        at: tag.at.clone(),
        look: tag.get("s").and_then(|look| look.parse().ok()),
        formula: None,
        filled_by: None,
        value: None,
        inline: None,
        strange: tag.find("vm").or(tag.find("cm")).is_some(),
        tag,
    };
    let outside = reader.depth().saturating_sub(1);
    loop {
        match reader.next()? {
            Some(Event::Start(tag)) if tag.is(Space::Sheet, "f") && found.formula.is_none() => {
                let words = reader.words()?.0;
                let kind = tag.get("t").unwrap_or_default();
                if matches!(kind.as_str(), "array" | "dataTable") {
                    let block = tag.get("ref").and_then(|block| block.parse::<CellBlock>().ok());
                    let block = block.filter(|block| block.first() == cell);
                    let added = block.and_then(|block| arrays.add(block, cell));
                    added.ok_or_else(|| reader.broken("an array formula has no clear place"))?;
                }
                let index = tag.get("si").filter(|_| kind == "shared");
                found.formula = Some(match (words.is_empty(), index) {
                    (false, index) => {
                        shared.extend(index.map(|index| (index, cell)));
                        words
                    }
                    (true, Some(index)) => match shared.get(&index) {
                        Some(first) => format!("(the formula of {first}, moved)"),
                        None => "(a shared formula)".into(),
                    },
                    (true, None) if kind == "dataTable" => "(a data table)".into(),
                    (true, None) => "(an empty formula)".into(),
                });
            }
            Some(Event::Start(tag)) if tag.is(Space::Sheet, "v") && found.value.is_none() => {
                let (words, end) = reader.words()?;
                found.value = Some((words, tag.at.start..end.end));
            }
            Some(Event::Start(tag)) if tag.is(Space::Sheet, "is") && found.inline.is_none() => {
                found.inline = Some(rich(reader)?);
            }
            Some(Event::Start(_)) => {
                found.strange = true;
                reader.skip()?;
            }
            Some(Event::End(_, _, at)) if reader.depth() == outside => {
                found.at.end = at.end;
                break;
            }
            Some(_) => {}
            None => return Err(reader.broken("it ends too early")),
        }
    }
    if let (None, Some(master)) = (&found.formula, arrays.over(cell)) {
        found.filled_by = Some(master);
        found.formula = Some(format!("(part of the array formula in {master})"));
    }
    Ok(found)
}

pub fn read(file: &File) -> Result<Reading, Refusal> {
    let book = Book::open(file)?;
    let mut card = Card::default();
    let mut text = Vec::new();
    for listed in &book.sheets {
        let mut sheet = Sheet { name: listed.name.clone(), hidden: listed.hidden, filled: 0, formulas: 0 };
        if let Some(part) = &listed.part {
            walk(part, &file.package.text(part)?, &mut |met| {
                let Met::Cell(found) = met else { return Ok(()) };
                if let Some(content) = book.content(part, &found)? {
                    file.package.room.take_one::<Piece>(content.len())?;
                    sheet.filled += 1;
                    sheet.formulas += usize::from(found.formula.is_some());
                    text.push(Piece {
                        place: Place::Cell { sheet: listed.name.clone(), cell: found.cell },
                        content,
                    });
                }
                Ok(())
            })?;
        }
        card.sheets.push(sheet);
    }
    card.not_read = file.not_read(&book.read);
    Ok(Reading { card, text })
}
