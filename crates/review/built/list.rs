// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-CJt5N9Ze.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-aLYe8m-V.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-CJt5N9Ze.js", include_bytes!("main-CJt5N9Ze.js"), include_bytes!("main-CJt5N9Ze.js.gz")),
    ("main-aLYe8m-V.css", include_bytes!("main-aLYe8m-V.css"), include_bytes!("main-aLYe8m-V.css.gz")),
];
