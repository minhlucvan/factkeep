//! A strict reader of XML that says at which bytes everything stands, so that a change can replace only these bytes.
//!
//! It knows what Office writes: UTF-8, and no document type. Everything else is refused, not guessed.

use std::borrow::Cow;
use std::ops::Range;

use crate::Refusal;

const DEEPEST: usize = 256;
const MOST_ATTRIBUTES: usize = 128;
/// Every name is looked up among them, so there must be few.
const MOST_PREFIXES: usize = 256;

/// The families of names that Office uses. Files that follow the strict form of the standard have other addresses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Space {
    None,
    Xml,
    Sheet,
    Word,
    Slide,
    Drawing,
    Link,
    Mixed,
    Relations,
    Types,
    /// An attribute that explains a prefix.
    Names,
    Other,
}

fn space(address: &str) -> Space {
    match address {
        "" => Space::None,
        "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
        | "http://purl.oclc.org/ooxml/spreadsheetml/main" => Space::Sheet,
        "http://schemas.openxmlformats.org/wordprocessingml/2006/main"
        | "http://purl.oclc.org/ooxml/wordprocessingml/main" => Space::Word,
        "http://schemas.openxmlformats.org/presentationml/2006/main"
        | "http://purl.oclc.org/ooxml/presentationml/main" => Space::Slide,
        "http://schemas.openxmlformats.org/drawingml/2006/main"
        | "http://purl.oclc.org/ooxml/drawingml/main" => Space::Drawing,
        "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
        | "http://purl.oclc.org/ooxml/officeDocument/relationships" => Space::Link,
        "http://schemas.openxmlformats.org/markup-compatibility/2006" => Space::Mixed,
        "http://schemas.openxmlformats.org/package/2006/relationships" => Space::Relations,
        "http://schemas.openxmlformats.org/package/2006/content-types" => Space::Types,
        _ => Space::Other,
    }
}

pub struct Attribute<'a> {
    pub space: Space,
    pub name: &'a str,
    /// The value as it stands in the file.
    raw: &'a str,
    /// Its bytes, with the white space before it.
    pub at: Range<usize>,
}

impl Attribute<'_> {
    pub fn value(&self) -> Cow<'_, str> {
        plain(self.raw)
    }
}

pub struct Tag<'a> {
    pub space: Space,
    /// The name without its prefix.
    pub name: &'a str,
    /// The prefix with its colon, or nothing.
    pub prefix: &'a str,
    pub attributes: Vec<Attribute<'a>>,
    /// The bytes of the tag itself.
    pub at: Range<usize>,
    /// Whether it ends at once, as in `<c/>`. An [`Event::End`] follows all the same.
    pub closed: bool,
}

impl Tag<'_> {
    pub fn is(&self, space: Space, name: &str) -> bool {
        self.space == space && self.name == name
    }

    /// The value of an attribute without a prefix, or with the prefix of the element's own family.
    pub fn get(&self, name: &str) -> Option<String> {
        self.find(name).map(|found| found.value().into_owned())
    }

    pub fn find(&self, name: &str) -> Option<&Attribute<'_>> {
        self.attributes
            .iter()
            .find(|found| found.name == name && (found.space == Space::None || found.space == self.space))
    }

    pub fn get_in(&self, space: Space, name: &str) -> Option<String> {
        let found = self.attributes.iter().find(|found| found.name == name && found.space == space)?;
        Some(found.value().into_owned())
    }

    /// Whether an attribute says yes. An element such as `<w:trackRevisions/>` says yes without one.
    pub fn yes(&self, name: &str, without: bool) -> bool {
        self.get(name).map_or(without, |value| matches!(value.as_str(), "1" | "true" | "on"))
    }
}

pub enum Event<'a> {
    Start(Tag<'a>),
    /// The end of an element: its family, its name and the bytes of the tag. They are empty after `<c/>`.
    End(Space, &'a str, Range<usize>),
    Text(Cow<'a, str>),
    /// A comment or an instruction for a program. Only [`Reader::of_all`] gives them.
    Aside(&'a str),
}

struct Open<'a> {
    full: &'a str,
    space: Space,
    name: &'a str,
    /// How many prefixes were known before it.
    known: usize,
}

pub struct Reader<'a> {
    part: &'a str,
    text: &'a str,
    at: usize,
    open: Vec<Open<'a>>,
    prefixes: Vec<(&'a str, Space)>,
    /// The last tag was `<c/>`, so its end comes next.
    ends: bool,
    had_root: bool,
    /// It gives comments and instructions too.
    tells_all: bool,
}

impl<'a> Reader<'a> {
    /// A reader that gives everything, for a text that was decoded already. What its head says of its encoding is over.
    pub fn of_all(part: &'a str, text: &'a str) -> Self {
        Self {
            part,
            text,
            at: 0,
            open: Vec::new(),
            prefixes: vec![("xml", Space::Xml)],
            ends: false,
            had_root: false,
            tells_all: true,
        }
    }

    pub fn new(part: &'a str, text: &'a str) -> Result<Self, Refusal> {
        let reader = Self { tells_all: false, ..Self::of_all(part, text) };
        if says_utf_8(text) { Ok(reader) } else { Err(reader.broken("it is not written in UTF-8")) }
    }

    pub fn broken(&self, problem: &str) -> Refusal {
        Refusal::Broken { at: self.part.to_owned(), problem: problem.to_owned() }
    }

    /// How many elements are open.
    pub fn depth(&self) -> usize {
        self.open.len()
    }

    fn rest(&self) -> &'a str {
        self.text.get(self.at..).unwrap_or_default()
    }

    /// The next event, or `None` at the end of the part.
    pub fn next(&mut self) -> Result<Option<Event<'a>>, Refusal> {
        if self.ends {
            self.ends = false;
            return self.close(self.at..self.at).map(Some);
        }
        loop {
            let rest = self.rest();
            if rest.is_empty() {
                let whole = self.open.is_empty() && self.had_root;
                return if whole { Ok(None) } else { Err(self.broken("it ends too early")) };
            }
            if let Some(rest) = rest.strip_prefix("<!--") {
                let aside = self.pass(rest, 4, "-->")?;
                if self.tells_all {
                    return Ok(Some(Event::Aside(aside)));
                }
            } else if let Some(rest) = rest.strip_prefix("<?") {
                let aside = self.pass(rest, 2, "?>")?;
                if self.tells_all {
                    return Ok(Some(Event::Aside(aside)));
                }
            } else if let Some(rest) = rest.strip_prefix("<![CDATA[") {
                let text = self.pass(rest, 9, "]]>")?;
                self.check_inside(text)?;
                return Ok(Some(Event::Text(lines(text))));
            } else if rest.starts_with("<!") {
                return Err(self.broken("it brings its own document type"));
            } else if let Some(rest) = rest.strip_prefix("</") {
                let start = self.at;
                let name = self.pass(rest, 2, ">")?.trim_end_matches(white);
                if self.open.last().is_none_or(|open| open.full != name) {
                    return Err(self.broken("the tags do not match"));
                }
                return self.close(start..self.at).map(Some);
            } else if rest.starts_with('<') {
                return self.start().map(|tag| Some(Event::Start(tag)));
            } else {
                let text = rest.split('<').next().unwrap_or(rest);
                self.at += text.len();
                self.check_inside(text)?;
                if self.open.is_empty() {
                    continue;
                }
                self.check_entities(text)?;
                return Ok(Some(Event::Text(plain(text))));
            }
        }
    }

    /// Goes behind the next `end`, and gives what stood before it.
    fn pass(&mut self, rest: &'a str, begin: usize, end: &str) -> Result<&'a str, Refusal> {
        let (inside, _) = rest.split_once(end).ok_or_else(|| self.broken("a tag has no end"))?;
        self.at += begin + inside.len() + end.len();
        Ok(inside)
    }

    fn check_inside(&self, text: &str) -> Result<(), Refusal> {
        if text.bytes().any(|byte| byte < b' ' && !matches!(byte, b'\t' | b'\n' | b'\r')) {
            return Err(self.broken("it holds a sign that XML does not allow"));
        }
        if self.open.is_empty() && !text.trim_matches(white).is_empty() {
            return Err(self.broken("it holds words outside of every tag"));
        }
        Ok(())
    }

    fn check_entities(&self, text: &str) -> Result<(), Refusal> {
        if text.split('&').skip(1).all(|rest| entity(rest).is_some()) {
            return Ok(());
        }
        Err(self.broken("it names an entity that XML does not have"))
    }

    fn close(&mut self, at: Range<usize>) -> Result<Event<'a>, Refusal> {
        let open = self.open.pop().ok_or_else(|| self.broken("the tags do not match"))?;
        self.prefixes.truncate(open.known);
        Ok(Event::End(open.space, open.name, at))
    }

    fn start(&mut self) -> Result<Tag<'a>, Refusal> {
        if self.open.is_empty() && std::mem::replace(&mut self.had_root, true) {
            return Err(self.broken("it has more than one root"));
        }
        if self.open.len() == DEEPEST {
            return Err(self.broken("it is nested too deep"));
        }
        let (start, known) = (self.at, self.prefixes.len());
        self.at += 1;
        let full = self.name()?;
        let mut found: Vec<(&'a str, &'a str, Range<usize>)> = Vec::new();
        let closed = loop {
            let before = self.at;
            let rest = self.rest();
            self.at += rest.len() - rest.trim_start_matches(white).len();
            let rest = self.rest();
            if rest.starts_with('>') {
                self.at += 1;
                break false;
            }
            if rest.starts_with("/>") {
                self.at += 2;
                break true;
            }
            if self.at == before {
                return Err(self.broken("a tag is not written as XML"));
            }
            if found.len() == MOST_ATTRIBUTES {
                return Err(self.broken("a tag has too many attributes"));
            }
            let name = self.name()?;
            let raw = self.value()?;
            if found.iter().any(|(known, ..)| *known == name) {
                return Err(self.broken("a tag has the same attribute twice"));
            }
            match name.strip_prefix("xmlns") {
                Some("") => self.prefixes.push(("", space(&plain(raw)))),
                Some(prefix) if prefix.starts_with(':') => {
                    self.prefixes.push((prefix.trim_start_matches(':'), space(&plain(raw))));
                }
                _ => {}
            }
            if self.prefixes.len() > MOST_PREFIXES {
                return Err(self.broken("it explains too many prefixes"));
            }
            found.push((name, raw, before..self.at));
        };
        let mut attributes = Vec::with_capacity(found.len());
        for (full, raw, at) in found {
            let (prefix, name) = parted(full);
            let space = match prefix {
                "" => Space::None,
                "xmlns:" => Space::Names,
                _ => self.known(prefix)?,
            };
            attributes.push(Attribute { space, name, raw, at });
        }
        let (prefix, name) = parted(full);
        let space = self.known(prefix)?;
        self.open.push(Open { full, space, name, known });
        self.ends = closed;
        Ok(Tag { space, name, prefix, attributes, at: start..self.at, closed })
    }

    fn known(&self, prefix: &str) -> Result<Space, Refusal> {
        let prefix = prefix.trim_end_matches(':');
        match self.prefixes.iter().rev().find(|(known, _)| *known == prefix) {
            Some((_, space)) => Ok(*space),
            None if prefix.is_empty() => Ok(Space::None),
            None => Err(self.broken("it uses a prefix that it does not explain")),
        }
    }

    fn name(&mut self) -> Result<&'a str, Refusal> {
        let rest = self.rest();
        let ends = |sign: char| white(sign) || sign.is_control() || "<>&'\"=/".contains(sign);
        let name = rest.split(ends).next().unwrap_or_default();
        if name.is_empty() || name.starts_with(':') || name.ends_with(':') || name.matches(':').count() > 1 {
            return Err(self.broken("a tag is not written as XML"));
        }
        self.at += name.len();
        Ok(name)
    }

    /// Reads `="value"`.
    fn value(&mut self) -> Result<&'a str, Refusal> {
        let wrong = "an attribute is not written as XML";
        let rest = self.rest();
        let inner =
            rest.trim_start_matches(white).strip_prefix('=').map(|rest| rest.trim_start_matches(white));
        let inner = inner.ok_or_else(|| self.broken(wrong))?;
        let quote = inner
            .chars()
            .next()
            .filter(|sign| matches!(sign, '"' | '\''))
            .ok_or_else(|| self.broken(wrong))?;
        let inner = inner.get(1..).unwrap_or_default();
        let (raw, _) = inner.split_once(quote).ok_or_else(|| self.broken(wrong))?;
        if raw.contains('<') || raw.bytes().any(|byte| byte < b' ' && !matches!(byte, b'\t' | b'\n' | b'\r'))
        {
            return Err(self.broken(wrong));
        }
        self.check_entities(raw)?;
        self.at += rest.len() - inner.len() + raw.len() + 1;
        Ok(raw)
    }

    /// Goes behind the end of the element that was just opened, and gives the bytes of its end tag.
    pub fn skip(&mut self) -> Result<Range<usize>, Refusal> {
        let outside = self.depth().saturating_sub(1);
        loop {
            match self.next()? {
                Some(Event::End(_, _, at)) if self.depth() == outside => return Ok(at),
                Some(_) => {}
                None => return Err(self.broken("it ends too early")),
            }
        }
    }

    /// Goes behind the end of the element that was just opened, and gives its own words and the bytes of its end tag.
    pub fn words(&mut self) -> Result<(String, Range<usize>), Refusal> {
        let outside = self.depth().saturating_sub(1);
        let mut words = String::new();
        loop {
            match self.next()? {
                Some(Event::Text(text)) if self.depth() == outside + 1 => words += &text,
                Some(Event::End(_, _, at)) if self.depth() == outside => return Ok((words, at)),
                Some(_) => {}
                None => return Err(self.broken("it ends too early")),
            }
        }
    }
}

/// Whether the head of a text names UTF-8, or nothing else.
pub fn says_utf_8(text: &str) -> bool {
    let head = text.strip_prefix("<?xml").and_then(|rest| rest.split_once("?>")).map(|(head, _)| head);
    let Some((_, encoding)) = head.and_then(|head| head.split_once("encoding")) else { return true };
    let encoding = encoding.trim_start_matches([' ', '=', '"', '\'']).to_ascii_lowercase();
    encoding.starts_with("utf-8") || encoding.starts_with("us-ascii")
}

fn white(sign: char) -> bool {
    matches!(sign, ' ' | '\t' | '\n' | '\r')
}

/// Parts `w:p` into `w:` and `p`.
fn parted(full: &str) -> (&str, &str) {
    full.find(':').and_then(|at| full.split_at_checked(at + 1)).unwrap_or(("", full))
}

/// The sign that stands for the text up to `;`, and the text behind it.
fn entity(rest: &str) -> Option<(char, &str)> {
    let (name, rest) = rest.split_once(';')?;
    let sign = match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        _ => {
            let number = name.strip_prefix('#')?;
            let (digits, base) = number.strip_prefix('x').map_or((number, 10), |digits| (digits, 16));
            if digits.starts_with('+') {
                return None;
            }
            let sign = u32::from_str_radix(digits, base).ok().and_then(char::from_u32)?;
            Some(sign).filter(|sign| *sign >= ' ' || matches!(sign, '\t' | '\n' | '\r'))?
        }
    };
    Some((sign, rest))
}

/// XML reads every end of a line as one sign.
fn lines(text: &str) -> Cow<'_, str> {
    if text.contains('\r') { text.replace("\r\n", "\n").replace('\r', "\n").into() } else { text.into() }
}

/// The words that a text of XML stands for. Its entities were checked before.
fn plain(raw: &str) -> Cow<'_, str> {
    let raw = lines(raw);
    let Some((first, _)) = raw.split_once('&') else { return raw };
    let mut out = String::with_capacity(raw.len());
    out += first;
    for part in raw.split('&').skip(1) {
        match entity(part) {
            Some((sign, rest)) => {
                out.push(sign);
                out += rest;
            }
            None => out += part,
        }
    }
    out.into()
}

/// Writes words as XML, for a text or for an attribute in double quotes.
pub fn escaped(words: &str) -> String {
    let mut out = String::with_capacity(words.len());
    for sign in words.chars() {
        match sign {
            '&' => out += "&amp;",
            '<' => out += "&lt;",
            '>' => out += "&gt;",
            '"' => out += "&quot;",
            '\r' => out += "&#13;",
            sign => out.push(sign),
        }
    }
    out
}

/// The attribute that keeps white space at the ends of the words, if they have any.
pub fn keeps_white(words: &str) -> &'static str {
    if words.trim_matches(white) == words && !words.contains(['\n', '\t']) {
        ""
    } else {
        " xml:space=\"preserve\""
    }
}

/// Whether words can stand in XML at all.
pub fn can_hold(words: &str) -> bool {
    !words.chars().any(|sign| {
        (sign < ' ' && !matches!(sign, '\t' | '\n')) || matches!(sign, '\u{7F}' | '\u{FFFE}' | '\u{FFFF}')
    })
}

/// New text for some bytes of a part.
pub struct Splice {
    pub at: Range<usize>,
    pub text: String,
}

/// Puts all splices in. Those at one empty place come in the order in which they are given.
pub fn spliced(part: &str, text: &str, mut splices: Vec<Splice>) -> Result<String, Refusal> {
    splices.sort_by_key(|splice| (splice.at.start, splice.at.end));
    let wrong = || Refusal::Broken { at: part.to_owned(), problem: "two edits meet in it".into() };
    let mut out =
        String::with_capacity(text.len() + splices.iter().map(|splice| splice.text.len()).sum::<usize>());
    let mut done = 0;
    for splice in &splices {
        out += text.get(done..splice.at.start).ok_or_else(wrong)?;
        out += &splice.text;
        done = splice.at.end;
    }
    out += text.get(done..).ok_or_else(wrong)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(text: &str) -> Result<String, Refusal> {
        let mut reader = Reader::new("a", text)?;
        let mut out = String::new();
        while let Some(event) = reader.next()? {
            match event {
                Event::Start(tag) => {
                    assert!(text[tag.at.clone()].starts_with('<') && text[tag.at.clone()].ends_with('>'));
                    out += &format!("<{}", tag.name);
                    for attribute in &tag.attributes {
                        assert!(text[attribute.at.clone()].trim().ends_with(['"', '\'']));
                        out += &format!(" {}={}", attribute.name, plain(attribute.raw));
                    }
                    out += ">";
                }
                Event::End(_, name, at) => {
                    assert!(text[at.clone()].is_empty() || text[at].starts_with("</"));
                    out += &format!("</{name}>");
                }
                Event::Text(text) => out += &text,
                Event::Aside(_) => panic!("nobody asked for these"),
            }
        }
        Ok(out)
    }

    #[test]
    fn it_reads_what_xml_has() {
        let text = "\u{20}<?xml?><!-- <a> --><a  b = '1>2' c=\"&#x41;&quot;\"\n><b/>x &lt;&#65;\r\n<![CDATA[<&]]></a >\n";
        assert_eq!(all(text).unwrap(), "<a b=1>2 c=A\"><b></b>x <A\n<&</a>");
    }

    #[test]
    fn it_refuses_what_is_no_xml() {
        for text in [
            "",
            "a",
            "<a>",
            "<a></b>",
            "</a>",
            "<a/><b/>",
            "<a/>x",
            "<a b/>",
            "<a b=1/>",
            "<a b='1'c='2'/>",
            "<a b='<'/>",
            "<a b='1' b='2'/>",
            "<x:a/>",
            "<a>&b;</a>",
            "<a>& </a>",
            "<a>&#0;</a>",
            "<a>&#xD800;</a>",
            "<a>\u{1}</a>",
            "<a",
            "<a b='",
            "<!-- ",
            "<a><!DOCTYPE a></a>",
            "< a/>",
            "<a:/>",
            "<a>&#+65;</a>",
        ] {
            assert!(all(text).is_err(), "{text}");
        }
    }

    #[test]
    fn a_family_ends_with_its_element() {
        let sheet = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
        let text = format!("<a><x:b xmlns:x=\"{sheet}\"><c xmlns=\"{sheet}\"/><c/></x:b><c/></a>");
        let mut reader = Reader::new("a", &text).unwrap();
        let mut found = Vec::new();
        while let Some(event) = reader.next().unwrap() {
            if let Event::Start(tag) = event {
                found.push((tag.name, tag.space));
            }
        }
        let none = Space::None;
        assert_eq!(found, [("a", none), ("b", Space::Sheet), ("c", Space::Sheet), ("c", none), ("c", none)]);
    }

    #[test]
    fn splices_that_meet_are_refused() {
        let splice = |at: Range<usize>, text: &str| Splice { at, text: text.into() };
        let both = vec![splice(3..5, "X"), splice(1..1, "a"), splice(1..1, "b")];
        assert_eq!(spliced("a", "012345", both).unwrap(), "0ab12X5");
        assert!(spliced("a", "012345", vec![splice(1..4, ""), splice(3..5, "")]).is_err());
        assert!(spliced("a", "012345", vec![splice(4..9, "")]).is_err());
    }
}
