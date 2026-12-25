use std::collections::HashMap;

use factkeep_contract::{Body, Value};

use super::{Block, Shape, Style};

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
        Body::Html(_) | Body::File(_) => 0,
    }
}

/// The words in the source of a document that its blocks do not show, each once. Markdown drops some words without
/// a sign, such as the title of a link, or a cell beyond the last column.
///
/// It may name a word that is harmless. It names the first 50, so with that many there may be more.
pub fn left_out(markdown: &str, blocks: &[Block]) -> Vec<String> {
    let mut shown: HashMap<String, usize> = HashMap::new();
    let mut show = |text: &str| words(text, |word| *shown.entry(word.to_owned()).or_default() += 1);
    for block in blocks {
        show(&block.text);
        for mark in &block.marks {
            if let Style::Link(address) = &mark.style {
                show(address);
            }
        }
        match &block.shape {
            Shape::Item { marker, .. } if marker == "☑" => show("x"),
            Shape::Table(grid) => {
                grid.columns.iter().chain(grid.rows.iter().flatten()).for_each(|cell| show(cell))
            }
            Shape::Chart(chart) => {
                show(if chart.line { "type line label value" } else { "type bar label value" });
                show(&chart.label);
                show(&chart.value);
            }
            _ => {}
        }
    }
    let mut found: Vec<String> = Vec::new();
    for line in markdown.lines() {
        words(&without_entities(content(line)), |word| match shown.get_mut(word) {
            Some(left) if *left > 0 => *left -= 1,
            _ if !found.iter().any(|known| known == word) && found.len() < MOST => {
                found.push(word.to_owned())
            }
            _ => {}
        });
    }
    found
}

/// How many words are listed. More would not help anyone.
const MOST: usize = 50;

/// Calls `each` with every word. Signs that only change how a word looks do not split it.
fn words(text: &str, mut each: impl FnMut(&str)) {
    let text: String = text.chars().filter(|c| !"*_~`\\".contains(*c)).collect();
    text.split(|c: char| !c.is_alphanumeric()).filter(|word| !word.is_empty()).for_each(&mut each);
}

/// A line without the number of a list item, which is counted anew, and without the language of a code block.
fn content(line: &str) -> &str {
    let mut rest = line.trim_start_matches(|c: char| c.is_whitespace() || c == '>');
    if let Some(language) = rest.strip_prefix("```") {
        let known = language.len() <= 12 && language.bytes().all(|byte| byte.is_ascii_lowercase());
        return if known { "" } else { language };
    }
    loop {
        let digits = rest.trim_start_matches(|c: char| c.is_ascii_digit());
        let number = digits.len() < rest.len() && rest.len() - digits.len() <= 9;
        let after = if number { digits.strip_prefix(['.', ')']) } else { rest.strip_prefix(['-', '+', '*']) };
        match after.filter(|after| after.starts_with(' ')) {
            Some(after) => rest = after.trim_start(),
            None => return rest,
        }
    }
}

/// `a &amp; b` is shown as `a & b`.
fn without_entities(line: &str) -> String {
    let mut found = String::new();
    let mut parts = line.split('&');
    found.push_str(parts.next().unwrap_or_default());
    for part in parts {
        let end = part.find(';').filter(|end| {
            *end <= 8 && part[..*end].chars().all(|c| c.is_ascii_alphanumeric() || c == '#') && *end > 1
        });
        found.push(' ');
        found.push_str(end.map_or(part, |end| &part[end + 1..]));
    }
    found
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::blocks;

    fn out(markdown: &str) -> Vec<String> {
        left_out(markdown, &blocks(&Body::Markdown(markdown.into())))
    }

    /// Scenario: works: A document holds words that its reader never sees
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

    #[test]
    fn an_ordinary_document_leaves_nothing_out() {
        let document = "# One **two** f*o*o snake_case\n\nSetext\n======\n\n7. *a* [link](https://a.example/x?y=1)\n7. b &amp; c `d`\n   > said 2026. Yes\n\n\
             - [x] done\n- [ ] open\n\n| a \\| b | c |\n| :- | -: |\n| Chi tiêu | 41,200 |\n\n```chart\ntype: line\nlabel: a | b\nvalue: c\n```\n\n\
             ```sql\nselect 1\n```\n\n<p class=\"x\">html</p>\n\n~~gone~~ <https://a.example>\n\nAT&T; R&D\n";
        assert_eq!(out(document), Vec::<String>::new());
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
