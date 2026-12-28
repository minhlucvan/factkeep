// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-DQX6Y4Js.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-BR-V-ooA.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-FnuZAzwQ.js", include_bytes!("agents-FnuZAzwQ.js"), include_bytes!("agents-FnuZAzwQ.js.gz")),
    ("agents-pH-8JR6e.css", include_bytes!("agents-pH-8JR6e.css"), include_bytes!("agents-pH-8JR6e.css.gz")),
    ("editor-uvWdc56k.js", include_bytes!("editor-uvWdc56k.js"), include_bytes!("editor-uvWdc56k.js.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-BR-V-ooA.css", include_bytes!("main-BR-V-ooA.css"), include_bytes!("main-BR-V-ooA.css.gz")),
    ("main-DQX6Y4Js.js", include_bytes!("main-DQX6Y4Js.js"), include_bytes!("main-DQX6Y4Js.js.gz")),
    ("one-DB_AhwKK.js", include_bytes!("one-DB_AhwKK.js"), include_bytes!("one-DB_AhwKK.js.gz")),
    ("one-TUedNmIv.css", include_bytes!("one-TUedNmIv.css"), include_bytes!("one-TUedNmIv.css.gz")),
    ("reading-CQ1_cOkw.js", include_bytes!("reading-CQ1_cOkw.js"), include_bytes!("reading-CQ1_cOkw.js.gz")),
    ("reading-CTR5DzY3.css", include_bytes!("reading-CTR5DzY3.css"), include_bytes!("reading-CTR5DzY3.css.gz")),
    ("rest-B5O1QcGz.js", include_bytes!("rest-B5O1QcGz.js"), include_bytes!("rest-B5O1QcGz.js.gz")),
    ("rest-D4S-Ya2L.css", include_bytes!("rest-D4S-Ya2L.css"), include_bytes!("rest-D4S-Ya2L.css.gz")),
    ("title-01tuhiHg.js", include_bytes!("title-01tuhiHg.js"), include_bytes!("title-01tuhiHg.js.gz")),
    ("title-D4S7NIzt.css", include_bytes!("title-D4S7NIzt.css"), include_bytes!("title-D4S7NIzt.css.gz")),
];
