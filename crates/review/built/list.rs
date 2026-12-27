// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-CEm6mfJy.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-3TC4znQz.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-DmKJOug4.css", include_bytes!("agents-DmKJOug4.css"), include_bytes!("agents-DmKJOug4.css.gz")),
    ("agents-DpCUecwn.js", include_bytes!("agents-DpCUecwn.js"), include_bytes!("agents-DpCUecwn.js.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-3TC4znQz.css", include_bytes!("main-3TC4znQz.css"), include_bytes!("main-3TC4znQz.css.gz")),
    ("main-CEm6mfJy.js", include_bytes!("main-CEm6mfJy.js"), include_bytes!("main-CEm6mfJy.js.gz")),
    ("rest-B7XX2WPL.css", include_bytes!("rest-B7XX2WPL.css"), include_bytes!("rest-B7XX2WPL.css.gz")),
    ("rest-v20lOcih.js", include_bytes!("rest-v20lOcih.js"), include_bytes!("rest-v20lOcih.js.gz")),
];
