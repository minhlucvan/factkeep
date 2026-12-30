//! Files that other programs made, with invented words. A file from Excel itself is not among them: none was at hand.

mod files;

use factkeep_office::{Edit, Suggestion, Value, change, read};
use files::{lines, set, words};

/// Changes the file and gives the lines that differ afterwards, as they are now.
fn changed(old: &[u8], edits: &[Edit]) -> Vec<String> {
    let new = change(old, edits).expect("a change").bytes;
    let before = lines(old);
    lines(&new).into_iter().filter(|line| !before.contains(line)).collect()
}

/// openpyxl 3.1.5: a chart, merged cells, dates, words in the shared list and formulas without results.
#[test]
fn a_workbook_by_openpyxl() {
    let old = include_bytes!("files/by-openpyxl.xlsx");
    let text = lines(old);
    for line in [
        "May!C2: 2026-05-02",
        "May!B9: =SUM(B2:B7) → not calculated",
        "'Year''s sum'!A1: =May!B9*2 → not calculated",
    ] {
        assert!(text.contains(&line.to_owned()), "{text:#?}");
    }
    assert_eq!(changed(old, &[set("May", "B7", Value::Number(443.0))]), ["May!B7: 443"]);
}

/// `XlsxWriter` 3.2.9: bold words, dates, a kept result, a formula that fills six cells, and a table.
#[test]
fn a_workbook_by_xlsxwriter() {
    let old = include_bytes!("files/by-xlsxwriter.xlsx");
    assert!(lines(old).contains(&"May!B9: =SUM(B2:B7) → 210".to_owned()));
    let new = changed(old, &[set("May", "B7", Value::Number(443.0))]);
    assert!(
        new.contains(&"May!B7: 443".to_owned())
            && new.contains(&"May!B9: =SUM(B2:B7) → not calculated".to_owned())
    );
    for (cell, why) in [("E3", "array formula"), ("G1", "table")] {
        let refusal = change(old, &[set("May", cell, Value::Number(1.0))]).unwrap_err().to_string();
        assert!(refusal.contains(why), "{refusal}");
    }
}

/// python-docx 1.2.0, whose empty document was once saved by Word for Mac: styles, a table, a header, words in two runs.
/// And the program `textutil` of macOS.
#[test]
fn documents_by_python_docx_and_textutil() {
    for (old, line) in [
        (&include_bytes!("files/by-python-docx.docx")[..], "paragraph 2: Order 55 boxes of milk."),
        (include_bytes!("files/by-textutil.docx"), "paragraph 2: Order 55 boxes of milk & tea."),
    ] {
        assert_eq!(lines(old)[0], "paragraph 1: Weekly plan");
        let suggest = Suggestion { author: "buyer".into(), date: "2026-12-27T09:30:00Z".into() };
        let suggested =
            Edit::Words { old: "40 boxes".into(), new: "55 boxes".into(), suggest: Some(suggest) };
        assert_eq!(changed(old, &[words("40 boxes", "55 boxes")]), [line]);
        assert_eq!(changed(old, &[suggested]), [line]);
    }
}

/// python-pptx 1.0.2, whose empty deck was once saved by PowerPoint for Mac: eleven layouts, two slides, notes.
#[test]
fn slides_by_python_pptx() {
    let old = include_bytes!("files/by-python-pptx.pptx");
    let edit = Edit::SlideWords { slide: 1, old: "40 boxes".into(), new: "55 boxes".into() };
    assert_eq!(changed(old, &[edit]), ["slide 1, paragraph 2: We need 55 boxes"]);
    assert_eq!(read(old).unwrap().card.slides.len(), 2);
}
