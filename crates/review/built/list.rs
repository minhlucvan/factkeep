// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-CuNvBXEZ.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-DR-Be-m-.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-CuNvBXEZ.js", include_bytes!("main-CuNvBXEZ.js"), include_bytes!("main-CuNvBXEZ.js.gz")),
    ("main-DR-Be-m-.css", include_bytes!("main-DR-Be-m-.css"), include_bytes!("main-DR-Be-m-.css.gz")),
];
