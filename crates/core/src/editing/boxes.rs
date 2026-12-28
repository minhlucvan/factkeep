//! A box, or a part that opens, as Obsidian and others write one: a quotation that begins with `[!note]`. Here it stays a
//! quotation. Only its mark is kept apart from the words, so that nobody writes it in another way.

use factkeep_contract::Color;

use super::{Kind, Line, Look, Part, Says, Word};

/// Whether a box can be closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fold {
    /// It is always open.
    No,
    /// It is open, and can be closed.
    Open,
    /// It is closed. Whoever is asked for a yes sees it open.
    Closed,
}

/// A quotation that is a box.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Boxed {
    /// What stands between the brackets, as it is written, such as `note`.
    pub word: String,
    /// Whether it can be closed.
    pub fold: Fold,
    /// The words behind the mark, on the same line.
    pub title: Vec<Word>,
    /// What stands between the title and the words right below it: a wrap, or a new line that a reader sees. `None` if
    /// there are no such words, or an empty line before them.
    pub next: Option<Says>,
    /// What is inside.
    pub parts: Vec<Part>,
}

/// The mark at the beginning of a text, if there is one with nothing or a space behind it.
fn mark(text: &str) -> Option<&str> {
    let word = text.strip_prefix("[!")?;
    let end = word.find(['[', ']', '\\', '\n', '\r'])?;
    let behind = word[end..].strip_prefix(']').filter(|_| !word[..end].trim().is_empty())?;
    let behind = behind.strip_prefix(['+', '-']).unwrap_or(behind);
    behind.chars().next().is_none_or(char::is_whitespace).then(|| &text[..text.len() - behind.len()])
}

/// Whether a word is kept as the mark of a box.
fn is_mark(word: &Word) -> bool {
    matches!(&word.says, Says::AsIs(text) if mark(text) == Some(text))
}

/// The mark that these words begin with.
pub(super) fn sign_of(words: &[Word]) -> Option<&str> {
    match words.first() {
        Some(word @ Word { says: Says::AsIs(text), .. }) if is_mark(word) => Some(text),
        _ => None,
    }
}

/// Keeps the mark of a box apart from its words, if the quotation that begins at `start` is one.
pub(super) fn mark_apart(text: &str, start: usize, parts: &mut [Part]) {
    let Some(Part { kind: Kind::Paragraph(line), .. }) = parts.first_mut() else { return };
    let Some(Word { says: Says::Text(first), look }) = line.words.first() else { return };
    // As it is written: `\[!note]` is no mark, and neither is one below an empty line.
    let Some(mark) = text.get(line.at.start..).and_then(mark) else { return };
    let is_first = text.get(start..line.at.start).is_some_and(|before| !before.contains('\n'));
    let Some(rest) = first.strip_prefix(mark).filter(|_| is_first && *look == Look::default()) else {
        return;
    };
    let rest = (!rest.is_empty()).then(|| Word { says: Says::Text(rest.to_owned()), look: Look::default() });
    let mark = Word { says: Says::AsIs(mark.to_owned()), look: Look::default() };
    line.words.splice(..1, [mark].into_iter().chain(rest));
}

/// These words, with the mark of a box as the words that it is anywhere but at the beginning of one.
pub(super) fn unmarked(mut words: Vec<Word>) -> Vec<Word> {
    for word in words.iter_mut().filter(|word| is_mark(word)) {
        if let Says::AsIs(text) = &word.says {
            word.says = Says::Text(text.clone());
        }
    }
    words
}

/// Whether a quotation with these parts reads as a box.
pub(super) fn is_box(parts: &[Part]) -> bool {
    let Some(Part { kind: Kind::Paragraph(Line { words, .. }), .. }) = parts.first() else { return false };
    let is_apart = match words.get(1).map(|word| &word.says) {
        None | Some(Says::Wrap | Says::Break) => true,
        Some(Says::Text(text)) => text.starts_with(char::is_whitespace),
        Some(_) => false,
    };
    words.first().is_some_and(|word| is_mark(word) && word.look == Look::default()) && is_apart
}

/// The parts of a quotation as a box, if they are one. [`Boxed::parts`] gives them back.
#[must_use]
pub fn boxed(parts: &[Part]) -> Option<Boxed> {
    let (Part { kind: Kind::Paragraph(line), .. }, below) = parts.split_first().filter(|_| is_box(parts))?
    else {
        return None;
    };
    let Says::AsIs(mark) = &line.words[0].says else { return None };
    let (word, fold) = mark.strip_prefix("[!")?.rsplit_once(']')?;
    let fold = match fold {
        "+" => Fold::Open,
        "-" => Fold::Closed,
        _ => Fold::No,
    };
    let words = &line.words[1..];
    let end = words.iter().position(|word| matches!(word.says, Says::Wrap | Says::Break));
    let (title, rest) = words.split_at(end.unwrap_or(words.len()));
    let mut title = title.to_vec();
    if let Some(Word { says: Says::Text(text), .. }) = title.first_mut() {
        *text = text.trim_start().to_owned();
    }
    title.retain(|word| !matches!(&word.says, Says::Text(text) if text.is_empty()));
    let first = rest.split_first().map(|(next, words)| {
        let words = Line { at: 0..0, words: words.to_vec() };
        (next.says.clone(), Part { at: 0..0, kind: Kind::Paragraph(words) })
    });
    let (next, first) = first.unzip();
    Some(Boxed {
        word: word.to_owned(),
        fold,
        title,
        next,
        parts: first.into_iter().chain(below.iter().cloned()).collect(),
    })
}

impl Boxed {
    /// The parts of the quotation that this box is in the page. `None` if its word cannot stand there.
    #[must_use]
    pub fn parts(self) -> Option<Vec<Part>> {
        let fold = match self.fold {
            Fold::No => "",
            Fold::Open => "+",
            Fold::Closed => "-",
        };
        let sign = format!("[!{}]{fold}", self.word);
        mark(&sign).filter(|whole| *whole == sign)?;
        let plain = |says| Word { says, look: Look::default() };
        let mut words = vec![plain(Says::AsIs(sign))];
        if !self.title.is_empty() {
            words.push(plain(Says::Text(" ".into())));
            words.extend(self.title);
        }
        let mut parts = self.parts;
        if let (Some(next), Some(Part { kind: Kind::Paragraph(line), .. })) = (self.next, parts.first()) {
            words.push(plain(next));
            words.extend(line.words.iter().cloned());
            parts.remove(0);
        }
        // A space and the words behind it are one, as a reader gives them.
        let words = super::read::tidy(words);
        parts.insert(0, Part { at: 0..0, kind: Kind::Paragraph(Line { at: 0..0, words }) });
        Some(parts)
    }
}

/// The colour of a box with this word. The app writes the first word of each. A word that nobody here knows is blue, as a
/// note is. A colour that stands behind a `|` goes before that of the word.
#[must_use]
pub fn tone(word: &str) -> Color {
    let own = |said: &str| Color::ALL.into_iter().find(|color| color.word() == said.trim());
    if let Some(color) = word.split('|').skip(1).find_map(own) {
        return color;
    }
    let word = word.split('|').next().unwrap_or(word).trim().to_lowercase();
    match word.as_str() {
        "tip" | "hint" | "important" => Color::Teal,
        "success" | "check" | "done" => Color::Green,
        "question" | "help" | "faq" => Color::Yellow,
        "warning" | "caution" | "attention" => Color::Orange,
        "danger" | "error" | "bug" | "failure" | "fail" | "missing" => Color::Red,
        "example" => Color::Pink,
        "quote" | "cite" => Color::Grey,
        _ => Color::Blue,
    }
}
