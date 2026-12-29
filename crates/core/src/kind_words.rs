//! A kind of pages in the words of a person, such as "A customer has an address and a next visit."
//!
//! No agent reads it. It is a beginning that a person sees and changes right away, and it reads English only.

use factkeep_contract::FieldKind;

/// What a text says about a kind.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SaidKind {
    /// What people call one page of it.
    pub name: Option<String>,
    /// What each page has: its name, and what its values are.
    pub has: Vec<(String, FieldKind)>,
    /// What it does, each a sentence as it was written.
    pub does: Vec<String>,
}

/// Reads a kind. Nothing means that no sentence says what a page has.
#[must_use]
pub fn kind_in_words(text: &str) -> Option<SaidKind> {
    let mut said = SaidKind::default();
    for sentence in sentences(text) {
        match what_it_has(sentence) {
            Some((name, has)) => {
                if name.to_lowercase() != "it" && said.name.is_none() {
                    said.name = Some(name);
                }
                for (name, kind) in has {
                    let is_there = |(other, _): &(String, _)| other.to_lowercase() == name.to_lowercase();
                    if !said.has.iter().any(is_there) {
                        said.has.push((name, kind));
                    }
                }
            }
            None => said.does.push(sentence.to_owned()),
        }
    }
    (said.name.is_some() && !said.has.is_empty()).then_some(said)
}

/// Words before a name or a thing that say nothing about it.
const SMALL: [&str; 10] = ["a", "an", "the", "each", "every", "its", "one", "their", "some", "also"];
/// A sentence that begins with one of these says when something happens.
const WHEN: [&str; 9] = ["when", "if", "before", "after", "once", "as", "whenever", "until", "while"];
/// The most words of the name of a kind.
const MOST_NAME: usize = 4;

/// The first of these that has a word of the name counts. What names a thing that only looks like a number comes first.
const KINDS: [(FieldKind, &[&str]); 7] = [
    (FieldKind::Words, &["phone", "address", "email", "e-mail", "website", "note", "notes", "name"]),
    (
        FieldKind::Date,
        &["date", "day", "visit", "deadline", "birthday", "start", "end", "ends", "due", "until", "since"],
    ),
    (FieldKind::Who, &["person", "owner", "contact", "manager", "agent", "author"]),
    (FieldKind::File, &["file", "attachment"]),
    (FieldKind::Status, &["status", "state", "stage"]),
    (
        FieldKind::Number,
        &[
            "price", "cost", "costs", "amount", "number", "count", "stock", "weight", "size", "age", "worth",
            "total", "quantity", "percent", "budget", "height", "width", "length",
        ],
    ),
    (FieldKind::Check, &["whether"]),
];

/// The sentences of a text. A point within a number ends none.
fn sentences(text: &str) -> impl Iterator<Item = &str> {
    let mut ends: Vec<usize> = Vec::new();
    let mut signs = text.char_indices().peekable();
    while let Some((at, sign)) = signs.next() {
        let is_last = signs.peek().is_none_or(|(_, next)| next.is_whitespace());
        if sign == '\n' || matches!(sign, '.' | '!' | '?' | ';') && is_last {
            ends.push(at);
        }
    }
    ends.push(text.len());
    let begins = std::iter::once(0).chain(ends.clone()).collect::<Vec<_>>();
    let all = begins.into_iter().zip(ends).filter_map(|(from, to)| text.get(from..to));
    let all = all.map(|one| one.trim_matches(|sign: char| sign.is_whitespace() || ".!?;".contains(sign)));
    all.filter(|one| !one.is_empty())
}

/// The name of the kind and its things, if this sentence says what a page has.
fn what_it_has(sentence: &str) -> Option<(String, Vec<(String, FieldKind)>)> {
    let words: Vec<&str> = sentence.split_whitespace().collect();
    let has = words.iter().position(|word| ["has", "have"].contains(&word.to_lowercase().as_str()))?;
    let (name, things) = (words.get(..has)?, words.get(has + 1..)?);
    if name.first().is_some_and(|first| WHEN.contains(&first.to_lowercase().as_str())) {
        return None;
    }
    let name = without_small(name);
    if name.is_empty() || name.len() > MOST_NAME {
        return None;
    }
    let things = things.join(" ");
    let things = things.split(',').flat_map(|part| part.split(" and ")).filter_map(thing).collect::<Vec<_>>();
    (!things.is_empty()).then(|| (capital(&name.join(" ")), things))
}

fn without_small<'a, 'b>(words: &'b [&'a str]) -> &'b [&'a str] {
    let is_small = |word: &&str| SMALL.contains(&word.to_lowercase().as_str());
    let from = words.iter().position(|word| !is_small(word)).unwrap_or(words.len());
    words.get(from..).unwrap_or_default()
}

fn thing(part: &str) -> Option<(String, FieldKind)> {
    let words: Vec<&str> = part.split_whitespace().filter(|word| !word.is_empty()).collect();
    let words = if words.first() == Some(&"and") { words.get(1..)? } else { &words[..] };
    let words = without_small(words);
    let is_there = |known: &[&str]| words.iter().any(|word| known.contains(&word.to_lowercase().as_str()));
    let found = KINDS.iter().find(|(_, known)| is_there(known)).map(|(kind, _)| *kind);
    let words = if words.first().is_some_and(|first| first.eq_ignore_ascii_case("whether")) {
        words.get(1..)?
    } else {
        words
    };
    let name = capital(&words.join(" "));
    (!name.is_empty()).then(|| (name, found.unwrap_or(FieldKind::Words)))
}

fn capital(text: &str) -> String {
    let mut signs = text.chars();
    signs.next().map(|first| first.to_uppercase().chain(signs).collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> (String, String, Vec<String>) {
        let said = kind_in_words(text).unwrap();
        let has: Vec<_> = said.has.iter().map(|(name, kind)| format!("{name}: {}", kind.word())).collect();
        (said.name.unwrap_or_default(), has.join(", "), said.does)
    }

    /// Scenario: page-kinds: A kind from a sentence
    #[test]
    fn a_sentence_is_a_kind() {
        let (name, has, does) = read("A customer has an address, a contact person and a next visit.");
        assert_eq!(name, "Customer");
        assert_eq!(has, "Address: words, Contact person: who, Next visit: date");
        assert!(does.is_empty());
    }

    #[test]
    fn each_further_sentence_is_something_that_it_does() {
        let (name, has, does) = read(
            "every seed order has a price, stock, and whether it is paid. When Stock falls below 1.5 kg, order again. \
             It has a phone number.\nSending it needs a yes",
        );
        assert_eq!(name, "Seed order");
        assert_eq!(has, "Price: number, Stock: number, It is paid: check, Phone number: words");
        assert_eq!(does, ["When Stock falls below 1.5 kg, order again", "Sending it needs a yes"]);
    }

    #[test]
    fn a_word_within_another_word_says_nothing() {
        let (_, has, _) =
            read("A bean has a candidate, a holiday, a pricey friend, an update and the end of sale.");
        assert_eq!(
            has,
            "Candidate: words, Holiday: words, Pricey friend: words, Update: words, End of sale: date"
        );
    }

    #[test]
    fn the_same_thing_is_there_once() {
        assert_eq!(read("A bean has a place, Place and a colour.").1, "Place: words, Colour: words");
    }

    #[test]
    fn what_says_nothing_gives_nothing() {
        for text in [
            "",
            " . ",
            "Ein Kunde hat eine Adresse.",
            "When a page has a date, tell Ana.",
            "A bean has",
            "has a date",
        ] {
            assert_eq!(kind_in_words(text), None, "{text}");
        }
    }
}
