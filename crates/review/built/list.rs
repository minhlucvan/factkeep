// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-Cx0G3fi6.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-M3iG8F2O.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-CJq_qT73.js", include_bytes!("agents-CJq_qT73.js"), include_bytes!("agents-CJq_qT73.js.gz")),
    ("agents-pH-8JR6e.css", include_bytes!("agents-pH-8JR6e.css"), include_bytes!("agents-pH-8JR6e.css.gz")),
    ("editor-rz5--vYu.js", include_bytes!("editor-rz5--vYu.js"), include_bytes!("editor-rz5--vYu.js.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-Cx0G3fi6.js", include_bytes!("main-Cx0G3fi6.js"), include_bytes!("main-Cx0G3fi6.js.gz")),
    ("main-M3iG8F2O.css", include_bytes!("main-M3iG8F2O.css"), include_bytes!("main-M3iG8F2O.css.gz")),
    ("one-B-GwRQS5.js", include_bytes!("one-B-GwRQS5.js"), include_bytes!("one-B-GwRQS5.js.gz")),
    ("one-TUedNmIv.css", include_bytes!("one-TUedNmIv.css"), include_bytes!("one-TUedNmIv.css.gz")),
    ("reading-CTR5DzY3.css", include_bytes!("reading-CTR5DzY3.css"), include_bytes!("reading-CTR5DzY3.css.gz")),
    ("reading-HGF8V4-_.js", include_bytes!("reading-HGF8V4-_.js"), include_bytes!("reading-HGF8V4-_.js.gz")),
    ("rest-D4S-Ya2L.css", include_bytes!("rest-D4S-Ya2L.css"), include_bytes!("rest-D4S-Ya2L.css.gz")),
    ("rest-X2IOm7iE.js", include_bytes!("rest-X2IOm7iE.js"), include_bytes!("rest-X2IOm7iE.js.gz")),
    ("title-Bz2R11eE.js", include_bytes!("title-Bz2R11eE.js"), include_bytes!("title-Bz2R11eE.js.gz")),
    ("title-D4S7NIzt.css", include_bytes!("title-D4S7NIzt.css"), include_bytes!("title-D4S7NIzt.css.gz")),
];
