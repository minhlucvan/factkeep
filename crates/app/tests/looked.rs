//! What a person sees of a file, and by which words a search finds it.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

#[path = "../../office/tests/files/mod.rs"]
mod files;
mod shelf;

use factkeep_app::{DocumentError, FileLine, LookAsk, look_at_file, words_of_files};
use factkeep_contract::{Artifact, Body, Bytes, File, FileLook};
use files::{MAY, document, links, presentation, sales, shape, story, workbook};
use serde_json::{Value, json};
use shelf::{Shelf, artifact, page};

fn look(
    shelf: &Shelf,
    now: &Artifact,
    old: Option<&Artifact>,
    ask: LookAsk<'_>,
) -> Result<FileLook, DocumentError> {
    look_at_file(now, old, ask, &mut |bytes| shelf.bring(bytes))
}

fn seen(shelf: &Shelf, now: &Artifact, old: Option<&Artifact>) -> Value {
    json!(look(shelf, now, old, LookAsk::default()).unwrap())
}

/// Each place with what stands and stood there, and what became of it. Only those that changed, if `only` says so.
fn told(look: &Value, list: &str, only: bool) -> Vec<String> {
    let word = |one: &Value, name: &str| one[name].as_str().unwrap_or("-").to_owned();
    let all = look[list].as_array().unwrap().iter().filter(|one| !only || one.get("change").is_some());
    all.map(|one| ["at", "change", "was", "shows"].map(|name| word(one, name)).join(" ")).collect()
}

fn left_out(look: &Value) -> Vec<(&str, Option<u64>)> {
    let one = |one: &'_ Value| one["count"].as_u64();
    look["not_shown"].as_array().unwrap().iter().map(|it| (it["what"].as_str().unwrap(), one(it))).collect()
}

fn lines(shelf: &Shelf, artifact: &Artifact) -> Vec<FileLine> {
    words_of_files(artifact, &mut |bytes| shelf.bring(bytes)).unwrap()
}

/// Scenario: file-views: Hidden, or never calculated
/// Scenario: file-views: A chart and a comment
#[test]
fn a_hidden_sheet_a_formula_and_a_comment_are_named() {
    let mut shelf = Shelf::default();
    let bare = "<sheetData><row r=\"1\"><c r=\"A1\"><f>1+1</f></c><c r=\"B1\"><f>2+2</f><v>4</v></c></row></sheetData>";
    let file = workbook(&[("-Secret prices", bare), ("May", MAY)])
        .with("xl/comments1.xml", "<comments>Ask Bo</comments>")
        .with("xl/charts/chart1.xml", "<c/>")
        .with("xl/charts/style1.xml", "<c/>")
        .with("xl/media/image1.png", b"\x89PNG\r\n\x1a\n\0".to_vec())
        .with("xl/vbaProject.bin", b"\0invented".to_vec());
    let file = shelf.file("may.xlsm", file.pack());
    let all = seen(&shelf, &file, None);
    // The first sheet is hidden, so the second one opens. The first is still there, and says so.
    assert_eq!((&all["sheet"], &all["sheets"][0]["name"]), (&json!("May"), &json!("Secret prices")));
    assert_eq!((&all["sheets"][0]["hidden"], all["sheets"][1].get("hidden")), (&json!(true), None));
    let known = left_out(&all);
    for one in
        [("comment", None), ("chart", Some(1)), ("picture", Some(1)), ("macro", None), ("no_result", Some(1))]
    {
        assert!(known.contains(&one), "{one:?} is not in {known:?}");
    }
    let ask = LookAsk { sheet: Some("Secret prices"), ..LookAsk::default() };
    let hidden = json!(look(&shelf, &file, None, ask).unwrap());
    assert_eq!(
        hidden["cells"],
        json!([
        {"at": "A1", "row": 1, "column": 1, "formula": "1+1"},
        {"at": "B1", "row": 1, "column": 2, "shows": "4", "is_value": true, "formula": "2+2"}])
    );
}

/// Scenario: file-views: Tracked changes
#[test]
fn words_that_a_tracked_change_took_out_are_named() {
    let mut shelf = Shelf::default();
    let clean = document("<w:p><w:r><w:t>Four boxes</w:t></w:r></w:p>");
    let clean = shelf.file("a.docx", clean.pack());
    assert!(left_out(&seen(&shelf, &clean, None)).iter().all(|(what, _)| *what != "tracked_change"));
    let body = "<w:p><w:r><w:t xml:space=\"preserve\">Four </w:t></w:r><w:del w:id=\"1\"><w:r><w:delText>hundred </w:delText></w:r></w:del>\
        <w:r><w:t>boxes</w:t></w:r></w:p>";
    let tracked = shelf.file("a.docx", document(body).pack());
    let all = seen(&shelf, &tracked, None);
    assert_eq!(all["paragraphs"][0]["shows"], "Four boxes");
    assert!(left_out(&all).contains(&("tracked_change", None)), "{all}");
}

/// Scenario: file-views: Word
#[test]
fn a_table_keeps_its_rows_and_columns() {
    let mut shelf = Shelf::default();
    let words = |words: &str| format!("<w:p><w:r><w:t>{words}</w:t></w:r></w:p>");
    let cell = |inner: &str| format!("<w:tc>{inner}</w:tc>");
    let wide = format!("<w:tc><w:tcPr><w:gridSpan w:val=\"2\"/></w:tcPr>{}</w:tc>", words("Wide"));
    let inner = format!("<w:tbl><w:tr>{}{}</w:tr></w:tbl>", cell(&words("x")), cell(&words("y")));
    let body = format!(
        "{}<w:tbl><w:tr>{wide}{}</w:tr><w:tr>{}{}</w:tr></w:tbl>{}<w:tbl><w:tr>{}</w:tr></w:tbl>",
        words("Before"),
        cell(&words("Third")),
        cell("<w:p/>"),
        cell(&(inner + &words("Beside"))),
        words("After"),
        cell(&words("Other")),
    );
    let file = shelf.file("a.docx", document(&body).pack());
    let all = seen(&shelf, &file, None);
    let place = |one: &Value| {
        let at = &one["table"];
        (
            one["shows"].as_str().unwrap().to_owned(),
            [&at["number"], &at["row"], &at["column"]].map(Value::as_u64),
        )
    };
    let places: Vec<_> = all["paragraphs"].as_array().unwrap().iter().map(place).collect();
    let at = |number, row, column| [Some(number), Some(row), Some(column)];
    let expected = [
        ("Before", [None; 3]),
        ("Wide", at(1, 1, 1)),
        ("Third", at(1, 1, 3)),
        ("x", at(1, 2, 2)),
        ("y", at(1, 2, 2)),
        ("Beside", at(1, 2, 2)),
        ("After", [None; 3]),
        ("Other", at(2, 1, 1)),
    ];
    assert_eq!(places, expected.map(|(words, at)| (words.to_owned(), at)));
}

/// Scenario: file-views: One cell
#[test]
fn a_changed_cell_is_told_from_one_that_only_follows() {
    let mut shelf = Shelf::default();
    let old = shelf.file("may.xlsx", sales().pack());
    let sheet = "xl/worksheets/sheet1.xml";
    let new = sales()
        .replaced(sheet, "<v>440</v></c>", "<v>443</v></c><c r=\"C7\"><v>9</v></c>")
        .replaced(sheet, "<v>1200</v>", "<v>1203</v>")
        .replaced(sheet, "<c r=\"A6\" t=\"s\"><v>2</v></c>", "");
    let new = shelf.file("may.xlsx", new.pack());
    let all = seen(&shelf, &new, Some(&old));
    assert_eq!(
        told(&all, "cells", true),
        ["A6 gone Green tea -", "B7 changed 440 443", "C7 new - 9", "B12 follows 1200 1203"]
    );
    assert_eq!((&all["sheets"][0]["changed"], all["sheets"][1].get("changed")), (&json!(3), None));
    // The same bytes have no mark, and nobody asked for one without an older version.
    assert_eq!(told(&seen(&shelf, &new, Some(&new)), "cells", true), Vec::<String>::new());
    assert_eq!(told(&seen(&shelf, &new, None), "cells", true), Vec::<String>::new());

    // A sheet that is gone can still be looked at.
    let one = shelf.file("may.xlsx", workbook(&[("May", MAY)]).pack());
    let all = seen(&shelf, &one, Some(&old));
    assert_eq!((&all["sheets"][1]["name"], &all["sheets"][1]["gone"]), (&json!("Year"), &json!(true)));
    let ask = LookAsk { sheet: Some("Year"), ..LookAsk::default() };
    let gone = json!(look(&shelf, &one, Some(&old), ask).unwrap());
    assert_eq!(told(&gone, "cells", false), ["A1 gone Sum 1200 -"]);
}

/// Scenario: file-views: Something without a mark
/// Scenario: file-views: Only saved anew
/// Scenario: file-views: Something that nobody knows
#[test]
fn what_changed_without_a_mark_is_named() {
    let mut shelf = Shelf::default();
    let old = shelf.file("may.xlsx", sales().pack());
    let mut named = |new: files::Parts| {
        let new = shelf.file("may.xlsx", new.pack());
        seen(&shelf, &new, Some(&old)).get("unseen_changes").cloned()
    };
    let chart = "xl/charts/chart1.xml";
    assert_eq!(
        named(sales().replaced(chart, "440", "a pie")),
        Some(json!([{"what": "chart", "change": "changed", "count": 1}]))
    );
    assert_eq!(
        named(sales().replaced("customXml/item1.xml", "nobody", "no one")),
        Some(json!([{"what": "other", "change": "changed"}]))
    );
    assert_eq!(named(sales().with("docProps/app.xml", "<p>saved again</p>")), Some(json!([])));
    assert_eq!(named(sales()), Some(json!([])));
    // Nobody asked, so nothing was compared.
    let new = shelf.file("may.xlsx", sales().replaced(chart, "440", "a pie").pack());
    assert_eq!(seen(&shelf, &new, None).get("unseen_changes"), None);
}

#[test]
fn a_paragraph_that_is_gone_stands_where_it_stood() {
    let mut shelf = Shelf::default();
    let mut plan = |all: &[&str]| {
        let body: String =
            all.iter().map(|words| format!("<w:p><w:r><w:t>{words}</w:t></w:r></w:p>")).collect();
        shelf.file("a.docx", document(&body).pack())
    };
    let old = plan(&["Buy green tea now", "Call Bo", "Count all boxes", "The end"]);
    let new = plan(&["Buy green tea today", "Count all boxes", "Pay the bill"]);
    let all = seen(&shelf, &new, Some(&old));
    assert_eq!(
        told(&all, "paragraphs", false),
        [
            "paragraph 1 changed Buy green tea now Buy green tea today",
            "paragraph 2 gone Call Bo -",
            "paragraph 2 - - Count all boxes",
            "paragraph 3 new - Pay the bill",
            "paragraph 4 gone The end -",
        ]
    );
}

/// Scenario: file-views: Nothing to compare with
#[test]
fn what_cannot_be_compared_says_so() {
    let mut shelf = Shelf::default();
    let book = shelf.file("a.xlsx", sales().pack());
    let plan = shelf.file("a.docx", document("<w:p><w:r><w:t>Plan</w:t></w:r></w:p>").pack());
    let broken = shelf.file("a.xlsx", b"no workbook".to_vec());
    for (old, why) in [(&page("Plan"), "new"), (&plan, "other_kind"), (&broken, "old_unopened")] {
        let all = seen(&shelf, &book, Some(old));
        assert_eq!((&all["not_compared"], &all["sheet"]), (&json!(why), &json!("May")), "{all}");
        assert_eq!(told(&all, "cells", true), Vec::<String>::new());
        assert_eq!(all.get("unseen_changes"), None, "{all}");
    }
}

/// Scenario: file-views: Too large, locked or damaged
#[test]
fn a_file_that_is_too_large_is_not_even_fetched() {
    let bytes = Bytes::Outside { sha256: "0f".repeat(32), size: 64_000_001 };
    let large = |name: &str| {
        artifact(Body::File(File { name: name.into(), media: String::new(), bytes: bytes.clone() }))
    };
    let never = &mut |_: &Bytes| -> Result<Vec<u8>, String> { panic!("somebody fetched it") };
    let all = json!(look_at_file(&large("a.xlsx"), None, LookAsk::default(), never).unwrap());
    assert_eq!((&all["unopened"]["why"], &all["search"]), (&json!("too_large"), &json!("nothing")), "{all}");
    let all = json!(look_at_file(&large("a.pdf"), None, LookAsk::default(), never).unwrap());
    assert_eq!((&all["kind"], all.get("unopened")), (&json!("pdf"), None));
    // A file that is away is no fault of the file.
    let away = look(
        &Shelf::default(),
        &artifact(Body::File(File {
            name: "a.xlsx".into(),
            media: String::new(),
            bytes: Bytes::Outside { sha256: "0f".repeat(32), size: 9 },
        })),
        None,
        LookAsk::default(),
    );
    assert!(matches!(away, Err(DocumentError::Bytes(_))), "{away:?}");
}

#[test]
fn a_long_sheet_comes_in_parts_that_miss_nothing() {
    let mut shelf = Shelf::default();
    let row = |row: u32| {
        format!("<row r=\"{row}\"><c r=\"A{row}\"><v>{row}</v></c><c r=\"B{row}\"><v>1</v></c></row>")
    };
    let data: String = (1..=6_000).map(row).collect();
    let file =
        shelf.file("long.xlsx", workbook(&[("May", &format!("<sheetData>{data}</sheetData>"))]).pack());
    let (mut from, mut all, mut answers) = (Some(0), Vec::new(), 0);
    while let Some(first) = from {
        let part = look(&shelf, &file, None, LookAsk { from: first, ..LookAsk::default() }).unwrap();
        assert_eq!(part.from, first);
        all.extend(part.cells.into_iter().map(|cell| cell.at));
        from = part.next;
        answers += 1;
    }
    let expected: Vec<String> = (1..=6_000).flat_map(|row| [format!("A{row}"), format!("B{row}")]).collect();
    assert_eq!((all == expected, answers), (true, 3));
    // A place that a search gave opens there.
    let there = look(&shelf, &file, None, LookAsk { at: Some("May!A5900"), ..LookAsk::default() }).unwrap();
    assert_eq!((there.from, there.cells[0].at.as_str()), (11_798, "A5900"));
    look(&shelf, &file, None, LookAsk { at: Some("May!C1"), ..LookAsk::default() }).unwrap_err();
    // One cell that is very long is cut, and says so.
    let long = format!(
        "<sheetData><row r=\"1\"><c r=\"A1\" t=\"inlineStr\"><is><t>{}</t></is></c></row></sheetData>",
        "é".repeat(30_000)
    );
    let file = shelf.file("long.xlsx", workbook(&[("May", &long)]).pack());
    let one = look(&shelf, &file, None, LookAsk::default()).unwrap().cells.remove(0);
    assert!(one.cut && one.shows.unwrap().chars().count() <= 20_001);
}

/// Scenario: file-views: Words in a file
/// Scenario: file-views: Words that nobody can find
#[test]
fn a_search_gets_rows_paragraphs_and_lines() {
    let mut shelf = Shelf::default();
    let slides = presentation(&[&shape("title", &["<a:r><a:t>Milk plan</a:t></a:r>"])]).pack();
    let folder = shelf.folder(&[
        ("a.xlsx", &sales().pack()),
        ("b.pptx", &slides),
        ("broken.docx", b"no document"),
        ("c.txt", b"one\n\nthree\n"),
        ("d.js", b"const four = 4"),
        ("e.pdf", b"%PDF-1.7 five"),
    ]);
    let all: Vec<String> = lines(&shelf, &folder)
        .iter()
        .map(|line| format!("{} {}: {}", line.file.as_deref().unwrap(), line.at, line.says))
        .collect();
    for line in [
        "a.xlsx May!A1: Tea | Sold",
        "a.xlsx May!A12: Total | 1200",
        "a.xlsx Year!A1: Sum 1200",
        "b.pptx slide 1, paragraph 1: Milk plan",
        "c.txt line 1: one",
        "c.txt line 3: three",
    ] {
        assert!(all.contains(&line.to_owned()), "{line} is not in {all:#?}");
    }
    assert!(all.iter().all(|line| !line.contains("four") && !line.contains("five")), "{all:#?}");
    // What a search leaves out is said.
    let many = shelf.file("many.txt", "tea and milk\n".repeat(100_000).into_bytes());
    assert_eq!(seen(&shelf, &many, None)["search"], "beginning");
    assert!(lines(&shelf, &many).iter().map(|line| line.says.len()).sum::<usize>() <= 1_000_000);
    // One that is away is looked for again later.
    let words = words_of_files(&many, &mut |_| Err("away".into()));
    assert!(matches!(words, Err(DocumentError::Bytes(_))));
    // Notes at the foot of a page are read, so they are found too.
    let notes = document("<w:p><w:r><w:t>Plan</w:t></w:r></w:p>")
        .with(
            "word/_rels/document.xml.rels",
            links(&[("r1", "styles", "styles.xml"), ("r2", "footnotes", "footnotes.xml")]),
        )
        .with(
            "word/footnotes.xml",
            story("footnotes", "<w:footnote w:id=\"1\"><w:p><w:r><w:t>See Bo</w:t></w:r></w:p></w:footnote>"),
        );
    let notes = shelf.file("n.docx", notes.pack());
    assert_eq!(lines(&shelf, &notes)[1].at, "footnotes, paragraph 1");
    assert_eq!(seen(&shelf, &notes, None)["paragraphs"][1]["area"], "footnotes");
}
