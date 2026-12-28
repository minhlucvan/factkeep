// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-BklLdTtv.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-rKwtgXhG.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents--KtDi1Uk.js", include_bytes!("agents--KtDi1Uk.js"), include_bytes!("agents--KtDi1Uk.js.gz")),
    ("agents-pH-8JR6e.css", include_bytes!("agents-pH-8JR6e.css"), include_bytes!("agents-pH-8JR6e.css.gz")),
    ("editor-BKYKOVVl.js", include_bytes!("editor-BKYKOVVl.js"), include_bytes!("editor-BKYKOVVl.js.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-BklLdTtv.js", include_bytes!("main-BklLdTtv.js"), include_bytes!("main-BklLdTtv.js.gz")),
    ("main-rKwtgXhG.css", include_bytes!("main-rKwtgXhG.css"), include_bytes!("main-rKwtgXhG.css.gz")),
    ("one-6C0FsWyi.js", include_bytes!("one-6C0FsWyi.js"), include_bytes!("one-6C0FsWyi.js.gz")),
    ("one-DFQb7pZH.css", include_bytes!("one-DFQb7pZH.css"), include_bytes!("one-DFQb7pZH.css.gz")),
    ("reading-BPSoXPqZ.js", include_bytes!("reading-BPSoXPqZ.js"), include_bytes!("reading-BPSoXPqZ.js.gz")),
    ("reading-CTR5DzY3.css", include_bytes!("reading-CTR5DzY3.css"), include_bytes!("reading-CTR5DzY3.css.gz")),
    ("rest-CKvasaV_.js", include_bytes!("rest-CKvasaV_.js"), include_bytes!("rest-CKvasaV_.js.gz")),
    ("rest-CX5YGrcJ.css", include_bytes!("rest-CX5YGrcJ.css"), include_bytes!("rest-CX5YGrcJ.css.gz")),
];
