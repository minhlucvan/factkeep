// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-DVqIIMId.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-nJa6pyR7.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-DIoxnrNN.js", include_bytes!("agents-DIoxnrNN.js"), include_bytes!("agents-DIoxnrNN.js.gz")),
    ("agents-pH-8JR6e.css", include_bytes!("agents-pH-8JR6e.css"), include_bytes!("agents-pH-8JR6e.css.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-DVqIIMId.js", include_bytes!("main-DVqIIMId.js"), include_bytes!("main-DVqIIMId.js.gz")),
    ("main-nJa6pyR7.css", include_bytes!("main-nJa6pyR7.css"), include_bytes!("main-nJa6pyR7.css.gz")),
    ("reading-Bj3Yehha.js", include_bytes!("reading-Bj3Yehha.js"), include_bytes!("reading-Bj3Yehha.js.gz")),
    ("reading-CTR5DzY3.css", include_bytes!("reading-CTR5DzY3.css"), include_bytes!("reading-CTR5DzY3.css.gz")),
    ("rest-BhacIW5w.css", include_bytes!("rest-BhacIW5w.css"), include_bytes!("rest-BhacIW5w.css.gz")),
    ("rest-CXLEnoGI.js", include_bytes!("rest-CXLEnoGI.js"), include_bytes!("rest-CXLEnoGI.js.gz")),
];
