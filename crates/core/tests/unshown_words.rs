//! Random documents, to find words that a reader never sees and that nobody is told about.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use factkeep_contract::Body;
use factkeep_core::{Shape, Style, blocks, left_out};

/// How many documents. The review of the app ran this with 1,500,000, and found nothing.
const ROUNDS: usize = 50_000;

/// Pieces of Markdown. `@` becomes a word of its own, so that each can be looked for, and `#N` a number.
const PIECES: &[&str] = &[
    "@ ",
    "@",
    "\n",
    "\n\n",
    "[",
    "]",
    "(",
    ")",
    "[a]",
    "[b]",
    "[a]: ",
    "[b]: ",
    "http://x.example/@ ",
    "https://y.example ",
    "\"@\"",
    "'@'",
    "\"",
    "'",
    "<",
    "> ",
    "- ",
    "1. ",
    "#N. ",
    "| ",
    "|\n| - |\n",
    "| a | b |\n| - | - |\n",
    "~~",
    "**",
    "`",
    "```",
    "```chart\n",
    "type: bar\n",
    "label: a\n",
    "value: b\n",
    "~~~ @\n",
    "&@;",
    "&amp;",
    "&#80;",
    "&#x41;",
    "\\",
    "![",
    "](",
    "!",
    "<!-- @ -->",
    "<b title=\"@\">",
    "</b>",
    "    ",
    "\t",
    "# ",
    "===\n",
    "---\n",
    "  \n",
    "[x] ",
    "- [x] @ ",
    "<http://z.example/@>",
    "a",
    "1 ",
    " {#@}",
    "[^a]",
    "[^a]: @",
    "$@$",
    "\r\n",
    "\r",
    "\u{a0}",
    "(<",
    "> [!NOTE]\n",
    "[@]: http://q.example\n",
    "[@]",
    "[@][a]",
    "[a][]",
];

/// Everything that a person sees of a document.
fn seen(document: &str) -> String {
    let mut seen = Vec::new();
    for block in blocks(&Body::Markdown(document.into())) {
        for mark in &block.marks {
            assert!(!mark.range.is_empty() && mark.range.end <= block.text.len(), "{document:?}");
            if let Style::Link(address) = &mark.style {
                seen.push(address.clone());
            }
        }
        match &block.shape {
            Shape::Table(grid) => seen.extend(grid.columns.iter().chain(grid.rows.iter().flatten()).cloned()),
            Shape::Item { marker, .. } => seen.push(marker.clone()),
            Shape::Chart(chart) => seen.extend([chart.label.clone(), chart.value.clone()]),
            _ => {}
        }
        seen.push(block.text);
    }
    seen.join(" ")
}

/// Scenario: artifacts: A document holds words that its reader never sees
#[test]
fn no_random_document_hides_a_word() {
    let mut state = 88_172_645_463_325_252_u64;
    let mut random = |below: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        usize::try_from(state % below as u64).unwrap()
    };
    let (mut looked_for, mut reported) = (0, 0);
    for _ in 0..ROUNDS {
        let (mut words, mut document) = (Vec::new(), String::new());
        for _ in 0..2 + random(12) {
            let piece = PIECES[random(PIECES.len())];
            let next = words.len();
            let (mark, word) = match piece {
                "#N. " => ("#N", format!("{}", 7_000 + next)),
                _ => ("@", format!("Zq{}k", 100 + next)),
            };
            document.push_str(&piece.replace(mark, &word));
            if piece.contains(mark) {
                words.push(word);
            }
        }
        let (seen, told) = (seen(&document), left_out(&document).join(" "));
        for word in &words {
            looked_for += 1;
            if told.contains(word.as_str()) {
                reported += 1;
            } else {
                let count = |text: &str| text.matches(word.as_str()).count();
                assert!(count(&seen) >= count(&document), "{word} is hidden in {document:?}");
            }
        }
    }
    // Else the test would look at nothing.
    assert!(looked_for > ROUNDS && reported > ROUNDS / 100, "{looked_for} words, {reported} reported");
}
