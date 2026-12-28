// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-BGAwvh_3.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-BR-V-ooA.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-BcWtniPY.js", include_bytes!("agents-BcWtniPY.js"), include_bytes!("agents-BcWtniPY.js.gz")),
    ("agents-pH-8JR6e.css", include_bytes!("agents-pH-8JR6e.css"), include_bytes!("agents-pH-8JR6e.css.gz")),
    ("editor-DqtQBCaJ.js", include_bytes!("editor-DqtQBCaJ.js"), include_bytes!("editor-DqtQBCaJ.js.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-BGAwvh_3.js", include_bytes!("main-BGAwvh_3.js"), include_bytes!("main-BGAwvh_3.js.gz")),
    ("main-BR-V-ooA.css", include_bytes!("main-BR-V-ooA.css"), include_bytes!("main-BR-V-ooA.css.gz")),
    ("one-B6ATCaIt.js", include_bytes!("one-B6ATCaIt.js"), include_bytes!("one-B6ATCaIt.js.gz")),
    ("one-TUedNmIv.css", include_bytes!("one-TUedNmIv.css"), include_bytes!("one-TUedNmIv.css.gz")),
    ("reading-CTR5DzY3.css", include_bytes!("reading-CTR5DzY3.css"), include_bytes!("reading-CTR5DzY3.css.gz")),
    ("reading-kes9OVuv.js", include_bytes!("reading-kes9OVuv.js"), include_bytes!("reading-kes9OVuv.js.gz")),
    ("rest-D4S-Ya2L.css", include_bytes!("rest-D4S-Ya2L.css"), include_bytes!("rest-D4S-Ya2L.css.gz")),
    ("rest-DwfbYfsB.js", include_bytes!("rest-DwfbYfsB.js"), include_bytes!("rest-DwfbYfsB.js.gz")),
    ("rolldown-runtime-BLXQ4ufn.js", include_bytes!("rolldown-runtime-BLXQ4ufn.js"), include_bytes!("rolldown-runtime-BLXQ4ufn.js.gz")),
    ("title-BqREPEaQ.js", include_bytes!("title-BqREPEaQ.js"), include_bytes!("title-BqREPEaQ.js.gz")),
    ("title-D4S7NIzt.css", include_bytes!("title-D4S7NIzt.css"), include_bytes!("title-D4S7NIzt.css.gz")),
];
