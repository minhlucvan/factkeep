//! Lists what a person should fix.

use std::collections::BTreeSet;
use std::path::Path;

use factkeep_contract::StoreError;

use crate::git::Git;
use crate::history::{Found, Miss, State, Why};
use crate::note::{Mistake, Source};
use crate::{Latest, Problem, files, links, lists, names, note};

pub fn problems(root: &Path, git: &Git, latest: &Latest) -> Result<Vec<Problem>, StoreError> {
    let state = latest.state();
    let known = Files::on_disk(root);
    let mut found = Vec::new();
    for (path, file) in &state.files {
        let mut mistakes = file.note.mistakes.clone();
        if file.note.draft.is_some() {
            mistakes.extend(key_mistake(state, path, file.key.as_ref()));
            mistakes.extend(source_mistakes(state, path));
        }
        if let Some(bytes) = files::read(&root.join(path))?
            && let Ok(source) = std::str::from_utf8(&bytes)
        {
            // A link that the store can follow to where the note is now is no mistake.
            let has = |link: &str| known.has(path, link) || state.moved_to(link, path).is_some();
            mistakes.extend(broken_links(root, has, path, source, &latest.history.config.fields.value));
            mistakes.extend(lists::blocks(source).err());
        }
        mistakes.sort_by_key(|mistake| mistake.line);
        found.extend(mistakes.into_iter().map(|Mistake { line, problem, fix }| Problem {
            path: path.clone(),
            line,
            problem,
            fix,
        }));
    }
    for miss in state.open_misses() {
        found.push(missed(git, miss)?);
    }
    Ok(found)
}

/// Says why a commit moved nothing.
fn missed(git: &Git, miss: &Miss) -> Result<Problem, StoreError> {
    let name = git.name(miss.commit.0)?.unwrap_or_default();
    let commit = format!("commit {}", name.get(..10).unwrap_or(&name));
    let (problem, fix) = match &miss.why {
        Why::Line(line) => (
            format!("it says that a note moved, `{line}`, but its files do not show that, so nothing moved"),
            "look at both notes. To move one, let Factkeep do it. An edit of one of them ends this message",
        ),
        Why::Same(gone, new) => (
            format!(
                "it renamed {} to {}, and nobody can tell for sure which note went where, so nothing moved",
                gone.join(", "),
                new.join(", ")
            ),
            "take the commit back with `git revert` and let Factkeep move each note to a name that is new, or edit \
             the new notes: then they stay new facts, and this message ends",
        ),
    };
    Ok(Problem { path: commit, line: None, problem, fix: fix.into() })
}

fn key_mistake(state: &State, path: &str, key: Option<&factkeep_contract::Key>) -> Option<Mistake> {
    let Some(key) = key else {
        return Some(Mistake {
            line: None,
            problem: "no key can be made from this name, so the fact cannot be read".into(),
            fix: "add a field such as `key: team/spend`".into(),
        });
    };
    let others: Vec<_> = state.owners(key).filter(|other| *other != path).collect();
    (!others.is_empty()).then(|| Mistake {
        line: None,
        problem: format!("it has the same key as {}: `{key}`", others.join(", ")),
        fix: "rename one, or give one its own `key:`".into(),
    })
}

fn source_mistakes(state: &State, path: &str) -> Vec<Mistake> {
    let Some(file) = state.files.get(path) else { return Vec::new() };
    let sources = file.note.draft.iter().flat_map(|draft| &draft.sources);
    let mistake = |source: &Source| {
        let Source::Link(link) = source else { return None };
        let (problem, fix) = match state.find(link, path) {
            Found::One(other) if state.files.get(other)?.note.draft.is_some() => return None,
            Found::One(other) => (
                format!("it rests on {other}, which is not a fact"),
                "give that note a status, or name it as evidence instead".into(),
            ),
            Found::Many(others) => (
                format!("it rests on `{link}`, which could be any of {}", others.join(", ")),
                "write the path of the one you mean".into(),
            ),
            // The broken link itself is reported with the other links.
            Found::None => return None,
        };
        Some(Mistake { line: file.note.sources_line, problem, fix })
    };
    sources.filter_map(mistake).collect()
}

fn broken_links(
    root: &Path,
    has: impl Fn(&str) -> bool,
    path: &str,
    source: &str,
    value: &str,
) -> Vec<Mistake> {
    let start = note::text_start(source);
    let (front, text) = source.split_at(start);
    let before = front.lines().count();
    let mut found = Vec::new();
    let mut check = |number: usize, line: &str, with_files: bool| {
        let nowhere = |link: &str| Mistake {
            line: Some(number),
            problem: format!("the link `{link}` leads nowhere"),
            fix: "correct the name, or make the note".into(),
        };
        found.extend(links::wikilinks(line).into_iter().filter(|link| !has(link)).map(nowhere));
        if with_files {
            let files = links::files(line);
            found.extend(
                files.iter().filter(|file| !leads_somewhere(root, path, file)).map(|file| nowhere(file)),
            );
        }
    };
    for (index, line) in front.lines().enumerate() {
        // A value may be a list inside a list, which looks like a link.
        if !line.trim_start().starts_with('#') && !line.starts_with(&format!("{value}:")) {
            check(index + 1, line, false);
        }
    }
    for line in links::prose(text) {
        check(before + line.number, &links::without_code(line.raw), true);
    }
    found
}

fn leads_somewhere(root: &Path, from: &str, target: &str) -> bool {
    let path = match target.strip_prefix('/') {
        Some(target) => root.join(target),
        None => root.join(from).parent().unwrap_or(root).join(target),
    };
    let mut with_ending = path.clone().into_os_string();
    with_ending.push(".md");
    path.symlink_metadata().is_ok() || Path::new(&with_ending).symlink_metadata().is_ok()
}

/// The names of all files on disk, as links may write them.
struct Files {
    /// Every path and every end of a path, in lower case, with and without `.md`.
    names: BTreeSet<String>,
}

impl Files {
    fn on_disk(root: &Path) -> Self {
        let mut names = BTreeSet::new();
        collect(root, "", &mut names);
        Self { names }
    }

    fn has(&self, from: &str, link: &str) -> bool {
        let link = link.trim_start_matches('/');
        let link = if link.starts_with('.') {
            links::joined(from, link).unwrap_or_default()
        } else {
            link.to_owned()
        };
        self.names.contains(&link.to_lowercase())
            // Letters with accents can be stored in two ways that look the same.
            || names::key(&link).is_some_and(|key| !link.is_ascii() && self.names.contains(&format!("={key}")))
    }
}

fn collect(folder: &Path, before: &str, names: &mut BTreeSet<String>) {
    // A folder that cannot be read holds no files we could name.
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let path = format!("{before}{name}");
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            collect(&entry.path(), &format!("{path}/"), names);
            continue;
        }
        let lower = path.to_lowercase();
        let ends = std::iter::once(0).chain(lower.match_indices('/').map(|(index, _)| index + 1));
        for end in ends {
            let end = &lower[end..];
            let stem = crate::names::stem(end);
            names.insert(end.to_owned());
            names.insert(stem.to_owned());
            if !stem.is_ascii() {
                names.extend(crate::names::key(stem).map(|key| format!("={key}")));
            }
        }
    }
}
