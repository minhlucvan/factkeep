//! What a value that words were taken from says now.

use std::ops::Range;

use factkeep_contract::{Artifact, Body, Fact, Value};

use crate::fields::{Field, FieldValue, fields};

/// What became of the value behind some words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Renewed {
    /// It still says the same, or the words say already what it says now.
    Same,
    /// It says something else.
    New(NewValue),
    /// The source changed, and nobody can say from the words which part of it they were.
    Unclear,
}

/// A value that changed, and where it stands in the words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewValue {
    /// The field of the page that holds it, if it is one.
    pub name: Option<String>,
    /// Which part of the words it is, in bytes.
    pub at: Range<usize>,
    /// What stands there now, written as the words wrote it.
    pub now: String,
}

/// Compares the version of a source that some words were taken from with a newer one.
///
/// Only a value that stands in the words exactly once is found. Nothing is guessed.
#[must_use]
pub fn renewed(words: &str, used: &Fact, newest: &Fact) -> Renewed {
    if let (Some(was), Some(now)) = (scalar(&used.value), scalar(&newest.value)) {
        return match place(words, &was) {
            Some(_) if was == now => Renewed::Same,
            Some(at) => Renewed::New(NewValue { name: None, now: like(&words[at.clone()], &now), at }),
            None if place(words, &now).is_some() => Renewed::Same,
            None => Renewed::Unclear,
        };
    }
    let (Some(before), Some(after)) = (text(used), text(newest)) else { return Renewed::Unclear };
    let after = fields(&after);
    let before = fields(&before);
    let known: Vec<_> = before
        .iter()
        .filter_map(|field| match &field.held {
            FieldValue::One(was) => Some((place(words, was)?, &field.name, was)),
            _ => None,
        })
        .collect();
    if known.is_empty() {
        // Whoever corrected the words can have done it before the link.
        let is_said = |field: &&Field| {
            matches!(&field.held, FieldValue::One(now) if place(words, now).is_some())
                && before.iter().any(|old| old.name == field.name)
        };
        return if after.iter().filter(is_said).count() == 1 { Renewed::Same } else { Renewed::Unclear };
    }
    let [(at, name, was)] = &known[..] else { return Renewed::Unclear };
    match after.into_iter().find(|field| field.name == **name).map(|field| field.held) {
        Some(FieldValue::One(now)) if now == **was => Renewed::Same,
        Some(FieldValue::One(now)) => Renewed::New(NewValue {
            name: Some((*name).clone()),
            now: like(&words[at.clone()], &now),
            at: at.clone(),
        }),
        _ => Renewed::Unclear,
    }
}

fn text(fact: &Fact) -> Option<String> {
    match Artifact::read(fact)?.ok()?.body {
        Body::Markdown(text) => Some(text),
        _ => None,
    }
}

fn scalar(value: &Value) -> Option<String> {
    match value {
        Value::String(text) if !text.trim().is_empty() => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

/// Where the value stands in the words, if it does exactly once. A number can have more zeros there.
fn place(words: &str, value: &str) -> Option<Range<usize>> {
    let mut found = if let Some(value) = number(value) {
        numbers(words).filter(|at| number(&words[at.clone()]) == Some(value)).collect::<Vec<_>>()
    } else {
        let all = words.match_indices(value).map(|(start, _)| start..start + value.len());
        all.filter(|at| !touches(words, at)).collect()
    };
    let one = found.pop()?;
    found.is_empty().then_some(one)
}

/// Whether the words go on beside this part, so that it is only a piece of a longer word.
fn touches(words: &str, at: &Range<usize>) -> bool {
    let is_word = |sign: Option<char>| sign.is_some_and(char::is_alphanumeric);
    let part = &words[at.clone()];
    is_word(words[..at.start].chars().next_back()) && is_word(part.chars().next())
        || is_word(words[at.end..].chars().next()) && is_word(part.chars().next_back())
}

/// A number without the zeros that say nothing: what stands before the point, and after it.
fn number(text: &str) -> Option<(&str, &str)> {
    let (whole, part) = text.split_once('.').unwrap_or((text, "0"));
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    let plain = digits(whole) && digits(part) && (whole == "0" || !whole.starts_with('0'));
    plain.then(|| (whole, part.trim_end_matches('0')))
}

/// The numbers in some words. One that is part of a date, a range, a larger number or a word is none.
fn numbers(words: &str) -> impl Iterator<Item = Range<usize>> {
    let is_part = |byte: u8| byte.is_ascii_digit() || matches!(byte, b'.' | b',' | b'-' | b'/' | b':');
    let bytes = words.as_bytes();
    let mut from = 0;
    std::iter::from_fn(move || {
        while from < bytes.len() {
            let start = from + bytes[from..].iter().position(|byte| is_part(*byte))?;
            let end =
                bytes[start..].iter().position(|byte| !is_part(*byte)).map_or(bytes.len(), |len| start + len);
            from = end;
            // The sign that ends a sentence is no part of a number.
            let end = start + words[start..end].trim_end_matches(['.', ',', ':']).len();
            let at = start..end;
            if number(&words[at.clone()]).is_some() && !touches(words, &at) {
                return Some(at);
            }
        }
        None
    })
}

/// A new number with as many digits after the point as the old one was written with.
fn like(old: &str, now: &str) -> String {
    let after = |text: &str| text.split_once('.').map_or(0, |(_, part)| part.len());
    if number(old).is_none() || number(now).is_none() || after(now) >= after(old) {
        return now.to_owned();
    }
    let point = if after(now) == 0 { "." } else { "" };
    format!("{now}{point}{}", "0".repeat(after(old) - after(now)))
}

#[cfg(test)]
mod tests {
    use factkeep_contract::{Kind, Status};
    use serde_json::json;

    use super::*;

    fn fact(value: Value) -> Fact {
        Fact::new(value, Kind::Asserted, Status::Supported)
    }

    fn page(front: &str) -> Fact {
        fact(
            json!({"_artifact": {"title": "Milk", "body": {"markdown": format!("---\n{front}\n---\nMilk\n")}}}),
        )
    }

    /// The words with the new value, or why there are none.
    fn now(words: &str, used: &Fact, newest: &Fact) -> String {
        match renewed(words, used, newest) {
            Renewed::Same => "same".into(),
            Renewed::Unclear => "unclear".into(),
            Renewed::New(new) => format!("{}{}{}", &words[..new.at.start], new.now, &words[new.at.end..]),
        }
    }

    /// Scenario: page-editing: A price moves below an approved page
    #[test]
    fn a_new_price_stands_where_the_old_one_stood() {
        let (old, new) = (json!(1.2), json!(1.5));
        for (words, expected) in [
            ("1.20 euros", "1.50 euros"),
            ("costs 1.2.", "costs 1.5."),
            ("€1.20", "€1.50"),
            // None of these is surely that value.
            ("11.20", "unclear"),
            ("1.20 or 1.2", "unclear"),
            ("-1.20", "unclear"),
            ("1.20-1.40", "unclear"),
            ("1,204", "unclear"),
            ("v1.2", "unclear"),
            ("cheap", "unclear"),
        ] {
            assert_eq!(now(words, &fact(old.clone()), &fact(new.clone())), expected, "{words}");
        }
        assert_eq!(now("3 weeks", &fact(json!(3)), &fact(json!(3.25))), "3.25 weeks");
        assert_eq!(now("open on Monday", &fact(json!("Monday")), &fact(json!("Friday"))), "open on Friday");
        assert_eq!(now("Mondays", &fact(json!("Monday")), &fact(json!("Friday"))), "unclear");
        assert_eq!(now("1.20", &fact(old.clone()), &fact(old)), "same");
    }

    /// Scenario: decide-today: A corrected page that is out of date gets its yes
    #[test]
    fn words_that_say_the_new_value_already_are_right() {
        let (old, new) = (fact(json!(1.2)), fact(json!(1.5)));
        assert_eq!(now("1.50 euros", &old, &new), "same");
        assert_eq!(now("1.50 or 1.5", &old, &new), "unclear");
        assert_eq!(now("1.40 euros", &old, &new), "unclear");
        let (old, new) = (page("price: 1.20\nleft: 40"), page("price: 1.50\nleft: 40"));
        assert_eq!(now("1.50", &old, &new), "same");
        assert_eq!(now("1.40", &old, &new), "unclear");
        // Two fields changed to it, so nobody knows which one is meant.
        assert_eq!(now("7", &page("sold: 1\nleft: 2"), &page("sold: 7\nleft: 7")), "unclear");
        // It has that value, and it is not news.
        assert_eq!(now("40", &page("sold: 1\nleft: 40"), &page("sold: 40\nleft: 41")), "41");
    }

    #[test]
    fn a_field_of_another_page_is_found_by_its_value() {
        let old = page("price: 1.20\nleft: 40");
        assert_eq!(now("1.20", &old, &page("price: 1.50\nleft: 40")), "1.50");
        assert_eq!(now("1.20", &old, &page("price: 1.20\nleft: 12")), "same");
        assert_eq!(now("1.20", &old, &page("left: 40")), "unclear");
        assert_eq!(now("1.20", &old, &page("price: [1, 2]\nleft: 40")), "unclear");
        // Two fields had this value, so nobody knows which one was meant.
        assert_eq!(now("40", &page("sold: 40\nleft: 40"), &page("sold: 41\nleft: 40")), "unclear");
        assert_eq!(now("1.20", &old, &fact(json!(7))), "unclear");
    }
}
