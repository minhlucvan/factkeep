use super::*;

#[test]
fn a_draft_is_in_no_list() {
    for (key, listed) in [
        ("sys/drafts/may/1", false),
        ("sys", false),
        ("teas/collection.views", false),
        ("system/x", true),
        ("teas/sys/x", true),
        ("teas", true),
    ] {
        assert_eq!(is_listed(&Key::parse(key).unwrap()), listed, "{key}");
    }
}
