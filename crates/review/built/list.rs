// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main--JbimRwR.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-Bg8AuwLn.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-kot4fjCD.js", include_bytes!("agents-kot4fjCD.js"), include_bytes!("agents-kot4fjCD.js.gz")),
    ("agents-pH-8JR6e.css", include_bytes!("agents-pH-8JR6e.css"), include_bytes!("agents-pH-8JR6e.css.gz")),
    ("editor-x_cszxGM.js", include_bytes!("editor-x_cszxGM.js"), include_bytes!("editor-x_cszxGM.js.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main--JbimRwR.js", include_bytes!("main--JbimRwR.js"), include_bytes!("main--JbimRwR.js.gz")),
    ("main-Bg8AuwLn.css", include_bytes!("main-Bg8AuwLn.css"), include_bytes!("main-Bg8AuwLn.css.gz")),
    ("one-CZGPZEb0.css", include_bytes!("one-CZGPZEb0.css"), include_bytes!("one-CZGPZEb0.css.gz")),
    ("one-DfoRKKh_.js", include_bytes!("one-DfoRKKh_.js"), include_bytes!("one-DfoRKKh_.js.gz")),
    ("reading-BQsPXLis.js", include_bytes!("reading-BQsPXLis.js"), include_bytes!("reading-BQsPXLis.js.gz")),
    ("reading-CTR5DzY3.css", include_bytes!("reading-CTR5DzY3.css"), include_bytes!("reading-CTR5DzY3.css.gz")),
    ("rest-BD-PhjC4.js", include_bytes!("rest-BD-PhjC4.js"), include_bytes!("rest-BD-PhjC4.js.gz")),
    ("rest-e5fuLm0u.css", include_bytes!("rest-e5fuLm0u.css"), include_bytes!("rest-e5fuLm0u.css.gz")),
];
