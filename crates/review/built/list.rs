// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-BJ7gloDj.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-ZZlX_bRz.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-QgNblWpV.js", include_bytes!("agents-QgNblWpV.js"), include_bytes!("agents-QgNblWpV.js.gz")),
    ("agents-pH-8JR6e.css", include_bytes!("agents-pH-8JR6e.css"), include_bytes!("agents-pH-8JR6e.css.gz")),
    ("editor-CG9F0s9a.js", include_bytes!("editor-CG9F0s9a.js"), include_bytes!("editor-CG9F0s9a.js.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-BJ7gloDj.js", include_bytes!("main-BJ7gloDj.js"), include_bytes!("main-BJ7gloDj.js.gz")),
    ("main-ZZlX_bRz.css", include_bytes!("main-ZZlX_bRz.css"), include_bytes!("main-ZZlX_bRz.css.gz")),
    ("one-KIgW6anA.js", include_bytes!("one-KIgW6anA.js"), include_bytes!("one-KIgW6anA.js.gz")),
    ("one-TUedNmIv.css", include_bytes!("one-TUedNmIv.css"), include_bytes!("one-TUedNmIv.css.gz")),
    ("reading-CTR5DzY3.css", include_bytes!("reading-CTR5DzY3.css"), include_bytes!("reading-CTR5DzY3.css.gz")),
    ("reading-CYEU2pO9.js", include_bytes!("reading-CYEU2pO9.js"), include_bytes!("reading-CYEU2pO9.js.gz")),
    ("rest-D4S-Ya2L.css", include_bytes!("rest-D4S-Ya2L.css"), include_bytes!("rest-D4S-Ya2L.css.gz")),
    ("rest-t8_K_PL_.js", include_bytes!("rest-t8_K_PL_.js"), include_bytes!("rest-t8_K_PL_.js.gz")),
];
