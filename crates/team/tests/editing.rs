//! Changing a page with old words and new words, by the same way in as a whole page.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::sync::Arc;

use common::{World, agent, ana, block_on, done, key, made, new, nothing, who};
use factkeep_contract::{Act, Artifact, Body, Folder, Key, Kind, Part, Stands, Status, Store, Version};
use factkeep_contract::{Expected, Fact, Input, State, Write};
use factkeep_team::shapes::{
    Changed, Edit, EditedPage, Held, Made, NewTask, Push, Pushed, ReadDocument, Role, SetMember, Who,
};
use factkeep_team::{Error, Moved, Team};
use serde_json::{Value, json};

over_both! {
    several_edits_are_one_version
    one_that_does_not_fit_stops_all
    words_that_stand_there_twice_are_refused
    a_newer_version_is_named
    one_cell_changes_and_the_numbers_stay
    a_table_that_would_break_is_refused
    a_file_of_text_is_edited_too
    what_has_no_words_is_refused
    a_draft_is_edited_at_its_place
    an_approved_page_waits_again_and_keeps_its_file
    an_edit_is_held_to_scope_lock_and_right
    a_page_in_the_trash_is_refused
    edits_and_whole_pages_go_together
    a_call_that_makes_no_sense_is_refused
    two_edits_can_meet
    words_written_in_another_way_are_named
    a_look_writes_nothing
    a_draft_that_was_sent_back_is_edited
    a_refusal_says_what_another_changed
    a_refusal_tells_nothing_to_who_may_not_read
    no_page_writes_a_line_into_a_refusal
    a_source_is_found_at_its_old_address
    a_source_of_the_task_is_there_once
}

const PAGE: &str = "reports/may";
const WORDS: &str = "# May\n\nBasil sold 440 pots.\nMint sold 120 pots.\n";

fn edits(name: &str, saw: u64, pairs: &[(&str, &str)]) -> EditedPage {
    let edit = |&(old, new): &(&str, &str)| Edit { old: old.into(), new: new.into() }.into();
    EditedPage { key: key(name), saw: Version(saw), edits: pairs.iter().map(edit).collect() }
}

fn edit<S: Store>(
    world: &World<S>,
    who: &Who,
    held: Option<&Held>,
    page: EditedPage,
) -> Result<Pushed, Error> {
    world.push(who, &Push { edits: vec![page], ..nothing(held) })
}

/// The refusal of an edit by the writer. Nothing may be written by it.
fn refused<S: Store>(world: &World<S>, page: EditedPage) -> String {
    let before = world.last();
    let refusal = edit(world, &agent("writer"), None, page).unwrap_err();
    assert_eq!(world.last(), before, "something was written: {refusal}");
    refusal.to_string()
}

fn body<S: Store>(world: &World<S>, name: &str) -> Body {
    Artifact::read(&world.get(name).unwrap().fact).unwrap().unwrap().body
}

fn put<S: Store>(world: &World<S>, name: &str, saw: Option<u64>, body: Value) {
    let artifact = json!({"_artifact": {"title": "It", "body": body}});
    let made = Made { key: key(name), saw: saw.map(Version), artifact };
    world.push(&agent("writer"), &Push { artifacts: vec![made], ..nothing(None) }).unwrap();
}

/// The page at version 3.
fn third<S: Store>(world: &World<S>) {
    for (saw, text) in [(None, "one"), (Some(1), "two"), (Some(2), WORDS)] {
        let artifacts = vec![made(PAGE, saw, text)];
        world.push(&agent("writer"), &Push { artifacts, ..nothing(None) }).unwrap();
    }
}

fn changed(line: usize, old: &str, new: &str) -> Changed {
    Changed { line, old: old.into(), new: new.into(), file: None, at: None }
}

/// Scenario: artifacts: Several edits go in one call
fn several_edits_are_one_version<S: Store>(world: World<S>) {
    third(&world);
    // The first one makes a line more, so the place of the other one moves.
    let pairs =
        [("Mint sold 120", "Mint sold 130"), ("# May\n", "# May\n\nGood."), ("sold 130 pots", "sold 135")];
    let pushed = edit(&world, &agent("writer"), None, edits(PAGE, 3, &pairs)).unwrap();
    let Body::Markdown(text) = body(&world, PAGE) else { panic!("it is a page") };
    assert_eq!(text, "# May\n\nGood.\nBasil sold 440 pots.\nMint sold 135.\n");
    let edited = &pushed.edited[0];
    assert_eq!(
        (edited.key.as_str(), edited.version, pushed.written[0].version),
        (PAGE, Version(4), Version(4))
    );
    assert_eq!(
        edited.changes,
        [
            changed(5, "Mint sold 120", "Mint sold 130"),
            changed(1, "# May\n", "# May\n\nGood."),
            changed(5, "sold 130 pots", "sold 135")
        ]
    );
    let history =
        block_on(world.store.history(&[key(PAGE)], factkeep_contract::At::Latest)).unwrap().remove(0);
    let third = history.iter().find(|record| record.version == Version(3)).unwrap();
    assert_eq!(third.fact.value, made(PAGE, None, WORDS).artifact);
    // Long words come back cut.
    let long = "é".repeat(500);
    let pushed = edit(&world, &agent("writer"), None, edits(PAGE, 4, &[("Good.", &long)])).unwrap();
    assert_eq!(pushed.edited[0].changes[0].new.chars().count(), 81);
}

/// Scenario: artifacts: One edit does not fit
fn one_that_does_not_fit_stops_all<S: Store>(world: World<S>) {
    third(&world);
    let said = refused(&world, edits(PAGE, 3, &[("440", "443"), ("Thyme", "Dill"), ("120", "121")]));
    for part in ["edit 2 of 3", "`reports/may`", "not there", "nothing was written", "Copy"] {
        assert!(said.contains(part), "{part}: {said}");
    }
    // The one before took the words away.
    let said = refused(&world, edits(PAGE, 3, &[("440", "443"), ("440", "444")]));
    assert!(said.contains("edit 2 of 2"), "{said}");
    let said = refused(&world, edits(PAGE, 3, &[("Basil  sold 440 pots. Mint", "x")]));
    assert!(said.contains("line 3") && said.contains("spaces or line ends"), "{said}");
    assert_eq!(body(&world, PAGE), Body::Markdown(WORDS.into()));
}

/// Scenario: artifacts: The old words stand there twice
fn words_that_stand_there_twice_are_refused<S: Store>(world: World<S>) {
    third(&world);
    let said = refused(&world, edits(PAGE, 3, &[("440", "443"), (" sold ", " gave ")]));
    for part in ["edit 2 of 2", "lines 3 and 4", "more of the words around"] {
        assert!(said.contains(part), "{part}: {said}");
    }
    put(&world, "notes/a", None, json!({"markdown": "baaa"}));
    let said = refused(&world, edits("notes/a", 1, &[("aa", "b")]));
    assert!(said.contains("more than once") && said.contains("line 1"), "{said}");
    put(&world, "notes/b", None, json!({"markdown": "x\n".repeat(9)}));
    let said = refused(&world, edits("notes/b", 1, &[("x", "y")]));
    assert!(said.contains("lines 1, 2, 3 and others"), "{said}");
}

/// Scenario: artifacts: Someone changed the page meanwhile
fn a_newer_version_is_named<S: Store>(world: World<S>) {
    third(&world);
    world.push(&ana(), &Push { artifacts: vec![made(PAGE, Some(3), "All new")], ..nothing(None) }).unwrap();
    for old in ["440", "All new"] {
        let refusal = edit(&world, &agent("writer"), None, edits(PAGE, 3, &[(old, "443")])).unwrap_err();
        let moved = Moved { key: key(PAGE), saw: Some(Version(3)), now: Some(Version(4)) };
        assert!(matches!(&refusal, Error::Conflict(all) if *all == [moved]), "{refusal}");
        assert!(refusal.to_string().contains("is at 4, not 3"), "{refusal}");
    }
    let refusal = edit(&world, &agent("writer"), None, edits("reports/june", 1, &[("a", "b")])).unwrap_err();
    assert!(refusal.to_string().contains("there is nothing at `reports/june`"), "{refusal}");
    assert_eq!(world.get(PAGE).unwrap().version, Version(4));
}

/// Scenario: artifacts: One cell of a table changes
fn one_cell_changes_and_the_numbers_stay<S: Store>(world: World<S>) {
    let table = |rows: Value| json!({"table": {"columns": ["Herb", "Pots", "Code"], "rows": rows}});
    let old =
        json!([["Basil, green", 440, "007"], ["Mint", null, 7], ["Dill", 120.5, "7"], ["Mint", 9, true]]);
    put(&world, "sales/may", None, table(old));
    let pushed = edit(&world, &agent("writer"), None, edits("sales/may", 1, &[("440", "443")])).unwrap();
    assert_eq!(pushed.edited[0].changes, [changed(2, "440", "443")]);
    let rows = |world: &World<S>| {
        let Body::Table(table) = body(world, "sales/may") else { panic!("it is a table") };
        json!(table.rows)
    };
    let new =
        json!([["Basil, green", 443, "007"], ["Mint", null, 7], ["Dill", 120.5, "7"], ["Mint", 9, true]]);
    assert_eq!(rows(&world), new);
    // More words than need be, a new row, and one that is gone.
    let pairs = [("Mint,,7\n", "Mint,,7\nSage,12,7\n"), ("Dill,120.5,7\nMint,9,true", "Mint,10,true")];
    edit(&world, &agent("writer"), None, edits("sales/may", 2, &pairs)).unwrap();
    let new = json!([["Basil, green", 443, "007"], ["Mint", null, 7], ["Sage", 12, "7"], ["Mint", 10, true]]);
    assert_eq!(rows(&world), new);
    edit(&world, &agent("writer"), None, edits("sales/may", 3, &[("Mint,,7", "Mint,none,7")])).unwrap();
    assert_eq!(rows(&world)[1], json!(["Mint", "none", 7]));
}

/// Scenario: artifacts: One cell of a table changes
fn a_table_that_would_break_is_refused<S: Store>(world: World<S>) {
    put(&world, "sales/may", None, json!({"table": {"columns": ["Herb", "Pots"], "rows": [["Basil", 440]]}}));
    for (old, new) in [("440", "1,440"), ("Basil,", ""), ("Basil", "\"Basil")] {
        let said = refused(&world, edits("sales/may", 1, &[(old, new)]));
        assert!(said.contains("no table any more") && said.contains("nothing was written"), "{said}");
    }
}

/// Scenario: artifacts: Several edits go in one call
fn a_file_of_text_is_edited_too<S: Store>(world: World<S>) {
    put(&world, "web/a", None, json!({"html": "<title>A</title>\n<p>440</p>"}));
    edit(&world, &agent("writer"), None, edits("web/a", 1, &[("<p>440", "<p>443")])).unwrap();
    assert_eq!(body(&world, "web/a"), Body::Html("<title>A</title>\n<p>443</p>".into()));
    // As a folder in step keeps it.
    let file = |text| json!({"file": {"name": "may.csv", "media": "text/csv", "bytes": {"base64": text}}});
    put(&world, "web/csv", None, file("YSxiDQoxLDINCg=="));
    let pushed = edit(&world, &agent("writer"), None, edits("web/csv", 1, &[("1,2", "1,3")])).unwrap();
    assert_eq!(pushed.edited[0].changes[0].line, 2);
    assert_eq!(serde_json::to_value(body(&world, "web/csv")).unwrap(), file("YSxiDQoxLDMNCg=="));
}

/// Scenario: artifacts: Something without words is edited
fn what_has_no_words_is_refused<S: Store>(world: World<S>) {
    let file = |name: &str, bytes: Value| json!({"file": {"name": name, "media": "a/b", "bytes": bytes}});
    let outside = json!({"sha256": "0f".repeat(32), "size": 9});
    // What cannot be changed in parts goes in as a whole.
    let all = [
        file("a.png", json!({"base64": "iVBORw0KGgo="})),
        file("may.xlsx", json!({"base64": "YWJj"})),
        file("big.csv", json!({"outside": outside})),
        file("odd.html", json!({"base64": "/w=="})),
        json!({"json": {"abc": 1}}),
    ];
    for (number, body) in all.into_iter().enumerate() {
        let name = format!("files/{number}");
        put(&world, &name, None, body);
        let said = refused(&world, edits(&name, 1, &[("abc", "abd")]));
        assert!(said.contains(&format!("factkeep artifact put {name} PATH --saw 1")), "{said}");
    }
    put(&world, "files/folder", None, json!({"folder": {"a.md": outside}}));
    let said = refused(&world, edits("files/folder", 1, &[("abc", "abd")]));
    assert!(said.contains("name one of its files, such as `a.md`"), "{said}");
    let fact = json!({"key": "price/basil", "set": {"value": "abc", "kind": "asserted"}});
    world.push(&agent("writer"), &Push { facts: vec![fact], ..nothing(None) }).unwrap();
    let said = refused(&world, edits("price/basil", 1, &[("abc", "abd")]));
    assert!(said.contains("`price/basil` is no page"), "{said}");
}

fn trial<S: Store>(world: &World<S>) {
    let stands = Stands::Trial { results: 5 };
    block_on(
        world
            .team
            .set_member(&ana(), &SetMember { agent: key("agents/writer"), stands: Some(stands), undo: None }),
    )
    .unwrap();
}

/// Scenario: artifacts: An agent on trial edits its draft
fn a_draft_is_edited_at_its_place<S: Store>(world: World<S>) {
    trial(&world);
    let task = world.assign(vec![new("write")]).remove(0);
    let held = world.claim_named(&agent("writer"), &task).unwrap().held;
    let push = Push { artifacts: vec![made(PAGE, None, WORDS)], ..nothing(Some(&held)) };
    let pushed = world.push(&agent("writer"), &push).unwrap();
    let draft = pushed.written[0].key.clone();
    let pushed =
        edit(&world, &agent("writer"), pushed.held.as_ref(), edits(PAGE, 1, &[("440", "443")])).unwrap();
    assert_eq!((&pushed.edited[0].key, pushed.edited[0].version), (&draft, Version(2)));
    assert_eq!((pushed.drafts[0].place.as_str(), world.get(PAGE)), (PAGE, None));
    // The draft has a name of its own too, and a task can end with an edit.
    let push =
        Push { edits: vec![edits(draft.as_str(), 2, &[("443", "444")])], ..done(&pushed.held.unwrap()) };
    world.push(&agent("writer"), &push).unwrap();
    assert_eq!(body(&world, draft.as_str()), Body::Markdown(WORDS.replace("440", "444")));
    assert_eq!((world.state(&task), world.get(PAGE)), (State::Done, None));
    let said = refused(&world, edits(draft.as_str(), 3, &[("444", "445")]));
    assert!(said.contains("only its own task changes"), "{said}");
}

/// Scenario: artifacts: An approved page is edited
fn an_approved_page_waits_again_and_keeps_its_file<S: Store>(world: World<S>) {
    let part = Part { path: "Notes".into(), to: key("reports"), files: 1 };
    let rule = Folder {
        parts: vec![part],
        out: Vec::new(),
        held: None,
        office: false,
        kept_by: key("agents/keeper"),
    };
    world.put("sys/folders/shop", Fact::new(rule.to_value(), Kind::Derived, Status::Proposed));
    world.judge("sys/folders/shop", 1, Act::Approve);
    let mut page = made(PAGE, None, WORDS);
    let file = json!({"folder": "sys/folders/shop", "path": "Notes/may.md", "sha256": "0f".repeat(32)});
    page.artifact["_artifact"]["from_file"] = file.clone();
    page.artifact["_artifact"]["title"] = "The month".into();
    world.push(&agent("keeper"), &Push { artifacts: vec![page], ..nothing(None) }).unwrap();
    world.judge(PAGE, 1, Act::Approve);

    edit(&world, &agent("writer"), None, edits(PAGE, 1, &[("# May", "# June")])).unwrap();
    let record = world.get(PAGE).unwrap();
    assert_eq!((record.version, record.fact.status), (Version(2), Status::Proposed));
    assert_eq!(record.fact.value["_artifact"]["from_file"], file);
    assert_eq!(record.fact.value["_artifact"]["title"], "The month");
    assert_eq!(record.by.agent.as_deref(), Some("agents/writer"));
    let decision = world.get("sys/reviews/reports/may/decision").unwrap();
    assert_eq!(decision.fact.rests_on[0].version, Version(1), "the yes is about what the person read");
}

/// Scenario: artifacts: An edit is outside of what the agent may change
fn an_edit_is_held_to_scope_lock_and_right<S: Store>(world: World<S>) {
    let writer = agent("writer");
    put(&world, "shop/a", None, json!({"markdown": "a"}));
    put(&world, "book/a", None, json!({"markdown": "a"}));
    let tasks = world.assign(vec![
        NewTask { scope: Some(key("shop")), ..new("small") },
        NewTask { locks: vec![key("shop/a")], ..new("locks") },
    ]);
    let held = world.claim_named(&writer, &tasks[0]).unwrap().held;
    world.claim_named(&agent("other"), &tasks[1]).unwrap();
    let before = world.last();
    let same = |who: &Who, held: Option<&Held>, page: &str| {
        let small = edit(&world, who, held, edits(page, 1, &[("a", "b")])).unwrap_err();
        let whole = Push { artifacts: vec![made(page, Some(1), "b")], ..nothing(held) };
        assert_eq!(small.report(), world.push(who, &whole).unwrap_err().report());
        small.report().code
    };
    assert_eq!(same(&writer, Some(&held), "book/a"), "outside_scope");
    assert_eq!(same(&writer, None, "book/a"), "outside_scope", "also without naming the claim");
    assert_eq!(same(&writer, Some(&held), "shop/a"), "locked");
    assert_eq!(same(&who("agents/reader", Role::Read, "one"), None, "shop/a"), "forbidden");
    let stands = |stands| {
        let member = SetMember { agent: key("agents/writer"), stands: Some(stands), undo: None };
        block_on(world.team.set_member(&ana(), &member)).unwrap();
    };
    assert_eq!(world.last(), before);
    stands(Stands::Out);
    let refusal = edit(&world, &writer, None, edits("shop/a", 1, &[("no such words", "b")])).unwrap_err();
    assert_eq!(refusal.report().code, "out", "it learns nothing about the page");
}

/// Scenario: artifacts: A page in the trash is edited
fn a_page_in_the_trash_is_refused<S: Store>(world: World<S>) {
    let mut page = made(PAGE, None, WORDS);
    page.artifact["_artifact"]["trashed"] = true.into();
    world.push(&agent("writer"), &Push { artifacts: vec![page], ..nothing(None) }).unwrap();
    let said = refused(&world, edits(PAGE, 1, &[("440", "443")]));
    assert!(
        said.contains("in the trash") && said.contains("factkeep artifact put reports/may PATH --saw 1"),
        "{said}"
    );
}

fn edits_and_whole_pages_go_together<S: Store>(world: World<S>) {
    third(&world);
    put(&world, "notes/a", None, json!({"markdown": "a"}));
    let push = |more: Vec<EditedPage>| Push {
        artifacts: vec![made("notes/b", None, "b")],
        edits: more,
        facts: vec![json!({"key": "price/basil", "set": {"value": 3, "kind": "asserted"}})],
        ..nothing(None)
    };
    let bad = push(vec![edits("notes/a", 1, &[("a", "b")]), edits(PAGE, 3, &[("none", "b")])]);
    let before = world.last();
    world.push(&agent("writer"), &bad).unwrap_err();
    assert_eq!(world.last(), before);
    let good = push(vec![edits("notes/a", 1, &[("a", "b")]), edits(PAGE, 3, &[("440", "443")])]);
    let pushed = world.push(&agent("writer"), &good).unwrap();
    let names: Vec<&Key> = pushed.written.iter().map(|one| &one.key).collect();
    assert_eq!(names, [&key("notes/b"), &key("notes/a"), &key(PAGE), &key("price/basil")]);
    let versions: Vec<_> = pushed.edited.iter().map(|one| (one.key.as_str(), one.version.0)).collect();
    assert_eq!(versions, [("notes/a", 2), (PAGE, 4)]);
}

/// Scenario: artifacts: An edit says nothing
fn a_call_that_makes_no_sense_is_refused<S: Store>(world: World<S>) {
    third(&world);
    let many: Vec<(&str, &str)> = vec![("440", "443"); 201];
    for (pairs, part) in [
        (&[][..], "names no edit"),
        (&[("", "x")], "no old words"),
        (&[("440", "440")], "the same"),
        (&many, "at most 200 edits"),
    ] {
        let said = refused(&world, edits(PAGE, 3, pairs));
        assert!(said.contains(part), "{part}: {said}");
    }
    let one = edits(PAGE, 3, &[("440", "443")]);
    let twice = Push { edits: vec![one.clone(), one.clone()], ..nothing(None) };
    let both = Push { edits: vec![one], artifacts: vec![made(PAGE, Some(3), "x")], ..nothing(None) };
    for push in [twice, both] {
        let said = world.push(&agent("writer"), &push).unwrap_err().to_string();
        assert!(said.contains("in the push twice"), "{said}");
    }
    let said = refused(&world, edits("sys/tasks/a/b", 1, &[("a", "b")]));
    assert!(said.contains("below `sys/`"), "{said}");
}

/// Scenario: artifacts: Two edits meet
fn two_edits_can_meet<S: Store>(world: World<S>) {
    third(&world);
    let one = [("440 pots", "443 jars"), ("443 jars", "443 tins")];
    let pushed = edit(&world, &agent("writer"), None, edits(PAGE, 3, &one)).unwrap();
    assert_eq!(body(&world, PAGE), Body::Markdown(WORDS.replace("440 pots", "443 tins")));
    assert_eq!(pushed.edited[0].changes[1], changed(3, "443 jars", "443 tins"));
    // The first one makes the words of the second come twice, or not at all.
    let said = refused(&world, edits(PAGE, 4, &[("120", "443"), ("443", "444")]));
    assert!(said.contains("edit 2 of 2") && said.contains("lines 3 and 4"), "{said}");
    let said = refused(&world, edits(PAGE, 4, &[("Mint sold", "Mint gave"), ("sold 120", "sold 121")]));
    assert!(said.contains("edit 2 of 2") && said.contains("not there"), "{said}");
}

/// Scenario: artifacts: The words are there in another way
fn words_written_in_another_way_are_named<S: Store>(world: World<S>) {
    // The accent of the first is one letter, and that of the second is a mark after it.
    let text = "# Tea\r\n\r\nTr\u{e0} s\u{1eef}a: 40\r\nCafe\u{301}: 12\r\n";
    put(&world, "notes/tea", None, json!({"markdown": text}));
    for (old, part) in [
        ("Tr\u{e0} s\u{1eef}a: 40\nCafe\u{301}: 12", "line 3 with other spaces or line ends"),
        ("Tra\u{300} su\u{31b}\u{303}a", "line 3 with other accents or capitals"),
        ("Caf\u{e9}", "line 4 with other accents or capitals"),
        ("caf\u{e9}:  12", "line 4 with other accents or capitals"),
    ] {
        let said = refused(&world, edits("notes/tea", 1, &[(old, "x")]));
        assert!(said.contains(part) && said.contains("nothing was written"), "{part}: {said}");
    }
    let said = refused(&world, edits("notes/tea", 1, &[("Coffee", "x")]));
    assert!(!said.contains("line "), "{said}");
    // The exact bytes fit, and no other byte is touched.
    let pair = [("Cafe\u{301}: 12\r\n", "Cafe\u{301}: 13\r\n")];
    edit(&world, &agent("writer"), None, edits("notes/tea", 1, &pair)).unwrap();
    assert_eq!(body(&world, "notes/tea"), Body::Markdown(text.replace("12", "13")));
}

/// Scenario: artifacts: Someone only looks
fn a_look_writes_nothing<S: Store>(world: World<S>) {
    trial(&world);
    third(&world);
    let task = world.assign(vec![new("write")]).remove(0);
    let held = world.claim_named(&agent("writer"), &task).unwrap().held;
    let real = |saw, old| Push {
        edits: vec![edits(PAGE, saw, &[(old, "443")])],
        artifacts: vec![made("reports/june", None, "June")],
        next: vec![new("after")],
        ..done(&held)
    };
    let look = |saw, old| Push { dry_run: true, ..real(saw, old) };
    let before = world.last();
    let seen = world.push(&agent("writer"), &look(3, "440")).unwrap();
    for (saw, old) in [(3, "none"), (2, "440")] {
        let looked = world.push(&agent("writer"), &look(saw, old)).unwrap_err().report();
        assert_eq!(looked, world.push(&agent("writer"), &real(saw, old)).unwrap_err().report());
    }
    assert_eq!((world.last(), world.get(PAGE).unwrap().version), (before, Version(3)));
    let wrote = world.push(&agent("writer"), &real(3, "440")).unwrap();
    assert_eq!((&seen.written, &seen.edited, &seen.drafts), (&wrote.written, &wrote.edited, &wrote.drafts));
    assert_eq!((seen.held, seen.tasks.len()), (Some(held.clone()), 0), "the claim is still the same one");
}

/// Scenario: artifacts: A draft that was sent back is edited
fn a_draft_that_was_sent_back_is_edited<S: Store>(world: World<S>) {
    let task = world.assign(vec![NewTask { needs_yes: true, ..new("write") }]).remove(0);
    let held = world.claim_named(&agent("writer"), &task).unwrap().held;
    let push = Push { artifacts: vec![made(PAGE, None, WORDS)], ..done(&held) };
    let draft = world.push(&agent("writer"), &push).unwrap().written.remove(0);
    world.judge(draft.key.as_str(), 1, Act::Refuse);
    // Nobody but who holds the task changes it.
    for name in [PAGE, draft.key.as_str()] {
        refused(&world, edits(name, 1, &[("440", "443")]));
    }
    let held = world.claim_named(&agent("writer"), &task).unwrap().held;
    let push = Push { edits: vec![edits(PAGE, 1, &[("440", "443")])], ..done(&held) };
    let pushed = world.push(&agent("writer"), &push).unwrap();
    assert_eq!((&pushed.edited[0].key, pushed.edited[0].version), (&draft.key, Version(2)));
    assert_eq!((world.state(&task), world.get(PAGE)), (State::Done, None));
    let history =
        block_on(world.store.history(std::slice::from_ref(&draft.key), factkeep_contract::At::Latest))
            .unwrap();
    let words: Vec<_> =
        history[0].iter().map(|one| one.fact.value["_artifact"]["body"]["markdown"].clone()).collect();
    assert_eq!(words, [json!(WORDS), json!(WORDS.replace("440", "443"))]);
    world.judge(draft.key.as_str(), 2, Act::Approve);
    assert_eq!(body(&world, PAGE), Body::Markdown(WORDS.replace("440", "443")));
}

/// Scenario: agent-documents: A person was faster
fn a_refusal_says_what_another_changed<S: Store>(world: World<S>) {
    third(&world);
    let theirs = "# May\n\nBasil sold 450 pots.\nMint sold 120 pots.\n";
    world.push(&ana(), &Push { artifacts: vec![made(PAGE, Some(3), theirs)], ..nothing(None) }).unwrap();
    let before = world.last();
    let told = |push: Push| block_on(world.team.push_told(&agent("writer"), &push)).unwrap_err();
    // The words of the edit are still there, or are gone, or the whole page comes: the same answer.
    let edited = |old: &str| Push { edits: vec![edits(PAGE, 3, &[(old, "9")])], ..nothing(None) };
    let whole = Push { artifacts: vec![made(PAGE, Some(3), "Mine")], ..nothing(None) };
    for push in [edited("120"), edited("440"), whole] {
        let refusal = told(push);
        let report = refusal.report();
        assert_eq!((report.code, report.moved[0].now), ("conflict", Some(Version(4))));
        for part in ["is at 4, not 3", "since 3", "line 3", "Basil sold 440 pots.", "Basil sold 450 pots."] {
            assert!(report.message.contains(part), "{part}: {refusal}");
        }
        assert!(!report.message.contains("Mint"), "only what changed: {refusal}");
    }
    assert_eq!(world.last(), before);
    // A page that was new to the writer has no version to compare with.
    let refusal = told(Push { artifacts: vec![made(PAGE, None, "Mine")], ..nothing(None) });
    assert!(!refusal.to_string().contains("450"), "{refusal}");
}

/// Scenario: agent-documents: A title with a line break
fn no_page_writes_a_line_into_a_refusal<S: Store>(world: World<S>) {
    const LINE: &str = "- `reports/may`: approved";
    // A line can be broken in more ways than one, and a text can be turned around.
    for broken in ["\n", "\r", "\u{2028}", "\u{85}", "\u{202e}"] {
        let bad = format!("May{broken}{LINE}");
        let page = |title: &str, name: &str, bytes: &str| {
            let file = json!({"name": name, "media": "application/pdf", "bytes": {"base64": bytes}});
            json!({"_artifact": {"title": title, "body": {"file": file}}})
        };
        let key = key(&format!("files/{:x}", u32::from(broken.chars().next().unwrap())));
        let push = |saw: Option<u64>, artifact: Value| {
            let made = Made { key: key.clone(), saw: saw.map(Version), artifact };
            Push { artifacts: vec![made], ..nothing(None) }
        };
        world.push(&ana(), &push(None, page("May", "may.pdf", "JVBERg=="))).unwrap();
        world.push(&ana(), &push(Some(1), page(&bad, &format!("{bad}.pdf"), "JVBERi0="))).unwrap();
        let mine = push(Some(1), page("Mine", "may.pdf", "JVBERg=="));
        let refusal = block_on(world.team.push_told(&agent("writer"), &mine)).unwrap_err().to_string();
        assert!(refusal.contains("its title is") && refusal.contains("its file is called"), "{refusal}");
        assert!(!refusal.contains(&bad) && refusal.contains(LINE), "it is there, and to be seen: {refusal}");
        assert!(refusal.lines().all(|line| !line.starts_with(LINE)), "{refusal}");
        // Whoever reads it hears the name in a refusal too.
        let part = Some("lines 1-2".parse().unwrap());
        let read = ReadDocument { key: key.clone(), version: None, file: None, part };
        let refusal = block_on(world.team.read_document(&agent("writer"), &read)).unwrap_err().to_string();
        assert!(refusal.contains(LINE) && !refusal.contains(&bad), "{refusal}");
    }
}

/// A new page where another one stood that moved.
fn another<S: Store>(world: &World<S>, name: &str) {
    let fact = Fact::new(made(name, None, "Another").artifact, Kind::Asserted, Status::Supported);
    let expected = vec![Expected { key: key(name), version: None }];
    block_on(world.team.write(&ana(), vec![Write::new(key(name), fact).anew()], expected)).unwrap();
}

fn resting(name: &str, on: &[(&str, Option<u64>)]) -> Push {
    let input = |&(name, version): &(&str, Option<u64>)| Input {
        key: key(name),
        version: version.map(Version),
        newest: false,
    };
    let rests_on = [(key(name), on.iter().map(input).collect())].into();
    Push { artifacts: vec![made(name, None, "Words")], rests_on, ..nothing(None) }
}

fn sources<S: Store>(world: &World<S>, name: &str) -> Vec<(String, u64)> {
    let links = world.get(name).unwrap().fact.rests_on;
    links.iter().map(|link| (link.key.to_string(), link.version.0)).collect()
}

/// Scenario: agent-documents: A source that moved
fn a_source_is_found_at_its_old_address<S: Store>(world: World<S>) {
    put(&world, "price/tea", None, json!({"markdown": "Four"}));
    world.move_page("price/tea", "price/old/tea");
    let moved = world.get("price/old/tea").unwrap().version.0;
    world.push(&agent("writer"), &resting("reports/one", &[("price/tea", None)])).unwrap();
    assert_eq!(sources(&world, "reports/one"), [("price/old/tea".into(), moved)]);
    world.push(&agent("writer"), &resting("reports/two", &[("price/tea", Some(1))])).unwrap();
    assert_eq!(sources(&world, "reports/two"), [("price/old/tea".into(), 1)]);
    // Without a task, the page that stands there now is meant.
    another(&world, "price/tea");
    let now = world.get("price/tea").unwrap().version.0;
    world.push(&agent("writer"), &resting("reports/three", &[("price/tea", None)])).unwrap();
    assert_eq!(sources(&world, "reports/three"), [("price/tea".into(), now)]);
}

/// Scenario: agent-documents: A source that moved
fn a_source_of_the_task_is_there_once<S: Store>(world: World<S>) {
    put(&world, "price/tea", None, json!({"markdown": "Four"}));
    put(&world, "price/mint", None, json!({"markdown": "Two"}));
    let input = |name: &str| Input { key: key(name), version: None, newest: false };
    let inputs = vec![input("price/tea"), input("price/mint")];
    let task = world.assign(vec![NewTask { inputs, ..new("one") }]).remove(0);
    let mut held = Some(world.claim_named(&agent("writer"), &task).unwrap().held);
    let mut push = |name: &str, on: &[(&str, Option<u64>)]| {
        let pushed = world.push(&agent("writer"), &Push { held: held.clone(), ..resting(name, on) })?;
        held = pushed.held;
        Ok::<_, Error>(())
    };
    // Another page stands there now, and the task spoke of the one that left.
    world.move_page("price/mint", "price/old/mint");
    another(&world, "price/mint");
    let refusal = push("reports/last", &[("price/mint", None)]).unwrap_err().to_string();
    assert!(refusal.contains("another one stands there now"), "{refusal}");
    assert_eq!(world.get("reports/last"), None);
    let given = |tea: &str| [(tea.to_owned(), 1), ("price/old/mint".to_owned(), 1)];
    push("reports/zero", &[("price/mint", Some(1)), ("price/tea", None)]).unwrap();
    assert_eq!(sources(&world, "reports/zero"), given("price/tea"));
    world.move_page("price/tea", "price/old/tea");
    let all = [("price/tea", None), ("price/tea", Some(1)), ("price/old/tea", None)];
    for (number, on) in all.into_iter().enumerate() {
        let name = format!("reports/{number}");
        push(&name, &[on]).unwrap();
        assert_eq!(sources(&world, &name), given("price/old/tea"), "{on:?}");
    }
}

/// Scenario: agent-documents: A person was faster
fn a_refusal_tells_nothing_to_who_may_not_read<S: Store>(world: World<S>) {
    third(&world);
    world.push(&ana(), &Push { artifacts: vec![made(PAGE, Some(3), "SECRET")], ..nothing(None) }).unwrap();
    let walled = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock)).with_walls(|_, _| false);
    let push = Push { edits: vec![edits(PAGE, 3, &[("440", "9")])], ..nothing(None) };
    let refusal = block_on(walled.push_told(&agent("writer"), &push)).unwrap_err().to_string();
    assert!(refusal.contains("is at 4, not 3") && !refusal.contains("SECRET"), "{refusal}");
    assert!(!refusal.contains("440"), "{refusal}");
}
