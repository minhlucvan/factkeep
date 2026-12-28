// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-DrAuJ_6T.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-rKwtgXhG.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-B3TlIxBC.js", include_bytes!("agents-B3TlIxBC.js"), include_bytes!("agents-B3TlIxBC.js.gz")),
    ("agents-pH-8JR6e.css", include_bytes!("agents-pH-8JR6e.css"), include_bytes!("agents-pH-8JR6e.css.gz")),
    ("editor-8m3_7Qok.js", include_bytes!("editor-8m3_7Qok.js"), include_bytes!("editor-8m3_7Qok.js.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-DrAuJ_6T.js", include_bytes!("main-DrAuJ_6T.js"), include_bytes!("main-DrAuJ_6T.js.gz")),
    ("main-rKwtgXhG.css", include_bytes!("main-rKwtgXhG.css"), include_bytes!("main-rKwtgXhG.css.gz")),
    ("one-BgeFellv.js", include_bytes!("one-BgeFellv.js"), include_bytes!("one-BgeFellv.js.gz")),
    ("one-DFQb7pZH.css", include_bytes!("one-DFQb7pZH.css"), include_bytes!("one-DFQb7pZH.css.gz")),
    ("reading-CTR5DzY3.css", include_bytes!("reading-CTR5DzY3.css"), include_bytes!("reading-CTR5DzY3.css.gz")),
    ("reading-DJ_lj9-j.js", include_bytes!("reading-DJ_lj9-j.js"), include_bytes!("reading-DJ_lj9-j.js.gz")),
    ("rest-CMqxyXnR.js", include_bytes!("rest-CMqxyXnR.js"), include_bytes!("rest-CMqxyXnR.js.gz")),
    ("rest-CX5YGrcJ.css", include_bytes!("rest-CX5YGrcJ.css"), include_bytes!("rest-CX5YGrcJ.css.gz")),
];
