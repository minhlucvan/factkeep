//! Cuts a page into passages, so that a search can show the part that fits and say under which headings it stands.
//!
//! Not used yet: it waits for the new `find`, part 2 of the change `find-and-explore`.

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

/// A passage ends at the next block once it has this many bytes. A single block is never cut.
const ENOUGH: usize = 1_500;

/// A part of a page between two headings, or less if that is long.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Passage {
    /// The headings above it, the highest first.
    pub under: Vec<String>,
    /// Where it begins in the text, in bytes.
    pub from: usize,
    /// Where it ends.
    pub to: usize,
}

/// A block that stands in no other one.
struct Outer {
    from: usize,
    to: usize,
    heading: Option<(u8, String)>,
}

/// The passages of a page, in their order. The properties at its top are in none of them.
#[must_use]
pub fn passages(text: &str) -> Vec<Passage> {
    let mut found = Vec::<Passage>::new();
    let mut under = Vec::<(u8, String)>::new();
    let mut is_new = true;
    for Outer { from, to, heading } in outer(text) {
        if let Some((level, title)) = heading {
            under.retain(|(above, _)| *above < level);
            under.push((level, title.trim().to_owned()));
            is_new = true;
        }
        match found.last_mut() {
            Some(last) if !is_new && last.to - last.from < ENOUGH => last.to = to,
            _ => {
                let under = under.iter().map(|(_, title)| title.clone()).collect();
                found.push(Passage { under, from, to });
            }
        }
        is_new = false;
    }
    found
}

fn outer(text: &str) -> Vec<Outer> {
    let options = Options::ENABLE_YAML_STYLE_METADATA_BLOCKS | Options::ENABLE_TABLES;
    let (mut found, mut depth) = (Vec::<Outer>::new(), 0_usize);
    let mut is_front = false;
    for (event, range) in Parser::new_ext(text, options).into_offset_iter() {
        match event {
            Event::Start(tag) => {
                if depth == 0 {
                    is_front = matches!(tag, Tag::MetadataBlock(_));
                    let heading = match tag {
                        Tag::Heading { level, .. } => Some((level as u8, String::new())),
                        _ => None,
                    };
                    if !is_front {
                        found.push(Outer { from: range.start, to: range.end, heading });
                    }
                }
                depth += 1;
            }
            Event::End(tag) => {
                depth = depth.saturating_sub(1);
                if matches!(tag, TagEnd::MetadataBlock(_)) {
                    is_front = false;
                }
            }
            Event::Text(words) | Event::Code(words) if !is_front => {
                if let Some(Outer { heading: Some((_, title)), .. }) = found.last_mut() {
                    title.push_str(&words);
                }
            }
            _ if depth == 0 => found.push(Outer { from: range.start, to: range.end, heading: None }),
            _ => {}
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cut(text: &str) -> Vec<(String, &str)> {
        let show = |one: Passage| (one.under.join(" > "), text[one.from..one.to].trim());
        passages(text).into_iter().map(show).collect()
    }

    #[test]
    fn a_page_is_cut_at_its_headings() {
        let text = "Before.\n\n# Leave\n\nAll of us.\n\n## After a birth\n\nTen weeks.\n\n## Sick\n\nCall.\n\n# Pay\n\nMonthly.\n";
        assert_eq!(
            cut(text),
            [
                (String::new(), "Before."),
                ("Leave".into(), "# Leave\n\nAll of us."),
                ("Leave > After a birth".into(), "## After a birth\n\nTen weeks."),
                ("Leave > Sick".into(), "## Sick\n\nCall."),
                ("Pay".into(), "# Pay\n\nMonthly."),
            ]
        );
    }

    #[test]
    fn properties_are_in_no_passage() {
        assert_eq!(cut("---\ntype: policy\n---\n\nWords.\n"), [(String::new(), "Words.")]);
        assert!(cut("---\ntype: policy\n---\n").is_empty());
        assert!(cut("").is_empty());
    }

    #[test]
    fn a_sign_in_code_or_a_quote_is_no_heading() {
        let text = "# Real\n\n```\n# not one\n```\n\n> # nor this\n";
        assert_eq!(cut(text), [("Real".into(), text.trim())]);
    }

    #[test]
    fn a_heading_that_skips_a_level_and_one_with_code() {
        let text = "### Deep `x`\n\nA.\n\n# Top\n\nB.\n";
        assert_eq!(cut(text).iter().map(|one| one.0.as_str()).collect::<Vec<_>>(), ["Deep x", "Top"]);
    }

    #[test]
    fn a_long_part_is_cut_between_two_blocks_and_nothing_is_lost() {
        let block = "Wörter ".repeat(100);
        let text = format!("# Long\n\n{}", format!("{}\n\n", block.trim()).repeat(5));
        let all = passages(&text);
        assert!(all.len() > 1, "{}", all.len());
        assert!(all.iter().all(|one| one.under == ["Long"]));
        let together: String = all.iter().map(|one| &text[one.from..one.to]).collect();
        assert_eq!(together.split_whitespace().count(), text.split_whitespace().count());
    }

    #[test]
    fn a_block_is_never_cut() {
        let text = format!("# One\n\n{}\n", "word ".repeat(1_000).trim());
        assert_eq!(passages(&text).len(), 1);
    }
}
