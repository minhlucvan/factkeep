//! What a person sees of a file, and the words by which a search finds it. Both say what is left out.

use std::collections::{BTreeMap, HashMap};

use factkeep_contract::{
    Cell, FileLook, InSearch, InTable, LookedArea, LookedCell, LookedChange, LookedKind, LookedParagraph,
    LookedSheet, LookedSlide, NotCompared, NotShown, NotShownKind, Unopened, UnopenedWhy,
};
use office::{Area, Content, Difference, Kind, Piece, Place, Print, Reading, Refusal};

use super::{
    Artifact, Body, Bring, Bytes, DocumentError, Held, MOST_BYTES, cut_at, is_office, named, office, open,
    size_in_words,
};

/// The most cells or paragraphs in one answer, and the most bytes of their words.
const MOST_PIECES: usize = 5_000;
const MOST_WORDS: usize = 400_000;
/// How many letters of one cell or paragraph are given.
const MOST_OF_ONE: usize = 20_000;
/// How many parts are named for each kind of thing that is not shown.
const MOST_PARTS: usize = 10;
/// The most bytes of words that a search keeps of one document, and how many letters of one line.
const MOST_SEARCHED: usize = 1_000_000;
const MOST_LINE: usize = 2_000;
/// Texts in a folder that are written for people. The others are mostly programs.
const TEXTS: &[&str] = &["md", "markdown", "txt", "csv", "tsv"];

/// Which part of a file somebody wants to see.
#[derive(Clone, Copy, Debug, Default)]
pub struct LookAsk<'a> {
    /// The file, in a folder.
    pub file: Option<&'a str>,
    /// The sheet of a workbook. Without it, the first one that is not hidden.
    pub sheet: Option<&'a str>,
    /// How many cells or paragraphs to leave out before the first one.
    pub from: usize,
    /// The place to begin at, such as `May!B7`. It counts instead of the two before.
    pub at: Option<&'a str>,
}

/// A line of a file by which a search finds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileLine {
    /// The file, in a folder.
    pub file: Option<String>,
    /// Where it stands, such as `May!A7`, `paragraph 3` or `line 4`.
    pub at: String,
    /// What it says. The cells of a row come in one line.
    pub says: String,
}

/// Shows a part of a file, and what changed since an older version. The caller must be allowed to read both.
///
/// It reads Office files, one large one at a time, so call it where a thread may wait. A file that cannot be opened has
/// a look too, which says why. A PDF is not even read, because the browser opens it.
pub fn look_at_file(
    artifact: &Artifact,
    old: Option<&Artifact>,
    ask: LookAsk<'_>,
    bring: &mut Bring<'_>,
) -> Result<FileLook, DocumentError> {
    let (name, bytes) = file_of(artifact, ask.file)?;
    let (sha256, size) = match &bytes {
        Bytes::Outside { sha256, size } => (Some(sha256.clone()), *size),
        Bytes::Base64(text) => (None, (text.trim_end_matches('=').len() * 3 / 4) as u64),
    };
    let mut look = FileLook {
        name: name.to_owned(),
        sha256,
        size,
        kind: LookedKind::Other,
        unopened: None,
        sheets: Vec::new(),
        slides: Vec::new(),
        sheet: None,
        from: 0,
        cells: Vec::new(),
        paragraphs: Vec::new(),
        next: None,
        not_shown: Vec::new(),
        signed: false,
        search: InSearch::Nothing,
        not_compared: None,
        unseen_changes: None,
    };
    if !is_office(name) {
        if ending(name) == "pdf" {
            look.kind = LookedKind::Pdf;
        } else if let Ok(lines) = lines_of_file(artifact, ask.file, bring) {
            look.search = lines.1;
        }
        return Ok(look);
    }
    look.kind = LookedKind::Office;
    let refused = |refusal: &Refusal| Unopened { why: why(refusal), says: refusal.to_string() };
    if size > MOST_BYTES {
        let (has, most) = (size_in_words(size), size_in_words(MOST_BYTES));
        look.unopened =
            Some(refused(&Refusal::TooLarge(format!("it has {has}, and at most {most} are opened"))));
        return Ok(look);
    }
    // The same bytes need no comparison.
    let compares = old.is_some_and(|old| file_of(old, ask.file).is_ok_and(|(_, was)| was != bytes));
    let (reading, print) = match read(artifact, ask.file, compares, bring)? {
        Ok(read) => read,
        Err(refusal) => {
            look.unopened = Some(refused(&refusal));
            return Ok(look);
        }
    };
    look.kind = kind(&reading);
    look.signed = reading.card.signed;
    look.not_shown = not_shown(&reading);
    look.search = lines_of(&reading, None).1;
    let old = match old.map(|old| older(old, artifact, ask.file, &reading, bring)).transpose()? {
        Some(Err(why)) => {
            look.not_compared = Some(why);
            None
        }
        Some(Ok(old)) => {
            // The same bytes were compared too.
            look.unseen_changes = Some(Vec::new());
            old
        }
        None => None,
    };
    let (old, was) = old.map_or((None, None), |(old, was)| (Some(old), was));
    let differences = match &old {
        Some(old) => {
            let differences = office::compare(&old.text, &reading.text);
            look.unseen_changes = Some(match (&was, &print) {
                (Some(was), Some(is)) => office::unseen(&old.text, &differences, was, is),
                _ => office::unsure(),
            });
            differences
        }
        // Nobody asked, or it has the same bytes.
        None => reading.text.iter().map(|piece| Difference::Same { old: piece, new: piece }).collect(),
    };
    if look.kind == LookedKind::Excel {
        cells(&mut look, &reading, old.as_ref(), differences, ask)?;
    } else {
        paragraphs(&mut look, &reading, old.as_ref(), &differences, ask)?;
    }
    Ok(look)
}

fn ending(name: &str) -> String {
    name.rsplit_once('.').map(|(_, ending)| ending.to_ascii_lowercase()).unwrap_or_default()
}

/// The name and the bytes of the file. A page is none.
fn file_of<'a>(artifact: &'a Artifact, file: Option<&str>) -> Result<(&'a str, Bytes), DocumentError> {
    if let (Body::File(_), Some(file)) = (&artifact.body, file) {
        return Err(DocumentError::NoFolder(cut_at(file, 80)));
    }
    named(artifact, file)?
        .ok_or_else(|| DocumentError::NoPart("this is a page and no file: read it as a page".into()))
}

fn why(refusal: &Refusal) -> UnopenedWhy {
    match refusal {
        Refusal::TooLarge(_) => UnopenedWhy::TooLarge,
        Refusal::Locked => UnopenedWhy::Locked,
        Refusal::Old(..) => UnopenedWhy::Old,
        _ => UnopenedWhy::Damaged,
    }
}

fn kind(reading: &Reading) -> LookedKind {
    match reading.card.kind {
        Some(Kind::Excel) => LookedKind::Excel,
        Some(Kind::Word) => LookedKind::Word,
        Some(Kind::PowerPoint) => LookedKind::PowerPoint,
        None => LookedKind::Office,
    }
}

/// What was read, and what tells later whether something else changed, if somebody asked for that.
type Read = (Reading, Option<Print>);

/// Reads an Office file. The inner refusal is one that says something about the file. The outer error is about us, such as
/// that others are at work, and must never be shown as a fault of the file.
fn read(
    artifact: &Artifact,
    file: Option<&str>,
    compares: bool,
    bring: &mut Bring<'_>,
) -> Result<Result<Read, Refusal>, DocumentError> {
    match open(artifact, file, bring)? {
        Held::Office(bytes) => {
            let read = if compares {
                office::read_with_print(&bytes)
            } else {
                office::read(&bytes).map(|reading| (reading, None))
            };
            match read {
                Err(Refusal::Busy) => Err(Refusal::Busy.into()),
                read => Ok(read),
            }
        }
        Held::Text { .. } => Ok(Err(Refusal::NotOffice)),
        // Its size was over the limit.
        Held::Other { why, .. } => Ok(Err(Refusal::TooLarge(why.to_string()))),
    }
}

/// The same file in the older version. Nothing if it has the same bytes, and the inner error if it cannot be compared.
fn older(
    old: &Artifact,
    new: &Artifact,
    file: Option<&str>,
    reading: &Reading,
    bring: &mut Bring<'_>,
) -> Result<Result<Option<Read>, NotCompared>, DocumentError> {
    // A folder can have been one file before, and the other way round.
    let Ok((name, bytes)) = file_of(old, file) else { return Ok(Err(NotCompared::New)) };
    if file_of(new, file).is_ok_and(|(_, now)| now == bytes) {
        return Ok(Ok(None));
    }
    if !is_office(name) {
        return Ok(Err(NotCompared::OtherKind));
    }
    Ok(match read(old, file, true, bring)? {
        Ok(old) if old.0.card.kind == reading.card.kind => Ok(Some(old)),
        Ok(_) => Err(NotCompared::OtherKind),
        Err(_) => Err(NotCompared::OldUnopened),
    })
}

/// What stands at a place now and what stood there, each if there is something.
type Pair<'a> = (Option<&'a Content>, Option<&'a Content>);

fn pair<'a>(difference: &Difference<'a>) -> (&'a Place, Pair<'a>) {
    match *difference {
        Difference::Same { new, .. } => (&new.place, (Some(&new.content), None)),
        Difference::Changed { old, new } => (&new.place, (Some(&new.content), Some(&old.content))),
        Difference::Added(new) => (&new.place, (Some(&new.content), None)),
        Difference::Gone(old) => (&old.place, (None, Some(&old.content))),
    }
}

fn change(difference: &Difference<'_>) -> Option<LookedChange> {
    match difference {
        Difference::Same { .. } => None,
        Difference::Changed { old, new } => Some(match (&old.content, &new.content) {
            (Content::Formula { formula: was, .. }, Content::Formula { formula: is, .. }) if was == is => {
                LookedChange::Follows
            }
            _ => LookedChange::Changed,
        }),
        Difference::Added(_) => Some(LookedChange::New),
        Difference::Gone(_) => Some(LookedChange::Gone),
    }
}

/// What a cell shows, and its formula.
fn both(content: Option<&Content>) -> (Option<&str>, Option<&str>) {
    match content {
        Some(Content::Words(words) | Content::Value(words)) => (Some(words), None),
        Some(Content::Formula { formula, result }) => (result.as_deref(), Some(formula)),
        None => (None, None),
    }
}

/// Words that are not too long for one answer, and whether something was cut.
fn short(words: Option<&str>, cut: &mut bool) -> Option<String> {
    words.map(|words| {
        let short = cut_at(words, MOST_OF_ONE);
        *cut |= short.len() != words.len();
        short
    })
}

/// Where the part ends that fits into one answer, if something is left behind it. It always has at least one piece.
fn end(sizes: impl Iterator<Item = usize>) -> usize {
    let (mut count, mut all) = (0, 0);
    for size in sizes {
        all += size;
        if count > 0 && (count == MOST_PIECES || all > MOST_WORDS) {
            break;
        }
        count += 1;
    }
    count
}

/// What a piece may take of an answer. More than [`MOST_OF_ONE`] letters are never given, whatever its size.
fn size((is, was): Pair<'_>) -> usize {
    let one = |content: Option<&Content>| {
        let (shows, formula) = both(content);
        [shows, formula].into_iter().flatten().map(|words| words.len().min(4 * MOST_OF_ONE)).sum::<usize>()
    };
    one(is) + one(was)
}

fn no_place(at: &str) -> DocumentError {
    DocumentError::NoPart(format!("nothing stands at `{}` in this file: leave `at` out", cut_at(at, 80)))
}

fn cells(
    look: &mut FileLook,
    reading: &Reading,
    old: Option<&Reading>,
    differences: Vec<Difference<'_>>,
    ask: LookAsk<'_>,
) -> Result<(), DocumentError> {
    let mut by_sheet: HashMap<&str, Vec<(Cell, Difference<'_>)>> = HashMap::new();
    for difference in differences {
        if let (Place::Cell { sheet, cell }, _) = pair(&difference) {
            by_sheet.entry(sheet).or_default().push((*cell, difference));
        }
    }
    let changed = |name: &str| {
        let counts = |(_, one): &&(Cell, Difference<'_>)| {
            change(one).is_some_and(|change| change != LookedChange::Follows)
        };
        by_sheet.get(name).map_or(0, |cells| cells.iter().filter(counts).count())
    };
    let line = |sheet: &office::Sheet, gone| LookedSheet {
        name: sheet.name.to_string(),
        hidden: sheet.hidden,
        cells: sheet.filled,
        formulas: sheet.formulas,
        changed: changed(&sheet.name),
        gone,
    };
    look.sheets = reading.card.sheets.iter().map(|sheet| line(sheet, false)).collect();
    let is_gone = |sheet: &&office::Sheet| reading.card.sheets.iter().all(|now| now.name != sheet.name);
    let gone = old.into_iter().flat_map(|old| old.card.sheets.iter()).filter(is_gone);
    let gone: Vec<LookedSheet> = gone.map(|sheet| line(sheet, true)).collect();
    look.sheets.extend(gone);

    // A name can hold every sign, so the sheet is found by the whole address and not by cutting it.
    let is_at = |one: &Difference<'_>| ask.at.is_some_and(|at| pair(one).0.to_string() == at);
    let of_place = by_sheet.iter().find(|(_, cells)| cells.iter().any(|(_, one)| is_at(one)));
    let sheet = match (ask.at, ask.sheet) {
        (Some(at), _) => Some((*of_place.ok_or_else(|| no_place(at))?.0).to_owned()),
        (None, Some(asked)) => {
            if look.sheets.iter().all(|known| known.name != asked) {
                let sheets = look.sheets.iter().map(|sheet| sheet.name.clone()).collect();
                return Err(Refusal::NoSheet { sheet: cut_at(asked, 80), sheets }.into());
            }
            Some(asked.to_owned())
        }
        (None, None) => {
            let first = look.sheets.iter().find(|sheet| !sheet.hidden && !sheet.gone);
            first.or(look.sheets.first()).map(|sheet| sheet.name.clone())
        }
    };
    let mut of_sheet = sheet.as_deref().and_then(|sheet| by_sheet.remove(sheet)).unwrap_or_default();
    of_sheet.sort_by_key(|(cell, _)| *cell);
    let from = if ask.at.is_some() {
        of_sheet.iter().position(|(_, one)| is_at(one)).unwrap_or_default()
    } else {
        ask.from.min(of_sheet.len())
    };
    let part = of_sheet.get(from..).unwrap_or_default();
    let count = end(part.iter().map(|(_, one)| size(pair(one).1)));
    look.cells = part.iter().take(count).map(|(cell, one)| shown_cell(*cell, one)).collect();
    look.next = (count < part.len()).then_some(from + count);
    (look.sheet, look.from) = (sheet, from);
    Ok(())
}

fn shown_cell(cell: Cell, one: &Difference<'_>) -> LookedCell {
    let (_, (is, before)) = pair(one);
    let ((shows, formula), (was, was_formula)) = (both(is), both(before));
    let is_value = match is {
        Some(Content::Value(_)) => true,
        Some(Content::Formula { result: Some(result), .. }) => result.parse::<f64>().is_ok(),
        _ => false,
    };
    let mut cut = false;
    LookedCell {
        at: cell.to_string(),
        row: cell.row(),
        column: cell.column(),
        shows: short(shows, &mut cut),
        is_value,
        formula: short(formula, &mut cut),
        change: change(one),
        was: short(was, &mut cut),
        was_formula: short(was_formula.filter(|was| Some(*was) != formula), &mut cut),
        cut,
    }
}

fn paragraphs(
    look: &mut FileLook,
    reading: &Reading,
    old: Option<&Reading>,
    differences: &[Difference<'_>],
    ask: LookAsk<'_>,
) -> Result<(), DocumentError> {
    look.slides = (1..)
        .zip(&reading.card.slides)
        .map(|(number, slide)| LookedSlide { number, title: slide.title.clone(), hidden: slide.hidden })
        .collect();
    let all = in_order(old, differences);
    let from = match ask.at {
        Some(at) => {
            let is_at =
                |one: &&Difference<'_>| !matches!(one, Difference::Gone(_)) && pair(one).0.to_string() == at;
            all.iter().position(is_at).ok_or_else(|| no_place(at))?
        }
        None => ask.from.min(all.len()),
    };
    let about = |reading: &Reading| -> (HashMap<Place, u8>, HashMap<Place, InTable>) {
        let headings = reading.card.headings.iter().map(|one| (one.place.clone(), one.level)).collect();
        (headings, reading.card.tables.iter().cloned().collect())
    };
    let (now, before) = (about(reading), old.map(about));
    let part = all.get(from..).unwrap_or_default();
    let count = end(part.iter().map(|one| size(pair(one).1)));
    let shown = part.iter().take(count).map(|one| {
        let (place, (is, was)) = pair(one);
        // The place of one that is gone is that of the older version.
        let (headings, tables) = if is.is_none() { before.as_ref().unwrap_or(&now) } else { &now };
        let (area, slide) = area(place);
        let mut cut = false;
        LookedParagraph {
            at: place.to_string(),
            area,
            slide,
            level: headings.get(place).copied(),
            table: tables.get(place).copied(),
            shows: short(both(is).0, &mut cut),
            change: change(one),
            was: short(both(was).0, &mut cut),
            cut,
        }
    });
    look.paragraphs = shown.collect();
    look.next = (count < part.len()).then_some(from + count);
    look.from = from;
    Ok(())
}

fn area(place: &Place) -> (LookedArea, Option<u32>) {
    match place {
        Place::Slide { slide, notes: false, .. } => (LookedArea::Slide, Some(*slide)),
        Place::Slide { slide, notes: true, .. } => (LookedArea::SlideNotes, Some(*slide)),
        Place::Paragraph { area, .. } => match area {
            Area::Body => (LookedArea::Body, None),
            Area::Header(_) => (LookedArea::Header, None),
            Area::Footer(_) => (LookedArea::Footer, None),
            Area::Footnotes => (LookedArea::Footnotes, None),
            Area::Endnotes => (LookedArea::Endnotes, None),
        },
        Place::Cell { .. } => (LookedArea::Body, None),
    }
}

/// The paragraphs of the new version, with those that are gone in front of what stood behind them.
fn in_order<'a, 'b>(old: Option<&'a Reading>, differences: &'b [Difference<'a>]) -> Vec<&'b Difference<'a>> {
    let is_gone = |one: &&Difference<'_>| matches!(one, Difference::Gone(_));
    let gone: HashMap<&Place, &Difference<'a>> =
        differences.iter().filter(is_gone).map(|one| (pair(one).0, one)).collect();
    // For each place of the older version that is still there, the ones that are gone right before it.
    let mut before: HashMap<&Place, Vec<&Difference<'a>>> = HashMap::new();
    let mut open = Vec::new();
    for Piece { place, .. } in old.into_iter().flat_map(|old| &old.text) {
        match gone.get(place) {
            Some(one) => open.push(*one),
            None if open.is_empty() => {}
            None => drop(before.insert(place, std::mem::take(&mut open))),
        }
    }
    let mut all = Vec::with_capacity(differences.len());
    for one in differences.iter().filter(|one| !is_gone(one)) {
        if let Difference::Same { old, .. } | Difference::Changed { old, .. } = one {
            all.extend(before.remove(&old.place).unwrap_or_default());
        }
        all.push(one);
    }
    all.extend(open);
    all
}

/// Names all that the file has and that the look does not show.
fn not_shown(reading: &Reading) -> Vec<NotShown> {
    let card = &reading.card;
    let mut found: BTreeMap<NotShownKind, Vec<&str>> = BTreeMap::new();
    for part in &card.not_read {
        found.entry(what_is(part)).or_default().push(part);
    }
    // For these a part is one thing. One part with comments has many.
    let is_counted = |what: NotShownKind| {
        matches!(what, NotShownKind::Chart | NotShownKind::Picture | NotShownKind::FileInside)
    };
    let mut all: Vec<NotShown> = found
        .into_iter()
        .map(|(what, parts)| NotShown {
            what,
            count: is_counted(what).then_some(parts.len()),
            parts: parts.into_iter().take(MOST_PARTS).map(|part| cut_at(part, 200)).collect(),
        })
        .collect();
    let no_result = |piece: &&Piece| matches!(piece.content, Content::Formula { result: None, .. });
    let no_result = reading.text.iter().filter(no_result).count();
    for (what, is_there, count) in [
        (NotShownKind::TrackedChange, card.tracked, None),
        (NotShownKind::NoResult, no_result > 0, Some(no_result)),
        (NotShownKind::LinkOutside, !card.outside_links.is_empty(), Some(card.outside_links.len())),
    ] {
        if is_there {
            all.push(NotShown { what, count, parts: Vec::new() });
        }
    }
    // Some macros are in a part with another name.
    if card.macros && all.iter().all(|one| one.what != NotShownKind::Macro) {
        all.push(NotShown { what: NotShownKind::Macro, count: None, parts: Vec::new() });
    }
    all.sort_by_key(|one| one.what);
    all
}

/// What a part of a package holds, by where Office puts it. What nobody knows is named as it is.
fn what_is(part: &str) -> NotShownKind {
    let part = part.to_ascii_lowercase();
    let file = part.rsplit('/').next().unwrap_or_default();
    let has = |words: &[&str]| words.iter().any(|word| part.contains(word));
    if file.starts_with("comments") || has(&["/threadedcomments/", "/comments/"]) {
        NotShownKind::Comment
    } else if file.starts_with("chart") && !has(&["/chartsheets/"]) {
        NotShownKind::Chart
    } else if has(&["/media/"]) {
        NotShownKind::Picture
    } else if has(&["/embeddings/", "/activex/"]) {
        NotShownKind::FileInside
    } else if has(&["vbaproject", "vbadata", "/macrosheets/"]) {
        NotShownKind::Macro
    } else if has(&["/pivottables/", "/pivotcache/"]) {
        NotShownKind::Pivot
    } else if has(&["/drawings/drawing", "/diagrams/data"]) {
        NotShownKind::Drawing
    } else {
        NotShownKind::Other
    }
}

/// Whether a search looks into a file with this name.
fn is_searched(name: &str) -> bool {
    is_office(name) || TEXTS.contains(&&*ending(name))
}

/// The files of a document that a search looks into, by their names. Nothing if there are none, and for a page, which has
/// its words elsewhere.
pub fn searched_files(body: &Body) -> Option<Body> {
    match body {
        Body::File(file) => is_searched(&file.name).then(|| body.clone()),
        Body::Folder(files) => {
            let searched: BTreeMap<_, _> = files
                .iter()
                .filter(|(name, _)| is_searched(name))
                .map(|(name, file)| (name.clone(), file.clone()))
                .collect();
            (!searched.is_empty()).then_some(Body::Folder(searched))
        }
        _ => None,
    }
}

/// The lines of all files of a document by which a search finds it, as many as it keeps. A file that cannot be opened
/// has none, and is in nobody's way. The error means to try again later, and says nothing about the files.
///
/// It reads Office files, so call it where a thread may wait.
pub fn words_of_files(artifact: &Artifact, bring: &mut Bring<'_>) -> Result<Vec<FileLine>, DocumentError> {
    let files: Vec<Option<&str>> = match &artifact.body {
        Body::File(_) => vec![None],
        Body::Folder(files) => files.keys().map(|name| Some(name.as_str())).collect(),
        _ => return Ok(Vec::new()),
    };
    let (mut all, mut room, mut bytes) = (Vec::new(), MOST_SEARCHED, MOST_BYTES);
    for file in files {
        let Ok((name, held)) = file_of(artifact, file) else { continue };
        let size = if let Bytes::Outside { size, .. } = held { size } else { 0 };
        if !is_searched(name) || size > bytes {
            continue;
        }
        bytes -= size;
        match lines_of_file(artifact, file, bring) {
            Ok((lines, _)) => {
                for line in lines {
                    if line.says.len() > room {
                        return Ok(all);
                    }
                    room -= line.says.len();
                    all.push(line);
                }
            }
            Err(why @ DocumentError::Bytes(_)) => return Err(why),
            Err(why) if why.is_busy() => return Err(why),
            Err(_) => {}
        }
    }
    Ok(all)
}

/// The lines of one file, and whether that is all of them.
fn lines_of_file(
    artifact: &Artifact,
    file: Option<&str>,
    bring: &mut Bring<'_>,
) -> Result<(Vec<FileLine>, InSearch), DocumentError> {
    let (name, _) = file_of(artifact, file)?;
    if !is_searched(name) {
        return Ok((Vec::new(), InSearch::Nothing));
    }
    match open(artifact, file, bring)? {
        Held::Text { text, .. } => {
            let line = |(number, says): (usize, &str)| (format!("line {number}"), says.to_owned());
            Ok(kept((1..).zip(text.lines()).map(line), file))
        }
        Held::Office(bytes) => Ok(lines_of(&office::read(&bytes)?, file)),
        Held::Other { .. } => Ok((Vec::new(), InSearch::Nothing)),
    }
}

fn lines_of(reading: &Reading, file: Option<&str>) -> (Vec<FileLine>, InSearch) {
    let row = |place: &Place| match place {
        Place::Cell { sheet, cell } => Some((sheet.clone(), cell.row())),
        _ => None,
    };
    let is_same =
        |one: &Piece, next: &Piece| row(&one.place).is_some_and(|row_of| Some(row_of) == row(&next.place));
    let line = |pieces: &[Piece]| {
        // A formula is found by what it shows, as whoever looks at the sheet sees it.
        let says: Vec<&str> = pieces.iter().filter_map(|piece| both(Some(&piece.content)).0).collect();
        Some((pieces.first()?.place.to_string(), says.join(" | ")))
    };
    kept(reading.text.chunk_by(is_same).filter_map(line), file)
}

/// As many lines as a search keeps.
fn kept(lines: impl Iterator<Item = (String, String)>, file: Option<&str>) -> (Vec<FileLine>, InSearch) {
    let (mut all, mut room, mut search) = (Vec::new(), MOST_SEARCHED, InSearch::All);
    for (at, says) in lines.filter(|(_, says)| !says.trim().is_empty()) {
        let short = cut_at(&says, MOST_LINE);
        if short.len() != says.len() {
            search = InSearch::Beginning;
        }
        if short.len() > room {
            return (all, InSearch::Beginning);
        }
        room -= short.len();
        all.push(FileLine { file: file.map(str::to_owned), at, says: short });
    }
    (all, search)
}
