use std::fmt;
use std::ops::Range;

use factkeep_contract::{Artifact, Body, Cite, Fact, Key, Place};

use super::{Block, Shape};

/// Where a place is in one version of an artifact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    /// The place in the blocks.
    pub spot: Spot,
    /// What stands there. Empty for an element, which is in a page.
    pub text: String,
}

/// A place in the blocks of an artifact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Spot {
    /// Part of a block's text, in bytes.
    Text {
        /// Which block.
        block: usize,
        /// Which part.
        range: Range<usize>,
    },
    /// One cell.
    Cell {
        /// Which block.
        block: usize,
        /// Which row.
        row: usize,
        /// Which column.
        column: usize,
    },
    /// An element of a page.
    Element,
}

/// Something wrong with a citation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    /// The artifact cites a fact it does not rest on.
    NotUnderneath(Key, Place),
    /// The place is not in the artifact, or could be more than one.
    Lost(Key, Place),
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotUnderneath(key, _) => {
                write!(f, "it cites `{key}` but does not rest on it: add the version used to `rests_on`")
            }
            Self::Lost(key, Place::Cell { row, column, .. }) => write!(
                f,
                "the cell for `{key}` is not there, or could be more than one: row `{row}`, column `{column}`"
            ),
            Self::Lost(key, Place::Passage { quote, .. }) => {
                write!(f, "the words for `{key}` are not there, or stand in more than one place: `{quote}`")
            }
            Self::Lost(key, Place::Element(id)) => {
                write!(f, "the page has no single element for `{key}` with the id `{id}`")
            }
        }
    }
}

/// Words this long are found by themselves, if they stand only once. Shorter ones need the text beside them.
const LONG_ENOUGH: usize = 24;

/// Finds a place, given the blocks of the same body. `None` means it is lost: absent, or not the only one.
pub fn find(body: &Body, blocks: &[Block], place: &Place) -> Option<Found> {
    match place {
        Place::Passage { quote, before, after } => passage(blocks, quote, before, after),
        Place::Cell { row, column, heading } => cell(blocks, row, column, heading.as_deref()),
        Place::Element(id) => match body {
            Body::Html(html) if one_element(html, id) => {
                Some(Found { spot: Spot::Element, text: String::new() })
            }
            // A canvas element is found by its stable ID. Its words stand as the old content if it is removed later.
            Body::Canvas(canvas) => canvas
                .elements
                .iter()
                .find(|element| !id.is_empty() && element.id == *id)
                .map(|element| Found { spot: Spot::Element, text: element.words().to_owned() }),
            _ => None,
        },
    }
}

fn passage(blocks: &[Block], quote: &str, before: &str, after: &str) -> Option<Found> {
    if quote.is_empty() {
        return None;
    }
    let everywhere = || {
        blocks.iter().enumerate().flat_map(|(index, block)| {
            block.text.match_indices(quote).map(move |(start, _)| (index, start..start + quote.len()))
        })
    };
    let beside = |(block, range): &(usize, Range<usize>)| {
        let text = &blocks[*block].text;
        text[..range.start].ends_with(before) && text[range.end..].starts_with(after)
    };
    let long = quote.chars().count() >= LONG_ENOUGH;
    let found = match only(everywhere().filter(beside)) {
        // Two places that look alike stay lost, however long they are.
        Err(Many) => None,
        Ok(None) if long => only(everywhere()).ok().flatten(),
        Ok(found) => found,
    };
    found.map(|(block, range)| Found { spot: Spot::Text { block, range }, text: quote.to_owned() })
}

fn cell(blocks: &[Block], row: &str, column: &str, heading: Option<&str>) -> Option<Found> {
    let mut found = Vec::new();
    for (block, grid) in blocks.iter().enumerate().filter_map(|(index, block)| match &block.shape {
        Shape::Table(grid) => Some((index, grid)),
        _ => None,
    }) {
        let rows =
            || grid.rows.iter().enumerate().filter(|(_, cells)| cells.first().is_some_and(|c| c == row));
        for (at, _) in grid.columns.iter().enumerate().filter(|(_, name)| *name == column) {
            found.extend(rows().map(|(row, cells)| (block, row, at, &cells[at], grid.heading.as_deref())));
        }
    }
    if found.len() > 1 {
        found.retain(|(.., above)| heading.is_some() && *above == heading);
    }
    let [(block, row, column, text, _)] = found[..] else { return None };
    Some(Found { spot: Spot::Cell { block, row, column }, text: text.clone() })
}

/// Whether exactly one tag in a page has this `id`.
fn one_element(html: &str, id: &str) -> bool {
    let plain = !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || "-_.:".contains(c));
    let has_id = |(start, name): &(usize, &str)| {
        if !html[..*start].ends_with(|c: char| c.is_ascii_whitespace()) {
            return false;
        }
        let rest = &html[start + name.len()..];
        let quote = rest.chars().next().filter(|c| "\"'".contains(*c));
        let rest = &rest[quote.map_or(0, char::len_utf8)..];
        let end = |c: char| quote.map_or(c == '>' || c == '/' || c.is_ascii_whitespace(), |quote| c == quote);
        rest.strip_prefix(id).is_some_and(|rest| rest.starts_with(end))
    };
    plain && matches!(only(html.match_indices("id=").filter(has_id)), Ok(Some(_)))
}

struct Many;

fn only<T>(mut items: impl Iterator<Item = T>) -> Result<Option<T>, Many> {
    let first = items.next();
    if items.next().is_some() { Err(Many) } else { Ok(first) }
}

/// Lists what is wrong with the citations of an artifact, given its blocks.
pub fn problems(fact: &Fact, artifact: &Artifact, blocks: &[Block]) -> Vec<Problem> {
    let mut found = Vec::new();
    for Cite { at, key } in &artifact.cites {
        if !fact.rests_on.iter().any(|source| source.key == *key) {
            found.push(Problem::NotUnderneath(key.clone(), at.clone()));
        }
        if find(&artifact.body, blocks, at).is_none() {
            found.push(Problem::Lost(key.clone(), at.clone()));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{key, record};
    use crate::{blocks, stale};

    const REPORT: &str = "Spend rose. Search took 41,200 in July.\n\nVideo took 41,200 in all.\n\n## By channel\n\n\
                          | Channel | Spend |\n| - | - |\n| Search | 41,200 |\n| Video | 9,000 |\n";

    fn look(markdown: &str, place: &Place) -> Option<Found> {
        let body = Body::Markdown(markdown.into());
        find(&body, &blocks(&body), place)
    }

    fn passage(quote: &str, before: &str, after: &str) -> Place {
        Place::Passage { quote: quote.into(), before: before.into(), after: after.into() }
    }

    fn cell(row: &str, column: &str, heading: Option<&str>) -> Place {
        Place::Cell { row: row.into(), column: column.into(), heading: heading.map(str::to_owned) }
    }

    fn text_at(block: usize, range: Range<usize>, text: &str) -> Option<Found> {
        Some(Found { spot: Spot::Text { block, range }, text: text.into() })
    }

    /// Scenario: artifacts: The words are still there
    #[test]
    fn words_are_found_after_they_move() {
        let sentence = passage("Search took 41,200 in July.", "Spend rose. ", "");
        assert_eq!(look(REPORT, &sentence), text_at(0, 12..39, "Search took 41,200 in July."));
        let longer = format!("New.\n\nMore.\n\n{}", REPORT.replace("Spend rose. ", "We spent more. "));
        assert_eq!(look(&longer, &sentence), text_at(2, 15..42, "Search took 41,200 in July."));
    }

    /// Scenario: artifacts: The words have changed
    #[test]
    fn changed_words_are_lost() {
        let sentence = passage("Search took 41,200 in July.", "", "");
        assert_eq!(look(&REPORT.replace("July", "June"), &sentence), None);
        assert_eq!(look(REPORT, &passage("", "", "")), None);
    }

    /// Scenario: artifacts: The same number stands in two sentences
    #[test]
    fn the_text_beside_it_tells_equal_words_apart() {
        let second = passage("41,200", "Video took ", " in all.");
        assert_eq!(look(REPORT, &second), text_at(1, 11..17, "41,200"));
        assert_eq!(look(REPORT, &passage("41,200", "", "")), None);
        // One short match remains, but it is the other sentence.
        assert_eq!(look(&REPORT.replace("Video took 41,200", "Video cost 9"), &second), None);
    }

    /// Scenario: artifacts: A cell has a new value
    #[test]
    fn a_cell_is_found_by_its_names() {
        let place = cell("Search", "Spend", Some("By channel"));
        let before = look(REPORT, &place).unwrap();
        assert_eq!(before.spot, Spot::Cell { block: 3, row: 0, column: 1 });
        let moved = "## By channel, corrected\n\n| Channel | Days | Spend |\n| - | - | - |\n| Video | 1 | 9 |\n| Search | 2 | 39,800 |\n";
        let after = look(moved, &place).unwrap();
        assert_eq!((after.spot, after.text), (Spot::Cell { block: 1, row: 1, column: 2 }, "39,800".into()));
        assert_eq!(look(REPORT, &cell("Search", "Cost", None)), None);
    }

    /// Scenario: artifacts: Two rows have the same name
    #[test]
    fn equal_row_names_are_never_guessed() {
        let twice = REPORT.replace("| Video | 9,000 |", "| Search | 9,000 |");
        assert_eq!(look(&twice, &cell("Search", "Spend", Some("By channel"))), None);
    }

    /// Scenario: artifacts: Two tables have the same row and column
    #[test]
    fn a_heading_settles_a_tie() {
        let two = format!("{REPORT}\n## Plan\n\n| Channel | Spend |\n| - | - |\n| Search | 50 |\n");
        assert_eq!(look(&two, &cell("Search", "Spend", Some("Plan"))).unwrap().text, "50");
        assert_eq!(look(&two, &cell("Search", "Spend", None)), None);
        assert_eq!(look(&two, &cell("Search", "Spend", Some("Gone"))), None);
    }

    #[test]
    fn an_element_is_found_by_its_id() {
        let html =
            "<p id=\"total\">1</p><b data-id=\"x\">2</b><i id='x'>3</i><u id=twice></u><u id=twice></u>";
        let body = Body::Html(html.into());
        let there = |id: &str| find(&body, &[], &Place::Element(id.into())).is_some();
        assert!(there("total") && there("x"));
        assert!(!there("tot") && !there("twice") && !there("") && !there("total\">1</p><b data-id=\"x"));
    }

    fn citing(cites: Vec<Cite>) -> (Fact, Artifact) {
        let mut fact = record("report", 1, &[("spend/search", 2)]).fact;
        let artifact = Artifact {
            title: "Spend".into(),
            body: Body::Markdown(REPORT.into()),
            cites,
            from_file: None,
            trashed: false,
            asks: None,
        };
        fact.value = artifact.to_value();
        (fact, artifact)
    }

    /// Scenario: artifacts: A table cell names its source
    #[test]
    fn a_sound_citation_has_no_problem() {
        let cite = Cite { at: cell("Search", "Spend", None), key: key("spend/search") };
        let (fact, artifact) = citing(vec![cite]);
        assert_eq!(problems(&fact, &artifact, &blocks(&artifact.body)), []);
        assert!(find(&artifact.body, &blocks(&artifact.body), &artifact.cites[0].at).is_some());
        assert_eq!(fact.rests_on[0].version.0, 2);
    }

    /// Scenario: artifacts: A citation leads nowhere
    #[test]
    fn broken_citations_are_reported() {
        let (here, gone) = (cell("Search", "Spend", None), cell("Radio", "Spend", None));
        let (fact, artifact) = citing(vec![
            Cite { at: here.clone(), key: key("spend/other") },
            Cite { at: gone.clone(), key: key("spend/search") },
        ]);
        let found = problems(&fact, &artifact, &blocks(&artifact.body));
        let expected =
            [Problem::NotUnderneath(key("spend/other"), here), Problem::Lost(key("spend/search"), gone)];
        assert_eq!(found, expected);
        assert!(found[1].to_string().contains("row `Radio`"));
    }

    /// Scenario: artifacts: The source of a number in an artifact moves
    #[test]
    fn an_artifact_is_stale_like_any_fact() {
        let artifact = |name: &str, version| {
            let mut report = record(name, 1, &[("spend", version)]);
            report.fact.value = citing(Vec::new()).1.to_value();
            report
        };
        let latest = [record("spend", 2, &[]), artifact("old-report", 1), artifact("report", 2)];
        assert_eq!(stale(&latest).into_iter().collect::<Vec<_>>(), [key("old-report")]);
    }
}
