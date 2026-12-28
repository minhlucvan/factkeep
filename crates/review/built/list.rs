// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-mcB1KKcA.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-C1kxGbZ3.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-Bdeo-bvS.js", include_bytes!("agents-Bdeo-bvS.js"), include_bytes!("agents-Bdeo-bvS.js.gz")),
    ("agents-DmKJOug4.css", include_bytes!("agents-DmKJOug4.css"), include_bytes!("agents-DmKJOug4.css.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-C1kxGbZ3.css", include_bytes!("main-C1kxGbZ3.css"), include_bytes!("main-C1kxGbZ3.css.gz")),
    ("main-mcB1KKcA.js", include_bytes!("main-mcB1KKcA.js"), include_bytes!("main-mcB1KKcA.js.gz")),
    ("rest-BZqTYdWy.js", include_bytes!("rest-BZqTYdWy.js"), include_bytes!("rest-BZqTYdWy.js.gz")),
    ("rest-mW3igRf0.css", include_bytes!("rest-mW3igRf0.css"), include_bytes!("rest-mW3igRf0.css.gz")),
];
