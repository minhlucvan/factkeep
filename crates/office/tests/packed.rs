//! Files that another program packed: Python wrote both from the invented files of these tests.

mod files;

use factkeep_office::{Value, change};
use files::{lines, set, words};

/// A program that cannot go back in its file writes the sizes behind the bytes of each part.
#[test]
fn sizes_behind_the_bytes_are_understood() {
    let old = include_bytes!("files/streamed.docx");
    let new = change(old, &[words("40 boxes", "55 boxes")]).unwrap().bytes;
    assert_eq!(lines(&new)[1], "paragraph 2: Order 55 boxes of milk & tea.");
}

#[test]
#[ignore = "waits for the owner's yes to `miniz_oxide`: see design.md of read-and-change-office-files"]
fn packed_parts_are_read_and_written() {
    let old = include_bytes!("files/packed.xlsx");
    let new = change(old, &[set("May", "B7", Value::Number(443.0))]).unwrap().bytes;
    assert!(lines(&new).contains(&"May!B7: 443".to_owned()));
}
