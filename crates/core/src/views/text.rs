//! Puts other words into the text of a view, and leaves every other byte as somebody wrote it.

use toml_edit::{Document, Item, TableLike, Value};

use super::ViewStep;

/// Something in the file, on the way to a word.
enum Here<'a> {
    Table(&'a dyn TableLike),
    Item(&'a Item),
    Value(&'a Value),
}

impl<'a> Here<'a> {
    fn step(self, step: &ViewStep) -> Option<Self> {
        match (self, step) {
            (Self::Table(table), ViewStep::Word(word)) => table.get(word).map(Self::Item),
            (Self::Item(item), ViewStep::Word(word)) => item.as_table_like()?.get(word).map(Self::Item),
            (Self::Value(value), ViewStep::Word(word)) => value.as_inline_table()?.get(word).map(Self::Value),
            (Self::Item(item), ViewStep::At(number)) => match item.as_array_of_tables() {
                Some(tables) => tables.get(*number).map(|table| Self::Table(table)),
                None => item.as_array()?.get(*number).map(Self::Value),
            },
            (Self::Value(value), ViewStep::At(number)) => value.as_array()?.get(*number).map(Self::Value),
            (Self::Table(_), ViewStep::At(_)) => None,
        }
    }

    fn value(self) -> Option<&'a Value> {
        match self {
            Self::Item(item) => item.as_value(),
            Self::Value(value) => Some(value),
            Self::Table(_) => None,
        }
    }
}

/// The text of a view with these words at these places, such as [`Respelled::changed`](super::Respelled::changed) gives
/// them. Comments, empty lines and the order stay. `None` if the text has no words at one of the places.
#[must_use]
pub fn with_view_words(text: &str, changed: &[(Vec<ViewStep>, String)]) -> Option<String> {
    if changed.is_empty() {
        return Some(text.to_owned());
    }
    let document = Document::parse(text).ok()?;
    let mut places = Vec::new();
    for (at, words) in changed {
        let start = Here::Table(document.as_table());
        let value = at.iter().try_fold(start, Here::step)?.value()?;
        value.as_str()?;
        places.push((value.span()?, words));
    }
    // From the end, so that the places before it stay where they are.
    places.sort_by_key(|(place, _)| std::cmp::Reverse(place.start));
    let mut text = text.to_owned();
    for (place, words) in places {
        text.get(place.clone())?;
        text.replace_range(place, &Value::from(words.as_str()).to_string());
    }
    Some(text)
}
