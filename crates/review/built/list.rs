// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-DPYGaobV.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-C4HGZZ_m.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-C4HGZZ_m.css", include_bytes!("main-C4HGZZ_m.css"), include_bytes!("main-C4HGZZ_m.css.gz")),
    ("main-DPYGaobV.js", include_bytes!("main-DPYGaobV.js"), include_bytes!("main-DPYGaobV.js.gz")),
];
