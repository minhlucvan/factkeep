use std::ops::Range;

use super::boxes::{is_box, sign_of, unmarked};
use super::read::tidy;
use super::{Item, Kind, Left, Line, Look, Part, Row, Says, Side, Unsaved, Word, parts};

/// The text of a page after a person changed it.
///
/// # Errors
///
/// If a part is named that is not there, or if Markdown cannot say what the person left.
pub fn saved(text: &str, left: &[Left]) -> Result<String, Unsaved> {
    let page = Page { text, read: parts(text), eol: line_end(text) };
    let elsewhere = page.elsewhere();
    let mut pieces = page.pieces(left, &elsewhere)?;
    loop {
        let mut wrong = 0;
        // What stood between two parts stays, unless what is new needs an empty line there.
        for apart in [false, true] {
            let new = page.put_together(&pieces, apart);
            match first_wrong(&pieces, &parts(&new)) {
                None => return Ok(new),
                Some(index) => wrong = index,
            }
        }
        // `7. seven` right below an address is a line of words. With something between them it would be a list. So
        // whoever stands in a new place may have to be written so that it still says the same.
        // An indented line slips into a list above it.
        let slips = |next: &Piece| {
            let at = next.was.and_then(|was| page.read.get(was)).map(|part| part.at.start);
            next.new.is_none() && at.is_some_and(|at| !lead(text, at).is_empty())
        };
        let below = matches!(pieces.get(wrong), Some(Piece { kind: Kind::List(..), .. }))
            && pieces.get(wrong + 1).is_some_and(slips);
        let Some(piece) = pieces.get_mut(wrong + usize::from(below)) else {
            return Err(Unsaved::Unsayable(left.len()));
        };
        let (None, Some((new, _))) = (&piece.new, page.ways(None, &piece.kind, None, &elsewhere)) else {
            return Err(Unsaved::Unsayable(piece.place));
        };
        (piece.new, piece.in_place) = (Some(new), false);
    }
}

/// The page with something more at its end, and every byte before it as it was. `None` means that the new words would
/// not stand by themselves there, or would change what the page says above them.
#[must_use]
pub fn below(text: &str, more: &str) -> Option<String> {
    let eol = line_end(text);
    let put = |more: &str| {
        let lines: Vec<&str> = more.trim_matches(['\r', '\n']).lines().collect();
        let ends = text.ends_with('\n') || text.is_empty();
        let is_apart = text.is_empty() || text.ends_with("\n\n") || text.ends_with("\n\r\n");
        let gap = [if ends { "" } else { eol }, if is_apart { "" } else { eol }].concat();
        [text, &gap, &lines.join(eol), eol].concat()
    };
    let old = parts(text);
    let same = |(old, new): (&Part, &Part)| bare(&old.kind) == bare(&new.kind);
    // A plain word shows whether the last part is over, or would take in whatever comes.
    let probe = parts(&put("x"));
    let is_over = probe.len() == old.len() + 1 && old.iter().zip(&probe).all(same);
    let new = put(more);
    let read = parts(&new);
    // A list may go on with the items of another one.
    let grows = |(old, new): (&Part, &Part)| {
        matches!((&old.kind, &new.kind), (Kind::List(..), Kind::List(..))) || same((old, new))
    };
    let above = old.len().saturating_sub(1);
    let holds = read.len() >= old.len()
        && old.iter().zip(&read).take(above).all(same)
        && old.last().is_none_or(|last| grows((last, &read[above])));
    (is_over && holds).then_some(new)
}

fn line_end(text: &str) -> &'static str {
    if text.split_inclusive('\n').next().is_some_and(|line| line.ends_with("\r\n")) { "\r\n" } else { "\n" }
}

struct Page<'a> {
    text: &'a str,
    read: Vec<Part>,
    eol: &'static str,
}

/// What will stand in the page, in order.
struct Piece {
    /// Its number in what the person left.
    place: usize,
    /// The part that it was.
    was: Option<usize>,
    kind: Kind,
    /// Its text, if it is not the one that is stored.
    new: Option<String>,
    /// Whether that text begins where the old one began, behind the same spaces.
    in_place: bool,
}

/// The number of the first piece where the page does not say what the person left.
fn first_wrong(pieces: &[Piece], read: &[Part]) -> Option<usize> {
    let wrong = pieces.iter().zip(read).enumerate().find(|(_, (piece, part))| {
        let same = bare(&piece.kind) == bare(&part.kind);
        // The bytes of a part that nobody changed are the same. It may read as something else if a person took away
        // the address that its link referred to.
        !(same || piece.new.is_none() && plain(&piece.kind) == plain(&part.kind))
    });
    wrong
        .map(|(index, _)| index)
        .or_else(|| (pieces.len() != read.len()).then_some(pieces.len().min(read.len())))
}

impl Page<'_> {
    /// The addresses that links refer to. They can stand anywhere in the page.
    fn elsewhere(&self) -> String {
        let elsewhere = self.read.iter().filter_map(|part| match &part.kind {
            Kind::AsIs(text) if text.starts_with('[') => Some(text.as_str()),
            _ => None,
        });
        elsewhere.collect::<Vec<_>>().join("\n\n")
    }

    fn pieces(&self, left: &[Left], elsewhere: &str) -> Result<Vec<Piece>, Unsaved> {
        let mut pieces: Vec<Piece> = Vec::new();
        for (place, one) in left.iter().enumerate() {
            let (was, new) = match one {
                Left::Same(number) => (Some(*number), None),
                Left::New(was, kind) => (*was, Some(bare(kind))),
            };
            let old = was.map(|number| self.read.get(number).ok_or(Unsaved::NoPart(number))).transpose()?;
            let new = new.filter(|kind| old.is_none_or(|old| bare(&old.kind) != *kind));
            if new.as_ref().is_some_and(is_empty) {
                continue;
            }
            let Some(kind) = new.clone().or_else(|| old.map(|old| old.kind.clone())) else { continue };
            let before = pieces.last();
            let follows = before.is_none_or(|before| before.was.map(|was| was + 1) == was);
            // Two lists that nothing keeps apart any more would become one, and so would code. Code without an end
            // would take what comes after it.
            let own = old.and_then(|old| sign(&self.text[old.at.clone()]));
            let alike = before.is_some_and(|before| match (&before.kind, &kind) {
                (Kind::List(..), Kind::List(..)) => new.is_some() || self.sign(before) == own,
                (Kind::List(..) | Kind::Code(..), Kind::Code(..)) => !follows,
                _ => false,
            });
            let opens =
                matches!(kind, Kind::Code(..)) && was == Some(self.read.len() - 1) && place + 1 < left.len();
            if new.is_none() && !alike && !opens {
                pieces.push(Piece { place, was, kind, new: None, in_place: true });
                continue;
            }
            let beside = before.and_then(|before| self.sign(before)).filter(|_| alike);
            let (new, in_place) =
                self.ways(old, &kind, beside, elsewhere).ok_or(Unsaved::Unsayable(place))?;
            pieces.push(Piece { place, was, kind, new: Some(new), in_place });
        }
        Ok(pieces)
    }

    /// The bullet of a list, or what stands behind its numbers.
    fn sign(&self, piece: &Piece) -> Option<char> {
        let stored = || piece.was.and_then(|was| self.read.get(was)).map(|part| &self.text[part.at.clone()]);
        sign(piece.new.as_deref().or_else(stored)?)
    }

    /// The text of a part, with the fewest changes that say what it should. Also whether it begins where the old one
    /// did.
    fn ways(
        &self,
        old: Option<&Part>,
        kind: &Kind,
        beside: Option<char>,
        elsewhere: &str,
    ) -> Option<(String, bool)> {
        let says = |new: &str| {
            let read = parts(&format!("{new}\n\n{elsewhere}"));
            read.first()
                .is_some_and(|first| bare(&first.kind) == bare(kind) && first.at.end >= new.trim_end().len())
        };
        let stored = old.map(|old| &self.text[old.at.clone()]);
        for careful in [false, true] {
            // Code stays as it is, unless it has to change its fence.
            let Some(old) = old.filter(|old| !matches!(old.kind, Kind::Code(..))) else { break };
            let mut pen =
                Pen { text: self.text, eol: self.eol, careful, sign: '-', in_cell: false, edits: Vec::new() };
            if pen.change(&old.kind, kind) {
                let new = pen.apply(&old.at);
                let lead = lead(self.text, old.at.start);
                if says(&format!("{lead}{new}")) && (beside.is_none() || sign(&new) != beside) {
                    return Some((new, true));
                }
            }
        }
        let numbers = matches!(kind, Kind::List(Some(_), _));
        let usual = if numbers { ['.', ')'] } else { ['-', '*'] };
        let mut signs: Vec<char> = stored.and_then(sign).into_iter().chain(usual).collect();
        signs.retain(|sign| Some(*sign) != beside && numbers == matches!(sign, '.' | ')'));
        signs.push(usual[0]);
        for sign in signs {
            for careful in [false, true] {
                let pen =
                    Pen { text: self.text, eol: self.eol, careful, sign, in_cell: false, edits: Vec::new() };
                let new = pen.part(kind, "");
                if says(&new) {
                    return Some((new, false));
                }
            }
        }
        None
    }

    fn put_together(&self, pieces: &[Piece], apart: bool) -> String {
        let (text, read) = (self.text, &self.read);
        let mark = text.len() - text.strip_prefix('\u{feff}').unwrap_or(text).len();
        let mut new = text[..mark].to_owned();
        for (index, piece) in pieces.iter().enumerate() {
            let old = piece.was.map(|was| &read[was]);
            let before = index.checked_sub(1).map(|before| &pieces[before]);
            let gap = match (before, piece.was) {
                (None, Some(0)) => Some(mark..read[0].at.start),
                (Some(before), Some(was)) if before.was.map(|before| before + 1) == Some(was) => {
                    Some(read[was - 1].at.end..read[was].at.start)
                }
                _ => None,
            };
            let gap = gap.and_then(|gap| text.get(gap));
            let touched = piece.new.is_some() || before.is_some_and(|before| before.new.is_some());
            let near = |gap: &str| before.is_some() && gap.matches('\n').count() < 2;
            match gap {
                Some(gap) if !(apart && touched && near(gap)) => {
                    // What is written anew begins at the start of its line.
                    let gap = if piece.in_place { gap } else { gap.trim_end_matches([' ', '\t']) };
                    new.push_str(gap);
                }
                _ => {
                    if before.is_some() {
                        new.push_str(self.eol);
                        new.push_str(self.eol);
                    }
                    if let Some(old) = old.filter(|_| piece.in_place) {
                        new.push_str(lead(text, old.at.start));
                    }
                }
            }
            match (&piece.new, old) {
                (Some(text), _) => new.push_str(text),
                (None, Some(old)) => new.push_str(&text[old.at.clone()]),
                (None, None) => {}
            }
        }
        let last = pieces.last().map(|piece| piece.was);
        match (last, read.last()) {
            (Some(Some(was)), Some(part)) if was + 1 == read.len() => new.push_str(&text[part.at.end..]),
            (Some(_), _) => new.push_str(self.eol),
            (None, None) => new.push_str(&text[mark..]),
            (None, Some(_)) => {}
        }
        new
    }
}

/// The spaces between the start of a line and what stands there first.
fn lead(text: &str, at: usize) -> &str {
    let line = text[text[..at].rfind('\n').map_or(0, |end| end + 1)..at].trim_start_matches('\u{feff}');
    if line.trim_matches([' ', '\t']).is_empty() { line } else { "" }
}

fn sign(list: &str) -> Option<char> {
    list.trim_start_matches(|c: char| c.is_ascii_digit()).chars().next()
}

fn is_empty(kind: &Kind) -> bool {
    match kind {
        Kind::Paragraph(line) => line.words.is_empty(),
        Kind::List(_, items) => items.is_empty(),
        Kind::Quote(parts) => parts.is_empty(),
        Kind::Table(_, rows) => rows.is_empty(),
        Kind::AsIs(text) => text.trim().is_empty(),
        _ => false,
    }
}

/// What it says, without where it stands and in one way only.
fn bare(kind: &Kind) -> Kind {
    // Only the first words of a quotation can be the mark of a box. Everywhere else the same signs are words.
    let line = |line: &Line| Line { at: 0..0, words: tidy(unmarked(line.words.clone())) };
    let inside = |parts: &[Part]| {
        let parts = parts.iter().map(|part| bare(&part.kind)).filter(|kind| !is_empty(kind));
        parts.map(|kind| Part { at: 0..0, kind }).collect()
    };
    match kind {
        Kind::Paragraph(words) => Kind::Paragraph(line(words)),
        Kind::Heading(level, words) => Kind::Heading(*level, line(words)),
        Kind::Quote(parts) => {
            let mut inner: Vec<Part> = inside(parts);
            if let (true, Some(Kind::Paragraph(first)), Some(Part { kind: Kind::Paragraph(bare), .. })) =
                (is_box(parts), parts.first().map(|part| &part.kind), inner.first_mut())
            {
                bare.words = tidy(first.words.clone());
            }
            Kind::Quote(inner)
        }
        Kind::List(first, items) => {
            let item = |item: &Item| Item { at: 0..0, done: item.done, parts: inside(&item.parts) };
            Kind::List(*first, items.iter().map(item).collect())
        }
        Kind::Table(sides, rows) => {
            let row = |row: &Row| Row { at: 0..0, cells: row.cells.iter().map(line).collect() };
            Kind::Table(sides.clone(), rows.iter().map(row).collect())
        }
        other => other.clone(),
    }
}

/// The same, with everything that the editor does not know told as words.
fn plain(kind: &Kind) -> Kind {
    let line = |line: &Line| {
        let words = line.words.iter().map(|word| match &word.says {
            Says::AsIs(text) => Word { says: Says::Text(text.clone()), look: word.look.clone() },
            _ => word.clone(),
        });
        Line { at: 0..0, words: tidy(words.collect()) }
    };
    let inside =
        |parts: &[Part]| parts.iter().map(|part| Part { at: 0..0, kind: plain(&part.kind) }).collect();
    match bare(kind) {
        Kind::Paragraph(words) => Kind::Paragraph(line(&words)),
        Kind::Heading(level, words) => Kind::Heading(level, line(&words)),
        Kind::Quote(parts) => Kind::Quote(inside(&parts)),
        Kind::List(first, items) => {
            let item = |item: &Item| Item { at: 0..0, done: item.done, parts: inside(&item.parts) };
            Kind::List(first, items.iter().map(item).collect())
        }
        Kind::Table(sides, rows) => {
            let row = |row: &Row| Row { at: 0..0, cells: row.cells.iter().map(line).collect() };
            Kind::Table(sides, rows.iter().map(row).collect())
        }
        other => other,
    }
}

fn same(one: &[Part], two: &[Part]) -> bool {
    one.len() == two.len() && one.iter().zip(two).all(|(one, two)| bare(&one.kind) == bare(&two.kind))
}

/// Writes Markdown, and changes the one that is there.
struct Pen<'a> {
    text: &'a str,
    eol: &'static str,
    /// Whether every sign that could mean something is marked as plain text. Without need it makes a text ugly.
    careful: bool,
    sign: char,
    in_cell: bool,
    edits: Vec<(Range<usize>, String)>,
}

impl Pen<'_> {
    fn apply(mut self, at: &Range<usize>) -> String {
        self.edits.sort_by_key(|(range, _)| (range.start, range.end));
        let mut new = String::new();
        let mut end = at.start;
        for (range, words) in &self.edits {
            new.push_str(self.text.get(end..range.start).unwrap_or_default());
            new.push_str(words);
            end = range.end;
        }
        new.push_str(self.text.get(end..at.end).unwrap_or_default());
        new
    }

    /// What the lines below begin with, so that they belong to what begins here.
    fn margin(&self, at: usize) -> String {
        let line = &self.text[self.text[..at].rfind('\n').map_or(0, |end| end + 1)..at];
        line.chars().map(|c| if matches!(c, '>' | '\t') { c } else { ' ' }).collect()
    }

    /// Notes what has to change in the stored text. `false` if it has to be written anew.
    fn change(&mut self, old: &Kind, new: &Kind) -> bool {
        match (old, new) {
            (Kind::Paragraph(old), Kind::Paragraph(new)) => self.change_line(old, new),
            (Kind::Heading(one, old), Kind::Heading(two, new)) if one == two => self.change_line(old, new),
            (Kind::Quote(old), Kind::Quote(new)) => self.change_parts(old, new),
            (Kind::List(one, old), Kind::List(two, new)) if one == two => self.change_items(old, new),
            (Kind::Table(one, old), Kind::Table(two, new)) if one == two => self.change_rows(old, new),
            _ => bare(old) == bare(new),
        }
    }

    fn change_parts(&mut self, old: &[Part], new: &[Part]) -> bool {
        old.len() == new.len() && old.iter().zip(new).all(|(old, new)| self.change(&old.kind, &new.kind))
    }

    fn change_line(&mut self, old: &Line, new: &Line) -> bool {
        let words = tidy(new.words.clone());
        if tidy(old.words.clone()) == words {
            return true;
        }
        if old.words.is_empty() && !self.in_cell || words.is_empty() && !self.in_cell {
            return false;
        }
        // Another sign for a box, and nothing else.
        if let (Some(was), Some(sign)) = (sign_of(&old.words), sign_of(&words))
            && tidy(old.words.clone())[1..] == words[1..]
        {
            self.edits.push((old.at.start..old.at.start + was.len(), sign.to_owned()));
            return true;
        }
        let margin = self.margin(old.at.start);
        let mut written = self.words(&words, &margin);
        if old.words.is_empty() {
            written = format!(" {written} ");
        }
        self.edits.push((old.at.clone(), written));
        true
    }

    fn change_items(&mut self, old: &[Item], new: &[Item]) -> bool {
        let Some(first) = old.first() else { return false };
        let marker = marker(&self.text[first.at.clone()]);
        let numbers = marker.starts_with(|c: char| c.is_ascii_digit());
        if numbers && old.len() != new.len() {
            return false;
        }
        let loose = old.windows(2).any(|two| {
            self.text.get(two[0].at.end..two[1].at.start).is_some_and(|gap| gap.matches('\n').count() > 1)
        });
        let equal = |one: &Item, two: &Item| one.done == two.done && same(&one.parts, &two.parts);
        let margin = self.margin(first.at.start);
        let between = self.between(&margin, loose);
        if old.len() == new.len() {
            for (old, new) in old.iter().zip(new).filter(|(old, new)| !equal(old, new)) {
                let before = self.edits.len();
                if !(self.tick(old, new) && self.change_parts(&old.parts, &new.parts)) {
                    self.edits.truncate(before);
                    let own = self::marker(&self.text[old.at.clone()]);
                    let written = self.item(new, &own, &margin);
                    self.edits.push((old.at.clone(), written));
                }
            }
            return true;
        }
        let start = old.iter().zip(new).take_while(|(old, new)| equal(old, new)).count();
        let rest = old[start..].iter().rev().zip(new[start..].iter().rev());
        let end = rest.take_while(|(old, new)| equal(old, new)).count();
        let written: Vec<String> =
            new[start..new.len() - end].iter().map(|item| self.item(item, &marker, &margin)).collect();
        let places: Vec<Range<usize>> = old.iter().map(|item| item.at.clone()).collect();
        self.replace(&places, start..old.len() - end, &written, &between);
        true
    }

    /// Ticks a box or takes the tick away.
    fn tick(&mut self, old: &Item, new: &Item) -> bool {
        match (old.done, new.done) {
            (one, two) if one == two => true,
            (Some(_), Some(done)) => {
                let Some(place) = self.text[old.at.clone()].find('[') else { return false };
                let at = old.at.start + place + 1;
                self.edits.push((at..at + 1, if done { "x" } else { " " }.to_owned()));
                true
            }
            _ => false,
        }
    }

    fn change_rows(&mut self, old: &[Row], new: &[Row]) -> bool {
        let equal = |one: &Row, two: &Row| {
            let words = |row: &Row| row.cells.iter().map(|cell| tidy(cell.words.clone())).collect::<Vec<_>>();
            words(one) == words(two)
        };
        let ([first, below @ ..], [names, new @ ..]) = (old, new) else { return false };
        self.in_cell = true;
        let mut cells = |old: &Row, new: &Row| {
            old.cells.len() == new.cells.len()
                && old.cells.iter().zip(&new.cells).all(|(old, new)| self.change_line(old, new))
        };
        if !cells(first, names) {
            return false;
        }
        if below.len() == new.len() {
            return below.iter().zip(new).all(|(old, new)| cells(old, new));
        }
        let start = below.iter().zip(new).take_while(|(old, new)| equal(old, new)).count();
        let rest = below[start..].iter().rev().zip(new[start..].iter().rev());
        let end = rest.take_while(|(old, new)| equal(old, new)).count();
        let written: Vec<String> =
            new[start..new.len() - end].iter().map(|row| self.row(&row.cells)).collect();
        // The line that keeps the names apart from the rows belongs to the names.
        let names = first.at.start..self.end_of_line(self.end_of_line(first.at.start) + 1);
        let trimmed = |row: &Row| row.at.start..row.at.start + self.text[row.at.clone()].trim_end().len();
        let places: Vec<Range<usize>> = [names].into_iter().chain(below.iter().map(trimmed)).collect();
        let between = self.between(&self.margin(first.at.start), false);
        self.replace(&places, start + 1..below.len() - end + 1, &written, &between);
        true
    }

    fn end_of_line(&self, from: usize) -> usize {
        let rest = self.text.get(from..).unwrap_or_default();
        let line = rest.split('\n').next().unwrap_or_default();
        (from + line.trim_end().len()).min(self.text.len())
    }

    /// Puts other lines where some were, and leaves those before and after as they are.
    fn replace(&mut self, old: &[Range<usize>], gone: Range<usize>, new: &[String], between: &str) {
        let written = new.join(between);
        let edit = match (gone.is_empty(), new.is_empty()) {
            (true, true) => return,
            (false, false) => (old[gone.start].start..old[gone.end - 1].end, written),
            (true, false) if gone.start > 0 => {
                let at = old[gone.start - 1].end;
                (at..at, format!("{between}{written}"))
            }
            (true, false) => (old[0].start..old[0].start, format!("{written}{between}")),
            (false, true) if gone.start > 0 => (old[gone.start - 1].end..old[gone.end - 1].end, written),
            (false, true) => {
                let end = old.get(gone.end).map_or(old[gone.end - 1].end, |next| next.start);
                (old[0].start..end, written)
            }
        };
        self.edits.push(edit);
    }

    fn between(&self, margin: &str, loose: bool) -> String {
        let empty = if loose { format!("{}{}", self.eol, margin.trim_end()) } else { String::new() };
        format!("{empty}{}{margin}", self.eol)
    }

    /// A part written anew. Its first line has no margin.
    fn part(&self, kind: &Kind, margin: &str) -> String {
        match kind {
            Kind::Front(text) | Kind::AsIs(text) => text.clone(),
            Kind::Paragraph(line) => self.words(&line.words, margin),
            Kind::Heading(level, line) => {
                let signs = "#".repeat(usize::from((*level).clamp(1, 6)));
                format!("{signs} {}", self.words(&line.words, margin)).trim_end().to_owned()
            }
            Kind::Rule => "---".into(),
            Kind::Code(name, code) => {
                let longest = code.split(|c| c != '`').map(str::len).max().unwrap_or(0);
                let fence = "`".repeat(longest.max(2) + 1);
                let line = format!("{}{margin}", self.eol);
                let empty = format!("{}{}", self.eol, margin.trim_end());
                let code = code.split('\n').filter(|_| !code.is_empty());
                let code =
                    code.map(|code| if code.is_empty() { empty.clone() } else { format!("{line}{code}") });
                format!("{fence}{name}{}{line}{fence}", code.collect::<String>())
            }
            Kind::Quote(parts) => format!("> {}", self.parts(parts, &format!("{margin}> "))),
            Kind::List(first, items) => {
                let loose = items.iter().any(|item| {
                    !matches!(
                        item.parts.as_slice(),
                        [] | [_] | [Part { kind: Kind::Paragraph(_), .. }, Part { kind: Kind::List(..), .. }]
                    )
                });
                let marker = |number: usize| match first {
                    Some(first) => {
                        format!("{}{} ", first + number as u64, if self.sign == ')' { ')' } else { '.' })
                    }
                    None => format!("{} ", if matches!(self.sign, '*' | '+') { self.sign } else { '-' }),
                };
                let items =
                    items.iter().enumerate().map(|(number, item)| self.item(item, &marker(number), margin));
                items.collect::<Vec<_>>().join(&self.between(margin, loose))
            }
            Kind::Table(sides, rows) => {
                let line = format!("{}{margin}", self.eol);
                let sides = sides.iter().map(|side| match side {
                    Side::Unsaid => "---",
                    Side::Left => ":--",
                    Side::Middle => ":-:",
                    Side::Right => "--:",
                });
                let sides = format!("| {} |", sides.collect::<Vec<_>>().join(" | "));
                let mut rows = rows.iter().map(|row| self.row(&row.cells));
                let names = rows.next().unwrap_or_default();
                [names, sides].into_iter().chain(rows).collect::<Vec<_>>().join(&line)
            }
        }
    }

    fn row(&self, cells: &[Line]) -> String {
        let pen = Pen { in_cell: true, edits: Vec::new(), ..*self };
        let cells: Vec<String> = cells.iter().map(|cell| pen.words(&tidy(cell.words.clone()), "")).collect();
        format!("| {} |", cells.join(" | "))
    }

    fn item(&self, item: &Item, marker: &str, margin: &str) -> String {
        let done = match item.done {
            None => "",
            Some(false) => "[ ] ",
            Some(true) => "[x] ",
        };
        let inside = format!("{margin}{}", " ".repeat(marker.len()));
        format!("{marker}{done}{}", self.parts(&item.parts, &inside)).trim_end().to_owned()
    }

    fn parts(&self, parts: &[Part], margin: &str) -> String {
        let mut written = String::new();
        for (index, part) in parts.iter().enumerate() {
            if let Some(before) = index.checked_sub(1).map(|before| &parts[before].kind) {
                let close = matches!((before, &part.kind), (Kind::Paragraph(_), Kind::List(..)));
                written.push_str(&self.between(margin, !close));
            }
            written.push_str(&self.part(&part.kind, margin));
        }
        written
    }

    fn words(&self, words: &[Word], margin: &str) -> String {
        let mut written = String::new();
        let mut open: Vec<Sign> = Vec::new();
        let mut starts = true;
        for (at, word) in words.iter().enumerate() {
            let wanted = signs(&word.look);
            let keep = open.iter().take_while(|sign| wanted.contains(sign)).count();
            for sign in open.drain(keep..).rev() {
                written.push_str(&sign.end());
            }
            let mut more: Vec<Sign> = wanted.into_iter().filter(|sign| !open.contains(sign)).collect();
            // What lasts longest goes around the others.
            let lasts =
                |sign: &Sign| words[at..].iter().take_while(|word| signs(&word.look).contains(sign)).count();
            more.sort_by_key(|sign| std::cmp::Reverse(lasts(sign)));
            more.iter().for_each(|sign| written.push_str(sign.start()));
            open.extend(more);
            match &word.says {
                Says::Text(text) => written.push_str(&self.plain(text, starts)),
                Says::Code(code) => written.push_str(&self.code(code)),
                Says::AsIs(text) => written.push_str(text),
                Says::Wrap | Says::Break => {
                    let sign = if word.says == Says::Break { "\\" } else { "" };
                    written.push_str(&format!("{sign}{}{margin}", self.eol));
                }
            }
            starts = matches!(word.says, Says::Wrap | Says::Break);
        }
        open.iter().rev().for_each(|sign| written.push_str(&sign.end()));
        written
    }

    /// Words that mean nothing but themselves.
    fn plain(&self, text: &str, starts: bool) -> String {
        let mut written = String::new();
        let digits = text.len() - text.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        for (at, c) in text.char_indices() {
            let first =
                starts && (at == 0 && "#-+=:".contains(c) || at > 0 && at == digits && ".)".contains(c));
            let cell = self.in_cell && c == '|';
            if cell || self.careful && (first || "\\`*_[]<>&~|".contains(c)) {
                written.push('\\');
            }
            written.push(c);
        }
        written
    }

    fn code(&self, code: &str) -> String {
        let longest = code.split(|c| c != '`').map(str::len).max().unwrap_or(0);
        let fence = "`".repeat(longest + 1);
        let blank = code.trim().is_empty();
        let pad = code.starts_with('`')
            || code.ends_with('`')
            || code.starts_with(' ') && code.ends_with(' ') && !blank;
        let pad = if pad { " " } else { "" };
        let code = if self.in_cell { code.replace('|', "\\|") } else { code.to_owned() };
        format!("{fence}{pad}{code}{pad}{fence}")
    }
}

/// The bullet or number of an item, with the spaces behind it.
fn marker(item: &str) -> String {
    let sign = item.trim_start_matches(|c: char| c.is_ascii_digit());
    let rest = sign.get(1..).unwrap_or_default();
    let spaces = rest.len() - rest.trim_start_matches(' ').len();
    let bullet = &item[..item.len() - rest.len()];
    format!("{bullet}{}", " ".repeat(if (1..=4).contains(&spaces) { spaces } else { 1 }))
}

/// What stands around words to give them a look.
#[derive(Clone, PartialEq)]
enum Sign {
    Link(String, String),
    Strong,
    Emphasis,
    Struck,
}

fn signs(look: &Look) -> Vec<Sign> {
    let link = look.link.clone().map(|(to, title)| Sign::Link(to, title));
    let others = [(look.strong, Sign::Strong), (look.emphasis, Sign::Emphasis), (look.struck, Sign::Struck)];
    link.into_iter().chain(others.into_iter().filter_map(|(is, sign)| is.then_some(sign))).collect()
}

impl Sign {
    fn start(&self) -> &'static str {
        match self {
            Self::Link(..) => "[",
            Self::Strong => "**",
            Self::Emphasis => "*",
            Self::Struck => "~~",
        }
    }

    fn end(&self) -> String {
        let Self::Link(to, title) = self else { return self.start().to_owned() };
        let simple = !to.is_empty() && !to.contains(|c: char| c.is_whitespace() || "()<>\\&".contains(c));
        let marked = |text: &str, signs: &str| {
            text.chars()
                .flat_map(|c| signs.contains(c).then_some('\\').into_iter().chain([c]))
                .collect::<String>()
        };
        let to = if simple { to.clone() } else { format!("<{}>", marked(to, "<>\\&")) };
        let title = if title.is_empty() { String::new() } else { format!(" \"{}\"", marked(title, "\"\\&")) };
        format!("]({to}{title})")
    }
}
