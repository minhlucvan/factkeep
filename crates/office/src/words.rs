//! Finding and changing words that a program split over many runs. Word and PowerPoint do that in the same way.

use std::collections::BTreeMap;
use std::ops::Range;

use factkeep_contract::InTable;

use crate::done::Done;
use crate::xml::{Splice, can_hold, escaped, keeps_white, spliced};
use crate::{ChangedPlace, Content, Edit, Piece, Place, Refusal, Suggestion};

/// Enough places to say that words are there too often.
const MOST_PLACES: usize = 100;

/// The run that words belong to, as bytes of the part.
#[derive(Clone, Default)]
pub struct Run {
    /// Its first tag.
    pub open: Range<usize>,
    /// What it says about its look.
    pub look: Range<usize>,
    /// Its look is a tracked change itself.
    pub look_tracked: bool,
}

/// A stretch of words, or something that stands between words.
pub struct Segment {
    pub words: String,
    /// The bytes of the element with the words.
    pub at: Range<usize>,
    /// What these words belong to, if they cannot be changed for that.
    pub barrier: Option<&'static str>,
    /// Words in a link have another home than those around it.
    pub home: usize,
    pub run: Run,
}

pub struct Paragraph {
    pub place: Place,
    pub segments: Vec<Segment>,
    /// The level of a heading.
    pub level: Option<u8>,
    /// The cell of a table that it stands in.
    pub table: Option<InTable>,
}

impl Paragraph {
    pub fn words(&self) -> String {
        self.segments.iter().map(|segment| segment.words.as_str()).collect()
    }
}

/// How the program writes words.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Dialect {
    Word,
    Slide,
}

/// A text that has its own part.
pub struct Story {
    pub part: String,
    pub text: String,
    pub paragraphs: Vec<Paragraph>,
    /// The prefix of the names, with its colon.
    pub prefix: String,
    /// The highest number that a tracked change or a mark has here.
    pub last_id: u32,
}

impl Story {
    /// Its part and its first place, if it has a paragraph.
    pub fn first(&self) -> (String, Option<Place>) {
        (self.part.clone(), self.paragraphs.first().map(|paragraph| paragraph.place.clone()))
    }
}

pub fn pieces(stories: &[Story]) -> Vec<Piece> {
    let paragraphs = stories.iter().flat_map(|story| &story.paragraphs);
    let pieces = paragraphs.map(|paragraph| Piece {
        place: paragraph.place.clone(),
        content: Content::Words(paragraph.words()),
    });
    pieces.filter(|piece| piece.content != Content::Words(String::new())).collect()
}

/// One edit, and the words it is about.
pub struct Wanted<'a> {
    pub old: &'a str,
    pub new: &'a str,
    pub suggest: Option<&'a Suggestion>,
}

impl Wanted<'_> {
    /// Checks what can be told without looking into the file.
    pub fn check(&self) -> Result<(), Refusal> {
        let invalid = |why: &str| Err(Refusal::Invalid(why.into()));
        if self.old.is_empty() {
            return invalid(
                "the old words are empty: give the words to change, exactly as the text has them",
            );
        }
        if self.old == self.new {
            return invalid("the new words are the old ones: leave this edit out");
        }
        if !can_hold(self.new) || self.new.contains(['\n', '\t']) {
            return invalid(
                "the new words hold a line break, a tab or a control sign: give words for one line",
            );
        }
        let Some(suggest) = self.suggest else { return Ok(()) };
        if suggest.author.trim().is_empty() || !can_hold(&suggest.author) || !is_time(&suggest.date) {
            return invalid(
                "a tracked change needs the name of its author and a time such as 2026-12-27T09:30:00Z",
            );
        }
        Ok(())
    }
}

fn is_time(text: &str) -> bool {
    let shape: String = text.chars().map(|sign| if sign.is_ascii_digit() { '0' } else { sign }).collect();
    let part = |at: Range<usize>| text.get(at).and_then(|part| part.parse::<u32>().ok()).unwrap_or(99);
    shape == "0000-00-00T00:00:00Z"
        && (1..=12).contains(&part(5..7))
        && (1..=31).contains(&part(8..10))
        && part(11..13) < 24
        && part(14..16) < 60
        && part(17..19) < 60
}

/// What happens to a stretch of one segment.
struct Cut<'a> {
    at: Range<usize>,
    /// New words to put there. Only one of the stretches of an edit has them.
    put: Option<&'a str>,
    /// The run that gives the new words their look.
    like: Run,
    suggest: Option<&'a Suggestion>,
}

/// The words of one edit in one paragraph.
struct Hit<'a> {
    /// The number of the paragraph among all of the file.
    paragraph: usize,
    known: &'a Known<'a>,
    at: Range<usize>,
}

/// A paragraph with its words in one.
struct Known<'a> {
    paragraph: &'a Paragraph,
    words: String,
}

fn hits<'a>(known: &'a [Known<'a>], old: &str, may: &dyn Fn(&Place) -> bool) -> Vec<Hit<'a>> {
    let mut hits = Vec::new();
    for (paragraph, known) in known.iter().enumerate().filter(|(_, known)| may(&known.paragraph.place)) {
        let mut from = 0;
        while let Some(found) = known.words.get(from..).and_then(|rest| rest.find(old)) {
            let start = from + found;
            hits.push(Hit { paragraph, known, at: start..start + old.len() });
            if hits.len() == MOST_PLACES {
                return hits;
            }
            // Words can begin again inside of themselves, as `aa` in `aaa`.
            from = start + old.chars().next().map_or(1, char::len_utf8);
        }
    }
    hits
}

/// Does all edits, or refuses. An edit may look only at some places.
pub fn change(
    stories: &[Story],
    dialect: Dialect,
    wanted: &[Wanted],
    may: &dyn Fn(usize, &Place) -> bool,
) -> Result<Done, Refusal> {
    let paragraphs = stories.iter().flat_map(|story| &story.paragraphs);
    let known: Vec<Known> =
        paragraphs.map(|paragraph| Known { paragraph, words: paragraph.words() }).collect();
    let mut found: Vec<Hit> = Vec::new();
    for (edit, one) in wanted.iter().enumerate() {
        let hit =
            find(&known, one, &found, &|place| may(edit, place)).map_err(|why| why.of(edit, wanted.len()))?;
        found.push(hit);
    }
    // The edits of each paragraph, from its beginning to its end.
    let mut by_paragraph: BTreeMap<usize, Vec<(&Hit, &Wanted)>> = BTreeMap::new();
    for (hit, one) in found.iter().zip(wanted) {
        by_paragraph.entry(hit.paragraph).or_default().push((hit, one));
    }
    by_paragraph.values_mut().for_each(|here| here.sort_by_key(|(hit, _)| hit.at.start));

    let mut done = Done::default();
    let mut number = 0;
    for story in stories {
        let mut splices = Vec::new();
        let mut last_id = story.last_id;
        for paragraph in &story.paragraphs {
            if let Some(here) = by_paragraph.get(&number) {
                write(story, paragraph, dialect, here, &mut last_id, &mut splices)?;
            }
            number += 1;
        }
        if !splices.is_empty() {
            done.texts.insert(story.part.clone(), spliced(&story.part, &story.text, splices)?);
        }
    }
    let content = |words: String| (!words.is_empty()).then_some(Content::Words(words));
    let mut after: BTreeMap<usize, Option<Content>> = BTreeMap::new();
    for (number, known) in known.iter().enumerate() {
        let new = match by_paragraph.get(&number) {
            Some(here) => {
                let new = content(changed_words(&known.words, here));
                after.insert(number, new.clone());
                new
            }
            None => content(known.words.clone()),
        };
        let place = known.paragraph.place.clone();
        done.expected.extend(new.map(|content| Piece { place, content }));
    }
    for hit in &found {
        done.places.push(ChangedPlace {
            place: hit.known.paragraph.place.clone(),
            before: content(hit.known.words.clone()),
            after: after.get(&hit.paragraph).cloned().flatten(),
        });
    }
    Ok(done)
}

fn changed_words(before: &str, edits: &[(&Hit, &Wanted)]) -> String {
    let (mut after, mut at) = (String::new(), 0);
    for (hit, one) in edits {
        after += before.get(at..hit.at.start).unwrap_or_default();
        after += one.new;
        at = hit.at.end;
    }
    after + before.get(at..).unwrap_or_default()
}

/// Finds the one place of an edit, and checks that it can be changed.
fn find<'a>(
    known: &'a [Known<'a>],
    wanted: &Wanted,
    others: &[Hit],
    may: &dyn Fn(&Place) -> bool,
) -> Result<Hit<'a>, Refusal> {
    wanted.check()?;
    let mut hits = hits(known, wanted.old, may);
    if hits.len() > 1 {
        let places = hits.iter().map(|hit| hit.known.paragraph.place.clone()).collect();
        return Err(Refusal::NotOnce { words: wanted.old.into(), places });
    }
    let hit = hits.pop().ok_or_else(|| Refusal::NotThere(wanted.old.into()))?;
    let paragraph = hit.known.paragraph;
    let meets = |other: &Hit| {
        other.paragraph == hit.paragraph && other.at.start < hit.at.end && hit.at.start < other.at.end
    };
    if let Some(other) = others.iter().position(meets) {
        let why = format!("it changes words that edit {} changes too: make one edit of both", other + 1);
        return Err(Refusal::Invalid(why));
    }
    let mut home = None;
    let mut start = 0;
    for segment in &paragraph.segments {
        let end = start + segment.words.len();
        // A mark without words counts if it stands between the words, and not at their ends.
        let touched = if start == end {
            hit.at.start < start && end < hit.at.end
        } else {
            start < hit.at.end && hit.at.start < end
        };
        start = end;
        if !touched {
            continue;
        }
        let tracked = wanted.suggest.is_some() && segment.run.look_tracked;
        let barrier = segment.barrier.or(tracked.then_some("a tracked change"));
        let barrier = barrier.or((*home.get_or_insert(segment.home) != segment.home).then_some("a link"));
        if let Some(barrier) = barrier {
            let why = format!("these words stand in or across {barrier}");
            return Err(Refusal::Belongs { place: paragraph.place.clone(), why });
        }
    }
    Ok(hit)
}

/// Writes the segments of one paragraph that change.
fn write(
    story: &Story,
    paragraph: &Paragraph,
    dialect: Dialect,
    edits: &[(&Hit, &Wanted)],
    last_id: &mut u32,
    splices: &mut Vec<Splice>,
) -> Result<(), Refusal> {
    let mut cuts: Vec<Vec<Cut>> = paragraph.segments.iter().map(|_| Vec::new()).collect();
    for (hit, wanted) in edits {
        let mut touched = Vec::new();
        let mut start = 0;
        for (index, segment) in paragraph.segments.iter().enumerate() {
            let end = start + segment.words.len();
            let (from, to) = (hit.at.start.max(start), hit.at.end.min(end));
            if from < to {
                touched.push((index, from - start..to - start));
            }
            start = end;
        }
        let first = touched.first().and_then(|(index, _)| paragraph.segments.get(*index));
        let like = first.map(|segment| segment.run.clone()).unwrap_or_default();
        // A tracked change puts the new words behind all old ones. Else they take the place of the first ones.
        let puts = if wanted.suggest.is_some() { touched.len().saturating_sub(1) } else { 0 };
        for (nth, (index, at)) in touched.into_iter().enumerate() {
            let put = (nth == puts).then_some(wanted.new);
            if let Some(cuts) = cuts.get_mut(index) {
                cuts.push(Cut { at, put, like: like.clone(), suggest: wanted.suggest });
            }
        }
    }
    for (segment, cuts) in paragraph.segments.iter().zip(cuts).filter(|(_, cuts)| !cuts.is_empty()) {
        let text = segment_text(story, segment, dialect, &cuts, last_id)?;
        splices.push(Splice { at: segment.at.clone(), text });
    }
    Ok(())
}

fn segment_text(
    story: &Story,
    segment: &Segment,
    dialect: Dialect,
    cuts: &[Cut],
    last_id: &mut u32,
) -> Result<String, Refusal> {
    let p = &story.prefix;
    let raw = |at: &Range<usize>| story.text.get(at.clone()).unwrap_or_default();
    let element = |name: &str, words: &str| {
        let keeps = if dialect == Dialect::Word { keeps_white(words) } else { "" };
        format!("<{p}{name}{keeps}>{}</{p}{name}>", escaped(words))
    };
    let run = |run: &Run| format!("{}{}", raw(&run.open), raw(&run.look));
    if p.is_empty() && cuts.iter().any(|cut| cut.suggest.is_some()) {
        let why = "this document is written in a way that leaves no name for a tracked change: open it in Word, save it, and send that";
        return Err(Refusal::Closed(why.into()));
    }
    let mut out = String::new();
    let mut words = String::new();
    let mut at = 0;
    for cut in cuts {
        words += segment.words.get(at..cut.at.start).unwrap_or_default();
        at = cut.at.end;
        let Some(suggest) = cut.suggest else {
            words += cut.put.unwrap_or_default();
            continue;
        };
        if !words.is_empty() {
            out += &element("t", &std::mem::take(&mut words));
        }
        let mut mark = || {
            *last_id = last_id.checked_add(1).filter(|id| *id <= i32::MAX as u32).ok_or_else(|| {
                Refusal::Broken {
                    at: story.part.clone(),
                    problem: "it has no number left for a tracked change".into(),
                }
            })?;
            Ok::<_, Refusal>(format!(
                "{p}id=\"{last_id}\" {p}author=\"{}\" {p}date=\"{}\"",
                escaped(&suggest.author),
                suggest.date
            ))
        };
        // The run ends here, and begins again behind the change.
        let gone = element("delText", segment.words.get(cut.at.clone()).unwrap_or_default());
        out += &format!("</{p}r><{p}del {}>{}{gone}</{p}r></{p}del>", mark()?, run(&segment.run));
        if let Some(new) = cut.put.filter(|new| !new.is_empty()) {
            out += &format!("<{p}ins {}>{}{}</{p}r></{p}ins>", mark()?, run(&cut.like), element("t", new));
        }
        out += &run(&segment.run);
    }
    words += segment.words.get(at..).unwrap_or_default();
    if !words.is_empty() || cuts.iter().all(|cut| cut.suggest.is_none()) {
        out += &element("t", &words);
    }
    Ok(out)
}

/// The edits of a document or of slides, if all of them fit this kind of file.
pub fn wanted<'a>(
    edits: &'a [Edit],
    fits: &dyn Fn(&'a Edit) -> Result<Wanted<'a>, Refusal>,
) -> Result<Vec<Wanted<'a>>, Refusal> {
    edits.iter().enumerate().map(|(at, edit)| fits(edit).map_err(|why| why.of(at, edits.len()))).collect()
}
