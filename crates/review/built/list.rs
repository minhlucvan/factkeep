// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-DHkJ58Pr.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-BR-V-ooA.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-6vcPUD4P.js", include_bytes!("agents-6vcPUD4P.js"), include_bytes!("agents-6vcPUD4P.js.gz")),
    ("agents-pH-8JR6e.css", include_bytes!("agents-pH-8JR6e.css"), include_bytes!("agents-pH-8JR6e.css.gz")),
    ("editor-D3F9U8vi.js", include_bytes!("editor-D3F9U8vi.js"), include_bytes!("editor-D3F9U8vi.js.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-BR-V-ooA.css", include_bytes!("main-BR-V-ooA.css"), include_bytes!("main-BR-V-ooA.css.gz")),
    ("main-DHkJ58Pr.js", include_bytes!("main-DHkJ58Pr.js"), include_bytes!("main-DHkJ58Pr.js.gz")),
    ("one-DL-fb0fX.js", include_bytes!("one-DL-fb0fX.js"), include_bytes!("one-DL-fb0fX.js.gz")),
    ("one-TUedNmIv.css", include_bytes!("one-TUedNmIv.css"), include_bytes!("one-TUedNmIv.css.gz")),
    ("reading-BxdJW37F.js", include_bytes!("reading-BxdJW37F.js"), include_bytes!("reading-BxdJW37F.js.gz")),
    ("reading-CTR5DzY3.css", include_bytes!("reading-CTR5DzY3.css"), include_bytes!("reading-CTR5DzY3.css.gz")),
    ("rest-BbRUEsFo.js", include_bytes!("rest-BbRUEsFo.js"), include_bytes!("rest-BbRUEsFo.js.gz")),
    ("rest-BhacIW5w.css", include_bytes!("rest-BhacIW5w.css"), include_bytes!("rest-BhacIW5w.css.gz")),
    ("title-D4S7NIzt.css", include_bytes!("title-D4S7NIzt.css"), include_bytes!("title-D4S7NIzt.css.gz")),
    ("title-D_qJKHSd.js", include_bytes!("title-D_qJKHSd.js"), include_bytes!("title-D_qJKHSd.js.gz")),
];
