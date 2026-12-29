//! Reading and changing workbooks.

mod files;

use factkeep_office::{Content, Edit, Value, card, change};
use files::{Parts, changed, lines, links, refused, sales, set, workbook};

const SHEET: &str = "xl/worksheets/sheet1.xml";

/// Scenario: office-files: The card of a workbook
#[test]
fn a_card_names_the_sheets() {
    let card = card(&sales().pack());
    let sheets: Vec<_> =
        card.sheets.iter().map(|sheet| (&*sheet.name, sheet.hidden, sheet.filled, sheet.formulas)).collect();
    assert_eq!(sheets, [("May", false, 8, 1), ("Year", true, 1, 1)]);
    assert_eq!((card.kind.unwrap().to_string(), card.pieces), ("Excel".into(), 9));
    assert_eq!((card.macros, card.signed, card.unreadable), (false, false, None));
}

/// Scenario: office-files: A part is not read
#[test]
fn a_card_names_what_was_not_read() {
    let not_read = card(&sales().pack()).not_read;
    assert_eq!(not_read, ["customXml/item1.xml", "xl/drawings/drawing1.xml", "xl/charts/chart1.xml"]);
}

/// Scenario: office-files: Macros, outside links and a signature are marked
#[test]
fn macros_links_and_signatures_are_marked() {
    let parts = sales()
        .with("xl/vbaProject.bin", "macro")
        .with("_xmlsignatures/origin.sigs", "")
        .with("xl/externalLinks/externalLink1.xml", "<x/>")
        .with(
            "xl/externalLinks/_rels/externalLink1.xml.rels",
            links(&[
                ("r1", "externalLinkPath", "!file:///prices.xlsx"),
                ("r2", "hyperlink", "!https://example.com"),
            ]),
        );
    let card = card(&parts.pack());
    assert!(card.macros && card.signed);
    let links: Vec<_> = card.outside_links.iter().map(|link| (link.target.as_str(), link.loads)).collect();
    assert_eq!(links, [("file:///prices.xlsx", true), ("https://example.com", false)]);
}

/// Scenario: office-files: Cells read as a person sees them
#[test]
fn cells_read_as_a_person_sees_them() {
    let sheet = "<sheetData><row r=\"1\"><c r=\"A1\" t=\"s\"><v>2</v></c><c r=\"B1\"><v>1.1000000000000001</v></c>\
        <c r=\"C1\" s=\"2\"><v>46145</v></c><c r=\"D1\" s=\"3\"><v>0.60416666666666663</v></c><c r=\"E1\" t=\"b\"><v>1</v></c>\
        <c r=\"F1\" t=\"e\"><v>#DIV/0!</v></c><c r=\"G1\" s=\"4\"><v>46145.75</v></c><c r=\"H1\" s=\"5\"><v>1.5</v></c>\
        <c r=\"I1\" s=\"6\"><v>3</v></c><c r=\"J1\" s=\"2\"><v>59</v></c><c r=\"K1\" s=\"2\"><v>60</v></c><c r=\"L1\" s=\"2\"><v>61</v></c>\
        <c r=\"M1\" s=\"1\"/><c r=\"N1\" t=\"d\"><v>2026-05-03T00:00:00</v></c></row></sheetData>";
    let parts = workbook(&[("May", sheet)]);
    let expected = [
        "May!A1: Green tea",
        "May!B1: 1.1",
        "May!C1: 2026-05-03",
        "May!D1: 14:30:00",
        "May!E1: TRUE",
        "May!F1: #DIV/0!",
        "May!G1: 2026-05-03 18:00:00",
        "May!H1: 36:00:00",
        "May!I1: 3",
        "May!J1: 1900-02-28",
        "May!K1: 60",
        "May!L1: 1900-03-01",
        "May!N1: 2026-05-03T00:00:00",
    ];
    assert_eq!(lines(&parts.pack()), expected);
    let since_1904 = parts.replaced("xl/workbook.xml", "<workbookPr/>", "<workbookPr date1904=\"1\"/>");
    assert_eq!(lines(&since_1904.pack())[2], "May!C1: 2030-05-04");
}

/// A program may leave out the addresses. Then a cell follows the one before it.
#[test]
fn cells_without_an_address_are_counted() {
    let sheet = "<sheetData><row><c><v>1</v></c><c><v>2</v></c></row><row r=\"5\"><c r=\"C5\"><v>3</v></c><c><v>4</v></c></row></sheetData>";
    let found = lines(&workbook(&[("May", sheet)]).pack());
    assert_eq!(found, ["May!A1: 1", "May!B1: 2", "May!C5: 3", "May!D5: 4"]);
}

/// Scenario: office-files: A formula shows its kept result
#[test]
fn a_formula_shows_its_kept_result() {
    let sheet = "<sheetData><row r=\"1\"><c r=\"A1\"><f>1+1</f><v>2</v></c><c r=\"B1\"><f>A1&lt;3</f></c>\
        <c r=\"C1\"><f t=\"shared\" ref=\"C1:C2\" si=\"0\">A1*2</f><v>4</v></c></row>\
        <row r=\"2\"><c r=\"C2\"><f t=\"shared\" si=\"0\"/><v>8</v></c><c r=\"D2\"><f t=\"array\" ref=\"D2:D3\">A1:A2</f><v>2</v></c></row>\
        <row r=\"3\"><c r=\"D3\"><v>0</v></c></row></sheetData>";
    let expected = [
        "May!A1: =1+1 → 2",
        "May!B1: =A1<3 → not calculated",
        "May!C1: =A1*2 → 4",
        "May!C2: =(the formula of C1, moved) → 8",
        "May!D2: =A1:A2 → 2",
        "May!D3: =(part of the array formula in D2) → 0",
    ];
    assert_eq!(lines(&workbook(&[("May", sheet)]).pack()), expected);
}

/// Scenario: office-files: One number is changed
#[test]
fn one_number_is_changed() {
    let parts = sales();
    let (differing, new) = changed(&parts, &[set("May", "B7", Value::Number(443.0))]);
    assert_eq!(differing, [SHEET, "xl/worksheets/sheet2.xml", "xl/workbook.xml"]);
    let expected = parts
        .text(SHEET)
        .replace("<c r=\"B7\" s=\"1\"><v>440</v></c>", "<c r=\"B7\" s=\"1\"><v>443</v></c>")
        .replace("</f><v>1200</v>", "</f>");
    assert_eq!(new.text(SHEET), expected);
}

/// The parts that stay are not even packed again: their bytes with dates and unknown fields are the old ones.
#[test]
fn parts_are_copied_as_they_lie() {
    let parts = sales();
    let (old, new) =
        (parts.pack(), change(&parts.pack(), &[set("May", "B7", Value::Number(1.0))]).unwrap().bytes);
    let chart = |bytes: &[u8]| {
        let name = b"xl/charts/chart1.xml";
        let at = bytes.windows(name.len()).position(|found| found == name).unwrap();
        bytes[at - 30..at + name.len() + 4 + parts.get("xl/charts/chart1.xml").len()].to_vec()
    };
    assert_eq!(chart(&old), chart(&new));
}

/// Scenario: office-files: An empty place is filled
#[test]
fn an_empty_place_is_filled() {
    let one = Value::Number(1.0);
    let edits = ["B9", "C7", "A8", "D20", "C20", "A2", "A7"].map(|cell| set("May", cell, one.clone()));
    let (_, new) = changed(&sales(), &edits);
    let sheet = new.text(SHEET);
    for expected in [
        "</row><row r=\"2\"><c r=\"A2\"><v>1</v></c></row><row r=\"6\">",
        // The look of the column, and no wrong hint about how far the row goes.
        "<row r=\"7\"><c r=\"A7\"><v>1</v></c><c r=\"B7\" s=\"1\"><v>440</v></c><c r=\"C7\" s=\"1\"><v>1</v></c></row>",
        // The look of the row.
        "<row r=\"8\"><c r=\"A8\"><v>1</v></c></row><row r=\"9\" s=\"1\" customFormat=\"1\"><c r=\"B9\" s=\"1\"><v>1</v></c></row>",
        "<row r=\"20\"><c r=\"C20\" s=\"1\"><v>1</v></c><c r=\"D20\"><v>1</v></c></row></sheetData>",
        "<dimension ref=\"A1:D20\"/>",
    ] {
        assert!(sheet.contains(expected), "{expected}\nis not in\n{sheet}");
    }
}

#[test]
fn cells_go_between_others() {
    let sheet = "<sheetData><row r=\"2\"><c r=\"A2\"><v>1</v></c><c r=\"D2\"><v>4</v></c><c r=\"F2\"><v>6</v></c></row></sheetData>";
    let edits = [("G2", 7.0), ("A2", 9.0), ("C2", 3.0), ("E2", 5.0), ("B2", 2.0), ("B1", 0.0), ("A3", 8.0)];
    let edits = edits.map(|(cell, number)| set("May", cell, Value::Number(number)));
    let (_, new) = changed(&workbook(&[("May", sheet)]), &edits);
    let expected = ["B1: 0", "A2: 9", "B2: 2", "C2: 3", "D2: 4", "E2: 5", "F2: 6", "G2: 7", "A3: 8"];
    assert_eq!(lines(&new.pack()), expected.map(|line| format!("May!{line}")));
}

#[test]
fn a_rule_for_a_cell_is_named() {
    let rule = "<dataValidations><dataValidation sqref=\"D1 B2:B9\"/></dataValidations><drawing";
    let parts = sales().replaced(SHEET, "<drawing", rule);
    let notes = change(&parts.pack(), &[set("May", "B7", Value::Number(1.0))]).unwrap().notes;
    assert!(notes.iter().any(|note| note.contains("May!B7 has a rule")), "{notes:?}");
}

#[test]
fn an_empty_sheet_is_filled() {
    let parts = workbook(&[("May", "<dimension ref=\"A1\"/><sheetData/>")]);
    let (_, new) = changed(&parts, &[set("May", "B2", Value::Words("tea".into()))]);
    assert_eq!(lines(&new.pack()), ["May!B2: tea"]);
}

/// A file may give the names of Excel a prefix.
#[test]
fn a_prefix_is_kept() {
    let main = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
    let sheet = format!(
        "<x:worksheet xmlns:x=\"{main}\"><x:sheetData><x:row r=\"1\"><x:c r=\"A1\"><x:v>1</x:v></x:c></x:row></x:sheetData></x:worksheet>"
    );
    let parts = workbook(&[("May", "")]).with(SHEET, sheet);
    let (_, new) =
        changed(&parts, &[set("May", "A1", Value::Number(2.0)), set("May", "A2", Value::Words("b".into()))]);
    assert_eq!(lines(&new.pack()), ["May!A1: 2", "May!A2: b"]);
    assert!(
        new.text(SHEET)
            .contains("<x:row r=\"2\"><x:c r=\"A2\" t=\"inlineStr\"><x:is><x:t>b</x:t></x:is></x:c></x:row>")
    );
}

/// Scenario: office-files: Words and nothing
#[test]
fn words_and_nothing() {
    let text = " 5 < 6 & \"so\"\n=1+1 ";
    let edits = [set("May", "A7", Value::Words(text.into())), set("May", "B7", Value::Empty)];
    let (_, new) = changed(&sales(), &edits);
    let found = lines(&new.pack());
    assert!(found.contains(&format!("May!A7: {text}")));
    assert!(!found.iter().any(|line| line.starts_with("May!B7")));
    assert!(new.text(SHEET).contains("<c r=\"B7\" s=\"1\"/>"));
}

/// Scenario: office-files: A total on another sheet
#[test]
fn no_old_result_stays() {
    let done = change(&sales().pack(), &[set("May", "B7", Value::Number(443.0))]).unwrap();
    let found = lines(&done.bytes);
    assert!(found.contains(&"May!B12: =SUM(B2:B11) → not calculated".into()));
    assert!(found.contains(&"Year!A1: =\"Sum \"&May!B12 → not calculated".into()));
    assert_eq!(done.results_removed, 2);
    assert!(done.notes.iter().any(|note| note.contains("chart")), "{:?}", done.notes);
    let new = Parts::unpack(&done.bytes);
    assert!(new.text("xl/workbook.xml").contains("</definedNames><calcPr fullCalcOnLoad=\"1\"/></workbook>"));
    // A result that was words leaves no sign of it.
    assert!(new.text("xl/worksheets/sheet2.xml").contains("<c r=\"A1\"><f>"));
}

#[test]
fn a_mark_to_calculate_that_is_there_is_used() {
    for old in ["<calcPr calcId=\"1\" fullCalcOnLoad=\"0\"/>", "<calcPr calcId=\"1\"/>"] {
        let parts = sales().replaced("xl/workbook.xml", "</workbook>", &format!("{old}</workbook>"));
        let (_, new) = changed(&parts, &[set("May", "B7", Value::Number(443.0))]);
        let book = new.text("xl/workbook.xml");
        assert_eq!(
            (book.matches("calcPr").count(), book.matches("fullCalcOnLoad=\"1\"").count()),
            (1, 1),
            "{book}"
        );
        assert!(book.contains("calcId=\"1\""));
    }
}

#[test]
fn the_results_of_an_array_go_too() {
    let sheet = "<sheetData><row r=\"1\"><c r=\"A1\"><v>1</v></c><c r=\"B1\"><f t=\"array\" ref=\"B1:B2\">A1:A2</f><v>1</v></c></row>\
        <row r=\"2\"><c r=\"B2\"><v>1</v></c></row></sheetData>";
    let parts = workbook(&[("May", sheet)]);
    let (_, new) = changed(&parts, &[set("May", "A1", Value::Number(5.0))]);
    assert!(!new.text(SHEET).contains("<v>1</v>"));
    assert!(refused(&parts, &[set("May", "B2", Value::Number(5.0))]).contains("array formula"));
}

/// Scenario: office-files: There is no formula
#[test]
fn a_workbook_without_formulas_keeps_its_list() {
    let parts = workbook(&[("May", "<sheetData><row r=\"1\"><c r=\"A1\"><v>1</v></c></row></sheetData>")]);
    let (differing, _) = changed(&parts, &[set("May", "A1", Value::Number(2.0))]);
    assert_eq!(differing, [SHEET]);
}

/// Scenario: office-files: The answer names the places
#[test]
fn the_answer_names_each_place() {
    let edits = [set("May", "B7", Value::Number(443.0)), set("May", "C1", Value::Words("new".into()))];
    let done = change(&sales().pack(), &edits).unwrap();
    let places: Vec<_> =
        done.places.iter().map(|at| (at.place.to_string(), at.before.clone(), at.after.clone())).collect();
    let value = |text: &str| Some(Content::Value(text.into()));
    assert_eq!(
        places,
        [
            ("May!B7".into(), value("440"), value("443")),
            ("May!C1".into(), None, Some(Content::Words("new".into())))
        ]
    );
}

/// Scenario: office-files: One of two edits cannot be done
#[test]
fn one_bad_edit_stops_all() {
    let edits = [set("May", "B7", Value::Number(443.0)), set("June", "B7", Value::Number(1.0))];
    let message = refused(&sales(), &edits);
    assert_eq!(message, "edit 2: there is no sheet `June`: use one of May, Year. None of the edits was done");
}

#[test]
fn an_edit_that_makes_no_sense_is_refused() {
    let one = || Value::Number(1.0);
    for (edits, expected) in [
        (vec![], "no edit"),
        (vec![set("May", "B7", one()), set("May", "B7", Value::Empty)], "twice"),
        (vec![set("May", "B7", Value::Number(440.0))], "already"),
        (vec![set("May", "Z9", Value::Empty)], "already"),
        (vec![set("May", "B7", Value::Number(f64::NAN))], "number"),
        (vec![set("May", "B7", Value::Words("a\u{1}".into()))], "sign"),
        (vec![set("May", "B7", Value::Words(String::new()))], "empty"),
        (vec![set("May", "B7", Value::Words("x".repeat(32_768)))], "32,767"),
        (vec![files::words("a", "b")], "Excel"),
    ] {
        let message = refused(&sales(), &edits);
        assert!(message.contains(expected), "{message}");
    }
}

/// Words that look like the number that is there are still a change.
#[test]
fn a_number_and_its_words_differ() {
    let (_, new) = changed(&sales(), &[set("May", "B7", Value::Words("440".into()))]);
    assert!(new.text(SHEET).contains("<c r=\"B7\" s=\"1\" t=\"inlineStr\"><is><t>440</t></is></c>"));
}

/// Scenario: office-files: A cell that belongs to something larger
#[test]
fn a_cell_of_something_larger_is_refused() {
    let edit = |cell: &str| -> Vec<Edit> { vec![set("May", cell, Value::Number(1.0))] };
    let after = |more: &str| {
        sales().replaced(SHEET, "<drawing r:id=\"r1\"/>", &format!("{more}<drawing r:id=\"r1\"/>"))
    };
    assert!(refused(&sales(), &edit("B12")).contains("formula"));
    assert!(
        refused(&after("<mergeCells><mergeCell ref=\"A7:B8\"/></mergeCells>"), &edit("B8"))
            .contains("merged")
    );
    assert!(refused(&after("<sheetProtection sheet=\"1\"/>"), &edit("B7")).contains("protected"));
    let linked = |kind: &str, part: &str| {
        sales().with("xl/worksheets/_rels/sheet1.xml.rels", links(&[("r1", kind, "../own/own1.xml")])).with(
            "xl/own/own1.xml",
            part.replace("M=", "xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" "),
        )
    };
    let table = linked("table", "<table M=ref=\"A1:B12\"/>");
    assert!(refused(&table, &edit("B1")).contains("table"));
    changed(&table, &edit("B7"));
    let pivot =
        linked("pivotTable", "<pivotTableDefinition M=><location ref=\"A6:B8\"/></pivotTableDefinition>");
    assert!(refused(&pivot, &edit("B7")).contains("pivot"));
    let rich = sales().replaced(SHEET, "<c r=\"B7\" s=\"1\">", "<c r=\"B7\" s=\"1\" vm=\"1\">");
    assert!(refused(&rich, &edit("B7")).contains("data"));
}

/// Scenario: office-files: Macros stay as they are
#[test]
fn macros_stay_as_they_are() {
    let parts = sales().with("xl/vbaProject.bin", vec![0u8, 1, 2, 255]);
    let (differing, new) = changed(&parts, &[set("May", "B7", Value::Number(443.0))]);
    assert!(!differing.contains(&"xl/vbaProject.bin".to_owned()));
    assert_eq!(new.get("xl/vbaProject.bin"), [0, 1, 2, 255]);
}

/// Scenario: office-files: A day in a cell that shows dates
#[test]
fn a_day_is_stored_as_a_date_where_the_cell_shows_dates() {
    let sheet = "<cols><col min=\"5\" max=\"5\" style=\"2\"/></cols><sheetData><row r=\"1\"><c r=\"A1\" s=\"2\"><v>46145</v></c>\
        <c r=\"B1\" s=\"4\"/><c r=\"C1\" s=\"3\"/><c r=\"D1\"/></row></sheetData>";
    let parts = workbook(&[("May", sheet)]);
    let day = |cell: &str, words: &str| set("May", cell, Value::Words(words.into()));
    let edits = ["A1", "B1", "C1", "D1", "E1"].map(|cell| day(cell, "2026-05-04"));
    let (_, new) = changed(&parts, &edits);
    // What the cell shows says what was stored: a date, a date with its time, and words.
    let shown =
        ["A1: 2026-05-04", "B1: 2026-05-04 00:00:00", "C1: 2026-05-04", "D1: 2026-05-04", "E1: 2026-05-04"];
    assert_eq!(lines(&new.pack()), shown.map(|line| format!("May!{line}")));
    let text = new.text(SHEET);
    assert_eq!(text.matches("<v>46146</v>").count(), 3, "{text}");
    assert_eq!(text.matches("<t>2026-05-04</t>").count(), 2, "{text}");
    let done = change(&parts.pack(), &[day("A1", "2026-05-04")]).unwrap();
    assert_eq!(done.places[0].after, Some(Content::Value("2026-05-04".into())));

    // The same day is another number in a workbook that counts from 1904.
    let since_1904 =
        parts.clone().replaced("xl/workbook.xml", "<workbookPr/>", "<workbookPr date1904=\"1\"/>");
    let (_, new) = changed(&since_1904, &[day("A1", "2026-05-04")]);
    assert!(new.text(SHEET).contains("<v>44684</v>"));
    assert_eq!(lines(&new.pack())[0], "May!A1: 2026-05-04");

    // Everything else stays words.
    for words in [
        "2026-02-30",
        "2026-13-01",
        "2026-5-3",
        " 2026-05-03",
        "2026-05-03T00:00",
        "03/05/2026",
        "0000-01-01",
        "２０２６-05-03",
    ] {
        let (_, new) = changed(&parts, &[day("A1", words)]);
        assert!(new.text(SHEET).contains("t=\"inlineStr\""), "{words}");
    }
    let (_, new) = changed(&parts, &[day("A1", "1900-03-01"), day("B1", "9999-12-31")]);
    assert!(new.text(SHEET).contains("<v>61</v>") && new.text(SHEET).contains("<v>2958465</v>"));
    for words in ["1900-02-28", "1899-12-31", "0001-01-01"] {
        let refusal = refused(&parts, &[day("A1", words)]);
        assert!(refusal.contains("only from 1900-03-01"), "{refusal}");
        assert!(refused(&parts, &[day("E1", words)]).contains("only from 1900-03-01"));
    }
    assert!(refused(&since_1904, &[day("A1", "1903-12-31")]).contains("only from 1904-01-01"));
    let (_, new) = changed(&since_1904, &[day("A1", "1904-01-01")]);
    assert_eq!(lines(&new.pack())[0], "May!A1: 1904-01-01");
}
