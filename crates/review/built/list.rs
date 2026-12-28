// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-BLZ7pmVi.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-Bg8AuwLn.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-CgmYRzIj.js", include_bytes!("agents-CgmYRzIj.js"), include_bytes!("agents-CgmYRzIj.js.gz")),
    ("agents-pH-8JR6e.css", include_bytes!("agents-pH-8JR6e.css"), include_bytes!("agents-pH-8JR6e.css.gz")),
    ("editor-659QfaBG.js", include_bytes!("editor-659QfaBG.js"), include_bytes!("editor-659QfaBG.js.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-BLZ7pmVi.js", include_bytes!("main-BLZ7pmVi.js"), include_bytes!("main-BLZ7pmVi.js.gz")),
    ("main-Bg8AuwLn.css", include_bytes!("main-Bg8AuwLn.css"), include_bytes!("main-Bg8AuwLn.css.gz")),
    ("one-CZGPZEb0.css", include_bytes!("one-CZGPZEb0.css"), include_bytes!("one-CZGPZEb0.css.gz")),
    ("one-Dw1se7PG.js", include_bytes!("one-Dw1se7PG.js"), include_bytes!("one-Dw1se7PG.js.gz")),
    ("reading-BOFJkOpM.js", include_bytes!("reading-BOFJkOpM.js"), include_bytes!("reading-BOFJkOpM.js.gz")),
    ("reading-CTR5DzY3.css", include_bytes!("reading-CTR5DzY3.css"), include_bytes!("reading-CTR5DzY3.css.gz")),
    ("rest-B2SynCLo.js", include_bytes!("rest-B2SynCLo.js"), include_bytes!("rest-B2SynCLo.js.gz")),
    ("rest-e5fuLm0u.css", include_bytes!("rest-e5fuLm0u.css"), include_bytes!("rest-e5fuLm0u.css.gz")),
];
