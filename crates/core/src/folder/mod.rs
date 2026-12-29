//! Which files of a folder of a person become pages, what never leaves that folder, and what never goes back into it.
//!
//! A person approves the rule, but these limits hold whatever the rule says.

mod join;
mod keys;
mod names;

pub use join::joined_lines;
pub use keys::{looks_like_a_key, no_key_in_a_recipe};
pub(crate) use names::fold;
pub use names::{
    gives_orders, goes_back, held_content, held_name, imports, is_page_of, loose, moved_path, page_key,
    page_path, stands_with, twins,
};

use std::fmt;

use factkeep_contract::{Folder, Key, Part, Record, path_problem};

use crate::{Approval, approval, by_a_person};

/// The rule of a folder that counts now: the newest version that a person approved, if they did not take it back.
pub fn rule_that_counts(versions: &[Record], decisions: &[Record]) -> Option<Folder> {
    let Approval::Version(version) = approval(versions, decisions, by_a_person) else { return None };
    let record = versions.iter().find(|record| record.version == version)?;
    Folder::read(&record.fact)?.ok()
}

/// Whether a page that is the file at `path` can move to this key: its file goes along, so it stays in its part of the
/// folder. Gives `false` if that folder does not bring the file in any more.
///
/// # Errors
///
/// If the file could not follow. It says why, and which places are possible.
pub fn takes_its_file_along(rule: &Folder, path: &str, to: &Key) -> Result<bool, String> {
    let Some(part) = part_of(rule, path) else { return Ok(false) };
    if !goes_back(path) {
        return Err(format!(
            "it is also the file {path:?}, which agents or programs can take as an order, so no page moves it. A person \
             can move the file itself"
        ));
    }
    if moved_path(part, to, path, std::iter::empty()).is_none() {
        let is_in_another = rule.parts.iter().any(|other| other != part && to.is_within(&other.to));
        let help = if is_in_another {
            ". It can go to another part only after a person approved a rule with one part that holds both folders"
        } else {
            ""
        };
        return Err(format!(
            "it is also the file {path:?}, which goes along and stays in its part of the folder: name a place at or below \
             `{}`{help}",
            part.to
        ));
    }
    Ok(true)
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
    /// Some computers take its name for that of this other file.
    Twin(String),
}

impl fmt::Display for Held {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Self::Twin(other) = self {
            return write!(f, "some computers take it and {other:?} for the same file: rename one");
        }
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
            Self::Ignored | Self::Twin(_) => "Git ignores it",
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

/// The part that a path belongs to. `None` if it does not come in. What the rule leaves out stays out inside a part too,
/// because a person who approved the rule has read it so.
pub fn part_of<'a>(rule: &'a Folder, path: &str) -> Option<&'a Part> {
    let inside = |above: &str| above == path || names::below(above, path).is_some();
    if rule.out.iter().any(|out| inside(&out.path)) {
        return None;
    }
    rule.parts.iter().find(|part| inside(&part.path))
}

/// Says what is wrong with a rule and what to do, or `None` if it can be used.
pub fn folder_problem(rule: &Folder) -> Option<String> {
    if rule.parts.is_empty() {
        return Some(
            "the rule names no part of the folder: name at least one, with the place of its pages".into(),
        );
    }
    let paths = || rule.parts.iter().map(|part| &*part.path);
    for path in paths().chain(rule.out.iter().map(|out| &*out.path)).filter(|path| *path != ".") {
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
    too_many(all, gone) || (gone > 1 && gone == all)
}

/// Whether so many files of one part change that a person must say whether it is right.
pub fn too_many(all: usize, some: usize) -> bool {
    some > 20 && some * 10 > all
}
