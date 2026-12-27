use std::iter::Peekable;
use std::ops::Range;

use pulldown_cmark::{Alignment, CodeBlockKind, Event, LinkType, Tag, TagEnd};

use super::boxes::mark_apart;
use super::{Item, Kind, Line, Look, Part, Row, Says, Side, Word};
use crate::artifact::parser;

/// How many quotations and lists can stand in each other. What goes deeper is shown as it is written.
const DEEPEST: usize = 12;
const BLANK: [char; 4] = [' ', '\t', '\r', '\n'];

/// Reads a page into its parts, in order. What stands between two parts is empty.
pub fn parts(text: &str) -> Vec<Part> {
    let front = front(text).map(|at| Part { kind: Kind::Front(text[at.clone()].to_owned()), at });
    let from = front.as_ref().map_or_else(|| mark(text), |front| front.at.end);
    let events =
        parser(&text[from..]).into_offset_iter().map(|(event, at)| (event, at.start + from..at.end + from));
    let events: Box<dyn Iterator<Item = (Event<'_>, Range<usize>)>> = Box::new(events);
    let mut reader = Reader { text, events: events.peekable(), odd: false };
    let mut found: Vec<Part> = front.into_iter().collect();
    let mut end = from;
    while let Some((_, at)) = reader.events.peek() {
        let outer = at.clone();
        reader.odd = false;
        let part = reader.part(0);
        // An address that links refer to is no event. It must not go missing.
        unread(text, end..outer.start, &mut found);
        let Some(mut part) = part else { continue };
        part.at.end = part.at.start + text[part.at.clone()].trim_end_matches(BLANK).len();
        end = part.at.end;
        if reader.odd {
            part.kind = Kind::AsIs(text[part.at.clone()].to_owned());
        }
        found.push(part);
    }
    unread(text, end..text.len(), &mut found);
    found
}

fn unread(text: &str, gap: Range<usize>, found: &mut Vec<Part>) {
    let Some(between) = text.get(gap.clone()) else { return };
    let mut at = gap.start;
    let mut open: Option<Range<usize>> = None;
    for line in between.split_inclusive('\n') {
        let start = at + line.len() - line.trim_start_matches(BLANK).len();
        let end = at + line.trim_end_matches(BLANK).len();
        at += line.len();
        open = match open {
            // An empty line ends it.
            Some(whole) if start >= end => {
                found.push(Part { at: whole.clone(), kind: Kind::AsIs(text[whole].to_owned()) });
                None
            }
            None if start >= end => None,
            whole => Some(whole.map_or(start, |whole| whole.start)..end),
        };
    }
    found.extend(open.map(|whole| Part { at: whole.clone(), kind: Kind::AsIs(text[whole].to_owned()) }));
}

/// The length of a byte order mark.
fn mark(text: &str) -> usize {
    text.len() - text.strip_prefix('\u{feff}').unwrap_or(text).len()
}

/// Where the fields above the text are, with the lines around them.
pub(crate) fn front(text: &str) -> Option<Range<usize>> {
    let start = mark(text);
    let mut lines = text[start..].split_inclusive('\n');
    let first = lines.next()?;
    if first.trim_end() != "---" || !first.ends_with('\n') {
        return None;
    }
    let mut end = start + first.len();
    for line in lines {
        if line.trim_end() == "---" {
            return Some(start..end + line.trim_end().len());
        }
        end += line.len();
    }
    None
}

struct Reader<'a> {
    text: &'a str,
    events: Peekable<Box<dyn Iterator<Item = (Event<'a>, Range<usize>)> + 'a>>,
    /// Whether the part being read holds something that would go missing.
    odd: bool,
}

impl<'a> Reader<'a> {
    fn part(&mut self, depth: usize) -> Option<Part> {
        let (event, at) = self.events.peek()?.clone();
        let Event::Start(tag) = event else {
            if matches!(event, Event::Rule) {
                self.events.next();
                return Some(Part { at, kind: Kind::Rule });
            }
            // The words of an item in a list without empty lines have no paragraph around them.
            let line = self.line();
            return Some(Part { at: line.at.clone(), kind: Kind::Paragraph(line) });
        };
        if is_inline(&tag) {
            let line = self.line();
            return Some(Part { at: line.at.clone(), kind: Kind::Paragraph(line) });
        }
        self.events.next();
        let kind = match tag {
            Tag::Paragraph => {
                let line = self.line();
                self.events.next();
                Kind::Paragraph(line)
            }
            Tag::Heading { level, .. } => {
                let line = self.line();
                self.events.next();
                Kind::Heading(level as u8, line)
            }
            Tag::BlockQuote(_) if depth < DEEPEST => {
                let mut parts = self.inside(&at, at.start, depth);
                mark_apart(self.text, at.start, &mut parts);
                Kind::Quote(parts)
            }
            Tag::List(first) if depth < DEEPEST => Kind::List(first, self.items(depth)),
            Tag::CodeBlock(kind) => {
                let name = match kind {
                    CodeBlockKind::Fenced(name) => name.into_string(),
                    CodeBlockKind::Indented => String::new(),
                };
                let mut code = String::new();
                while let Some((Event::Text(text), _)) = self.events.next() {
                    code.push_str(&text);
                }
                if code.ends_with('\n') {
                    code.pop();
                }
                Kind::Code(name, code)
            }
            Tag::Table(sides) => self.table(&sides),
            _ => {
                self.skip();
                self.odd |= depth > 0;
                Kind::AsIs(self.text[at.clone()].trim_end_matches(BLANK).to_owned())
            }
        };
        // The parser counts an address behind a list to the list.
        let at = match &kind {
            Kind::List(_, items) => match (items.first(), items.last()) {
                (Some(first), Some(last)) => first.at.start..last.at.end,
                _ => at,
            },
            _ => at,
        };
        Some(Part { at, kind })
    }

    /// The parts of a quotation or an item, up to its end.
    fn inside(&mut self, whole: &Range<usize>, from: usize, depth: usize) -> Vec<Part> {
        let mut parts: Vec<Part> = Vec::new();
        let mut end = from;
        while let Some((event, at)) = self.events.peek() {
            if matches!(event, Event::End(_)) {
                break;
            }
            let start = at.start;
            let Some(part) = self.part(depth + 1) else { break };
            self.nothing_lost(end..part.at.start.min(start));
            end = part.at.end.max(start);
            parts.push(part);
        }
        self.events.next();
        self.nothing_lost(end..whole.end);
        parts
    }

    fn nothing_lost(&mut self, gap: Range<usize>) {
        let between = self.text.get(gap).unwrap_or_default();
        self.odd |= between.contains(|c: char| c != '>' && !BLANK.contains(&c));
    }

    fn items(&mut self, depth: usize) -> Vec<Item> {
        let mut items = Vec::new();
        while let Some((Event::Start(Tag::Item), at)) = self.events.next() {
            // Far in, the parser counts some of the spaces before an item to it.
            let at = at.start + lead(&self.text[at.clone()])..at.end;
            let sign = self.text[at.clone()].trim_start_matches(|c: char| c.is_ascii_digit());
            let mut from = at.end - sign.len() + 1;
            let mut done = None;
            // In a list with empty lines the box stands inside the first paragraph.
            if let Some((Event::TaskListMarker(ticked), place)) = self.events.peek() {
                (done, from) = (Some(*ticked), place.end);
                self.events.next();
            } else if let Some(place) = self.text.get(from..at.end).and_then(ticked) {
                done = Some(place.1);
                from += place.0;
            }
            let mut parts = self.inside(&at, from, depth);
            if done.is_none() {
                parts.retain(|part| !matches!(&part.kind, Kind::Paragraph(line) if line.words.is_empty()));
            }
            let end = at.start + self.text[at.clone()].trim_end_matches(BLANK).len();
            items.push(Item { at: at.start..end, done, parts });
        }
        items
    }

    fn table(&mut self, sides: &[Alignment]) -> Kind {
        let sides = sides.iter().map(|side| match side {
            Alignment::None => Side::Unsaid,
            Alignment::Left => Side::Left,
            Alignment::Center => Side::Middle,
            Alignment::Right => Side::Right,
        });
        let mut rows: Vec<Row> = Vec::new();
        let mut end = 0;
        while let Some((event, at)) = self.events.next() {
            match event {
                Event::Start(Tag::TableHead | Tag::TableRow) => rows.push(Row { at, cells: Vec::new() }),
                Event::Start(Tag::TableCell) => {
                    end = at.end;
                    let mut line = self.line();
                    if line.words.is_empty() {
                        line.at = at;
                    }
                    self.events.next();
                    rows.last_mut().into_iter().for_each(|row| row.cells.push(line.clone()));
                }
                // The parser drops cells beyond the last column, and nobody would see them.
                Event::End(TagEnd::TableRow) => {
                    let beyond = self.text.get(end..at.end).unwrap_or_default();
                    self.odd |= beyond.contains(|c: char| c != '|' && !BLANK.contains(&c));
                }
                Event::End(TagEnd::Table) => break,
                _ => {}
            }
        }
        Kind::Table(sides.collect(), rows)
    }

    /// Words, up to the next thing that is none.
    fn line(&mut self) -> Line {
        let mut line = Line::default();
        let mut looks = vec![Look::default()];
        // How many words there were when the last link began.
        let mut before = 0;
        while let Some((event, at)) = self.events.next_if(|(event, _)| goes_on(event)) {
            // The sign that makes the first letter mean itself is no event.
            let marked = line.at.is_empty() && self.text[..at.start].ends_with('\\');
            let at = at.start - usize::from(marked)..at.end;
            line.at = if line.at.is_empty() { at.clone() } else { line.at.start..line.at.end.max(at.end) };
            let look = looks.last().cloned().unwrap_or_default();
            let count = line.words.len();
            let mut say = |says| line.words.push(Word { says, look: look.clone() });
            match event {
                Event::Text(text) => say(Says::Text(text.into_string())),
                Event::Code(text) => say(Says::Code(text.into_string())),
                Event::SoftBreak => say(Says::Wrap),
                Event::HardBreak => say(Says::Break),
                Event::Start(Tag::Strong) => looks.push(Look { strong: true, ..look }),
                Event::Start(Tag::Emphasis) => looks.push(Look { emphasis: true, ..look }),
                Event::Start(Tag::Strikethrough) => looks.push(Look { struck: true, ..look }),
                Event::Start(Tag::Link { link_type, dest_url, title, .. }) if stands_alone(link_type) => {
                    before = count;
                    let to = if link_type == LinkType::Email {
                        format!("mailto:{dest_url}")
                    } else {
                        dest_url.into_string()
                    };
                    looks.push(Look { link: Some((to, title.into_string())), ..look });
                }
                // A link without words would stand nowhere.
                Event::End(TagEnd::Link) if count == before => {
                    looks.pop();
                    line.words
                        .push(Word { says: Says::AsIs(self.text[at].to_owned()), look: Look::default() });
                }
                Event::End(_) => {
                    looks.pop();
                }
                // The box of an item is read with the item.
                Event::TaskListMarker(_) => line.at = at.end..at.end,
                Event::Start(_) => {
                    self.skip();
                    say(Says::AsIs(self.text[at].to_owned()));
                }
                _ => say(Says::AsIs(self.text[at].to_owned())),
            }
        }
        line.words = tidy(line.words);
        line
    }

    /// Goes past the end of what just started.
    fn skip(&mut self) {
        let mut open = 1;
        while open > 0 {
            match self.events.next() {
                Some((Event::Start(_), _)) => open += 1,
                Some((Event::End(_), _)) => open -= 1,
                Some(_) => {}
                None => break,
            }
        }
    }
}

/// How many spaces a text begins with.
fn lead(text: &str) -> usize {
    text.len() - text.trim_start_matches([' ', '\t']).len()
}

/// Where a box to tick ends, and whether it is ticked, if the item begins with one.
fn ticked(item: &str) -> Option<(usize, bool)> {
    let rest = item.trim_start_matches([' ', '\t']);
    let done = match rest.get(..3)? {
        "[ ]" => false,
        "[x]" | "[X]" => true,
        _ => return None,
    };
    rest[3..].starts_with(BLANK).then_some((item.len() - rest.len() + 3, done))
}

/// A link that refers to an address elsewhere in the page is shown as it is written.
fn stands_alone(link: LinkType) -> bool {
    matches!(link, LinkType::Inline | LinkType::Autolink | LinkType::Email)
}

fn is_inline(tag: &Tag<'_>) -> bool {
    matches!(tag, Tag::Strong | Tag::Emphasis | Tag::Strikethrough | Tag::Link { .. } | Tag::Image { .. })
}

fn goes_on(event: &Event<'_>) -> bool {
    match event {
        Event::Start(tag) => is_inline(tag),
        Event::End(tag) => {
            matches!(
                tag,
                TagEnd::Strong | TagEnd::Emphasis | TagEnd::Strikethrough | TagEnd::Link | TagEnd::Image
            )
        }
        Event::Rule | Event::Html(_) => false,
        _ => true,
    }
}

/// The same words in one way only: spaces look like what is on both sides of them, words that look the same are one,
/// and nothing begins or ends with a space. Else the same line could be told in many ways.
pub(super) fn tidy(words: Vec<Word>) -> Vec<Word> {
    let mut cut: Vec<Word> = Vec::new();
    for word in words {
        let Says::Text(text) = &word.says else {
            cut.push(word);
            continue;
        };
        let text = text.replace(['\r', '\n'], " ");
        let mut rest = text.as_str();
        while let Some(first) = rest.chars().next() {
            let blank = first.is_whitespace();
            let end = rest.find(|c: char| c.is_whitespace() != blank).unwrap_or(rest.len());
            cut.push(Word { says: Says::Text(rest[..end].to_owned()), look: word.look.clone() });
            rest = &rest[end..];
        }
    }
    let is_blank = |word: &Word| match &word.says {
        Says::Text(text) => text.chars().all(char::is_whitespace),
        Says::Wrap | Says::Break => true,
        _ => false,
    };
    let looks: Vec<Look> = (0..cut.len())
        .map(|at| {
            if !is_blank(&cut[at]) {
                return cut[at].look.clone();
            }
            let before = cut[..at].iter().rev().find(|word| !is_blank(word));
            let after = cut[at..].iter().find(|word| !is_blank(word));
            let (Some(before), Some(after)) = (before, after) else { return Look::default() };
            let (one, two) = (&before.look, &after.look);
            Look {
                strong: one.strong && two.strong,
                emphasis: one.emphasis && two.emphasis,
                struck: one.struck && two.struck,
                link: one.link.clone().filter(|link| two.link.as_ref() == Some(link)),
            }
        })
        .collect();
    let mut tidy: Vec<Word> = Vec::new();
    for (word, look) in cut.into_iter().zip(looks) {
        match (tidy.last_mut(), word.says) {
            (Some(Word { says: Says::Text(text), look: same }), Says::Text(more)) if *same == look => {
                text.push_str(&more);
            }
            (_, says) => tidy.push(Word { says, look }),
        }
    }
    // Markdown takes away the spaces at both ends of a line of the file.
    let edge = |words: &[Word], at: usize| {
        matches!(words.get(at).map(|word| &word.says), None | Some(Says::Wrap | Says::Break))
    };
    for at in 0..tidy.len() {
        let (starts, ends) = (at == 0 || edge(&tidy, at - 1), edge(&tidy, at + 1));
        if let Says::Text(text) = &mut tidy[at].says {
            if starts {
                *text = text.trim_start_matches([' ', '\t']).to_owned();
            }
            if ends {
                *text = text.trim_end_matches([' ', '\t']).to_owned();
            }
        }
    }
    tidy.retain(|word| !matches!(&word.says, Says::Text(text) if text.is_empty()));
    while matches!(tidy.last(), Some(Word { says: Says::Wrap | Says::Break, .. })) {
        tidy.pop();
    }
    let first =
        tidy.iter().position(|word| !matches!(word.says, Says::Wrap | Says::Break)).unwrap_or(tidy.len());
    tidy.drain(..first);
    tidy
}
