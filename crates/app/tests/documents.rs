//! Reading a document in parts and changing one part of it, whatever kind it is.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

#[path = "../../office/tests/files/mod.rs"]
mod files;

use std::collections::BTreeMap;

use factkeep_app::{DocumentChanged, DocumentError, PartText, change_document, document_card, document_part};
use factkeep_contract::{Artifact, Body, Bytes, DocumentEdit, File, FileRef, Table};
use factkeep_office::Refusal;
use files::{PLAN, Parts, document, presentation, sales, shape, story, workbook};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// Where the bytes of files lie, by their hash.
#[derive(Default)]
struct Shelf(BTreeMap<String, Vec<u8>>);

impl Shelf {
    fn keep(&mut self, bytes: Vec<u8>) -> FileRef {
        let sha256: String = Sha256::digest(&bytes).iter().map(|byte| format!("{byte:02x}")).collect();
        let file = FileRef { sha256: sha256.clone(), size: bytes.len() as u64 };
        self.0.insert(sha256, bytes);
        file
    }

    fn bring(&self, bytes: &Bytes) -> Result<Vec<u8>, String> {
        let Bytes::Outside { sha256, .. } = bytes else { return Err("not here".into()) };
        self.0.get(sha256).cloned().ok_or_else(|| format!("the file {sha256} is not here"))
    }

    fn file(&mut self, name: &str, bytes: Vec<u8>) -> Artifact {
        let FileRef { sha256, size } = self.keep(bytes);
        let file = File { name: name.into(), media: String::new(), bytes: Bytes::Outside { sha256, size } };
        artifact(Body::File(file))
    }

    fn folder(&mut self, files: &[(&str, &[u8])]) -> Artifact {
        let one = |(name, bytes): &(&str, &[u8])| ((*name).to_owned(), self.keep(bytes.to_vec()));
        artifact(Body::Folder(files.iter().map(one).collect()))
    }

    fn card(&self, artifact: &Artifact, file: Option<&str>) -> Value {
        json!(document_card(artifact, file, &mut |bytes| self.bring(bytes)).unwrap())
    }

    fn part(&self, artifact: &Artifact, file: Option<&str>, part: &str) -> Result<PartText, DocumentError> {
        document_part(artifact, file, &part.parse().unwrap(), &mut |bytes| self.bring(bytes))
    }

    /// What a part says.
    fn says(&self, artifact: &Artifact, part: &str) -> String {
        self.part(artifact, None, part).unwrap().text
    }

    fn change(&self, artifact: &Artifact, edits: &Value) -> Result<DocumentChanged, DocumentError> {
        let edits: Vec<DocumentEdit> = serde_json::from_value(edits.clone()).unwrap();
        change_document(artifact, &edits, &mut |bytes| self.bring(bytes))
    }

    /// The changed document, whose new files are kept.
    fn changed(&mut self, artifact: &Artifact, edits: &Value) -> DocumentChanged {
        let done = self.change(artifact, edits).unwrap();
        for file in &done.files {
            assert_eq!(self.keep(file.bytes.clone()).sha256, file.sha256);
        }
        done
    }

    fn refused(&self, artifact: &Artifact, edits: &Value) -> String {
        self.change(artifact, edits).unwrap_err().to_string()
    }
}

fn artifact(body: Body) -> Artifact {
    Artifact { title: "A document".into(), body, cites: Vec::new(), from_file: None, trashed: false }
}

fn page(text: &str) -> Artifact {
    artifact(Body::Markdown(text.into()))
}

/// The words before each part of a card and what it says of it.
fn parts(card: &Value) -> Vec<(String, String)> {
    let word = |part: &Value, name: &str| part[name].as_str().unwrap_or_default().to_owned();
    let one = |part: &Value| (word(part, "file") + &word(part, "part"), word(part, "says"));
    card["parts"].as_array().unwrap().iter().map(one).collect()
}

fn asked(card: &Value) -> Vec<String> {
    parts(card).into_iter().map(|(asked, _)| asked).collect()
}

const PRICES: &str = "# Shop\n\nOpen.\n\n## Prices\n\nTea 4\n\n## Hours\n\n9 to 5\n";

/// Scenario: agent-documents: A page in parts
#[test]
fn a_page_names_its_headings_and_gives_one() {
    let (shelf, page) = (Shelf::default(), page(PRICES));
    let card = shelf.card(&page, None);
    assert_eq!(card["what"], "a page in Markdown");
    assert_eq!(asked(&card), ["lines 1-11", "# Shop", "# Prices", "# Hours"]);
    let prices = shelf.part(&page, None, "# Prices").unwrap();
    assert_eq!(json!(prices), json!({"part": "lines 5-8", "text": "## Prices\n\nTea 4\n\n"}));
    // Every address of a card gives something.
    for part in asked(&card) {
        assert!(!shelf.says(&page, &part).is_empty(), "{part}");
    }
    let refusal = shelf.part(&page, None, "# Price").unwrap_err().to_string();
    assert!(refusal.contains("did you mean `# Prices`"), "{refusal}");
    let refusal = shelf.part(&page, None, "May!B7").unwrap_err().to_string();
    assert!(refusal.contains("ask for lines"), "{refusal}");
}

/// Scenario: agent-documents: A heading that is there twice
#[test]
fn equal_headings_are_named_by_their_lines() {
    let (shelf, page) = (Shelf::default(), page("# Tea\n\n## Prices\n\n4\n\n# Milk\n\n## Prices\n\n2\n"));
    let card = shelf.card(&page, None);
    assert_eq!(asked(&card), ["lines 1-11", "# Tea", "lines 3-6", "# Milk", "lines 9-11"]);
    let refusal = shelf.part(&page, None, "# Prices").unwrap_err().to_string();
    assert!(
        refusal.contains("lines 3-6 or lines 9-11") || refusal.contains("lines 3-6, lines 9-11"),
        "{refusal}"
    );
}

/// Scenario: agent-documents: A part that is too long for one answer
#[test]
fn a_long_part_comes_in_pieces() {
    let shelf = Shelf::default();
    let text: String = (1..=9_000).map(|line| format!("Row {line} of the tea list\n")).collect();
    let long = page(&text);
    let (mut asked, mut all, mut answers) = (vec!["lines 1-99999".to_owned()], String::new(), 0);
    while let Some(part) = asked.pop() {
        let given = shelf.part(&long, None, &part).unwrap();
        assert!(given.text.len() <= 60_000);
        all += &given.text;
        asked.extend(given.rest.iter().rev().map(ToString::to_string));
        answers += 1;
    }
    assert_eq!((all == text, answers), (true, 4));
    // One line that is too long is cut, and the answer says so.
    let one = page(&format!("{}\nend\n", "é".repeat(50_000)));
    let given = shelf.part(&one, None, "lines 1-2").unwrap();
    assert!(given.text.len() <= 60_000 && given.note.unwrap().contains("line 1 is cut"));
    assert_eq!(json!(given.rest), json!(["line 2"]));
}

/// Scenario: agent-documents: A large workbook
#[test]
fn a_large_workbook_has_a_small_card() {
    let mut shelf = Shelf::default();
    let row = |row: u32| {
        format!(
            "<row r=\"{row}\"><c r=\"A{row}\"><v>{row}</v></c><c r=\"C{row}\"><f>A{row}*2</f><v>{}</v></c></row>",
            row * 2
        )
    };
    let rows: String = (1..=20_000).map(row).collect();
    let data = format!("<sheetData>{rows}</sheetData>");
    let file = shelf.file("rows.xlsx", workbook(&[("May 2026", &data), ("Empty", "<sheetData/>")]).pack());
    let card = shelf.card(&file, None);
    assert!(card.to_string().len() <= 2_000);
    assert_eq!(card["what"], "Excel");
    assert_eq!(
        parts(&card),
        [
            ("'May 2026'!A1:C20000".to_owned(), "40000 cells, 20000 of them formulas".to_owned()),
            ("Empty!A1".to_owned(), "empty".to_owned()),
        ]
    );
    assert_eq!(shelf.says(&file, "'May 2026'!A2:C3"), "A2: 2 | C2: =A2*2 → 4\nA3: 3 | C3: =A3*2 → 6\n");
    assert_eq!(shelf.says(&file, "'May 2026'!A2"), "A2: 2\n");
    let empty = shelf.part(&file, None, "Empty!A1:B9").unwrap();
    assert!(empty.text.is_empty() && empty.note.unwrap().contains("nothing stands"));
    // All of it comes in some answers, and nothing twice.
    let (mut asked, mut lines) = (vec!["'May 2026'!A1:C20000".to_owned()], 0);
    while let Some(part) = asked.pop() {
        let given = shelf.part(&file, None, &part).unwrap();
        assert!(given.text.len() <= 60_000);
        lines += given.text.lines().count();
        asked.extend(given.rest.iter().rev().map(ToString::to_string));
    }
    assert_eq!(lines, 20_000);
    let refusal = shelf.part(&file, None, "June!A1").unwrap_err().to_string();
    assert!(refusal.contains("May 2026"), "{refusal}");
    let refusal = shelf.part(&file, None, "lines 1-3").unwrap_err().to_string();
    assert!(refusal.contains("cells") && refusal.contains("'May 2026'!"), "{refusal}");

    // Very many sheets with long names do not make the card larger, and it says how many it leaves out.
    let names: Vec<String> = (0..300).map(|sheet| format!("A long name of the sheet {sheet}")).collect();
    let sheets: Vec<(&str, &str)> = names.iter().map(|name| (name.as_str(), "<sheetData/>")).collect();
    let file = shelf.file("many.xlsx", workbook(&sheets).pack());
    let card = shelf.card(&file, None);
    assert!(card.to_string().len() <= 2_000, "{}", card.to_string().len());
    assert_eq!(parts(&card).len() as u64 + card["more"].as_u64().unwrap(), 300);
}

/// A row that has no room in one answer is parted between its cells.
#[test]
fn a_very_wide_row_comes_in_pieces() {
    let mut shelf = Shelf::default();
    let words = "tea ".repeat(500);
    let cells: String = (0..60).map(|_| format!("<c t=\"inlineStr\"><is><t>{words}</t></is></c>")).collect();
    let data = format!("<sheetData><row>{cells}</row><row><c><v>7</v></c></row></sheetData>");
    let file = shelf.file("wide.xlsx", workbook(&[("May", &data)]).pack());
    let (mut asked, mut all) = (vec!["May!A1:XFD9".to_owned()], String::new());
    while let Some(part) = asked.pop() {
        let given = shelf.part(&file, None, &part).unwrap();
        assert!(given.text.len() <= 60_000);
        all += &given.text;
        asked.extend(given.rest.iter().rev().map(ToString::to_string));
    }
    assert_eq!(all.matches(": tea").count(), 60);
    assert!(all.ends_with("A2: 7\n"), "{}", &all[all.len() - 30..]);
}

/// Scenario: agent-documents: A Word file and a presentation in parts
#[test]
fn paragraphs_and_slides_are_named() {
    let mut shelf = Shelf::default();
    let more = "<w:p><w:r><w:t>Buy tea</w:t></w:r></w:p>";
    let word = shelf.file("plan.docx", document(&format!("{PLAN}{more}")).pack());
    let card = shelf.card(&word, None);
    assert_eq!(card["what"], "Word");
    let asked_for = asked(&card);
    assert!(asked_for[0].starts_with("paragraphs 1-"), "{asked_for:?}");
    assert!(asked_for.contains(&"# Weekly plan".to_owned()), "{asked_for:?}");
    let all = shelf.says(&word, &asked_for[0]);
    assert!(all.starts_with("paragraph 1: Weekly plan\n") && all.contains(": Buy tea\n"), "{all}");
    assert!(shelf.says(&word, "# Weekly plan").contains("Buy tea"));
    assert_eq!(shelf.says(&word, "paragraph 1"), "paragraph 1: Weekly plan\n");
    let refusal = shelf.part(&word, None, "paragraph 900").unwrap_err().to_string();
    assert!(refusal.contains("there is no paragraph 900"), "{refusal}");

    let slides =
        [shape("title", &["<a:r><a:t>Tea</a:t></a:r>"]), shape("title", &["<a:r><a:t>Milk</a:t></a:r>"])];
    let show = shelf.file("talk.pptx", presentation(&[&slides[0], &slides[1]]).pack());
    let card = shelf.card(&show, None);
    assert_eq!(parts(&card), [("slide 1".into(), "Milk".into()), ("slide 2".into(), "Tea".into())]);
    assert_eq!(shelf.says(&show, "slides 2-9"), "slide 2, paragraph 1: Tea\n");
    let refusal = shelf.part(&show, None, "slide 3").unwrap_err().to_string();
    assert!(refusal.contains("there is no slide 3") && refusal.contains('2'), "{refusal}");
}

/// Scenario: agent-documents: Words in a page
#[test]
fn words_in_a_page_change() {
    let (mut shelf, page) = (Shelf::default(), page(PRICES));
    let done =
        shelf.changed(&page, &json!([{"old": "Tea 4", "new": "Tea 5"}, {"old": "9 to 5", "new": "9 to 6"}]));
    assert_eq!(
        done.artifact.body,
        Body::Markdown(PRICES.replace("Tea 4", "Tea 5").replace("9 to 5", "9 to 6"))
    );
    assert!(done.files.is_empty());
    assert_eq!(
        json!(done.changes),
        json!([
            {"at": "line 7", "old": "Tea 4", "new": "Tea 5"}, {"at": "line 11", "old": "9 to 5", "new": "9 to 6"},
        ])
    );
    // A cell of a table keeps what it is.
    let table =
        Table { columns: vec!["name".into(), "price".into()], rows: vec![vec![json!("Tea"), json!(4)]] };
    let done = shelf.changed(&artifact(Body::Table(table)), &json!([{"old": "Tea,4", "new": "Tea,5"}]));
    let Body::Table(table) = done.artifact.body else { panic!("a table") };
    assert_eq!(table.rows, [[json!("Tea"), json!(5)]]);
    let refusal = shelf.refused(&artifact(Body::Table(table)), &json!([{"old": "Tea,5", "new": "Tea,5,6"}]));
    assert!(refusal.contains("no table any more"), "{refusal}");
}

/// Scenario: agent-documents: A cell
#[test]
fn a_cell_changes_and_nothing_else() {
    let mut shelf = Shelf::default();
    let old = sales();
    let file = shelf.file("sales.xlsx", old.pack());
    let before = shelf.says(&file, "May!B7");
    let done = shelf.changed(&file, &json!([{"cell": "May!B7", "value": 443}]));
    assert_eq!(shelf.says(&done.artifact, "May!B7"), "B7: 443\n");
    assert_eq!(json!(done.changes[0]), json!({"at": "May!B7", "old": before[4..].trim(), "new": "443"}));
    let [new] = done.files.as_slice() else { panic!("one new file") };
    // The chart, the look and all other parts are the same to the byte.
    let differing = old.differing(&Parts::unpack(&new.bytes));
    // The second sheet counts from this cell, so its kept results go.
    assert_eq!(differing, ["xl/worksheets/sheet1.xml", "xl/worksheets/sheet2.xml", "xl/workbook.xml"]);
    let says = |words: &str| done.notes.iter().filter(|note| note.says.contains(words)).count();
    assert_eq!(says("formulas have no result"), 1, "{:?}", done.notes);
    let Body::File(File { name, bytes: Bytes::Outside { sha256, size }, .. }) = &done.artifact.body else {
        panic!("a file")
    };
    assert_eq!((name.as_str(), sha256, *size), ("sales.xlsx", &new.sha256, new.bytes.len() as u64));
}

/// Scenario: agent-documents: One file of several
#[test]
fn one_file_of_a_folder_changes() {
    let mut shelf = Shelf::default();
    let workbook = sales().pack();
    let map = shelf.folder(&[
        ("index.html", b"<title>Map</title>"),
        ("js/app.js", b"let zoom = 2;\nlet x = 1;\n"),
        ("js/app.css", b"b {}\n"),
        ("data/sales.xlsx", &workbook),
        ("pin.png", b"\x89PNG\r\n\x1a\n\0"),
    ]);
    let card = shelf.card(&map, None);
    assert_eq!(asked(&card), ["data/sales.xlsx", "index.html", "js/app.css", "js/app.js", "pin.png"]);
    assert_eq!(asked(&shelf.card(&map, Some("js/app.js"))), ["lines 1-2"]);
    assert_eq!(shelf.part(&map, Some("js/app.js"), "line 1").unwrap().text, "let zoom = 2;\n");

    let edits = json!([
        {"file": "js/app.js", "old": "zoom = 2", "new": "zoom = 3"},
        {"file": "data/sales.xlsx", "cell": "May!B7", "value": 443},
        {"file": "js/app.js", "old": "zoom = 3", "new": "zoom = 4"},
    ]);
    let done = shelf.changed(&map, &edits);
    let (Body::Folder(old), Body::Folder(new)) = (&map.body, &done.artifact.body) else { panic!("folders") };
    let differing: Vec<&String> = old.keys().filter(|name| old[*name] != new[*name]).collect();
    assert_eq!(
        (differing, new.len(), done.files.len()),
        (
            vec!["data/sales.xlsx", "js/app.js"]
                .into_iter()
                .map(str::to_owned)
                .collect::<Vec<_>>()
                .iter()
                .collect(),
            5,
            2
        )
    );
    assert_eq!(shelf.part(&done.artifact, Some("js/app.js"), "line 1").unwrap().text, "let zoom = 4;\n");
    let at: Vec<_> = done.changes.iter().map(|one| (one.file.as_deref().unwrap(), one.at.as_str())).collect();
    assert_eq!(at, [("js/app.js", "line 1"), ("data/sales.xlsx", "May!B7"), ("js/app.js", "line 1")]);

    let edit = |file: &str| json!([{"file": file, "old": "zoom = 2", "new": "zoom = 3"}]);
    let refusal = shelf.refused(&map, &edit("app.js"));
    assert!(refusal.contains("no file `app.js`") && refusal.contains("js/app.js"), "{refusal}");
    let refusal = shelf.refused(&map, &json!([{"old": "a", "new": "b"}]));
    assert!(refusal.contains("name one of its files") && refusal.contains("index.html"), "{refusal}");
    let refusal = shelf.refused(&map, &edit("pin.png"));
    assert!(refusal.contains("`pin.png`") && refusal.contains("download it"), "{refusal}");
    let refusal = shelf.refused(&page("zoom = 2"), &edit("app.js"));
    assert!(refusal.contains("leave `file` out"), "{refusal}");
}

/// Scenario: agent-documents: Two edits, and one does not fit
#[test]
fn an_edit_that_does_not_fit_is_named() {
    let mut shelf = Shelf::default();
    let refusal = shelf
        .refused(&page(PRICES), &json!([{"old": "Tea 4", "new": "Tea 5"}, {"old": "9  to 5", "new": "x"}]));
    assert!(refusal.contains("edit 2 of 2") && refusal.contains("line 11"), "{refusal}");

    let more = "<w:p><w:r><w:t>Buy tea and milk</w:t></w:r></w:p>";
    let word = document(&format!("{PLAN}{more}")).pack();
    let folder = shelf.folder(&[("a.md", b"one\n"), ("plan.docx", &word)]);
    let edits = json!([
        {"file": "a.md", "old": "one", "new": "two"},
        {"file": "plan.docx", "old": "Buy tea", "new": "Buy oats"},
        {"file": "plan.docx", "old": "Tea and  Milk", "new": "x"},
    ]);
    let refusal = shelf.refused(&folder, &edits);
    assert!(refusal.contains("edit 3 of 3") && refusal.contains("in paragraph"), "{refusal}");
    // One edit alone is named too.
    let file = shelf.file("sales.xlsx", sales().pack());
    let refusal = shelf.refused(&file, &json!([{"cell": "June 9!B7", "value": 1}]));
    assert!(refusal.contains("edit 1 of 1") && refusal.contains("no sheet `June 9`"), "{refusal}");
    let refusal = shelf.refused(&page("a"), &json!([{"cell": "May!B7", "value": 1}]));
    assert!(refusal.contains("edit 1 of 1") && refusal.contains("no workbook"), "{refusal}");
    let refusal = shelf.refused(&page("a"), &json!([{"slide": 2, "old": "a", "new": "b"}]));
    assert!(refusal.contains("no presentation"), "{refusal}");
    assert!(shelf.refused(&page("a"), &json!([])).contains("no edit"));
    let many: Vec<Value> = (0..201).map(|_| json!({"old": "a", "new": "b"})).collect();
    assert!(shelf.refused(&page("a"), &json!(many)).contains("at most 200"));
}

/// Scenario: agent-documents: What cannot be read in parts
#[test]
fn what_cannot_be_read_says_why() {
    let mut shelf = Shelf::default();
    let pdf = shelf.file("terms.pdf", b"%PDF-1.7\n\xff\xfe\0".to_vec());
    let card = shelf.card(&pdf, None);
    assert_eq!(card["what"], "a PDF");
    assert!(card["notes"][0].as_str().unwrap().contains("download it"), "{card}");
    let refusal = shelf.part(&pdf, None, "lines 1-2").unwrap_err().to_string();
    assert!(refusal.contains("`terms.pdf`"), "{refusal}");

    let name = "Workbook".encode_utf16().flat_map(u16::to_le_bytes);
    let old = b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1".iter().copied().chain(name).collect();
    let old = shelf.file("old.xls", old);
    assert!(shelf.card(&old, None)["notes"][0].as_str().unwrap().contains("save it as"));
    let refusal = shelf.change(&old, &json!([{"cell": "May!B7", "value": 1}])).unwrap_err();
    assert!(matches!(refusal, DocumentError::Office(Refusal::Old(..))), "{refusal}");

    // It is good UTF-8, and still no text.
    let binary = shelf.file("data.bin", b"tea\0\x01".to_vec());
    assert!(shelf.refused(&binary, &json!([{"old": "tea", "new": "milk"}])).contains("download it"));

    let mut gone = page("a");
    gone.trashed = true;
    assert_eq!(shelf.change(&gone, &json!([{"old": "a", "new": "b"}])), Err(DocumentError::Trashed));
    let data = artifact(Body::Json(json!({"a": 1})));
    assert_eq!(asked(&shelf.card(&data, None)), ["lines 1-3"]);
    assert!(shelf.refused(&data, &json!([{"old": "1", "new": "2"}])).contains("put it in again as a whole"));
}

/// Scenario: agent-documents: Other bytes than the document names
#[test]
fn bytes_that_are_others_are_not_used() {
    let mut shelf = Shelf::default();
    let file = shelf.file("notes.txt", b"tea 4\n".to_vec());
    let Body::File(File { bytes: Bytes::Outside { sha256, .. }, .. }) = &file.body else { panic!("a file") };
    shelf.0.insert(sha256.clone(), b"tea 5\n".to_vec());
    let refusal = shelf.refused(&file, &json!([{"old": "tea", "new": "milk"}]));
    assert!(refusal.contains("other bytes"), "{refusal}");
    // The size is a claim too.
    let mut other = file.clone();
    if let Body::File(File { bytes: Bytes::Outside { size, .. }, .. }) = &mut other.body {
        *size = 7;
    }
    shelf.keep(b"tea 4\n".to_vec());
    assert!(shelf.refused(&other, &json!([{"old": "tea", "new": "milk"}])).contains("other bytes"));
    shelf.0.clear();
    assert!(shelf.refused(&file, &json!([{"old": "tea", "new": "milk"}])).contains("is not here"));
    // A file that is too large is not even asked for.
    let bytes = Bytes::Outside { sha256: "0".repeat(64), size: 65 * 1024 * 1024 };
    let large = artifact(Body::File(File { name: "a.xlsx".into(), media: String::new(), bytes }));
    let mut brought = 0;
    let card = document_card(&large, None, &mut |_| {
        brought += 1;
        Ok(Vec::new())
    });
    assert!(card.unwrap().notes[0].contains("too large"));
    assert_eq!(brought, 0);
}

/// What stands beside the text of a Word file has no address of its own, so it comes with the last paragraph.
#[test]
fn headers_come_behind_the_last_paragraph() {
    let mut shelf = Shelf::default();
    let word = shelf.file("notes.docx", document_with_notes());
    let card = shelf.card(&word, None);
    assert!(card["notes"][0].as_str().unwrap().contains("behind the last paragraph"), "{card}");
    let last = asked(&card)[0].rsplit('-').next().unwrap().to_owned();
    assert!(shelf.says(&word, &format!("paragraph {last}")).contains("footnotes, paragraph 1: See tea\n"));
    assert!(!shelf.says(&word, "paragraph 1").contains("footnotes"));
}

fn document_with_notes() -> Vec<u8> {
    let kind = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/footnotes";
    let links = format!(
        "<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
         <Relationship Id=\"n1\" Type=\"{kind}\" Target=\"footnotes.xml\"/></Relationships>"
    );
    let note = "<w:footnote w:id=\"1\"><w:p><w:r><w:t>See tea</w:t></w:r></w:p></w:footnote>";
    document(PLAN)
        .with("word/_rels/document.xml.rels", links)
        .with("word/footnotes.xml", story("footnotes", note))
        .pack()
}

#[test]
fn an_empty_page_has_no_parts() {
    let shelf = Shelf::default();
    assert_eq!(shelf.card(&page(""), None), json!({"what": "a page in Markdown"}));
    assert!(shelf.part(&page(""), None, "line 1").is_err());
}

/// Counting must not grow with the square of the headings.
#[test]
fn very_many_headings_take_no_long_time() {
    let text: String = (0..100_000).map(|number| format!("# Tea {number}\n\n")).collect();
    let start = std::time::Instant::now();
    let card = Shelf::default().card(&page(&text), None);
    assert_eq!(parts(&card).len() as u64 + card["more"].as_u64().unwrap(), 100_001);
    assert!(start.elapsed().as_secs() < 10, "{:?}", start.elapsed());
}

/// Scenario: agent-documents: Many files in one change
#[test]
fn a_change_of_many_large_files_is_refused() {
    let file = |size| FileRef { sha256: "0".repeat(64), size };
    let mb = 1024 * 1024;
    let folder = |files: &[(&str, u64)]| {
        artifact(Body::Folder(files.iter().map(|(name, size)| ((*name).into(), file(*size))).collect()))
    };
    let edit = |name: &str| json!({"file": name, "old": "a", "new": "b"});
    let tried = |artifact: &Artifact, names: &[&str]| {
        let edits: Vec<Value> = names.iter().map(|name| edit(name)).collect();
        let edits: Vec<DocumentEdit> = serde_json::from_value(json!(edits)).unwrap();
        let mut brought = 0;
        let refusal = change_document(artifact, &edits, &mut |_| {
            brought += 1;
            Err("not here".into())
        });
        (refusal.unwrap_err().to_string(), brought)
    };
    let three = folder(&[("a.txt", 30 * mb), ("b.txt", 30 * mb), ("c.txt", 30 * mb), ("d.txt", 65 * mb)]);
    // Nothing is brought at all.
    let (refusal, brought) = tried(&three, &["a.txt", "b.txt", "c.txt"]);
    assert!(refusal.contains("make several changes") && refusal.contains("3 files"), "{refusal}");
    assert_eq!(brought, 0);
    // Two of them have room, however many edits each has.
    assert_eq!(tried(&three, &["a.txt", "b.txt", "a.txt", "a.txt"]), ("not here".into(), 1));
    // More changes would not help one that is too large by itself.
    assert!(tried(&three, &["d.txt"]).0.contains("too large (69 MB, and at most 64 MB are opened)"));
}

/// Scenario: agent-documents: Notes on two files
#[test]
fn a_note_names_its_file() {
    let mut shelf = Shelf::default();
    let book = sales().pack();
    let two = shelf.folder(&[("a.xlsx", &book), ("b.xlsx", &book)]);
    let set = |file: &str| json!({"file": file, "cell": "May!B7", "value": 443});
    let done = shelf.changed(&two, &json!([set("a.xlsx"), set("b.xlsx")]));
    let notes = json!(done.notes);
    let of = |file: &str| {
        let all = notes.as_array().unwrap().iter().filter(|note| note["file"] == file);
        all.map(|note| note["says"].as_str().unwrap().to_owned()).collect::<Vec<_>>()
    };
    assert!(of("a.xlsx").iter().any(|note| note.contains("formulas have no result")), "{notes}");
    assert_eq!(of("a.xlsx"), of("b.xlsx"));
    assert_eq!(of("a.xlsx").len() * 2, done.notes.len());
    // One document alone has no file to name.
    let file = shelf.file("a.xlsx", book);
    let done = shelf.changed(&file, &json!([{"cell": "May!B7", "value": 443}]));
    assert!(json!(done.notes)[0].get("file").is_none() && !done.notes.is_empty());
}

/// Scenario: agent-documents: A page in JSON
#[test]
fn data_can_be_read_and_not_changed_in_parts() {
    let shelf = Shelf::default();
    let data = artifact(Body::Json(json!({"tea": 4})));
    assert_eq!(shelf.says(&data, "line 2"), "  \"tea\": 4\n");
    // Also if the words are not there, because no other words would help.
    for old in ["4", "milk"] {
        let refusal = shelf.refused(&data, &json!([{"old": old, "new": "5"}]));
        assert!(refusal.contains("can be read") && refusal.contains("not changed in parts"), "{refusal}");
        assert!(!refusal.contains("download"), "{refusal}");
    }
}

/// Excel wants rows and cells in order. In a sheet without it, a block could miss some, so nothing of it is given.
#[test]
fn a_sheet_out_of_order_is_refused() {
    let mut shelf = Shelf::default();
    let cell = |at: &str| format!("<c r=\"{at}\"><v>1</v></c>");
    for (rows, says) in [
        (format!("<row r=\"1\">{}{}</row>", cell("C1"), cell("A1")), "cells are not in order"),
        (
            format!("<row r=\"2\">{}</row><row r=\"1\">{}</row>", cell("A2"), cell("A1")),
            "rows are not in order",
        ),
        (format!("<row r=\"1\">{}{}</row>", cell("A1"), cell("A1")), "cells are not in order"),
    ] {
        let book = workbook(&[("May", &format!("<sheetData>{rows}</sheetData>"))]).pack();
        let file = shelf.file("odd.xlsx", book);
        let refusal = shelf.part(&file, None, "May!A1:C9").unwrap_err().to_string();
        assert!(refusal.contains(says), "{refusal}");
        assert!(shelf.card(&file, None)["notes"][0].as_str().unwrap().contains(says));
    }
}
