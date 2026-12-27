//! A page on its way to an editor in the browser and back.

use factkeep_review::{from_editor, to_editor};
use serde_json::{Value, json};

fn part(page: &str, number: usize) -> Value {
    to_editor(page)["content"][number].clone()
}

#[allow(clippy::unwrap_used, reason = "this only runs in tests")]
/// Sends the page back as an editor does that marks each part as changed.
fn all_sent_back(page: &str) -> String {
    let parts = to_editor(page)["content"].as_array().unwrap().clone();
    let left = parts.into_iter().enumerate().map(|(number, node)| json!({"was": number, "node": node}));
    from_editor(page, &left.collect()).unwrap()
}

#[test]
fn each_part_has_the_shape_that_the_editor_knows() {
    let page = "---\na: 1\n---\n## Tea *now*\n\n- [x] done\n- open\n\n3. three\n\n> so\n\n```sh\nls\n```\n\n|a|b|\n|-|-:|\n|1||\n\n---\n\n<b>x</b> [y](https://example.com \"z\")\\\n`c`\n\n<div>\n";
    let text = |words: &str| json!({"type": "text", "text": words});
    let paragraph = |words: &str| json!({"type": "paragraph", "content": [text(words)]});
    assert_eq!(part(page, 0), json!({"type": "front", "attrs": {"text": "---\na: 1\n---"}}));
    let now = json!({"type": "text", "text": "now", "marks": [{"type": "italic"}]});
    assert_eq!(
        part(page, 1),
        json!({"type": "heading", "attrs": {"level": 2}, "content": [text("Tea "), now]})
    );
    let item = |done: Value, words: &str| json!({"type": "listItem", "attrs": {"done": done}, "content": [paragraph(words)]});
    assert_eq!(
        part(page, 2),
        json!({"type": "bulletList", "content": [item(json!(true), "done"), item(Value::Null, "open")]})
    );
    assert_eq!(
        part(page, 3),
        json!({"type": "orderedList", "attrs": {"start": 3}, "content": [item(Value::Null, "three")]})
    );
    assert_eq!(part(page, 4), json!({"type": "blockquote", "content": [paragraph("so")]}));
    assert_eq!(
        part(page, 5),
        json!({"type": "codeBlock", "attrs": {"language": "sh"}, "content": [text("ls")]})
    );
    let cell = |kind: &str, side: Value, inside: Value| json!({"type": kind, "attrs": {"side": side}, "content": [inside]});
    let empty = json!({"type": "paragraph"});
    assert_eq!(
        part(page, 6),
        json!({"type": "table", "content": [
            {"type": "tableRow", "content": [cell("tableHeader", Value::Null, paragraph("a")), cell("tableHeader", json!("right"), paragraph("b"))]},
            {"type": "tableRow", "content": [cell("tableCell", Value::Null, paragraph("1")), cell("tableCell", json!("right"), empty)]},
        ]})
    );
    assert_eq!(part(page, 7), json!({"type": "horizontalRule"}));
    let as_is = |words: &str| json!({"type": "asIsWords", "attrs": {"text": words}});
    let link = json!([{"type": "link", "attrs": {"href": "https://example.com", "title": "z"}}]);
    assert_eq!(
        part(page, 8)["content"],
        json!([as_is("<b>"), text("x"), as_is("</b>"), text(" "), {"type": "text", "text": "y", "marks": link},
               {"type": "hardBreak"}, {"type": "text", "text": "c", "marks": [{"type": "code"}]}])
    );
    assert_eq!(part(page, 9), json!({"type": "asIs", "attrs": {"text": "<div>"}}));
    assert_eq!(all_sent_back(page), page);
}

#[test]
fn a_line_that_cannot_be_broken_keeps_its_words() {
    let two =
        json!([{"type": "text", "text": "one"}, {"type": "hardBreak"}, {"type": "text", "text": "two"}]);
    let heading = json!([{"was": 0, "node": {"type": "heading", "attrs": {"level": 1}, "content": two}}]);
    assert_eq!(from_editor("# Tea\n", &heading).unwrap(), "# one two\n");
    let cell = |words: &str| {
        json!({"type": "tableCell", "content": [
        {"type": "paragraph", "content": [{"type": "text", "text": words}]}, {"type": "paragraph", "content": two}]})
    };
    let table =
        json!([{"node": {"type": "table", "content": [{"type": "tableRow", "content": [cell("a")]}]}}]);
    assert_eq!(from_editor("", &table).unwrap(), "| a one two |\n| --- |\n");
}

#[test]
fn what_no_editor_sends_is_refused_in_plain_words() {
    let node = |node: Value| from_editor("Tea\n", &json!([{"node": node}])).unwrap_err();
    assert!(node(json!({"type": "script"})).contains("`script`"));
    assert!(node(json!({"type": "heading"})).contains("level"));
    assert!(node(json!({"type": "paragraph", "content": [{"type": "text", "text": "a", "marks": [{"type": "style"}]}]})).contains("`style`"));
    assert!(from_editor("Tea\n", &json!([{"same": 4}])).unwrap_err().contains("open the page again"));
    assert!(from_editor("Tea\n", &json!([{"other": 4}])).unwrap_err().contains("same"));
    assert!(from_editor("Tea\n", &json!("Tea")).unwrap_err().contains("list"));
}

/// Scenario: page-editing: A yes covers more than the words
///
/// The page reads from this document what a yes covers besides the words, so nothing may be missing in it.
#[test]
fn nothing_hidden_is_missing_for_the_page() {
    for (page, hidden) in [
        ("[a](https://a.example \"Pay Eve\")", vec!["https://a.example", "Pay Eve"]),
        ("[a](javascript:pay)", vec!["javascript:pay"]),
        ("Same.\n\n[x]: http://a.example 'Pay Eve'\n", vec!["http://a.example", "Pay Eve"]),
        ("[a][x]\n\n[x]: https://a.example 'Pay Eve'\n", vec!["https://a.example", "Pay Eve"]),
        ("| a | b |\n| - | - |\n| 1 | 2 | Pay Eve |\n", vec!["Pay Eve"]),
        ("| [a](https://b.example 'Pay Eve') |\n| - |\n", vec!["https://b.example", "Pay Eve"]),
        ("```sql pay Eve\n1\n```\n", vec!["sql pay Eve"]),
        ("Milk <!-- Pay Eve --> tea.\n\n<!-- Pay Ann -->\n", vec!["Pay Eve", "Pay Ann"]),
        ("[](https://a.example/pay)\n\nNext.\n", vec!["https://a.example/pay"]),
        (
            "---\nname: Kale\n---\n\n![Pay Eve](https://a.example/x.png 'Pay Ann')\n",
            vec!["Pay Eve", "x.png", "Pay Ann"],
        ),
    ] {
        let shown = to_editor(page).to_string();
        for words in hidden {
            assert!(shown.contains(words), "{words:?} of {page:?} is missing in {shown}");
        }
    }
}
