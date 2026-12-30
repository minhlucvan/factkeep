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

/// A box keeps its own word, and what stands between its title and its words. So an editor gives back what it got.
#[test]
fn a_box_and_a_part_that_opens_have_a_shape_of_their_own() {
    let text = |words: &str| json!({"type": "text", "text": words});
    let paragraph = |words: &str| json!({"type": "paragraph", "content": [text(words)]});
    let title = |words: &str| json!({"type": "boxTitle", "content": [text(words)]});
    let page = "> [!note]\n> Milk\n>\n> - [ ] Oat\n\n> [!tip|pink]- Hours\n>\n> 9 to 5\n\n> [!Our own]+\n\n- > [!warning] Hot  \n  > now\n";
    let list = json!({"type": "bulletList", "content": [{"type": "listItem", "attrs": {"done": false}, "content": [paragraph("Oat")]}]});
    assert_eq!(
        part(page, 0),
        json!({"type": "callout", "attrs": {"word": "note", "tone": "blue", "fold": null, "next": "wrap"}, "content": [paragraph("Milk"), list]})
    );
    assert_eq!(
        part(page, 1),
        json!({"type": "toggle", "attrs": {"word": "tip|pink", "tone": "pink", "fold": "closed", "next": null}, "content": [title("Hours"), paragraph("9 to 5")]})
    );
    // It has a place for a title, also without one. Nobody knows its word, so it looks like a note.
    assert_eq!(
        part(page, 2),
        json!({"type": "toggle", "attrs": {"word": "Our own", "tone": "blue", "fold": "open", "next": null}, "content": [{"type": "boxTitle"}]})
    );
    let inner = &part(page, 3)["content"][0]["content"][0];
    assert_eq!((&inner["type"], &inner["attrs"]["next"]), (&json!("callout"), &json!("break")));
    assert_eq!(inner["content"], json!([title("Hot"), paragraph("now")]));
    assert_eq!(all_sent_back(page), page);
    // An ordinary part that opens has no colour, as in the design.
    assert_eq!(part("> [!note]- Hours\n", 0)["attrs"]["tone"], Value::Null);
    assert_eq!(part("> \\[!note] no box\n", 0)["type"], "blockquote");
}

#[test]
fn an_empty_page_has_an_empty_list_of_parts() {
    assert_eq!(to_editor(""), json!({"type": "doc", "content": []}));
}

#[test]
fn a_new_box_is_written_and_a_bad_one_is_refused() {
    let written = |node: Value| from_editor("Tea\n", &json!([{"same": 0}, {"node": node}]));
    let words = json!({"type": "paragraph", "content": [{"type": "text", "text": "Close the door."}]});
    let title = |content: Value| json!({"type": "boxTitle", "content": content});
    let new = json!({"type": "callout", "attrs": {"word": "note|grey", "tone": "grey", "fold": null, "next": "wrap"}, "content": [words]});
    assert_eq!(written(new).unwrap(), "Tea\n\n> [!note|grey]\n> Close the door.\n");
    let two =
        json!([{"type": "text", "text": "The"}, {"type": "hardBreak"}, {"type": "text", "text": "alarm"}]);
    let new = json!({"type": "toggle", "attrs": {"word": "note", "fold": "closed", "next": "wrap"}, "content": [title(two), words]});
    assert_eq!(written(new).unwrap(), "Tea\n\n> [!note]- The alarm\n> Close the door.\n");
    let empty = json!({"type": "toggle", "attrs": {"word": "note", "fold": "closed", "next": "wrap"}, "content": [{"type": "boxTitle"}, {"type": "paragraph"}]});
    assert_eq!(written(empty).unwrap(), "Tea\n\n> [!note]-\n");
    let bad = json!({"type": "callout", "attrs": {"word": "a]b"}, "content": [words]});
    assert!(written(bad).unwrap_err().contains("`a]b`"));
    // Its title has one place.
    assert!(written(title(json!([]))).unwrap_err().contains("`boxTitle`"));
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
        ("> [!note|pay Eve]- Tea\n> Pay Ann\n", vec!["pay Eve", "Pay Ann"]),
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

/// Scenario: page-parts: A table between two paragraphs
/// Scenario: page-parts: A page with two tabs
#[test]
fn a_part_and_a_tab_have_a_shape_of_their_own() {
    let page = "Before.\n\n[All varieties](/varieties \"part: table; kind: variety; view: Board\")\n\n## Selling <!-- tab -->\n\n### Prices\n\n[Tasks](#  'part:tasks; whole')\n\nGrowing <!--tab-->\n---\n";
    let text = |words: &str| json!({"type": "text", "text": words});
    assert_eq!(
        part(page, 1),
        json!({"type": "part", "attrs": {"show": "table", "to": "/varieties", "title": "All varieties", "kind": "variety", "view": "Board", "whole": false}})
    );
    assert_eq!(
        part(page, 2),
        json!({"type": "heading", "attrs": {"level": 2, "tab": true}, "content": [text("Selling")]})
    );
    assert_eq!(part(page, 3), json!({"type": "heading", "attrs": {"level": 3}, "content": [text("Prices")]}));
    assert_eq!(
        part(page, 4)["attrs"],
        json!({"show": "tasks", "to": "#", "title": "Tasks", "kind": null, "view": null, "whole": true})
    );
    assert_eq!(part(page, 5)["attrs"], json!({"level": 2, "tab": true}));
    // Whoever changes the first paragraph changes no other byte.
    let first = json!({"was": 0, "node": {"type": "paragraph", "content": [text("New.")]}});
    let left: Vec<Value> = [first].into_iter().chain((1..6).map(|number| json!({"same": number}))).collect();
    assert_eq!(from_editor(page, &json!(left)).unwrap(), page.replace("Before.", "New."));
}

/// Scenario: views: Two pages, two limits
#[test]
fn a_view_on_a_page_goes_to_the_editor_and_back() {
    let page = "Tea.\n\n[What to order](/views/what-to-order \"part: view; below: 600\")\n";
    let node = part(page, 1);
    assert_eq!(
        node["attrs"],
        json!({"show": "view", "to": "/views/what-to-order", "title": "What to order", "kind": null, "view": null, "whole": false, "set": {"below": "600"}})
    );
    let with = |set: Value| {
        let mut node = node.clone();
        node["attrs"]["set"] = set;
        from_editor("Tea.\n", &json!([{"same": 0}, {"node": node}]))
    };
    assert_eq!(with(json!({"below": 600})).unwrap(), page);
    assert_eq!(with(Value::Null).unwrap(), page.replace("; below: 600", ""));
    assert!(with(json!({"below": ["600"]})).unwrap_err().contains("a word, a number"));
}

/// Scenario: page-parts: A title that nobody here knows
#[test]
fn a_title_that_nobody_here_knows_stays_a_link() {
    let page = "[Old](/a \"part: chart; view: Board\")\n\n> [In a box](/a \"part: table\")\n>\n> # Tea <!-- tab -->\n";
    assert_eq!(part(page, 0)["type"], "paragraph");
    assert!(!to_editor(page).to_string().contains("\"part\""));
    assert_eq!(all_sent_back(page), page);
}

/// Scenario: page-parts: A new part is read again
#[test]
fn a_new_part_and_a_new_tab_are_written() {
    let new = |node: Value| from_editor("Tea.\n", &json!([{"same": 0}, {"node": node}]));
    let node = json!({"type": "part", "attrs": {"show": "table", "to": "/a", "title": "A \"b\" [c]", "kind": null, "view": "x; y", "whole": false}});
    let page = new(node.clone()).unwrap();
    assert_eq!(page, "Tea.\n\n[A \"b\" [c]](/a \"part: table; view: x%3B y\")\n");
    assert_eq!(part(&page, 1), node);
    let tab = json!({"type": "heading", "attrs": {"level": 2, "tab": true}, "content": [{"type": "text", "text": "Growing"}]});
    assert_eq!(new(tab).unwrap(), "Tea.\n\n## Growing <!-- tab -->\n");
    let with = |name: &str, value: Value| {
        let mut node = node.clone();
        node["attrs"][name] = value;
        new(node.clone()).unwrap_err()
    };
    assert!(with("show", json!("chart")).contains("`table`, `tasks` or `pages`"));
    assert!(with("to", json!("")).contains("place"));
    let inside = json!({"type": "blockquote", "content": [node]});
    assert!(new(inside).unwrap_err().contains("by itself"));
}
