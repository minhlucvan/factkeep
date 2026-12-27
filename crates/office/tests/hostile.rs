//! Files that are old, locked, broken or built to do harm.

mod files;

use factkeep_office::{Edit, Refusal, Value, card, change, read};
use files::{
    PLAN, Parts, document, on_slide, presentation, refusal, refused, sales, set, shape, words, workbook,
};

fn unread(parts: &Parts) -> String {
    refusal(read(&parts.pack()).map(|_| ()))
}

/// An old Office file is a small file system, which has its names in UTF-16.
fn old_file(name: &str) -> Vec<u8> {
    let mut bytes = b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1".to_vec();
    bytes.extend([0; 512]);
    bytes.extend(name.encode_utf16().flat_map(u16::to_le_bytes));
    bytes.extend([0; 64]);
    bytes
}

/// Scenario: office-files: The file cannot be read
#[test]
fn what_cannot_be_read_has_a_card_with_the_reason() {
    for bytes in [&b""[..], b"PK", b"hello", b"%PDF-1.7", &Parts(vec![]).with("a.txt", "a").pack()] {
        let card = card(bytes);
        assert_eq!((card.kind, card.pieces), (None, 0));
        assert!(card.unreadable.unwrap().to_string().contains(": "));
    }
    let broken = sales().with("xl/worksheets/sheet1.xml", "<worksheet>");
    let card = card(&broken.pack());
    assert_eq!(card.kind.unwrap().to_string(), "Excel");
    assert!(card.unreadable.unwrap().to_string().contains("`xl/worksheets/sheet1.xml`"));
}

/// Scenario: office-files: Signed, locked and old files
#[test]
fn signed_locked_and_old_files_are_refused() {
    let edit = [set("May", "B7", Value::Number(1.0))];
    let refuse = |bytes: &[u8]| change(bytes, &edit).unwrap_err();
    assert_eq!(refuse(&sales().with("_xmlsignatures/origin.sigs", "").pack()), Refusal::Signed);
    assert_eq!(refuse(&old_file("EncryptedPackage")), Refusal::Locked);
    assert!(refuse(&old_file("WordDocument")).to_string().contains(".docx"));
    assert!(refuse(&old_file("Workbook")).to_string().contains(".xlsx"));
    assert!(refuse(&old_file("PowerPoint Document")).to_string().contains(".pptx"));
    let mut locked = sales().pack();
    locked[6] |= 1;
    assert!(matches!(refuse(&locked), Refusal::Broken { .. } | Refusal::Locked));
}

/// Scenario: office-files: The file would unpack to too much
#[test]
fn a_file_that_unpacks_to_too_much_is_refused() {
    let mut bytes = sales().pack();
    let list = bytes.windows(4).position(|found| found == b"PK\x01\x02").unwrap();
    bytes[list + 24..list + 28].copy_from_slice(&u32::to_le_bytes(300 << 20));
    assert!(matches!(read(&bytes).unwrap_err(), Refusal::TooLarge(_)));
    let many = (0..10_001).fold(document(PLAN), |mut parts, at| {
        parts.0.push((format!("a/{at}"), vec![]));
        parts
    });
    assert!(unread(&many).contains("10,000 parts"));
}

/// Scenario: office-files: Names that deceive
#[test]
fn names_that_deceive_are_refused() {
    let twice = |name: &str| {
        let mut parts = sales();
        parts.0.push((name.into(), b"<x/>".to_vec()));
        unread(&parts)
    };
    assert!(twice("xl/workbook.xml").contains("twice"));
    assert!(twice("XL/Workbook.xml").contains("twice"));
    for name in ["../a.xml", "/a.xml", "a/../../b", "a\\b", "C:/a", "a//b", "./a", "a\0b", ""] {
        assert!(twice(name).contains("name"), "{name:?}");
    }
    let away = sales().replaced("xl/_rels/workbook.xml.rels", "worksheets/sheet1.xml", "../../etc/passwd");
    assert!(unread(&away).contains("leads out"));
}

/// The list at the end and the parts themselves must tell the same, or two programs see two files.
#[test]
fn a_list_that_differs_from_the_parts_is_refused() {
    let good = document(PLAN).pack();
    read(&good).unwrap();
    let spoil = |spoil: &dyn Fn(&mut Vec<u8>)| {
        let mut bytes = good.clone();
        spoil(&mut bytes);
        assert!(matches!(read(&bytes), Err(Refusal::Broken { .. } | Refusal::NotOffice)));
    };
    let list = good.windows(4).position(|found| found == b"PK\x01\x02").unwrap();
    spoil(&|bytes| bytes[30] = b'X');
    spoil(&|bytes| bytes[list + 46] = b'X');
    spoil(&|bytes| bytes[list + 42] = 9);
    spoil(&|bytes| bytes.push(0));
    spoil(&|bytes| bytes.insert(0, 0));
    spoil(&|bytes| bytes.truncate(good.len() - 1));
    spoil(&|bytes| {
        let at = bytes.windows(11).position(|found| found == b"Weekly plan").unwrap();
        bytes[at] = b'w';
    });
}

/// Scenario: office-files: Deep or foreign XML
#[test]
fn deep_or_foreign_xml_is_refused() {
    let main = |text: &str| unread(&document("").with("word/document.xml", text));
    let own = "<!DOCTYPE d [<!ENTITY a \"aaaa\"><!ENTITY b \"&a;&a;\">]><d>&b;</d>";
    assert!(main(own).contains("document type"));
    assert!(main("<d>&own;</d>").contains("entity"));
    assert!(main(&"<d>".repeat(100_000)).contains("deep"));
    assert!(
        main(&format!("<d{}/>", (0..300).map(|at| format!(" a{at}=\"\"")).collect::<String>()))
            .contains("attributes")
    );
    let mut utf16 = vec![0xFF, 0xFE];
    utf16.extend("<d/>".encode_utf16().flat_map(u16::to_le_bytes));
    assert!(unread(&document("").with("word/document.xml", utf16)).contains("UTF-8"));
    assert!(main("<?xml version=\"1.0\" encoding=\"windows-1252\"?><d/>").contains("UTF-8"));
}

/// Spoils the package and the insides of its parts in many ways. Reading and changing must always give an answer.
fn spoil(parts: &Parts, edit: Edit) {
    let mut state = 1u64;
    let mut random = |below: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % below as u64) as usize
    };
    let edit = [edit];
    let good = parts.pack();
    change(&good, &edit).expect("the file is good before it is spoilt");
    for end in (0..good.len()).step_by(7) {
        assert!(change(&good[..end], &edit).is_err());
    }
    let mut answers = 0;
    for _ in 0..4_000 {
        // Spoil the package itself.
        let mut bytes = good.clone();
        let at = random(bytes.len());
        bytes[at] = random(256) as u8;
        answers += usize::from(change(&bytes, &edit).is_ok());
        card(&bytes);
        // Spoil the inside of a part, with a sum that fits.
        let mut spoilt = parts.clone();
        let part = random(spoilt.0.len());
        let content = &mut spoilt.0[part].1;
        let (at, other) = (random(content.len()), random(content.len()));
        match random(4) {
            0 => content[at] = b"<>/\"&= 0"[random(8)],
            1 => content.truncate(at),
            2 => drop(content.drain(at.min(other)..at.max(other))),
            _ => {
                let copy = content[at.min(other)..at.max(other)].to_vec();
                content.splice(at..at, copy);
            }
        }
        answers += usize::from(change(&spoilt.pack(), &edit).is_ok());
    }
    assert!(answers > 0, "every spoilt file was refused, so this tried too little");
}

/// Scenario: office-files: Broken bytes
#[test]
fn a_broken_workbook_never_panics() {
    let parts = workbook(&[("May", files::MAY)]);
    let parts = parts.replaced("xl/worksheets/sheet1.xml", "<drawing r:id=\"r1\"/>", "");
    spoil(&parts, set("May", "B7", Value::Number(1.0)));
}

/// Scenario: office-files: Broken bytes
#[test]
fn a_broken_document_never_panics() {
    spoil(&document(PLAN), words("40 boxes", "55 boxes"));
}

/// Scenario: office-files: Broken bytes
#[test]
fn a_broken_presentation_never_panics() {
    let slide = shape("title", &["<a:r><a:t>We need </a:t></a:r><a:r><a:t>40 boxes</a:t></a:r>"]);
    spoil(&presentation(&[&slide]), on_slide(1, "40 boxes", "55 boxes"));
}

#[test]
fn an_edit_of_the_wrong_kind_is_refused() {
    assert!(refused(&document(PLAN), &[set("May", "B7", Value::Empty)]).contains("a file for Word"));
}
