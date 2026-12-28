//! How a text is cut into words for the index, and what someone looks for with theirs.

use std::collections::BTreeSet;
use std::iter::once;
use std::mem::take;

use factkeep_app::plain;
use unicode_normalization::UnicodeNormalization as _;
use unicode_normalization::char::is_combining_mark;

/// Stands between two rows. It means nothing in Unicode, so nobody can look for it.
const END_OF_ROW: &str = "\u{e000} ";

/// The words of a text with a space between them, as the index keeps them.
pub(crate) fn cut(text: &str) -> String {
    let words = read(text).words;
    let mut kept = String::with_capacity(text.len());
    let mut before: Option<&Word> = None;
    for word in &words {
        if before.is_some() {
            kept.push(' ');
        }
        // The last sign of a sentence and the first of the next are no word.
        if matches!((before, word), (Some(Word::Row(_)), Word::Row(_))) {
            kept.push_str(END_OF_ROW);
        }
        let (Word::Start(signs) | Word::Row(signs)) = word;
        kept.push_str(signs);
        before = Some(word);
    }
    kept
}

/// The same letters for all ways to write them: without accents, capitals and widths.
fn folded(text: &str) -> String {
    let is_accent = |sign: &char| ('\u{300}'..='\u{36f}').contains(sign);
    // The other marks go back to their letters, such as the strokes that make another letter in Japanese.
    let bare: String = text.nfkd().filter(|sign| !is_accent(sign) && !is_unseen(*sign)).nfc().collect();
    plain(&bare).replace('ß', "ss").replace('ς', "σ")
}

/// What stands in a word and is not seen: where it may break, how its letters join, and which shape a sign has.
fn is_unseen(sign: char) -> bool {
    matches!(sign, '\u{ad}' | '\u{200c}' | '\u{200d}' | '\u{2060}' | '\u{feff}')
        || matches!(sign, '\u{fe00}'..='\u{fe0f}' | '\u{e0100}'..='\u{e01ef}')
}

/// Whether this is a sign of Chinese or Japanese. They have no spaces between their words.
fn is_in_a_row(sign: char) -> bool {
    matches!(sign, '\u{3005}'..='\u{3007}' | '\u{3041}'..='\u{3096}' | '\u{309d}'..='\u{309f}')
        || matches!(sign, '\u{30a1}'..='\u{30fa}' | '\u{30fc}'..='\u{30ff}' | '\u{31f0}'..='\u{31ff}')
        || matches!(sign, '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' | '\u{f900}'..='\u{faff}')
        || matches!(sign, '\u{20000}'..='\u{3ffff}')
}

fn read(text: &str) -> Asked {
    let mut read = Asked::default();
    let (mut word, mut row) = (String::new(), String::new());
    // The space at the end ends the last word.
    for sign in folded(text).chars().chain(once(' ')) {
        let (is_mark, in_row) = (is_combining_mark(sign), is_in_a_row(sign));
        if is_mark && !(word.is_empty() && row.is_empty()) {
            let open = if row.is_empty() { &mut word } else { &mut row };
            open.push(sign);
            continue;
        }
        let in_word = !is_mark && !in_row && sign.is_alphanumeric();
        if !in_word && !word.is_empty() {
            read.words.push(Word::Start(take(&mut word)));
        }
        if !in_row && !row.is_empty() {
            read.words.push(Word::Row(take(&mut row)));
        }
        if in_word {
            word.push(sign);
        } else if in_row {
            if !row.is_empty() {
                row.push(' ');
            }
            row.push(sign);
        } else if !sign.is_whitespace() && !sign.is_control() && !is_mark {
            read.left_out.insert(sign);
        }
    }
    read
}

/// What someone looks for.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Asked {
    /// Each must be in a page.
    pub(crate) words: Vec<Word>,
    /// The signs that do not count.
    pub(crate) left_out: BTreeSet<char>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Word {
    /// Stands at the start of a word, or inside it if it is long enough.
    Start(String),
    /// Signs of Chinese or Japanese, which stand one after the other, with a space between them.
    Row(String),
}

impl Asked {
    /// Reads what someone typed.
    pub(crate) fn read(text: &str) -> Self {
        let Self { words, left_out } = read(text);
        let mut once = Vec::new();
        for word in words {
            if !once.contains(&word) {
                once.push(word);
            }
        }
        Self { words: once, left_out }
    }
}

impl Word {
    /// The question to the word search of SQLite. No word has a sign that means something there.
    pub(crate) fn question(&self) -> String {
        match self {
            Self::Start(word) => format!("\"{word}\"*"),
            Self::Row(signs) => format!("\"{signs}\""),
        }
    }

    /// Whether a text has it, if [`cut`] prepared the text.
    pub(crate) fn is_in(&self, text: &str) -> bool {
        let is_part = self.part().is_some();
        match self {
            Self::Start(word) => {
                text.split(' ').any(|one| one.starts_with(word) || is_part && one.contains(word))
            }
            Self::Row(signs) => format!(" {text} ").contains(&format!(" {signs} ")),
        }
    }

    /// What may also stand inside a word.
    pub(crate) fn part(&self) -> Option<&str> {
        match self {
            Self::Start(word) if word.chars().filter(|sign| !is_combining_mark(*sign)).count() >= 3 => {
                Some(word)
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
