// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-Dv-zmTPU.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-TZrNw7dA.css"];
/// Every built file by its name.
pub const FILES: &[(&str, &[u8])] = &[
    ("licences.txt", include_bytes!("licences.txt")),
    ("main-Dv-zmTPU.js", include_bytes!("main-Dv-zmTPU.js")),
    ("main-TZrNw7dA.css", include_bytes!("main-TZrNw7dA.css")),
];
