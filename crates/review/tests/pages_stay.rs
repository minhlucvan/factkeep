//! Every page that people wrote for this repository, opened and saved in an editor.

#[allow(clippy::unwrap_used, reason = "this only runs in tests")]
#[path = "../../core/src/editing/pages.rs"]
mod pages;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use factkeep_core::{Kind, Left, Line, Says, parts, saved};
use factkeep_review::{from_editor, to_editor};
use serde_json::json;

#[allow(clippy::unwrap_used, reason = "this only runs in tests")]
fn files(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, found);
        } else if path.extension().is_some_and(|end| end == "md") {
            found.push(path);
        }
    }
}

#[test]
fn the_pages_of_this_repository_stay_as_they_are() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut found = Vec::new();
    files(&root.join("knowledge"), &mut found);
    files(&root.join("docs"), &mut found);
    assert!(found.len() > 200, "only {} pages", found.len());
    for path in found {
        let text = fs::read_to_string(&path).unwrap();
        let read = parts(&text);
        let same: Vec<Left> = (0..read.len()).map(Left::Same).collect();
        assert!(saved(&text, &same).unwrap() == text, "{}", path.display());
        // The same on the way through the shape that an editor in the browser takes.
        let shown = to_editor(&text)["content"].as_array().unwrap().clone();
        let sent = shown.into_iter().enumerate().map(|(number, node)| json!({"was": number, "node": node}));
        assert!(from_editor(&text, &sent.collect()).unwrap() == text, "{}", path.display());
        let kinds = read.into_iter().map(|part| part.kind);
        let anew: Vec<Left> = kinds.enumerate().map(|(number, kind)| Left::New(Some(number), kind)).collect();
        assert!(saved(&text, &anew).unwrap() == text, "{}", path.display());
        for left in anew {
            // Else a person would read the source of a part, and no other test would say so.
            let Left::New(_, Kind::AsIs(text)) = left else { continue };
            assert!(text.starts_with(['<', '[']), "{}: a part is unknown: {text}", path.display());
        }
    }
}

/// The shape for the browser takes boxes apart. What comes back is what the parts themselves would have written.
#[test]
fn odd_pages_come_back_from_the_browser_as_they_went() {
    let mut dice = pages::Dice(0x0b0c_5e5f);
    let mut boxes = 0;
    let single = pages::PIECES.iter().map(|piece| (*piece).to_owned());
    for text in single.chain((0..3_000).map(|_| pages::page(&mut dice))).collect::<Vec<_>>() {
        let doc = to_editor(&text);
        boxes += doc.to_string().matches("\"tone\"").count();
        let nodes = doc["content"].as_array().cloned().unwrap_or_default().into_iter().enumerate();
        let sent = nodes.map(|(number, node)| json!({"was": number, "node": node}));
        let kinds = parts(&text).into_iter().map(|part| part.kind).enumerate();
        // A heading of several lines comes back as one line, and that is no matter of boxes.
        let kinds = kinds.map(|(number, kind)| match kind {
            Kind::Heading(level, mut line) => {
                for word in &mut line.words {
                    if matches!(word.says, Says::Wrap | Says::Break) {
                        word.says = Says::Text(" ".into());
                    }
                }
                (number, Kind::Heading(level, line))
            }
            kind => (number, kind),
        });
        let anew: Vec<Left> = kinds.map(|(number, kind)| Left::New(Some(number), kind)).collect();
        assert_eq!(from_editor(&text, &sent.collect()).unwrap(), saved(&text, &anew).unwrap(), "{text:?}");
    }
    assert!(boxes > 300, "only {boxes} boxes");
}

#[test]
fn a_page_cannot_take_long() {
    let started = Instant::now();
    // Longer than any book, with one part emptied of its words.
    let long =
        "A line of words, with *some* and a [link](https://example.com).\n\n- one\n- two\n\n".repeat(10_000);
    let signs = ["[".repeat(50_000), "*a **b ".repeat(10_000), "|a".repeat(20_000), ">".repeat(50_000), long];
    for text in signs {
        let count = parts(&text).len();
        let mut left: Vec<Left> = (0..count).map(Left::Same).collect();
        assert!(saved(&text, &left).unwrap() == text);
        left[count - 1] = Left::New(Some(count - 1), Kind::Heading(1, Line::default()));
        assert!(saved(&text, &left).unwrap().trim_end().ends_with('#'));
    }
    assert!(started.elapsed().as_secs() < 30, "it took {:?}", started.elapsed());
}

/// Scenario: page-parts: Another part of the page is changed
#[test]
fn pages_with_parts_and_tabs_stay_as_they_are() {
    let mut dice = pages::Dice(0x7ab_5e5f);
    let (mut shown, mut tabs) = (0, 0);
    for _ in 0..3_000 {
        let mut text = String::from("Before.\n\n");
        for _ in 0..=dice.below(6) {
            let these = if dice.below(2) == 0 { pages::PARTS } else { pages::PIECES };
            text.push_str(dice.of(these));
            text.push_str("\n\n");
        }
        let doc = to_editor(&text);
        let nodes = doc["content"].as_array().cloned().unwrap_or_default();
        let count = nodes.len();
        shown += nodes.iter().filter(|node| node["type"] == "part").count();
        tabs += nodes.iter().filter(|node| node["attrs"]["tab"] == true).count();
        // Only the first paragraph is another one.
        let first =
            json!({"was": 0, "node": {"type": "paragraph", "content": [{"type": "text", "text": "New."}]}});
        let left: Vec<_> =
            [first].into_iter().chain((1..count).map(|number| json!({"same": number}))).collect();
        assert_eq!(from_editor(&text, &json!(left)).unwrap(), text.replacen("Before.", "New.", 1));
        // Every part and tab is written anew, and is still the same.
        let left = nodes.into_iter().enumerate().map(|(number, node)| {
            let is_ours = node["type"] == "part" || node["attrs"]["tab"] == true;
            if is_ours { json!({"was": number, "node": node}) } else { json!({"same": number}) }
        });
        let left: Vec<_> = left.collect();
        let anew = from_editor(&text, &json!(left)).unwrap();
        let parts = |doc: &serde_json::Value| {
            let nodes = doc["content"].as_array().cloned().unwrap_or_default();
            nodes
                .into_iter()
                .filter(|node| node["type"] == "part" || node["attrs"]["tab"] == true)
                .collect::<Vec<_>>()
        };
        assert_eq!(parts(&to_editor(&anew)), parts(&doc), "{text:?}\n{anew:?}");
    }
    assert!(shown > 1_000 && tabs > 1_000, "only {shown} parts and {tabs} tabs");
}
