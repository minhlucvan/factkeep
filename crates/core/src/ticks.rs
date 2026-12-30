//! The boxes of a page that say what must be true: reading them, and copying them into another page.

use std::collections::BTreeSet;

use pulldown_cmark::{Event, Tag, TagEnd};

use crate::artifact::parser;
use crate::editing::{below, front};

/// A box with words beside it, ticked or not.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tick {
    /// The words beside it, as a person reads them, in one line.
    pub words: String,
    /// The heading above it, if there is one.
    pub heading: String,
    /// Whether it is ticked.
    pub ticked: bool,
}

/// A box, and how its words are written.
struct Written<'a> {
    tick: Tick,
    raw: &'a str,
}

/// All boxes of a page, from the first to the last. What stands in code is none.
pub fn ticks(text: &str) -> Vec<Tick> {
    written(text).into_iter().map(|one| one.tick).collect()
}

/// The text of a page with the boxes of another one at its end, each below its heading and none ticked. A box whose words
/// it has already is left out. `None` if nothing is left to add.
pub fn with_ticks(text: &str, from: &str) -> Option<String> {
    let mut known: BTreeSet<String> = ticks(text).into_iter().map(|one| one.words).collect();
    let mut more = String::new();
    let mut heading = "";
    let all = written(from);
    for Written { tick, raw } in &all {
        if !known.insert(tick.words.clone()) {
            continue;
        }
        if tick.heading != heading {
            heading = &tick.heading;
            more += &format!("\n## {}\n\n", as_words(heading));
        }
        more += &format!("- [ ] {}\n", in_one_line(raw));
    }
    (!more.is_empty()).then(|| put_below(text, &more))
}

/// The text of a page with some lines below it, also if it ends with code that nobody closed.
pub fn put_below(text: &str, more: &str) -> String {
    let more = more.trim_matches('\n');
    if let Some(whole) = below(text, more) {
        return whole;
    }
    let ends = if text.is_empty() || text.ends_with('\n') { "" } else { "\n" };
    let closed = ["```", "~~~", "-->"].iter().find_map(|end| below(&format!("{text}{ends}{end}\n"), more));
    closed.unwrap_or_else(|| format!("{text}{ends}\n{more}\n"))
}

/// Words of somebody else as they are, in one line of Markdown. Nothing in them becomes a heading, a box or a link.
pub fn as_words(text: &str) -> String {
    let mut line = String::new();
    for (at, letter) in in_one_line(text).chars().enumerate() {
        if "\\`*_[]<>&~|#".contains(letter) || at == 0 && "-+=:".contains(letter) {
            line.push('\\');
        }
        line.push(letter);
    }
    line
}

/// The same words in one line. A line of a quotation begins with its sign, which is no word.
fn in_one_line(text: &str) -> String {
    let lines = text.lines().enumerate();
    let lines =
        lines.map(|(at, line)| if at == 0 { line } else { line.trim_start_matches(['>', ' ', '\t']) });
    lines.flat_map(str::split_whitespace).collect::<Vec<_>>().join(" ")
}

fn written(text: &str) -> Vec<Written<'_>> {
    // The fields above the text are none of its words.
    let from = front(text).map_or(0, |front| front.end);
    let text = &text[from..];
    let mut found: Vec<Written<'_>> = Vec::new();
    let mut heading = String::new();
    let mut in_heading = false;
    // The box that is being read: whether it is ticked, where its words begin, and the words so far.
    let mut open: Option<(bool, usize, usize, String)> = None;
    for (event, at) in parser(text).into_offset_iter() {
        let ends = matches!(
            event,
            Event::End(TagEnd::Item | TagEnd::Paragraph)
                | Event::Rule
                | Event::Start(
                    Tag::List(_)
                        | Tag::Item
                        | Tag::Paragraph
                        | Tag::Heading { .. }
                        | Tag::BlockQuote(_)
                        | Tag::CodeBlock(_)
                        | Tag::HtmlBlock
                        | Tag::Table(_)
                )
        );
        if ends && let Some((ticked, start, end, words)) = open.take() {
            let words = in_one_line(&words);
            if !words.is_empty() {
                let raw = text.get(start..end).unwrap_or_default();
                found.push(Written { tick: Tick { words, heading: in_one_line(&heading), ticked }, raw });
            }
        }
        match event {
            Event::Start(Tag::Heading { .. }) => (in_heading, heading) = (true, String::new()),
            Event::End(TagEnd::Heading(_)) => in_heading = false,
            Event::TaskListMarker(ticked) => open = Some((ticked, at.end, at.end, String::new())),
            event => {
                let more = match &event {
                    Event::Text(more) | Event::Code(more) => &**more,
                    Event::SoftBreak | Event::HardBreak => " ",
                    _ => "",
                };
                if in_heading {
                    heading.push_str(more);
                } else if let Some((_, _, end, words)) = &mut open {
                    words.push_str(more);
                    *end = at.end.max(*end);
                }
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const RULES: &str = "# A letter\n\nWrite it in one go.\n\n## Done when\n\n- [ ] Between 120 and **170** words\n- [x] It names \
                         the [day](/days/friday)\n- no box\n\n```\n- [ ] in code\n```\n\n## Afterwards\n\n1. [ ] Ana has read it\n";

    fn tick(words: &str, heading: &str, ticked: bool) -> Tick {
        Tick { words: words.into(), heading: heading.into(), ticked }
    }

    #[test]
    fn the_boxes_of_a_page() {
        let all = [
            tick("Between 120 and 170 words", "Done when", false),
            tick("It names the day", "Done when", true),
            tick("Ana has read it", "Afterwards", false),
        ];
        assert_eq!(ticks(RULES), all);
        assert_eq!(ticks("- [ ] Alone"), [tick("Alone", "", false)]);
        assert_eq!(ticks("- one\n  - [ ] below another\n"), [tick("below another", "", false)]);
        assert_eq!(ticks("Words, and [ ] in a line"), []);
    }

    /// Scenario: work-pages: The boxes are copied
    #[test]
    fn the_boxes_come_with_their_headings_and_not_ticked() {
        let text = with_ticks("Write to our customers.\n", RULES).unwrap();
        assert!(text.starts_with("Write to our customers.\n\n## Done when\n\n"), "{text}");
        assert!(!text.contains("[x]") && !text.contains("one go") && !text.contains("no box"), "{text}");
        assert!(!text.contains("in code"), "{text}");
        assert!(text.contains("[day](/days/friday)"), "the words stay as they are written: {text}");
        let mut all = ticks(RULES);
        all.iter_mut().for_each(|one| one.ticked = false);
        assert_eq!(ticks(&text), all);
    }

    /// Scenario: work-pages: It has boxes already
    #[test]
    fn the_others_are_added_and_the_text_stays() {
        let own = "My words\n\n- [x] It names the day\n- [ ] Tom likes it\n";
        let text = with_ticks(own, RULES).unwrap();
        assert!(text.starts_with(own), "{text}");
        assert_eq!(ticks(&text).len(), 4, "one is there already: {text}");
        assert_eq!(with_ticks(&text, RULES), None);
        assert_eq!(with_ticks(own, "No boxes"), None);
    }

    #[test]
    fn code_that_is_open_at_the_end_does_not_swallow_them() {
        let text = with_ticks("```\nnever closed", "- [ ] It is good").unwrap();
        assert_eq!(ticks(&text), [tick("It is good", "", false)]);
    }

    #[test]
    fn words_of_somebody_else_stay_words() {
        for odd in ["- [ ] do it", "# Do it", "[now](/x)", "**do** `it`", "a\n\n- [ ] b", "<b>x</b>"] {
            let text = put_below("Mine\n", &format!("**{0}** {0}", as_words(odd)));
            assert_eq!(ticks(&text), [], "{text}");
            assert_eq!(crate::editing::parts(&text).len(), 2, "one paragraph more: {text}");
        }
        assert_eq!(as_words("When does it come?"), "When does it come?");
    }

    #[test]
    fn the_fields_above_the_text_stay_above() {
        let own = "---\nowner: ana\n---\n\n- [ ] One\n";
        assert_eq!(ticks(own), [tick("One", "", false)]);
        assert!(with_ticks(own, "- [ ] Two").unwrap().starts_with(own));
    }
}
