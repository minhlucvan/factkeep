// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-BFCpUrki.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-CcOZmmZ9.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-BFCpUrki.js", include_bytes!("main-BFCpUrki.js"), include_bytes!("main-BFCpUrki.js.gz")),
    ("main-CcOZmmZ9.css", include_bytes!("main-CcOZmmZ9.css"), include_bytes!("main-CcOZmmZ9.css.gz")),
];
