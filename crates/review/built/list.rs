// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-CiY9L2wK.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-BSU0iQeC.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-BSU0iQeC.css", include_bytes!("main-BSU0iQeC.css"), include_bytes!("main-BSU0iQeC.css.gz")),
    ("main-CiY9L2wK.js", include_bytes!("main-CiY9L2wK.js"), include_bytes!("main-CiY9L2wK.js.gz")),
];
