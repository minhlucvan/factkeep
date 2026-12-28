// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-usX9eruE.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-Bg8AuwLn.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-pH-8JR6e.css", include_bytes!("agents-pH-8JR6e.css"), include_bytes!("agents-pH-8JR6e.css.gz")),
    ("agents-vNLh9T-0.js", include_bytes!("agents-vNLh9T-0.js"), include_bytes!("agents-vNLh9T-0.js.gz")),
    ("editor-D1o5pyBh.js", include_bytes!("editor-D1o5pyBh.js"), include_bytes!("editor-D1o5pyBh.js.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-Bg8AuwLn.css", include_bytes!("main-Bg8AuwLn.css"), include_bytes!("main-Bg8AuwLn.css.gz")),
    ("main-usX9eruE.js", include_bytes!("main-usX9eruE.js"), include_bytes!("main-usX9eruE.js.gz")),
    ("one-BeotnURp.js", include_bytes!("one-BeotnURp.js"), include_bytes!("one-BeotnURp.js.gz")),
    ("one-CZGPZEb0.css", include_bytes!("one-CZGPZEb0.css"), include_bytes!("one-CZGPZEb0.css.gz")),
    ("reading-CTR5DzY3.css", include_bytes!("reading-CTR5DzY3.css"), include_bytes!("reading-CTR5DzY3.css.gz")),
    ("reading-CtxGeP8x.js", include_bytes!("reading-CtxGeP8x.js"), include_bytes!("reading-CtxGeP8x.js.gz")),
    ("rest-BrQ4j7O-.js", include_bytes!("rest-BrQ4j7O-.js"), include_bytes!("rest-BrQ4j7O-.js.gz")),
    ("rest-e5fuLm0u.css", include_bytes!("rest-e5fuLm0u.css"), include_bytes!("rest-e5fuLm0u.css.gz")),
];
