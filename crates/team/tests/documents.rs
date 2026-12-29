//! Reading and changing documents in parts, and what no door lets in.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

use common::{World, agent, block_on, key, made, nothing, who};
use factkeep_contract::{Artifact, Body, Bytes, File, FileRef, Key, Store, Version};
use factkeep_team::files::Hash;
use factkeep_team::shapes::{DocumentRead, EditedPage, Made, Push, Pushed, ReadDocument, Role, Unseen, Who};
use factkeep_team::{Error, Team};
use serde_json::{Value, json};

over_both! {
    a_cell_is_set_and_nothing_else_changes
    a_small_workbook_stays_in_the_store
    one_file_of_a_folder_changes
    one_edit_that_does_not_fit_stops_all_pages
    a_document_is_read_in_parts
    an_older_version_can_be_read
    who_may_not_read_hears_nothing
    a_key_in_a_whole_document_is_refused
    a_key_in_an_edit_is_refused
    a_key_from_before_stops_nothing
    what_nobody_can_look_into_is_named
    files_that_are_too_much_together_are_not_opened
}

/// Invented, and made by openpyxl: May, with a chart.
const SALES: &[u8] = include_bytes!("../../office/tests/files/by-openpyxl.xlsx");
/// Invented, and long enough to look like one.
const KEY: &str = "sk-ant-invented0invented0invented0";

type Kept = Arc<Mutex<HashMap<String, Vec<u8>>>>;

/// The same world, where files are kept and large ones can be opened.
fn with_files<S: Store>(world: World<S>) -> (World<S>, Kept) {
    let kept = Kept::default();
    let (read, write) = (Arc::clone(&kept), Arc::clone(&kept));
    let team = Team::new(world.store.clone(), world.clock.clone())
        .with_opener(move |sha| read.lock().unwrap().get(sha).cloned().ok_or_else(|| "gone".into()))
        .with_keeper(move |bytes| {
            write.lock().unwrap().insert(Hash::of(bytes).to_string(), bytes.to_vec());
            Ok(())
        });
    (World { team, ..world }, kept)
}

fn keep(kept: &Kept, bytes: &[u8]) -> FileRef {
    let sha256 = Hash::of(bytes).to_string();
    kept.lock().unwrap().insert(sha256.clone(), bytes.to_vec());
    FileRef { sha256, size: bytes.len() as u64 }
}

fn file(kept: &Kept, name: &str, bytes: &[u8]) -> Body {
    let FileRef { sha256, size } = keep(kept, bytes);
    Body::File(File { name: name.into(), media: String::new(), bytes: Bytes::Outside { sha256, size } })
}

fn folder(kept: &Kept, files: &[(&str, &[u8])]) -> Body {
    let files: BTreeMap<String, FileRef> =
        files.iter().map(|(name, bytes)| ((*name).to_owned(), keep(kept, bytes))).collect();
    Body::Folder(files)
}

fn whole(name: &str, saw: Option<u64>, body: Body) -> Made {
    let artifact = json!({"_artifact": {"title": "It", "body": body}});
    Made { key: key(name), saw: saw.map(Version), artifact }
}

/// By the door, as the writer.
fn told<S: Store>(world: &World<S>, push: Push) -> Result<Pushed, Error> {
    block_on(world.team.push_told(&agent("writer"), &push))
}

fn put<S: Store>(world: &World<S>, name: &str, saw: Option<u64>, body: Body) -> Result<Pushed, Error> {
    told(world, Push { artifacts: vec![whole(name, saw, body)], ..nothing(None) })
}

fn edited(name: &str, saw: u64, edits: &Value) -> EditedPage {
    EditedPage { key: key(name), saw: Version(saw), edits: serde_json::from_value(edits.clone()).unwrap() }
}

fn edit<S: Store>(world: &World<S>, name: &str, saw: u64, edits: &Value) -> Result<Pushed, Error> {
    told(world, Push { edits: vec![edited(name, saw, edits)], ..nothing(None) })
}

/// What the refusal says. Nothing may be written by it.
fn refused<S: Store>(world: &World<S>, ask: impl FnOnce() -> Result<Pushed, Error>) -> String {
    let before = world.last();
    let refusal = ask().unwrap_err().to_string();
    assert_eq!(world.last(), before, "something was written: {refusal}");
    assert!(!refusal.contains("invented0"), "it shows the key: {refusal}");
    refusal
}

fn body<S: Store>(world: &World<S>, name: &str) -> Body {
    Artifact::read(&world.get(name).unwrap().fact).unwrap().unwrap().body
}

fn bytes(kept: &Kept, sha256: &str) -> Vec<u8> {
    kept.lock().unwrap()[sha256].clone()
}

fn read<S: Store>(world: &World<S>, who: &Who, ask: Value) -> Result<DocumentRead, Error> {
    let ask: ReadDocument = serde_json::from_value(ask).unwrap();
    block_on(world.team.read_document(who, &ask))
}

/// Scenario: agent-documents: A cell
fn a_cell_is_set_and_nothing_else_changes<S: Store>(world: World<S>) {
    let (world, kept) = with_files(world);
    put(&world, "sales/may", None, file(&kept, "may.xlsx", SALES)).unwrap();
    let done = edit(&world, "sales/may", 1, &json!([{"cell": "May!B7", "value": 443}])).unwrap();
    assert_eq!(done.written[0].version, Version(2));
    let change = &done.edited[0].changes[0];
    assert_eq!((change.at.as_deref(), change.line, &*change.new), (Some("May!B7"), 0, "443"));
    let Body::File(File { bytes: Bytes::Outside { sha256, .. }, name, .. }) = body(&world, "sales/may")
    else {
        panic!("it is no file outside")
    };
    assert_eq!(name, "may.xlsx");
    assert_eq!(kept.lock().unwrap().len(), 2, "the old file stays");
    assert_ne!(bytes(&kept, &sha256), SALES);
    let now = read(&world, &agent("writer"), json!({"key": "sales/may", "part": "May!B7"})).unwrap();
    assert!(now.text.unwrap().contains("443"));
}

fn a_small_workbook_stays_in_the_store<S: Store>(world: World<S>) {
    use base64::Engine as _;
    let (world, _) = with_files(world);
    let inside = Bytes::Base64(base64::prelude::BASE64_STANDARD.encode(SALES));
    let small = Body::File(File { name: "may.xlsx".into(), media: String::new(), bytes: inside });
    put(&world, "sales/may", None, small).unwrap();
    edit(&world, "sales/may", 1, &json!([{"cell": "May!B7", "value": 443}])).unwrap();
    let Body::File(File { bytes: Bytes::Base64(_), .. }) = body(&world, "sales/may") else {
        panic!("it went out of the store")
    };
    let now = read(&world, &agent("writer"), json!({"key": "sales/may", "part": "May!B7"})).unwrap();
    assert!(now.text.unwrap().contains("443"));
}

/// Scenario: agent-documents: One file of several
fn one_file_of_a_folder_changes<S: Store>(world: World<S>) {
    let (world, kept) = with_files(world);
    let app: &[(&str, &[u8])] =
        &[("app.js", b"const tea = 4\n"), ("index.html", b"<p>Tea</p>"), ("tea.png", b"\x89PNG\r\n\x1a\n\0")];
    put(&world, "apps/tea", None, folder(&kept, app)).unwrap();
    let Body::Folder(before) = body(&world, "apps/tea") else { panic!("no folder") };
    let change = json!([{"file": "app.js", "old": "tea = 4", "new": "tea = 5"}]);
    let done = edit(&world, "apps/tea", 1, &change).unwrap();
    let one = &done.edited[0].changes[0];
    assert_eq!((one.file.as_deref(), one.line), (Some("app.js"), 1));
    let Body::Folder(after) = body(&world, "apps/tea") else { panic!("no folder") };
    assert_eq!(bytes(&kept, &after["app.js"].sha256), b"const tea = 5\n");
    for same in ["index.html", "tea.png"] {
        assert_eq!(before[same], after[same]);
    }
    let said = refused(&world, || edit(&world, "apps/tea", 2, &json!([{"old": "tea", "new": "milk"}])));
    assert!(said.contains("name one of its files") && said.contains("app.js"), "{said}");
}

/// Scenario: agent-documents: Two edits, and one does not fit
fn one_edit_that_does_not_fit_stops_all_pages<S: Store>(world: World<S>) {
    let (world, kept) = with_files(world);
    put(&world, "sales/may", None, file(&kept, "may.xlsx", SALES)).unwrap();
    told(&world, Push { artifacts: vec![made("plan", None, "Tea 4\n")], ..nothing(None) }).unwrap();
    let edits = vec![
        edited("plan", 1, &json!([{"old": "4", "new": "5"}])),
        edited("sales/may", 1, &json!([{"cell": "May!B7", "value": 1}, {"cell": "June!B7", "value": 2}])),
    ];
    let said = refused(&world, || told(&world, Push { edits, ..nothing(None) }));
    assert!(said.contains("edit 2 of 2 of `sales/may`") && said.contains("June"), "{said}");
}

/// Scenario: agent-documents: A page in parts
fn a_document_is_read_in_parts<S: Store>(world: World<S>) {
    let (world, kept) = with_files(world);
    let words = "# Tea\n\nFour boxes.\n\n# Milk\n\nTwo boxes.\n";
    told(&world, Push { artifacts: vec![made("plan", None, words)], ..nothing(None) }).unwrap();
    let writer = agent("writer");
    let card = read(&world, &writer, json!({"key": "plan"})).unwrap();
    assert_eq!((card.version, &card.text), (Version(1), &None));
    let parts: Vec<String> =
        card.parts.iter().filter_map(|line| Some(line.part.as_ref()?.to_string())).collect();
    assert!(parts.contains(&"# Milk".to_owned()), "{parts:?}");
    let part = read(&world, &writer, json!({"key": "plan", "part": "# Milk"})).unwrap();
    let text = part.text.unwrap();
    assert!(text.contains("Two boxes.") && !text.contains("Four"), "{text}");

    put(&world, "apps/tea", None, folder(&kept, &[("app.js", b"tea\n"), ("may.xlsx", SALES)])).unwrap();
    let card = read(&world, &writer, json!({"key": "apps/tea"})).unwrap();
    assert_eq!(card.parts.iter().filter_map(|line| line.file.as_deref()).count(), 2, "{card:?}");
    let ask = json!({"key": "apps/tea", "file": "may.xlsx", "part": "May!A1:C7"});
    assert!(read(&world, &writer, ask).unwrap().text.unwrap().contains("2026-05-02"));

    // A fact has no parts, and a key that is not there is not there.
    let fact = json!({"key": "price/basil", "set": {"value": "abc", "kind": "asserted"}});
    told(&world, Push { facts: vec![fact], ..nothing(None) }).unwrap();
    let said = read(&world, &writer, json!({"key": "price/basil"})).unwrap_err().to_string();
    assert!(said.contains("factkeep get price/basil"), "{said}");
    let missing = read(&world, &writer, json!({"key": "price/mint"})).unwrap_err();
    assert!(matches!(missing, Error::NotFound(_)), "{missing}");
}

fn an_older_version_can_be_read<S: Store>(world: World<S>) {
    let (world, _) = with_files(world);
    for (saw, text) in [(None, "Tea 4\n"), (Some(1), "Tea 5\n")] {
        told(&world, Push { artifacts: vec![made("plan", saw, text)], ..nothing(None) }).unwrap();
    }
    let ask = |version: u64| json!({"key": "plan", "version": version, "part": "lines 1-1"});
    let old = read(&world, &agent("writer"), ask(1)).unwrap();
    assert_eq!((old.version, old.text.unwrap().contains("Tea 4")), (Version(1), true));
    let said = read(&world, &agent("writer"), ask(3)).unwrap_err().to_string();
    assert!(said.contains("no version 3") && said.contains("newest is 2"), "{said}");
}

fn who_may_not_read_hears_nothing<S: Store>(world: World<S>) {
    let (world, _) = with_files(world);
    told(&world, Push { artifacts: vec![made("plan", None, "SECRET")], ..nothing(None) }).unwrap();
    // The first read is allowed, so a wrong wall would show.
    let reader = who("people/guest", Role::Read, "one");
    read(&world, &reader, json!({"key": "plan"})).unwrap();
    let walled = Team::new(Arc::clone(&world.store), Arc::clone(&world.clock)).with_walls(|_, _| false);
    for ask in
        [json!({"key": "plan"}), json!({"key": "plan", "version": 1}), json!({"key": "plan", "version": 9})]
    {
        let ask: ReadDocument = serde_json::from_value(ask).unwrap();
        let hidden = block_on(walled.read_document(&agent("writer"), &ask)).unwrap_err();
        let gone = ReadDocument { key: key("nothing/here"), ..ask };
        let missing = block_on(walled.read_document(&agent("writer"), &gone)).unwrap_err();
        assert_eq!(hidden.to_string().replace("plan", "nothing/here"), missing.to_string());
    }
}

/// Scenario: agent-documents: A key in a new document
fn a_key_in_a_whole_document_is_refused<S: Store>(world: World<S>) {
    let (world, kept) = with_files(world);
    let words = format!("# Shop\n\n{KEY}\n");
    let app: &[(&str, &[u8])] = &[("index.html", b"tea"), ("js/app.js", words.as_bytes())];
    for (new, place) in [
        (Body::Markdown(words.clone()), "line 3"),
        (folder(&kept, app), "line 3 of `js/app.js`"),
        (folder(&kept, &[("keys/id_rsa", b"tea")]), "`keys/id_rsa`"),
    ] {
        let said = refused(&world, || put(&world, "shop", None, new));
        assert!(said.contains("`shop`") && said.contains(place), "{said}");
    }
    // A look by itself says it too, and a fact is no way around it.
    let dry = Push { artifacts: vec![made("shop", None, &words)], dry_run: true, ..nothing(None) };
    assert!(refused(&world, || told(&world, dry)).contains("line 3"));
    let value = json!({"_artifact": {"title": "It", "body": {"markdown": words}}});
    let fact = json!({"key": "shop", "set": {"value": value, "kind": "asserted"}});
    refused(&world, || told(&world, Push { facts: vec![fact], ..nothing(None) }));
}

/// Scenario: agent-documents: A key in an edit
fn a_key_in_an_edit_is_refused<S: Store>(world: World<S>) {
    let (world, kept) = with_files(world);
    told(&world, Push { artifacts: vec![made("plan", None, "Tea 4\n")], ..nothing(None) }).unwrap();
    put(&world, "apps/tea", None, folder(&kept, &[("app.js", b"tea\n")])).unwrap();
    put(&world, "sales/may", None, file(&kept, "may.xlsx", SALES)).unwrap();
    for (name, change) in [
        ("plan", json!({"old": "4", "new": KEY})),
        ("apps/tea", json!({"file": "app.js", "old": "tea", "new": KEY})),
        ("sales/may", json!({"cell": "May!B7", "value": KEY})),
    ] {
        let said = refused(&world, || edit(&world, name, 1, &json!([change])));
        assert!(said.contains("looks like a key"), "{said}");
    }
}

/// Scenario: agent-documents: A key in an edit
fn a_key_from_before_stops_nothing<S: Store>(world: World<S>) {
    let (world, kept) = with_files(world);
    // From before the doors looked.
    let before = |name: &str, body: Body| {
        let push = Push { artifacts: vec![whole(name, None, body)], ..nothing(None) };
        world.push(&agent("writer"), &push).unwrap();
    };
    let words = format!("Tea 4\n{KEY}\n");
    before("plan", Body::Markdown(words.clone()));
    before("apps/tea", folder(&kept, &[("a.txt", words.as_bytes()), ("b.txt", b"tea\n")]));
    edit(&world, "plan", 1, &json!([{"old": "Tea 4", "new": "Tea 5"}])).unwrap();
    let next = words.replace("Tea 4", "Tea 6");
    put(&world, "plan", Some(2), Body::Markdown(next.clone())).unwrap();
    put(&world, "apps/tea", Some(1), folder(&kept, &[("a.txt", next.as_bytes()), ("b.txt", b"milk\n")]))
        .unwrap();
    // Another one is new.
    let other = format!("{next}sk-ant-invented0second0invented0second0\n");
    let said = refused(&world, || put(&world, "plan", Some(3), Body::Markdown(other)));
    assert!(said.contains("line 3"), "{said}");
}

/// Scenario: agent-documents: A file that nobody can look into
fn what_nobody_can_look_into_is_named<S: Store>(world: World<S>) {
    let (world, kept) = with_files(world);
    let macros: &[u8] = b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1";
    let first: &[(&str, &[u8])] =
        &[("a.pdf", b"%PDF-1.7"), ("b.xls", macros), ("c.png", b"\x89PNG\r\n\x1a\n\0"), ("d.txt", b"tea")];
    let named = |pushed: Pushed| -> Vec<(Key, Option<String>)> {
        pushed.unseen.into_iter().map(|Unseen { key, file, .. }| (key, file)).collect()
    };
    let done = put(&world, "shop", None, folder(&kept, first)).unwrap();
    let both = [(key("shop"), Some("a.pdf".to_owned())), (key("shop"), Some("b.xls".to_owned()))];
    assert_eq!(named(done), both);
    // Only what comes in with this push.
    let second: &[(&str, &[u8])] = &[("a.pdf", b"%PDF-1.7"), ("b.xls", macros), ("d.txt", b"milk")];
    assert_eq!(named(put(&world, "shop", Some(1), folder(&kept, second)).unwrap()), []);
}

/// Scenario: agent-documents: Many files in one change
fn files_that_are_too_much_together_are_not_opened<S: Store>(world: World<S>) {
    // Whoever opens one of these fails the test, because there is nothing to open.
    let large = |name: &str| {
        let bytes = Bytes::Outside { sha256: "0f".repeat(32), size: 40_000_000 };
        Body::File(File { name: name.into(), media: String::new(), bytes })
    };
    let artifacts = vec![whole("a", None, large("a.txt")), whole("b", None, large("b.txt"))];
    world.push(&agent("writer"), &Push { artifacts, ..nothing(None) }).unwrap();
    let change = json!([{"old": "tea", "new": "milk"}]);
    let edits = vec![edited("a", 1, &change), edited("b", 1, &change)];
    let said = refused(&world, || told(&world, Push { edits, ..nothing(None) }));
    assert!(said.contains("more than 64 MB together") && said.contains("several"), "{said}");
}
