//! The file of a view as text: what it says, and the same with the words of now.

use factkeep_contract::{ViewFile, ViewNames};
use factkeep_core::{ViewFault, ViewStep, ViewWorld, view_faults, with_view_names, with_view_words};
use toml::de::{DeTable, DeValue};

use crate::from_toml;

/// The file of a view as somebody gets it now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ViewText {
    /// The text. What did not change is byte by byte as it was stored.
    pub text: String,
    /// What the view needs and is gone, each with its line. These words stand in the text as they were.
    pub faults: Vec<String>,
}

/// Reads the file of a view in a world that is stored, or in one that is only handed in.
///
/// # Errors
///
/// All that is wrong with it, each with its line.
pub fn view_from_text(name: &str, text: &str, world: &ViewWorld<'_>) -> Result<ViewFile, Vec<String>> {
    let view: ViewFile = from_toml(text).map_err(|wrong| vec![wrong])?;
    let faults = view_faults(name, &view, world);
    if faults.is_empty() { Ok(view) } else { Err(with_lines(text, &faults)) }
}

/// The stored text of a view with the words that people use now. `names` is what its words meant when it was stored.
#[must_use]
pub fn view_text_now(text: &str, names: &ViewNames, world: &ViewWorld<'_>) -> ViewText {
    let as_it_was = |faults| ViewText { text: text.to_owned(), faults };
    let view: ViewFile = match from_toml(text) {
        Ok(view) => view,
        Err(wrong) => return as_it_was(vec![wrong]),
    };
    let now = with_view_names(&view, names, world);
    // Another text is given only if it says exactly what the view says now.
    let written = with_view_words(text, &now.changed)
        .filter(|written| from_toml::<ViewFile>(written).is_ok_and(|read| read == now.view));
    match written {
        Some(written) => ViewText { faults: with_lines(&written, &now.faults), text: written },
        None => as_it_was(vec![
            "a property has another name now, and it could not be put into this file: write the new name into it".into(),
        ]),
    }
}

fn with_lines(text: &str, faults: &[ViewFault]) -> Vec<String> {
    let table = DeTable::parse(text).ok();
    let line = |at: &[ViewStep]| table.as_ref().and_then(|table| line(text, table.get_ref(), at));
    faults.iter().map(|fault| fault.in_words(line)).collect()
}

/// The line of a place in the file, from 1. A word has the line where it is written.
fn line(text: &str, table: &DeTable<'_>, at: &[ViewStep]) -> Option<usize> {
    let mut start = None;
    let mut here: Option<&DeValue<'_>> = None;
    for step in at {
        let (place, value) = match step {
            ViewStep::Word(word) => {
                let table = here.map_or(Some(table), DeValue::as_table)?;
                let (key, value) = table.get_key_value(word.as_str())?;
                (key.span().start, value)
            }
            ViewStep::At(number) => {
                let value = here?.as_array()?.get(*number)?;
                (value.span().start, value)
            }
        };
        (start, here) = (Some(place), Some(value.get_ref()));
    }
    Some(1 + text.get(..start?)?.matches('\n').count())
}
