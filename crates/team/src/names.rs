//! Names of files that come from others. A name that is safe on one system may lead outside a folder, or to a
//! device, on another, so one rule holds everywhere.

use std::collections::BTreeMap;

use factkeep_contract::Key;

/// What ends the name of a folder that is one artifact.
pub(crate) const FOLDER: &str = ".folder";
const LONGEST_PART: usize = 200;

/// Checks the paths in a folder artifact, which are relative and use `/`. The error names the path.
pub fn check<'a>(paths: impl IntoIterator<Item = &'a str>) -> Result<(), String> {
    let mut files = BTreeMap::new();
    let mut folders = BTreeMap::new();
    for path in paths {
        for part in path.split('/') {
            if let Some(why) = wrong(part) {
                return Err(format!("the path {path:?} cannot be used: {why}. Rename it"));
            }
        }
        let lower = path.to_lowercase();
        if let Some(other) = files.insert(lower.clone(), path) {
            return Err(format!("{other:?} and {path:?} are one file on some computers: rename one"));
        }
        for (end, _) in path.match_indices('/') {
            let folder = &path[..end];
            if let Some(other) =
                folders.insert(folder.to_lowercase(), folder).filter(|other| *other != folder)
            {
                return Err(format!("{other:?} and {folder:?} are one folder on some computers: rename one"));
            }
        }
    }
    match files.iter().find(|(lower, _)| folders.contains_key(*lower)) {
        Some((_, path)) => Err(format!("{path:?} is a file and also a folder: rename one")),
        None => Ok(()),
    }
}

/// Why this cannot be the name of a file or folder.
fn wrong(part: &str) -> Option<&'static str> {
    let bad = |c: char| c.is_control() || invisible(c) || "\\:*?\"<>|/".contains(c);
    if part.is_empty() {
        Some("a part of it is empty")
    } else if part == "." || part == ".." {
        Some("`.` and `..` lead elsewhere")
    } else if part.len() > LONGEST_PART {
        Some("a part of it is longer than 200 bytes")
    } else if part.starts_with(char::is_whitespace) || part.ends_with(char::is_whitespace) {
        Some("a part begins or ends with a space")
    } else if part.ends_with('.') {
        Some("a part ends with a dot")
    } else if part.contains(bad) {
        Some("it has one of \\ : * ? \" < > | or a character that cannot be seen")
    } else if reserved(part) {
        Some("Windows keeps this name for a device")
    } else if part.eq_ignore_ascii_case(".git") {
        Some("`.git` can run programs")
    } else {
        None
    }
}

/// Characters that show nothing, or that turn the direction of the text, so a name looks like another one.
fn invisible(c: char) -> bool {
    matches!(c, '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}'
        | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{fff9}'..='\u{fffb}' | '\u{e0000}'..='\u{e007f}')
}

/// Whether Windows takes this for a device, whatever follows the first dot.
fn reserved(part: &str) -> bool {
    let stem = part.split('.').next().unwrap_or_default().trim_end().to_ascii_lowercase();
    let port = |name: &str| {
        let mut rest = name.chars();
        matches!((rest.next(), rest.next()), (Some('1'..='9' | '¹' | '²' | '³'), None))
    };
    matches!(stem.as_str(), "con" | "prn" | "aux" | "nul" | "conin$" | "conout$")
        || stem.strip_prefix("com").or_else(|| stem.strip_prefix("lpt")).is_some_and(port)
}

/// Where an artifact lies, without its ending. A segment that is no good name of a file stands between two `_`,
/// which no key has at its start.
pub(crate) fn path_of(key: &Key) -> String {
    let on_disk = |segment: &str| {
        let odd = wrong(segment).is_some() || segment.ends_with(FOLDER);
        if odd { format!("_{segment}_") } else { segment.to_owned() }
    };
    key.as_str().split('/').map(on_disk).collect::<Vec<_>>().join("/")
}

/// The key of what lies at this path, which has no ending any more.
pub(crate) fn key_of(path: &str) -> Result<Key, String> {
    let in_key = |part: &str| {
        part.strip_prefix('_').and_then(|rest| rest.strip_suffix('_')).unwrap_or(part).to_owned()
    };
    let text = path.split('/').map(in_key).collect::<Vec<_>>().join("/");
    Key::parse(&text).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Scenario: agent-workspace: A name that leads outside
    #[test]
    fn a_path_stays_inside_on_every_system() {
        for bad in [
            "",
            "/etc/passwd",
            "../x",
            "a/../b",
            "a/./b",
            "a//b",
            "a/",
            "a\\b",
            "C:x",
            "c:/x",
            "a\0b",
            "a\nb",
            "con",
            "a/NUL.txt",
            "Com1",
            "lpt¹.md",
            "aux .md",
            "x.",
            "x ",
            " x",
            "a/.GIT/config",
            "a\u{202e}b",
            "a\u{200b}",
            "what?",
        ] {
            assert!(check([bad]).is_err(), "{bad:?} was accepted");
        }
        assert!(check([&*"a".repeat(201)]).is_err());
        check([
            "a/b.md",
            "a/c.md",
            ".gitignore",
            "Über uns.html",
            "a.b/c",
            "console.md",
            "com10",
            "日本.csv",
        ])
        .unwrap();
    }

    /// Scenario: agent-workspace: A name that leads outside
    #[test]
    fn two_names_that_are_one_on_some_systems() {
        for bad in [["a.md", "A.md"], ["x/a", "X/b"], ["Ü", "ü"], ["a", "a/b"], ["a/b", "A"], ["a", "a"]] {
            let error = check(bad).unwrap_err();
            assert!(error.contains("rename"), "{error}");
        }
    }

    #[test]
    fn a_key_finds_its_way_back() {
        for text in ["reports/weekly", "con", "a/nul.x/b", "a.", "site.folder/x", "x_", "v1.2"] {
            let key = Key::parse(text).unwrap();
            let path = path_of(&key);
            check([&*path]).unwrap();
            assert_eq!(key_of(&path).unwrap(), key, "{path}");
        }
    }
}
