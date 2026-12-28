// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-C4EptmYE.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-BR-V-ooA.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-Cz82Wect.js", include_bytes!("agents-Cz82Wect.js"), include_bytes!("agents-Cz82Wect.js.gz")),
    ("agents-pH-8JR6e.css", include_bytes!("agents-pH-8JR6e.css"), include_bytes!("agents-pH-8JR6e.css.gz")),
    ("editor-wOV1ByGG.js", include_bytes!("editor-wOV1ByGG.js"), include_bytes!("editor-wOV1ByGG.js.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-BR-V-ooA.css", include_bytes!("main-BR-V-ooA.css"), include_bytes!("main-BR-V-ooA.css.gz")),
    ("main-C4EptmYE.js", include_bytes!("main-C4EptmYE.js"), include_bytes!("main-C4EptmYE.js.gz")),
    ("one-BaUKDQC1.js", include_bytes!("one-BaUKDQC1.js"), include_bytes!("one-BaUKDQC1.js.gz")),
    ("one-TUedNmIv.css", include_bytes!("one-TUedNmIv.css"), include_bytes!("one-TUedNmIv.css.gz")),
    ("reading-BreAD4Aw.js", include_bytes!("reading-BreAD4Aw.js"), include_bytes!("reading-BreAD4Aw.js.gz")),
    ("reading-CTR5DzY3.css", include_bytes!("reading-CTR5DzY3.css"), include_bytes!("reading-CTR5DzY3.css.gz")),
    ("rest-BhacIW5w.css", include_bytes!("rest-BhacIW5w.css"), include_bytes!("rest-BhacIW5w.css.gz")),
    ("rest-CKCqjqdF.js", include_bytes!("rest-CKCqjqdF.js"), include_bytes!("rest-CKCqjqdF.js.gz")),
    ("title-8cr1n6L0.js", include_bytes!("title-8cr1n6L0.js"), include_bytes!("title-8cr1n6L0.js.gz")),
    ("title-D4S7NIzt.css", include_bytes!("title-D4S7NIzt.css"), include_bytes!("title-D4S7NIzt.css.gz")),
];
