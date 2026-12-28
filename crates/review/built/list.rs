// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-Ca8Yv8iw.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-CkbrwBq5.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-BW0I6NTF.js", include_bytes!("agents-BW0I6NTF.js"), include_bytes!("agents-BW0I6NTF.js.gz")),
    ("agents-pH-8JR6e.css", include_bytes!("agents-pH-8JR6e.css"), include_bytes!("agents-pH-8JR6e.css.gz")),
    ("editor-DTHPlRhK.js", include_bytes!("editor-DTHPlRhK.js"), include_bytes!("editor-DTHPlRhK.js.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-Ca8Yv8iw.js", include_bytes!("main-Ca8Yv8iw.js"), include_bytes!("main-Ca8Yv8iw.js.gz")),
    ("main-CkbrwBq5.css", include_bytes!("main-CkbrwBq5.css"), include_bytes!("main-CkbrwBq5.css.gz")),
    ("one-TUedNmIv.css", include_bytes!("one-TUedNmIv.css"), include_bytes!("one-TUedNmIv.css.gz")),
    ("one-y-j4weky.js", include_bytes!("one-y-j4weky.js"), include_bytes!("one-y-j4weky.js.gz")),
    ("reading-C8xD4sIG.js", include_bytes!("reading-C8xD4sIG.js"), include_bytes!("reading-C8xD4sIG.js.gz")),
    ("reading-CTR5DzY3.css", include_bytes!("reading-CTR5DzY3.css"), include_bytes!("reading-CTR5DzY3.css.gz")),
    ("rest-D4S-Ya2L.css", include_bytes!("rest-D4S-Ya2L.css"), include_bytes!("rest-D4S-Ya2L.css.gz")),
    ("rest-DpMX2eDj.js", include_bytes!("rest-DpMX2eDj.js"), include_bytes!("rest-DpMX2eDj.js.gz")),
    ("title-D4S7NIzt.css", include_bytes!("title-D4S7NIzt.css"), include_bytes!("title-D4S7NIzt.css.gz")),
    ("title-SWtgBgAn.js", include_bytes!("title-SWtgBgAn.js"), include_bytes!("title-SWtgBgAn.js.gz")),
];
