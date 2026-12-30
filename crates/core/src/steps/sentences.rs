//! The sentences of a page that can be steps. Code, live parts, questions and quotations are none.

use std::ops::Range;

use crate::editing::{Item, Kind, Line, Part, Says, in_brackets, parts};
use crate::plain::obeyed;

/// Parts of a page that the app fills by itself or that ask something, and that say nothing about how work is done.
const NOT_WORDS: &[&str] = &["[!live]", "[!question]"];

/// How the mark of a box begins.
const MARK: &str = "[!";

/// Words of a page on one line, with what they link to.
#[derive(Clone, Debug, Default)]
pub(super) struct Sentence {
    /// The words, as a reader sees them.
    pub says: String,
    /// Where the words of each link stand in it, and how the link is written.
    pub links: Vec<(Range<usize>, String)>,
    /// Whether something in it is no words, such as code in a block or a table.
    pub lacks: bool,
}

/// The words of a page: the items of its numbered lists, and all other lines. Both without headings.
#[derive(Default)]
pub(super) struct Words {
    pub numbered: Vec<Sentence>,
    pub others: Vec<Sentence>,
}

impl Words {
    pub fn of(text: &str) -> Self {
        let mut words = Self::default();
        words.look(&parts(text));
        words.numbered.retain(|one| !one.says.is_empty());
        words.others.retain(|one| !one.says.is_empty());
        words
    }

    fn look(&mut self, parts: &[Part]) {
        for part in parts {
            match &part.kind {
                Kind::Paragraph(line) => self.others.push(Sentence::of(line).without_mark()),
                // What stands below an item belongs to its words.
                Kind::List(Some(_), items) => self.numbered.extend(items.iter().map(Sentence::of_item)),
                Kind::List(None, items) => items.iter().for_each(|item| self.look(&item.parts)),
                // A box is a quotation with a mark. Words that are only quoted are someone else's.
                Kind::Quote(parts) if box_of(parts).is_some_and(is_words) => self.look(parts),
                _ => {}
            }
        }
    }
}

/// The first words of a box, such as `[!note]`. The editor keeps the mark apart from them, but not one that has words right
/// behind it.
fn box_of(parts: &[Part]) -> Option<&str> {
    let Kind::Paragraph(line) = &parts.first()?.kind else { return None };
    match &line.words.first()?.says {
        Says::AsIs(text) | Says::Text(text) => Some(text.trim_start()).filter(|text| text.starts_with(MARK)),
        _ => None,
    }
}

fn is_words(starts: &str) -> bool {
    !NOT_WORDS.iter().any(|not| starts.starts_with(not))
}

impl Sentence {
    pub fn of(line: &Line) -> Self {
        let mut made = Self::default();
        made.add(line);
        made.trimmed()
    }

    pub fn of_item(item: &Item) -> Self {
        let mut made = Self::default();
        made.add_parts(&item.parts);
        made.trimmed()
    }

    fn add_parts(&mut self, parts: &[Part]) {
        for part in parts {
            self.gap();
            match &part.kind {
                Kind::Paragraph(line) | Kind::Heading(_, line) => self.add(line),
                Kind::List(_, items) => items.iter().for_each(|item| self.add_parts(&item.parts)),
                Kind::Quote(parts) if box_of(parts).is_none_or(is_words) => self.add_parts(parts),
                Kind::Rule => {}
                _ => self.lacks = true,
            }
        }
    }

    fn add(&mut self, line: &Line) {
        for word in &line.words {
            match (&word.says, &word.look.link) {
                (Says::Text(text) | Says::Code(text), Some((to, _))) => self.link(text, to),
                (Says::Text(text), None) => self.add_text(text),
                (Says::Code(text), None) => self.push(text),
                (Says::Wrap | Says::Break, _) => self.gap(),
                // The mark of a box is for the app, and nobody misses it.
                (Says::AsIs(mark), _) if mark.starts_with(MARK) => {}
                (Says::AsIs(_), _) => self.lacks = true,
            }
        }
    }

    /// Text in which a link can stand as `[[Name|words]]`.
    fn add_text(&mut self, text: &str) {
        let mut from = 0;
        for inner in in_brackets(text) {
            // `inner` is a part of `text`, and this is where it begins.
            let at = inner.as_ptr() as usize - text.as_ptr() as usize;
            self.push(&text[from..at - 2]);
            self.link(inner.split_once('|').map_or(inner, |(_, words)| words), &format!("[[{inner}]]"));
            from = at + inner.len() + 2;
        }
        self.push(&text[from..]);
    }

    fn link(&mut self, words: &str, to: &str) {
        let from = self.says.len();
        self.push(words);
        match self.links.last_mut() {
            // One link of which a word is bold comes in several parts.
            Some((at, last)) if at.end == from && last == to => at.end = self.says.len(),
            _ => self.links.push((from..self.says.len(), to.to_owned())),
        }
    }

    fn push(&mut self, text: &str) {
        for letter in text.chars() {
            if letter.is_whitespace() {
                self.gap();
            } else if obeyed(letter) {
                self.says.extend(letter.escape_unicode());
            } else {
                self.says.push(letter);
            }
        }
    }

    fn gap(&mut self) {
        if !self.says.is_empty() && !self.says.ends_with(' ') {
            self.says.push(' ');
        }
    }

    fn trimmed(mut self) -> Self {
        self.says.truncate(self.says.trim_end().len());
        let end = self.says.len();
        self.links.iter_mut().for_each(|(at, _)| *at = at.start.min(end)..at.end.min(end));
        self
    }

    /// The words between two places, with their links.
    pub fn part(&self, at: Range<usize>) -> Self {
        let says = self.says[at.clone()].trim_start();
        let from = at.end - says.len();
        // The links stand in the order of the words.
        let first = self.links.partition_point(|(link, _)| link.start < from);
        let links = self.links[first..].iter().take_while(|(link, _)| link.end <= at.end);
        let links = links.map(|(link, to)| (link.start - from..link.end - from, to.clone())).collect();
        Self { says: says.to_owned(), links, lacks: self.lacks }.trimmed()
    }

    /// Without the mark of a box, such as `[!note]- `.
    fn without_mark(self) -> Self {
        match self.says.find(']').filter(|_| self.says.starts_with(MARK)) {
            Some(end) => {
                let rest = self.says[end + 1..].trim_start_matches(['-', '+']);
                self.part(self.says.len() - rest.len()..self.says.len())
            }
            None => self,
        }
    }

    /// Each sentence by itself. A point in the words of a link ends none.
    pub fn split(&self) -> Vec<Self> {
        let mut made = Vec::new();
        let mut from = 0;
        for (at, _) in self.says.match_indices(' ') {
            let ends = self.says[..at].ends_with(['.', '!', '?']);
            let link = self.links.partition_point(|(link, _)| link.end <= at);
            if ends && !self.links.get(link).is_some_and(|(link, _)| link.contains(&at)) {
                made.push(self.part(from..at));
                from = at;
            }
        }
        made.push(self.part(from..self.says.len()));
        made.retain(|one| !one.says.is_empty());
        made
    }

    /// The words outside of links, each at its place. So the title of a page is not taken for a name or for a yes.
    pub fn outside(&self) -> String {
        let mut words = self.says.clone();
        for (at, _) in &self.links {
            words.replace_range(at.clone(), &" ".repeat(at.len()));
        }
        words
    }
}
