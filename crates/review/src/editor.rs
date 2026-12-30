//! A page in the shape that an editor in the browser takes and gives back.
//!
//! The names are those of Tiptap. Three are ours: `asIs` for what the editor does not know, `front` for the fields
//! above the text, and `part` for a part that shows other pages. The number of a part is its place in the document.

use factkeep_core::{
    Boxed, Fold, Item, Kind, Left, Line, Look, PagePart, Part, Row, Says, Shows, Side, Word, as_tab, boxed,
    parts, saved, tab_of, tone,
};
use serde_json::{Value, json};

/// The page as the document of an editor.
#[must_use]
pub fn to_editor(text: &str) -> Value {
    dressed(unboxed(text))
}

/// The same with each box as the quotation that it is in the page. Citations find their words in this one.
pub(crate) fn unboxed(text: &str) -> Value {
    json!({"type": "doc", "content": parts(text).iter().map(|part| shown(&part.kind)).collect::<Vec<_>>()})
}

/// The document as a person sees it: with parts, tabs and boxes. A part and a tab stand by themselves in the page, and
/// in a list or a quotation the same signs are a link and a heading.
pub(crate) fn dressed(mut doc: Value) -> Value {
    if let Some(nodes) = doc["content"].as_array_mut() {
        nodes.iter_mut().for_each(|node| {
            if let Some(new) = part_or_tab(node) {
                *node = new;
            }
        });
    }
    with_boxes(doc)
}

fn part_or_tab(node: &Value) -> Option<Value> {
    match written(node).ok()? {
        Kind::Heading(level, line) => {
            let attrs = json!({"level": level, "tab": true});
            Some(self::node("heading", Some(attrs), words(&tab_of(&line)?)))
        }
        kind @ Kind::Paragraph(_) => {
            let PagePart { shows, to, title, kind, view, whole, set } = PagePart::of(&kind)?;
            let mut attrs = json!({
                "show": shows.word(), "to": to, "title": title, "kind": kind, "view": view, "whole": whole,
            });
            if !set.is_empty() {
                attrs["set"] = json!(set);
            }
            Some(self::node("part", Some(attrs), Vec::new()))
        }
        _ => None,
    }
}

/// What a node is that stands by itself in the page.
fn written_alone(node: &Value) -> Result<Kind, String> {
    let kind = match name(node) {
        "part" => return as_link(node),
        _ => written(node)?,
    };
    Ok(match kind {
        Kind::Heading(level, line) if node["attrs"]["tab"] == true => Kind::Heading(level, as_tab(line)),
        kind => kind,
    })
}

fn as_link(node: &Value) -> Result<Kind, String> {
    let shows = Shows::ALL.into_iter().find(|one| one.word() == attr(node, "show"));
    let named = |name: &str| node["attrs"][name].as_str().map(str::to_owned);
    let set = node["attrs"]["set"].as_object().into_iter().flatten().map(|(name, value)| match value {
        Value::String(words) => Ok((name.clone(), words.clone())),
        Value::Number(_) | Value::Bool(_) => Ok((name.clone(), value.to_string())),
        _ => Err("what is set on a view is a word, a number, or yes or no: write one, and save again"),
    });
    let part = PagePart {
        set: set.collect::<Result<_, _>>()?,
        shows: shows
            .ok_or("a part shows `table`, `tasks` or `pages`, or one `view`: choose one, and save again")?,
        to: attr(node, "to").to_owned(),
        title: attr(node, "title").to_owned(),
        kind: named("kind"),
        view: named("view"),
        whole: node["attrs"]["whole"] == true,
    };
    part.kind().map_err(str::to_owned)
}

/// Each quotation that is a box becomes a `callout`, or a `toggle` if it opens. Both keep what is not seen in their
/// attributes: the word as it is written, and what stands between the title and the words below it.
fn with_boxes(mut node: Value) -> Value {
    let found = match name(&node) {
        "blockquote" => several(inside(&node)).ok().and_then(|parts| boxed(&parts)),
        _ => None,
    };
    let Some(Value::Array(mut content)) = node.get_mut("content").map(Value::take) else { return node };
    if let Some(Boxed { word, fold, title, next, .. }) = found {
        let first = content.remove(0);
        let mut line = inside(&first)[1..].iter().cloned();
        let title_words: Vec<Value> = line.by_ref().take_while(|word| !is_break(word)).collect();
        let below: Vec<Value> = line.collect();
        if next.is_some() {
            content.insert(0, self::node("paragraph", None, below));
        }
        if fold != Fold::No || !title.is_empty() {
            content.insert(0, self::node("boxTitle", None, trimmed(title_words)));
        }
        let next = next.map(|next| if next == Says::Break { "break" } else { "wrap" });
        let (kind, fold) = match fold {
            Fold::No => ("callout", None),
            Fold::Open => ("toggle", Some("open")),
            Fold::Closed => ("toggle", Some("closed")),
        };
        // A part that opens has no ground of its own, unless its word says more than `note`.
        let tone = (kind == "callout" || word != "note").then(|| tone(&word));
        node = json!({"type": kind, "attrs": {"word": word, "tone": tone, "fold": fold, "next": next}});
    }
    node["content"] = content.into_iter().map(with_boxes).collect();
    node
}

fn is_break(word: &Value) -> bool {
    matches!(name(word), "wrap" | "hardBreak")
}

/// A title without the space that stands between it and the mark.
fn trimmed(mut title: Vec<Value>) -> Vec<Value> {
    if let Some(Value::String(text)) = title.first_mut().and_then(|word| word.get_mut("text")) {
        *text = text.trim_start().to_owned();
    }
    title.retain(|word| word["text"] != "");
    title
}

/// The text of a page after a person changed it in an editor. For each part it takes `{"same": 3}`, or `{"node": …}`
/// with what stands there now, and with `"was": 3` if it was part 3 before.
///
/// # Errors
///
/// What is wrong, in words for that person.
pub fn from_editor(text: &str, left: &Value) -> Result<String, String> {
    let Some(left) = left.as_array() else {
        return Err("`left` is a list, with `same` or `node` for each part of the page".into());
    };
    let left = left.iter().map(|one| {
        let number = |name: &str| one[name].as_u64().and_then(|number| usize::try_from(number).ok());
        match (number("same"), one.get("node")) {
            (Some(number), None) => Ok(Left::Same(number)),
            (None, Some(node)) => Ok(Left::New(number("was"), written_alone(node)?)),
            _ => {
                Err("each part is either `same` with its number, or `node` with what stands there now".into())
            }
        }
    });
    saved(text, &left.collect::<Result<Vec<_>, String>>()?).map_err(|problem| problem.to_string())
}

fn node(kind: &str, attrs: Option<Value>, content: Vec<Value>) -> Value {
    let mut node = json!({"type": kind});
    if let Some(attrs) = attrs {
        node["attrs"] = attrs;
    }
    if !content.is_empty() {
        node["content"] = content.into();
    }
    node
}

fn shown(kind: &Kind) -> Value {
    let inside = |parts: &[Part]| parts.iter().map(|part| shown(&part.kind)).collect::<Vec<_>>();
    match kind {
        Kind::Front(text) => node("front", Some(json!({"text": text})), Vec::new()),
        Kind::AsIs(text) => node("asIs", Some(json!({"text": text})), Vec::new()),
        Kind::Paragraph(line) => node("paragraph", None, words(line)),
        Kind::Heading(level, line) => node("heading", Some(json!({"level": level})), words(line)),
        Kind::Quote(parts) => node("blockquote", None, inside(parts)),
        Kind::Rule => node("horizontalRule", None, Vec::new()),
        Kind::Code(name, code) => {
            let code = (!code.is_empty()).then(|| json!({"type": "text", "text": code}));
            node("codeBlock", Some(json!({"language": name})), code.into_iter().collect())
        }
        Kind::List(first, items) => {
            let items = items.iter().map(|item| {
                let parts = if item.parts.is_empty() {
                    vec![json!({"type": "paragraph"})]
                } else {
                    inside(&item.parts)
                };
                node("listItem", Some(json!({"done": item.done})), parts)
            });
            match first {
                Some(first) => node("orderedList", Some(json!({"start": first})), items.collect()),
                None => node("bulletList", None, items.collect()),
            }
        }
        Kind::Table(sides, rows) => {
            let row = |(at, row): (usize, &Row)| {
                let kind = if at == 0 { "tableHeader" } else { "tableCell" };
                let cells = row.cells.iter().zip(sides);
                let cells = cells.map(|(cell, side)| {
                    let side = match side {
                        Side::Unsaid => None,
                        Side::Left => Some("left"),
                        Side::Middle => Some("center"),
                        Side::Right => Some("right"),
                    };
                    node(kind, Some(json!({"side": side})), vec![node("paragraph", None, words(cell))])
                });
                node("tableRow", None, cells.collect())
            };
            node("table", None, rows.iter().enumerate().map(row).collect())
        }
    }
}

fn words(line: &Line) -> Vec<Value> {
    let word = |Word { says, look }: &Word| {
        let mut word = match says {
            Says::Text(text) | Says::Code(text) => json!({"type": "text", "text": text}),
            Says::Wrap => json!({"type": "wrap"}),
            Says::Break => json!({"type": "hardBreak"}),
            Says::AsIs(text) => json!({"type": "asIsWords", "attrs": {"text": text}}),
        };
        let looks = [(look.strong, "bold"), (look.emphasis, "italic"), (look.struck, "strike")];
        let looks = looks.into_iter().chain([(matches!(says, Says::Code(_)), "code")]);
        let mut marks: Vec<Value> =
            looks.filter(|(is, _)| *is).map(|(_, name)| json!({"type": name})).collect();
        if let Some((to, title)) = &look.link {
            marks.push(json!({"type": "link", "attrs": {"href": to, "title": title}}));
        }
        if !marks.is_empty() {
            word["marks"] = marks.into();
        }
        word
    };
    line.words.iter().map(word).collect()
}

fn inside(node: &Value) -> &[Value] {
    node["content"].as_array().map_or(&[], Vec::as_slice)
}

fn name(node: &Value) -> &str {
    node["type"].as_str().unwrap_or("nothing")
}

fn attr<'a>(node: &'a Value, name: &str) -> &'a str {
    node["attrs"][name].as_str().unwrap_or_default()
}

fn unknown(node: &Value, place: &str) -> String {
    format!("a page cannot hold `{}` {place}: take it away, and save again", name(node))
}

fn written(node: &Value) -> Result<Kind, String> {
    Ok(match name(node) {
        "front" => Kind::Front(attr(node, "text").to_owned()),
        "asIs" => Kind::AsIs(attr(node, "text").to_owned()),
        "paragraph" => Kind::Paragraph(line(inside(node))?),
        "heading" => {
            let level = node["attrs"]["level"].as_u64().filter(|level| (1..=6).contains(level));
            let level = level.ok_or("a heading has a level from 1 to 6")?;
            Kind::Heading(u8::try_from(level).unwrap_or(6), unbroken(line(inside(node))?))
        }
        "blockquote" => Kind::Quote(several(inside(node))?),
        "callout" | "toggle" => as_quote(node)?,
        "horizontalRule" => Kind::Rule,
        "codeBlock" => {
            let code: Option<String> = inside(node).iter().map(|text| text["text"].as_str()).collect();
            Kind::Code(attr(node, "language").to_owned(), code.ok_or("code is only text")?)
        }
        "bulletList" => Kind::List(None, items(node)?),
        "orderedList" => Kind::List(Some(node["attrs"]["start"].as_u64().unwrap_or(1)), items(node)?),
        "table" => table(node)?,
        "part" => return Err("a part that shows pages stands by itself in a page: take it out of the box or the list, and save again".into()),
        _ => return Err(unknown(node, "as a part")),
    })
}

fn as_quote(node: &Value) -> Result<Kind, String> {
    let (title, below) = match inside(node).split_first() {
        Some((title, below)) if name(title) == "boxTitle" => (unbroken(line(inside(title))?).words, below),
        _ => (Vec::new(), inside(node)),
    };
    let word = attr(node, "word");
    let whole = Boxed {
        word: word.to_owned(),
        fold: match (name(node), attr(node, "fold")) {
            ("callout", _) => Fold::No,
            (_, "open") => Fold::Open,
            _ => Fold::Closed,
        },
        title,
        next: match attr(node, "next") {
            "wrap" => Some(Says::Wrap),
            "break" => Some(Says::Break),
            _ => None,
        },
        parts: several(below)?,
    };
    whole
        .parts()
        .map(Kind::Quote)
        .ok_or_else(|| format!("a box cannot have the word `{word}`: give it another colour, and save again"))
}

fn several(nodes: &[Value]) -> Result<Vec<Part>, String> {
    nodes.iter().map(|node| Ok(Part { at: 0..0, kind: written(node)? })).collect()
}

fn items(list: &Value) -> Result<Vec<Item>, String> {
    let item = |item: &Value| match name(item) {
        "listItem" => {
            Ok(Item { at: 0..0, done: item["attrs"]["done"].as_bool(), parts: several(inside(item))? })
        }
        _ => Err(unknown(item, "in a list")),
    };
    inside(list).iter().map(item).collect()
}

fn table(table: &Value) -> Result<Kind, String> {
    let sides =
        inside(table).first().map(inside).unwrap_or_default().iter().map(|cell| match attr(cell, "side") {
            "left" => Side::Left,
            "center" => Side::Middle,
            "right" => Side::Right,
            _ => Side::Unsaid,
        });
    let cell = |cell: &Value| {
        let mut words = Vec::new();
        for node in inside(cell) {
            if name(node) != "paragraph" {
                return Err(unknown(node, "in a cell"));
            }
            if !words.is_empty() {
                words.push(Word { says: Says::Break, look: Look::default() });
            }
            words.extend(line(inside(node))?.words);
        }
        Ok(unbroken(Line { at: 0..0, words }))
    };
    let row = |row: &Value| {
        let cells = inside(row).iter().map(cell).collect::<Result<_, String>>()?;
        Ok(Row { at: 0..0, cells })
    };
    Ok(Kind::Table(sides.collect(), inside(table).iter().map(row).collect::<Result<_, String>>()?))
}

/// A heading and a cell have one line. The words stay, and a space stands for the new line.
fn unbroken(mut line: Line) -> Line {
    for word in &mut line.words {
        if matches!(word.says, Says::Break | Says::Wrap) {
            word.says = Says::Text(" ".into());
        }
    }
    line
}

fn line(nodes: &[Value]) -> Result<Line, String> {
    let words = nodes.iter().map(|node| {
        let mut look = Look::default();
        let mut code = false;
        let mut stored = None;
        for mark in node["marks"].as_array().map_or(&[][..], Vec::as_slice) {
            match name(mark) {
                "bold" => look.strong = true,
                "italic" => look.emphasis = true,
                "strike" => look.struck = true,
                "code" => code = true,
                // A value that is shown as it is now. If nobody touched it, the page keeps the words that it has.
                "value" => {
                    stored =
                        (node["text"] == mark["attrs"]["shown"]).then(|| attr(mark, "stored").to_owned());
                }
                "link" => look.link = Some((attr(mark, "href").to_owned(), attr(mark, "title").to_owned())),
                _ => return Err(unknown(mark, "as a look")),
            }
        }
        let says = match name(node) {
            "text" => {
                let text = stored.unwrap_or_else(|| node["text"].as_str().unwrap_or_default().to_owned());
                if code { Says::Code(text) } else { Says::Text(text) }
            }
            "wrap" => Says::Wrap,
            "hardBreak" => Says::Break,
            "asIsWords" => Says::AsIs(attr(node, "text").to_owned()),
            _ => return Err(unknown(node, "in a line")),
        };
        Ok(Word { says, look })
    });
    Ok(Line { at: 0..0, words: words.collect::<Result<_, _>>()? })
}
