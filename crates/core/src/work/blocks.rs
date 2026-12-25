use std::ops::Range;

use factkeep_contract::{Body, Value};
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

use super::Chart;
use super::chart::{MOST_CHARTS, chart};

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

/// Reads a body into blocks. A page and a file have none.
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
        Body::Html(_) | Body::File(_) => Vec::new(),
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

fn document(markdown: &str) -> Vec<Block> {
    let mut reader = Reader::default();
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    for event in Parser::new_ext(markdown, options) {
        reader.read(event);
    }
    reader.blocks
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
    /// The next number of each list being read, or `None` for bullets.
    lists: Vec<Option<u64>>,
    heading: Option<String>,
    rows: Vec<Vec<String>>,
    chart: bool,
    charts: usize,
}

enum Inside {
    Quote,
    Item(String),
}

impl Reader {
    fn read(&mut self, event: Event<'_>) {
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
                    *marker = if done { "☑" } else { "☐" }.to_owned();
                }
            }
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            // Footnotes and formulas are not switched on.
            _ => {}
        }
    }

    fn start(&mut self, tag: Tag<'_>) {
        match tag {
            Tag::Strong => self.open(Some(Style::Strong)),
            Tag::Emphasis => self.open(Some(Style::Emphasis)),
            Tag::Strikethrough => self.open(Some(Style::Struck)),
            Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. } => {
                let web = ["https://", "http://"].iter().any(|scheme| dest_url.starts_with(scheme));
                self.open(web.then(|| Style::Link(dest_url.into_string())));
            }
            Tag::TableHead | Tag::TableRow => self.rows.push(Vec::new()),
            Tag::TableCell => {}
            // Every other tag starts a block, so words before it belong to the block around it.
            other => {
                self.finish();
                match other {
                    Tag::BlockQuote(_) => self.inside.push(Inside::Quote),
                    Tag::List(first) => self.lists.push(first),
                    Tag::Item => {
                        let next = self.lists.last_mut().and_then(Option::as_mut);
                        let marker = next.map(|next| {
                            *next += 1;
                            format!("{}.", *next - 1)
                        });
                        self.inside.push(Inside::Item(marker.unwrap_or_else(|| "•".into())));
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
                self.inside.pop();
            }
            TagEnd::List(_) => {
                self.lists.pop();
            }
            TagEnd::TableCell => {
                let text = std::mem::take(&mut self.text);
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
        if let Some((start, Some(style))) = self.open.pop() {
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

    #[test]
    fn tables_and_data_are_one_table() {
        let table = Table { columns: vec!["A".into(), "B".into()], rows: vec![vec![json!("x"), json!(1.5)]] };
        let grid = |columns: [&str; 2], rows: &[[&str; 2]]| {
            let columns = columns.map(str::to_owned).to_vec();
            let rows = rows.iter().map(|row| row.map(str::to_owned).to_vec()).collect();
            Shape::Table(Grid { heading: None, columns, rows })
        };
        assert_eq!(blocks(&Body::Table(table))[0].shape, grid(["A", "B"], &[["x", "1.5"]]));

        let data = json!({"a/b": [true, null, []], "c": {"d": "e"}});
        let rows = [["/a~1b/0", "true"], ["/a~1b/1", "null"], ["/a~1b/2", "[]"], ["/c/d", "e"]];
        assert_eq!(blocks(&Body::Json(data))[0].shape, grid(["Path", "Value"], &rows));
    }

    /// Scenario: works: A document holds a script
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
