// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-Dw6cUzG_.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-CbJ6X_en.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-D1rq78ad.js", include_bytes!("agents-D1rq78ad.js"), include_bytes!("agents-D1rq78ad.js.gz")),
    ("agents-DmKJOug4.css", include_bytes!("agents-DmKJOug4.css"), include_bytes!("agents-DmKJOug4.css.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-CbJ6X_en.css", include_bytes!("main-CbJ6X_en.css"), include_bytes!("main-CbJ6X_en.css.gz")),
    ("main-Dw6cUzG_.js", include_bytes!("main-Dw6cUzG_.js"), include_bytes!("main-Dw6cUzG_.js.gz")),
    ("rest-B7XX2WPL.css", include_bytes!("rest-B7XX2WPL.css"), include_bytes!("rest-B7XX2WPL.css.gz")),
    ("rest-Dds2uFK_.js", include_bytes!("rest-Dds2uFK_.js"), include_bytes!("rest-Dds2uFK_.js.gz")),
];
