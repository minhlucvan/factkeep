//! The parts of a long text: its lines, and what stands under a heading.

use std::fmt;

use factkeep_contract::DocumentPart;

use crate::editing::{Kind, Line, Says, parts};
use crate::{nearest, plain};

/// How many places a refusal names.
const NAMED: usize = 5;

/// What stands under a heading, up to the next one that is as high.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    /// How high the heading is, from 1.
    pub level: u8,
    /// Its words.
    pub words: String,
    /// The line of the heading, from 1.
    pub first: usize,
    /// The last line that belongs to it.
    pub last: usize,
}

/// Some whole lines of a text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lines<'a> {
    /// The first line, from 1.
    pub first: usize,
    /// The last line.
    pub last: usize,
    /// How many lines the whole text has.
    pub of: usize,
    /// What they say.
    pub text: &'a str,
}

/// Why a text has no such part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoSuchPart {
    /// No heading has these words. Perhaps this one was meant.
    NoHeading(String, Option<String>),
    /// Some headings have these words, each with its first and its last line.
    Twice(String, Vec<(usize, usize)>),
    /// The text ends before this line.
    Behind {
        /// The first line that was asked for.
        first: usize,
        /// How many lines there are.
        of: usize,
    },
    /// Only another kind of document has such a part.
    OtherKind(DocumentPart),
}

impl fmt::Display for NoSuchPart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoHeading(words, Some(near)) => {
                write!(f, "no heading says `{words}`: did you mean `# {near}`?")
            }
            Self::NoHeading(words, None) => {
                write!(f, "no heading says `{words}`: read the document without a part to see its headings")
            }
            Self::Twice(words, places) => {
                let named: Vec<String> =
                    places.iter().take(NAMED).map(|(first, last)| format!("lines {first}-{last}")).collect();
                let more = if places.len() > NAMED { " and others" } else { "" };
                let count = places.len();
                write!(f, "{count} headings say `{words}`: ask for one of {}{more}", named.join(", "))
            }
            Self::Behind { first, of } => {
                write!(f, "there is no line {first}: the text has {of} lines, counted from 1")
            }
            Self::OtherKind(part) => {
                write!(f, "a text has no `{part}`: ask for lines such as `lines 1-200`, or for a heading")
            }
        }
    }
}

impl std::error::Error for NoSuchPart {}

/// The headings of a page in Markdown, in order. Those in a quotation or in a list are left out.
#[must_use]
pub fn sections(text: &str) -> Vec<Section> {
    let mut found: Vec<Section> = Vec::new();
    // The numbers of those that have not ended yet.
    let mut open: Vec<usize> = Vec::new();
    let (mut line, mut counted) = (1, 0);
    for part in parts(text) {
        let Kind::Heading(level, words) = &part.kind else { continue };
        line += breaks(&text[counted..part.at.start]);
        counted = part.at.start;
        while let Some(before) = open.pop_if(|before| found[*before].level >= *level) {
            found[before].last = line - 1;
        }
        open.push(found.len());
        found.push(Section { level: *level, words: said(words), first: line, last: 0 });
    }
    let of = lines_of(text);
    open.into_iter().for_each(|one| found[one].last = of);
    found
}

/// How many lines a text has. The end of the last one begins no new line.
#[must_use]
pub fn lines_of(text: &str) -> usize {
    breaks(text) + usize::from(!text.is_empty() && !text.ends_with('\n'))
}

/// One part of a text. Only a page in Markdown has headings.
pub fn text_part<'a>(text: &'a str, part: &DocumentPart, is_markdown: bool) -> Result<Lines<'a>, NoSuchPart> {
    let of = lines_of(text);
    let (first, last) = match part {
        DocumentPart::Lines(span) => (span.first() as usize, (span.last() as usize).min(of)),
        DocumentPart::Heading(asked) if is_markdown => {
            let all = sections(text);
            let same = |section: &&Section| section.words == *asked;
            let places: Vec<_> =
                all.iter().filter(same).map(|section| (section.first, section.last)).collect();
            match *places.as_slice() {
                [place] => place,
                [] => {
                    let near = nearest(asked, all.iter().map(|section| section.words.as_str()));
                    let near = near.or_else(|| {
                        let holds = |section: &&Section| plain(&section.words).contains(&plain(asked));
                        all.iter().find(holds).map(|section| section.words.as_str())
                    });
                    return Err(NoSuchPart::NoHeading(asked.clone(), near.map(str::to_owned)));
                }
                _ => return Err(NoSuchPart::Twice(asked.clone(), places)),
            }
        }
        _ => return Err(NoSuchPart::OtherKind(part.clone())),
    };
    if first > of {
        return Err(NoSuchPart::Behind { first, of });
    }
    let begin = start_of(text, first);
    let end = begin + start_of(&text[begin..], last - first + 2);
    Ok(Lines { first, last, of, text: &text[begin..end] })
}

fn breaks(text: &str) -> usize {
    text.bytes().filter(|byte| *byte == b'\n').count()
}

/// Where a line begins. Behind the last one, that is the end.
fn start_of(text: &str, line: usize) -> usize {
    match line.checked_sub(2) {
        Some(before) => text.match_indices('\n').nth(before).map_or(text.len(), |(at, _)| at + 1),
        None => 0,
    }
}

/// The words of a heading as a reader sees them.
fn said(line: &Line) -> String {
    let words = line.words.iter().map(|word| match &word.says {
        Says::Text(words) | Says::Code(words) | Says::AsIs(words) => words.as_str(),
        Says::Wrap | Says::Break => " ",
    });
    words.collect::<String>().trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "---\ntype: guide\n---\n# Shop\nOpen daily.\n\n## Prices\nTea 4\n\n```\n# no heading\n```\n\
                        ### Of *green* `tea`\n5\n\n## Way\n> # quoted\n\nLeft.\n# Map\nend";

    fn asked<'a>(text: &'a str, part: &str) -> Result<Lines<'a>, String> {
        text_part(text, &part.parse().unwrap(), true).map_err(|why| why.to_string())
    }

    #[test]
    fn a_section_ends_at_the_next_one_that_is_as_high() {
        let all: Vec<_> =
            sections(PAGE).into_iter().map(|one| (one.level, one.words, one.first, one.last)).collect();
        let expected = [
            (1, "Shop", 4, 19),
            (2, "Prices", 7, 15),
            (3, "Of green tea", 13, 15),
            (2, "Way", 16, 19),
            (1, "Map", 20, 21),
        ];
        assert_eq!(all, expected.map(|(level, words, first, last)| (level, words.to_owned(), first, last)));
        assert_eq!(asked(PAGE, "# Of green tea").unwrap().text, "### Of *green* `tea`\n5\n\n");
        assert_eq!(asked(PAGE, "# Map").unwrap(), Lines { first: 20, last: 21, of: 21, text: "# Map\nend" });
        assert_eq!(
            asked(PAGE, "# prices").unwrap_err(),
            "no heading says `prices`: did you mean `# Prices`?"
        );
        assert!(asked(PAGE, "# green").unwrap_err().contains("`# Of green tea`"));
        assert!(asked(PAGE, "# Boxes").unwrap_err().contains("without a part"));
    }

    /// Scenario: agent-documents: A heading that is there twice
    #[test]
    fn a_heading_that_is_there_twice_names_the_lines_of_each() {
        let text = "# Tea\n## Prices\n4\n# Milk\n### Prices\n2\n";
        assert_eq!(
            asked(text, "# Prices").unwrap_err(),
            "2 headings say `Prices`: ask for one of lines 2-3, lines 5-6"
        );
        assert_eq!(asked(text, "lines 5-6").unwrap().text, "### Prices\n2\n");
        let many = asked(&"# a\n".repeat(9), "# a").unwrap_err();
        assert!(many.starts_with("9 headings") && many.ends_with("lines 5-5 and others"), "{many}");
    }

    /// Scenario: agent-documents: Lines behind the end
    #[test]
    fn lines_behind_the_end_are_told() {
        let text: String = (1..=400).map(|line| format!("line {line}\r\n")).collect();
        let part = asked(&text, "lines 380-500").unwrap();
        assert_eq!((part.first, part.last, part.of), (380, 400, 400));
        assert!(part.text.starts_with("line 380\r\n") && part.text.ends_with("line 400\r\n"));
        assert_eq!(
            asked(&text, "lines 500-600").unwrap_err(),
            "there is no line 500: the text has 400 lines, counted from 1"
        );
        assert_eq!(asked(&text, "line 1").unwrap().text, "line 1\r\n");
        assert_eq!(asked("a\n\nb", "lines 2-3").unwrap().text, "\nb");
        assert!(asked("", "line 1").is_err());
        assert!(asked(PAGE, "May!B7").unwrap_err().contains("a text has no `May!B7`"));
        // HTML and tables have lines and no headings.
        assert!(text_part("# a", &"# a".parse().unwrap(), false).is_err());
    }

    /// All lines together are the text again, whatever its last line is.
    #[test]
    fn lines_part_a_text_without_a_loss() {
        for text in ["a", "a\n", "\n", "\n\n", "a\nb", "a\n\n", "é\r\nb\n"] {
            let of = lines_of(text);
            let line = |line: usize| asked(text, &format!("line {line}")).unwrap().text;
            assert_eq!((1..=of).map(line).collect::<String>(), text);
            assert!(asked(text, &format!("line {}", of + 1)).is_err());
        }
    }
}
