//! Documents: reading paragraphs, and changing words in them.

use std::collections::{HashMap, HashSet};

use factkeep_contract::InTable;

use crate::done::Done;
use crate::relations::{File, Link, links};
use crate::room::Room;
use crate::words::{Dialect, Paragraph, Run, Segment, Story, Wanted, change as change_words, pieces, wanted};
use crate::xml::{Event, Reader, Space, Tag};
use crate::{Area, Card, Edit, Heading, Kind, Place, Reading, Refusal};

/// The level of each style that is a heading.
type Levels = HashMap<String, u8>;

pub struct Document {
    stories: Vec<Story>,
    /// Whether a tracked change is in one of them.
    tracked: bool,
    links: Vec<Link>,
}

/// The parts of a document that hold its paragraphs, each with its first place.
pub fn stories(file: &File) -> Result<Vec<(String, Option<Place>)>, Refusal> {
    Ok(Document::open(file)?.stories.iter().map(Story::first).collect())
}

impl Document {
    pub fn open(file: &File) -> Result<Self, Refusal> {
        let links = links(&file.package, &file.main)?;
        let levels = match links.iter().find(|link| link.kind == "styles") {
            Some(link) => {
                let part = link.part()?;
                levels(&part, &file.package.text(&part)?)?
            }
            None => Levels::new(),
        };
        let mut tracked = false;
        let mut stories = vec![story(file, file.main.clone(), Area::Body, &levels, &mut tracked)?];
        let mut parts = HashSet::from([file.main.to_ascii_lowercase()]);
        for (kind, area) in [
            ("header", (|nth| Area::Header(nth)) as fn(u32) -> Area),
            ("footer", |nth| Area::Footer(nth)),
            ("footnotes", |_| Area::Footnotes),
            ("endnotes", |_| Area::Endnotes),
        ] {
            for (link, nth) in links.iter().filter(|link| link.kind == kind).zip(1..) {
                let part = link.part()?;
                // Two links to one part would show, and count, its words twice.
                if parts.insert(part.to_ascii_lowercase()) {
                    stories.push(story(file, part, area(nth), &levels, &mut tracked)?);
                }
            }
        }
        Ok(Self { stories, tracked, links })
    }

    pub fn read(&self, file: &File) -> Reading {
        let paragraphs = self.stories.iter().flat_map(|story| &story.paragraphs);
        let headings = paragraphs.filter_map(|paragraph| {
            let words = paragraph.words();
            let level = paragraph.level.filter(|_| !words.trim().is_empty())?;
            Some(Heading { level, words, place: paragraph.place.clone() })
        });
        let read: Vec<String> = self.stories.iter().map(|story| story.part.clone()).collect();
        let in_tables = self.stories.iter().flat_map(|story| &story.paragraphs);
        let in_tables = in_tables.filter_map(|paragraph| Some((paragraph.place.clone(), paragraph.table?)));
        let card = Card {
            headings: headings.collect(),
            tables: in_tables.collect(),
            tracked: self.tracked,
            not_read: file.not_read(&read),
            ..Card::default()
        };
        Reading { card, text: pieces(&self.stories) }
    }

    pub fn change(&self, file: &File, edits: &[Edit]) -> Result<Done, Refusal> {
        let wanted = wanted(edits, &|edit| match edit {
            Edit::Words { old, new, suggest } => Ok(Wanted { old, new, suggest: suggest.as_ref() }),
            _ => Err(Refusal::WrongKind(Kind::Word)),
        })?;
        self.may_change(file, wanted.iter().all(|one| one.suggest.is_some()))?;
        change_words(&self.stories, Dialect::Word, &wanted, &|_, _| true)
    }

    /// Reads what the document says about changes to itself.
    fn may_change(&self, file: &File, tracked: bool) -> Result<(), Refusal> {
        let Some(link) = self.links.iter().find(|link| link.kind == "settings") else { return Ok(()) };
        let part = link.part()?;
        let text = file.package.text(&part)?;
        let mut reader = Reader::new(&part, &text)?;
        let closed = |why: &str| Err(Refusal::Closed(why.into()));
        while let Some(event) = reader.next()? {
            let Event::Start(tag) = event else { continue };
            if tag.is(Space::Word, "documentProtection") && tag.yes("enforcement", false) {
                let may = tracked && tag.get("edit").is_some_and(|edit| edit == "trackedChanges");
                if !may {
                    return closed("this document is protected against changes: take that off in Word first");
                }
            }
            if tag.is(Space::Word, "writeProtection") && tag.find("hash").or(tag.find("hashValue")).is_some()
            {
                return closed(
                    "this document asks for a password before it may be changed: change it in Word",
                );
            }
            if tag.is(Space::Word, "trackRevisions") && tag.yes("val", true) && !tracked {
                return closed(
                    "this document tracks its changes: give an author and a date, so that a person can accept or refuse the change",
                );
            }
        }
        Ok(())
    }
}

/// Finds the headings. A style can take its level from another one.
fn levels(part: &str, text: &str) -> Result<Levels, Refusal> {
    let mut reader = Reader::new(part, text)?;
    let mut own = Levels::new();
    let mut based: HashMap<String, String> = HashMap::new();
    let mut style = None;
    while let Some(event) = reader.next()? {
        let Event::Start(tag) = event else { continue };
        if tag.space != Space::Word {
            continue;
        }
        if tag.name == "style" {
            style = tag.get("styleId").filter(|_| tag.get("type").is_some_and(|kind| kind == "paragraph"));
        }
        let (Some(style), Some(value)) = (&style, tag.get("val")) else { continue };
        match tag.name {
            // The name is English in every language of Word. The id is not.
            "name" => {
                let level =
                    value.to_ascii_lowercase().strip_prefix("heading ").and_then(|level| level.parse().ok());
                own.extend(level.map(|level| (style.clone(), level)));
            }
            "outlineLvl" => own.extend(outline(&value).map(|level| (style.clone(), level))),
            "basedOn" => drop(based.insert(style.clone(), value)),
            _ => {}
        }
    }
    let mut levels = own.clone();
    for style in based.keys() {
        let mut from = style;
        // Word allows no longer chain. A circle ends here too.
        for _ in 0..11 {
            if let Some(level) = own.get(from) {
                levels.insert(style.clone(), *level);
                break;
            }
            let Some(next) = based.get(from) else { break };
            from = next;
        }
    }
    Ok(levels)
}

/// Word counts from 0, and 9 is no heading.
fn outline(value: &str) -> Option<u8> {
    value.parse().ok().filter(|level: &u8| *level < 9).map(|level| level + 1)
}

/// What an open element changes for what is inside of it, and must be undone at its end.
enum Open {
    Plain,
    Paragraph,
    Run,
    Barrier,
    Home,
    Table,
    /// Two forms of the same thing. `true` once one was read.
    Mixed(bool),
}

/// The table that is open. One inside a cell is only counted, and belongs to it.
struct Table {
    /// Where the last paragraph stands.
    at: InTable,
    /// The column of the next cell.
    next: u32,
    depth: usize,
}

struct Walk<'a> {
    room: &'a Room<'a>,
    paragraphs: Vec<Paragraph>,
    open: Vec<Open>,
    /// The paragraphs that are open. One inside a text box stands in another one.
    inside: Vec<usize>,
    runs: Vec<Run>,
    barriers: Vec<&'static str>,
    homes: Vec<usize>,
    last_home: usize,
    /// The fields that are open, and whether their result has begun.
    fields: Vec<bool>,
    /// How many of them have no result yet.
    unfinished: usize,
    table: Option<Table>,
    tables: u32,
    tracked: bool,
}

impl<'a> Walk<'a> {
    fn new(room: &'a Room<'a>) -> Self {
        Self {
            room,
            paragraphs: Vec::new(),
            open: Vec::new(),
            inside: Vec::new(),
            runs: Vec::new(),
            barriers: Vec::new(),
            homes: Vec::new(),
            last_home: 0,
            fields: Vec::new(),
            unfinished: 0,
            table: None,
            tables: 0,
            tracked: false,
        }
    }

    fn add(
        &mut self,
        words: &str,
        at: std::ops::Range<usize>,
        barrier: Option<&'static str>,
    ) -> Result<(), Refusal> {
        self.room.take_one::<Segment>(words.len())?;
        let field = (!self.fields.is_empty()).then_some("a field");
        let segment = Segment {
            words: words.to_owned(),
            at,
            barrier: self.barriers.last().copied().or(field).or(barrier),
            home: self.homes.last().copied().unwrap_or_default(),
            run: self.runs.last().cloned().unwrap_or_default(),
        };
        if let Some(paragraph) = self.inside.last().and_then(|index| self.paragraphs.get_mut(*index)) {
            paragraph.segments.push(segment);
        }
        Ok(())
    }

    /// Counts what a tag says about tables. Says whether a table begins.
    fn in_table(&mut self, tag: &Tag) -> bool {
        match (tag.name, &mut self.table) {
            ("tbl", None) => {
                self.tables = self.tables.saturating_add(1);
                let at = InTable { number: self.tables, row: 0, column: 0 };
                self.table = Some(Table { at, next: 1, depth: 1 });
            }
            ("tbl", Some(table)) => table.depth += 1,
            ("tr", Some(table)) if table.depth == 1 => {
                table.at.row = table.at.row.saturating_add(1);
                table.next = 1;
            }
            ("tc", Some(table)) if table.depth == 1 => {
                table.at.column = table.next;
                table.next = table.next.saturating_add(1);
            }
            ("gridSpan", Some(table)) if table.depth == 1 => {
                let wide: u32 = tag.get("val").and_then(|wide| wide.parse().ok()).unwrap_or(1);
                table.next = table.at.column.saturating_add(wide.max(1));
            }
            _ => {}
        }
        tag.name == "tbl"
    }

    fn new_home(&mut self) {
        self.last_home += 1;
        self.homes.push(self.last_home);
    }

    fn close(&mut self) {
        match self.open.pop() {
            Some(Open::Paragraph) => {
                self.inside.pop();
                self.homes.pop();
            }
            Some(Open::Run) => drop(self.runs.pop()),
            Some(Open::Barrier | Open::Mixed(_)) => drop(self.barriers.pop()),
            Some(Open::Home) => drop(self.homes.pop()),
            Some(Open::Table) => {
                if let Some(table) = &mut self.table {
                    table.depth -= 1;
                }
                self.table = self.table.take().filter(|table| table.depth > 0);
            }
            Some(Open::Plain) | None => {}
        }
    }
}

fn story(
    file: &File,
    part: String,
    area: Area,
    levels: &Levels,
    tracked: &mut bool,
) -> Result<Story, Refusal> {
    let text = file.package.text(&part)?;
    let mut reader = Reader::new(&part, &text)?;
    let mut walk = Walk::new(file.package.room);
    let (mut prefix, mut last_id) = (String::new(), 0);
    while let Some(event) = reader.next()? {
        let tag = match event {
            Event::Start(tag) => tag,
            Event::End(..) => {
                walk.close();
                continue;
            }
            Event::Text(_) | Event::Aside(_) => continue,
        };
        if tag.space == Space::Word {
            if prefix.is_empty() {
                prefix = tag.prefix.to_owned();
            } else if prefix != tag.prefix {
                return Err(reader.broken("it gives the names of Word two prefixes"));
            }
            last_id = last_id.max(tag.get("id").and_then(|id| id.parse().ok()).unwrap_or(0));
        }
        let open = match (tag.space, tag.name) {
            (Space::Word, _) => word_tag(&mut reader, &mut walk, &tag, area, levels, &mut last_id)?,
            (Space::Mixed, "AlternateContent") => {
                walk.barriers.push("a drawing");
                Some(Open::Mixed(false))
            }
            (Space::Mixed, "Choice" | "Fallback") => {
                let first = match walk.open.last_mut() {
                    Some(Open::Mixed(read)) => !std::mem::replace(read, true),
                    _ => false,
                };
                if !first {
                    reader.skip()?;
                }
                first.then_some(Open::Plain)
            }
            _ => {
                if matches!(walk.open.last(), Some(Open::Paragraph | Open::Home)) {
                    walk.add("", tag.at.clone(), Some("a formula or another thing that is not words"))?;
                }
                Some(Open::Plain)
            }
        };
        walk.open.extend(open);
    }
    if !walk.fields.is_empty() {
        return Err(reader.broken("a field has no end"));
    }
    drop(reader);
    *tracked |= walk.tracked;
    Ok(Story { part, text, paragraphs: walk.paragraphs, prefix, last_id })
}

/// Reads a tag of Word. `None` means that its whole element was read.
fn word_tag(
    reader: &mut Reader,
    walk: &mut Walk,
    tag: &Tag,
    area: Area,
    levels: &Levels,
    last_id: &mut u32,
) -> Result<Option<Open>, Refusal> {
    let in_run = matches!(walk.open.last(), Some(Open::Run));
    let at = tag.at.clone();
    if walk.in_table(tag) {
        return Ok(Some(Open::Table));
    }
    walk.tracked |= matches!(tag.name, "ins" | "del" | "moveFrom" | "moveTo");
    let barrier = match tag.name {
        "p" => {
            let number = u32::try_from(walk.paragraphs.len() + 1).unwrap_or(u32::MAX);
            walk.room.take_one::<Paragraph>(0)?;
            walk.inside.push(walk.paragraphs.len());
            walk.paragraphs.push(Paragraph {
                place: Place::Paragraph { area, number },
                segments: Vec::new(),
                level: None,
                table: walk.table.as_ref().map(|table| table.at),
            });
            walk.new_home();
            return Ok(Some(Open::Paragraph));
        }
        "pPr" => {
            let level = level(reader, levels, last_id)?;
            if let Some(paragraph) = walk.inside.last().and_then(|index| walk.paragraphs.get_mut(*index)) {
                paragraph.level = level;
            }
            return Ok(None);
        }
        "r" => {
            walk.runs.push(Run { open: at, ..Run::default() });
            return Ok(Some(Open::Run));
        }
        "rPr" if in_run => {
            let (end, tracked) = look(reader, last_id)?;
            if let Some(run) = walk.runs.last_mut() {
                run.look = at.start..end;
                run.look_tracked = tracked;
            }
            return Ok(None);
        }
        "t" if in_run => {
            let (words, end) = reader.words()?;
            // The words of a field that it makes its result from are never shown.
            if walk.unfinished == 0 {
                let keeps = tag.get_in(Space::Xml, "space").is_some_and(|space| space == "preserve");
                let words = if keeps { &words } else { words.trim_matches([' ', '\n', '\t', '\r']) };
                walk.add(words, at.start..end.end, None)?;
            }
            return Ok(None);
        }
        "fldChar" => {
            walk.add("", at, Some("a field"))?;
            match tag.get("fldCharType").as_deref() {
                Some("begin") => {
                    walk.fields.push(false);
                    walk.unfinished += 1;
                }
                Some("separate") => {
                    if let Some(result @ false) = walk.fields.last_mut() {
                        *result = true;
                        walk.unfinished -= 1;
                    }
                }
                Some("end") => walk.unfinished -= usize::from(walk.fields.pop() == Some(false)),
                _ => {}
            }
            return Ok(Some(Open::Plain));
        }
        "hyperlink" => {
            walk.new_home();
            return Ok(Some(Open::Home));
        }
        "del" | "moveFrom" | "rt" => {
            walk.add("", at, Some("a tracked change"))?;
            ids(reader, last_id)?;
            return Ok(None);
        }
        "ins" | "moveTo" => "a tracked change",
        "fldSimple" => "a field",
        "sdt" => "a content control",
        "smartTag" | "customXml" => "a marked part",
        "txbxContent" => "a text box",
        "ruby" => "a help for reading",
        "tab" | "ptab" if in_run => {
            walk.add("\t", at, Some("a tab"))?;
            return Ok(Some(Open::Plain));
        }
        "br" | "cr" if in_run => {
            walk.add("\n", at, Some("a line break"))?;
            return Ok(Some(Open::Plain));
        }
        "noBreakHyphen" if in_run => {
            walk.add("\u{2011}", at, Some("a special hyphen"))?;
            return Ok(Some(Open::Plain));
        }
        "sym" if in_run => {
            walk.add("\u{FFFD}", at, Some("a symbol"))?;
            return Ok(Some(Open::Plain));
        }
        "instrText" | "delText" | "delInstrText" | "lastRenderedPageBreak" => return Ok(Some(Open::Plain)),
        _ => {
            if in_run {
                walk.add("", at, Some("a picture, a note or another thing that is not words"))?;
            }
            return Ok(Some(Open::Plain));
        }
    };
    walk.barriers.push(barrier);
    Ok(Some(Open::Barrier))
}

/// Goes behind the element that was just opened, and gives each tag in it to `see`. Numbers of marks are kept.
fn each(reader: &mut Reader, last_id: &mut u32, see: &mut dyn FnMut(&Tag, usize)) -> Result<usize, Refusal> {
    let outside = reader.depth().saturating_sub(1);
    loop {
        match reader.next()? {
            Some(Event::Start(tag)) => {
                *last_id = (*last_id).max(tag.get("id").and_then(|id| id.parse().ok()).unwrap_or(0));
                see(&tag, reader.depth() - outside - 1);
            }
            Some(Event::End(_, _, at)) if reader.depth() == outside => return Ok(at.end),
            Some(_) => {}
            None => return Err(reader.broken("it ends too early")),
        }
    }
}

fn ids(reader: &mut Reader, last_id: &mut u32) -> Result<(), Refusal> {
    each(reader, last_id, &mut |_, _| {}).map(drop)
}

/// The level that a paragraph says it has, or that its style has.
fn level(reader: &mut Reader, levels: &Levels, last_id: &mut u32) -> Result<Option<u8>, Refusal> {
    let (mut own, mut of_style) = (None, None);
    each(reader, last_id, &mut |tag, depth| {
        let value = tag.get("val").unwrap_or_default();
        match tag.name {
            // Deeper ones tell how the paragraph was before a tracked change.
            "outlineLvl" if depth == 1 => own = Some(outline(&value)),
            "pStyle" if depth == 1 => of_style = levels.get(&value).copied(),
            _ => {}
        }
    })?;
    Ok(own.unwrap_or(of_style))
}

/// Where the look of a run ends, and whether it is a tracked change.
fn look(reader: &mut Reader, last_id: &mut u32) -> Result<(usize, bool), Refusal> {
    let mut tracked = false;
    let end =
        each(reader, last_id, &mut |tag, _| tracked |= matches!(tag.name, "rPrChange" | "ins" | "del"))?;
    Ok((end, tracked))
}
