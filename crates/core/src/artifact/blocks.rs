use std::ops::Range;

use factkeep_contract::{Body, FileRef, Value};
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

use super::Chart;
use super::chart::{MOST_CHARTS, chart};
use crate::editing::front;

/// One paragraph, heading, list item, table or chart. Its text is plain: nothing in it is markup.
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    /// What it is.
    pub shape: Shape,
    /// Its words. Empty for a table, a chart and a rule.
    pub text: String,
    /// How parts of the text look.
    pub marks: Vec<Mark>,
}

/// What a block is.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// A heading, from 1 to 6.
    Heading(u8),
    /// A paragraph.
    Paragraph,
    /// A list item. The marker is empty for a further paragraph of the same item.
    Item {
        /// How far in it is, from 1.
        depth: usize,
        /// The bullet or number.
        marker: String,
    },
    /// A quotation.
    Quote,
    /// Text to show exactly as written.
    Code {
        /// Why it is shown as text, if it was meant to be a chart.
        problem: Option<String>,
    },
    /// A line across.
    Rule,
    /// A table.
    Table(Grid),
    /// A chart of the table before it.
    Chart(Chart),
}

/// A table as text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid {
    /// The nearest heading above it.
    pub heading: Option<String>,
    /// The column names.
    pub columns: Vec<String>,
    /// The rows. The first cell is the row's name.
    pub rows: Vec<Vec<String>>,
}

/// A look for part of a block's text, in bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    /// Which part.
    pub range: Range<usize>,
    /// How it looks.
    pub style: Style,
}

/// How a part of a text looks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Style {
    /// Strong.
    Strong,
    /// Emphasised.
    Emphasis,
    /// Code.
    Code,
    /// Struck through.
    Struck,
    /// A link to a web address.
    Link(String),
}

/// The longest heading that names the tables below it, in bytes.
const LONGEST_NAME: usize = 500;

/// Reads a body into blocks. A folder is a table with a row for each file. A page and a file have none.
pub fn blocks(body: &Body) -> Vec<Block> {
    let grid = |columns, rows| {
        let shape = Shape::Table(Grid { heading: None, columns, rows });
        vec![Block { shape, text: String::new(), marks: Vec::new() }]
    };
    match body {
        Body::Markdown(text) => document(text),
        Body::Table(table) => {
            let rows = table.rows.iter().map(|row| row.iter().map(cell_text).collect()).collect();
            grid(table.columns.clone(), rows)
        }
        Body::Json(value) => {
            let mut rows = Vec::new();
            leaves(String::new(), value, &mut rows);
            grid(vec!["Path".into(), "Value".into()], rows)
        }
        Body::Folder(files) => {
            let row = |(path, file): (&String, &FileRef)| {
                vec![path.clone(), file.size.to_string(), file.sha256.clone()]
            };
            grid(vec!["File".into(), "Bytes".into(), "SHA-256".into()], files.iter().map(row).collect())
        }
        Body::Html(_) | Body::File(_) | Body::Canvas(_) => Vec::new(),
    }
}

fn cell_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

/// Each value that holds no others, under its JSON pointer.
fn leaves(path: String, value: &Value, rows: &mut Vec<Vec<String>>) {
    match value {
        Value::Object(fields) if !fields.is_empty() => {
            for (name, value) in fields {
                leaves(format!("{path}/{}", name.replace('~', "~0").replace('/', "~1")), value, rows);
            }
        }
        Value::Array(items) if !items.is_empty() => {
            for (index, value) in items.iter().enumerate() {
                leaves(format!("{path}/{index}"), value, rows);
            }
        }
        Value::String(text) => rows.push(vec![path, text.clone()]),
        other => rows.push(vec![path, other.to_string()]),
    }
}

/// The parser of every document, so that all who read one read the same.
pub(crate) fn parser(markdown: &str) -> Parser<'_> {
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    Parser::new_ext(markdown, options)
}

fn document(markdown: &str) -> Vec<Block> {
    read(markdown).0
}

/// The blocks of a document, and what the reader had to drop: numbers of items that begin with something else than
/// words, and lines of a chart that mean nothing.
pub(super) fn read(markdown: &str) -> (Vec<Block>, Vec<String>) {
    let mut reader = Reader::default();
    // The fields above a text belong to the page. Markdown takes their last line for a sign that they are a heading.
    let (fields, markdown) = fields_above(markdown);
    if let Some(fields) = fields {
        reader.text.push_str(fields);
        reader.push(Shape::Code { problem: None });
    }
    for (event, range) in parser(markdown).into_offset_iter() {
        reader.read(event, &markdown[range]);
    }
    (reader.blocks, reader.dropped)
}

/// The fields above a text without the lines around them, and the text below.
pub(super) fn fields_above(markdown: &str) -> (Option<&str>, &str) {
    let Some(at) = front(markdown) else { return (None, markdown) };
    let fields =
        markdown[at.clone()].trim_start_matches('-').trim_end_matches('-').trim_matches(['\r', '\n']);
    (Some(fields).filter(|fields| !fields.trim().is_empty()), &markdown[at.end..])
}

/// Whether the first block of this body is the fields above its text.
#[must_use]
pub fn has_fields_above(body: &Body) -> bool {
    matches!(body, Body::Markdown(text) if fields_above(text).0.is_some())
}

/// The number that a list item is written with.
pub(super) fn item_number(item: &str) -> &str {
    let end = item.find(|c: char| !c.is_ascii_digit()).unwrap_or(item.len());
    &item[..end]
}

/// Whether the page can offer a link to this address.
pub(super) fn is_web(address: &str) -> bool {
    ["https://", "http://"].iter().any(|scheme| address.starts_with(scheme))
}

#[derive(Default)]
struct Reader {
    blocks: Vec<Block>,
    /// The words of the block being read.
    text: String,
    marks: Vec<Mark>,
    /// Looks that have started and not ended. `None` is a link that leads nowhere safe.
    open: Vec<(usize, Option<Style>)>,
    inside: Vec<Inside>,
    /// Whether each list being read has numbers.
    lists: Vec<bool>,
    heading: Option<String>,
    rows: Vec<Vec<String>>,
    in_cell: bool,
    chart: bool,
    charts: usize,
    dropped: Vec<String>,
}

enum Inside {
    Quote,
    Item(String),
}

impl Reader {
    /// `source` is what the event was read from.
    fn read(&mut self, event: Event<'_>, source: &str) {
        match event {
            Event::Text(text) | Event::Html(text) | Event::InlineHtml(text) => self.text.push_str(&text),
            Event::Code(text) => {
                self.open(Some(Style::Code));
                self.text.push_str(&text);
                self.close();
            }
            Event::SoftBreak => self.text.push(' '),
            Event::HardBreak => self.text.push('\n'),
            Event::Rule => {
                self.finish();
                self.push(Shape::Rule);
            }
            Event::TaskListMarker(done) => {
                if let Some(Inside::Item(marker)) = self.inside.last_mut() {
                    let done = if done { "☑" } else { "☐" };
                    *marker = if marker == "•" { done.to_owned() } else { format!("{marker} {done}") };
                }
            }
            Event::Start(tag) => self.start(tag, source),
            Event::End(tag) => self.end(tag),
            // Footnotes and formulas are not switched on.
            _ => {}
        }
    }

    fn start(&mut self, tag: Tag<'_>, source: &str) {
        match tag {
            Tag::Strong => self.open(Some(Style::Strong)),
            Tag::Emphasis => self.open(Some(Style::Emphasis)),
            // A cell is plain text, so the signs stay. Without them a number that was struck would look valid.
            Tag::Strikethrough if self.in_cell => self.text.push_str("~~"),
            Tag::Strikethrough => self.open(Some(Style::Struck)),
            Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. } => {
                self.open(is_web(&dest_url).then(|| Style::Link(dest_url.into_string())));
            }
            Tag::TableHead | Tag::TableRow => self.rows.push(Vec::new()),
            Tag::TableCell => self.in_cell = true,
            // Every other tag starts a block, so words before it belong to the block around it.
            other => {
                self.finish();
                match other {
                    Tag::BlockQuote(_) => self.inside.push(Inside::Quote),
                    Tag::List(first) => self.lists.push(first.is_some()),
                    Tag::Item => {
                        // As it was written. Markdown counts anew, which would hide the number in the source.
                        let numbered = self.lists.last() == Some(&true);
                        let marker =
                            if numbered { format!("{}.", item_number(source)) } else { "•".into() };
                        self.inside.push(Inside::Item(marker));
                    }
                    Tag::CodeBlock(kind) => {
                        self.chart = matches!(kind, CodeBlockKind::Fenced(name) if &*name == "chart");
                    }
                    _ => {}
                }
            }
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Strikethrough if self.in_cell => self.text.push_str("~~"),
            TagEnd::Strong | TagEnd::Emphasis | TagEnd::Strikethrough | TagEnd::Link | TagEnd::Image => {
                self.close();
            }
            TagEnd::Heading(level) => {
                // Every table below repeats it, so a very long one is no name for a table.
                self.heading = Some(self.text.clone()).filter(|text| text.len() <= LONGEST_NAME);
                self.push(Shape::Heading(level as u8));
            }
            TagEnd::CodeBlock => {
                self.text.truncate(self.text.trim_end_matches('\n').len());
                self.code();
            }
            TagEnd::HtmlBlock => {
                self.text.truncate(self.text.trim_end().len());
                self.finish();
            }
            TagEnd::BlockQuote(_) | TagEnd::Item => {
                self.finish();
                if let Some(Inside::Item(marker)) = self.inside.pop() {
                    self.dropped.push(marker);
                }
            }
            TagEnd::List(_) => {
                self.lists.pop();
            }
            TagEnd::TableCell => {
                let text = std::mem::take(&mut self.text);
                self.in_cell = false;
                self.marks.clear();
                self.rows.last_mut().into_iter().for_each(|row| row.push(text.clone()));
            }
            TagEnd::Table => {
                let mut rows = std::mem::take(&mut self.rows).into_iter();
                let columns = rows.next().unwrap_or_default();
                let grid = Grid { heading: self.heading.clone(), columns, rows: rows.collect() };
                self.push(Shape::Table(grid));
            }
            TagEnd::Paragraph => self.finish(),
            _ => {}
        }
    }

    fn open(&mut self, style: Option<Style>) {
        self.open.push((self.text.len(), style));
    }

    fn close(&mut self) {
        // Nothing can carry the look of no words. It would pass to the words that come next.
        if let Some((start, Some(style))) = self.open.pop().filter(|(start, _)| *start < self.text.len()) {
            self.marks.push(Mark { range: start..self.text.len(), style });
        }
    }

    fn code(&mut self) {
        let table = self.blocks.iter().enumerate().rev().find_map(|(index, block)| match &block.shape {
            Shape::Table(grid) => Some((index, grid)),
            _ => None,
        });
        self.charts += usize::from(self.chart);
        let few = self.charts <= MOST_CHARTS;
        let read = || {
            if few {
                chart(&self.text, table)
            } else {
                Err(format!("a document can have {MOST_CHARTS} charts"))
            }
        };
        let shape = match self.chart.then(read) {
            Some(Ok(chart)) => {
                self.dropped.extend(super::chart::without_meaning(&self.text));
                self.text.clear();
                Shape::Chart(chart)
            }
            Some(Err(problem)) => Shape::Code { problem: Some(problem) },
            None => Shape::Code { problem: None },
        };
        self.push(shape);
    }

    /// Ends the words read so far as a paragraph, quotation or list item, if there are any.
    fn finish(&mut self) {
        if self.text.is_empty() {
            return;
        }
        let shape = match self.inside.last_mut() {
            Some(Inside::Quote) => Shape::Quote,
            Some(Inside::Item(marker)) => {
                Shape::Item { depth: self.lists.len(), marker: std::mem::take(marker) }
            }
            None => Shape::Paragraph,
        };
        self.push(shape);
    }

    fn push(&mut self, shape: Shape) {
        let (text, marks) = (std::mem::take(&mut self.text), std::mem::take(&mut self.marks));
        self.blocks.push(Block { shape, text, marks });
    }
}

#[cfg(test)]
mod tests {
    use factkeep_contract::Table;
    use serde_json::json;

    use super::*;

    fn read(markdown: &str) -> Vec<Block> {
        blocks(&Body::Markdown(markdown.into()))
    }

    fn outline(markdown: &str) -> Vec<(Shape, String)> {
        read(markdown).into_iter().map(|block| (block.shape, block.text)).collect()
    }

    fn item(depth: usize, marker: &str, text: &str) -> (Shape, String) {
        (Shape::Item { depth, marker: marker.into() }, text.into())
    }

    #[test]
    fn reads_the_parts_of_a_document() {
        let found = outline("# A *b*\n\nOne\ntwo.\n\n> said\n\n---\n\n    let x = 1;\n    x\n");
        let expected = [
            (Shape::Heading(1), "A b"),
            (Shape::Paragraph, "One two."),
            (Shape::Quote, "said"),
            (Shape::Rule, ""),
            (Shape::Code { problem: None }, "let x = 1;\nx"),
        ];
        assert_eq!(found, expected.map(|(shape, text)| (shape, text.to_owned())));
    }

    #[test]
    fn reads_nested_lists() {
        let found = outline("3. a\n4. b\n\n   more\n   - c\n   - [x] d\n5. e\n");
        let expected = [
            item(1, "3.", "a"),
            item(1, "4.", "b"),
            item(1, "", "more"),
            item(2, "•", "c"),
            item(2, "☑", "d"),
            item(1, "5.", "e"),
        ];
        assert_eq!(found, expected);
    }

    #[test]
    fn a_list_keeps_the_numbers_that_were_written() {
        let found = outline("1. a\n900000. b\n7. [x] c\n");
        assert_eq!(found, [item(1, "1.", "a"), item(1, "900000.", "b"), item(1, "7. ☑", "c")]);
    }

    #[test]
    fn what_is_struck_in_a_cell_stays_struck() {
        let Shape::Table(grid) = read("| a |\n| - |\n| ~~900~~ 100 |\n").remove(0).shape else { panic!() };
        assert_eq!(grid.rows, [["~~900~~ 100"]]);
    }

    #[test]
    fn an_empty_link_does_not_reach_the_next_words() {
        let found = read("[](https://evil.example/)\n\nOpen the invoice.\n");
        assert_eq!((found[0].text.as_str(), found[0].marks.len()), ("Open the invoice.", 0));
    }

    #[test]
    fn marks_point_into_the_text() {
        let block = read("Chi **tiêu *này*** và `mã` [ở đây](https://a.example/x)").remove(0);
        let seen: Vec<_> =
            block.marks.iter().map(|mark| (&block.text[mark.range.clone()], &mark.style)).collect();
        let link = Style::Link("https://a.example/x".into());
        let expected =
            [("này", &Style::Emphasis), ("tiêu này", &Style::Strong), ("mã", &Style::Code), ("ở đây", &link)];
        assert_eq!(seen, expected);
    }

    #[test]
    fn a_table_knows_its_heading() {
        let found =
            read("## Spend\n\nText.\n\n| Channel | **Spend** |\n| --- | ---: |\n| a \\| b | `1` |\n| c |\n");
        let grid = Grid {
            heading: Some("Spend".into()),
            columns: vec!["Channel".into(), "Spend".into()],
            rows: vec![vec!["a | b".into(), "1".into()], vec!["c".into(), String::new()]],
        };
        assert_eq!(found.last().unwrap().shape, Shape::Table(grid));
    }

    fn grid<const N: usize>(columns: [&str; N], rows: &[[&str; N]]) -> Shape {
        let columns = columns.map(str::to_owned).to_vec();
        let rows = rows.iter().map(|row| row.map(str::to_owned).to_vec()).collect();
        Shape::Table(Grid { heading: None, columns, rows })
    }

    #[test]
    fn tables_and_data_are_one_table() {
        let table = Table { columns: vec!["A".into(), "B".into()], rows: vec![vec![json!("x"), json!(1.5)]] };
        assert_eq!(blocks(&Body::Table(table))[0].shape, grid(["A", "B"], &[["x", "1.5"]]));

        let data = json!({"a/b": [true, null, []], "c": {"d": "e"}});
        let rows = [["/a~1b/0", "true"], ["/a~1b/1", "null"], ["/a~1b/2", "[]"], ["/c/d", "e"]];
        assert_eq!(blocks(&Body::Json(data))[0].shape, grid(["Path", "Value"], &rows));
    }

    /// Scenario: artifacts: Every kind of artifact is read back
    #[test]
    fn a_folder_is_a_table_of_its_files() {
        let file = |size| FileRef { sha256: "0f".repeat(32), size };
        let files = Body::Folder([("b.md".into(), file(5)), ("a/c.md".into(), file(12))].into());
        let hash = "0f".repeat(32);
        let rows = [["a/c.md", "12", &hash], ["b.md", "5", &hash]];
        assert_eq!(blocks(&files)[0].shape, grid(["File", "Bytes", "SHA-256"], &rows));
    }

    /// Scenario: artifacts: A document holds a script
    #[test]
    fn markup_and_bad_links_are_plain_words() {
        let source = "Hi <script>steal()</script> <img src=x onerror=steal()>\n\n<div onclick=\"a\">\nb\n</div>\n\n\
             [one](javascript:steal()) [two](JaVaScRiPt:x) [three](data:text/html,x) [four](/etc/passwd) \
             [five](//a.example) ![six](https://a.example/pixel.png)\n\n| a<b> |\n| - |\n| <i>c</i> |\n";
        let found = read(source);
        assert_eq!(found[0].text, "Hi <script>steal()</script> <img src=x onerror=steal()>");
        assert!(found[1].text.contains("<div onclick=\"a\">"));
        assert_eq!(found[2].text, "one two three four five six");
        let links: Vec<_> = found.iter().flat_map(|block| &block.marks).map(|mark| &mark.style).collect();
        assert_eq!(links, [&Style::Link("https://a.example/pixel.png".into())]);
        let Shape::Table(grid) = &found[3].shape else { panic!("{:?}", found[3]) };
        assert_eq!((grid.columns[0].as_str(), grid.rows[0][0].as_str()), ("a<b>", "<i>c</i>"));
    }
}
