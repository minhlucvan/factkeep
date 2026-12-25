//! Finds links in notes.

/// One line outside a code block.
pub struct Line<'a> {
    /// From 1, within the text given.
    pub number: usize,
    /// Where the line starts, within the text given.
    pub start: usize,
    /// The line with its ending.
    pub raw: &'a str,
}

/// The lines that are not inside a fenced code block.
pub fn prose(text: &str) -> impl Iterator<Item = Line<'_>> {
    let mut fence: Option<(char, usize)> = None;
    let mut next = 0;
    text.split_inclusive('\n').enumerate().filter_map(move |(index, raw)| {
        let start = next;
        next += raw.len();
        let line = raw.trim();
        let mark = line.chars().next().filter(|c| "`~".contains(*c));
        let length = mark.map_or(0, |mark| line.chars().take_while(|c| *c == mark).count());
        match (fence, mark) {
            (Some((open, long)), Some(mark)) if mark == open && length >= long && line.len() == length => {
                fence = None;
                None
            }
            (Some(_), _) => None,
            (None, Some(mark)) if length >= 3 && !(mark == '`' && line[length..].contains('`')) => {
                fence = Some((mark, length));
                None
            }
            (None, _) => Some(Line { number: index + 1, start, raw }),
        }
    })
}

/// A line with everything inside backticks made blank.
pub fn without_code(line: &str) -> String {
    let mut made = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(open) = rest.find('`') {
        let long = rest[open..].len() - rest[open..].trim_start_matches('`').len();
        let (before, after) = (&rest[..open], &rest[open + long..]);
        made.push_str(before);
        // The code ends at the next run of exactly as many backticks.
        let mut at = 0;
        let close = loop {
            let Some(found) = after[at..].find('`').map(|found| found + at) else { break None };
            let run = after[found..].len() - after[found..].trim_start_matches('`').len();
            if run == long {
                break Some(found + run);
            }
            at = found + run;
        };
        match close {
            Some(end) => rest = &after[end..],
            None => rest = after,
        }
        made.push(' ');
    }
    made.push_str(rest);
    made
}

/// The note a wikilink names, without its label and heading.
pub fn target(link: &str) -> &str {
    let link = link.split('|').next().unwrap_or(link);
    // In a table the line before the label is written `\|`.
    let link = link.strip_suffix('\\').unwrap_or(link);
    link.split('#').next().unwrap_or(link).trim()
}

/// The targets of the wikilinks in a line.
pub fn wikilinks(line: &str) -> Vec<&str> {
    let parts = line.split("[[").skip(1);
    parts
        .filter_map(|part| part.split_once("]]"))
        .filter(|(link, _)| !link.contains(['[', ']']))
        .map(|(link, _)| target(link))
        .filter(|target| !target.is_empty())
        .collect()
}

/// The files that the Markdown links in a line name. Links to other sites are left out.
pub fn files(line: &str) -> Vec<String> {
    let mut found = Vec::new();
    for part in line.split("](").skip(1) {
        let target = match part.trim_start().strip_prefix('<') {
            Some(rest) => rest.split('>').next().unwrap_or_default(),
            None => {
                let mut open = 0;
                let end = part.find(|c: char| {
                    open += i32::from(c == '(') - i32::from(c == ')');
                    open < 0 || c.is_whitespace()
                });
                &part[..end.unwrap_or(part.len())]
            }
        };
        let target = target.split(['#', '?']).next().unwrap_or_default();
        let scheme = target.split_once(':').is_some_and(|(scheme, _)| {
            scheme.len() > 1 && scheme.chars().all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
        });
        if !target.is_empty() && !scheme && !target.starts_with("//") {
            found.push(decoded(target));
        }
    }
    found
}

fn decoded(text: &str) -> String {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();
    while let [first, tail @ ..] = rest {
        let hex = |byte: u8| (byte as char).to_digit(16);
        if let (b'%', [high, low, after @ ..]) = (first, tail)
            && let (Some(high), Some(low)) = (hex(*high), hex(*low))
        {
            bytes.push((high * 16 + low) as u8);
            rest = after;
        } else {
            bytes.push(*first);
            rest = tail;
        }
    }
    String::from_utf8(bytes).unwrap_or_else(|_| text.to_owned())
}

/// A path as it must be written inside a Markdown link.
pub fn encoded(path: &str) -> String {
    let mut made = String::new();
    for c in path.chars() {
        if c.is_ascii_alphanumeric() || "/._-~".contains(c) || !c.is_ascii() {
            made.push(c);
        } else {
            made.push_str(&format!("%{:02X}", u32::from(c)));
        }
    }
    made
}

/// Joins a link to the folder of the note it is in. `None` if it climbs out of the top folder.
pub fn joined(from: &str, target: &str) -> Option<String> {
    let folder = from.rsplit_once('/').map_or("", |(folder, _)| folder);
    let (folder, target) = target.strip_prefix('/').map_or((folder, target), |target| ("", target));
    let mut parts: Vec<&str> = folder.split('/').filter(|part| !part.is_empty()).collect();
    for part in target.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    Some(parts.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_is_not_prose() {
        let text = "a\n````md\n```\n[[no]]\n````\nb\n``` x ` y\nc `[[no]]` d ``e ` f`` g\n~~~\nh";
        let lines: Vec<_> = prose(text).map(|line| (line.number, line.raw.trim())).collect();
        assert_eq!(lines[..2], [(1, "a"), (6, "b")]);
        assert_eq!(lines.len(), 4);
        assert_eq!(without_code("c `[[no]]` d ``e ` f`` g ` h"), "c   d   g   h");
    }

    #[test]
    fn finds_targets() {
        assert_eq!(wikilinks("[[a]] ![[b c#d|e]] [[#f]] [[g\\|h]] [[i"), ["a", "b c", "g"]);
        assert_eq!(
            files("[a](b.md) [c](<d e.md>) [f](g(1).md 'h') [i](j%20k#l) [m](https://n) [o](#p)"),
            ["b.md", "d e.md", "g(1).md", "j k"]
        );
        assert_eq!(joined("a/b.md", "../c.md").as_deref(), Some("c.md"));
        assert_eq!(joined("a/b.md", "../../c.md"), None);
        assert_eq!(joined("a/b.md", "/c.md").as_deref(), Some("c.md"));
        assert_eq!(decoded(&encoded("a (b)/đ%\n.md")), "a (b)/đ%\n.md");
    }
}
