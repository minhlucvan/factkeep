// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-5RY_7Vo4.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-3TC4znQz.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-BI36Dkf6.js", include_bytes!("agents-BI36Dkf6.js"), include_bytes!("agents-BI36Dkf6.js.gz")),
    ("agents-DmKJOug4.css", include_bytes!("agents-DmKJOug4.css"), include_bytes!("agents-DmKJOug4.css.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-3TC4znQz.css", include_bytes!("main-3TC4znQz.css"), include_bytes!("main-3TC4znQz.css.gz")),
    ("main-5RY_7Vo4.js", include_bytes!("main-5RY_7Vo4.js"), include_bytes!("main-5RY_7Vo4.js.gz")),
    ("rest-C5vzhyEl.css", include_bytes!("rest-C5vzhyEl.css"), include_bytes!("rest-C5vzhyEl.css.gz")),
    ("rest-DRAGky00.js", include_bytes!("rest-DRAGky00.js"), include_bytes!("rest-DRAGky00.js.gz")),
];
