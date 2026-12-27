// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-BIln_-xp.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-CyLgSXHp.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-CG8TgfzL.js", include_bytes!("agents-CG8TgfzL.js"), include_bytes!("agents-CG8TgfzL.js.gz")),
    ("agents-DmKJOug4.css", include_bytes!("agents-DmKJOug4.css"), include_bytes!("agents-DmKJOug4.css.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-BIln_-xp.js", include_bytes!("main-BIln_-xp.js"), include_bytes!("main-BIln_-xp.js.gz")),
    ("main-CyLgSXHp.css", include_bytes!("main-CyLgSXHp.css"), include_bytes!("main-CyLgSXHp.css.gz")),
    ("rest-BJtd2pKI.js", include_bytes!("rest-BJtd2pKI.js"), include_bytes!("rest-BJtd2pKI.js.gz")),
    ("rest-BZqtRGxn.css", include_bytes!("rest-BZqtRGxn.css"), include_bytes!("rest-BZqtRGxn.css.gz")),
];
