//! Changing a text with old words and new words.

use std::ops::Range;

use crate::plain;

/// How many lines a refusal names.
const NAMED: usize = 3;

/// A part of the text: where it begins, and where it stood before the first edit if it is from there.
#[derive(Clone, Copy, Debug)]
struct Piece {
    at: usize,
    len: usize,
    was: Option<usize>,
}

/// A text after its edits.
#[derive(Debug)]
pub struct WordEdits {
    /// The text as it is now.
    pub text: String,
    /// Where the new words of each edit begin now.
    starts: Vec<usize>,
    /// The parts of the text, in their order.
    pieces: Vec<Piece>,
}

impl WordEdits {
    /// Puts one edit after the other on a text. The error has the number of the edit that does not fit.
    pub fn on(text: &str, edits: &[(&str, &str)]) -> Result<Self, (usize, String)> {
        let first = Piece { at: 0, len: text.len(), was: Some(0) };
        let mut done = Self { text: text.to_owned(), starts: Vec::new(), pieces: vec![first] };
        for (number, &(old, new)) in (1..).zip(edits) {
            let at = once(&done.text, old, new).map_err(|problem| (number, problem))?;
            done.replace(at, old, new);
        }
        Ok(done)
    }

    fn replace(&mut self, at: usize, old: &str, new: &str) {
        let end = at + old.len();
        let after = |place: usize| place - old.len() + new.len();
        self.text.replace_range(at..end, new);
        for start in &mut self.starts {
            *start = if *start >= end { after(*start) } else { (*start).min(at) };
        }
        self.starts.push(at);
        // The letters that both have at their ends did not change.
        let same = |(a, b): &(char, char)| a == b;
        let head: usize = old.chars().zip(new.chars()).take_while(same).map(|(c, _)| c.len_utf8()).sum();
        let (old, new) = (&old[head..], &new[head..]);
        let tail: usize =
            old.chars().rev().zip(new.chars().rev()).take_while(same).map(|(c, _)| c.len_utf8()).sum();
        let (at, end, added) = (at + head, end - tail, new.len() - tail);
        let mut pieces = Vec::with_capacity(self.pieces.len() + 2);
        let mut place = 0;
        let mut add = |len: usize, was: Option<usize>| {
            if len > 0 {
                pieces.push(Piece { at: place, len, was });
                place += len;
            }
        };
        let mut is_in = false;
        for piece in &self.pieces {
            let stop = piece.at + piece.len;
            add(stop.min(at).saturating_sub(piece.at), piece.was);
            if !is_in && stop >= at {
                add(added, None);
                is_in = true;
            }
            let from = piece.at.max(end);
            add(stop.saturating_sub(from), piece.was.map(|was| was + (from - piece.at.min(from))));
        }
        if !is_in {
            add(added, None);
        }
        self.pieces = pieces;
    }

    /// Where a part of the new text stood before all edits, if nothing in it is new.
    #[must_use]
    pub fn was(&self, part: &Range<usize>) -> Option<Range<usize>> {
        let last = self.pieces.partition_point(|piece| piece.at <= part.start).checked_sub(1)?;
        let piece = self.pieces[last];
        let was = piece.was? + (part.start - piece.at);
        (part.end <= piece.at + piece.len).then(|| was..was + part.len())
    }

    /// The line in the text as it is now where the new words of each edit begin, from 1.
    pub fn lines(&self) -> impl Iterator<Item = usize> {
        self.starts.iter().map(|start| line(&self.text, *start))
    }
}

/// The only place where these words stand, or why they cannot be changed.
pub fn once(text: &str, old: &str, new: &str) -> Result<usize, String> {
    if old.is_empty() {
        return Err("it has no old words: give those that stand there. Nothing was written".into());
    }
    if old == new {
        return Err(
            "the old words and the new ones are the same: leave this edit out. Nothing was written".into()
        );
    }
    let Some(first) = text.find(old) else {
        let hint = nearly(text, old).map_or_else(
            || {
                "Read the page again. Copy the words as they stand there after the edits before this one"
                    .into()
            },
            |(line, how)| {
                format!("They stand in line {line} with other {how}: copy them exactly as they are there")
            },
        );
        return Err(format!("the old words are not there, so nothing was written. {hint}"));
    };
    let next = |from: usize| {
        // Places that overlap count too, so this goes on one letter later.
        let from = from + text[from..].chars().next().map_or(1, char::len_utf8);
        text[from..].find(old).map(|found| from + found)
    };
    let places: Vec<usize> =
        std::iter::successors(Some(first), |&place| next(place)).take(NAMED + 1).collect();
    if places.len() == 1 {
        return Ok(first);
    }
    let mut lines: Vec<usize> = places.iter().take(NAMED).map(|&place| line(text, place)).collect();
    lines.dedup();
    let named: Vec<String> = lines.iter().map(ToString::to_string).collect();
    let named = match (named.as_slice(), places.len() > NAMED) {
        ([one], _) => format!("line {one}"),
        (some, true) => format!("lines {} and others", some.join(", ")),
        ([some @ .., last], false) => format!("lines {} and {last}", some.join(", ")),
        ([], _) => String::new(),
    };
    Err(format!(
        "the old words stand there more than once, in {named}: nothing was written. Give more of the words around \
         the right place, in the old words and in the new ones"
    ))
}

/// The line of words that are there but not byte for byte, and how they differ.
pub fn nearly(text: &str, old: &str) -> Option<(usize, &'static str)> {
    let spaces = among(text, old).map(|line| (line, "spaces or line ends"));
    // An accent can be a part of its letter or a mark after it, and both look the same.
    spaces.or_else(|| among(&plain(text), &plain(old)).map(|line| (line, "accents or capitals")))
}

/// The line of these words, whatever spaces and line ends are between them.
fn among(text: &str, old: &str) -> Option<usize> {
    let words: Vec<&str> = old.split_whitespace().collect();
    if words.is_empty() {
        return None;
    }
    let mut plain = String::with_capacity(text.len());
    let mut lines = Vec::new();
    for (number, line) in (1..).zip(text.split('\n')) {
        for word in line.split_whitespace() {
            lines.push((plain.len(), number));
            plain.push_str(word);
            plain.push(' ');
        }
    }
    let found = plain.find(&words.join(" "))?;
    let before = lines.partition_point(|(start, _)| *start <= found);
    lines.get(before.checked_sub(1)?).map(|(_, line)| *line)
}

fn line(text: &str, place: usize) -> usize {
    1 + text.as_bytes()[..place].iter().filter(|byte| **byte == b'\n').count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editing::written::Dice;

    /// Every letter of the first text is another one, so each letter says where it stood.
    #[test]
    fn every_part_knows_where_it_stood() {
        let mut dice = Dice(7);
        for _ in 0..3_000 {
            let mut fresh = (0x4e00..).filter_map(char::from_u32);
            let first: Vec<char> = fresh.by_ref().take(12).collect();
            let text: String = first.iter().collect();
            let (mut now, mut edits) = (first.clone(), Vec::new());
            for _ in 0..dice.below(5) {
                if now.is_empty() {
                    break;
                }
                let start = dice.below(now.len());
                let end = start + 1 + dice.below(now.len() - start);
                let old: String = now[start..end].iter().collect();
                let mut new: Vec<char> = fresh.by_ref().take(dice.below(4)).collect();
                // Often the new words keep one of the old ones at an end.
                match dice.below(3) {
                    0 => new.insert(0, now[start]),
                    1 => new.push(now[end - 1]),
                    _ => {}
                }
                edits.push((old, new.iter().collect::<String>()));
                if edits.last().is_some_and(|(old, new)| old == new) {
                    edits.pop();
                    continue;
                }
                now.splice(start..end, new);
            }
            let pairs: Vec<(&str, &str)> =
                edits.iter().map(|(old, new)| (old.as_str(), new.as_str())).collect();
            let done = WordEdits::on(&text, &pairs).unwrap();
            assert_eq!(done.text, now.iter().collect::<String>());
            assert_eq!(done.pieces.iter().map(|piece| piece.len).sum::<usize>(), done.text.len());
            for (place, letter) in done.text.char_indices() {
                let was = done.was(&(place..place + letter.len_utf8()));
                let stood = text.find(letter).map(|at| at..at + letter.len_utf8());
                assert_eq!(was, stood, "{text} {edits:?} {letter}");
            }
        }
    }

    #[test]
    fn words_nearly_there_are_named_by_their_line() {
        assert_eq!(nearly("a\r\nb  c\r\nd", "b c\nd"), Some((2, "spaces or line ends")));
        assert_eq!(nearly("a\nbc d", "C d"), Some((2, "accents or capitals")));
        assert_eq!(nearly("a b", "b a"), None);
        assert_eq!(nearly("a b", " \n"), None);
        assert_eq!(once("éé", "é", "e").unwrap_err().matches("line 1").count(), 1);
    }
}
