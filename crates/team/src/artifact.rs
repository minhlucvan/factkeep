//! What an agent makes, as a value in a store and as files on a disk.

use std::collections::BTreeSet;
use std::fmt;

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use factkeep_contract::MAX_NESTING;
use serde::de::{MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::files::Hash;
use crate::names;

/// The name that marks a value as an artifact.
const MARK: &str = "_artifact";
/// The largest text that is kept in the store itself, where it can be read, searched and shown.
const READABLE: usize = 256 * 1024;

/// Something an agent made. Its value in the store has the single name `_artifact`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Artifact {
    /// What a person calls it.
    pub title: String,
    /// What it holds.
    pub body: Body,
    /// Which places in it come from which facts. They are kept as they came.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cites: Vec<Value>,
}

/// What an artifact holds.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Body {
    /// A document in Markdown.
    Markdown(String),
    /// A page in HTML.
    Html(String),
    /// Rows under named columns.
    Table(Table),
    /// Any other data.
    Json(Value),
    /// One file of any other kind.
    File(OneFile),
    /// Several files with their paths.
    Folder(Folder),
}

/// Rows under named columns.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Table {
    /// The column names.
    pub columns: Vec<String>,
    /// The rows, each with one cell for every column.
    pub rows: Vec<Vec<Value>>,
}

/// A file with its type.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OneFile {
    /// Its name.
    pub name: String,
    /// Its media type, such as `image/png`.
    pub media: String,
    /// The bytes, or where they are.
    pub bytes: Bytes,
}

/// Several files.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Folder {
    /// The files, in the order of their paths.
    pub files: Vec<FolderFile>,
}

/// A file in a folder.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FolderFile {
    /// Where it lies in the folder, with `/`.
    pub path: String,
    /// Its media type.
    pub media: String,
    /// The bytes, or where they are.
    pub bytes: Bytes,
}

/// The bytes of a file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Bytes {
    /// A small file, kept in the store.
    Base64(String),
    /// A file kept outside the store, under its hash.
    Outside {
        /// The SHA-256 of the bytes.
        sha256: Hash,
        /// How many there are.
        size: u64,
    },
}

/// Where the bytes of a file on a disk come from.
#[derive(Debug, PartialEq)]
pub(crate) enum Source {
    Here(Vec<u8>),
    Outside(Hash, u64),
}

/// An artifact as files.
#[derive(Debug, PartialEq)]
pub(crate) enum Laid {
    /// One file with this ending, such as `.md`, or none.
    One(String, Source),
    /// Several, by their paths.
    Folder(Vec<(String, Source)>),
}

impl Artifact {
    /// Reads the artifact in the value of a fact. `None` means that it is not one.
    pub fn read(value: &Value) -> Option<Result<Self, String>> {
        let fields = value.as_object().filter(|fields| fields.len() == 1)?;
        Some(Self::deserialize(fields.get(MARK)?).map_err(|error| error.to_string()))
    }

    /// The value to store.
    pub fn to_value(&self) -> Value {
        serde_json::json!({ MARK: self })
    }

    /// Every file it keeps outside the store.
    pub fn outside(&self) -> Vec<Hash> {
        let all: Vec<_> = match &self.body {
            Body::File(file) => vec![&file.bytes],
            Body::Folder(folder) => folder.files.iter().map(|file| &file.bytes).collect(),
            _ => Vec::new(),
        };
        let hash =
            |bytes: &Bytes| if let Bytes::Outside { sha256, .. } = bytes { Some(*sha256) } else { None };
        all.into_iter().filter_map(hash).collect()
    }

    pub(crate) fn lay(self) -> Result<Laid, String> {
        let text = |ending: &str, text: String| Laid::One(ending.into(), Source::Here(text.into_bytes()));
        Ok(match self.body {
            Body::Markdown(words) => text(".md", words),
            Body::Html(page) => text(".html", page),
            Body::Table(table) => text(".csv", table.to_csv()),
            Body::Json(value) => text(".json", format!("{value:#}\n")),
            Body::File(file) => Laid::One(ending(&file.name).to_owned(), file.bytes.source()?),
            Body::Folder(folder) => {
                names::check(folder.files.iter().map(|file| &*file.path))?;
                let one = |file: FolderFile| Ok((file.path, file.bytes.source()?));
                Laid::Folder(folder.files.into_iter().map(one).collect::<Result<_, String>>()?)
            }
        })
    }
}

impl Bytes {
    fn source(self) -> Result<Source, String> {
        match self {
            Self::Outside { sha256, size } => Ok(Source::Outside(sha256, size)),
            Self::Base64(text) => {
                let bytes = BASE64_STANDARD.decode(text);
                bytes.map(Source::Here).map_err(|error| format!("its base64 cannot be read: {error}"))
            }
        }
    }
}

impl Body {
    /// A small file as something that people and programs can read, if nothing in it is lost by that.
    pub(crate) fn readable(name: &str, bytes: &[u8]) -> Option<Self> {
        let text = std::str::from_utf8(bytes).ok().filter(|_| can_be_readable(bytes.len() as u64))?;
        match ending(name).to_ascii_lowercase().as_str() {
            ".md" | ".markdown" => Some(Self::Markdown(text.into())),
            ".html" | ".htm" => Some(Self::Html(text.into())),
            ".csv" => Table::from_csv(text).map(Self::Table),
            ".json" => exact_json(text).map(Self::Json),
            _ => None,
        }
    }

    /// What the document calls itself.
    pub(crate) fn heading(&self) -> Option<String> {
        let found = match self {
            Self::Markdown(text) => text.lines().find_map(|line| line.strip_prefix("# "))?,
            Self::Html(page) => {
                let start = page.find("<title>")? + "<title>".len();
                page[start..].split("</title>").next()?
            }
            _ => return None,
        };
        let found: String = found.trim().chars().filter(|c| !c.is_control()).take(200).collect();
        (!found.is_empty()).then_some(found)
    }
}

pub(crate) fn can_be_readable(size: u64) -> bool {
    size <= READABLE as u64
}

/// The ending of a file with its dot, or nothing.
pub(crate) fn ending(name: &str) -> &str {
    let plain =
        |ending: &str| (1..=10).contains(&ending.len()) && ending.chars().all(|c| c.is_ascii_alphanumeric());
    match name.rfind('.') {
        Some(dot) if dot > 0 && plain(&name[dot + 1..]) => &name[dot..],
        _ => "",
    }
}

/// The media type that the ending of a name stands for.
pub(crate) fn media(name: &str) -> &'static str {
    match ending(name).to_ascii_lowercase().as_str() {
        ".md" | ".markdown" => "text/markdown",
        ".html" | ".htm" => "text/html",
        ".css" => "text/css",
        ".csv" => "text/csv",
        ".txt" => "text/plain",
        ".js" | ".mjs" => "text/javascript",
        ".json" => "application/json",
        ".pdf" => "application/pdf",
        ".zip" => "application/zip",
        ".svg" => "image/svg+xml",
        ".png" => "image/png",
        ".jpg" | ".jpeg" => "image/jpeg",
        ".gif" => "image/gif",
        ".webp" => "image/webp",
        ".mp4" => "video/mp4",
        ".mp3" => "audio/mpeg",
        _ => "application/octet-stream",
    }
}

impl Table {
    fn to_csv(&self) -> String {
        let row = |cells: Vec<String>| {
            let quoted = |cell: &String| {
                let plain = !cell.contains([',', '"', '\n', '\r']) && cell.trim() == cell;
                // A row of one empty cell would else be an empty line, which is no row.
                let plain = plain && !(cells.len() == 1 && cell.is_empty());
                if plain { cell.clone() } else { format!("\"{}\"", cell.replace('"', "\"\"")) }
            };
            cells.iter().map(quoted).collect::<Vec<_>>().join(",") + "\n"
        };
        let cell = |cell: &Value| match cell {
            Value::Null => String::new(),
            Value::String(text) => text.clone(),
            other => other.to_string(),
        };
        let rows = self.rows.iter().map(|cells| row(cells.iter().map(cell).collect()));
        std::iter::once(row(self.columns.clone())).chain(rows).collect()
    }

    /// Reads a table whose rows all have a cell for each column. Every cell stays text, so `007` is not 7.
    fn from_csv(text: &str) -> Option<Self> {
        let mut rows = Vec::new();
        let mut row = Vec::new();
        let mut letters = text.strip_prefix('\u{feff}').unwrap_or(text).chars().peekable();
        while letters.peek().is_some() {
            let mut cell = String::new();
            let quoted = letters.next_if_eq(&'"').is_some();
            if quoted {
                loop {
                    match letters.next()? {
                        '"' if letters.next_if_eq(&'"').is_none() => break,
                        letter => cell.push(letter),
                    }
                }
            }
            while let Some(letter) = letters.next_if(|c| !",\r\n".contains(*c)) {
                if quoted || letter == '"' {
                    return None;
                }
                cell.push(letter);
            }
            let empty_line = row.is_empty() && cell.is_empty() && !quoted;
            row.push(cell);
            match letters.next() {
                // What follows the last comma is a cell, also at the end of the text.
                Some(',') if letters.peek().is_none() => row.push(String::new()),
                Some(',') => continue,
                Some('\r') if letters.next_if_eq(&'\n').is_none() => return None,
                _ => {}
            }
            let row = std::mem::take(&mut row);
            if !empty_line {
                rows.push(row);
            }
        }
        let mut rows = rows.into_iter();
        let columns = rows.next()?;
        let rows: Vec<Vec<Value>> = rows.map(|row| row.into_iter().map(Value::String).collect()).collect();
        rows.iter().all(|row| row.len() == columns.len()).then_some(Self { columns, rows })
    }
}

/// Reads JSON, or gives `None` if a value would not be the same afterwards: a name that comes twice, a number with
/// more digits than are kept, or more levels than a store takes.
fn exact_json(text: &str) -> Option<Value> {
    let Exact(value) = serde_json::from_str(text).ok()?;
    let mut kept = Vec::new();
    numbers_in(&value, &mut kept);
    let mut written = number_texts(text);
    kept.sort();
    written.sort();
    (kept == written && depth(&value) + 8 <= MAX_NESTING).then_some(value)
}

fn depth(value: &Value) -> usize {
    match value {
        Value::Array(items) => 1 + items.iter().map(depth).max().unwrap_or(0),
        Value::Object(fields) => 1 + fields.values().map(depth).max().unwrap_or(0),
        _ => 0,
    }
}

fn numbers_in(value: &Value, found: &mut Vec<(bool, String, i64)>) {
    match value {
        Value::Number(number) => found.push(plain(&number.to_string())),
        Value::Array(items) => items.iter().for_each(|item| numbers_in(item, found)),
        Value::Object(fields) => fields.values().for_each(|item| numbers_in(item, found)),
        _ => {}
    }
}

/// The numbers in a JSON text, which is known to be well formed.
fn number_texts(json: &str) -> Vec<(bool, String, i64)> {
    let mut found = Vec::new();
    let mut letters = json.chars().peekable();
    while let Some(letter) = letters.next() {
        if letter == '"' {
            while let Some(inner) = letters.next().filter(|c| *c != '"') {
                if inner == '\\' {
                    letters.next();
                }
            }
        } else if letter == '-' || letter.is_ascii_digit() {
            let mut number = String::from(letter);
            while let Some(next) = letters.next_if(|c| c.is_ascii_digit() || "+-.eE".contains(*c)) {
                number.push(next);
            }
            found.push(plain(&number));
        }
    }
    found
}

/// A number as its sign, its digits without zeros at the ends, and the power of ten of the last digit.
fn plain(number: &str) -> (bool, String, i64) {
    let (mantissa, power) = number.split_once(['e', 'E']).unwrap_or((number, "0"));
    let (whole, part) =
        mantissa.trim_start_matches('-').split_once('.').unwrap_or((mantissa.trim_start_matches('-'), ""));
    let digits = format!("{whole}{part}");
    let digits = digits.trim_start_matches('0');
    let kept = digits.trim_end_matches('0');
    if kept.is_empty() {
        return (number.starts_with('-'), String::new(), 0);
    }
    let power: i64 = power.parse().unwrap_or(i64::MAX / 2);
    let last = power - part.len() as i64 + (digits.len() - kept.len()) as i64;
    (number.starts_with('-'), kept.to_owned(), last)
}

/// A value in which no name came twice.
struct Exact(Value);

impl<'de> Deserialize<'de> for Exact {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        struct Reader;
        impl<'de> Visitor<'de> for Reader {
            type Value = Exact;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("JSON without a name that comes twice")
            }
            fn visit_unit<E>(self) -> Result<Exact, E> {
                Ok(Exact(Value::Null))
            }
            fn visit_bool<E>(self, value: bool) -> Result<Exact, E> {
                Ok(Exact(value.into()))
            }
            fn visit_u64<E>(self, value: u64) -> Result<Exact, E> {
                Ok(Exact(value.into()))
            }
            fn visit_i64<E>(self, value: i64) -> Result<Exact, E> {
                Ok(Exact(value.into()))
            }
            fn visit_f64<E>(self, value: f64) -> Result<Exact, E> {
                Ok(Exact(value.into()))
            }
            fn visit_str<E>(self, value: &str) -> Result<Exact, E> {
                Ok(Exact(value.into()))
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<Exact, A::Error> {
                let mut all = Vec::new();
                while let Some(Exact(item)) = items.next_element()? {
                    all.push(item);
                }
                Ok(Exact(all.into()))
            }
            fn visit_map<A: MapAccess<'de>>(self, mut fields: A) -> Result<Exact, A::Error> {
                let mut seen = BTreeSet::new();
                let mut all = serde_json::Map::new();
                while let Some((name, Exact(value))) = fields.next_entry::<String, _>()? {
                    if !seen.insert(name.clone()) {
                        return Err(serde::de::Error::custom("a name comes twice"));
                    }
                    all.insert(name, value);
                }
                Ok(Exact(all.into()))
            }
        }
        from.deserialize_any(Reader)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_table_comes_back_as_it_was() {
        let table = Table {
            columns: vec!["name".into(), "said, \"so\"".into()],
            rows: vec![vec![json!("007"), json!("two\nlines")], vec![json!(" x "), json!("")]],
        };
        assert_eq!(Table::from_csv(&table.to_csv()), Some(table));
        let one = Table { columns: vec!["a".into()], rows: vec![vec![json!("")], vec![json!("b")]] };
        assert_eq!(Table::from_csv(&one.to_csv()), Some(one));
        let read = |text| Table::from_csv(text).map(|table| table.rows);
        assert_eq!(
            read("\u{feff}a,b\r\n1,\r\n\r\n,2"),
            Some(vec![vec![json!("1"), json!("")], vec![json!(""), json!("2")]])
        );
        for odd in ["", "a,b\n1\n", "a\n\"open", "a\n\"x\"y\n", "a\nx\"y\n", "a\rb\r"] {
            assert_eq!(read(odd), None, "{odd:?}");
        }
    }

    #[test]
    fn json_is_readable_only_if_nothing_is_lost() {
        let kept = r#"{"a": [1, -2.50, 1e3, 0.1, 18446744073709551615, "9.99999999999999999999 \" 1"], "é": null, "z": 0.0}"#;
        assert!(exact_json(kept).is_some());
        for lost in
            ["0.12345678901234567890123", "18446744073709551616123", r#"{"a": 1, "a": 2}"#, "1e400", "{"]
        {
            assert_eq!(exact_json(lost), None, "{lost}");
        }
        assert!(exact_json(&("[".repeat(57) + &"]".repeat(57))).is_none());
        assert!(exact_json(&("[".repeat(56) + &"]".repeat(56))).is_some());
    }

    #[test]
    fn what_cannot_be_read_is_a_file() {
        assert!(matches!(Body::readable("a.md", b"# Hi"), Some(Body::Markdown(_))));
        assert_eq!(Body::readable("a.md", b"\xff"), None);
        assert_eq!(Body::readable("a.md", &vec![b'a'; READABLE + 1]), None);
        assert_eq!(Body::readable("a.png", b"text"), None);
        assert_eq!(
            Body::readable("a.html", b"<title> Weekly </title>").and_then(|page| page.heading()),
            Some("Weekly".into())
        );
        assert_eq!([ending("a.md"), ending(".env"), ending("a.b c"), ending("a.")], [".md", "", "", ""]);
    }

    /// Scenario: agent-workspace: A name that leads outside
    #[test]
    fn a_folder_with_a_bad_name_is_not_laid_out() {
        let file = |path: &str| json!({"path": path, "media": "text/plain", "bytes": {"base64": "aGk="}});
        let lay = |paths: [&str; 2]| {
            let value = json!({"_artifact": {"title": "t", "body": {"folder": {"files": paths.map(file)}}}});
            Artifact::read(&value).unwrap().unwrap().lay()
        };
        assert!(lay(["a", "b/c"]).is_ok());
        assert!(lay(["a", "../b"]).unwrap_err().contains("../b"));
        assert!(lay(["a", "A"]).is_err());
    }
}
