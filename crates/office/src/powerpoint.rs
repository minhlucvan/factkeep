//! Presentations: reading slides, and changing words on them.

use std::collections::{HashMap, HashSet};

use crate::done::Done;
use crate::relations::{File, Link, links};
use crate::words::{Dialect, Paragraph, Run, Segment, Story, Wanted, change as change_words, pieces, wanted};
use crate::xml::{Event, Reader, Space};
use crate::{Card, Edit, Kind, Place, Reading, Refusal, Slide};

pub struct Show {
    stories: Vec<Story>,
    slides: Vec<Slide>,
    /// It asks for a password before a change.
    closed: bool,
}

/// The slides and their notes in the order of the show, each with its first place.
pub fn stories(file: &File) -> Result<Vec<(String, Option<Place>)>, Refusal> {
    Ok(Show::open(file)?.stories.iter().map(Story::first).collect())
}

impl Show {
    pub fn open(file: &File) -> Result<Self, Refusal> {
        let text = file.package.text(&file.main)?;
        let links_of_main = links(&file.package, &file.main)?;
        let mut by_id: HashMap<&str, &Link> = HashMap::new();
        for link in links_of_main.iter().filter(|link| link.kind == "slide") {
            by_id.entry(&link.id).or_insert(link);
        }
        let mut parts = HashSet::new();
        let mut reader = Reader::new(&file.main, &text)?;
        let mut show = Self { stories: Vec::new(), slides: Vec::new(), closed: false };
        while let Some(event) = reader.next()? {
            let Event::Start(tag) = event else { continue };
            show.closed |= tag.is(Space::Slide, "modifyVerifier");
            if !tag.is(Space::Slide, "sldId") {
                continue;
            }
            let id = tag.get_in(Space::Link, "id");
            let link = id.and_then(|id| by_id.get(id.as_str()));
            let part = link.ok_or_else(|| reader.broken("a slide leads to no part"))?.part()?;
            if !parts.insert(part.to_ascii_lowercase()) {
                return Err(reader.broken("one slide is there twice"));
            }
            let number = u32::try_from(show.slides.len() + 1).unwrap_or(u32::MAX);
            let notes = links(&file.package, &part)?.into_iter().find(|link| link.kind == "notesSlide");
            let (story, slide) = read_slide(file, part, number, false)?;
            show.stories.push(story);
            show.slides.push(slide);
            if let Some(notes) = notes {
                show.stories.push(read_slide(file, notes.part()?, number, true)?.0);
            }
        }
        Ok(show)
    }

    pub fn read(&self, file: &File) -> Reading {
        let mut read: Vec<String> = self.stories.iter().map(|story| story.part.clone()).collect();
        read.push(file.main.clone());
        let card = Card { slides: self.slides.clone(), not_read: file.not_read(&read), ..Card::default() };
        Reading { card, text: pieces(&self.stories) }
    }

    pub fn change(&self, edits: &[Edit]) -> Result<Done, Refusal> {
        if self.closed {
            let why =
                "this presentation asks for a password before it may be changed: change it in PowerPoint";
            return Err(Refusal::Closed(why.into()));
        }
        let mut numbers = Vec::new();
        for (at, edit) in edits.iter().enumerate() {
            let Edit::SlideWords { slide, .. } = edit else {
                return Err(Refusal::WrongKind(Kind::PowerPoint).of(at, edits.len()));
            };
            if *slide == 0 || *slide as usize > self.slides.len() {
                let why = Refusal::NoSlide { slide: *slide, slides: self.slides.len() };
                return Err(why.of(at, edits.len()));
            }
            numbers.push(*slide);
        }
        let wanted = wanted(edits, &|edit| match edit {
            Edit::SlideWords { old, new, .. } => Ok(Wanted { old, new, suggest: None }),
            _ => Err(Refusal::WrongKind(Kind::PowerPoint)),
        })?;
        change_words(
            &self.stories,
            Dialect::Slide,
            &wanted,
            &|edit, place| matches!(place, Place::Slide { slide, notes: false, .. } if Some(slide) == numbers.get(edit)),
        )
    }
}

fn read_slide(file: &File, part: String, slide: u32, notes: bool) -> Result<(Story, Slide), Refusal> {
    let text = file.package.text(&part)?;
    let mut reader = Reader::new(&part, &text)?;
    let mut paragraphs: Vec<Paragraph> = Vec::new();
    let (mut hidden, mut prefix) = (false, String::new());
    let mut run = Run::default();
    // Elements that make all words in them unchangeable, with their depth.
    let mut barriers: Vec<(usize, &'static str)> = Vec::new();
    // Where a shape began that is a title: its depth, and the first of its paragraphs.
    let (mut shape, mut is_title) = ((0, 0), false);
    let mut title = None;
    while let Some(event) = reader.next()? {
        let depth = reader.depth();
        let tag = match event {
            Event::Start(tag) => tag,
            Event::End(space, name, _) => {
                if barriers.last().is_some_and(|(open, _)| *open > depth) {
                    barriers.pop();
                }
                if (space, name) == (Space::Slide, "sp") && shape.0 == depth + 1 {
                    if is_title && title.is_none() {
                        let words = paragraphs.iter().skip(shape.1).map(Paragraph::words);
                        let words: Vec<String> = words.filter(|words| !words.trim().is_empty()).collect();
                        title = Some(words.join(" ")).filter(|words| !words.is_empty());
                    }
                    is_title = false;
                }
                continue;
            }
            Event::Text(_) | Event::Aside(_) => continue,
        };
        let barrier = barriers.last().map(|(_, what)| *what);
        let mut add = |words: &str, at, barrier| {
            file.package.room.take_one::<Segment>(words.len())?;
            let segment = Segment { words: words.to_owned(), at, barrier, home: 0, run: run.clone() };
            if let Some(paragraph) = paragraphs.last_mut() {
                paragraph.segments.push(segment);
            }
            Ok::<_, Refusal>(())
        };
        match (tag.space, tag.name) {
            (Space::Slide, "sld") => hidden = !tag.yes("show", true),
            (Space::Slide, "sp") => (shape, is_title) = ((depth, paragraphs.len()), false),
            (Space::Slide, "ph") => {
                is_title |= matches!(tag.get("type").as_deref(), Some("title" | "ctrTitle"));
            }
            (Space::Mixed, "AlternateContent") => barriers.push((depth, "a drawing")),
            (Space::Mixed, "Fallback") => {
                reader.skip()?;
            }
            (Space::Drawing, "p") => {
                file.package.room.take_one::<Paragraph>(0)?;
                let paragraph = u32::try_from(paragraphs.len() + 1).unwrap_or(u32::MAX);
                let place = Place::Slide { slide, notes, paragraph };
                paragraphs.push(Paragraph { place, segments: Vec::new(), level: None, table: None });
            }
            (Space::Drawing, "r") => run = Run { open: tag.at.clone(), ..Run::default() },
            (Space::Drawing, "fld") => barriers.push((depth, "a field")),
            (Space::Drawing, "br") => add("\n", tag.at.clone(), barrier.or(Some("a line break")))?,
            (Space::Drawing, "t") => {
                if prefix.is_empty() {
                    prefix = tag.prefix.to_owned();
                } else if prefix != tag.prefix {
                    return Err(reader.broken("it gives the names of drawings two prefixes"));
                }
                let (words, end) = reader.words()?;
                add(&words, tag.at.start..end.end, barrier)?;
            }
            _ => {}
        }
    }
    drop(reader);
    Ok((Story { part, text, paragraphs, prefix, last_id: 0 }, Slide { title, hidden }))
}
