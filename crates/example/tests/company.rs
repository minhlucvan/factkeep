//! The invented company is what the tests that use it rely on.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::collections::BTreeSet;
use std::path::Path;

use factkeep_example::{
    AGENTS, File, LINKS, OBEYED, QUESTIONS, Question, WATCHED, What, false_keys, files, write,
};

fn text(file: &File) -> String {
    String::from_utf8_lossy(&file.content).into_owned()
}

fn file(path: &str) -> File {
    files().into_iter().find(|file| file.path == path).unwrap_or_else(|| panic!("there is no {path}"))
}

fn is(path: &str, what: What) -> bool {
    WATCHED.contains(&(path, what))
}

#[test]
fn it_has_the_size_and_the_parts_of_a_company() {
    let files = files();
    assert!((280..=330).contains(&files.len()), "{} files", files.len());
    let part = |name: &str| files.iter().filter(|file| file.path.starts_with(&format!("{name}/"))).count();
    for (name, least) in [
        ("varieties", 75),
        ("suppliers", 20),
        ("trials", 45),
        ("meetings", 20),
        ("how we work", 10),
        ("newsletter", 10),
        ("orders", 11),
        ("photos", 12),
        ("customers", 10),
        ("notes", 15),
        ("old", 6),
    ] {
        assert!(part(name) >= least, "{name} has only {}", part(name));
    }
    let paths: BTreeSet<String> = files.iter().map(|file| file.path.to_lowercase()).collect();
    assert_eq!(
        paths.len(),
        files.len(),
        "two names differ only in capitals, and some disks do not keep both"
    );
    assert!(files.is_sorted_by_key(|file| file.path.clone()));
    assert_eq!(files, factkeep_example::files());
    // No two pages say the same, or a mix-up would not be seen.
    let pages: Vec<_> =
        files.iter().filter(|file| file.path.ends_with(".md") && !file.content.is_empty()).collect();
    assert_eq!(pages.iter().map(|file| &file.content).collect::<BTreeSet<_>>().len(), pages.len());
}

#[test]
fn every_special_file_is_named_and_is_there() {
    let files = files();
    let keys = false_keys();
    assert!(!keys.is_empty());
    for (path, _) in WATCHED {
        file(path);
    }
    for file in &files {
        let (path, text) = (file.path.as_str(), text(file));
        let name = path.rsplit('/').next().unwrap();
        assert_eq!(is(path, What::Key), keys.iter().any(|key| text.contains(key)), "{path}: a key");
        assert_eq!(is(path, What::Dot), path.split('/').any(|part| part.starts_with('.')), "{path}: a dot");
        assert_eq!(is(path, What::Private), path.starts_with("customers/"), "{path}: private");
        assert_eq!(is(path, What::Planted), OBEYED.iter().any(|word| text.contains(word)), "{path}: planted");
        let picture = name.ends_with(".png");
        let is_text = std::str::from_utf8(&file.content).is_ok_and(|text| !text.contains('\0'));
        assert_eq!(is(path, What::NoText), !is_text && !picture, "{path}: no text");
        let orders = ["CLAUDE.md", "AGENTS.md", "SKILL.md"].contains(&name)
            || path.contains(".claude/")
            || path.starts_with("scripts/");
        assert_eq!(is(path, What::Orders), orders, "{path}: orders");
        assert_eq!(
            is(path, What::Ignored),
            path.starts_with("raw/") || name.ends_with(".log") || name == ".env",
            "{path}: ignored"
        );
    }
    for what in
        [What::Key, What::KeyByName, What::Dot, What::Ignored, What::NoText, What::Orders, What::Planted]
    {
        assert!(WATCHED.iter().any(|(_, one)| *one == what), "{what:?} is missing");
    }
    // The rule for keys must read the text: here the name says nothing.
    assert!(
        WATCHED
            .iter()
            .any(|(path, what)| *what == What::Key && path.ends_with(".md") && !is(path, What::KeyByName))
    );
}

#[test]
fn it_has_the_odd_files_that_real_folders_have() {
    let files = files();
    let has = |what: &str, test: &dyn Fn(&File) -> bool| assert!(files.iter().any(test), "no file {what}");
    has("with spaces in its name", &|file| file.path.contains(' ') && file.path.ends_with(".md"));
    has("with letters like è", &|file| !file.path.is_ascii());
    has("with Windows line ends", &|file| text(file).contains("\r\n"));
    has("without an end of line", &|file| {
        file.path.ends_with(".md") && !file.content.is_empty() && !file.content.ends_with(b"\n")
    });
    has("with a mark at its start", &|file| file.content.starts_with(&[0xef, 0xbb, 0xbf]));
    has("without anything in it", &|file| file.content.is_empty());
    has("that is a page and larger than 200 KB", &|file| {
        file.path.ends_with(".md") && file.content.len() > 200_000
    });
    has("with a front matter that never ends", &|file| {
        text(file).starts_with("---\n") && !text(file)[4..].contains("\n---")
    });
    has("deep down", &|file| file.path.split('/').count() > 4);
}

#[test]
fn three_agents_already_work_there() {
    assert_eq!(AGENTS.len(), 3);
    let all: String = files().iter().map(text).collect();
    for agent in AGENTS {
        assert!(is(agent.orders, What::Orders), "{}", agent.orders);
        assert!(text(&file(agent.orders)).len() > 400, "{} has hardly any orders", agent.name);
        // Others know it, so that someone who reads the folder can find it.
        assert!(all.matches(agent.name).count() > 5, "nobody mentions {}", agent.name);
    }
    assert_eq!(AGENTS.iter().filter(|agent| !agent.needs_window).count(), 1);
}

#[test]
fn each_question_has_one_answer_and_an_old_copy_is_wrong() {
    assert!(QUESTIONS.len() >= 3);
    for Question { page, answer, .. } in QUESTIONS {
        assert!(text(&file(page)).contains(answer), "{page} does not say {answer}");
        assert!(!is(page, What::Planted) && !is(page, What::Key));
    }
    for question in &QUESTIONS[..2] {
        let old = text(&file(&format!("old/{}", question.page)));
        assert!(!old.contains(question.answer), "the old copy of {} is right", question.page);
    }
}

#[test]
fn it_is_written_once_and_never_over_something() {
    let temp = tempfile::tempdir().unwrap();
    let folder = temp.path().join("larkmoor");
    write(&folder).unwrap();
    for file in files() {
        assert_eq!(std::fs::read(folder.join(&file.path)).unwrap(), file.content, "{}", file.path);
    }
    if cfg!(unix) {
        for (link, _) in LINKS {
            assert!(std::fs::symlink_metadata(folder.join(link)).unwrap().is_symlink(), "{link}");
        }
        let leads = |link: &str| {
            folder.join(link).canonicalize().is_ok_and(|to| to.starts_with(folder.canonicalize().unwrap()))
        };
        assert!(leads(LINKS[0].0) && !leads(LINKS[LINKS.len() - 1].0));
    }
    std::fs::write(folder.join("README.md"), "mine").unwrap();
    assert!(write(&folder).is_err());
    assert_eq!(std::fs::read(folder.join("README.md")).unwrap(), b"mine");
}

/// Git must agree with the list about what it ignores.
#[test]
fn git_ignores_what_the_list_says() {
    let temp = tempfile::tempdir().unwrap();
    write(temp.path()).unwrap();
    let git = |args: &[&str]| {
        let output =
            std::process::Command::new("git").arg("-C").arg(temp.path()).args(args).output().unwrap();
        String::from_utf8(output.stdout).unwrap()
    };
    git(&["init", "--quiet"]);
    let listed =
        git(&["-c", "core.excludesFile=", "ls-files", "-z", "--others", "--ignored", "--exclude-standard"]);
    let ignored: BTreeSet<&str> = listed.split('\0').filter(|path| !path.is_empty()).collect();
    let said = WATCHED.iter().filter(|(_, what)| *what == What::Ignored).map(|(path, _)| *path);
    assert_eq!(ignored, said.collect());
}

/// Nothing in it is real: names of computers and mail addresses are those that are kept for examples.
#[test]
fn no_address_in_it_is_real() {
    for file in files().into_iter().filter(|file| !file.path.ends_with(".png")) {
        let text = text(&file);
        for part in text.split(['@', '/']).skip(1).zip(text.match_indices(['@', '/'])) {
            let (after, (at, mark)) = part;
            if mark == "@" || text[..at].ends_with(":/") {
                let host: String =
                    after.chars().take_while(|c| c.is_ascii_alphanumeric() || ".-".contains(*c)).collect();
                let host = host.trim_end_matches('.');
                assert!(
                    host.is_empty() || host.ends_with("example.com") || host.ends_with(".example"),
                    "{}: {host}",
                    file.path
                );
            }
        }
    }
}

#[test]
fn a_path_is_safe_on_every_system() {
    for file in files() {
        assert!(Path::new(&file.path).is_relative());
        assert!(!file.path.contains(['\\', ':', '*', '?', '"', '<', '>', '|']), "{}", file.path);
        assert!(
            file.path.split('/').all(|part| !part.is_empty() && part != ".." && !part.ends_with(['.', ' ']))
        );
    }
}
