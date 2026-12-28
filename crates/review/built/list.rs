// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-hTYoLZB1.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-Ch9eUUVV.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-CzqqDV6s.js", include_bytes!("agents-CzqqDV6s.js"), include_bytes!("agents-CzqqDV6s.js.gz")),
    ("agents-DmKJOug4.css", include_bytes!("agents-DmKJOug4.css"), include_bytes!("agents-DmKJOug4.css.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-Ch9eUUVV.css", include_bytes!("main-Ch9eUUVV.css"), include_bytes!("main-Ch9eUUVV.css.gz")),
    ("main-hTYoLZB1.js", include_bytes!("main-hTYoLZB1.js"), include_bytes!("main-hTYoLZB1.js.gz")),
    ("rest-BLaDQE9i.js", include_bytes!("rest-BLaDQE9i.js"), include_bytes!("rest-BLaDQE9i.js.gz")),
    ("rest-mW3igRf0.css", include_bytes!("rest-mW3igRf0.css"), include_bytes!("rest-mW3igRf0.css.gz")),
];
