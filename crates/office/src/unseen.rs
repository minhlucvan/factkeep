//! What changed in a file without a mark on a cell or a paragraph.
//!
//! Office writes much anew at each save: the numbers of its styles, the names of its parts, the ids of its links. So
//! nothing here compares a part by its bytes if it can be compared by what it says. Each file is made into sums on its
//! own, and only the sums are compared, so that two files never lie in memory together.
//!
//! What Office only notes for itself is left out by name, in [`is_noise`] and [`kind_of`]. Everything else counts, also
//! if nobody here knows it.

use std::collections::hash_map::RandomState;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::{BuildHasher, DefaultHasher, Hash, Hasher};
use std::sync::{Arc, OnceLock};

use factkeep_contract::{LookedChange, UnseenChange, UnseenKind};

use crate::package::Package;
use crate::relations::{File, Link, links};
use crate::room::{Room, Turn};
use crate::xml::{Event, Reader, Space, Tag};
use crate::{Area, Cell, Difference, Kind, Piece, Place, Refusal, powerpoint, word};

const KINDS: [UnseenKind; 12] = [
    UnseenKind::Formatting,
    UnseenKind::Hidden,
    UnseenKind::Comment,
    UnseenKind::TrackedChange,
    UnseenKind::Chart,
    UnseenKind::Picture,
    UnseenKind::Drawing,
    UnseenKind::Pivot,
    UnseenKind::FileInside,
    UnseenKind::Macro,
    UnseenKind::LinkOutside,
    UnseenKind::Other,
];

/// The key is another one each time the program starts, so nobody can make two parts that have the same sum.
fn hasher() -> DefaultHasher {
    static KEY: OnceLock<RandomState> = OnceLock::new();
    KEY.get_or_init(RandomState::new).build_hasher()
}

fn sum(of: impl Hash) -> u64 {
    let mut hasher = hasher();
    of.hash(&mut hasher);
    hasher.finish()
}

/// How the words of one place look. Zero is a cell that looks like all others.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Look {
    /// Which words look how.
    exact: u64,
    /// Which looks there are, for words that changed.
    rough: u64,
}

/// Something that has a name in both versions, such as a style.
struct Named {
    sum: u64,
    /// Whether it counts too if only one version has it.
    alone: bool,
}

struct Row {
    look: u64,
    /// No cell in it holds anything, so no mark tells of it.
    is_empty: bool,
}

type Sums = BTreeMap<UnseenKind, Vec<u64>>;

/// One step in a text.
enum Token {
    Words(Place),
    Thing(u64),
}

/// The sums of one file. They mean something only to the running program, so do not keep them.
#[derive(Default)]
pub struct Print {
    looks: HashMap<Place, Look>,
    named: HashMap<(UnseenKind, String), Named>,
    /// Rows that have a height or a look of their own.
    rows: HashMap<(Arc<str>, u32), Row>,
    /// Whole parts.
    parts: Sums,
    /// Things in a text or on a sheet.
    things: Sums,
    /// The same with where they stand: the cells, or how many paragraphs with words stand before in the same text.
    places: Sums,
    /// Which cells charts, tables and rules are about.
    ranges: Sums,
    /// The words of a text and the things in it, in their order.
    order: Vec<Token>,
    /// What has a number or a name of its own, in its order: sheets, slides, notes and the words over a page.
    ids: Vec<u64>,
    /// Where in a paragraph its things stand.
    spots: HashMap<Place, Vec<(u64, usize)>>,
    /// The names of the sheets. A text has none.
    sheets: Vec<Arc<str>>,
    /// What Office wrote a second time for older programs. It follows the first form, so it counts only if nothing
    /// else changed.
    second_forms: Vec<u64>,
}

impl Print {
    fn part(&mut self, what: UnseenKind, sum: u64) {
        self.parts.entry(what).or_default().push(sum);
    }

    fn thing(&mut self, what: UnseenKind, is: u64, place: u64) {
        self.things.entry(what).or_default().push(is);
        self.places.entry(what).or_default().push(sum((is, place)));
        // An empty line or a frame around words is no thing that somebody would miss at its place.
        if what != UnseenKind::Formatting {
            self.order.push(Token::Thing(is));
        }
    }

    fn name(&mut self, what: UnseenKind, name: String, sum: u64, alone: bool) {
        self.named.insert((what, name), Named { sum, alone });
    }

    fn look(&self, place: &Place) -> Look {
        self.looks.get(place).copied().unwrap_or_default()
    }

    fn has_sheet(&self, sheet: &Arc<str>) -> bool {
        self.sheets.contains(sheet)
    }

    fn has_sheet_of(&self, place: &Place) -> bool {
        match place {
            Place::Cell { sheet, .. } => self.has_sheet(sheet),
            _ => false,
        }
    }
}

/// How many only the old one has, and how many only the new one.
fn left(old: Option<&Vec<u64>>, new: Option<&Vec<u64>>) -> (usize, usize) {
    let mut counts: HashMap<u64, isize> = HashMap::new();
    old.into_iter().flatten().for_each(|sum| *counts.entry(*sum).or_default() += 1);
    new.into_iter().flatten().for_each(|sum| *counts.entry(*sum).or_default() -= 1);
    counts.values().fold((0, 0), |(old, new), count| {
        (old + count.max(&0).unsigned_abs(), new + count.min(&0).unsigned_abs())
    })
}

/// Whether one of these has more than the other.
fn exceeds(more: (usize, usize), than: (usize, usize)) -> bool {
    more.0 > than.0 || more.1 > than.1
}

/// Whether what is in both stands in another order now.
fn moved(old: &[u64], new: &[u64]) -> bool {
    let mut counts: HashMap<u64, isize> = HashMap::new();
    old.iter().for_each(|one| *counts.entry(*one).or_default() += 1);
    new.iter().for_each(|one| *counts.entry(*one).or_default() -= 1);
    let mut old = old.iter();
    // Of those that became more, nobody knows which one is new. That is told anyway.
    let known = |one: &&u64| counts.get(*one).is_some_and(|count| *count >= 0);
    !new.iter().filter(known).all(|one| old.any(|other| other == one))
}

/// Whether the same words or things stand in another order in a text.
fn text_moved(text: &[Piece], differences: &[Difference<'_>], old: &Print, new: &Print) -> bool {
    let all: HashMap<&Place, u64> =
        text.iter().map(|piece| (&piece.place, sum(piece.content.to_string()))).collect();
    let same: HashMap<&Place, u64> = differences
        .iter()
        .filter_map(|difference| match *difference {
            Difference::Same { new, .. } => Some((&new.place, sum(new.content.to_string()))),
            _ => None,
        })
        .collect();
    let order = |print: &Print, words: &HashMap<&Place, u64>| -> Vec<u64> {
        let sums = print.order.iter().filter_map(|token| match token {
            Token::Words(place) => words.get(place).copied(),
            Token::Thing(is) => Some(*is),
        });
        sums.collect()
    };
    moved(&order(old, &all), &order(new, &same))
}

/// Whether a thing stands at other words of the same paragraph.
fn spot_moved(old: Option<&Vec<(u64, usize)>>, new: Option<&Vec<(u64, usize)>>) -> bool {
    let (Some(old), Some(new)) = (old, new) else { return false };
    let known = |one: &[(u64, usize)], other: &[(u64, usize)]| -> Vec<(u64, usize)> {
        one.iter().filter(|(is, _)| other.iter().any(|(known, _)| known == is)).copied().collect()
    };
    known(old, new) != known(new, old)
}

/// Names what changed beside the cells and paragraphs, which `differences` has already. `text` is that of the old one.
pub fn unseen(text: &[Piece], differences: &[Difference<'_>], old: &Print, new: &Print) -> Vec<UnseenChange> {
    // Nothing came or went, so whatever stands elsewhere was moved.
    let (mut settled, mut is_same) = (true, true);
    let mut formatting = false;
    // Something is at another place, and no mark shows it.
    let mut elsewhere = moved(&old.ids, &new.ids);
    let mut seen: HashSet<&Place> = HashSet::new();
    let mut sheets: HashSet<&str> = HashSet::new();
    // The rows that both versions have.
    let mut rows: HashSet<(&str, u32)> = HashSet::new();
    for difference in differences {
        if let Difference::Same { new, .. } | Difference::Changed { new, .. } = difference
            && let Place::Cell { sheet, cell } = &new.place
        {
            rows.insert((sheet, cell.row()));
        }
        match *difference {
            Difference::Same { old: was, new: is } => {
                formatting |= old.look(&was.place).exact != new.look(&is.place).exact;
                elsewhere |= spot_moved(old.spots.get(&was.place), new.spots.get(&is.place));
                seen.insert(&is.place);
            }
            Difference::Changed { old: was, new: is } => {
                is_same = false;
                formatting |= old.look(&was.place).rough != new.look(&is.place).rough;
                seen.insert(&is.place);
            }
            Difference::Added(one) | Difference::Gone(one) => {
                settled = false;
                seen.insert(&one.place);
                if let Place::Cell { sheet, .. } = &one.place {
                    sheets.insert(sheet);
                }
            }
        }
    }
    let is_excel = !new.sheets.is_empty();
    if !is_excel {
        elsewhere |= text_moved(text, differences, old, new);
    }
    // A sheet without cells has nothing that could be marked when it comes or goes.
    let is_alone = |one: &Arc<str>, other: &Print| !other.sheets.contains(one) && !sheets.contains(&**one);
    elsewhere |= old.sheets.iter().any(|sheet| is_alone(sheet, new));
    elsewhere |= new.sheets.iter().any(|sheet| is_alone(sheet, old));
    // Cells without content that have a colour or a frame. Those of a new sheet came with it.
    for place in old.looks.keys().chain(new.looks.keys()) {
        formatting |= !seen.contains(place)
            && old.has_sheet_of(place)
            && new.has_sheet_of(place)
            && old.look(place).exact != new.look(place).exact;
    }

    for key in old.rows.keys().chain(new.rows.keys()) {
        let (was, is) = (old.rows.get(key), new.rows.get(key));
        let has_none = |row: Option<&Row>| row.is_none_or(|row| row.is_empty);
        let is_known = rows.contains(&(&*key.0, key.1))
            || has_none(was) && has_none(is) && old.has_sheet(&key.0) && new.has_sheet(&key.0);
        formatting |= is_known && was.map(|row| row.look) != is.map(|row| row.look);
    }

    let mut named: BTreeMap<UnseenKind, (usize, usize)> = BTreeMap::new();
    for (key, was) in &old.named {
        let (gone, came) = match new.named.get(key) {
            Some(is) => (usize::from(is.sum != was.sum), usize::from(is.sum != was.sum)),
            None => (usize::from(was.alone), 0),
        };
        let found = named.entry(key.0).or_default();
        *found = (found.0 + gone, found.1 + came);
    }
    for (key, _) in new.named.iter().filter(|(key, is)| is.alone && !old.named.contains_key(*key)) {
        named.entry(key.0).or_default().1 += 1;
    }

    let nothing = (0, 0);
    let mut all = Vec::new();
    for what in KINDS {
        let of = |old: &Sums, new: &Sums| left(old.get(&what), new.get(&what));
        let (parts, things) = (of(&old.parts, &new.parts), of(&old.things, &new.things));
        let (places, ranges) = (of(&old.places, &new.places), of(&old.ranges, &new.ranges));
        let named = named.get(&what).copied().unwrap_or_default();
        if what == UnseenKind::Formatting {
            // A new text brings its own look. That is no change of the look.
            let both = things.0 > 0 && things.1 > 0;
            let moved = settled && (places != nothing || ranges != nothing);
            if formatting || both || moved || parts != nothing || named != nothing {
                all.push(UnseenChange { what, change: LookedChange::Changed, count: None });
            } else {
                // Such as a rule for colours that covers other rows.
                elsewhere |= ranges != nothing;
            }
            continue;
        }
        // A chart is a part and stands in a frame. Both tell of the same chart.
        let most = |one: (usize, usize), other: (usize, usize)| (one.0.max(other.0), one.1.max(other.1));
        let mut found = most(most(parts, things), named);
        // In a text, the place is a number of paragraphs. If some came or went, only the order tells.
        let is_moved = ((is_excel || settled) && exceeds(places, things))
            || exceeds(ranges, if what == UnseenKind::Other { found } else { parts });
        if is_moved && settled && found == nothing {
            found = most(places, ranges);
        } else {
            elsewhere |= is_moved;
        }
        let (gone, came) = found;
        let is_counted = matches!(what, UnseenKind::Chart | UnseenKind::Picture | UnseenKind::FileInside);
        if is_counted {
            let changed = gone.min(came);
            for (change, count) in [
                (LookedChange::Changed, changed),
                (LookedChange::New, came - changed),
                (LookedChange::Gone, gone - changed),
            ] {
                if count > 0 {
                    all.push(UnseenChange { what, change, count: Some(count) });
                }
            }
        } else if found != nothing {
            let change = match found {
                (0, _) => LookedChange::New,
                (_, 0) => LookedChange::Gone,
                _ => LookedChange::Changed,
            };
            all.push(UnseenChange { what, change, count: None });
        }
    }
    // It follows the first form, so it says something only if nothing else does.
    let second = settled
        && is_same
        && all.is_empty()
        && left(Some(&old.second_forms), Some(&new.second_forms)) != nothing;
    if (elsewhere || second) && all.iter().all(|one| one.what != UnseenKind::Other) {
        all.extend(unsure());
    }
    all
}

/// What to say if the sums of a file could not be made, because it is too large.
pub fn unsure() -> Vec<UnseenChange> {
    vec![UnseenChange { what: UnseenKind::Other, change: LookedChange::Changed, count: None }]
}

/// What a part holds, by where Office puts it, in lower case. `None` if it says nothing about the content.
fn kind_of(part: &str) -> Option<UnseenKind> {
    let file = part.rsplit('/').next().unwrap_or_default();
    let has = |words: &[&str]| words.iter().any(|word| part.contains(word));
    let own_notes = part == "[content_types].xml"
        || file.ends_with(".rels")
        || part.starts_with("docprops/")
        || has(&["/printersettings/", "/changesinfos/"])
        || matches!(
            file,
            "calcchain.xml"
                | "viewprops.xml"
                | "websettings.xml"
                | "revisioninfo.xml"
                | "styleswitheffects.xml"
        );
    if own_notes {
        return None;
    }
    Some(
        if file.starts_with("comment")
            || has(&["/threadedcomments/", "/comments/", "/persons/"])
            || matches!(file, "people.xml" | "authors.xml")
        {
            UnseenKind::Comment
        } else if file.starts_with("chart") && has(&["/charts/", "/chartex"]) {
            UnseenKind::Chart
        } else if has(&["/media/"]) {
            UnseenKind::Picture
        } else if has(&["/embeddings/", "/activex/"]) {
            UnseenKind::FileInside
        } else if has(&["vbaproject", "vbadata", "/macrosheets/"]) {
            UnseenKind::Macro
        } else if has(&["/pivottables/", "/pivotcache/"]) {
            UnseenKind::Pivot
        } else if has(&["/externallinks/"]) {
            UnseenKind::LinkOutside
        } else if has(&["/drawings/", "/diagrams/"]) {
            UnseenKind::Drawing
        } else if has(&["/theme/", "/fonts/", "/slidemasters/", "/slidelayouts/", "/notesmasters/"])
            || has(&["/handoutmasters/"])
            || matches!(file, "styles.xml" | "fonttable.xml" | "numbering.xml" | "tablestyles.xml")
        {
            UnseenKind::Formatting
        } else {
            UnseenKind::Other
        },
    )
}

/// Whether Office notes this element for itself only: where somebody looked last, or how a thing was saved.
fn is_noise(tag: &Tag, is_excel: bool) -> bool {
    match tag.name {
        "creationId" | "docId" | "sectionLst" | "mruColors" => true,
        // A chart in a workbook keeps a copy of the cells that it shows. They have marks of their own.
        "numCache" | "strCache" | "multiLvlStrCache" => is_excel,
        // A part that nobody knows can use the same words for something else.
        _ if matches!(tag.space, Space::None | Space::Other) => false,
        "proofErr" | "noProof" | "lang" | "lastRenderedPageBreak" | "bookmarkStart" | "bookmarkEnd" => true,
        "rsid" | "rsids" | "proofState" | "zoom" | "themeFontLang" | "shapeDefaults" => true,
        "hdrShapeDefaults" | "activeWritingStyle" => true,
        "decimalSymbol" | "listSeparator" | "latentStyles" | "nsid" | "tmpl" => true,
        "commentRangeStart" | "commentRangeEnd" | "annotationRef" | "endParaRPr" => true,
        "selection" | "sldIdLst" => true,
        "id" => tag.space == Space::Word,
        _ => false,
    }
}

/// Whether an element that holds nothing says the same as one that is not there.
fn may_be_empty(name: &str) -> bool {
    matches!(
        name,
        "outlinePr"
            | "pageSetUpPr"
            | "sheetPr"
            | "extLst"
            | "ext"
            | "slicerStyles"
            | "timelineStyles"
            | "colors"
            | "sheetViews"
            | "sheetView"
            | "workbookPr"
            | "workbookProtection"
            | "calcPr"
            | "rPr"
            | "pPr"
            | "tcPr"
            | "trPr"
    )
}

fn is_noise_in(tag: &Tag, name: &str, value: &str) -> bool {
    let is_known = !matches!(tag.space, Space::None | Space::Other);
    match name {
        "xmlns" | "paraId" | "textId" | "uid" | "dyDescent" | "spans" | "durableId" | "anchorId" => true,
        // Numbers that Word gives to its older drawings at each save.
        "editId" | "spid" | "gfxdata" => true,
        _ if value.trim_start_matches('#').starts_with("_x0000_") => true,
        "refreshedDate" | "refreshedBy" | "dirty" | "err" | "smtClean" | "altLang" | "lang" => is_known,
        "codeName" | "defaultThemeVersion" | "horizontalDpi" | "verticalDpi" => is_known,
        // Bold is `<b/>` for one program and `<b val="1"/>` for the other.
        "val" => matches!(value, "1" | "true" | "on"),
        "id" => tag.space == Space::Word || matches!(tag.name, "cNvPr" | "docPr" | "fld" | "tableColumn"),
        // The name of a column stands in its cell too.
        "name" => tag.name == "tableColumn",
        "baseColWidth" => value == "8",
        "summaryBelow" | "summaryRight" => value == "1",
        "tabSelected" | "topLeftCell" | "workbookViewId" | "activePane" => true,
        "zoomScale" | "zoomScaleNormal" | "zoomScaleSheetLayoutView" | "zoomScalePageLayoutView" => true,
        "defaultSlicerStyle" | "defaultTimelineStyle" => true,
        "uri" => tag.name == "ext",
        _ if tag.name == "calcPr" => {
            !matches!(name, "calcMode" | "iterate" | "iterateCount" | "iterateDelta" | "fullPrecision")
                || value == "auto"
        }
        _ => name.starts_with("rsid"),
    }
}

/// Goes to the next element inside of the one that was open at this depth. It must be read or skipped before the next.
fn child<'a>(reader: &mut Reader<'a>, depth: usize) -> Result<Option<Tag<'a>>, Refusal> {
    loop {
        match reader.next()? {
            Some(Event::Start(tag)) => return Ok(Some(tag)),
            Some(Event::End(..)) if reader.depth() < depth => return Ok(None),
            Some(_) => {}
            None => return Err(reader.broken("it ends too early")),
        }
    }
}

/// Goes into the root of a part.
fn root<'a>(reader: &mut Reader<'a>) -> Result<Tag<'a>, Refusal> {
    child(reader, 0)?.ok_or_else(|| reader.broken("it ends too early"))
}

/// Makes the sums of a file that could be read.
pub fn print(bytes: &[u8], turn: &Turn) -> Result<Print, Refusal> {
    let room = Room::new(turn);
    let file = File::open(bytes, &room)?;
    let mut walk = Walk {
        file: &file,
        print: Print::default(),
        contents: HashMap::new(),
        dxfs: Vec::new(),
        links: HashMap::new(),
        met: Vec::new(),
        used: HashSet::new(),
        ranges: None,
        words: 0,
        comments: HashMap::new(),
        heads: HashMap::new(),
        uses: Vec::new(),
    };
    match file.kind {
        Kind::Excel => walk.book()?,
        Kind::Word => {
            let stories = word::stories(&File::open(bytes, &Room::new(turn))?)?;
            walk.document(&stories)?;
        }
        Kind::PowerPoint => {
            let stories = powerpoint::stories(&File::open(bytes, &Room::new(turn))?)?;
            walk.show(&stories)?;
        }
    }
    Ok(walk.print)
}

struct Walk<'a> {
    file: &'a File<'a>,
    print: Print,
    /// The sum of each part that is no text and no sheet, by its name in lower case.
    contents: HashMap<String, u64>,
    /// The looks that rules give to cells.
    dxfs: Vec<u64>,
    /// The links of the part that is read, by their ids.
    links: HashMap<String, Link>,
    /// The ids that were met, in their order.
    met: Vec<String>,
    /// Those that were met and lead out of the file.
    used: HashSet<String>,
    /// Which cells something is about. They move when a row is put in, so they are counted apart.
    ranges: Option<Vec<String>>,
    /// How many paragraphs with words came before in this text.
    words: usize,
    /// What each comment says, by its number.
    comments: HashMap<String, u64>,
    /// The words of each header and footer, by its part in lower case.
    heads: HashMap<String, u64>,
    /// The headers and footers that a section has, by their use, with the ids of their links.
    uses: Vec<(String, String)>,
}

impl Walk<'_> {
    /// Begins a part.
    fn enter(&mut self, part: &str) -> Result<(), Refusal> {
        let mut all = HashMap::new();
        for link in links(&self.file.package, part)? {
            all.entry(link.id.clone()).or_insert(link);
        }
        self.links = all;
        self.met.clear();
        self.used.clear();
        self.ranges = None;
        Ok(())
    }

    /// Ends a part. A link that leads out and stands nowhere in it counts too, because Office may load it.
    fn leave(&mut self) {
        let links = std::mem::take(&mut self.links);
        for link in links.values().filter(|link| link.outside && !self.used.contains(&link.id)) {
            self.print.thing(UnseenKind::LinkOutside, sum((&link.kind, &link.target)), 0);
        }
    }

    /// The sum of a tag, and whether it says anything beside its name.
    fn tag(&mut self, tag: &Tag) -> (u64, bool) {
        let mut says: Vec<(&str, String)> = Vec::new();
        for attribute in &tag.attributes {
            let value = attribute.value();
            if attribute.space == Space::Link {
                if let Some(link) = self.links.get(&*value) {
                    if link.outside {
                        self.used.insert(link.id.clone());
                        let place = sum(self.words);
                        self.print.thing(UnseenKind::LinkOutside, sum((&link.kind, &link.target)), place);
                    } else {
                        self.met.push(link.id.clone());
                        if matches!(tag.name, "headerReference" | "footerReference") {
                            let is_for = tag.get("type").unwrap_or_default();
                            self.uses.push((format!("{} {is_for}", tag.name), link.id.clone()));
                        }
                    }
                }
            } else if matches!(attribute.space, Space::Names | Space::Mixed)
                || is_noise_in(tag, attribute.name, &value)
            {
                continue;
            } else if let (true, Some(ranges)) = (matches!(attribute.name, "ref" | "sqref"), &mut self.ranges)
            {
                ranges.push(value.into_owned());
            } else if attribute.name.to_ascii_lowercase().ends_with("dxfid") {
                let look = value.parse().ok().and_then(|at: usize| self.dxfs.get(at));
                says.push((attribute.name, look.map_or(value.into_owned(), u64::to_string)));
            } else {
                says.push((attribute.name, value.into_owned()));
            }
        }
        says.sort();
        (sum((tag.name, &says)), !says.is_empty())
    }

    /// The sum of an element with all that is in it. `sorted` is for a list of settings, whose order means nothing.
    fn tree(&mut self, reader: &mut Reader, tag: &Tag, sorted: bool) -> Result<Option<u64>, Refusal> {
        if is_noise(tag, self.file.kind == Kind::Excel) {
            reader.skip()?;
            return Ok(None);
        }
        if self.ranges.is_some() && tag.name == "xfrm" {
            let place = self.whole(reader, tag, sorted)?;
            self.ranges.iter_mut().for_each(|ranges| ranges.push(format!("{place:?}")));
            return Ok(None);
        }
        if self.ranges.is_some() && tag.name == "f" {
            let words = reader.words()?.0;
            // The cells of a chart. Their rows move when one is put in, and their columns say what it shows.
            let Some((sheet, cells)) = words.rsplit_once('!') else { return Ok(Some(sum(&words))) };
            let columns: String = cells.chars().filter(|sign| !sign.is_ascii_digit()).collect();
            let found = sum((sheet, columns));
            self.ranges.iter_mut().for_each(|ranges| ranges.push(words.clone()));
            return Ok(Some(found));
        }
        // How something looked before a tracked change, and whose change it is.
        let is_mark =
            matches!(tag.name, "ins" | "del" | "moveFrom" | "moveTo") || tag.name.ends_with("Change");
        if tag.space == Space::Word && is_mark {
            let change = self.whole(reader, tag, sorted)?;
            let place = sum(self.words);
            self.print.thing(UnseenKind::TrackedChange, sum(change), place);
            return Ok(None);
        }
        self.whole(reader, tag, sorted)
    }

    fn whole(&mut self, reader: &mut Reader, tag: &Tag, sorted: bool) -> Result<Option<u64>, Refusal> {
        let depth = reader.depth();
        let met = self.met.len();
        let (own, says) = self.tag(tag);
        let mut inner = Vec::new();
        loop {
            match reader.next()? {
                Some(Event::Start(tag)) => inner.extend(self.tree(reader, &tag, sorted)?),
                Some(Event::Text(words)) if !words.trim().is_empty() => inner.push(sum(&*words)),
                Some(Event::End(..)) if reader.depth() < depth => break,
                Some(_) => {}
                None => return Err(reader.broken("it ends too early")),
            }
        }
        if !says && inner.is_empty() && self.met.len() == met && may_be_empty(tag.name) {
            return Ok(None);
        }
        if sorted {
            inner.sort_unstable();
        }
        Ok(Some(sum((own, inner))))
    }

    /// Makes the sums of all parts that are read by nobody else.
    fn parts(&mut self, read: &[String]) -> Result<(), Refusal> {
        let read: HashSet<String> = read.iter().map(|part| part.to_ascii_lowercase()).collect();
        let names: Vec<&str> = self.file.package.names().collect();
        let names: Vec<(&str, String)> = names
            .into_iter()
            .map(|name| (name, name.to_ascii_lowercase()))
            .filter(|(_, lower)| !read.contains(lower) && !lower.ends_with(".rels"))
            .collect();
        for (name, lower) in &names {
            // A sheet draws its things one by one, and they are counted there.
            if !self.is_canvas(lower) && kind_of(lower).is_some() {
                let content = self.content(name, lower)?;
                self.contents.extend(content.map(|content| (lower.clone(), content)));
            }
        }
        // The colours of a chart, its data and the shapes on it belong to it.
        let mut owned = HashSet::new();
        let charts = names.iter().filter(|(_, lower)| kind_of(lower) == Some(UnseenKind::Chart));
        for (name, lower) in charts {
            let mut inside = Vec::new();
            for link in links(&self.file.package, name)?.iter().filter(|link| !link.outside) {
                let part = link.part()?.to_ascii_lowercase();
                inside.extend(self.contents.get(&part).copied());
                owned.insert(part);
            }
            inside.sort_unstable();
            if let Some(content) = self.contents.get_mut(lower) {
                *content = sum((*content, inside));
            }
        }
        for (name, lower) in &names {
            if owned.contains(lower) {
                continue;
            }
            if self.is_canvas(lower) {
                self.canvas(name)?;
            } else if let (Some(what), Some(content)) = (kind_of(lower), self.contents.get(lower)) {
                self.print.part(what, *content);
            }
        }
        Ok(())
    }

    /// Whether this part holds what lies on a sheet.
    fn is_canvas(&self, part: &str) -> bool {
        self.file.kind == Kind::Excel && part.contains("/drawings/drawing") && part.ends_with(".xml")
    }

    /// The sum of what a part says. `None` if it says nothing that a person could miss.
    fn content(&mut self, name: &str, lower: &str) -> Result<Option<u64>, Refusal> {
        let package = &self.file.package;
        let is_text = lower.ends_with(".xml") || lower.ends_with(".vml");
        if is_text {
            match self.said(name, lower) {
                Ok(said) => return Ok(said),
                // It is no good XML. Then its bytes count.
                Err(Refusal::Broken { .. }) => {}
                Err(refusal) => return Err(refusal),
            }
        }
        if package.first_bytes(name).starts_with(b"PK\x03\x04") {
            match package.content(name).and_then(|bytes| inside(&bytes, package.room)) {
                Ok(sum) => return Ok(Some(sum)),
                Err(Refusal::Busy) => return Err(Refusal::Busy),
                Err(_) => {}
            }
        }
        let mut hasher = hasher();
        package.feed(name, &mut hasher);
        Ok(Some(hasher.finish()))
    }

    fn said(&mut self, name: &str, lower: &str) -> Result<Option<u64>, Refusal> {
        let text = self.file.package.text(name)?;
        // The boxes of comments are drawn anew at each save. What they say stands elsewhere.
        let boxes = text.matches("ObjectType=").count();
        if lower.ends_with(".vml") && boxes > 0 && boxes == text.matches("ObjectType=\"Note\"").count() {
            return Ok(None);
        }
        self.enter(name)?;
        let mut reader = Reader::new(name, &text)?;
        // The cells of a table and the rows that a list goes over.
        self.ranges = (self.file.kind == Kind::Excel).then(Vec::new);
        let top = root(&mut reader)?;
        // Excel notes here that a formula fills more than one cell, for its own use.
        let is_note = lower.ends_with("/metadata.xml")
            && text.matches("<metadataType ").count() == 1
            && text.contains("<metadataType name=\"XLDAPR\"");
        let said = self.tree(&mut reader, &top, false)?;
        while reader.next()?.is_some() {}
        let ranges = self.ranges.take().filter(|ranges| !ranges.is_empty());
        if let (Some(ranges), Some(what)) = (ranges, kind_of(lower)) {
            self.print.ranges.entry(what).or_default().push(sum(ranges));
        }
        self.leave();
        Ok(said.filter(|_| !is_note))
    }

    /// What the links that were met since then lead to, and what kind of thing that makes.
    fn targets(&mut self, since: usize) -> (UnseenKind, u64) {
        let met = self.met.split_off(since.min(self.met.len()));
        let mut what = UnseenKind::Drawing;
        let mut contents = Vec::new();
        for link in met.iter().filter_map(|id| self.links.get(id)) {
            let kind = link.kind.to_ascii_lowercase();
            let is = if kind.starts_with("chart") {
                UnseenKind::Chart
            } else if matches!(kind.as_str(), "oleobject" | "package") {
                UnseenKind::FileInside
            } else if matches!(kind.as_str(), "image" | "video" | "audio" | "media" | "hdphoto") {
                UnseenKind::Picture
            } else {
                UnseenKind::Drawing
            };
            // A chart counts more than the picture in it.
            let weight = |kind| match kind {
                UnseenKind::Chart => 3,
                UnseenKind::FileInside => 2,
                UnseenKind::Picture => 1,
                _ => 0,
            };
            if weight(is) > weight(what) {
                what = is;
            }
            let part = link.part().unwrap_or_default().to_ascii_lowercase();
            contents.push((kind, self.contents.get(&part).copied()));
        }
        (what, sum(contents))
    }

    /// The things that lie on a sheet, one by one.
    fn canvas(&mut self, part: &str) -> Result<(), Refusal> {
        let text = self.file.package.text(part)?;
        self.enter(part)?;
        let mut reader = Reader::new(part, &text)?;
        root(&mut reader)?;
        while let Some(anchor) = child(&mut reader, 1)? {
            let (since, own) = (self.met.len(), self.tag(&anchor).0);
            let (mut inner, mut place) = (Vec::new(), Vec::new());
            self.ranges = Some(Vec::new());
            while let Some(tag) = child(&mut reader, 2)? {
                let is_place = matches!(tag.name, "from" | "to" | "pos" | "ext");
                let found = self.tree(&mut reader, &tag, false)?;
                if is_place { place.extend(found) } else { inner.extend(found) }
            }
            let (what, contents) = self.targets(since);
            self.print.thing(what, sum((own, inner, contents)), sum((place, self.ranges.take())));
        }
        self.leave();
        Ok(())
    }
}

/// The sum of a file inside of the file. Its parts count and not how they are packed.
fn inside(bytes: &[u8], room: &Room) -> Result<u64, Refusal> {
    let package = Package::open(bytes, room)?;
    let mut all = Vec::new();
    for name in package.names() {
        let lower = name.to_ascii_lowercase();
        if !lower.starts_with("docprops/") {
            let mut hasher = hasher();
            package.feed(name, &mut hasher);
            all.push((lower, hasher.finish()));
        }
    }
    all.sort();
    Ok(sum(all))
}

/// Workbooks.
impl Walk<'_> {
    fn book(&mut self) -> Result<(), Refusal> {
        let file = self.file;
        let main = file.main.clone();
        let of_main = links(&file.package, &main)?;
        let part =
            |kind: &str| of_main.iter().find(|link| link.kind == kind).map(|link| link.part()).transpose();
        let mut read = vec![main.clone()];
        let mut styles = Vec::new();
        if let Some(part) = part("styles")? {
            styles = self.styles(&part)?;
            read.push(part);
        }
        let mut shared = Vec::new();
        if let Some(part) = part("sharedStrings")? {
            shared = self.shared(&part)?;
            read.push(part);
        }

        self.enter(&main)?;
        let text = file.package.text(&main)?;
        let mut reader = Reader::new(&main, &text)?;
        root(&mut reader)?;
        let mut sheets: Vec<(String, String)> = Vec::new();
        while let Some(tag) = child(&mut reader, 1)? {
            match tag.name {
                "fileVersion" | "fileRecoveryPr" | "bookViews" | "revisionPtr" | "AlternateContent"
                | "extLst" => {
                    reader.skip()?;
                }
                "sheets" => {
                    while let Some(tag) = child(&mut reader, 2)? {
                        let name = tag.get("name").unwrap_or_default();
                        let state = tag.get("state").filter(|state| state != "visible");
                        if let Some(state) = state {
                            self.print.thing(UnseenKind::Hidden, sum((&name, state)), 0);
                        }
                        let link = tag.get_in(Space::Link, "id").and_then(|id| self.links.get(&id));
                        if let Some(link) = link.filter(|link| link.kind == "worksheet") {
                            sheets.push((name, link.part()?));
                        }
                        reader.skip()?;
                    }
                }
                "definedNames" => {
                    while let Some(tag) = child(&mut reader, 2)? {
                        let is_filter = tag.get("name").is_some_and(|name| name == "_xlnm._FilterDatabase");
                        let (own, _) = self.tag(&tag);
                        let (words, _) = reader.words()?;
                        if !is_filter {
                            self.print.thing(UnseenKind::Other, own, sum(words));
                        }
                    }
                }
                name => {
                    if let Some(found) = self.tree(&mut reader, &tag, true)? {
                        self.print.name(UnseenKind::Other, name.to_owned(), found, true);
                    }
                }
            }
        }
        self.leave();
        read.extend(sheets.iter().map(|(_, part)| part.clone()));
        self.print.ids = sheets.iter().map(|(name, _)| sum(name)).collect();
        self.print.sheets = sheets.iter().map(|(name, _)| name.as_str().into()).collect();
        self.parts(&read)?;
        for (name, part) in &sheets {
            self.sheet(name, part, &styles, &shared)?;
        }
        // Everything here has an address, so the order says nothing.
        self.print.order = Vec::new();
        Ok(())
    }

    /// How each kind of cell looks, by its number. The numbers change with each save, and what they stand for does not.
    fn styles(&mut self, part: &str) -> Result<Vec<u64>, Refusal> {
        self.enter(part)?;
        let text = self.file.package.text(part)?;
        let mut reader = Reader::new(part, &text)?;
        root(&mut reader)?;
        let mut codes: HashMap<String, String> = HashMap::new();
        let mut lists: HashMap<&str, Vec<u64>> = HashMap::new();
        let mut looks = Vec::new();
        while let Some(list) = child(&mut reader, 1)? {
            match list.name {
                "numFmts" => {
                    while let Some(tag) = child(&mut reader, 2)? {
                        codes.extend(tag.get("numFmtId").zip(tag.get("formatCode")));
                        reader.skip()?;
                    }
                }
                "fonts" | "fills" | "borders" | "dxfs" => {
                    let mut all = Vec::new();
                    while let Some(tag) = child(&mut reader, 2)? {
                        all.push(self.tree(&mut reader, &tag, true)?.unwrap_or_default());
                    }
                    lists.insert(list.name, all);
                }
                "cellXfs" => {
                    while let Some(tag) = child(&mut reader, 2)? {
                        let id = tag.get("numFmtId").unwrap_or_else(|| "0".into());
                        let code = codes.get(&id).cloned().unwrap_or(id);
                        let of = |list: &str, name: &str| {
                            let at: usize = tag.get(name).and_then(|at| at.parse().ok()).unwrap_or(0);
                            // One that is not in its list still differs from the others.
                            lists.get(list).and_then(|list| list.get(at)).copied().unwrap_or(at as u64)
                        };
                        let own =
                            (code, of("fonts", "fontId"), of("fills", "fillId"), of("borders", "borderId"));
                        let quoted = tag.yes("quotePrefix", false);
                        let mut inner = Vec::new();
                        while let Some(tag) = child(&mut reader, 3)? {
                            inner.extend(self.tree(&mut reader, &tag, true)?);
                        }
                        inner.sort_unstable();
                        looks.push(sum((own, quoted, inner)));
                    }
                }
                // The look of each cell has all of them already, and these are only their names.
                "cellStyleXfs" | "cellStyles" => {
                    reader.skip()?;
                }
                // Only the looks that somebody made. The others are those of Excel.
                "tableStyles" => {
                    while let Some(tag) = child(&mut reader, 2)? {
                        self.dxfs = lists.get("dxfs").cloned().unwrap_or_default();
                        let found = self.tree(&mut reader, &tag, false)?;
                        self.print.part(UnseenKind::Formatting, found.unwrap_or_default());
                    }
                }
                _ => {
                    if let Some(found) = self.tree(&mut reader, &list, false)? {
                        self.print.part(UnseenKind::Formatting, found);
                    }
                }
            }
        }
        self.dxfs = lists.remove("dxfs").unwrap_or_default();
        self.leave();
        // What looks like the first one looks like a cell that is not there.
        let first = looks.first().copied();
        if let Some(first) = first {
            self.print.name(UnseenKind::Formatting, "the usual look".into(), first, false);
        }
        Ok(looks.into_iter().map(|look| if Some(look) == first { 0 } else { look }).collect())
    }

    fn shared(&mut self, part: &str) -> Result<Vec<Look>, Refusal> {
        self.enter(part)?;
        let text = self.file.package.text(part)?;
        let mut reader = Reader::new(part, &text)?;
        root(&mut reader)?;
        let mut all = Vec::new();
        while let Some(tag) = child(&mut reader, 1)? {
            if tag.name == "si" {
                self.file.package.room.take_one::<Look>(0)?;
                all.push(self.rich(&mut reader)?);
            } else {
                reader.skip()?;
            }
        }
        Ok(all)
    }

    /// How the words in the element that was just opened look, if some look other than the cell.
    fn rich(&mut self, reader: &mut Reader) -> Result<Look, Refusal> {
        let depth = reader.depth();
        let mut runs = Runs::default();
        while let Some(tag) = child(reader, depth)? {
            match tag.name {
                "r" => {
                    let mut look = 0;
                    while let Some(tag) = child(reader, depth + 1)? {
                        match tag.name {
                            "rPr" => look = self.tree(reader, &tag, true)?.unwrap_or_default(),
                            "t" => runs.push(look, &reader.words()?.0),
                            _ => {
                                reader.skip()?;
                            }
                        }
                    }
                }
                "t" => runs.push(0, &reader.words()?.0),
                // A help for reading, which is not shown.
                "rPh" => {
                    let help = self.tree(reader, &tag, false)?;
                    runs.other(0, sum(help), true);
                }
                _ => {
                    reader.skip()?;
                }
            }
        }
        Ok(if runs.are_plain() { Look::default() } else { runs.look(0) })
    }

    fn sheet(&mut self, name: &str, part: &str, styles: &[u64], shared: &[Look]) -> Result<(), Refusal> {
        self.enter(part)?;
        let text = self.file.package.text(part)?;
        let mut reader = Reader::new(part, &text)?;
        root(&mut reader)?;
        let (mut formatting, mut other) = (Vec::new(), Vec::new());
        while let Some(tag) = child(&mut reader, 1)? {
            match tag.name {
                "sheetData" => self.rows(&mut reader, name, styles, shared)?,
                // These lead to parts that are looked at themselves.
                "dimension" | "drawing" | "legacyDrawing" | "legacyDrawingHF" | "tableParts"
                | "phoneticPr" => {
                    reader.skip()?;
                }
                "hyperlinks" => {
                    while let Some(tag) = child(&mut reader, 2)? {
                        self.link_of_cell(name, &tag);
                        reader.skip()?;
                    }
                }
                "cols" => {
                    while let Some(tag) = child(&mut reader, 2)? {
                        let get = |name: &str| tag.get(name).unwrap_or_default();
                        let look = tag.get("style").and_then(|at| at.parse().ok());
                        let look = look.and_then(|at: usize| styles.get(at)).copied().unwrap_or_default();
                        let span = (get("min"), get("max"));
                        if tag.yes("hidden", false) {
                            self.print.thing(UnseenKind::Hidden, sum("column"), sum((name, &span)));
                        }
                        formatting.push(sum((span, get("width"), get("outlineLevel"), look)));
                        reader.skip()?;
                    }
                }
                _ => {
                    let is_look = matches!(
                        tag.name,
                        "sheetPr"
                            | "sheetViews"
                            | "sheetFormatPr"
                            | "conditionalFormatting"
                            | "mergeCells"
                            | "printOptions"
                            | "pageMargins"
                            | "pageSetup"
                            | "rowBreaks"
                            | "colBreaks"
                    );
                    let since = self.met.len();
                    self.ranges = Some(Vec::new());
                    let found = self.tree(&mut reader, &tag, false)?;
                    let ranges = self.ranges.take().unwrap_or_default();
                    // The picture behind the cells, or a thing that a program put on the sheet.
                    let is_picture = tag.name == "picture";
                    let (_, targets) = self.targets(since);
                    let Some(found) = found else { continue };
                    let what = if is_look { UnseenKind::Formatting } else { UnseenKind::Other };
                    if !ranges.is_empty() {
                        self.print.ranges.entry(what).or_default().push(sum((name, ranges)));
                    }
                    let found = if is_picture { sum((found, targets)) } else { found };
                    if is_look { formatting.push(found) } else { other.push(found) }
                }
            }
        }
        self.print.name(UnseenKind::Formatting, format!("sheet {name}"), sum(formatting), false);
        if !other.is_empty() {
            self.print.name(UnseenKind::Other, format!("sheet {name}"), sum(other), true);
        }
        self.leave();
        Ok(())
    }

    /// A link of a cell. Where it stands counts only if nothing moved.
    fn link_of_cell(&mut self, sheet: &str, tag: &Tag) {
        let get = |name: &str| tag.get(name).unwrap_or_default();
        let link = tag.get_in(Space::Link, "id").and_then(|id| self.links.get(&id));
        let target = link.map(|link| link.target.clone()).unwrap_or_default();
        self.used.extend(link.map(|link| link.id.clone()));
        let is = sum((target, get("location"), get("tooltip")));
        self.print.thing(UnseenKind::LinkOutside, is, sum((sheet, get("ref"))));
    }

    fn rows(
        &mut self,
        reader: &mut Reader,
        sheet: &str,
        styles: &[u64],
        shared: &[Look],
    ) -> Result<(), Refusal> {
        let sheet_name: Arc<str> = sheet.into();
        let depth = reader.depth();
        let style = |tag: &Tag| {
            let at = tag.get("s").and_then(|at| at.parse::<usize>().ok()).unwrap_or(0);
            styles.get(at).copied().unwrap_or_default()
        };
        let mut row = 0_u32;
        while let Some(tag) = child(reader, depth)? {
            if tag.name != "row" {
                reader.skip()?;
                continue;
            }
            row = tag.get("r").and_then(|row| row.parse().ok()).unwrap_or(row.saturating_add(1));
            if tag.yes("hidden", false) {
                self.print.thing(UnseenKind::Hidden, sum("row"), sum((sheet, row)));
            }
            let get = |name: &str| tag.get(name).unwrap_or_default();
            let of_row = if tag.yes("customFormat", false) { style(&tag) } else { 0 };
            // Excel finds the other heights itself, from what stands in the row.
            let height = if tag.yes("customHeight", false) { get("ht") } else { String::new() };
            let look = (height, get("outlineLevel"), of_row);
            let is_plain = look == (String::new(), String::new(), 0);
            let (mut column, mut is_empty) = (0_u32, true);
            while let Some(tag) = child(reader, depth + 1)? {
                if tag.name != "c" {
                    let found = self.tree(reader, &tag, false)?;
                    self.print.thing(UnseenKind::Other, sum(found), sum((sheet, row)));
                    continue;
                }
                let known = tag.get("r").and_then(|cell| cell.parse::<Cell>().ok());
                let cell = known.or_else(|| Cell::new(column.saturating_add(1), row));
                let cell = cell.ok_or_else(|| reader.broken("its cells are not in order"))?;
                column = cell.column();
                // Something that is more than a value, such as a picture in the cell.
                if tag.find("vm").is_some() {
                    self.print.thing(UnseenKind::Other, sum("a rich value"), sum((sheet, cell.to_string())));
                }
                let is_shared = tag.get("t").is_some_and(|kind| kind == "s");
                let mut rich = Look::default();
                while let Some(tag) = child(reader, depth + 2)? {
                    is_empty = false;
                    match tag.name {
                        "is" => rich = self.rich(reader)?,
                        "v" if is_shared => {
                            let at = reader.words()?.0.trim().parse::<usize>().ok();
                            rich = at.and_then(|at| shared.get(at)).copied().unwrap_or_default();
                        }
                        _ => {
                            reader.skip()?;
                        }
                    }
                }
                let own = style(&tag);
                if own != 0 || rich != Look::default() {
                    self.file.package.room.take_one::<(Place, Look)>(0)?;
                    let look = Look { exact: sum((own, rich.exact)), rough: sum((own, rich.rough)) };
                    self.print.looks.insert(Place::Cell { sheet: sheet_name.clone(), cell }, look);
                }
            }
            if !is_plain {
                self.file.package.room.take_one::<((Arc<str>, u32), Row)>(0)?;
                self.print.rows.insert((sheet_name.clone(), row), Row { look: sum(look), is_empty });
            }
        }
        Ok(())
    }
}

/// The words of a paragraph or of a cell, in stretches that look the same.
#[derive(Default)]
struct Runs {
    runs: Vec<(u64, String)>,
    /// What stands between words and is none.
    others: Vec<u64>,
}

impl Runs {
    fn push(&mut self, look: u64, words: &str) {
        match self.runs.last_mut() {
            _ if words.is_empty() => {}
            Some((known, before)) if *known == look => before.push_str(words),
            _ => self.runs.push((look, words.to_owned())),
        }
    }

    /// Puts something in that is no words. `counts` says whether it counts too when the words changed.
    fn other(&mut self, look: u64, what: u64, counts: bool) {
        self.runs.push((look, format!("\0{what}")));
        self.others.extend(counts.then_some(what));
    }

    fn are_plain(&self) -> bool {
        self.others.is_empty() && self.runs.iter().all(|(look, _)| *look == 0)
    }

    fn look(&self, around: u64) -> Look {
        let mut looks: Vec<u64> = self.runs.iter().map(|(look, _)| *look).collect();
        looks.sort_unstable();
        looks.dedup();
        let mut others = self.others.clone();
        others.sort_unstable();
        Look { exact: sum((around, &self.runs)), rough: sum((around, looks, others)) }
    }
}

/// What an element of a text is, for its end.
#[derive(Clone, Copy)]
enum Is {
    Plain,
    Run,
    Paragraph,
    Thing,
    /// A tracked change that put words in.
    Mark,
    /// A table on a slide.
    Table,
    /// A cell of it, with the first of its paragraphs.
    Cell(usize),
    /// Two forms of the same thing. `true` once one was read.
    Mixed(bool),
}

struct Open {
    is: Is,
    /// What it says about the look of all in it. Zero if that is nothing.
    look: u64,
}

struct Paragraph {
    number: u32,
    runs: Runs,
    /// It has something that is shown as words.
    has_words: bool,
    /// A picture or a chart stands in it.
    has_thing: bool,
    /// The words by which Word makes a field.
    field: String,
    /// How many elements were open before it.
    around: usize,
    /// How many signs it has so far.
    signs: usize,
    spots: Vec<(u64, usize)>,
}

struct Thing {
    hasher: DefaultHasher,
    /// How many links were met before it.
    since: usize,
    has_words: bool,
}

/// Who gets what comes next.
enum Holder {
    Paragraph(Paragraph),
    Thing(Thing),
}

/// What holds only the look of the element around it.
const SETTINGS: &[&str] = &[
    "pPr",
    "rPr",
    "tblPr",
    "tblPrEx",
    "tblGrid",
    "trPr",
    "tcPr",
    "sdtPr",
    "sdtEndPr",
    "smartTagPr",
    "customXmlPr",
    "rubyPr",
    "sectPr",
];

/// A text that is read place by place.
struct Text {
    /// The first place in it. Only its number changes.
    first: Option<Place>,
    is_word: bool,
    open: Vec<Open>,
    holders: Vec<Holder>,
    marks: Vec<DefaultHasher>,
    /// The slide itself, beside all that lies on it.
    rest: DefaultHasher,
    looks: Vec<(Place, Look)>,
    paragraphs: u32,
    tables: usize,
    sections: usize,
}

impl Text {
    fn place(&self, number: u32) -> Option<Place> {
        Some(match self.first.clone()? {
            Place::Paragraph { area, .. } => Place::Paragraph { area, number },
            Place::Slide { slide, notes, .. } => Place::Slide { slide, notes, paragraph: number },
            cell @ Place::Cell { .. } => cell,
        })
    }

    /// The sum of all looks from this element on.
    fn look(&self, from: usize) -> u64 {
        let looks: Vec<u64> =
            self.open.iter().skip(from).map(|open| open.look).filter(|look| *look != 0).collect();
        if looks.is_empty() { 0 } else { sum(looks) }
    }

    fn paragraph(&mut self) -> Option<&mut Paragraph> {
        match self.holders.last_mut() {
            Some(Holder::Paragraph(paragraph)) => Some(paragraph),
            _ => None,
        }
    }

    /// The look of the words that come next in the paragraph that is open.
    fn of_words(&self) -> u64 {
        match self.holders.last() {
            Some(Holder::Paragraph(paragraph)) => self.look(paragraph.around + 1),
            _ => 0,
        }
    }

    /// Writes a piece of the frame around the words. In a table on a slide that is the look of its cells.
    fn write(&mut self, what: u64) {
        match self.holders.last_mut() {
            Some(Holder::Thing(thing)) if self.tables == 0 => thing.hasher.write_u64(what),
            None if !self.is_word => self.rest.write_u64(what),
            _ => {}
        }
    }

    fn other(&mut self, what: u64, counts: bool) {
        let look = self.of_words();
        match self.paragraph() {
            Some(paragraph) => paragraph.runs.other(look, what, counts),
            None => self.write(what),
        }
    }
}

/// Documents and presentations.
impl Walk<'_> {
    fn document(&mut self, stories: &[(String, Option<Place>)]) -> Result<(), Refusal> {
        let main = links(&self.file.package, &self.file.main)?;
        let mut read: Vec<String> = stories.iter().map(|(part, _)| part.clone()).collect();
        for (kind, element, key) in
            [("styles", "style", "styleId"), ("fontTable", "font", "name"), ("numbering", "num", "numId")]
        {
            for link in main.iter().filter(|link| link.kind == kind) {
                let part = link.part()?;
                self.list(&part, element, key)?;
                read.push(part);
            }
        }
        for link in main.iter().filter(|link| link.kind == "comments") {
            self.comments(&link.part()?)?;
        }
        for (part, first) in stories {
            if matches!(first, Some(Place::Paragraph { area: Area::Header(_) | Area::Footer(_), .. })) {
                let words = self.words_of(part)?;
                self.heads.insert(part.to_ascii_lowercase(), words);
            }
        }
        self.parts(&read)?;
        self.print.order.clear();
        for (part, first) in stories {
            self.text(part, first.clone(), true)?;
        }
        Ok(())
    }

    fn comments(&mut self, part: &str) -> Result<(), Refusal> {
        self.enter(part)?;
        let text = self.file.package.text(part)?;
        let mut reader = Reader::new(part, &text)?;
        root(&mut reader)?;
        while let Some(tag) = child(&mut reader, 1)? {
            let id = tag.get("id").unwrap_or_default();
            let says = self.whole(&mut reader, &tag, false)?;
            self.comments.insert(id, sum(says));
        }
        Ok(())
    }

    fn words_of(&self, part: &str) -> Result<u64, Refusal> {
        let text = self.file.package.text(part)?;
        let mut reader = Reader::new(part, &text)?;
        let mut all = String::new();
        while let Some(event) = reader.next()? {
            if let Event::Start(tag) = event
                && tag.is(Space::Word, "t")
            {
                all += &reader.words()?.0;
            }
        }
        Ok(sum(all))
    }

    /// Styles, fonts and lists by their names. A new one says nothing before somebody uses it.
    fn list(&mut self, part: &str, element: &str, key: &str) -> Result<(), Refusal> {
        self.enter(part)?;
        let text = self.file.package.text(part)?;
        let mut reader = Reader::new(part, &text)?;
        root(&mut reader)?;
        while let Some(tag) = child(&mut reader, 1)? {
            let id = if tag.name == element { tag.get(key) } else { tag.get("abstractNumId") };
            let name = format!("{part} {} {}", tag.name, id.unwrap_or_default());
            if let Some(found) = self.tree(&mut reader, &tag, true)? {
                self.print.name(UnseenKind::Formatting, name, found, false);
            }
        }
        self.leave();
        Ok(())
    }

    fn show(&mut self, stories: &[(String, Option<Place>)]) -> Result<(), Refusal> {
        let main = self.file.main.clone();
        self.enter(&main)?;
        let text = self.file.package.text(&main)?;
        let mut reader = Reader::new(&main, &text)?;
        let top = root(&mut reader)?;
        if let Some(found) = self.tree(&mut reader, &top, false)? {
            self.print.name(UnseenKind::Other, "show".into(), found, true);
        }
        self.leave();
        // PowerPoint keeps the number of a slide for as long as it is there.
        let mut reader = Reader::new(&main, &text)?;
        while let Some(event) = reader.next()? {
            if let Event::Start(tag) = event
                && tag.is(Space::Slide, "sldId")
            {
                self.print.ids.push(sum(tag.get("id")));
            }
        }
        let mut read: Vec<String> = stories.iter().map(|(part, _)| part.clone()).collect();
        read.push(main);
        self.parts(&read)?;
        self.print.order.clear();
        for (part, first) in stories {
            self.text(part, first.clone(), false)?;
        }
        Ok(())
    }

    fn text(&mut self, part: &str, first: Option<Place>, is_word: bool) -> Result<(), Refusal> {
        self.enter(part)?;
        self.words = 0;
        let begin = self.print.order.len();
        // Word numbers these by the order of its links, which it writes anew.
        let is_head = self.heads.contains_key(&part.to_ascii_lowercase());
        let source = self.file.package.text(part)?;
        let mut reader = Reader::new(part, &source)?;
        let mut text = Text {
            first,
            is_word,
            open: Vec::new(),
            holders: Vec::new(),
            marks: Vec::new(),
            rest: hasher(),
            looks: Vec::new(),
            paragraphs: 0,
            tables: 0,
            sections: 0,
        };
        // Every slide takes its look from another part.
        if let Some(layout) = self.links.values().find(|link| link.kind == "slideLayout") {
            let layout = layout.part()?.to_ascii_lowercase();
            text.write(sum(self.contents.get(&layout)));
        }
        while let Some(event) = reader.next()? {
            let known = self.print.order.len();
            match event {
                Event::Start(tag) => {
                    if let Some(open) = self.start(&mut reader, &mut text, part, &tag)? {
                        text.open.push(open);
                    }
                }
                Event::Text(words) if !words.trim().is_empty() => text.other(sum(&*words), true),
                Event::End(..) => self.end(&mut text),
                _ => {}
            }
            if let Some(paragraph) = text.paragraph() {
                let signs = paragraph.signs;
                let new = self.print.order.iter().skip(known);
                let things = new.filter_map(|token| match token {
                    Token::Thing(is) => Some((*is, signs)),
                    Token::Words(_) => None,
                });
                paragraph.spots.extend(things);
            }
        }
        self.file.package.room.take(text.looks.len() * (size_of::<(Place, Look)>() + size_of::<Token>()))?;
        self.print.looks.extend(text.looks);
        if !is_word {
            let rest = text.rest.finish();
            self.print.thing(UnseenKind::Formatting, rest, 0);
        }
        // What is left of its links comes in no order.
        let end = if is_head { begin } else { self.print.order.len() };
        self.leave();
        self.print.order.truncate(end);
        Ok(())
    }

    /// Reads a tag of a text. `None` means that its whole element was read.
    fn start(
        &mut self,
        reader: &mut Reader,
        text: &mut Text,
        part: &str,
        tag: &Tag,
    ) -> Result<Option<Open>, Refusal> {
        let plain = |look| Ok(Some(Open { is: Is::Plain, look }));
        let in_run = matches!(text.open.last(), Some(Open { is: Is::Run, .. }));
        let is_drawing = tag.space == Space::Drawing;
        let is_word = tag.space == Space::Word;
        let is_slide = tag.space == Space::Slide;
        if is_word && matches!(tag.name, "commentRangeStart" | "commentRangeEnd") {
            let says = tag.get("id").and_then(|id| self.comments.get(&id).copied());
            reader.skip()?;
            let signs = text.paragraph().map(|paragraph| (&mut paragraph.spots, paragraph.signs));
            if let Some((spots, signs)) = signs {
                spots.push((sum((tag.name, says)), signs));
            }
            return Ok(None);
        }
        if is_noise(tag, false) {
            reader.skip()?;
            return Ok(None);
        }
        match tag.name {
            // The readers of words take the first form, and so must this one, or it would count other paragraphs.
            "AlternateContent" if tag.space == Space::Mixed => {
                return Ok(Some(Open { is: Is::Mixed(false), look: 0 }));
            }
            "Choice" | "Fallback" if tag.space == Space::Mixed => {
                let is_first = match text.open.last_mut() {
                    Some(Open { is: Is::Mixed(read), .. }) => !std::mem::replace(read, true),
                    _ => false,
                };
                let is_read = if text.is_word { is_first } else { tag.name == "Choice" };
                if is_read {
                    return plain(0);
                }
                let since = self.met.len();
                let found = self.tree(reader, tag, false)?;
                let contents = self.targets(since).1;
                self.print.second_forms.push(sum((found, contents)));
                return Ok(None);
            }
            "tcPr" if is_drawing => {
                // It stands behind the words of its cell.
                let look = self.tree(reader, tag, true)?;
                if let (Some(look), Some(Open { is: Is::Cell(first), .. })) = (look, text.open.last()) {
                    if *first == text.looks.len() {
                        self.print.thing(UnseenKind::Formatting, look, sum(self.words));
                    }
                    for (_, known) in text.looks.iter_mut().skip(*first) {
                        *known = Look { exact: sum((known.exact, look)), rough: sum((known.rough, look)) };
                    }
                }
                return Ok(None);
            }
            name if (is_word || is_drawing) && SETTINGS.contains(&name) => {
                let since = self.met.len();
                let found = self.tree(reader, tag, true)?;
                self.met.truncate(since);
                let mut uses = std::mem::take(&mut self.uses);
                uses.sort();
                for link in uses.iter().filter_map(|(_, id)| self.links.get(id)) {
                    self.print.ids.extend(self.heads.get(&link.part()?.to_ascii_lowercase()));
                }
                let Some(found) = found else { return Ok(None) };
                if name == "sectPr" {
                    // The page of all that stands before it.
                    text.sections += 1;
                    let name = format!("section {} of {part}", text.sections);
                    self.print.name(UnseenKind::Formatting, name, found, false);
                } else if let Some(open) = text.open.last_mut() {
                    open.look = sum((open.look, found));
                }
                return Ok(None);
            }
            _ => {}
        }
        let place = sum(self.words);
        if is_word {
            match tag.name {
                "background" => {
                    let found = self.tree(reader, tag, false)?;
                    self.print.part(UnseenKind::Formatting, sum(found));
                    return Ok(None);
                }
                "del" | "moveFrom" => {
                    // This is counted as a tracked change.
                    self.tree(reader, tag, false)?;
                    return Ok(None);
                }
                "ins" | "moveTo" => {
                    let mut hasher = hasher();
                    hasher.write_u64(self.tag(tag).0);
                    text.marks.push(hasher);
                    return Ok(Some(Open { is: Is::Mark, look: 0 }));
                }
                "rt" => {
                    let found = self.tree(reader, tag, false)?;
                    text.other(sum(found), true);
                    return Ok(None);
                }
                "commentReference" => {
                    let says = tag.get("id").and_then(|id| self.comments.get(&id).copied());
                    reader.skip()?;
                    self.print.thing(UnseenKind::Comment, sum(says), place);
                    return Ok(None);
                }
                "instrText" | "delInstrText" => {
                    let words = reader.words()?.0;
                    if let Some(paragraph) = text.paragraph() {
                        paragraph.field += &words;
                    }
                    return Ok(None);
                }
                "fldSimple" => {
                    let words = tag.get("instr").unwrap_or_default();
                    if let Some(paragraph) = text.paragraph() {
                        paragraph.field += &words;
                    }
                    return plain(0);
                }
                "drawing" | "pict" | "object" => return Ok(Some(self.thing(text, tag))),
                "fldChar" => {
                    // It can hold the settings of a field to fill in.
                    let found = self.tree(reader, tag, false)?;
                    text.other(sum(found), false);
                    return Ok(None);
                }
                "smartTag" | "customXml" => return plain(0),
                _ => {}
            }
        }
        if is_slide && matches!(tag.name, "sp" | "pic" | "graphicFrame" | "cxnSp" | "grpSp" | "contentPart") {
            return Ok(Some(self.thing(text, tag)));
        }
        if is_slide && tag.name == "sld" {
            if !tag.yes("show", true) {
                self.print.thing(UnseenKind::Hidden, sum("slide"), place);
            }
            return plain(0);
        }
        if matches!(tag.name, "oMath" | "oMathPara") {
            let found = self.tree(reader, tag, false)?;
            self.print.thing(UnseenKind::Other, sum(found), place);
            return Ok(None);
        }
        let is_text = if text.is_word { is_word } else { is_drawing };
        if !is_text {
            let what = self.tag(tag).0;
            text.other(what, true);
            return plain(0);
        }
        match tag.name {
            "p" => {
                text.paragraphs = text.paragraphs.saturating_add(1);
                let paragraph = Paragraph {
                    number: text.paragraphs,
                    runs: Runs::default(),
                    has_words: false,
                    has_thing: false,
                    field: String::new(),
                    around: text.open.len(),
                    signs: 0,
                    spots: Vec::new(),
                };
                text.holders.push(Holder::Paragraph(paragraph));
                Ok(Some(Open { is: Is::Paragraph, look: 0 }))
            }
            "r" | "fld" => {
                let look = if tag.name == "fld" { self.tag(tag).0 } else { 0 };
                Ok(Some(Open { is: Is::Run, look }))
            }
            "t" => {
                let words = reader.words()?.0;
                let look = text.of_words();
                text.marks.iter_mut().for_each(|mark| words.hash(mark));
                if let Some(paragraph) = text.paragraph() {
                    paragraph.has_words |= !words.is_empty();
                    paragraph.signs += words.chars().count();
                    paragraph.runs.push(look, &words);
                }
                Ok(None)
            }
            "tbl" if is_drawing => {
                text.tables += 1;
                Ok(Some(Open { is: Is::Table, look: self.tag(tag).0 }))
            }
            "tc" if is_drawing => Ok(Some(Open { is: Is::Cell(text.looks.len()), look: self.tag(tag).0 })),
            _ if in_run || (is_drawing && tag.name == "br") => {
                let (what, says) = self.tag(tag);
                let is_sign = matches!(tag.name, "tab" | "ptab" | "br" | "cr" | "noBreakHyphen");
                // The notes at the foot of a page have words of their own.
                let is_note = matches!(tag.name, "footnoteReference" | "endnoteReference");
                if is_note {
                    self.print.ids.push(sum((tag.name, tag.get("id"))));
                }
                if let Some(paragraph) = text.paragraph() {
                    paragraph.has_words |= is_sign || tag.name == "sym";
                }
                text.other(what, !is_note && (says || !is_sign));
                plain(0)
            }
            _ => {
                let what = self.tag(tag).0;
                if matches!(text.holders.last(), Some(Holder::Thing(_)) | None) && text.tables == 0 {
                    text.write(what);
                }
                // What stands around the words belongs to their look. On a slide it is written down already.
                plain(if is_word || text.tables > 0 { what } else { 0 })
            }
        }
    }

    /// Begins a picture, a chart or a shape.
    fn thing(&mut self, text: &mut Text, tag: &Tag) -> Open {
        let since = self.met.len();
        let mut hasher = hasher();
        hasher.write_u64(self.tag(tag).0);
        // One in the middle of the page is set there by the paragraph around it.
        hasher.write_u64(text.look(0));
        if let Some(paragraph) = text.paragraph() {
            paragraph.has_thing = true;
        }
        text.holders.push(Holder::Thing(Thing { hasher, since, has_words: false }));
        Open { is: Is::Thing, look: 0 }
    }

    fn end(&mut self, text: &mut Text) {
        let place = sum(self.words);
        let Some(is) = text.open.last().map(|open| open.is) else { return };
        match is {
            Is::Paragraph => self.end_of_paragraph(text),
            Is::Thing => {
                if let Some(Holder::Thing(thing)) = text.holders.pop() {
                    let (what, contents) = self.targets(thing.since);
                    // One with words has marks on them, and only its frame is unseen.
                    let what = if thing.has_words { UnseenKind::Formatting } else { what };
                    self.print.thing(what, sum((thing.hasher.finish(), contents)), place);
                    if let Some(Holder::Thing(around)) = text.holders.last_mut() {
                        around.has_words |= thing.has_words;
                    }
                }
            }
            Is::Mark => {
                if let Some(mark) = text.marks.pop() {
                    self.print.thing(UnseenKind::TrackedChange, mark.finish(), place);
                }
            }
            Is::Table => text.tables = text.tables.saturating_sub(1),
            Is::Plain => text.write(0),
            Is::Run | Is::Cell(_) | Is::Mixed(_) => {}
        }
        text.open.pop();
    }

    fn end_of_paragraph(&mut self, text: &mut Text) {
        let Some(Holder::Paragraph(paragraph)) = text.holders.pop() else { return };
        let look = paragraph.runs.look(text.look(0));
        let place = sum(self.words);
        let field = paragraph.field.split_whitespace().collect::<Vec<_>>().join(" ");
        if !field.is_empty() {
            let leads_out = ["HYPERLINK", "INCLUDE", "LINK", "DDE"].iter().any(|word| field.contains(word));
            let what = if leads_out { UnseenKind::LinkOutside } else { UnseenKind::Other };
            self.print.thing(what, sum(field), place);
        }
        if paragraph.has_words {
            self.words += 1;
            if let Some(Holder::Thing(thing)) = text.holders.last_mut() {
                thing.has_words = true;
            }
            if let Some(place) = text.place(paragraph.number) {
                self.print.order.push(Token::Words(place.clone()));
                if !paragraph.spots.is_empty() {
                    self.print.spots.insert(place.clone(), paragraph.spots);
                }
                text.looks.push((place, look));
            }
        } else if let Some(Holder::Thing(_)) = text.holders.last() {
            text.write(look.exact);
        } else if !paragraph.has_thing {
            // An empty line. It counts if nothing came with it.
            self.print.thing(UnseenKind::Formatting, look.exact, place);
        }
    }
}
