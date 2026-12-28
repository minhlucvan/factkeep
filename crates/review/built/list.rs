// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-C9zxwGHd.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-Bg8AuwLn.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-DQMqCP7g.js", include_bytes!("agents-DQMqCP7g.js"), include_bytes!("agents-DQMqCP7g.js.gz")),
    ("agents-pH-8JR6e.css", include_bytes!("agents-pH-8JR6e.css"), include_bytes!("agents-pH-8JR6e.css.gz")),
    ("editor-Br0qNCnS.js", include_bytes!("editor-Br0qNCnS.js"), include_bytes!("editor-Br0qNCnS.js.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-Bg8AuwLn.css", include_bytes!("main-Bg8AuwLn.css"), include_bytes!("main-Bg8AuwLn.css.gz")),
    ("main-C9zxwGHd.js", include_bytes!("main-C9zxwGHd.js"), include_bytes!("main-C9zxwGHd.js.gz")),
    ("one-CP1gQo3c.js", include_bytes!("one-CP1gQo3c.js"), include_bytes!("one-CP1gQo3c.js.gz")),
    ("one-CZGPZEb0.css", include_bytes!("one-CZGPZEb0.css"), include_bytes!("one-CZGPZEb0.css.gz")),
    ("reading-7fcq3PNB.js", include_bytes!("reading-7fcq3PNB.js"), include_bytes!("reading-7fcq3PNB.js.gz")),
    ("reading-CTR5DzY3.css", include_bytes!("reading-CTR5DzY3.css"), include_bytes!("reading-CTR5DzY3.css.gz")),
    ("rest-BaEB75pS.js", include_bytes!("rest-BaEB75pS.js"), include_bytes!("rest-BaEB75pS.js.gz")),
    ("rest-e5fuLm0u.css", include_bytes!("rest-e5fuLm0u.css"), include_bytes!("rest-e5fuLm0u.css.gz")),
];
