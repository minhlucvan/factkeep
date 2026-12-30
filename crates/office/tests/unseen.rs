//! What changed in a file without a mark on a cell or a paragraph.

mod files;

use factkeep_contract::LookedChange;
use factkeep_office::{Value, change, compare, read_with_print, unseen};
use files::{PLAN, Parts, document, links, presentation, sales, set, shape, words, workbook};
use miniz_oxide::deflate::compress_to_vec;

const SHEET: &str = "xl/worksheets/sheet1.xml";
const STYLES: &str = "xl/styles.xml";
const CHART: &str = "xl/charts/chart1.xml";
const NOTHING: [&str; 0] = [];

/// What is named, such as `1 Chart Changed`.
fn told_of(old: &[u8], new: &[u8]) -> Vec<String> {
    let read = |bytes| read_with_print(bytes).unwrap_or_else(|refusal| panic!("{refusal}"));
    let ((old, was), (new, is)) = (read(old), read(new));
    let all = unseen(&old.text, &compare(&old.text, &new.text), &was.expect("small"), &is.expect("small"));
    assert!(all.iter().all(|one| one.change != LookedChange::Follows));
    let count = |count: Option<usize>| count.map_or(String::new(), |count| format!("{count} "));
    all.iter().map(|one| format!("{}{:?} {:?}", count(one.count), one.what, one.change)).collect()
}

fn told(old: &Parts, new: &Parts) -> Vec<String> {
    told_of(&old.pack(), &new.pack())
}

fn without(mut parts: Parts, names: &[&str]) -> Parts {
    parts.0.retain(|(name, _)| !names.contains(&name.as_str()));
    parts
}

/// A chart as Excel writes it: it names its cells and keeps a copy of them.
fn chart(kind: &str, cells: &str, copy: &str) -> String {
    format!(
        "<c:chartSpace xmlns:c=\"http://schemas.openxmlformats.org/drawingml/2006/chart\"><c:{kind}><c:val><c:numRef>\
         <c:f>{cells}</c:f><c:numCache><c:pt idx=\"0\"><c:v>{copy}</c:v></c:pt></c:numCache></c:numRef></c:val>\
         </c:{kind}></c:chartSpace>"
    )
}

/// The place of a chart on a sheet, as Excel writes it.
fn anchor(row: u32, name: &str, id: &str) -> String {
    format!(
        "<x:twoCellAnchor><x:from><x:col>3</x:col><x:row>{row}</x:row></x:from><x:to><x:col>9</x:col><x:row>20</x:row></x:to>\
         <x:graphicFrame macro=\"\"><x:nvGraphicFramePr><x:cNvPr id=\"2\" name=\"{name}\"/></x:nvGraphicFramePr>\
         <a:graphic><a:graphicData uri=\"chart\"><c:chart r:id=\"{id}\"/></a:graphicData></a:graphic></x:graphicFrame>\
         <x:clientData/></x:twoCellAnchor>"
    )
}

fn drawing(anchors: &str) -> String {
    format!(
        "<x:wsDr xmlns:x=\"http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing\" \
         xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" \
         xmlns:c=\"http://schemas.openxmlformats.org/drawingml/2006/chart\" \
         xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\">{anchors}</x:wsDr>"
    )
}

/// The sales with two charts.
fn two_charts() -> Parts {
    let both = anchor(1, "Sales", "r1") + &anchor(30, "Shares", "r2");
    sales()
        .with("xl/drawings/drawing1.xml", drawing(&both))
        .with(
            "xl/drawings/_rels/drawing1.xml.rels",
            links(&[("r1", "chart", "../charts/chart1.xml"), ("r2", "chart", "../charts/chart2.xml")]),
        )
        .with(CHART, chart("barChart", "May!$B$2:$B$11", "760"))
        .with("xl/charts/chart2.xml", chart("pieChart", "May!$B$2:$B$11", "760"))
}

/// Scenario: file-views: Something without a mark
#[test]
fn a_chart_changed_moved_or_was_taken_out() {
    let old = two_charts();
    let line = old.clone().with(CHART, chart("lineChart", "May!$B$2:$B$11", "760"));
    assert_eq!(told(&old, &line), ["1 Chart Changed"]);
    let other_cells = old.clone().with(CHART, chart("barChart", "May!$C$2:$C$11", "9"));
    assert_eq!(told(&old, &other_cells), ["1 Chart Changed"]);
    let moved = old.clone().replaced("xl/drawings/drawing1.xml", "<x:row>30</x:row>", "<x:row>40</x:row>");
    assert_eq!(told(&old, &moved), ["1 Chart Changed"]);
    // Excel gives the chart that stays the number of the one that went.
    let one = without(old.clone(), &["xl/charts/chart2.xml"])
        .with("xl/drawings/drawing1.xml", drawing(&anchor(30, "Shares", "r1")))
        .with("xl/drawings/_rels/drawing1.xml.rels", links(&[("r1", "chart", "../charts/chart1.xml")]))
        .with(CHART, chart("pieChart", "May!$B$2:$B$11", "760"));
    assert_eq!(told(&old, &one), ["1 Chart Gone"]);
    assert_eq!(told(&one, &old), ["1 Chart New"]);
    let none = without(
        old.clone(),
        &[
            CHART,
            "xl/charts/chart2.xml",
            "xl/drawings/drawing1.xml",
            "xl/drawings/_rels/drawing1.xml.rels",
            "xl/worksheets/_rels/sheet1.xml.rels",
        ],
    )
    .replaced(SHEET, "<drawing r:id=\"r1\"/>", "");
    assert_eq!(told(&old, &none), ["2 Chart Gone"]);
}

/// Scenario: file-views: Something without a mark
#[test]
fn a_chart_that_only_follows_its_cells_is_not_named() {
    let old = two_charts();
    let new = |cells: &str| {
        old.clone()
            .with(CHART, chart("barChart", cells, "761"))
            .with("xl/charts/chart2.xml", chart("pieChart", cells, "761"))
            .replaced(SHEET, "<v>760</v>", "<v>761</v>")
    };
    // The cell has a mark.
    assert_eq!(told(&old, &new("May!$B$2:$B$11")), NOTHING);
    let row = "<row r=\"13\"><c r=\"A13\"><v>5</v></c></row></sheetData>";
    let longer = new("May!$B$2:$B$12").replaced(SHEET, "</sheetData>", row);
    assert_eq!(told(&old, &old.clone().replaced(SHEET, "</sheetData>", row)), NOTHING);
    // It shows other rows now, and the new cell does not tell that.
    assert_eq!(told(&old, &longer), ["Other Changed"]);
}

/// Scenario: file-views: Something without a mark
#[test]
fn a_look_that_changed_is_named_and_nothing_else() {
    let old = sales();
    let formatted = ["Formatting Changed"];
    let bold = old.clone().replaced(SHEET, "<c r=\"A1\" t=\"s\">", "<c r=\"A1\" s=\"1\" t=\"s\">");
    assert_eq!(told(&old, &bold), formatted);
    let empty = "<row r=\"9\" s=\"1\" customFormat=\"1\"><c r=\"A9\" s=\"6\"/></row>";
    let coloured = old.clone().replaced(SHEET, "<row r=\"9\" s=\"1\" customFormat=\"1\"/>", empty);
    assert_eq!(told(&old, &coloured), formatted);
    let all_of_it = old.clone().replaced(STYLES, "<xf numFmtId=\"0\"/>", "<xf numFmtId=\"0\" fontId=\"3\"/>");
    assert_eq!(told(&old, &all_of_it), formatted);
    let wide = old.clone().replaced(SHEET, "width=\"9\"", "width=\"30\"");
    assert_eq!(told(&old, &wide), formatted);
    // Somebody made the row higher. The same row had no height of its own before.
    let high = old.clone().replaced(SHEET, "<row r=\"6\">", "<row r=\"6\" ht=\"40\" customHeight=\"1\">");
    assert_eq!(told(&old, &high), formatted);
    assert_eq!(told(&high, &old), formatted);
    let both = old.clone().replaced(SHEET, "s=\"1\"><v>440</v>", "s=\"6\"><v>443</v>");
    assert_eq!(told(&old, &both), formatted);
    // A new row brings its own look.
    let row =
        "<row r=\"13\" ht=\"40\" customHeight=\"1\"><c r=\"A13\" s=\"1\"><v>5</v></c></row></sheetData>";
    assert_eq!(told(&old, &old.clone().replaced(SHEET, "</sheetData>", row)), NOTHING);
    // A new value in the same look is no change of the look.
    let value = old.clone().replaced(SHEET, "<v>440</v>", "<v>443</v>");
    assert_eq!(told(&old, &value), NOTHING);
}

/// Scenario: file-views: Only saved anew
#[test]
fn what_excel_notes_for_itself_is_not_named() {
    let old = two_charts().with("docProps/app.xml", "<p>1</p>").with("xl/calcChain.xml", "<c>1</c>");
    let saved = without(old.clone(), &["xl/calcChain.xml"])
        .with("docProps/app.xml", "<p>2</p>")
        .with("docProps/core.xml", "<p>today</p>")
        .replaced("xl/workbook.xml", "<workbookPr/>", "<workbookPr codeName=\"A\"/><calcPr calcId=\"191029\"/>")
        .replaced(SHEET, "<cols>", "<sheetViews><sheetView tabSelected=\"1\" workbookViewId=\"0\"><selection activeCell=\"C4\" sqref=\"C4\"/></sheetView></sheetViews><cols>")
        .replaced(SHEET, "<row r=\"7\" spans=\"1:2\">", "<row r=\"7\" ht=\"15.6\">")
        // The looks have other numbers and are the same.
        .replaced(STYLES, "<xf numFmtId=\"166\"/>", "<xf numFmtId=\"166\"/><xf numFmtId=\"0\" fontId=\"1\"/>")
        .replaced(SHEET, " s=\"1\"", " s=\"7\"")
        .replaced(SHEET, "style=\"1\"", "style=\"7\"");
    assert_eq!(told(&old, &saved), NOTHING);
}

/// Scenario: file-views: Only saved anew
#[test]
fn the_packing_is_not_named() {
    // One picture fills whole windows of the unpacker, and one does not.
    let noise =
        |size: u32| (0..size).map(|at| (at.wrapping_mul(2_654_435_761) >> 24) as u8).collect::<Vec<_>>();
    let old = sales()
        .with("xl/media/image1.png", noise(64 << 10))
        .with("xl/media/image2.png", noise(100_000))
        .with("xl/embeddings/plan.docx", document(PLAN).pack());
    let pack = |level: u8| old.pack_by(8, &|content| compress_to_vec(content, level));
    assert_eq!(told_of(&old.pack(), &pack(6)), NOTHING);
    assert_eq!(told_of(&pack(1), &pack(9)), NOTHING);
    let inside = document(PLAN).pack_by(8, &|content| compress_to_vec(content, 6));
    assert_eq!(told(&old, &old.clone().with("xl/embeddings/plan.docx", inside)), NOTHING);

    let mut other = noise(100_000);
    other[99_999] ^= 1;
    let other = old.clone().with("xl/media/image2.png", other);
    let packed = other.pack_by(8, &|content| compress_to_vec(content, 6));
    assert_eq!(told_of(&old.pack(), &packed), ["1 Picture Changed"]);
    let inside = old.clone().with("xl/embeddings/plan.docx", document("<w:p/>").pack());
    assert_eq!(told(&old, &inside), ["1 FileInside Changed"]);
}

/// Scenario: file-views: Something that nobody knows
#[test]
fn a_part_that_nobody_knows_is_something_else() {
    let old = sales();
    let changed = old.clone().replaced("customXml/item1.xml", "nobody", "no one");
    assert_eq!(told(&old, &changed), ["Other Changed"]);
    assert_eq!(told(&old, &old.clone().with("xl/new/thing.bin", *b"\0invented")), ["Other New"]);
    // It is no good XML, so its bytes count.
    let (torn, other) = (old.clone().with("xl/a.xml", "<a>1"), old.clone().with("xl/a.xml", "<a>2"));
    assert_eq!(told(&torn, &torn), NOTHING);
    assert_eq!(told(&torn, &other), ["Other Changed"]);
}

/// Scenario: file-views: Something without a mark
#[test]
fn a_hidden_sheet_and_the_target_of_a_link_are_named() {
    let old = sales();
    let shown = old.clone().replaced("xl/workbook.xml", " state=\"hidden\"", "");
    assert_eq!(told(&old, &shown), ["Hidden Gone"]);
    let linked = |target: &str| {
        old.clone()
            .replaced(
                SHEET,
                "<drawing ",
                "<hyperlinks><hyperlink ref=\"A1\" r:id=\"r2\"/></hyperlinks><drawing ",
            )
            .with(
                "xl/worksheets/_rels/sheet1.xml.rels",
                links(&[("r1", "drawing", "../drawings/drawing1.xml"), ("r2", "hyperlink", target)]),
            )
    };
    let (one, two) = (linked("!https://example.com/a"), linked("!https://example.com/b"));
    assert_eq!(told(&one, &two), ["LinkOutside Changed"]);
}

/// Scenario: file-views: Something without a mark
/// Scenario: file-views: Only saved anew
#[test]
fn a_document_tells_its_looks_from_its_notes() {
    let part = "word/document.xml";
    let page = "<w:sectPr w:rsidR=\"00B2\"><w:pgSz w:w=\"11906\"/></w:sectPr>";
    let old = document(PLAN).replaced(part, "<w:sectPr/>", page);
    let saved = old
        .clone()
        .replaced(part, "00B2", "00D4")
        .replaced(part, "<w:proofErr w:type=\"spellStart\"/>", "<w:lastRenderedPageBreak/>")
        .replaced(part, "<w:t>0 bo</w:t>", "<w:t>0 b</w:t></w:r><w:r w:rsidR=\"00E5\"><w:t>o</w:t>");
    assert_eq!(told(&old, &saved), NOTHING);
    assert_eq!(told(&old, &old.clone().replaced(part, "11906", "16838")), ["Formatting Changed"]);
    let plain = old.clone().replaced(part, "<w:rPr><w:b/></w:rPr>", "");
    assert_eq!(told(&old, &plain), ["Formatting Changed"]);
    let left = old.clone().replaced(part, "w:val=\"both\"", "w:val=\"left\"");
    assert_eq!(told(&old, &left), ["Formatting Changed"]);
    let style = old.clone().replaced(
        "word/styles.xml",
        "<w:name w:val=\"Own\"/>",
        "<w:name w:val=\"Own\"/><w:rPr><w:b/></w:rPr>",
    );
    assert_eq!(told(&old, &style), ["Formatting Changed"]);
}

/// Scenario: file-views: Something without a mark
#[test]
fn an_accepted_change_and_a_comment_are_named() {
    let body = |begin: &str, end: &str| {
        document(&format!("<w:p><w:r><w:t>Order </w:t></w:r>{begin}<w:r><w:t>milk</w:t></w:r>{end}</w:p>"))
    };
    let plain = body("", "");
    let tracked = body("<w:ins w:id=\"1\" w:author=\"Bo\" w:date=\"2026-12-27T09:30:00Z\">", "</w:ins>");
    assert_eq!(told(&tracked, &plain), ["TrackedChange Gone"]);
    assert_eq!(told(&tracked, &tracked), NOTHING);
    let comment = body("", "<w:r><w:commentReference w:id=\"0\"/></w:r>")
        .with("word/comments.xml", "<comments>Ask Bo</comments>");
    assert_eq!(told(&plain, &comment), ["Comment New"]);
}

/// Scenario: file-views: Something without a mark
/// Scenario: file-views: Only saved anew
#[test]
fn a_slide_names_its_looks_and_its_pictures() {
    let run = |look: &str| shape("", &[&format!("<a:r>{look}<a:t>Milk plan</a:t></a:r>")]);
    let picture = "<p:pic><p:blipFill><a:blip r:embed=\"r1\"/></p:blipFill></p:pic>";
    let slide = |look: &str, more: &str| presentation(&[&(run(look) + more)]);
    let old = slide("", "");
    assert_eq!(told(&old, &slide("<a:rPr lang=\"en-GB\" dirty=\"0\"/>", "")), NOTHING);
    assert_eq!(told(&old, &slide("<a:rPr b=\"1\"/>", "")), ["Formatting Changed"]);
    let with_picture = |bytes: &[u8]| {
        slide("", picture)
            .with("ppt/slides/_rels/slide1.xml.rels", links(&[("r1", "image", "../media/image1.png")]))
            .with("ppt/media/image1.png", bytes)
    };
    assert_eq!(told(&old, &with_picture(b"\x89PNG 1")), ["1 Picture New"]);
    assert_eq!(told(&with_picture(b"\x89PNG 1"), &with_picture(b"\x89PNG 2")), ["1 Picture Changed"]);
    // The look of a cell stands behind its words, and an empty cell has none.
    let table = |look: &str| {
        let cell = format!("<a:tc><a:txBody><a:p/></a:txBody><a:tcPr>{look}</a:tcPr></a:tc>");
        let frame = "<p:graphicFrame><a:graphic><a:graphicData><a:tbl><a:tr>";
        slide("", &format!("{frame}{cell}</a:tr></a:tbl></a:graphicData></a:graphic></p:graphicFrame>"))
    };
    assert_eq!(told(&table(""), &table("<a:solidFill/>")), ["Formatting Changed"]);
}

/// Scenario: file-views: Something without a mark
#[test]
fn a_small_edit_of_ours_changes_nothing_unseen() {
    let old = two_charts().pack();
    let new = change(&old, &[set("May", "B7", Value::Number(443.0))]).unwrap().bytes;
    assert_eq!(told_of(&old, &new), NOTHING);
    let old = document(PLAN).pack();
    let new = change(&old, &[words("Weekly", "Monthly")]).unwrap().bytes;
    assert_eq!(told_of(&old, &new), NOTHING);
}

/// Scenario: file-views: Something without a mark
#[test]
fn a_file_of_openpyxl_without_its_chart_and_in_bold() {
    // Made by hand from the first one: the parts of the chart taken out, one font made bold, the time of saving changed.
    let old = include_bytes!("files/by-openpyxl.xlsx");
    assert_eq!(told_of(old, include_bytes!("files/by-openpyxl-no-chart.xlsx")), ["1 Chart Gone"]);
    assert_eq!(told_of(old, include_bytes!("files/by-openpyxl-bold.xlsx")), ["Formatting Changed"]);
    assert_eq!(told_of(old, include_bytes!("files/by-openpyxl-saved-again.xlsx")), NOTHING);
}

/// Scenario: file-views: Something that only moved
#[test]
fn a_rule_for_other_rows_and_another_order_of_sheets_are_named() {
    let old = sales();
    let rule = |parts: Parts| parts.replaced(SHEET, "sqref=\"B2:B9\"", "sqref=\"B2:B5\"");
    assert_eq!(told(&old, &rule(old.clone())), ["Formatting Changed"]);
    let row = "<row r=\"13\"><c r=\"A13\"><v>5</v></c></row></sheetData>";
    let longer = old.clone().replaced(SHEET, "</sheetData>", row);
    assert_eq!(told(&old, &longer), NOTHING);
    assert_eq!(told(&old, &rule(longer)), ["Other Changed"]);

    let book = "xl/workbook.xml";
    let may = "<sheet name=\"May\" sheetId=\"1\" r:id=\"r1\"/>";
    let year = "<sheet name=\"Year\" sheetId=\"2\" state=\"hidden\" r:id=\"r2\"/>";
    let turned = old.clone().replaced(book, &format!("{may}{year}"), &format!("{year}{may}"));
    assert_eq!(told(&old, &turned), ["Other Changed"]);

    let sheets = |third: &[(&str, &str)]| workbook(&[&[("May", "<sheetData/>")], third].concat());
    let (two, three) = (sheets(&[]), sheets(&[("June", "<sheetData/>")]));
    assert_eq!(told(&two, &three), ["Other Changed"]);
    assert_eq!(told(&three, &two), ["Other Changed"]);
}

/// Scenario: file-views: Something that only moved
#[test]
fn words_a_comment_and_a_link_that_only_moved_are_named() {
    let line = |words: &str| format!("<w:p><w:r><w:t>{words}</w:t></w:r></w:p>");
    let [tea, milk, new] = ["Tea", "Milk", "Mint"].map(line);
    let plan = |lines: &[&str]| document(&lines.concat());
    assert_eq!(told(&plan(&[&tea, &milk]), &plan(&[&milk, &tea])), ["Other Changed"]);
    // One that stands there twice did not move only because the first one is gone.
    assert_eq!(told(&plan(&[&tea, &milk, &tea, &new]), &plan(&[&milk, &tea])), NOTHING);

    // Each word can have the comment, and a new line comes before both.
    let comment = "<w:r><w:commentReference w:id=\"0\"/></w:r></w:p>";
    let with = |line: &str| line.replace("</w:p>", comment);
    let commented = |lines: &[&str]| {
        plan(lines)
            .with(
                "word/_rels/document.xml.rels",
                links(&[("r1", "styles", "styles.xml"), ("r2", "comments", "comments.xml")]),
            )
            .with("word/comments.xml", files::story("comments", "<w:comment w:id=\"0\"/>"))
    };
    let old = commented(&[&with(&tea), &milk]);
    assert_eq!(told(&old, &commented(&[&new, &with(&tea), &milk])), NOTHING);
    assert_eq!(told(&old, &commented(&[&new, &tea, &with(&milk)])), ["Other Changed"]);

    // Two links change their targets. The file has the same two as before.
    let linked = |first: &str, second: &str| {
        let link = |id: &str, words: &str| {
            format!("<w:p><w:hyperlink r:id=\"{id}\"><w:r><w:t>{words}</w:t></w:r></w:hyperlink></w:p>")
        };
        plan(&[&link("r2", "Pay here"), &link("r3", "Read more")]).with(
            "word/_rels/document.xml.rels",
            links(&[("r1", "styles", "styles.xml"), ("r2", "hyperlink", first), ("r3", "hyperlink", second)]),
        )
    };
    let (a, b) = ("!https://example.com/a", "!https://example.com/b");
    assert!(!told(&linked(a, b), &linked(b, a)).is_empty());
    assert_eq!(told(&linked(a, b), &linked(a, b)), NOTHING);
}

/// Scenario: file-views: Something that only moved
#[test]
fn a_comment_at_other_words_of_the_same_line_is_named() {
    let mark = |place: &str| format!("<w:commentRange{place} w:id=\"0\"/>");
    let run = |words: &str| format!("<w:r><w:t xml:space=\"preserve\">{words}</w:t></w:r>");
    let (start, end) = (mark("Start"), mark("End"));
    let (one, two) = (run("Four "), run("boxes"));
    let first = document(&format!("<w:p>{start}{one}{end}{two}</w:p>"));
    let second = document(&format!("<w:p>{one}{start}{two}{end}</w:p>"));
    assert_eq!(told(&first, &second), ["Other Changed"]);
}

/// Scenario: file-views: Something without a mark
#[test]
fn the_second_form_of_a_drawing_is_told_if_only_that_changed() {
    let drawn = |words: &str, second: &str| {
        document(&format!(
            "<w:p><w:r><w:t>{words}</w:t></w:r><w:r><mc:AlternateContent><mc:Choice Requires=\"wps\"><w:drawing/></mc:Choice>\
             <mc:Fallback><w:pict w:style=\"{second}\"/></mc:Fallback></mc:AlternateContent></w:r></w:p>"
        ))
    };
    let old = drawn("Buy green tea now", "red");
    assert_eq!(told(&old, &drawn("Buy green tea now", "blue")), ["Other Changed"]);
    // Word writes it anew when it saves other words.
    assert_eq!(told(&old, &drawn("Buy green tea today", "blue")), NOTHING);
}

/// Scenario: file-views: Something that only moved
#[test]
fn headers_that_changed_places_are_named() {
    let of = |first: &str, others: &str| {
        let head = |words: &str| files::story("hdr", &format!("<w:p><w:r><w:t>{words}</w:t></w:r></w:p>"));
        let uses = format!(
            "<w:sectPr><w:headerReference w:type=\"first\" r:id=\"{first}\"/>\
             <w:headerReference w:type=\"default\" r:id=\"{others}\"/></w:sectPr>"
        );
        document(PLAN)
            .replaced("word/document.xml", "<w:sectPr/>", &uses)
            .with("word/header1.xml", head("Draft"))
            .with("word/header2.xml", head("Fernhill"))
            .with(
                "word/_rels/document.xml.rels",
                links(&[
                    ("r1", "styles", "styles.xml"),
                    ("r2", "header", "header1.xml"),
                    ("r3", "header", "header2.xml"),
                ]),
            )
    };
    assert_eq!(told(&of("r2", "r3"), &of("r3", "r2")), ["Other Changed"]);
    assert_eq!(told(&of("r2", "r3"), &of("r2", "r3")), NOTHING);
}

/// Scenario: file-views: Something that only moved
#[test]
fn another_order_of_slides_is_named() {
    let slide = |words: &str| shape("", &[&format!("<a:r><a:t>{words}</a:t></a:r>")]);
    let old = presentation(&[&slide("Tea"), &slide("Milk"), ""]);
    let part = "ppt/presentation.xml";
    let text = old.text(part);
    let begin = text.find("<p:sldId ").expect("a slide");
    let end = text.find("</p:sldIdLst>").expect("the end of the list");
    let turned: String =
        text[begin..end].split_inclusive("/>").collect::<Vec<_>>().into_iter().rev().collect();
    let new = old.clone().with(part, format!("{}{turned}{}", &text[..begin], &text[end..]));
    assert_eq!(told(&old, &new), ["Other Changed"]);
}
