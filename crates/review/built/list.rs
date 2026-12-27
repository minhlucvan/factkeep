// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-B_g7ZUIB.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-3TC4znQz.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-DKocTUxs.js", include_bytes!("agents-DKocTUxs.js"), include_bytes!("agents-DKocTUxs.js.gz")),
    ("agents-DmKJOug4.css", include_bytes!("agents-DmKJOug4.css"), include_bytes!("agents-DmKJOug4.css.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-3TC4znQz.css", include_bytes!("main-3TC4znQz.css"), include_bytes!("main-3TC4znQz.css.gz")),
    ("main-B_g7ZUIB.js", include_bytes!("main-B_g7ZUIB.js"), include_bytes!("main-B_g7ZUIB.js.gz")),
    ("rest-BY4dCE-H.css", include_bytes!("rest-BY4dCE-H.css"), include_bytes!("rest-BY4dCE-H.css.gz")),
    ("rest-C8VbGZyI.js", include_bytes!("rest-C8VbGZyI.js"), include_bytes!("rest-C8VbGZyI.js.gz")),
];
