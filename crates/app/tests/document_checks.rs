//! What every door asks of a document before it keeps it: whether a key is in it, and what somebody changed meanwhile.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

#[path = "../../office/tests/files/mod.rs"]
mod files;
mod shelf;

use factkeep_app::{DocumentDiffers, DocumentError, look_for_keys, what_differs};
use factkeep_contract::{
    Artifact, Body, Bytes, Canvas, CanvasAt, CanvasElement, CanvasKind, File, FileRef, Table,
};
use files::{document, presentation, sales, shape, workbook};
use serde_json::json;
use shelf::{Shelf, artifact, page};

/// Invented, and long enough to look like one.
const KEY: &str = "sk-ant-invented0invented0invented0";

fn looked(shelf: &Shelf, artifact: &Artifact) -> Result<Vec<(Option<String>, String)>, DocumentError> {
    let notes = look_for_keys(artifact, &mut |bytes| shelf.bring(bytes))?;
    Ok(notes.into_iter().map(|note| (note.file, note.says)).collect())
}

/// Says that there is a key, and never which one.
fn is_refused(refusal: &DocumentError, place: &str) {
    let said = refusal.to_string();
    assert!(said.contains("looks like a key") && said.contains("othing was written"), "{said}");
    assert!(said.contains(place), "{said}");
    assert!(!said.contains("invented0") && !format!("{refusal:?}").contains("invented0"), "{said}");
}

/// Scenario: agent-documents: A key in a new document
#[test]
fn a_key_in_a_new_document_is_found() {
    let mut shelf = Shelf::default();
    let said = format!("# Shop\n\n{KEY}\n");
    is_refused(&looked(&shelf, &page(&said)).unwrap_err(), "line 3");
    is_refused(&looked(&shelf, &artifact(Body::Html(said.clone()))).unwrap_err(), "line 3");
    is_refused(&looked(&shelf, &artifact(Body::Json(json!({"door": KEY})))).unwrap_err(), "line 2");
    let table = Table { columns: vec!["Door".into()], rows: vec![vec![json!(KEY)]] };
    is_refused(&looked(&shelf, &artifact(Body::Table(table))).unwrap_err(), "line 2");
    let mut titled = page("tea");
    titled.title = KEY.into();
    is_refused(&looked(&shelf, &titled).unwrap_err(), "title");

    let folder = shelf.folder(&[("index.html", b"tea"), ("js/app.js", said.as_bytes())]);
    is_refused(&looked(&shelf, &folder).unwrap_err(), "line 3 of `js/app.js`");
    let named = shelf.folder(&[("index.html", b"tea"), ("keys/id_rsa", b"tea")]);
    assert!(looked(&shelf, &named).unwrap_err().to_string().contains("`keys/id_rsa`"));
    let odd = shelf.folder(&[(&format!("{KEY}.txt"), b"tea")]);
    is_refused(&looked(&shelf, &odd).unwrap_err(), "name of a file");

    let comment = format!("<comments><comment><text><t>{KEY}</t></text></comment></comments>");
    let book = shelf.file("may.xlsx", sales().with("xl/comments1.xml", comment).pack());
    is_refused(&looked(&shelf, &book).unwrap_err(), "`may.xlsx`");
    // Without a key all of it passes.
    let clean = shelf.file("may.xlsx", sales().pack());
    assert_eq!(looked(&shelf, &clean).unwrap(), []);
    assert_eq!(looked(&shelf, &page("# Shop\n\nTea 4\n")).unwrap(), []);
}

/// Scenario: agent-documents: A key in a new document
#[test]
fn a_key_in_a_canvas_is_found() {
    let shelf = Shelf::default();
    let canvas = |text: &str| Canvas {
        format: Canvas::FORMAT,
        elements: vec![CanvasElement {
            id: "s1".into(),
            frame: None,
            at: CanvasAt { x: 0.0, y: 0.0, width: 220.0, height: 120.0 },
            kind: CanvasKind::Sticky { text: text.into() },
        }],
        properties: String::new(),
    };
    is_refused(&looked(&shelf, &artifact(Body::Canvas(canvas(KEY)))).unwrap_err(), "line 1");
    assert_eq!(looked(&shelf, &artifact(Body::Canvas(canvas("Tea 4")))).unwrap(), []);
}

/// Scenario: agent-documents: A file that nobody can look into
#[test]
fn what_nobody_can_look_into_is_named() {
    let mut shelf = Shelf::default();
    let macros = sales().with("xl/vbaProject.bin", b"\0\x01macro".to_vec()).pack();
    let folder = shelf.folder(&[
        ("a.pdf", b"%PDF-1.7"),
        ("b.xlsm", &macros),
        ("c.xls", b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1"),
        ("d.png", b"\x89PNG\r\n\x1a\n\0\0"),
        ("e.txt", b"tea"),
    ]);
    let notes = looked(&shelf, &folder).unwrap();
    let files: Vec<&str> = notes.iter().filter_map(|(file, _)| file.as_deref()).collect();
    assert_eq!(files, ["a.pdf", "b.xlsm", "c.xls"], "{notes:?}");
    assert!(notes[1].1.contains("xl/vbaProject.bin"), "{notes:?}");
    // One that is not there is no reason to go on.
    shelf.0.clear();
    assert!(matches!(looked(&shelf, &folder), Err(DocumentError::Bytes(_))));
}

/// Scenario: agent-documents: A key in an edit
#[test]
fn an_edit_brings_no_key_in() {
    let mut shelf = Shelf::default();
    let bring_in = |old: &str| json!([{"old": old, "new": KEY}]);
    is_refused(&shelf.change(&page("tea\nmilk\n"), &bring_in("milk")).unwrap_err(), "line 2");
    let folder = shelf.folder(&[("js/app.js", b"let tea = 4;\n")]);
    let edit = json!([{"file": "js/app.js", "old": "4", "new": KEY}]);
    is_refused(&shelf.change(&folder, &edit).unwrap_err(), "line 1 of `js/app.js`");
    let book = shelf.file("may.xlsx", sales().pack());
    let edit = json!([{"cell": "May!B7", "value": KEY}]);
    is_refused(&shelf.change(&book, &edit).unwrap_err(), "`may.xlsx`");
    let plan = shelf.file("plan.docx", document("<w:p><w:r><w:t>Buy tea</w:t></w:r></w:p>").pack());
    is_refused(&shelf.change(&plan, &bring_in("tea")).unwrap_err(), "`plan.docx`");

    // One that was there already cannot be kept out any more, and must not stop the work on the rest.
    let old = page(&format!("{KEY}\ntea\n"));
    assert!(shelf.change(&old, &json!([{"old": "tea", "new": "milk"}])).is_ok());
    is_refused(
        &shelf.change(&old, &json!([{"old": "tea", "new": "password: Zitrone7Baum"}])).unwrap_err(),
        "line 2",
    );
    let cell = |words: &str| format!("<c t=\"inlineStr\" r=\"A1\"><is><t>{words}</t></is></c>");
    let rows = format!(
        "<sheetData><row r=\"1\">{}</row><row r=\"2\"><c r=\"A2\"><v>1</v></c></row></sheetData>",
        cell(KEY)
    );
    let old = shelf.file("old.xlsx", workbook(&[("May", &rows)]).pack());
    assert!(shelf.change(&old, &json!([{"cell": "May!A2", "value": 2}])).is_ok());
    let other = json!([{"cell": "May!A2", "value": KEY.replace("sk-ant-i", "sk-ant-u")}]);
    is_refused(&shelf.change(&old, &other).unwrap_err(), "`old.xlsx`");
}

fn differs(shelf: &Shelf, old: &Artifact, new: &Artifact) -> DocumentDiffers {
    what_differs(old, new, &mut |bytes| shelf.bring(bytes))
}

/// Where, what stood there and what stands there.
fn places(found: &DocumentDiffers) -> Vec<(&str, Option<&str>, Option<&str>)> {
    found.changes.iter().map(|one| (one.at.as_str(), one.old.as_deref(), one.new.as_deref())).collect()
}

/// Scenario: agent-documents: What a person changed on a page
#[test]
fn what_changed_on_a_page_is_named() {
    let shelf = Shelf::default();
    let old = page("# Shop\n\nTea 4\n\nMilk 2\nSalt 1\n");
    let found = differs(&shelf, &old, &page("# Shop\n\nTea 5\n\nSalt 1\nRice 3\nOil 6\n"));
    assert_eq!(
        places(&found),
        [
            ("line 3", Some("Tea 4"), Some("Tea 5")),
            ("after line 4", Some("Milk 2"), None),
            ("lines 6-7", None, Some("Rice 3\nOil 6")),
        ]
    );
    assert_eq!((found.more, found.notes.len()), (0, 0));
    // The first line went.
    assert_eq!(places(&differs(&shelf, &page("a\nb\n"), &page("b\n"))), [("before line 1", Some("a"), None)]);

    let mut named = old.clone();
    named.title = "Prices".into();
    let found = differs(&shelf, &old, &named);
    assert!(found.changes.is_empty() && found.notes[0].says.contains("`Prices`"), "{found:?}");
    let mut gone = old.clone();
    gone.trashed = true;
    assert!(differs(&shelf, &old, &gone).notes[0].says.contains("trash"));
    assert!(differs(&shelf, &gone, &old).notes[0].says.contains("back from the trash"));
    assert!(differs(&shelf, &old, &old).notes[0].says.contains("same"));
    let other = artifact(Body::Html("<p>tea".into()));
    assert!(differs(&shelf, &old, &other).notes[0].says.contains("another kind"));
}

/// Scenario: agent-documents: What a person changed in an Office file
#[test]
fn what_changed_in_an_office_file_is_named() {
    let mut shelf = Shelf::default();
    let book = |cells: &str| {
        workbook(&[("May", &format!("<sheetData><row r=\"1\">{cells}</row></sheetData>"))]).pack()
    };
    let old = shelf.file(
        "a.xlsx",
        book("<c r=\"A1\"><f>B1*2</f><v>4</v></c><c r=\"B1\"><v>2</v></c><c r=\"C1\"><v>7</v></c>"),
    );
    let new = shelf.file(
        "a.xlsx",
        book("<c r=\"A1\"><f>B1*2</f><v>6</v></c><c r=\"B1\"><v>3</v></c><c r=\"D1\"><v>8</v></c>"),
    );
    let found = differs(&shelf, &old, &new);
    let at: Vec<&str> = found.changes.iter().map(|one| one.at.as_str()).collect();
    // What only has another result comes last, because it follows from the others.
    assert_eq!(at, ["May!B1", "May!D1", "May!C1", "May!A1"]);
    assert_eq!(
        places(&found)[..3],
        [("May!B1", Some("2"), Some("3")), ("May!D1", None, Some("8")), ("May!C1", Some("7"), None)]
    );

    let plan = |words: &[&str]| {
        let one = |words: &&str| format!("<w:p><w:r><w:t>{words}</w:t></w:r></w:p>");
        document(&words.iter().map(one).collect::<String>()).pack()
    };
    let old = shelf.file("a.docx", plan(&["Plan", "Buy tea", "Buy milk", "End"]));
    let new = shelf.file("a.docx", plan(&["Hello", "Plan", "Buy rice", "Buy salt", "End"]));
    // A paragraph that came before does not make all others look new.
    assert_eq!(
        places(&differs(&shelf, &old, &new)),
        [
            ("paragraph 1", None, Some("Hello")),
            ("paragraph 3", Some("Buy tea"), Some("Buy rice")),
            ("paragraph 4", Some("Buy milk"), Some("Buy salt")),
        ]
    );
    assert_eq!(places(&differs(&shelf, &new, &old))[0], ("before paragraph 1", Some("Hello"), None));
    let run = |words: &str| format!("<a:r><a:t>{words}</a:t></a:r>");
    let slide =
        |words: &str| presentation(&[&shape("title", &[&run(words)]), &shape("body", &[&run("Tea")])]).pack();
    let (old, new) = (shelf.file("a.pptx", slide("May")), shelf.file("a.pptx", slide("June")));
    let found = differs(&shelf, &old, &new);
    assert_eq!((found.changes.len(), found.changes[0].new.as_deref()), (1, Some("June")));
    assert!(found.changes[0].at.starts_with("slide "), "{found:?}");
}

/// Scenario: agent-documents: What a person changed in a folder
#[test]
fn what_changed_in_a_folder_is_named() {
    let mut shelf = Shelf::default();
    let old = shelf.folder(&[("a.txt", b"tea\n"), ("b.txt", b"b"), ("c.png", b"\xff1"), ("same.txt", b"s")]);
    let new = shelf.folder(&[("a.txt", b"milk\n"), ("c.png", b"\xff2"), ("d.txt", b"d"), ("same.txt", b"s")]);
    let found = differs(&shelf, &old, &new);
    assert_eq!(places(&found), [("line 1", Some("tea"), Some("milk"))]);
    assert_eq!(found.changes[0].file.as_deref(), Some("a.txt"));
    let notes: Vec<_> =
        found.notes.iter().map(|note| (note.file.as_deref().unwrap(), note.says.as_str())).collect();
    assert_eq!(notes.iter().map(|(file, _)| *file).collect::<Vec<_>>(), ["b.txt", "c.png", "d.txt"]);
    assert!(
        notes[0].1.contains("gone") && notes[1].1.contains("other bytes") && notes[2].1.contains("new"),
        "{notes:?}"
    );
    // An answer comes also if the bytes do not.
    shelf.0.clear();
    let found = differs(&shelf, &old, &new);
    assert!(found.changes.is_empty() && found.notes.len() == 4, "{found:?}");
}

/// Scenario: agent-documents: Very much was changed
#[test]
fn a_long_list_is_cut_and_counted() {
    let shelf = Shelf::default();
    let lines = |word: &str| (0..100).map(|n| format!("{n}\n{word} {n}\n")).collect::<String>();
    let found = differs(&shelf, &page(&lines("tea")), &page(&lines("milk")));
    assert_eq!((found.changes.len(), found.more), (20, 80));
    let long = |word: &str| page(&format!("{}\n", word.repeat(5_000)));
    assert!(json!(differs(&shelf, &long("tea "), &long("milk "))).to_string().len() < 600);
    // Two texts that have nothing in common, and are too long to look for it.
    let much = |word: &str| page(&(0..30_000).map(|n| format!("{word} {n}\n")).collect::<String>());
    let found = differs(&shelf, &much("tea"), &much("milk"));
    assert!(found.changes.is_empty() && found.notes[0].says.contains("read it again"), "{found:?}");
}

/// The sizes are known, so nothing is brought in vain.
#[test]
fn large_files_are_not_compared() {
    let folder = |letter: &str| {
        let file = FileRef { sha256: letter.repeat(64), size: 20_000_000 };
        artifact(Body::Folder([("a.txt".into(), file.clone()), ("b.txt".into(), file)].into()))
    };
    let single = |letter: &str| {
        let bytes = Bytes::Outside { sha256: letter.repeat(64), size: 40_000_000 };
        artifact(Body::File(File { name: "a.txt".into(), media: String::new(), bytes }))
    };
    let mut brought = 0;
    let mut bring = |_: &Bytes| {
        brought += 1;
        Err("not here".into())
    };
    let found = what_differs(&folder("a"), &folder("b"), &mut bring);
    assert!(found.notes[0].says.contains("not here") && found.notes[1].says.contains("other bytes"));
    let found = what_differs(&single("a"), &single("b"), &mut bring);
    assert!(found.notes[0].says.contains("too large"), "{found:?}");
    // Both versions of the first file, and nothing else.
    assert_eq!(brought, 2);
}

/// Scenario: agent-documents: Only something beside the words changed
#[test]
fn what_is_no_change_of_words_is_said() {
    let mut shelf = Shelf::default();
    let old = shelf.file("may.xlsx", sales().pack());
    let named = shelf.file("june.xlsx", sales().pack());
    let found = differs(&shelf, &old, &named);
    assert!(found.notes.len() == 1 && found.notes[0].says.contains("`june.xlsx`"), "{found:?}");
    let look = shelf.file("may.xlsx", sales().with("xl/theme/theme1.xml", "<theme/>").pack());
    let found = differs(&shelf, &old, &look);
    assert!(found.changes.is_empty() && found.notes[0].says.contains("such as its look"), "{found:?}");
    let word = shelf.file("may.xlsx", document("<w:p/>").pack());
    assert!(differs(&shelf, &old, &word).notes[0].says.contains("another kind"));
    let found = differs(&shelf, &page("a\nb\n"), &page("a\r\nb\r\n"));
    assert!(found.notes[0].says.contains("ends of its lines"), "{found:?}");
}
