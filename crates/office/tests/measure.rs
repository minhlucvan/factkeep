//! How much time and memory one large file takes. It is no check: the numbers go into `verification.md`.
//!
//! ```bash
//! cargo test --release -p factkeep-office --test measure --no-run
//! FILE=large.xlsx DO=change /usr/bin/time -l target/release/deps/measure-… --ignored
//! ```

mod files;

use std::time::Instant;

use factkeep_office::{Refusal, Value, change, every_text, read, read_with_print};
use files::{on_slide, set, words};

#[test]
#[ignore = "it needs a file, and only shows numbers"]
fn one_file() {
    let bytes = std::fs::read(std::env::var("FILE").expect("a file")).expect("its bytes");
    let start = Instant::now();
    let done: Result<usize, Refusal> = if std::env::var("DO").is_ok_and(|what| what == "look") {
        let mut seen = 0;
        every_text(&bytes, &mut |text| seen += text.len()).map(|_| seen)
    } else if std::env::var("DO").is_ok_and(|what| what == "change") {
        let edit = match read(&bytes[..]).map(|reading| reading.card.kind) {
            Ok(Some(factkeep_office::Kind::Word)) => words("only here", "here only"),
            Ok(Some(factkeep_office::Kind::PowerPoint)) => on_slide(1, "only here", "here only"),
            _ => set("S", "A1", Value::Number(443.0)),
        };
        change(&bytes, &[edit]).map(|done| done.bytes.len())
    } else if std::env::var("DO").is_ok_and(|what| what == "print") {
        read_with_print(&bytes).map(|(reading, print)| {
            println!("told apart: {}", print.is_some());
            reading.text.len()
        })
    } else {
        read(&bytes).map(|reading| reading.text.len())
    };
    println!("{done:?} in {:?}", start.elapsed());
}
