//! Problems and generated lists.
#![allow(clippy::unwrap_used, reason = "these are tests: a failure should stop them")]

mod common;

use common::*;

/// Scenario: vault-store: Notes have mistakes
#[test]
fn lists_every_mistake() {
    let repo = Repo::new();
    repo.put("date.md", "---\nstatus: supported\ndue: soon\n---\n# T\n");
    repo.put("typo.md", "---\nkind: observed\nstatus: suported\n---\n# T\n");
    repo.put("one two.md", "---\nstatus: supported\n---\n");
    repo.put("one-two.md", "---\nstatus: supported\n---\n");
    repo.put("日本.md", "---\nstatus: supported\n---\n");
    repo.put("open.md", "---\nstatus: supported\n");
    repo.put("links.md", "# L\n\n[[Nowhere]] and [text](missing/x.md)\n\n![[lost.png]]\n");
    repo.put("rests.md", "---\nstatus: supported\nrests_on: [\"[[links]]\"]\n---\n");
    repo.commit_all();
    let problems = repo.open().problems().unwrap();
    let found: Vec<_> = problems.iter().map(|p| (p.path.as_str(), p.line)).collect();
    for expected in [
        ("date.md", Some(3)),
        ("typo.md", Some(3)),
        ("one two.md", None),
        ("one-two.md", None),
        ("日本.md", None),
        ("open.md", Some(1)),
        ("links.md", Some(3)),
        ("links.md", Some(5)),
        ("rests.md", Some(3)),
    ] {
        assert!(found.contains(&expected), "{expected:?} is not in {problems:#?}");
    }
    assert_eq!(found.iter().filter(|(path, _)| *path == "links.md").count(), 3);
    assert_eq!(found.len(), 10, "{problems:#?}");
    assert!(problems.iter().all(|p| !p.problem.is_empty() && !p.fix.is_empty()));
    assert!(problems.iter().any(|p| p.path == "one two.md" && p.problem.contains("one-two.md")));
}

/// Scenario: vault-store: Links are fine
#[test]
fn good_links_are_not_listed() {
    let repo = Repo::with_vault("vault");
    std::fs::write(repo.dir.path().join("README.md"), "x").unwrap();
    repo.put("deep/Some Note.md", "# S\n");
    repo.put("deep/v1.2.md", "# S\n");
    repo.put("files/pic (1).png", "x");
    repo.put(".gitignore", "files\n");
    repo.put(
        "deep/a.md",
        "---\nsource: \"[[some note]]\"\n---\n# A\n\
         [[Some Note]] [[some note|label]] [[deep/Some Note#Part|x]] [[#here]] [[v1.2]]\n\
         | [[Some Note\\|cell]] | ![[pic (1).png|100]] |\n\
         [a](Some%20Note.md) [b](<Some Note.md>) [c](../files/pic%20(1).png \"title\") [d](#x)\n\
         [e](https://example.com/x.md) [f](mailto:a@example.com) [g](../../README.md)\n\
         [h](Some%20Note.md#part) [i](../files/) `[[no]]` ``[x](no.md) ` ``\n\n\
         ```\n[[no]]\n```\n~~~md\n[x](no.md)\n~~~\n",
    );
    repo.commit_all();
    assert_eq!(repo.open().problems().unwrap(), []);
}

const LIST: &str = "# Index\r\n\r\nmine <!-- keep -->\r\n<!-- factkeep:list scope=team status=supported -->\r\n\
                    old\r\n<!-- factkeep:end -->\r\n\r\ntail  ";

/// Scenario: vault-store: A list is filled in
#[test]
fn fills_in_a_list() {
    let repo = Repo::new();
    repo.put("index.md", LIST);
    repo.put("team/A b.md", "---\nstatus: supported\ndue: 2026-05-01\n---\n# One | two\n");
    repo.put("team/c.md", "---\nstatus: supported\nvalue: \"x <!-- factkeep:end -->\\ny\"\n---\n# See\n");
    repo.put("team/d.md", "---\nstatus: wrong\n---\n# Wrong\n");
    repo.put("else.md", "---\nstatus: supported\n---\n# Else\n");
    repo.put("example.md", "```\n<!-- factkeep:list -->\n```\n");
    repo.commit_all();
    let head = repo.git(&["rev-parse", "HEAD"]);
    let store = repo.open();
    assert_eq!(store.build_lists(false).unwrap(), ["index.md"]);
    let text = repo.text("index.md");
    let (before, rest) = text.split_once("status=supported -->\r\n").unwrap();
    let (list, after) = rest.split_once("<!-- factkeep:end -->").unwrap();
    assert_eq!(before, LIST.split_once("status=supported -->").unwrap().0);
    assert_eq!(after, "\r\n\r\ntail  ");
    assert!(list.contains("[One \\| two](team/A%20b.md)") && list.contains("2026-05-01"), "{list}");
    assert!(list.contains("team/c.md") && !list.contains("Wrong") && !list.contains("Else"), "{list}");
    assert_eq!(list.lines().count(), 4, "{list}");
    assert!(!list.replace("\r\n", "").contains('\n'));
    assert_eq!(store.build_lists(false).unwrap(), Vec::<String>::new());
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), head);
    assert_eq!(repo.git(&["status", "--porcelain"]), " M index.md\n");
    assert_eq!(store.problems().unwrap(), []);
}

/// Scenario: vault-store: A list is only tried out
#[test]
fn a_dry_run_changes_nothing() {
    let repo = Repo::new();
    repo.put("index.md", LIST);
    let before = repo.snapshot();
    assert_eq!(repo.open().build_lists(true).unwrap(), ["index.md"]);
    assert_eq!(repo.snapshot(), before);
}

/// Scenario: vault-store: A list has no end mark
#[test]
fn an_open_list_is_refused() {
    for bad in
        ["<!-- factkeep:list -->\nmine\n", "<!-- factkeep:list colour=red -->\n<!-- factkeep:end -->\n"]
    {
        let repo = Repo::new();
        repo.put("a.md", LIST);
        repo.put("b.md", &format!("x\n{bad}"));
        let before = repo.snapshot();
        let store = repo.open();
        let refused = store.build_lists(false).unwrap_err().to_string();
        assert!(refused.contains("b.md:2"), "{refused}");
        assert_eq!(repo.snapshot(), before);
        assert!(store.problems().unwrap().iter().any(|p| p.path == "b.md" && p.line == Some(2)));
    }
}
