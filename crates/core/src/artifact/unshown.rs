use std::collections::{HashMap, HashSet};
use std::ops::Range;

use factkeep_contract::{Body, Value};
use pulldown_cmark::{CodeBlockKind, Event, LinkType, Tag, TagEnd};

use super::blocks::{fields_above, is_web, item_number, parser, read};

/// How many bytes [`blocks`](super::blocks) would make of a body, about. Ask before you read a body that a stranger
/// wrote: data with long names inside one another grows with the square of its size.
pub fn weight(body: &Body) -> u64 {
    // What a row costs besides its text.
    const ROW: u64 = 64;
    fn leaves(path: u64, value: &Value) -> u64 {
        match value {
            Value::Object(fields) if !fields.is_empty() => {
                fields.iter().map(|(name, value)| leaves(path + 1 + name.len() as u64, value)).sum()
            }
            Value::Array(items) if !items.is_empty() => {
                items.iter().map(|value| leaves(path + 8, value)).sum()
            }
            Value::String(text) => ROW + path + text.len() as u64,
            _ => ROW + path,
        }
    }
    match body {
        Body::Json(value) => leaves(0, value),
        Body::Table(table) => {
            let text = |value: &Value| value.as_str().map_or(8, |text| text.len() as u64) + ROW / 2;
            table.rows.iter().flatten().map(text).sum()
        }
        Body::Markdown(text) => text.len() as u64,
        // Its size and its hash are shown beside each path.
        Body::Folder(files) => files.keys().map(|path| 3 * ROW + path.len() as u64).sum(),
        Body::Html(_) | Body::File(_) | Body::Canvas(_) => 0,
    }
}

/// The words in the source of a document that its blocks do not show, each once. Markdown drops some words without
/// a sign, such as the title of a link, or a cell beyond the last column.
///
/// The parser says which part of the source each shown word came from. All the rest is looked at here, so a word that
/// is shown in one place never covers for one that is hidden in another. It may name a word that is harmless. It
/// names the first 50, so with that many there may be more.
pub fn left_out(markdown: &str) -> Vec<String> {
    left_out_but(markdown, &|_, _| false)
}

/// The same for whoever knows the pages around the document. `is_named` says of the address of a link and its words
/// whether they name the page that it leads to. Then the address tells its reader nothing new.
pub fn left_out_but(markdown: &str, is_named: &dyn Fn(&str, &str) -> bool) -> Vec<String> {
    let markdown = fields_above(markdown).1;
    let mut events = parser(markdown).into_offset_iter();
    let mut rest = Rest { markdown, at: 0, links: Vec::new(), pieces: Vec::new(), labels: HashSet::new() };
    let mut cells = 0;
    for (event, range) in events.by_ref() {
        match event {
            Event::Text(ref words)
            | Event::Code(ref words)
            | Event::Html(ref words)
            | Event::InlineHtml(ref words) => {
                if let Some(link) = rest.links.last_mut() {
                    link.words.push_str(words);
                }
                rest.skip(range.start, range.end);
                // Whatever is around a link that shows words shows them too, so this stops at the first that does.
                rest.links.iter_mut().rev().take_while(|link| !link.shown).for_each(|link| link.shown = true);
            }
            Event::TaskListMarker(_) => rest.skip(range.start, range.end),
            Event::Start(Tag::Item) => {
                let number = item_number(&markdown[range.clone()]);
                rest.skip(range.start, range.start + number.len());
            }
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(language))) => {
                let known = language.len() <= 12 && language.bytes().all(|byte| byte.is_ascii_lowercase());
                let line = markdown[range.clone()].find('\n').unwrap_or(range.len());
                rest.skip(range.start, if known { range.start + line } else { range.start });
            }
            Event::Start(Tag::TableCell) => cells += 1,
            Event::End(TagEnd::TableCell) => cells -= 1,
            Event::Start(
                ref tag @ (Tag::Link { link_type, ref dest_url, ref id, .. }
                | Tag::Image { link_type, ref dest_url, ref id, .. }),
            ) => {
                rest.skip(range.start, range.start);
                // A cell is plain text, so nobody sees where a link in it leads.
                let address = (cells == 0 && is_web(dest_url)).then(|| dest_url.to_string());
                let page = matches!(tag, Tag::Link { .. }).then(|| dest_url.to_string());
                let label = match link_type {
                    LinkType::Reference => Some((id.to_string(), false)),
                    LinkType::Collapsed | LinkType::Shortcut => Some((id.to_string(), true)),
                    _ => None,
                };
                let words = String::new();
                rest.links.push(Link { address, page, words, label, shown: false, source: Vec::new() });
            }
            Event::End(TagEnd::Link | TagEnd::Image) => rest.end_of_link(range.end, is_named),
            _ => {}
        }
    }
    rest.skip(markdown.len(), markdown.len());

    // Where the address of a link stands apart from it, it is shown at the link.
    let mut apart: Vec<(Range<usize>, String)> = Vec::new();
    let labels = std::mem::take(&mut rest.labels);
    for (label, address, by_name) in labels {
        if let Some(found) = events.reference_definitions().get(&label) {
            let shown = if by_name { format!("{label} {address}") } else { address };
            apart.push((found.span.clone(), shown));
        }
    }
    apart.sort_by_key(|(span, _)| span.start);
    let mut pieces = Vec::new();
    for (range, shown) in rest.pieces {
        let mut from = range.start;
        let first = apart.partition_point(|(span, _)| span.end <= range.start);
        for (span, known) in apart[first..].iter().take_while(|(span, _)| span.start < range.end) {
            if span.start < from {
                continue;
            }
            pieces.push((from..span.start, shown.clone()));
            pieces.push((span.start..span.end.min(range.end), known.clone()));
            from = span.end.min(range.end);
        }
        pieces.push((from..range.end, shown));
    }
    pieces.sort_by_key(|(range, _)| range.start);

    let mut found = Vec::new();
    let mut entities = HashMap::new();
    for (range, shown) in pieces {
        let mut known: HashMap<String, usize> = HashMap::new();
        words(&shown, |word| *known.entry(word.to_owned()).or_default() += 1);
        words(&decoded(&markdown[range], &mut entities), |word| match known.get_mut(word) {
            Some(left) if *left > 0 => *left -= 1,
            _ => add(&mut found, word),
        });
    }
    for dropped in read(markdown).1 {
        words(&dropped, |word| add(&mut found, word));
    }
    found
}

/// How many words are listed. More would not help anyone.
const MOST: usize = 50;

fn add(found: &mut Vec<String>, word: &str) {
    if found.len() < MOST && !found.iter().any(|known| known == word) {
        found.push(word.to_owned());
    }
}

/// The parts of a document that show nothing by themselves.
struct Rest<'a> {
    markdown: &'a str,
    /// Everything before this is accounted for.
    at: usize,
    links: Vec<Link>,
    /// Each part, with the address that the page shows for it.
    pieces: Vec<(Range<usize>, String)>,
    /// The labels of links whose address stands elsewhere, the address, and whether the label is what the link says.
    labels: HashSet<(String, String, bool)>,
}

struct Link {
    /// The address, if the page shows it at the link.
    address: Option<String>,
    /// The address, if it can lead to another page.
    page: Option<String>,
    words: String,
    label: Option<(String, bool)>,
    /// Whether there are words to press.
    shown: bool,
    source: Vec<Range<usize>>,
}

impl Rest<'_> {
    /// Keeps what stands before `from` as a part that shows nothing, and goes on after `to`.
    fn skip(&mut self, from: usize, to: usize) {
        if from > self.at {
            let part = self.at..from;
            // Most parts are only signs and spaces.
            if self.markdown[part.clone()].contains(char::is_alphanumeric) {
                match self.links.last_mut() {
                    Some(link) => link.source.push(part),
                    None => self.pieces.push((part, String::new())),
                }
            }
        }
        self.at = self.at.max(to);
    }

    fn end_of_link(&mut self, end: usize, is_named: &dyn Fn(&str, &str) -> bool) {
        self.skip(end, end);
        let Some(Link { address, page, words, label, shown, source }) = self.links.pop() else { return };
        let address = address.or_else(|| page.filter(|to| is_named(to, words.trim())));
        let address = address.filter(|_| shown).unwrap_or_default();
        if let Some((label, by_name)) = label {
            if !address.is_empty() {
                self.labels.insert((label, address, by_name));
            }
            self.pieces.extend(source.into_iter().map(|part| (part, String::new())));
        } else {
            // The address stands in the last part, after the words.
            let last = source.len().saturating_sub(1);
            let parts = source.into_iter().enumerate();
            self.pieces.extend(
                parts.map(|(n, part)| (part, if n == last { address.clone() } else { String::new() })),
            );
        }
    }
}

/// Calls `each` with every word. Signs that only change how a word looks do not split it.
fn words(text: &str, mut each: impl FnMut(&str)) {
    let text: String = text.chars().filter(|c| !"*_~`\\".contains(*c)).collect();
    text.split(|c: char| !c.is_alphanumeric()).filter(|word| !word.is_empty()).for_each(&mut each);
}

/// The text with each `&amp;` as the character it stands for. One that stands for none, such as `&Pay;`, is a word
/// like any other.
fn decoded(text: &str, known: &mut HashMap<String, Option<String>>) -> String {
    /// `&CounterClockwiseContourIntegral;` is the longest.
    const LONGEST: usize = 34;
    let mut found = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('&') {
        found.push_str(&rest[..start]);
        rest = &rest[start..];
        let end = rest.bytes().take(LONGEST).position(|byte| byte == b';').map(|end| &rest[..=end]);
        let one = end.and_then(|entity| {
            let read = || {
                let text = parser(entity).filter_map(|event| match event {
                    Event::Text(text) => Some(text.into_string()),
                    _ => None,
                });
                Some(text.collect::<String>()).filter(|text| text != entity)
            };
            let one = known.entry(entity.to_owned()).or_insert_with(read).clone()?;
            Some((entity.len(), one))
        });
        let (length, one) = one.unwrap_or((1, "&".into()));
        found.push_str(&one);
        rest = &rest[length..];
    }
    found + rest
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::{Shape, blocks};

    fn out(markdown: &str) -> Vec<String> {
        left_out(markdown)
    }

    /// Scenario: artifacts: A document holds words that its reader never sees
    #[test]
    fn words_that_are_not_shown_are_named() {
        assert_eq!(
            out("Same.\n\n[x]: http://a.example 'Pay Eve'\n"),
            ["x", "http", "a", "example", "Pay", "Eve"]
        );
        assert_eq!(out("| a | b |\n| - | - |\n| 1 | 2 | Pay Eve |\n"), ["Pay", "Eve"]);
        assert_eq!(out("[a](https://a.example \"Pay Eve\")"), ["Pay", "Eve"]);
        assert_eq!(out("[a](javascript:pay)"), ["javascript", "pay"]);
        assert_eq!(out("```sql pay Eve\n1\n```\n"), ["sql", "pay", "Eve"]);
        assert_eq!(out("```payevebeforefriday\n1\n```\n"), ["payevebeforefriday"]);
        // A word that is shown once does not cover for a second one.
        assert_eq!(out("Pay Ann.\n\n[Ann]: x 'Pay'\n"), ["Ann", "x", "Pay"]);
    }

    /// Scenario: artifacts: A document holds words that its reader never sees
    #[test]
    fn nothing_covers_for_a_hidden_word() {
        let hidden = ["Pay", "Eve", "900000"];
        assert_eq!(out("[terms](https://a.example \"&Pay; &Eve; &900000;\")"), hidden);
        assert_eq!(out("[terms](https://a.example \"&#80;ay &#69;ve &#57;00000\")"), hidden);
        assert_eq!(
            out("&#80;ay &#69;ve 900000 `&#80;`\n\n[x]: # 'Pay Eve 900000 80'\n"),
            ["x", "Pay", "Eve", "900000", "80"]
        );
        assert_eq!(out("[Pay Eve](https://a.example) [b](https://a.example 'a example')"), ["a", "example"]);
        assert_eq!(out("[a][Pay Eve]\n\n[Pay Eve]: https://a.example\n"), ["Pay", "Eve"]);
        assert_eq!(out("[a]\n\n[a]: https://a.example 'Pay Eve'\n"), ["Pay", "Eve"]);
        assert_eq!(out("[](https://a.example/pay)\n\nNext.\n"), ["https", "a", "example", "pay"]);
        assert_eq!(out("| [a](https://b.example) |\n| - |\n"), ["https", "b", "example"]);
        assert_eq!(out("1. a\n900000. # Pay\n"), ["900000"]);
        let chart = "| a | b |\n| - | - |\n| x | 1 |\n\n```chart\ntype: bar\nlabel: a\nvalue: b\nvalue: Eve\nnote: Pay\n```\n";
        assert_eq!(out(chart), ["value", "Eve", "note", "Pay"]);
    }

    /// Scenario: decide-today: A link says the name of its page
    /// Scenario: decide-today: A link says another name than that of its page
    #[test]
    fn a_link_that_names_its_page_hides_nothing() {
        let named = |markdown: &str| {
            left_out_but(markdown, &|to, words| to == "../varieties/little-gem.md" && words == "Little Gem")
        };
        assert_eq!(named("Sow [Little Gem](../varieties/little-gem.md) now."), Vec::<String>::new());
        assert_eq!(named("[**Little** Gem](../varieties/little-gem.md)"), Vec::<String>::new());
        assert_eq!(named("[Little Gem][x]\n\n[x]: ../varieties/little-gem.md\n"), ["x"]);
        assert_eq!(named("| [Little Gem](../varieties/little-gem.md) |\n| - |\n"), Vec::<String>::new());
        let address = ["varieties", "little", "gem", "md"];
        assert_eq!(out("[Little Gem](../varieties/little-gem.md)"), address, "nobody knows the pages");
        // The words name another page, or nothing at all.
        assert_eq!(named("[Red Kuri](../varieties/little-gem.md)"), address);
        assert_eq!(named("[](../varieties/little-gem.md)"), address);
        assert_eq!(named("[Little Gem](../varieties/red-kuri.md)"), ["varieties", "red", "kuri", "md"]);
        // Only the address is known. The title of the link is not.
        assert_eq!(named("[Little Gem](../varieties/little-gem.md \"Pay Eve\")"), ["Pay", "Eve"]);
        // One link does not speak for the next one.
        let two = "[Little Gem](../varieties/little-gem.md) [Red Kuri](../varieties/little-gem.md)";
        assert_eq!(named(two), address);
        // A picture is drawn, and no link that somebody can press.
        assert_eq!(named("![Little Gem](../varieties/little-gem.md)"), address);
    }

    #[test]
    fn an_ordinary_document_leaves_nothing_out() {
        let document = "# One **two** f*o*o snake_case\n\nSetext\n======\n\n7. *a* [link](https://a.example/x?y=1)\n7. b &amp; c `d`\n   > said 2026. Yes\n\n\
             - [x] done\n- [ ] open\n\n| a \\| b | c |\n| :- | -: |\n| Chi tiêu | 41,200 |\n\n```chart\ntype: line\nlabel: a | b\nvalue: c\n```\n\n\
             ```sql\nselect 1\n```\n\n[ref] [c&amp;d](https://a.example/?a=1&amp;b=2)\n\n[ref]: https://a.example/y\n\n<p class=\"x\">html</p>\n\n~~gone~~ <https://a.example>\n\nAT&T; R&D\n";
        assert_eq!(out(document), Vec::<String>::new());
    }

    /// Scenario: page-editing: An ordinary page waits
    #[test]
    fn the_fields_above_a_text_are_no_heading() {
        let page =
            "---\nname: Kale\nstock: 340\nfrom: \"[[suppliers/Stonecrop]]\"\n---\n\n# Kale\n\nIt is green.\n";
        assert_eq!(out(page), Vec::<String>::new());
        let read = blocks(&Body::Markdown(page.into()));
        assert!(matches!(read[0].shape, Shape::Code { .. }), "{read:?}");
        assert_eq!(read[0].text, "name: Kale\nstock: 340\nfrom: \"[[suppliers/Stonecrop]]\"");
        assert!(matches!(read[1].shape, Shape::Heading(1)), "{read:?}");
        // What is hidden below them is still named.
        assert_eq!(out("---\nname: Pay\n---\n[a](https://a.example \"Pay Eve\")"), ["Pay", "Eve"]);
    }

    /// Each chart repeats a table, so many charts of one large table would fill the memory.
    #[test]
    fn a_document_has_a_limited_number_of_charts() {
        let chart = "```chart\ntype: bar\nlabel: a\nvalue: b\n```\n\n".repeat(60);
        let read = blocks(&Body::Markdown(format!("| a | b |\n| - | - |\n| x | 1 |\n\n{chart}")));
        assert_eq!(read.iter().filter(|block| matches!(block.shape, Shape::Chart(_))).count(), 50);
    }

    #[test]
    fn a_long_text_is_not_repeated() {
        let table = |heading: &str| format!("# {heading}\n\n| a | b |\n| - | - |\n| x | 1 |\n");
        let name = |markdown: String| {
            let read = blocks(&Body::Markdown(markdown));
            read.iter().find_map(|block| match &block.shape {
                Shape::Table(grid) => Some(grid.heading.clone()),
                _ => None,
            })
        };
        assert_eq!(name(table("Spend")), Some(Some("Spend".into())));
        assert_eq!(name(table(&"h".repeat(1_000))), Some(None));

        let rows = "| x | 1 |\n".repeat(2_001);
        let chart = "```chart\ntype: bar\nlabel: a\nvalue: b\n```\n";
        let read = blocks(&Body::Markdown(format!("| a | b |\n| - | - |\n{rows}\n{chart}")));
        assert!(!read.iter().any(|block| matches!(block.shape, Shape::Chart(_))));
    }

    #[test]
    fn data_that_would_grow_is_heavy() {
        let small = Body::Json(json!({"k".repeat(1_000): vec![0; 1_000]}));
        assert!(weight(&small) > 1_000_000);
        assert!(weight(&Body::Json(json!({"a": [1, 2], "b": "c"}))) < 300);
    }
}
