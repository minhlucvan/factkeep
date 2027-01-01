use factkeep_contract::{Artifact, Body};

use super::blocks::{Shape, blocks, fields_above};
use crate::editing::{changes, stayed};
use crate::fields::{FieldValue, beside_fields, fields};

/// One place where two versions of a page differ, as a person reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageChange {
    /// The property, if it is one. Without it, it is the title or a piece of the text.
    pub property: Option<String>,
    /// What stood there. Without it, it is new.
    pub before: Option<String>,
    /// What stands there after. Without it, it is gone.
    pub after: Option<String>,
}

/// Where two versions of a page differ: the title, then the properties, then the text from top to bottom.
#[must_use]
pub fn page_changes(before: &Artifact, after: &Artifact) -> Vec<PageChange> {
    let mut found = Vec::new();
    if before.title != after.title {
        found.push(differs(None, Some(before.title.clone()), Some(after.title.clone())));
    }
    if let (Body::Markdown(old), Body::Markdown(new)) = (&before.body, &after.body) {
        let mut gone = fields(old);
        for field in fields(new) {
            let was = gone.iter().position(|one| one.name == field.name).map(|at| gone.remove(at).held);
            let (was, now) = (was.as_ref().and_then(in_words), in_words(&field.held));
            if was != now {
                found.push(differs(Some(field.name), was, now));
            }
        }
        let gone = gone.into_iter().filter_map(|field| Some((field.name, in_words(&field.held)?)));
        found.extend(gone.map(|(name, was)| differs(Some(name), Some(was), None)));
        found.extend(pieces(&beside_fields(old), &beside_fields(new)));
    }
    found.extend(pieces(&lines(&before.body), &lines(&after.body)));
    found
}

fn differs(property: Option<String>, before: Option<String>, after: Option<String>) -> PageChange {
    PageChange { property, before, after }
}

fn in_words(held: &FieldValue) -> Option<String> {
    match held {
        FieldValue::Nothing => None,
        FieldValue::One(words) | FieldValue::AsIs(words) => Some(words.clone()),
        FieldValue::Many(all) => Some(all.join(", ")),
    }
}

/// What is not the same in two texts. As many pieces as before stand each for the one that was there.
fn pieces(old: &[String], new: &[String]) -> Vec<PageChange> {
    let words = |all: &[String]| (!all.is_empty()).then(|| all.join("\n"));
    let changes = changes(&stayed(old, new), new.len()).into_iter();
    let changes = changes.map(|change| differs(None, words(&old[change.old]), words(&new[change.new])));
    changes.filter(|change| change.before != change.after).collect()
}

/// The text of a body without markup, one piece for each paragraph, item and row of a table.
fn lines(body: &Body) -> Vec<String> {
    let text;
    let body = match body {
        Body::Markdown(whole) => {
            text = Body::Markdown(fields_above(whole).1.to_owned());
            &text
        }
        Body::File(file) => return vec![file.name.clone()],
        Body::Canvas(_) => return Vec::new(),
        body => body,
    };
    let mut lines = Vec::new();
    for block in blocks(body) {
        match block.shape {
            Shape::Table(table) => {
                lines.push(table.columns.join(" | "));
                lines.extend(table.rows.iter().map(|row| row.join(" | ")));
            }
            // It shows the table before it.
            Shape::Chart(_) | Shape::Rule => {}
            _ => lines.push(block.text),
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(title: &str, text: &str) -> Artifact {
        let body = Body::Markdown(text.into());
        Artifact { title: title.into(), body, cites: Vec::new(), from_file: None, trashed: false, asks: None }
    }

    fn all(before: &Artifact, after: &Artifact) -> Vec<(Option<String>, Option<String>, Option<String>)> {
        page_changes(before, after).into_iter().map(|one| (one.property, one.before, one.after)).collect()
    }

    /// Scenario: decide-today: A changed page waits
    #[test]
    fn a_value_and_a_sentence() {
        let before =
            page("Launch", "---\nShops: 42\nLead: Mai\n---\n\n# Plan\n\nWe open in **May**.\n\n- Call\n");
        let after = page(
            "Launch",
            "---\nShops: 40\nDay: Monday\n---\n\n# Plan\n\nWe open in **June**.\n\n- Call\n- Pay\n",
        );
        let some = |text: &str| Some(text.to_owned());
        assert_eq!(
            all(&before, &after),
            [
                (some("Shops"), some("42"), some("40")),
                (some("Day"), None, some("Monday")),
                (some("Lead"), some("Mai"), None),
                (None, some("We open in May."), some("We open in June.")),
                (None, None, some("Pay")),
            ]
        );
        assert_eq!(all(&before, &before), []);
        let renamed =
            page("Start", "---\nShops: 42\nLead: Mai\n---\n\n# Plan\n\nWe open in **May**.\n\n- Call\n");
        assert_eq!(all(&before, &renamed), [(None, some("Launch"), some("Start"))]);
    }

    #[test]
    fn a_row_of_a_table() {
        let table = |price: u64| {
            page("Teas", &format!("| Tea | Price |\n| --- | --- |\n| Ash | {price} |\n| Oak | 3 |\n"))
        };
        let some = |text: &str| Some(text.to_owned());
        assert_eq!(all(&table(4), &table(5)), [(None, some("Ash | 4"), some("Ash | 5"))]);
    }
}
