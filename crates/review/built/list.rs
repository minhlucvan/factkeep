// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-DLljC4R0.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-C21eVtDr.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-CJUYOy9s.js", include_bytes!("agents-CJUYOy9s.js"), include_bytes!("agents-CJUYOy9s.js.gz")),
    ("agents-DmKJOug4.css", include_bytes!("agents-DmKJOug4.css"), include_bytes!("agents-DmKJOug4.css.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-C21eVtDr.css", include_bytes!("main-C21eVtDr.css"), include_bytes!("main-C21eVtDr.css.gz")),
    ("main-DLljC4R0.js", include_bytes!("main-DLljC4R0.js"), include_bytes!("main-DLljC4R0.js.gz")),
    ("rest-BDjArjcE.js", include_bytes!("rest-BDjArjcE.js"), include_bytes!("rest-BDjArjcE.js.gz")),
    ("rest-BZqtRGxn.css", include_bytes!("rest-BZqtRGxn.css"), include_bytes!("rest-BZqtRGxn.css.gz")),
];
