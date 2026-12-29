//! How much one file may take, and who waits for whom.

mod files;

use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use factkeep_office::{Kind, Refusal, Value, card, change, read};
use files::{Parts, document, presentation, sales, set, shape, words, workbook};

const LARGE: usize = 60_000;

fn too_large(parts: &Parts) {
    let bytes = parts.pack();
    let start = Instant::now();
    let refusal = read(&bytes).map(drop).unwrap_err();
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
    // 220 kB that would become 5 GB.
    too_large(&shared(100_000, 50_000));
    assert_eq!(read(&shared(1_000, 5_000).pack()).unwrap().text.len(), 5_000);
}

/// Scenario: office-files: A small file that needs much memory
#[test]
fn many_small_things_are_refused_in_every_kind_of_file() {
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
    let bytes = large(LARGE * 5).pack();
    let all: Vec<_> = thread::scope(|scope| {
        let edit = |value: f64| {
            let edits = [set("May", "A1", Value::Number(value))];
            change(&bytes, &edits).unwrap().places[0].after.clone().unwrap().to_string()
        };
        let working: Vec<_> = (0..4).map(|value| scope.spawn(move || edit(f64::from(value)))).collect();
        working.into_iter().map(|one| one.join().unwrap()).collect()
    });
    assert_eq!(all, ["0", "1", "2", "3"]);
}

/// Scenario: office-files: A small file beside a large one
#[test]
fn a_small_file_does_not_wait_for_a_large_one() {
    let bytes = large(LARGE * 5).pack();
    let (done, wait) = mpsc::channel();
    thread::scope(|scope| {
        scope.spawn(|| {
            for _ in 0..5 {
                read(&bytes).unwrap();
            }
            done.send(()).unwrap();
        });
        let mut small = 0;
        while wait.try_recv().is_err() {
            assert_eq!(card(&sales().pack()).kind, Some(Kind::Excel));
            small += 1;
        }
        assert!(small > 20, "only {small} small files were read meanwhile");
    });
}

#[test]
fn an_ordinary_large_file_still_works() {
    let row = "<w:p><w:r><w:t>Order tea and milk for the week, and call the shop.</w:t></w:r></w:p>";
    let parts = document(&format!("<w:p><w:r><w:t>40 boxes</w:t></w:r></w:p>{}", row.repeat(50_000)));
    let done = change(&parts.pack(), &[words("40 boxes", "55 boxes")]).unwrap();
    assert_eq!(done.places[0].after.as_ref().unwrap().to_string(), "55 boxes");
}
