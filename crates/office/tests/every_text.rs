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
    let unseen = every_text(&parts.pack(), &mut |text| found |= looks_like_a_key(text)).expect("a file");
    // It is in no text that a reader of the file gets, or this test would show nothing.
    assert!(
        !read(&parts.pack())
            .expect("a file")
            .text
            .iter()
            .any(|piece| piece.content.to_string().contains(KEY))
    );
    (found, unseen)
}

fn lines(parts: &Parts) -> Vec<String> {
    let mut lines = Vec::new();
    every_text(&parts.pack(), &mut |text| lines.push(text.to_owned())).expect("a file");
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
}

fn wide(text: &str, two: fn(u16) -> [u8; 2]) -> Vec<u8> {
    text.encode_utf16().flat_map(two).collect()
}

/// Scenario: office-files: A key between the words
#[test]
fn a_key_that_no_reader_of_xml_gives_is_found() {
    let with = |xml: String| sales().with("customXml/item2.xml", xml);
    found(&with(format!("<a><!-- the old one: {KEY} --></a>")));
    found(&with(format!("<!--{KEY}--><a/>")));
    found(&with(format!("<a/><!--{KEY}-->")));
    found(&with(format!("<a><?keep {KEY}?></a>")));
    found(&with(format!("<a><{KEY}/></a>")));
    found(&with(format!("<a {KEY}=\"\"/>")));
    found(&with(format!("<a xmlns:{KEY}=\"\"/>")));
    found(&with(format!("<a><![CDATA[{KEY}]]></a>")));
    // A comment inside of the words does not part them.
    let (first, second) = KEY.split_at(9);
    found(&with(format!("<a>{first}<!-- x -->{second}</a>")));
    found(&sales().with(&format!("customXml/{KEY}.xml"), "<a/>"));
    found(&sales().with(&format!("{KEY}/"), ""));

    let find = |bytes: &[u8]| {
        let mut found = false;
        every_text(bytes, &mut |text| found |= looks_like_a_key(text)).unwrap();
        found
    };
    // The remark of the whole package, as `zip -z` writes it.
    let mut bytes = sales().pack();
    let end = bytes.len();
    assert!(!find(&bytes));
    bytes[end - 2] = KEY.len() as u8;
    bytes.extend(KEY.bytes());
    assert!(find(&bytes));
}

/// Scenario: office-files: A part in UTF-16
#[test]
fn a_part_in_utf_16_is_read_like_any_other() {
    let runs = split("<r><t>", "</t></r>");
    let head = "<?xml version=\"1.0\" encoding=\"UTF-16\" standalone=\"yes\"?>";
    let text = format!("{head}<comments><text>{runs}</text></comments>");
    for bytes in [
        wide(&format!("\u{FEFF}{text}"), u16::to_le_bytes),
        wide(&format!("\u{FEFF}{text}"), u16::to_be_bytes),
        wide(&text, u16::to_le_bytes),
        wide(&text, u16::to_be_bytes),
    ] {
        found(&sales().with("xl/comments1.xml", bytes));
    }
    // The mark at the beginning of UTF-8 is no fault either.
    found(&sales().with("xl/comments1.xml", format!("\u{FEFF}<text>{runs}</text>")));
    let mut half = wide("\u{FEFF}<a/>", u16::to_le_bytes);
    half.push(b'<');
    assert_eq!(look(&sales().with("xl/comments1.xml", half)), (false, vec!["xl/comments1.xml".into()]));
}

/// Scenario: office-files: A part that is no good XML
#[test]
fn a_part_that_was_only_looked_over_raw_is_named() {
    let runs = split("<r><t>", "</t></r>");
    for (text, seen) in [
        (format!("<div><br>{KEY}</div>"), true),
        (format!("<text>{runs}"), false),
        // These bytes mean something else in the encoding that they name.
        (format!("<?xml version=\"1.0\" encoding=\"ISO-2022-JP\"?><text>{runs}</text>"), false),
        ("just words".to_owned(), false),
    ] {
        let parts = sales().with("xl/drawings/vmlDrawing1.vml", text.clone());
        assert_eq!(look(&parts), (seen, vec!["xl/drawings/vmlDrawing1.vml".into()]), "{text}");
    }
    // A folder has no bytes. One that has some is no folder.
    let parts = sales().with("xl/media/", "").with("xl/odd/", "words");
    assert_eq!(look(&parts).1, ["xl/odd/"]);
}

/// Scenario: office-files: A text with the name of a picture
#[test]
fn a_text_that_is_called_a_picture_is_looked_over() {
    let runs = split("<r><t>", "</t></r>");
    found(&sales().with("xl/media/image1.png", format!("<text>{runs}</text>")));
    let parts = sales().with("xl/media/image1.png", format!("password: {KEY}"));
    assert_eq!(look(&parts), (true, vec!["xl/media/image1.png".into()]));
    let nested = sales()
        .with("xl/media/image1.png", document(&format!("<w:p><w:r><w:t>{KEY}</w:t></w:r></w:p>")).pack());
    found(&nested);
    let long = "é".repeat(200);
    let parts = sales().with("xl/printerSettings/printerSettings1.bin", format!("a{long}{KEY}"));
    assert!(look(&parts).0);
    // Real ones pass, also if their first bytes say little.
    let jpeg = *b"\xFF\xD8\xFF\xE0\0\x10JFIF";
    let parts = sales()
        .with("xl/media/a.jpeg", jpeg)
        .with("xl/media/b.GIF", *b"GIF89a\x01\0\x01\0")
        .with("xl/media/c.emf", "");
    assert_eq!(look(&parts), (false, vec![]));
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
        .with("xl/fonts/font1.odttf", *b"\xFE\x01\xFD")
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

/// Scenario: office-files: A key with a look in the middle
#[test]
fn a_key_that_is_parted_in_any_way_is_found() {
    let (first, second) = KEY.split_at(9);
    let gone = |inner: &str| format!("<w:r>{inner}</w:r>");
    let del = |words: &str| format!("<w:delText>{words}</w:delText>");
    let word = |body: String| document(&format!("{PLAN}<w:p>{body}</w:p>"));
    // Something that stands between the two halves, or in the second one before its words.
    let between = |what: &str| word(format!("{}{what}{}", gone(&del(first)), gone(&del(second))));
    let inside =
        |what: &str| word(format!("{}{}", gone(&del(first)), gone(&format!("{what}{}", del(second)))));
    let bold = "<w:rPr><w:rFonts w:ascii=\"Arial\"/><w:b/></w:rPr>";
    let comment = |inner: String| sales().with("xl/comments1.xml", format!("<text>{inner}</text>"));
    let chart = |inner: String| {
        let chart = format!("<c:c xmlns:c=\"{CHART}\" xmlns:a=\"{DRAWING}\">{inner}</c:c>");
        sales().with("xl/charts/chart1.xml", chart)
    };
    let maths = "http://schemas.openxmlformats.org/officeDocument/2006/math";
    let maths = |inner: String| word(format!("<m:oMath xmlns:m=\"{maths}\">{inner}</m:oMath>"));
    let drawn =
        |inner: String| sales().with("xl/drawings/vmlDrawing1.vml", format!("<x><div>{inner}</div></x>"));
    let half = |n: usize, before: &str, after: &str| format!("{before}{}{after}", [first, second][n]);
    let cases = [
        ("a look in Word", inside(bold)),
        ("the end of a page", inside("<w:lastRenderedPageBreak/>")),
        (
            "the place of a picture",
            between("<w:r><w:drawing><w:align>to the left</w:align></w:drawing></w:r>"),
        ),
        ("runs in nothing", sales().with("customXml/item2.xml", format!("<a>{}</a>", split("<t>", "</t>")))),
        ("a soft hyphen", inside("<w:softHyphen/>")),
        ("white space of the file", between("\n  ")),
        ("white space in a run", inside("\n    ")),
        (
            "a mark for a comment",
            between("<w:commentRangeStart w:id=\"1\"/><w:r><w:commentReference w:id=\"1\"/></w:r>"),
        ),
        (
            "a text box",
            between(&format!(
                "<w:r><w:pict><w:txbxContent><w:p>{}</w:p></w:txbxContent></w:pict></w:r>",
                gone(&del("Tea"))
            )),
        ),
        (
            "a table in a text box",
            between(&format!(
                "<w:r><w:pict><w:txbxContent><w:tbl><w:tr><w:tc><w:p>{}</w:p></w:tc></w:tr></w:tbl></w:txbxContent></w:pict></w:r>",
                gone(&del("Tea"))
            )),
        ),
        ("words that are gone", {
            let del = "<w:del><w:r><w:delText> or not </w:delText></w:r></w:del>";
            sales().with(
                "word/comments.xml",
                story(
                    "comments",
                    &format!(
                        "<w:p>{}{del}{}</w:p>",
                        half(0, "<w:r><w:t>", "</w:t></w:r>"),
                        half(1, "<w:r><w:t>", "</w:t></w:r>")
                    ),
                ),
            )
        }),
        ("a help for reading", {
            let help = "<rPh sb=\"0\" eb=\"1\"><t>a b</t></rPh>";
            comment(format!("{}{help}{}", half(0, "<r><t>", "</t></r>"), half(1, "<r><t>", "</t></r>")))
        }),
        ("a hyphen of its own", {
            let parts: Vec<String> = KEY.split('-').map(del).collect();
            word(gone(&parts.join("<w:noBreakHyphen/>")))
        }),
        ("a hyphen as a symbol", {
            let parts: Vec<String> = KEY.split('-').map(del).collect();
            word(gone(&parts.join("<w:sym w:font=\"Symbol\" w:char=\"F02D\"/>")))
        }),
        ("a look in Excel", comment(split("<r><rPr><b/></rPr><t>", "</t></r>"))),
        ("a look in a chart", chart(format!("<a:p>{}</a:p>", split("<a:r><a:rPr/><a:t>", "</a:t></a:r>")))),
        ("mathematics", maths(split("<m:r><m:rPr><m:sty m:val=\"p\"/></m:rPr><m:t>", "</m:t></m:r>"))),
        ("fonts in an old drawing", drawn(split("<font face=\"Arial\">", "</font>"))),
        // Joined with the word before it, this would look like no key.
        ("behind a word", word(format!("{}{}", gone(&del("Key")), gone(&del(KEY))))),
        ("before a word", word(format!("{}{}", gone(&del(KEY)), gone(&del("is it"))))),
        ("in a table", {
            let runs = format!("{}{}", gone(&del(first)), gone(&format!("{bold}{}", del(second))));
            document(&format!("{PLAN}<w:tbl><w:tr><w:tc><w:p>{runs}</w:p></w:tc></w:tr></w:tbl>"))
        }),
        (
            "a name and a tab",
            word(format!("{}{}", gone(&del("Password")), gone("<w:tab/><w:delText>tea-4-boxes</w:delText>"))),
        ),
        (
            "in a very long line",
            word(format!(
                "{}{}{}{}",
                gone(&del(&"tea ".repeat(262_142))),
                gone(&del(first)),
                gone(&del(second)),
                gone(&del(&"milk ".repeat(300_000)))
            )),
        ),
    ];
    let missed: Vec<&str> =
        cases.iter().filter(|(_, parts)| look(parts) != (true, vec![])).map(|(what, _)| *what).collect();
    assert_eq!(missed, Vec::<&str>::new());
    // The words before a tracked change and after it are both looked at.
    let run = |n: usize| half(n, "<w:r><w:t>", "</w:t></w:r>");
    let change = |put: &str, took: &str| {
        let line = format!("{}<w:ins>{put}</w:ins><w:del>{took}</w:del>.", gone(&del("See ")));
        document(PLAN).with("word/footnotes.xml", story("footnotes", &format!("<w:p>{line}</w:p>")))
    };
    let tea = "<w:r><w:t>tea</w:t></w:r>";
    let took = format!("{}{}", gone(&del(first)), gone(&del(second)));
    assert!(
        look(&change(tea, &took)).0 && look(&change(&format!("{}{}", run(0), run(1)), &gone(&del("tea")))).0
    );
    let moved = |from: &str, to: &str| {
        let line = format!("{}<w:{to}>{tea}</w:{to}><w:{from}>{}</w:{from}>", run(0), run(1));
        document(PLAN).with("word/footnotes.xml", story("footnotes", &format!("<w:p>{line}</w:p>")))
    };
    assert!(look(&moved("moveFrom", "moveTo")).0 && look(&moved("del", "ins")).0);
    let from =
        format!("<w:p>{}<w:moveFrom><w:r><w:t> or not </w:t></w:r></w:moveFrom>{}</w:p>", run(0), run(1));
    assert!(look(&document(PLAN).with("word/footnotes.xml", story("footnotes", &from))).0);
    // In a table too, where the words of a paragraph go into the row.
    let cell = |inner: &str| format!("<w:tc><w:p>{inner}</w:p></w:tc>");
    let was = "<w:ins><w:r><w:t>secret-less</w:t></w:r></w:ins><w:del><w:r><w:delText>tea-4-boxes</w:delText></w:r></w:del>";
    let row = format!("<w:tbl><w:tr>{}{}</w:tr></w:tbl>", cell("<w:r><w:t>Password</w:t></w:r>"), cell(was));
    let parts = document(PLAN).with("word/footnotes.xml", story("footnotes", &row));
    assert!(look(&parts).0);
    let seen = lines(&parts);
    assert!(
        seen.contains(&"Password | secret-less |".into())
            && seen.contains(&"Password | tea-4-boxes |".into()),
        "{seen:?}"
    );
    // Two paragraphs, two rows and two lines are still not one word.
    for apart in [
        split("<w:p><w:r><w:rPr><w:b/></w:rPr><w:delText>", "</w:delText></w:r></w:p>"),
        format!("<w:p><w:r>{}<w:br/>{}</w:r></w:p>", del(first), del(second)),
        split("<w:tbl><w:tr><w:tc><w:p><w:r><w:delText>", "</w:delText></w:r></w:p></w:tc></w:tr></w:tbl>"),
    ] {
        assert_eq!(look(&document(&format!("{PLAN}{apart}"))), (false, vec![]));
    }
}
