//! The word that someone probably meant.

use crate::plain::plain;

/// A longer word is no slip of the hand.
const LONGEST: usize = 100;
/// The most letters that may be wrong.
const MOST_AWAY: usize = 2;

/// The nearest of these words: the same without capitals and accents, or at most two letters away and at most a third
/// of the word. Two letters that changed places count as one. Of two that are as near, the first is taken.
#[must_use]
pub fn nearest<'a>(word: &str, known: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let word: Vec<char> = plain(word).chars().take(LONGEST + 1).collect();
    if word.len() > LONGEST {
        return None;
    }
    let most = MOST_AWAY.min(word.len() / 3);
    let mut best = None;
    for one in known {
        let letters: Vec<char> = plain(one).chars().take(LONGEST + 1).collect();
        if letters.is_empty() || letters.len().abs_diff(word.len()) > most {
            continue;
        }
        let away = distance(&word, &letters);
        if away <= most && best.is_none_or(|(before, _)| away < before) {
            best = Some((away, one));
        }
    }
    best.map(|(_, one)| one)
}

/// How many letters have to be added, taken out, changed or swapped with their neighbour.
fn distance(one: &[char], two: &[char]) -> usize {
    let mut before: Vec<usize> = Vec::new();
    let mut above: Vec<usize> = (0..=two.len()).collect();
    for (row, letter) in one.iter().enumerate() {
        let mut line = vec![row + 1];
        for (at, other) in two.iter().enumerate() {
            let mut least =
                (above[at] + usize::from(letter != other)).min(above[at + 1] + 1).min(line[at] + 1);
            if row > 0 && at > 0 && *letter == two[at - 1] && one[row - 1] == *other {
                least = least.min(before[at - 1] + 1);
            }
            line.push(least);
        }
        before = std::mem::replace(&mut above, line);
    }
    above[two.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slip_finds_its_word() {
        let known = ["Open", "Done", "Waiting for Ana", "Größe", "đường", "Stock left"];
        for (word, wanted) in [
            ("Doen", Some("Done")),
            ("done", Some("Done")),
            ("Opne", Some("Open")),
            ("Waitng for Anna", Some("Waiting for Ana")),
            ("grosse", Some("Größe")),
            ("GRÖßE", Some("Größe")),
            ("duong", Some("đường")),
            ("stock-left", Some("Stock left")),
            ("Do", None),
            ("Xyne", None),
            ("Closed", None),
            ("", None),
        ] {
            assert_eq!(nearest(word, known), wanted, "{word}");
        }
        assert_eq!(nearest("cat", ["car", "cab"]), Some("car"), "the first of two");
        assert_eq!(nearest("tea", []), None);
        let long = "x".repeat(200_000);
        assert_eq!(nearest(&long, [&*format!("{long}y")]), None, "nobody misspells such a word");
    }
}
