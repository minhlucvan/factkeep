use std::collections::HashMap;
use std::collections::hash_map::Entry;

/// The longest path, and the longest name in it, in bytes.
const LONGEST: (usize, usize) = (1_000, 255);

/// Says what is wrong with the paths of a folder, or `None` if every computer can hold them side by side.
///
/// [`Artifact::read`](crate::Artifact::read) asks this. Ask it too before a folder from a disk becomes an artifact.
pub fn problem<'a>(paths: impl IntoIterator<Item = &'a str>) -> Option<String> {
    // Each name by the folder it is in and how a computer that ignores case reads it.
    let mut names: HashMap<(usize, String), (usize, &str, bool)> = HashMap::new();
    for path in paths {
        if path.len() > LONGEST.0 {
            let start: String = path.chars().take(60).collect();
            return Some(format!(
                "the path that starts with `{start}` is longer than 1,000 bytes: shorten it"
            ));
        }
        if let Some(wrong) = path.split('/').find_map(wrong_name) {
            return Some(format!("the path {path:?} {wrong}"));
        }
        let (mut folder, mut rest) = (0, Some(path));
        while let Some(left) = rest {
            let (name, below) =
                left.split_once('/').map_or((left, None), |(name, below)| (name, Some(below)));
            let next = names.len() + 1;
            let folded = name.chars().flat_map(char::to_uppercase).flat_map(char::to_lowercase).collect();
            folder = match names.entry((folder, folded)) {
                Entry::Vacant(free) => free.insert((next, name, below.is_none())).0,
                Entry::Occupied(taken) => {
                    let (id, other, is_file) = *taken.get();
                    if other != name || is_file || below.is_none() {
                        return Some(format!(
                            "some computers take `{name}` in the path {path:?} and `{other}` beside it for the same \
                             name: rename one"
                        ));
                    }
                    id
                }
            };
            rest = below;
        }
    }
    None
}

/// What is wrong with one name in a path, and what to do.
fn wrong_name(name: &str) -> Option<String> {
    let hidden = |c: char| {
        c.is_control()
            || matches!(c, '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}'
                | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{fff9}'..='\u{fffb}' | '\u{e0000}'..='\u{e007f}')
    };
    let stem = name.split('.').next().unwrap_or(name).trim_end().to_lowercase();
    let device = matches!(&*stem, "con" | "prn" | "aux" | "nul" | "conin$" | "conout$")
        || ["com", "lpt"].iter().any(|port| {
            let number = stem
                .strip_prefix(port)
                .and_then(|rest| rest.chars().next().filter(|c| rest.len() == c.len_utf8()));
            number.is_some_and(|c| c.is_ascii_digit() || matches!(c, '¹' | '²' | '³'))
        });
    let small = name.to_lowercase();
    if name.is_empty() {
        return Some(
            "has an empty name in it: write it without `/` at the start, at the end or twice".into(),
        );
    }
    if matches!(name, "." | "..") {
        return Some(format!("has the part `{name}`: write it from the top of the folder"));
    }
    if name.chars().any(hidden) {
        return Some("holds a control or invisible character: leave it out".into());
    }
    if let Some(c) = name.chars().find(|c| r#"\:*?"<>|"#.contains(*c)) {
        return Some(format!("holds `{c}`, which some computers do not allow: leave it out"));
    }
    if name.starts_with(char::is_whitespace) || name.ends_with(char::is_whitespace) {
        return Some("has a space at the start or the end of a name: leave it out".into());
    }
    if name.ends_with('.') {
        return Some("has a name that ends with a dot, which Windows drops: leave it out".into());
    }
    if device {
        return Some(format!("has the name `{name}`, which Windows keeps for a device: choose another"));
    }
    if matches!(&*small, ".git" | "git~1") {
        return Some(format!("has the name `{name}`, which belongs to Git: leave it out"));
    }
    (name.len() > LONGEST.1).then(|| "has a name that is longer than 255 bytes: shorten it".into())
}

#[cfg(test)]
mod tests {
    use super::problem;

    /// Scenario: artifacts: A folder holds a path that leads out of it
    #[test]
    fn a_path_stays_inside_and_can_be_written_everywhere() {
        let long = "a".repeat(256);
        let deep = "a/".repeat(600) + "a";
        for (path, reason) in [
            ("", "empty"),
            ("/etc/passwd", "empty"),
            ("a//b", "empty"),
            ("a/", "empty"),
            ("..", "`..`"),
            ("a/../../b", "`..`"),
            ("./a", "`.`"),
            ("a\\b", "`\\`"),
            ("C:/a", "`:`"),
            ("a?", "`?`"),
            ("a\nb", "control or invisible"),
            ("a\u{0}", "control or invisible"),
            ("a\u{202e}gnp.exe", "control or invisible"),
            ("a\u{200b}", "control or invisible"),
            (" a", "space"),
            ("a /b", "space"),
            ("a.", "dot"),
            ("con", "Windows"),
            ("a/NUL.txt", "Windows"),
            ("Com1 .md", "Windows"),
            ("lpt³", "Windows"),
            (".git/config", "Git"),
            ("a/.GIT/hooks/x", "Git"),
            ("GIT~1", "Git"),
            (&long, "255"),
            (&deep, "1,000"),
        ] {
            let found = problem([path]).unwrap_or_else(|| panic!("{path:?} is taken"));
            assert!(found.contains(reason), "{path:?}: {found}");
        }
    }

    #[test]
    fn ordinary_names_are_taken() {
        let good = [
            "AGENTS.md",
            "skills/a b/SKILL.md",
            ".gitignore",
            ".github/x.yml",
            "Chi tiêu/tháng 7.csv",
            "console",
            "..a",
        ];
        assert_eq!(problem(good), None);
        assert_eq!(problem([]), None);
    }

    /// Scenario: artifacts: Two paths of a folder differ only in case
    #[test]
    fn two_paths_that_one_computer_takes_for_one_are_refused() {
        for (one, two) in [
            ("a.md", "A.md"),
            ("docs/a", "Docs/b"),
            ("Ä", "ä"),
            ("straße", "STRASSE"),
            ("a", "a/b"),
            ("a/b", "A"),
        ] {
            let found = problem([one, two]).unwrap_or_else(|| panic!("{one} and {two} are taken"));
            assert!(found.contains("rename"), "{found}");
            assert!(problem([two, one]).is_some());
        }
    }
}
