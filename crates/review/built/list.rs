// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-Dr-GSSN9.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-CMcGutQ5.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-CMcGutQ5.css", include_bytes!("main-CMcGutQ5.css"), include_bytes!("main-CMcGutQ5.css.gz")),
    ("main-Dr-GSSN9.js", include_bytes!("main-Dr-GSSN9.js"), include_bytes!("main-Dr-GSSN9.js.gz")),
];
