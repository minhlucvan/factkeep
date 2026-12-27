// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-DTeWTF4I.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-BPWyhhIC.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-BPWyhhIC.css", include_bytes!("main-BPWyhhIC.css"), include_bytes!("main-BPWyhhIC.css.gz")),
    ("main-DTeWTF4I.js", include_bytes!("main-DTeWTF4I.js"), include_bytes!("main-DTeWTF4I.js.gz")),
];
