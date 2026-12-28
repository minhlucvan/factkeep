// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-ClYIy4CN.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-BR-V-ooA.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-MylutSkR.js", include_bytes!("agents-MylutSkR.js"), include_bytes!("agents-MylutSkR.js.gz")),
    ("agents-pH-8JR6e.css", include_bytes!("agents-pH-8JR6e.css"), include_bytes!("agents-pH-8JR6e.css.gz")),
    ("editor-D6I1L4A5.js", include_bytes!("editor-D6I1L4A5.js"), include_bytes!("editor-D6I1L4A5.js.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-BR-V-ooA.css", include_bytes!("main-BR-V-ooA.css"), include_bytes!("main-BR-V-ooA.css.gz")),
    ("main-ClYIy4CN.js", include_bytes!("main-ClYIy4CN.js"), include_bytes!("main-ClYIy4CN.js.gz")),
    ("one-DaJkMTXr.js", include_bytes!("one-DaJkMTXr.js"), include_bytes!("one-DaJkMTXr.js.gz")),
    ("one-TUedNmIv.css", include_bytes!("one-TUedNmIv.css"), include_bytes!("one-TUedNmIv.css.gz")),
    ("reading-C-mnvkVR.js", include_bytes!("reading-C-mnvkVR.js"), include_bytes!("reading-C-mnvkVR.js.gz")),
    ("reading-CTR5DzY3.css", include_bytes!("reading-CTR5DzY3.css"), include_bytes!("reading-CTR5DzY3.css.gz")),
    ("rest-D0eXAmuC.js", include_bytes!("rest-D0eXAmuC.js"), include_bytes!("rest-D0eXAmuC.js.gz")),
    ("rest-D4S-Ya2L.css", include_bytes!("rest-D4S-Ya2L.css"), include_bytes!("rest-D4S-Ya2L.css.gz")),
    ("title-D4S7NIzt.css", include_bytes!("title-D4S7NIzt.css"), include_bytes!("title-D4S7NIzt.css.gz")),
    ("title-De8bYeOm.js", include_bytes!("title-De8bYeOm.js"), include_bytes!("title-De8bYeOm.js.gz")),
];
