//! Files that another program packed: Python wrote both from the invented files of these tests.

mod files;

use factkeep_office::{Value, change, read};
use files::{lines, set, words};

/// A program that cannot go back in its file writes the sizes behind the bytes of each part.
#[test]
fn sizes_behind_the_bytes_are_understood() {
    let old = include_bytes!("files/streamed.docx");
    let new = change(old, &[words("40 boxes", "55 boxes")]).unwrap().bytes;
    assert_eq!(lines(&new)[1], "paragraph 2: Order 55 boxes of milk & tea.");
}

#[test]
fn packed_parts_are_read_and_written() {
    let old = include_bytes!("files/packed.xlsx");
    let new = change(old, &[set("May", "B7", Value::Number(443.0))]).unwrap().bytes;
    assert!(lines(&new).contains(&"May!B7: 443".to_owned()));
    // The changed part is packed again, so the file does not grow much.
    assert!(new.len() < old.len() + 200, "{} became {}", old.len(), new.len());
}

/// The file with another size for its sheet, in the head of the part and in the list.
fn with_size(change: impl Fn(u32) -> u32) -> Vec<u8> {
    let mut bytes = include_bytes!("files/packed.xlsx").to_vec();
    let name = b"xl/worksheets/sheet1.xml";
    let found: Vec<usize> = (0..bytes.len()).filter(|at| bytes[*at..].starts_with(name)).collect();
    assert_eq!(found.len(), 2);
    for at in [found[0] - 30 + 22, found[1] - 46 + 24] {
        let old = u32::from_le_bytes(bytes[at..at + 4].try_into().expect("four bytes"));
        bytes[at..at + 4].copy_from_slice(&change(old).to_le_bytes());
    }
    bytes
}

/// Scenario: office-files: The file would unpack to too much
#[test]
fn a_part_that_unpacks_to_more_or_less_than_it_says_is_refused() {
    read(&with_size(|size| size)).unwrap();
    for size in [with_size(|size| size - 1), with_size(|size| size + 1), with_size(|_| 0), with_size(|_| 9)] {
        let refusal = read(&size).unwrap_err().to_string();
        assert!(refusal.contains("cannot be unpacked"), "{refusal}");
    }
    let refusal = read(&with_size(|_| 100 << 20)).unwrap_err().to_string();
    assert!(refusal.contains("200 times"), "{refusal}");
}

#[test]
fn spoilt_packed_bytes_never_panic() {
    let good = include_bytes!("files/packed.xlsx");
    for at in 0..good.len() {
        for flip in [1, 0x80, 0xFF] {
            let mut bytes = good.to_vec();
            bytes[at] ^= flip;
            let _ = change(&bytes, &[set("May", "B7", Value::Number(443.0))]);
        }
    }
}
