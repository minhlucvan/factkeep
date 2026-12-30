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
    /// The same faults, each with its line apart from its words.
    pub problems: Vec<ViewProblem>,
}

/// One thing in the file of a view that needs somebody.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewProblem {
    /// The line, from 1, if there is one.
    pub line: Option<usize>,
    /// What is wrong, without its line.
    pub why: String,
}

/// Splits `line 7: what` into its line and its words.
fn apart(text: String) -> ViewProblem {
    if let Some(rest) = text.strip_prefix("line ")
        && let Some((number, why)) = rest.split_once(": ")
        && let Ok(line) = number.parse::<usize>()
    {
        return ViewProblem { line: Some(line), why: why.to_owned() };
    }
    ViewProblem { line: None, why: text }
}

/// Reads the file of a view in a world that is stored, or in one that is only handed in.
///
/// # Errors
///
/// All that is wrong with it, each with its line.
pub fn view_from_text(name: &str, text: &str, world: &ViewWorld<'_>) -> Result<ViewFile, Vec<String>> {
    let view: ViewFile = from_toml(text).map_err(|wrong| vec![wrong])?;
    let faults = view_faults(name, &view, world);
    if faults.is_empty() { Ok(view) } else { Err(with_lines(text, &faults).0) }
}

/// The stored text of a view with the words that people use now. `names` is what its words meant when it was stored.
#[must_use]
pub fn view_text_now(text: &str, names: &ViewNames, world: &ViewWorld<'_>) -> ViewText {
    let as_it_was = |faults: Vec<String>| {
        let problems = faults.iter().cloned().map(apart).collect();
        ViewText { text: text.to_owned(), faults, problems }
    };
    let view: ViewFile = match from_toml(text) {
        Ok(view) => view,
        Err(wrong) => return as_it_was(vec![wrong]),
    };
    let now = with_view_names(&view, names, world);
    // Another text is given only if it says exactly what the view says now.
    let written = with_view_words(text, &now.changed)
        .filter(|written| from_toml::<ViewFile>(written).is_ok_and(|read| read == now.view));
    match written {
        Some(written) => {
            let (faults, problems) = with_lines(&written, &now.faults);
            ViewText { faults, problems, text: written }
        }
        None => as_it_was(vec![
            "a property has another name now, and it could not be put into this file: write the new name into it".into(),
        ]),
    }
}

fn with_lines(text: &str, faults: &[ViewFault]) -> (Vec<String>, Vec<ViewProblem>) {
    let table = DeTable::parse(text).ok();
    let line = |at: &[ViewStep]| table.as_ref().and_then(|table| line(text, table.get_ref(), at));
    let found: Vec<ViewProblem> = faults
        .iter()
        .map(|fault| {
            let at = (1..=fault.at.len()).rev().find_map(|end| line(&fault.at[..end]));
            ViewProblem { line: at, why: fault.says.clone() }
        })
        .collect();
    let words = faults.iter().map(|fault| fault.in_words(line)).collect();
    (words, found)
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
