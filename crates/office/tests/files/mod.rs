//! Invented Office files, and a ZIP writer and reader of their own, so that a mistake in the crate cannot hide here.
#![allow(dead_code, reason = "each test program uses only a part of this")]

use factkeep_office::{Edit, Refusal, Value, change, read};

pub const HEAD: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
const OFFICE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const SHEETS: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const WORDS: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const SLIDES: &str = "http://schemas.openxmlformats.org/presentationml/2006/main";
const DRAWING: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const MIXED: &str = "http://schemas.openxmlformats.org/markup-compatibility/2006";

/// The parts of a package, in the order they lie there.
#[derive(Clone)]
pub struct Parts(pub Vec<(String, Vec<u8>)>);

impl Parts {
    /// Puts a part in, or replaces it.
    pub fn with(mut self, name: &str, content: impl Into<Vec<u8>>) -> Self {
        let content = content.into();
        match self.0.iter_mut().find(|(known, _)| known == name) {
            Some((_, old)) => *old = content,
            None => self.0.push((name.into(), content)),
        }
        self
    }

    /// Replaces words in a part. They must be there.
    pub fn replaced(self, name: &str, old: &str, new: &str) -> Self {
        let text = String::from_utf8(self.get(name).to_vec()).expect("an XML part");
        assert!(text.contains(old), "{name} has no {old}");
        self.with(name, text.replace(old, new))
    }

    pub fn get(&self, name: &str) -> &[u8] {
        &self.0.iter().find(|(known, _)| known == name).unwrap_or_else(|| panic!("no part {name}")).1
    }

    pub fn text(&self, name: &str) -> String {
        String::from_utf8(self.get(name).to_vec()).expect("an XML part")
    }

    pub fn pack(&self) -> Vec<u8> {
        self.pack_by(0, &|content| content.to_vec())
    }

    /// Packs each part in this way, which has a number in a ZIP.
    pub fn pack_by(&self, method: u16, small: &dyn Fn(&[u8]) -> Vec<u8>) -> Vec<u8> {
        let mut out = Vec::new();
        let mut list = Vec::new();
        for (name, content) in &self.0 {
            let at = out.len() as u32;
            let packed = small(content);
            let mut shared = Vec::new();
            for value in [20u16, 0, method, 0x6C21, 0x5D9B] {
                shared.extend(value.to_le_bytes());
            }
            for value in [crc(content), packed.len() as u32, content.len() as u32] {
                shared.extend(value.to_le_bytes());
            }
            shared.extend((name.len() as u16).to_le_bytes());
            out.extend(b"PK\x03\x04");
            out.extend(&shared);
            out.extend(4u16.to_le_bytes());
            out.extend(name.as_bytes());
            // A field that no reader knows, to see that it stays.
            out.extend(b"\xFE\xCA\x00\x00");
            out.extend(&packed);
            list.extend(b"PK\x01\x02\x14\x00");
            list.extend(&shared);
            list.extend([0; 12]);
            list.extend(at.to_le_bytes());
            list.extend(name.as_bytes());
        }
        let (at, count) = (out.len() as u32, self.0.len() as u16);
        out.extend(&list);
        out.extend(b"PK\x05\x06\0\0\0\0");
        out.extend(count.to_le_bytes());
        out.extend(count.to_le_bytes());
        out.extend((list.len() as u32).to_le_bytes());
        out.extend(at.to_le_bytes());
        out.extend([0, 0]);
        out
    }

    /// Reads a package whose parts are not packed.
    pub fn unpack(bytes: &[u8]) -> Self {
        let two = |at: usize| usize::from(u16::from_le_bytes([bytes[at], bytes[at + 1]]));
        let four = |at: usize| two(at) + (two(at + 2) << 16);
        let end = bytes.len() - 22;
        assert_eq!(&bytes[end..end + 4], b"PK\x05\x06");
        let mut at = four(end + 16);
        let mut parts = Vec::new();
        for _ in 0..two(end + 10) {
            assert_eq!(&bytes[at..at + 4], b"PK\x01\x02");
            assert_eq!(two(at + 10), 0, "this reader knows no packed parts");
            let (size, name, local) = (four(at + 24), two(at + 28), four(at + 42));
            let start = local + 30 + two(local + 26) + two(local + 28);
            let content = bytes[start..start + size].to_vec();
            assert_eq!(crc(&content) as usize, four(at + 16));
            assert_eq!(crc(&content) as usize, four(local + 14));
            parts
                .push((String::from_utf8(bytes[at + 46..at + 46 + name].to_vec()).expect("a name"), content));
            at += 46 + name + two(at + 30) + two(at + 32);
        }
        assert_eq!(at, end);
        Self(parts)
    }

    /// The names of the parts that differ. Both must have the same parts in the same order.
    pub fn differing(&self, other: &Self) -> Vec<String> {
        let names = |parts: &Self| parts.0.iter().map(|(name, _)| name.clone()).collect::<Vec<_>>();
        assert_eq!(names(self), names(other));
        self.0.iter().zip(&other.0).filter(|(a, b)| a.1 != b.1).map(|(a, _)| a.0.clone()).collect()
    }
}

/// The slow way to count it, bit by bit.
pub fn crc(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0, |sum, byte| {
        (0..8).fold(sum ^ u32::from(*byte), |sum, _| (sum >> 1) ^ (0xEDB8_8320 & (sum & 1).wrapping_neg()))
    })
}

/// A list of links. Each has an id, a kind and a target. A target with `!` before it is outside.
pub fn links(links: &[(&str, &str, &str)]) -> String {
    let links: String = links
        .iter()
        .map(|(id, kind, target)| {
            let (target, mode) = match target.strip_prefix('!') {
                Some(target) => (target, " TargetMode=\"External\""),
                None => (*target, ""),
            };
            format!("<Relationship Id=\"{id}\" Type=\"{OFFICE}/{kind}\" Target=\"{target}\"{mode}/>")
        })
        .collect();
    format!(
        "{HEAD}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">{links}</Relationships>"
    )
}

fn package(main: &str, family: &str) -> Parts {
    let types = format!(
        "{HEAD}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
         <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
         <Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/{main}\" \
         ContentType=\"application/vnd.openxmlformats-officedocument.{family}.main+xml\"/></Types>"
    );
    Parts(Vec::new())
        .with("[Content_Types].xml", types)
        .with(
            "_rels/.rels",
            links(&[("r1", "officeDocument", main), ("r2", "customXml", "customXml/item1.xml")]),
        )
        .with(
            "customXml/item1.xml",
            "<invented xmlns=\"urn:invented\">a part that nobody here knows</invented>",
        )
}

/// A workbook. Each sheet has a name and what stands in its `worksheet`.
///
/// Looks: 1 bold, 2 a date, 3 a time, 4 a date of its own, 5 hours that go on, 6 a colour and words only.
/// Shared words: 0 "Tea", 1 "Sold", 2 "Green tea" in two looks.
pub fn workbook(sheets: &[(&str, &str)]) -> Parts {
    let mut parts = package("xl/workbook.xml", "spreadsheetml.sheet");
    let mut list = String::new();
    let mut targets = vec![("s1".to_owned(), "styles", "styles.xml".to_owned())];
    targets.push(("s2".into(), "sharedStrings", "sharedStrings.xml".into()));
    for (index, (name, inner)) in sheets.iter().enumerate() {
        let number = index + 1;
        let (name, state) = name.strip_prefix('-').map_or((*name, ""), |name| (name, " state=\"hidden\""));
        list += &format!("<sheet name=\"{name}\" sheetId=\"{number}\"{state} r:id=\"r{number}\"/>");
        targets.push((format!("r{number}"), "worksheet", format!("worksheets/sheet{number}.xml")));
        parts = parts.with(
            &format!("xl/worksheets/sheet{number}.xml"),
            format!("{HEAD}<worksheet xmlns=\"{SHEETS}\" xmlns:r=\"{OFFICE}\">{inner}</worksheet>"),
        );
    }
    let targets: Vec<_> =
        targets.iter().map(|(id, kind, target)| (id.as_str(), *kind, target.as_str())).collect();
    parts
        .with(
            "xl/workbook.xml",
            format!(
                "{HEAD}<workbook xmlns=\"{SHEETS}\" xmlns:r=\"{OFFICE}\"><workbookPr/><sheets>{list}</sheets>\
                 <definedNames><definedName name=\"best\">May!$B$7</definedName></definedNames></workbook>"
            ),
        )
        .with("xl/_rels/workbook.xml.rels", links(&targets))
        .with(
            "xl/sharedStrings.xml",
            format!(
                "{HEAD}<sst xmlns=\"{SHEETS}\"><si><t>Tea</t></si><si><t>Sold</t></si><si><r><rPr><b/></rPr>\
                 <t>Green</t></r><r><t xml:space=\"preserve\"> tea</t></r><rPh sb=\"0\" eb=\"1\"><t>no</t></rPh></si></sst>"
            ),
        )
        .with(
            "xl/styles.xml",
            format!(
                "{HEAD}<styleSheet xmlns=\"{SHEETS}\"><numFmts count=\"3\">\
                 <numFmt numFmtId=\"164\" formatCode=\"dd/mm/yyyy\\ hh:mm\"/><numFmt numFmtId=\"165\" formatCode=\"[h]:mm\"/>\
                 <numFmt numFmtId=\"166\" formatCode=\"[Red]0.0&quot; days&quot;\"/></numFmts>\
                 <cellStyleXfs count=\"1\"><xf numFmtId=\"14\"/></cellStyleXfs><cellXfs count=\"7\"><xf numFmtId=\"0\"/>\
                 <xf numFmtId=\"0\" fontId=\"1\"/><xf numFmtId=\"14\"/><xf numFmtId=\"21\"/><xf numFmtId=\"164\"/>\
                 <xf numFmtId=\"165\"/><xf numFmtId=\"166\"/></cellXfs></styleSheet>"
            ),
        )
}

/// A small sheet of sales with a total, and a chart beside it.
pub const MAY: &str = "<dimension ref=\"A1:B12\"/><cols><col min=\"3\" max=\"3\" width=\"9\" style=\"1\"/></cols>\
    <sheetData><row r=\"1\" spans=\"1:2\"><c r=\"A1\" t=\"s\"><v>0</v></c><c r=\"B1\" t=\"s\"><v>1</v></c></row>\
    <row r=\"6\"><c r=\"A6\" t=\"s\"><v>2</v></c><c r=\"B6\" s=\"1\"><v>760</v></c></row>\
    <row r=\"7\" spans=\"1:2\"><c r=\"A7\" t=\"inlineStr\"><is><t>Mint &amp; lemon</t></is></c><c r=\"B7\" s=\"1\"><v>440</v></c></row>\
    <row r=\"9\" s=\"1\" customFormat=\"1\"/>\
    <row r=\"12\"><c r=\"A12\" t=\"inlineStr\"><is><t>Total</t></is></c><c r=\"B12\"><f>SUM(B2:B11)</f><v>1200</v></c></row></sheetData>\
    <conditionalFormatting sqref=\"B2:B9\"><cfRule type=\"cellIs\" priority=\"1\" operator=\"lessThan\"><formula>50</formula></cfRule></conditionalFormatting>\
    <drawing r:id=\"r1\"/>";

/// The sales with their chart, and a second sheet that takes the total.
pub fn sales() -> Parts {
    let year = "<sheetData><row r=\"1\"><c r=\"A1\" t=\"str\"><f>\"Sum \"&amp;May!B12</f><v>Sum 1200</v></c></row></sheetData>";
    workbook(&[("May", MAY), ("-Year", year)])
        .with("xl/worksheets/_rels/sheet1.xml.rels", links(&[("r1", "drawing", "../drawings/drawing1.xml")]))
        .with("xl/drawings/drawing1.xml", "<d xmlns=\"urn:invented\"/>")
        .with("xl/drawings/_rels/drawing1.xml.rels", links(&[("r1", "chart", "../charts/chart1.xml")]))
        .with("xl/charts/chart1.xml", "<c xmlns=\"urn:invented\">440</c>")
}

/// A document with this body.
pub fn document(body: &str) -> Parts {
    package("word/document.xml", "wordprocessingml.document")
        .with("word/document.xml", story("document", &format!("<w:body>{body}<w:sectPr/></w:body>")))
        .with("word/_rels/document.xml.rels", links(&[("r1", "styles", "styles.xml")]))
        .with(
            "word/styles.xml",
            story(
                "styles",
                "<w:style w:type=\"paragraph\" w:styleId=\"berschrift1\"><w:name w:val=\"heading 1\"/></w:style>\
                 <w:style w:type=\"paragraph\" w:styleId=\"Own\"><w:name w:val=\"Own\"/><w:basedOn w:val=\"berschrift1\"/></w:style>",
            ),
        )
}

/// A part of a document, with this root.
pub fn story(root: &str, inner: &str) -> String {
    format!(
        "{HEAD}<w:{root} xmlns:w=\"{WORDS}\" xmlns:r=\"{OFFICE}\" xmlns:mc=\"{MIXED}\">{inner}</w:{root}>"
    )
}

/// A plan in which Word split "40 boxes" into three runs with two looks.
pub const PLAN: &str = "<w:p><w:pPr><w:pStyle w:val=\"berschrift1\"/></w:pPr><w:r><w:t>Weekly plan</w:t></w:r></w:p>\
    <w:p w:rsidR=\"00A1\"><w:pPr><w:jc w:val=\"both\"/></w:pPr><w:r><w:t xml:space=\"preserve\">Order </w:t></w:r>\
    <w:bookmarkStart w:id=\"7\" w:name=\"a\"/><w:r w:rsidR=\"00B1\"><w:rPr><w:b/></w:rPr><w:t>4</w:t></w:r><w:r w:rsidR=\"00B2\"><w:t>0 bo</w:t></w:r>\
    <w:bookmarkEnd w:id=\"7\"/><w:proofErr w:type=\"spellStart\"/><w:r w:rsidR=\"00C3\"><w:t>xes of milk &amp; tea.</w:t></w:r></w:p>";

/// A presentation. The first slide of the show is the last one given, to tell the show from the names of the parts.
pub fn presentation(slides: &[&str]) -> Parts {
    let count = slides.len();
    let mut parts = package("ppt/presentation.xml", "presentationml.presentation");
    let mut targets = Vec::new();
    let mut show = String::new();
    for index in 0..count {
        let part = (index + count - 1) % count + 1;
        show += &format!("<p:sldId id=\"{}\" r:id=\"r{part}\"/>", 256 + index);
        targets.push((format!("r{part}"), format!("slides/slide{part}.xml")));
    }
    for (index, slide) in slides.iter().enumerate() {
        parts = parts.with(
            &format!("ppt/slides/slide{}.xml", index + 1),
            format!(
                "{HEAD}<p:sld xmlns:p=\"{SLIDES}\" xmlns:a=\"{DRAWING}\" xmlns:r=\"{OFFICE}\" xmlns:mc=\"{MIXED}\"><p:cSld><p:spTree>{slide}</p:spTree></p:cSld></p:sld>"
            ),
        );
    }
    let targets: Vec<_> =
        targets.iter().map(|(id, target)| (id.as_str(), "slide", target.as_str())).collect();
    parts
        .with(
            "ppt/presentation.xml",
            format!(
                "{HEAD}<p:presentation xmlns:p=\"{SLIDES}\" xmlns:r=\"{OFFICE}\"><p:sldIdLst>{show}</p:sldIdLst></p:presentation>"
            ),
        )
        .with("ppt/_rels/presentation.xml.rels", links(&targets))
}

/// A shape with paragraphs, each given as its runs. A kind makes it a title.
pub fn shape(kind: &str, paragraphs: &[&str]) -> String {
    let kind = if kind.is_empty() { String::new() } else { format!("<p:ph type=\"{kind}\"/>") };
    let paragraphs: String = paragraphs.iter().map(|runs| format!("<a:p>{runs}</a:p>")).collect();
    format!(
        "<p:sp><p:nvSpPr><p:nvPr>{kind}</p:nvPr></p:nvSpPr><p:txBody><a:bodyPr/>{paragraphs}</p:txBody></p:sp>"
    )
}

/// The pieces of a file, one per line: `May!B7: 440`.
pub fn lines(bytes: &[u8]) -> Vec<String> {
    let read = read(bytes).unwrap_or_else(|refusal| panic!("{refusal}"));
    read.text.iter().map(|piece| format!("{}: {}", piece.place, piece.content)).collect()
}

pub fn set(sheet: &str, cell: &str, value: Value) -> Edit {
    Edit::Cell { sheet: sheet.into(), cell: cell.parse().expect("a cell"), value }
}

pub fn words(old: &str, new: &str) -> Edit {
    Edit::Words { old: old.into(), new: new.into(), suggest: None }
}

pub fn on_slide(slide: u32, old: &str, new: &str) -> Edit {
    Edit::SlideWords { slide, old: old.into(), new: new.into() }
}

/// Changes a file, and gives the names of the parts that differ with the new parts.
pub fn changed(parts: &Parts, edits: &[Edit]) -> (Vec<String>, Parts) {
    let done = change(&parts.pack(), edits).unwrap_or_else(|refusal| panic!("{refusal}"));
    let new = Parts::unpack(&done.bytes);
    (parts.differing(&new), new)
}

/// The message of a change that must be refused.
pub fn refused(parts: &Parts, edits: &[Edit]) -> String {
    refusal(change(&parts.pack(), edits).map(|_| ()))
}

pub fn refusal(result: Result<(), Refusal>) -> String {
    result.expect_err("this must be refused").to_string()
}
