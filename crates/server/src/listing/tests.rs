use super::*;

#[test]
fn a_draft_is_in_no_list() {
    for (key, listed) in [
        ("sys/drafts/may/1", false),
        ("sys", false),
        ("teas/collection.views", false),
        ("space-builds", false),
        ("space-builds/abc/brief", false),
        ("space-builds/abc/plan", false),
        ("space-builders/x", true),
        ("system/x", true),
        ("teas/sys/x", true),
        ("teas", true),
    ] {
        assert_eq!(is_listed(&Key::parse(key).unwrap()), listed, "{key}");
    }
}

/// Scenario: create-a-space: The hidden build area is hidden from lists
#[test]
fn a_build_page_is_hidden_but_can_be_saved() {
    let key = Key::parse("space-builds/abc/plan").unwrap();
    assert!(!is_listed(&key));
    assert!(crate::editor::is_page(&key).is_ok(), "a plan page is saved by key");
}
