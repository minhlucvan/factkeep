// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-A4mWqMUK.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-BCZ24ANS.css"];
/// Every built file by its name.
pub const FILES: &[(&str, &[u8])] = &[
    ("licences.txt", include_bytes!("licences.txt")),
    ("main-A4mWqMUK.js", include_bytes!("main-A4mWqMUK.js")),
    ("main-BCZ24ANS.css", include_bytes!("main-BCZ24ANS.css")),
];
