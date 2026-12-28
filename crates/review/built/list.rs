// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-X7lFW099.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-CoDJCgP6.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-CmnPmz68.js", include_bytes!("agents-CmnPmz68.js"), include_bytes!("agents-CmnPmz68.js.gz")),
    ("agents-pH-8JR6e.css", include_bytes!("agents-pH-8JR6e.css"), include_bytes!("agents-pH-8JR6e.css.gz")),
    ("editor-Dxw1Jq3o.js", include_bytes!("editor-Dxw1Jq3o.js"), include_bytes!("editor-Dxw1Jq3o.js.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-CoDJCgP6.css", include_bytes!("main-CoDJCgP6.css"), include_bytes!("main-CoDJCgP6.css.gz")),
    ("main-X7lFW099.js", include_bytes!("main-X7lFW099.js"), include_bytes!("main-X7lFW099.js.gz")),
    ("one-TUedNmIv.css", include_bytes!("one-TUedNmIv.css"), include_bytes!("one-TUedNmIv.css.gz")),
    ("one-uet7uDqI.js", include_bytes!("one-uet7uDqI.js"), include_bytes!("one-uet7uDqI.js.gz")),
    ("reading-59PZ9chD.js", include_bytes!("reading-59PZ9chD.js"), include_bytes!("reading-59PZ9chD.js.gz")),
    ("reading-CTR5DzY3.css", include_bytes!("reading-CTR5DzY3.css"), include_bytes!("reading-CTR5DzY3.css.gz")),
    ("rest-CDE0cVaY.js", include_bytes!("rest-CDE0cVaY.js"), include_bytes!("rest-CDE0cVaY.js.gz")),
    ("rest-D4S-Ya2L.css", include_bytes!("rest-D4S-Ya2L.css"), include_bytes!("rest-D4S-Ya2L.css.gz")),
];
