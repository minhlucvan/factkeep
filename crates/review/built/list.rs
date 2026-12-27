// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-DqgrKKQ_.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-3TC4znQz.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-DjwglB9H.js", include_bytes!("agents-DjwglB9H.js"), include_bytes!("agents-DjwglB9H.js.gz")),
    ("agents-DmKJOug4.css", include_bytes!("agents-DmKJOug4.css"), include_bytes!("agents-DmKJOug4.css.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-3TC4znQz.css", include_bytes!("main-3TC4znQz.css"), include_bytes!("main-3TC4znQz.css.gz")),
    ("main-DqgrKKQ_.js", include_bytes!("main-DqgrKKQ_.js"), include_bytes!("main-DqgrKKQ_.js.gz")),
    ("rest-BY4dCE-H.css", include_bytes!("rest-BY4dCE-H.css"), include_bytes!("rest-BY4dCE-H.css.gz")),
    ("rest-Dn7s7uRa.js", include_bytes!("rest-Dn7s7uRa.js"), include_bytes!("rest-Dn7s7uRa.js.gz")),
];
