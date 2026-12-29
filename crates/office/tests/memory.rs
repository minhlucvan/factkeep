//! How much one file may take, and who waits for whom.

mod files;

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use factkeep_office::{Kind, Refusal, Value, card, change, read};
use files::{Parts, document, presentation, sales, set, shape, words, workbook};

/// Enough cells to need the turn of a large file.
const LARGE: usize = 180_000;

/// The tests of this program share one turn for large files, and would send each other away on a slow computer.
static ALONE: Mutex<()> = Mutex::new(());

fn alone() -> MutexGuard<'static, ()> {
    ALONE.lock().unwrap_or_else(PoisonError::into_inner)
}

fn too_large(parts: &Parts) {
    let bytes = parts.pack();
    let start = Instant::now();
    let refusal = read(&bytes).map(drop).expect_err("it must be refused");
    assert!(matches!(refusal, Refusal::TooLarge(_)), "{refusal}");
    assert!(refusal.to_string().contains("stored and downloaded whole"), "{refusal}");
    let card = card(&bytes);
    assert!(card.kind.is_some());
    assert_eq!(card.unreadable, Some(refusal));
    assert!(start.elapsed() < Duration::from_secs(30), "it took {:?}", start.elapsed());
}

/// A workbook in which every cell takes the same long words from the list that they share.
fn shared(words: usize, cells: usize) -> Parts {
    let row = |row: usize| format!("<row r=\"{row}\">{}</row>", "<c t=\"s\"><v>0</v></c>".repeat(1000));
    let rows: String = (1..=cells / 1000).map(row).collect();
    workbook(&[("May", &format!("<sheetData>{rows}</sheetData>"))]).replaced(
        "xl/sharedStrings.xml",
        "<si><t>Tea</t></si>",
        &format!("<si><t>{}</t></si>", "tea ".repeat(words / 4)),
    )
}

/// Scenario: office-files: A small file that needs much memory
#[test]
fn words_that_many_cells_share_count_for_each_cell() {
    let _alone = alone();
    // 220 kB that would become 5 GB.
    too_large(&shared(100_000, 50_000));
    assert_eq!(read(&shared(1_000, 5_000).pack()).unwrap().text.len(), 5_000);
}

/// Scenario: office-files: A small file that needs much memory
#[test]
fn many_small_things_are_refused_in_every_kind_of_file() {
    let _alone = alone();
    const MANY: usize = 2_000_000;
    too_large(&workbook(&[("May", "")]).replaced(
        "xl/sharedStrings.xml",
        "<si><t>Tea</t></si>",
        &"<si/>".repeat(2 * MANY),
    ));
    too_large(&document(&"<w:p/>".repeat(MANY)));
    too_large(&document(&format!("<w:p><w:r>{}</w:r></w:p>", "<w:tab/>".repeat(MANY))));
    too_large(&presentation(&[&shape("", &["<a:br/>".repeat(MANY).as_str()])]));
    too_large(&presentation(&[&"<a:p/>".repeat(MANY)]));
}

/// Scenario: office-files: A small file that needs much memory
#[test]
fn a_sheet_that_is_there_twice_is_refused() {
    let _alone = alone();
    let twice = workbook(&[("May", "<sheetData/>"), ("June", "<sheetData/>")]).replaced(
        "xl/_rels/workbook.xml.rels",
        "worksheets/sheet2.xml",
        "worksheets/sheet1.xml",
    );
    assert!(files::refusal(read(&twice.pack()).map(drop)).contains("two sheets"));
}

/// Many cells, so that the file has to wait for its turn.
fn large(cells: usize) -> Parts {
    let row = |row: usize| {
        let cells: String = (0..10).map(|cell| format!("<c><v>{}</v></c>", row * 10 + cell)).collect();
        format!("<row r=\"{row}\">{cells}</row>")
    };
    let rows: String = (1..=cells / 10).map(row).collect();
    workbook(&[("May", &format!("<sheetData>{rows}</sheetData>"))])
}

/// Scenario: office-files: Two large files
#[test]
fn large_files_are_read_one_after_the_other() {
    let _alone = alone();
    let bytes = large(LARGE).pack();
    let all: Vec<_> = thread::scope(|scope| {
        let edit = |value: f64| {
            let edits = [set("May", "A1", Value::Number(value))];
            change(&bytes, &edits).unwrap().places[0].after.clone().unwrap().to_string()
        };
        let working: Vec<_> = (0..2).map(|value| scope.spawn(move || edit(f64::from(value)))).collect();
        working.into_iter().map(|one| one.join().unwrap()).collect()
    });
    assert_eq!(all, ["0", "1"]);
}

/// Scenario: office-files: A small file beside a large one
#[test]
fn a_small_file_does_not_wait_for_a_large_one() {
    let _alone = alone();
    let bytes = large(LARGE).pack();
    thread::scope(|scope| {
        let large = scope.spawn(|| {
            for _ in 0..5 {
                read(&bytes).unwrap();
            }
        });
        let mut small = 0;
        while !large.is_finished() {
            assert_eq!(card(&sales().pack()).kind, Some(Kind::Excel));
            small += 1;
        }
        assert!(small > 20, "only {small} small files were read meanwhile");
    });
}

#[test]
fn an_ordinary_large_file_still_works() {
    let _alone = alone();
    let row = "<w:p><w:r><w:t>Order tea and milk for the week, and call the shop.</w:t></w:r></w:p>";
    let parts = document(&format!("<w:p><w:r><w:t>40 boxes</w:t></w:r></w:p>{}", row.repeat(50_000)));
    let done = change(&parts.pack(), &[words("40 boxes", "55 boxes")]).unwrap();
    assert_eq!(done.places[0].after.as_ref().unwrap().to_string(), "55 boxes");
}

/// How long reading takes where nothing but the number of things is large.
fn soon(what: &str, parts: &Parts) -> Result<usize, Refusal> {
    let bytes = parts.pack();
    let start = Instant::now();
    let read = read(&bytes).map(|reading| reading.card.sheets.len() + reading.text.len());
    println!("{what}: {:?}", start.elapsed());
    // A build for tests is some ten times slower.
    let most = if cfg!(debug_assertions) { 8 } else { 2 };
    assert!(start.elapsed() < Duration::from_secs(most), "{what} took {:?}", start.elapsed());
    read
}

/// Scenario: office-files: A small file with very many things
#[test]
fn many_things_take_no_long_time() {
    let _alone = alone();
    const MANY: usize = 100_000;
    let many = |one: &dyn Fn(usize) -> String| (0..MANY).map(one).collect::<String>();
    let link = |kind: &str, target: &str| {
        many(&|n| {
            format!(
                "<Relationship Id=\"m{n}\" Type=\"/{kind}\" Target=\"{}\"/>",
                target.replace('#', &n.to_string())
            )
        }) + "</Relationships>"
    };
    let list = "xl/_rels/workbook.xml.rels";
    let sheets = |id: &dyn Fn(usize) -> String| {
        many(&|n| format!("<sheet name=\"s{n}\" r:id=\"{}\"/>", id(n))) + "</sheets>"
    };

    let one_link = workbook(&[]).replaced("xl/workbook.xml", "</sheets>", &sheets(&|_| "s1".into()));
    assert_eq!(soon("sheets", &one_link), Ok(MANY));
    // Each has a link and a part of its own, and the parts are not there.
    let own_links = workbook(&[])
        .replaced("xl/workbook.xml", "</sheets>", &sheets(&|n| format!("m{n}")))
        .replaced(list, "</Relationships>", &link("worksheet", "worksheets/s#.xml"));
    soon("sheets with links", &own_links).unwrap_err();
    let names = many(&|n| format!("<definedName name=\"n{n}\">May!$B$7</definedName>")) + "</definedNames>";
    soon("names", &workbook(&[]).replaced("xl/workbook.xml", "</definedNames>", &names)).unwrap();

    let slide = shape("", &["<a:r><a:t>a</a:t></a:r>"]);
    let show = many(&|n| format!("<p:sldId r:id=\"m{n}\"/>")) + "</p:sldIdLst>";
    let slides = presentation(&[&slide]).replaced("ppt/presentation.xml", "</p:sldIdLst>", &show).replaced(
        "ppt/_rels/presentation.xml.rels",
        "</Relationships>",
        &link("slide", "slides/s#.xml"),
    );
    soon("slides", &slides).unwrap_err();

    let plan = "<w:p><w:r><w:t>a</w:t></w:r></w:p>";
    let headers = document(plan).with("word/h.xml", files::story("hdr", plan)).replaced(
        "word/_rels/document.xml.rels",
        "</Relationships>",
        &link("header", "h.xml"),
    );
    assert_eq!(soon("headers", &headers), Ok(2));
    let mark = |kind: &str| format!("<w:r><w:fldChar w:fldCharType=\"{kind}\"/></w:r>");
    let open = [mark("begin"), mark("separate")].concat().repeat(MANY / 4);
    let words = "<w:r><w:t>a</w:t></w:r>".repeat(3 * MANY);
    let fields = format!("<w:p>{open}{words}{}</w:p>", mark("end").repeat(MANY / 4));
    assert_eq!(soon("fields", &document(&fields)), Ok(1));
}

/// Many slides and sheets that are really there.
#[test]
fn many_parts_take_no_long_time() {
    let _alone = alone();
    let sheets: Vec<String> = (0..4_000).map(|n| format!("s{n}")).collect();
    let sheets: Vec<(&str, &str)> = sheets.iter().map(|name| (name.as_str(), "<sheetData/>")).collect();
    assert_eq!(soon("sheets", &workbook(&sheets)), Ok(4_000));
    let slide = shape("", &["<a:r><a:t>a</a:t></a:r>"]);
    assert_eq!(soon("slides", &presentation(&vec![slide.as_str(); 4_000])), Ok(4_000));
}

/// Scenario: office-files: Too many edits at once
#[test]
fn very_many_edits_are_refused() {
    let _alone = alone();
    let edits: Vec<_> = (0..201).map(|n| set("May", &format!("C{}", n + 1), Value::Number(1.0))).collect();
    let bytes = sales().pack();
    assert!(files::refusal(change(&bytes, &edits).map(drop)).contains("at most 200"));
    change(&bytes, &edits[..200]).unwrap();
}

#[test]
fn a_refusal_names_only_some_sheets() {
    let _alone = alone();
    let names: Vec<String> = (0..500).map(|n| format!("sheet{n}")).collect();
    let sheets: Vec<(&str, &str)> = names.iter().map(|name| (name.as_str(), "<sheetData/>")).collect();
    let refusal = files::refused(&workbook(&sheets), &[set("May", "A1", Value::Number(1.0))]);
    assert!(refusal.ends_with("sheet18, sheet19 and 480 others"), "{refusal}");
}
