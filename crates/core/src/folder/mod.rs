//! Which files of a folder of a person become pages, what never leaves that folder, and what never goes back into it.
//!
//! A person approves the rule, but these limits hold whatever the rule says.

mod keys;
mod names;

pub use keys::looks_like_a_key;
pub use names::{gives_orders, goes_back, held_content, held_name, imports, loose, page_key, page_path};

use std::fmt;

use factkeep_contract::{Key, path_problem};

/// One part of a folder, and where its pages go.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderPart {
    /// A folder or one file, by its path from the top. `.` is all of it.
    pub path: String,
    /// The key that its pages are below. For one file it is the key of the page.
    pub to: Key,
}

/// What of a folder comes in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FolderRule {
    /// What comes in. Nothing else does.
    pub parts: Vec<FolderPart>,
    /// Paths inside the parts that stay out.
    pub stays_out: Vec<String>,
}

/// Why a file stays where it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Held {
    /// Its name, or that of a folder above it, begins with a dot.
    Hidden,
    /// Its name is that of a file for keys or logins.
    KeyFile,
    /// Something in it looks like a key.
    KeyInside,
    /// It is no text in UTF-8, and no picture.
    NoText,
    /// It has too many bytes.
    TooLarge,
    /// Not every computer can hold a file with this path.
    BadName(String),
    /// It is a link.
    Link,
    /// Git ignores it.
    Ignored,
}

impl fmt::Display for Held {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Hidden => "its name begins with a dot",
            Self::KeyFile => "its name is one for keys or logins",
            Self::KeyInside => {
                "something in it looks like a key or a password: take that out, or leave it here"
            }
            Self::NoText => "it is neither text in UTF-8 nor a picture",
            Self::TooLarge => "it is larger than a page can be: 2 MB of text, or 20 MB for a picture",
            Self::BadName(why) => why,
            Self::Link => "it is a link, and links are never followed",
            Self::Ignored => "Git ignores it",
        })
    }
}

/// What to do with one file and its page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// They are the same, or neither is there.
    Nothing,
    /// The page gets the text of the file.
    Send,
    /// The file gets the text of the page.
    Write,
    /// Both have a new text.
    Join,
    /// The file is gone, so the page goes to the trash.
    TrashPage,
    /// The page is in the trash, so the file goes there too.
    TrashFile,
    /// A person must say what is right.
    Ask,
}

impl FolderRule {
    /// The part that a path belongs to. `None` if it does not come in.
    pub fn part_of(&self, path: &str) -> Option<&FolderPart> {
        let inside = |above: &str| above == path || names::below(above, path).is_some();
        if self.stays_out.iter().any(|out| inside(out)) {
            return None;
        }
        self.parts.iter().find(|part| inside(&part.path))
    }
}

/// Says what is wrong with a rule and what to do, or `None` if it can be used.
pub fn folder_problem(rule: &FolderRule) -> Option<String> {
    if rule.parts.is_empty() {
        return Some(
            "the rule names no part of the folder: name at least one, with the place of its pages".into(),
        );
    }
    let paths = || rule.parts.iter().map(|part| &*part.path);
    for path in paths().chain(rule.stays_out.iter().map(|path| &**path)).filter(|path| *path != ".") {
        if let Some(problem) = path_problem([path]) {
            return Some(problem);
        }
    }
    for part in &rule.parts {
        if part.path != "." && part.path.split('/').any(|name| name.starts_with('.')) {
            return Some(format!(
                "{:?} begins with a dot, and such files never leave the folder: take it out",
                part.path
            ));
        }
        if part.to.as_str().split('/').next() == Some("sys") {
            return Some(format!("{:?} cannot go to `{}`: `sys` is for Factkeep itself", part.path, part.to));
        }
    }
    for (at, one) in rule.parts.iter().enumerate() {
        for other in &rule.parts[at + 1..] {
            let inside = |a: &str, b: &str| a == b || names::below(a, b).is_some();
            if inside(&one.path, &other.path) || inside(&other.path, &one.path) {
                return Some(format!(
                    "one of {:?} and {:?} is inside the other: keep one",
                    one.path, other.path
                ));
            }
            if one.to.is_within(&other.to) || other.to.is_within(&one.to) {
                return Some(format!(
                    "`{}` and `{}` would hold pages of two parts, one inside the other: give each a place of its own",
                    one.to, other.to
                ));
            }
        }
    }
    path_problem(paths().filter(|path| *path != "."))
}

/// What to do, given what stands in the file, in the page, and what both had last. `None` means that there is none.
pub fn step<T: PartialEq>(file: Option<T>, page: Option<T>, both: Option<T>) -> Step {
    if file == page {
        return Step::Nothing;
    }
    match (file.is_some(), page.is_some(), both.is_some()) {
        (true, false, false) => Step::Send,
        (false, true, false) => Step::Write,
        (_, false, true) if file == both => Step::TrashFile,
        (_, true, true) if file == both => Step::Write,
        (false, _, true) if page == both => Step::TrashPage,
        (true, _, true) if page == both => Step::Send,
        (true, true, true) => Step::Join,
        _ => Step::Ask,
    }
}

/// Whether so many files of one part are gone at once that a disk may be missing. Then nothing moves to the trash.
pub fn too_many_gone(all: usize, gone: usize) -> bool {
    (gone > 20 && gone * 10 > all) || (gone > 1 && gone == all)
}
