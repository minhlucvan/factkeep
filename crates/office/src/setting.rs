//! Workbooks: setting cells.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};
use std::ops::Range;
use std::sync::Arc;

use factkeep_contract::CellBlock;

use crate::done::Done;
use crate::excel::{Book, Found, Listed, Met, walk};
use crate::look::{self, Look};
use crate::package::Package;
use crate::relations::{File, links};
use crate::xml::{Event, Reader, Space, Splice, Tag, can_hold, escaped, keeps_white, spliced};
use crate::{Cell, ChangedPlace, Content, Edit, Piece, Place, Refusal, Value};

/// Excel holds no longer words in one cell.
const LONGEST: usize = 32_767;

/// A cell to set, and what became of it.
struct Target<'a> {
    /// Which edit it is, from 0.
    edit: usize,
    value: Cow<'a, Value>,
    before: Option<Content>,
    after: Option<Content>,
    /// It has its place in the new sheet.
    done: bool,
}

/// One sheet while it is changed.
struct Setting<'a> {
    package: &'a Package<'a>,
    book: &'a Book,
    listed: &'a Listed,
    part: &'a str,
    text: &'a str,
    /// How many edits there are in all sheets.
    edits: usize,
    targets: BTreeMap<Cell, Target<'a>>,
    splices: Vec<Splice>,
    /// The look of columns: the first, the last, and the number of the look.
    columns: Vec<(u32, u32, usize)>,
    /// The row that was read last.
    last_row: u32,
    /// Where the cells of this row begin, if a cell of the row is set.
    cells: Vec<(Cell, usize)>,
    /// Cells that belong to something larger, and to what.
    closed: Vec<(CellBlock, &'static str)>,
    /// Cells with a rule for what may be typed.
    ruled: Vec<CellBlock>,
    /// The hint how far the sheet goes.
    reach: Option<(CellBlock, Range<usize>)>,
    prefix: String,
    formulas: bool,
    results_removed: usize,
}

pub fn change<'a>(file: &'a File<'a>, old: Vec<Piece>, edits: &[Edit]) -> Result<Done, Refusal> {
    let book = Book::open(file)?;
    if book.closed {
        let why = "this workbook asks for a password before it may be changed: change it in Excel";
        return Err(Refusal::Closed(why.into()));
    }
    let by_name: HashMap<&str, &Listed> = book.sheets.iter().map(|listed| (&*listed.name, listed)).collect();
    let mut by_sheet: HashMap<Arc<str>, BTreeMap<Cell, Target>> = HashMap::new();
    for (edit, given) in edits.iter().enumerate() {
        let (listed, cell, value) =
            check(file, &book, &by_name, given).map_err(|why| why.of(edit, edits.len()))?;
        let target = Target { edit, value: Cow::Borrowed(value), before: None, after: None, done: false };
        if by_sheet.entry(listed.name.clone()).or_default().insert(cell, target).is_some() {
            let place = Place::Cell { sheet: listed.name.clone(), cell };
            let why = Refusal::Invalid(format!("{place} is set twice: keep one edit for each cell"));
            return Err(why.of(edit, edits.len()));
        }
    }
    let mut done = Done { expected: Vec::with_capacity(old.len() + edits.len()), ..Done::default() };
    let mut formulas = false;
    let mut old = old.into_iter().peekable();
    let mut places: Vec<(usize, ChangedPlace)> = Vec::new();
    for listed in &book.sheets {
        let targets = by_sheet.remove(&listed.name).unwrap_or_default();
        let mut set = BTreeMap::new();
        if let Some(part) = &listed.part {
            let text = file.package.text(part)?;
            let mut sheet = Setting::new(&file.package, &book, listed, part, &text, edits.len(), targets);
            sheet.belongs(file)?;
            walk(part, &text, &mut |met| sheet.meet(met))?;
            sheet.finish()?;
            formulas |= sheet.formulas;
            done.results_removed += sheet.results_removed;
            for cell in sheet.targets.keys() {
                if sheet.ruled.iter().any(|block| block.holds(*cell)) {
                    let place = sheet.place(*cell);
                    done.notes
                        .push(format!("{place} has a rule for what may be typed there. It was not checked"));
                }
            }
            for (cell, target) in sheet.targets {
                let place = Place::Cell { sheet: listed.name.clone(), cell };
                set.insert(cell, target.after.clone());
                places
                    .push((target.edit, ChangedPlace { place, before: target.before, after: target.after }));
            }
            if !sheet.splices.is_empty() {
                done.texts.insert(part.clone(), spliced(part, &text, sheet.splices)?);
            }
        }
        // What the sheet must read now: the old cells without kept results, with the new ones between them.
        let piece = |(cell, content): (Cell, Option<Content>)| {
            Some(Piece { place: Place::Cell { sheet: listed.name.clone(), cell }, content: content? })
        };
        while let Some(mut held) =
            old.next_if(|held| matches!(&held.place, Place::Cell { sheet, .. } if *sheet == listed.name))
        {
            let Place::Cell { cell, .. } = held.place else { continue };
            let later = set.split_off(&cell);
            done.expected.extend(std::mem::replace(&mut set, later).into_iter().filter_map(piece));
            if set.first_key_value().is_some_and(|(first, _)| *first == cell) {
                done.expected.extend(set.pop_first().and_then(piece));
                continue;
            }
            if let Content::Formula { result, .. } = &mut held.content {
                *result = None;
            }
            done.expected.push(held);
        }
        done.expected.extend(set.into_iter().filter_map(piece));
    }
    if formulas {
        let (at, text) = book.calculate.clone();
        // Excel may have written the mark itself.
        if book.text.get(at.clone()) != Some(text.as_str()) {
            let marked = spliced(&file.main, &book.text, vec![Splice { at, text }])?;
            done.texts.insert(file.main.clone(), marked);
        }
    }
    places.sort_by_key(|(edit, _)| *edit);
    done.places = places.into_iter().map(|(_, place)| place).collect();
    if done.results_removed > 0 {
        done.notes
            .push("formulas are not calculated here: Excel calculates them when it opens the file".into());
    }
    let has = |folder: &str| file.package.names().any(|name| name.to_ascii_lowercase().contains(folder));
    if has("/charts/") {
        done.notes.push("a chart in this file may keep old numbers until Excel opens the file".into());
    }
    if has("/pivotcache/") {
        done.notes
            .push("a pivot table in this file keeps old numbers until someone refreshes it in Excel".into());
    }
    Ok(done)
}

/// Checks what can be told without looking into the sheet.
fn check<'a>(
    file: &File,
    book: &'a Book,
    by_name: &HashMap<&str, &'a Listed>,
    edit: &'a Edit,
) -> Result<(&'a Listed, Cell, &'a Value), Refusal> {
    let Edit::Cell { sheet, cell, value } = edit else { return Err(Refusal::WrongKind(file.kind)) };
    let listed = by_name.get(sheet.as_str()).copied().ok_or_else(|| Refusal::NoSheet {
        sheet: sheet.clone(),
        sheets: book.sheets.iter().map(|listed| listed.name.to_string()).collect(),
    })?;
    let invalid = |why: String| Err(Refusal::Invalid(why));
    if listed.part.is_none() {
        return invalid(format!("`{sheet}` has no cells: name a sheet that has them"));
    }
    match value {
        Value::Number(number) if !number.is_finite() => {
            invalid(format!("`{number}` is no number that a cell can hold"))
        }
        Value::Words(words) if words.is_empty() => {
            invalid("these words are empty: use the value `Empty` to empty a cell".into())
        }
        Value::Words(words) if words.encode_utf16().count() > LONGEST => invalid(
            "these words are longer than the 32,767 signs that a cell can hold: make them shorter".into(),
        ),
        Value::Words(words) if !can_hold(words) => invalid(
            "these words hold a sign that a file for Excel cannot hold: take control signs out".into(),
        ),
        _ => Ok((listed, *cell, value)),
    }
}

impl<'a> Setting<'a> {
    fn new(
        package: &'a Package<'a>,
        book: &'a Book,
        listed: &'a Listed,
        part: &'a str,
        text: &'a str,
        edits: usize,
        targets: BTreeMap<Cell, Target<'a>>,
    ) -> Self {
        Self {
            package,
            book,
            listed,
            part,
            text,
            edits,
            targets,
            splices: Vec::new(),
            columns: Vec::new(),
            last_row: 0,
            cells: Vec::new(),
            closed: Vec::new(),
            ruled: Vec::new(),
            reach: None,
            prefix: String::new(),
            formulas: false,
            results_removed: 0,
        }
    }

    fn place(&self, cell: Cell) -> Place {
        Place::Cell { sheet: self.listed.name.clone(), cell }
    }

    fn refuse(&self, edit: usize, cell: Cell, why: &str) -> Refusal {
        Refusal::Belongs { place: self.place(cell), why: why.into() }.of(edit, self.edits)
    }

    /// Finds the headings of tables and the pivot tables. They are in parts of their own.
    fn belongs(&mut self, file: &File) -> Result<(), Refusal> {
        if self.targets.is_empty() {
            return Ok(());
        }
        for link in links(&file.package, self.part)? {
            if !matches!(link.kind.as_str(), "table" | "pivotTable") {
                continue;
            }
            let part = link.part()?;
            let text = file.package.text(&part)?;
            let mut reader = Reader::new(&part, &text)?;
            while let Some(event) = reader.next()? {
                let Event::Start(tag) = event else { continue };
                let block = tag.get("ref").and_then(|block| block.parse::<CellBlock>().ok());
                let (true, Some(block)) = (tag.space == Space::Sheet, block) else { continue };
                let rows = |name: &str, without: u32| {
                    tag.get(name).and_then(|rows| rows.parse().ok()).unwrap_or(without)
                };
                if tag.name == "location" {
                    self.closed.push((block, "it is part of a pivot table"));
                } else if tag.name == "table" {
                    let (first, last) = (block.first().row(), block.last().row());
                    for (from, to) in [
                        (first, (first + rows("headerRowCount", 1).min(last)).saturating_sub(1)),
                        ((last + 1).saturating_sub(rows("totalsRowCount", 0)), last),
                    ] {
                        let first = Cell::new(block.first().column(), from.max(first));
                        let last = Cell::new(block.last().column(), to.max(1));
                        if let (true, Some(first), Some(last)) = (from <= to, first, last) {
                            self.closed
                                .push((CellBlock::new(first, last), "it is a heading or a total of a table"));
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn meet(&mut self, met: Met<'a, '_>) -> Result<(), Refusal> {
        match met {
            Met::Tag(tag) => self.tag(tag)?,
            Met::Cell(found) => self.cell(&found)?,
            Met::Row(number, tag, end) => self.row(number, tag, end)?,
            Met::Rows(tag, end) => {
                let rows = self.new_rows(u32::MAX)?;
                self.put_in(tag, end, rows);
            }
        }
        Ok(())
    }

    fn tag(&mut self, tag: &Tag) -> Result<(), Refusal> {
        if tag.space != Space::Sheet {
            return Ok(());
        }
        let block = tag.get("ref").and_then(|block| block.parse::<CellBlock>().ok());
        match tag.name {
            "worksheet" => self.prefix = tag.prefix.to_owned(),
            "dimension" => {
                self.reach = block.zip(tag.find("ref").map(|found| found.at.clone()));
            }
            "col" => {
                let get = |name: &str| tag.get(name).and_then(|value| value.parse::<u32>().ok());
                if let (Some(first), Some(last), Some(look)) = (get("min"), get("max"), get("style")) {
                    self.columns.push((first, last, look as usize));
                }
            }
            "mergeCell" => self.closed.extend(block.map(|block| (block, "it is part of a merged area"))),
            "sheetProtection" if tag.yes("sheet", false) => {
                let whole = Cell::new(1, 1).zip(Cell::new(16_384, 1_048_576));
                let whole = whole.map(|(first, last)| CellBlock::new(first, last));
                self.closed.extend(whole.map(|whole| (whole, "its sheet is protected")));
            }
            "dataValidation" => {
                // The shortest one is `A1` with a space.
                self.package.room.take(tag.at.len() / 3 * size_of::<CellBlock>())?;
                let blocks = tag.get("sqref").unwrap_or_default();
                self.ruled.extend(blocks.split(' ').filter_map(|block| block.parse::<CellBlock>().ok()));
            }
            _ => {}
        }
        Ok(())
    }

    fn cell(&mut self, found: &Found) -> Result<(), Refusal> {
        let (cell, formula) = (found.cell, found.formula.is_some());
        self.formulas |= formula;
        if formula {
            self.forget_result(found)?;
        }
        if self.targets.range(row_from(cell)).next().is_some() {
            self.cells.push((cell, found.at.start));
        }
        if !self.targets.contains_key(&cell) {
            return Ok(());
        }
        let why = if found.filled_by.is_some() {
            "it is part of an array formula"
        } else if formula {
            "it holds a formula. Set the cells that the formula counts from, or"
        } else if found.strange {
            "it holds linked data or something else that is not understood here"
        } else {
            let before = self.book.content(self.part, found)?;
            self.take_as_day(cell, found.look)?;
            let Some(target) = self.targets.get(&cell) else { return Ok(()) };
            let after = self.after(&target.value, found.look);
            if before == after {
                let place = self.place(cell);
                let why = Refusal::Invalid(format!("{place} holds that already: leave this edit out"));
                return Err(why.of(target.edit, self.edits));
            }
            let kept = found.tag.attributes.iter().filter(|one| one.name != "t");
            let kept: String = kept.filter_map(|one| self.text.get(one.at.clone())).collect();
            let text = self.written(&kept, &target.value);
            self.splices.push(Splice { at: found.at.clone(), text });
            if let Some(target) = self.targets.get_mut(&cell) {
                (target.before, target.after, target.done) = (before, after, true);
            }
            return Ok(());
        };
        let edit = self.targets.get(&cell).map(|target| target.edit).unwrap_or_default();
        Err(self.refuse(edit, cell, why))
    }

    /// Takes out what a formula gave before. It could be wrong now.
    fn forget_result(&mut self, found: &Found) -> Result<(), Refusal> {
        let linked = found.tag.find("vm").is_some() || found.inline.is_some();
        if linked {
            let why =
                "its formula gives linked data that only Excel can renew, and any change needs that".into();
            return Err(Refusal::Belongs { place: self.place(found.cell), why });
        }
        let Some((_, at)) = &found.value else { return Ok(()) };
        self.splices.push(Splice { at: at.clone(), text: String::new() });
        // What kind of result it was.
        if let Some(kind) = found.tag.find("t") {
            self.splices.push(Splice { at: kind.at.clone(), text: String::new() });
        }
        self.results_removed += 1;
        Ok(())
    }

    /// A day such as `2026-05-03` becomes the number of that day, if the cell shows dates. All other words stay words.
    fn take_as_day(&mut self, cell: Cell, look: Option<usize>) -> Result<(), Refusal> {
        let (place, since_1904) = (self.place(cell), self.book.since_1904);
        let Look::Date { day: true, .. } = self.book.look(look) else { return Ok(()) };
        let Some(target) = self.targets.get_mut(&cell) else { return Ok(()) };
        let Value::Words(words) = &*target.value else { return Ok(()) };
        let Some(day) = look::day(words) else { return Ok(()) };
        let first = if since_1904 { "1904-01-01" } else { "1900-03-01" };
        let Some(number) = look::counted(day, since_1904) else {
            let why = Refusal::Invalid(format!(
                "{place} shows a date, and Excel counts the days of this workbook reliably only from {first}, so \
                 {words} cannot stand there: give a later day, or a cell that shows no date"
            ));
            return Err(why.of(target.edit, self.edits));
        };
        target.value = Cow::Owned(Value::Number(number));
        Ok(())
    }

    fn after(&self, value: &Value, look: Option<usize>) -> Option<Content> {
        match value {
            Value::Number(number) => {
                Some(Content::Value(look::shown(*number, self.book.look(look), self.book.since_1904)))
            }
            Value::Words(words) => Some(Content::Words(words.clone())),
            Value::Empty => None,
        }
    }

    /// Writes a cell with these attributes.
    fn written(&self, attributes: &str, value: &Value) -> String {
        let p = &self.prefix;
        match value {
            Value::Number(number) => {
                format!("<{p}c{attributes}><{p}v>{}</{p}v></{p}c>", look::number(*number))
            }
            Value::Words(words) => format!(
                "<{p}c{attributes} t=\"inlineStr\"><{p}is><{p}t{}>{}</{p}t></{p}is></{p}c>",
                keeps_white(words),
                escaped(words)
            ),
            Value::Empty => format!("<{p}c{attributes}/>"),
        }
    }

    /// Writes a cell that was not there, in the look of its row or column.
    fn new_cell(&mut self, cell: Cell, of_row: Option<usize>) -> Result<String, Refusal> {
        let of_column =
            self.columns.iter().find(|(first, last, _)| (*first..=*last).contains(&cell.column()));
        let look = of_row.or(of_column.map(|(.., look)| *look)).filter(|look| *look != 0);
        self.take_as_day(cell, look)?;
        let Some(target) = self.targets.get(&cell) else { return Ok(String::new()) };
        let after = self.after(&target.value, look);
        let look = look.map(|look| format!(" s=\"{look}\"")).unwrap_or_default();
        let text = self.written(&format!(" r=\"{cell}\"{look}"), &target.value);
        if let Some(target) = self.targets.get_mut(&cell) {
            (target.after, target.done) = (after, true);
        }
        Ok(text)
    }

    fn row(&mut self, number: u32, tag: &Tag, end: Range<usize>) -> Result<(), Refusal> {
        let rows = self.new_rows(number)?;
        self.last_row = number;
        if !rows.is_empty() {
            self.splices.push(Splice { at: tag.at.start..tag.at.start, text: rows });
        }
        let cells = std::mem::take(&mut self.cells);
        let missing = self.missing(number, number);
        if missing.is_empty() {
            return Ok(());
        }
        let look = tag.get("s").filter(|_| tag.yes("customFormat", false)).and_then(|look| look.parse().ok());
        let spans = tag.get("spans").unwrap_or_default();
        let spans: Vec<(u32, u32)> = spans
            .split(' ')
            .filter_map(|span| span.split_once(':'))
            .filter_map(|(first, last)| Some((first.parse().ok()?, last.parse().ok()?)))
            .collect();
        let inside =
            |cell: &Cell| spans.iter().any(|(first, last)| (*first..=*last).contains(&cell.column()));
        // A hint that would be wrong now. It may be left out.
        if let (Some(hint), false) = (tag.find("spans"), missing.iter().all(inside)) {
            self.splices.push(Splice { at: hint.at.clone(), text: String::new() });
        }
        let mut last = String::new();
        for cell in missing {
            let text = self.new_cell(cell, look)?;
            match cells.iter().find(|(known, _)| *known > cell) {
                Some((_, at)) => self.splices.push(Splice { at: *at..*at, text }),
                None => last += &text,
            }
        }
        self.put_in(tag, end, last);
        Ok(())
    }

    /// The cells to set in these rows that are not there yet.
    fn missing(&self, first: u32, last: u32) -> Vec<Cell> {
        let ends = Cell::new(1, first).zip(Cell::new(16_384, last.min(1_048_576)));
        let Some((first, last)) = ends.filter(|(first, last)| first <= last) else { return Vec::new() };
        let here = self.targets.range(first..=last);
        here.filter(|(_, target)| !target.done && *target.value != Value::Empty)
            .map(|(cell, _)| *cell)
            .collect()
    }

    /// Writes the rows before this one that were not there.
    fn new_rows(&mut self, before: u32) -> Result<String, Refusal> {
        let mut rows: BTreeMap<u32, String> = BTreeMap::new();
        for cell in self.missing(self.last_row + 1, before - 1) {
            let text = self.new_cell(cell, None)?;
            *rows.entry(cell.row()).or_default() += &text;
        }
        let p = &self.prefix;
        Ok(rows.iter().map(|(row, cells)| format!("<{p}row r=\"{row}\">{cells}</{p}row>")).collect())
    }

    /// Puts text at the end of an element, also if that is written as `<row/>`.
    fn put_in(&mut self, tag: &Tag, end: Range<usize>, text: String) {
        if text.is_empty() {
            return;
        }
        if tag.closed {
            let text = format!(">{text}</{}{}>", tag.prefix, tag.name);
            self.splices.push(Splice { at: tag.at.end.saturating_sub(2)..tag.at.end, text });
        } else {
            self.splices.push(Splice { at: end.start..end.start, text });
        }
    }

    fn finish(&mut self) -> Result<(), Refusal> {
        for (cell, target) in &self.targets {
            if let Some((_, why)) = self.closed.iter().find(|(block, _)| block.holds(*cell)) {
                return Err(self.refuse(target.edit, *cell, why));
            }
            if target.done {
                continue;
            }
            let place = self.place(*cell);
            let why = if *target.value == Value::Empty {
                Refusal::Invalid(format!("{place} is empty already: leave this edit out"))
            } else {
                Refusal::Broken { at: self.part.to_owned(), problem: "it has no room for cells".into() }
            };
            return Err(why.of(target.edit, self.edits));
        }
        let Some((reach, at)) = self.reach.take() else { return Ok(()) };
        let new = self.targets.iter().filter(|(_, target)| target.after.is_some()).map(|(cell, _)| *cell);
        let new: Vec<Cell> = new.filter(|cell| !reach.holds(*cell)).collect();
        if new.is_empty() {
            return Ok(());
        }
        let all = || new.iter().copied().chain([reach.first(), reach.last()]);
        let first =
            Cell::new(all().map(Cell::column).min().unwrap_or(1), all().map(Cell::row).min().unwrap_or(1));
        let last =
            Cell::new(all().map(Cell::column).max().unwrap_or(1), all().map(Cell::row).max().unwrap_or(1));
        if let Some((first, last)) = first.zip(last) {
            self.splices.push(Splice { at, text: format!(" ref=\"{first}:{last}\"") });
        }
        Ok(())
    }
}

/// All cells of the row of this cell.
fn row_from(cell: Cell) -> std::ops::RangeInclusive<Cell> {
    let at = |column| Cell::new(column, cell.row()).unwrap_or(cell);
    at(1)..=at(16_384)
}
