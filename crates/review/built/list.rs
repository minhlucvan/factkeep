// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-CyYpY779.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-C1kxGbZ3.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-9BehHZkW.js", include_bytes!("agents-9BehHZkW.js"), include_bytes!("agents-9BehHZkW.js.gz")),
    ("agents-DmKJOug4.css", include_bytes!("agents-DmKJOug4.css"), include_bytes!("agents-DmKJOug4.css.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-C1kxGbZ3.css", include_bytes!("main-C1kxGbZ3.css"), include_bytes!("main-C1kxGbZ3.css.gz")),
    ("main-CyYpY779.js", include_bytes!("main-CyYpY779.js"), include_bytes!("main-CyYpY779.js.gz")),
    ("rest-Bd3LUd7I.js", include_bytes!("rest-Bd3LUd7I.js"), include_bytes!("rest-Bd3LUd7I.js.gz")),
    ("rest-mW3igRf0.css", include_bytes!("rest-mW3igRf0.css"), include_bytes!("rest-mW3igRf0.css.gz")),
];
