#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use super::{ViewStep, with_view_words};

const TEXT: &str = r#"# What Ana looks at each morning.
view = 1
title = 'What to order'   # her words

[read.low]
kind = "variety"
only = [ { property = 'Stock', test = "under", value = 100 }, ]
fields = [
  "title",
  "Stock", # the number that counts
]

[[show]]
look = "number"

[[show]]
look = "text"
text = "{this.Stock} left"
"#;

fn at(place: &str) -> Vec<ViewStep> {
    let step = |step: &str| step.parse().map_or_else(|_| ViewStep::Word(step.into()), ViewStep::At);
    place.split('/').map(step).collect()
}

fn with(text: &str, changed: &[(&str, &str)]) -> Option<String> {
    let changed: Vec<_> = changed.iter().map(|(place, words)| (at(place), (*words).to_owned())).collect();
    with_view_words(text, &changed)
}

#[test]
fn only_the_words_change_and_every_other_byte_stays() {
    let changed = [
        ("read/low/only/0/property", "On the shelf"),
        ("read/low/fields/1", "On the shelf"),
        ("show/1/text", "{this.On the shelf} left"),
    ];
    let wanted = TEXT
        .replace("'Stock'", "\"On the shelf\"")
        .replace("\"Stock\"", "\"On the shelf\"")
        .replace("{this.Stock}", "{this.On the shelf}");
    assert_eq!(with(TEXT, &changed).unwrap(), wanted);
    // The same with the line ends of Windows, and whatever comes first.
    let backwards: Vec<_> = changed.into_iter().rev().collect();
    let windows = |text: &str| text.replace('\n', "\r\n");
    assert_eq!(with(&windows(TEXT), &backwards).unwrap(), windows(&wanted));
}

#[test]
fn nothing_new_gives_the_same_text_even_if_it_cannot_be_read() {
    assert_eq!(with(TEXT, &[]).unwrap(), TEXT);
    assert_eq!(with("not = = a file", &[]).unwrap(), "not = = a file");
}

#[test]
fn a_word_with_quotes_does_not_break_the_file() {
    let odd = "a \"b\" \\ 'c'\n[read.x]";
    let text = with(TEXT, &[("read/low/fields/1", odd)]).unwrap();
    let read: toml_edit::DocumentMut = text.parse().unwrap();
    assert_eq!(read["read"]["low"]["fields"][1].as_str(), Some(odd));
    assert!(read["read"].get("x").is_none(), "{text}");
}

#[test]
fn a_place_without_words_changes_nothing_at_all() {
    for place in
        ["read/low/fields/7", "read/low", "view", "show/0/text", "show/look", "read/low/fields/title"]
    {
        assert_eq!(with(TEXT, &[("read/low/fields/1", "Shelf"), (place, "x")]), None, "{place}");
    }
}
