// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-BbSkTlCn.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-BG9tqHkF.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-BhI0h5Ya.js", include_bytes!("agents-BhI0h5Ya.js"), include_bytes!("agents-BhI0h5Ya.js.gz")),
    ("agents-DmKJOug4.css", include_bytes!("agents-DmKJOug4.css"), include_bytes!("agents-DmKJOug4.css.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-BG9tqHkF.css", include_bytes!("main-BG9tqHkF.css"), include_bytes!("main-BG9tqHkF.css.gz")),
    ("main-BbSkTlCn.js", include_bytes!("main-BbSkTlCn.js"), include_bytes!("main-BbSkTlCn.js.gz")),
    ("rest-BZqtRGxn.css", include_bytes!("rest-BZqtRGxn.css"), include_bytes!("rest-BZqtRGxn.css.gz")),
    ("rest-nFHgpGuJ.js", include_bytes!("rest-nFHgpGuJ.js"), include_bytes!("rest-nFHgpGuJ.js.gz")),
];
