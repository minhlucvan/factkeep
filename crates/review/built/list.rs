// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-KbQGlLfE.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-BOjSSPE9.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-BOjSSPE9.css", include_bytes!("main-BOjSSPE9.css"), include_bytes!("main-BOjSSPE9.css.gz")),
    ("main-KbQGlLfE.js", include_bytes!("main-KbQGlLfE.js"), include_bytes!("main-KbQGlLfE.js.gz")),
];
