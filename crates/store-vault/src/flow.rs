//! Reads one front matter value: the parts of YAML people use in notes, and all of JSON.

use factkeep_contract::MAX_NESTING;
use serde_json::{Map, Number, Value};

/// One field's value, and where its trailing comment starts.
#[derive(Debug, Default, PartialEq)]
pub struct Field {
    /// `None` if nothing was written after the colon.
    pub value: Option<Value>,
    /// Where the spaces before a trailing comment begin.
    pub comment: Option<usize>,
}

/// Reads everything after the colon of a field, including the lines that belong to it.
pub fn read(raw: &str) -> Result<Field, String> {
    let mut lines = raw.split_inclusive('\n');
    let first = lines.next().unwrap_or_default();
    let start = first.trim();
    if start.is_empty() || start.starts_with('#') {
        let rest: Vec<_> = lines.filter(|line| !is_blank(line)).collect();
        let value = match rest.first() {
            None => None,
            Some(line) if dash(line).is_some() => Some(block_list(&rest)?),
            Some(_) => return Err("it holds fields inside a field".into()),
        };
        return Ok(Field { value, comment: None });
    }
    if start.starts_with(['|', '>']) {
        return Err("its text runs over several lines".into());
    }
    let mut parser = Parser { text: raw, at: 0, depth: 0 };
    parser.space();
    let value = if raw[parser.at..].starts_with(['"', '\'', '[', '{']) {
        parser.value()?
    } else {
        let mut text = parser.plain(false).to_owned();
        for line in lines.filter(|line| !is_blank(line)) {
            text = format!("{text} {}", line.trim());
            parser.at = raw.len();
        }
        typed(&text)
    };
    let end = parser.at;
    parser.space();
    let rest = &raw[parser.at..];
    if rest.is_empty() {
        Ok(Field { value: Some(value), comment: None })
    } else if rest.starts_with('#') && parser.at > end {
        Ok(Field { value: Some(value), comment: Some(end) })
    } else {
        Err("there is more text after the value".into())
    }
}

fn is_blank(line: &str) -> bool {
    let line = line.trim();
    line.is_empty() || line.starts_with('#')
}

/// The spaces before a list dash, and what follows it.
fn dash(line: &str) -> Option<(usize, &str)> {
    let item = line.trim_start().strip_prefix('-')?;
    let indent = line.len() - line.trim_start().len();
    (item.is_empty() || item.starts_with(char::is_whitespace)).then_some((indent, item))
}

fn block_list(lines: &[&str]) -> Result<Value, String> {
    let indent = lines.first().and_then(|line| dash(line)).map_or(0, |(indent, _)| indent);
    let mut items: Vec<Vec<&str>> = Vec::new();
    for line in lines {
        match dash(line) {
            Some((at, item)) if at == indent => items.push(vec![item]),
            Some(_) => return Err("it holds a list inside a list".into()),
            None => items.last_mut().ok_or("the list has no first item")?.push(line),
        }
    }
    let read_item = |lines: Vec<&str>| {
        if lines.iter().all(|line| pair(line).is_some()) {
            let mut map = Map::new();
            for (name, value) in lines.iter().filter_map(|line| pair(line)) {
                map.insert(name.to_owned(), read(value)?.value.unwrap_or(Value::Null));
            }
            return Ok(Value::Object(map));
        }
        match lines[..] {
            [line] => Ok(read(line)?.value.unwrap_or(Value::Null)),
            _ => Err("a list item runs over several lines".to_owned()),
        }
    };
    items.into_iter().map(read_item).collect::<Result<_, _>>().map(Value::Array)
}

/// Splits `name: value`, as YAML does: the colon needs a space after it.
fn pair(line: &str) -> Option<(&str, &str)> {
    let line = line.trim();
    if line.starts_with(['"', '\'', '[', '{']) {
        return None;
    }
    line.split_once(": ").or_else(|| line.strip_suffix(':').map(|name| (name, "")))
}

fn typed(text: &str) -> Value {
    match text {
        "null" | "~" => Value::Null,
        "true" => Value::Bool(true),
        "false" => Value::Bool(false),
        _ => number(text).map_or_else(|| Value::String(text.to_owned()), Value::Number),
    }
}

/// Reads a number exactly. `serde_json` by default may be off in the last digit.
fn number(text: &str) -> Option<Number> {
    let digits = text.strip_prefix('-').unwrap_or(text);
    let whole = digits.split(['.', 'e', 'E']).next()?;
    let is_number = !whole.is_empty()
        && whole.bytes().all(|byte| byte.is_ascii_digit())
        && (whole == "0" || !whole.starts_with('0'))
        && digits.ends_with(|c: char| c.is_ascii_digit())
        && !digits.contains(".e")
        && !digits.contains(".E");
    if !is_number {
        return None;
    }
    if let Ok(number) = text.parse::<u64>() {
        return Some(number.into());
    }
    // `-0` is a decimal number in JSON: as a whole number it would lose its sign.
    if let (Ok(number), true) = (text.parse::<i64>(), text != "-0") {
        return Some(number.into());
    }
    text.parse::<f64>().ok().and_then(Number::from_f64)
}

struct Parser<'a> {
    text: &'a str,
    at: usize,
    depth: usize,
}

impl<'a> Parser<'a> {
    fn rest(&self) -> &'a str {
        &self.text[self.at..]
    }

    fn space(&mut self) {
        self.at += self.rest().len() - self.rest().trim_start_matches([' ', '\t', '\r', '\n']).len();
    }

    fn take(&mut self, c: char) -> bool {
        let found = self.rest().starts_with(c);
        if found {
            self.at += c.len_utf8();
        }
        found
    }

    fn value(&mut self) -> Result<Value, String> {
        self.space();
        match self.rest().chars().next() {
            Some('"' | '\'') => self.quoted().map(Value::String),
            Some('[') => self.nested(Self::list),
            Some('{') => self.nested(Self::map),
            _ => match self.plain(true) {
                "" => Err("a value is missing".into()),
                text => Ok(typed(text)),
            },
        }
    }

    fn nested(&mut self, read: fn(&mut Self) -> Result<Value, String>) -> Result<Value, String> {
        self.at += 1;
        self.depth += 1;
        if self.depth > MAX_NESTING {
            return Err(format!("it is nested more than {MAX_NESTING} levels deep"));
        }
        let value = read(self);
        self.depth -= 1;
        value
    }

    fn list(&mut self) -> Result<Value, String> {
        let mut items = Vec::new();
        loop {
            self.space();
            if self.take(']') {
                return Ok(Value::Array(items));
            }
            items.push(self.value()?);
            self.space();
            if !self.take(',') && !self.rest().starts_with(']') {
                return Err("a list has no `]` or `,` where one is needed".into());
            }
        }
    }

    fn map(&mut self) -> Result<Value, String> {
        let mut map = Map::new();
        loop {
            self.space();
            if self.take('}') {
                return Ok(Value::Object(map));
            }
            let name = if self.rest().starts_with(['"', '\'']) {
                self.quoted()?
            } else {
                self.plain(true).to_owned()
            };
            self.space();
            if !self.take(':') {
                return Err("a name in `{}` has no `:` after it".into());
            }
            let value = self.value()?;
            map.insert(name, value);
            self.space();
            if !self.take(',') && !self.rest().starts_with('}') {
                return Err("a `{` has no `}` or `,` where one is needed".into());
            }
        }
    }

    fn quoted(&mut self) -> Result<String, String> {
        let text = self.rest();
        let open = "a quote is not closed";
        if text.starts_with('\'') {
            let mut end = 1;
            loop {
                end += text[end..].find('\'').ok_or(open)? + 1;
                if !text[end..].starts_with('\'') {
                    break;
                }
                end += 1;
            }
            self.at += end;
            return Ok(text[1..end - 1].replace("''", "'"));
        }
        let mut escaped = false;
        for (index, byte) in text.bytes().enumerate().skip(1) {
            match byte {
                _ if escaped => escaped = false,
                b'\\' => escaped = true,
                b'"' => {
                    self.at += index + 1;
                    return serde_json::from_str(&text[..=index])
                        .map_err(|_| "the text in double quotes is not valid JSON".into());
                }
                _ => {}
            }
        }
        Err(open.into())
    }

    /// Unquoted text, up to a comment, the end of the line or, inside a list, the next mark.
    fn plain(&mut self, inside: bool) -> &'a str {
        let text = self.rest();
        let mut end = text.len();
        let mut before = ' ';
        for (index, c) in text.char_indices() {
            let next = text[index + c.len_utf8()..].chars().next();
            let colon = c == ':' && next.is_none_or(|next| next.is_whitespace() || ",[]{}".contains(next));
            if c == '\n' || (c == '#' && before.is_whitespace()) || (inside && (",[]{}".contains(c) || colon))
            {
                end = index;
                break;
            }
            before = c;
        }
        let text = text[..end].trim_end();
        self.at += text.len();
        text
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn reads_what_people_and_programs_write() {
        for (raw, expected) in [
            (" 12\n", json!(12)),
            (" 12 apples # sold\n", json!("12 apples")),
            (" a: b#c\n", json!("a: b#c")),
            (" 007\n", json!("007")),
            (" -1.5e3\n", json!(-1500.0)),
            (" 1.\n", json!("1.")),
            (" inf\n", json!("inf")),
            (" ~\n", json!(null)),
            (" 'it''s' # c\n", json!("it's")),
            (" \"a\\n\\\"#\"\r\n", json!("a\n\"#")),
            (
                " [a, \"b\", 'c', [1], {x: 1, \"y\":2}, https://a.b/c]\n",
                json!(["a", "b", "c", [1], {"x": 1, "y": 2}, "https://a.b/c"]),
            ),
            (" [a,\n  b,\n]\n", json!(["a", "b"])),
            (" [[note|x]]\n", json!([["note|x"]])),
            ("\n- a\n- [[b]]\n", json!(["a", [["b"]]])),
            (" # c\n  - source: x: y\n    quote: z\n  - w\n", json!([{"source": "x: y", "quote": "z"}, "w"])),
            (" one\n  two\n", json!("one two")),
        ] {
            assert_eq!(read(raw).map(|field| field.value), Ok(Some(expected)), "{raw:?}");
        }
        assert_eq!(read("  # only a comment\n"), Ok(Field::default()));
        assert_eq!(read(" a  # b\n").map(|field| field.comment), Ok(Some(2)));
    }

    #[test]
    fn refuses_what_it_does_not_understand() {
        let nested = |levels: usize| format!(" {}{}\n", "[".repeat(levels), "]".repeat(levels));
        assert!(read(&nested(MAX_NESTING)).is_ok() && read(&nested(MAX_NESTING + 1)).is_err());
        let deep = format!(" {}", "[".repeat(100_000));
        for raw in [
            " [1, 2\n",
            " \"a\n",
            " 'a\n",
            " {a}\n",
            " [a] b\n",
            " |\n  x\n",
            "\n  a: b\n",
            "\n- a\n  - b\n",
            " [a,,b]\n",
            " \"\\x\"\n",
            &deep,
        ] {
            assert!(read(raw).is_err(), "{:?} was accepted", &raw[..raw.len().min(20)]);
        }
    }
}
