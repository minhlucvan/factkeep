//! Every text of a file, for a program that looks for keys in it.

mod files;

use factkeep_core::looks_like_a_key;
use factkeep_office::{Refusal, every_text, read};
use files::{PLAN, Parts, document, presentation, sales, shape, story, workbook};

const KEY: &str = "sk-ant-invented0invented0invented0";
const CHART: &str = "http://schemas.openxmlformats.org/drawingml/2006/chart";
const DRAWING: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";

/// Whether a key is found, and which parts were not looked into.
fn look(parts: &Parts) -> (bool, Vec<String>) {
    let mut found = false;
    let unseen = every_text(&parts.pack(), &mut |text| found |= looks_like_a_key(text)).unwrap();
    // It is in no text that a reader of the file gets, or this test would show nothing.
    assert!(!read(&parts.pack()).unwrap().text.iter().any(|piece| piece.content.to_string().contains(KEY)));
    (found, unseen)
}

fn lines(parts: &Parts) -> Vec<String> {
    let mut lines = Vec::new();
    every_text(&parts.pack(), &mut |text| lines.push(text.to_owned())).unwrap();
    lines
}

fn found(parts: &Parts) {
    assert_eq!(look(parts), (true, vec![]));
}

/// The same key, as Office splits it when somebody types in the middle of it.
fn split(before: &str, after: &str) -> String {
    let (first, second) = KEY.split_at(9);
    format!("{before}{first}{after}{before}{second}{after}")
}

#[test]
fn a_file_without_a_key_has_none() {
    let slide = shape("title", &["<a:r><a:t>40 boxes</a:t></a:r>"]);
    for parts in [sales(), document(PLAN), presentation(&[&slide])] {
        assert_eq!(look(&parts), (false, vec![]));
    }
}

/// Scenario: office-files: A key in a comment
#[test]
fn a_key_in_a_comment_is_found() {
    let runs = split("<w:r><w:t>", "</w:t></w:r>").replacen("</w:r>", "</w:r><w:proofErr w:type=\"a\"/>", 1);
    let comment = |inner: &str| story("comments", &format!("<w:comment w:id=\"1\">{inner}</w:comment>"));
    found(&document(PLAN).with("word/comments.xml", comment(&format!("<w:p>{runs}</w:p>"))));
    // Two paragraphs are not one word.
    let apart = split("<w:p><w:r><w:t>", "</w:t></w:r></w:p>");
    assert!(!look(&document(PLAN).with("word/comments.xml", comment(&apart))).0);

    let runs = split("<r><t>", "</t></r>");
    let old =
        format!("<comments><commentList><comment><text>{runs}</text></comment></commentList></comments>");
    found(&sales().with("xl/comments1.xml", old));
    let new =
        format!("<ThreadedComments><threadedComment><text>{KEY}</text></threadedComment></ThreadedComments>");
    found(&sales().with("xl/threadedComments/threadedComment1.xml", new));
}

/// Scenario: office-files: A key in a chart
#[test]
fn a_key_in_a_chart_is_found() {
    let chart = |inner: &str| {
        format!("<c:chartSpace xmlns:c=\"{CHART}\" xmlns:a=\"{DRAWING}\">{inner}</c:chartSpace>")
    };
    let title = format!("<c:title><a:p>{}</a:p></c:title>", split("<a:r><a:t>", "</a:t></a:r>"));
    found(&sales().with("xl/charts/chart1.xml", chart(&title)));
    let name = format!("<c:pt idx=\"0\"><c:v>{KEY}</c:v></c:pt>");
    found(&sales().with("xl/charts/chart1.xml", chart(&name)));

    // A chart in Word has its own workbook inside.
    let cell = format!("<sheetData><row><c t=\"inlineStr\"><is><t>{KEY}</t></is></c></row></sheetData>");
    let inside = workbook(&[("Data", &cell)]).pack();
    found(&document(PLAN).with("word/embeddings/Microsoft_Excel_Sheet1.xlsx", inside));
}

#[test]
fn a_key_in_a_hidden_corner_is_found() {
    let with = |body: String| document(&format!("{PLAN}{body}"));
    found(&with(format!("<w:p><w:del w:id=\"9\"><w:r><w:delText>{KEY}</w:delText></w:r></w:del></w:p>")));
    found(&with(format!("<w:p><w:r><w:pict descr=\"see {KEY}\"/></w:r></w:p>")));
    found(&with(format!(
        "<w:p><w:r><w:fldChar w:fldCharType=\"begin\"/></w:r>{}<w:r><w:fldChar w:fldCharType=\"end\"/></w:r></w:p>",
        split("<w:r><w:instrText>", "</w:instrText></w:r>")
    )));
    found(
        &sales().with("docProps/custom.xml", format!("<Properties><property>{KEY}</property></Properties>")),
    );
    found(&sales().replaced(
        "xl/worksheets/sheet1.xml",
        "<drawing",
        &format!("<headerFooter><oddHeader>{KEY}</oddHeader></headerFooter><drawing"),
    ));
    found(&sales().with("xl/drawings/vmlDrawing1.vml", format!("<div><br>{KEY}</div>")));
    let wide: Vec<u8> = format!("\u{FEFF}<a>{KEY}</a>").encode_utf16().flat_map(u16::to_le_bytes).collect();
    found(&sales().with("customXml/item2.xml", wide));
}

/// Scenario: office-files: A password beside its name
#[test]
fn cells_beside_each_other_come_in_one_line() {
    let cells = "<sheetData><row><c t=\"inlineStr\"><is><t>Password</t></is></c><c t=\"inlineStr\"><is><t>tea-4-boxes</t></is></c></row>\
        <row><c><v>1</v></c></row></sheetData>";
    let parts = workbook(&[("May", cells)]);
    assert_eq!(lines(&parts)[..2], ["| Password | tea-4-boxes |", "| 1 |"]);
    assert!(look(&parts).0);
    let cell = |words: &str| format!("<w:tc><w:p><w:r><w:t>{words}</w:t></w:r></w:p></w:tc>");
    let table = format!("<w:tbl><w:tr>{}{}</w:tr></w:tbl>", cell("Password"), cell("tea-4-boxes"));
    let parts = document(&format!("{table}<w:p><w:r><w:t>after</w:t></w:r></w:p>"));
    assert!(lines(&parts).contains(&"Password | tea-4-boxes |".to_owned()), "{:?}", lines(&parts));
    assert!(lines(&parts).contains(&"after".to_owned()));
    assert!(look(&parts).0);
}

/// Scenario: office-files: A part that nobody can look into
#[test]
fn a_part_that_cannot_be_looked_into_is_named() {
    let old = b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1\0\0\0\0";
    let broken = workbook(&[("May", "<c>")]).pack();
    let parts = sales()
        .with("xl/vbaProject.bin", *b"\x01\x02\xFF")
        .with("xl/embeddings/oleObject1.bin", *old)
        .with("xl/embeddings/broken.xlsx", broken)
        .with("xl/media/image1.PNG", *b"\x89PNG\xFF")
        .with("xl/fonts/font1.odttf", *b"\xFF\xFE\xFD")
        .with("xl/printerSettings/printerSettings1.bin", *b"\0\xFF\xFE");
    let unseen = look(&parts).1;
    assert_eq!(unseen, ["xl/vbaProject.bin", "xl/embeddings/oleObject1.bin", "xl/embeddings/broken.xlsx"]);
    // Files in files in files are not followed for ever.
    let twice = document(PLAN).with("a.docx", document(PLAN).with("b.docx", sales().pack()).pack());
    assert_eq!(look(&twice).1, ["a.docx: b.docx"]);
}

#[test]
fn a_file_that_cannot_be_read_gives_the_reason() {
    let nothing = &mut |_: &str| {};
    assert_eq!(every_text(b"hello", nothing), Err(Refusal::NotOffice));
    let broken = sales().with("xl/worksheets/sheet1.xml", "<worksheet>");
    assert!(matches!(every_text(&broken.pack(), nothing), Err(Refusal::Broken { .. })));
}
