// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-COGZYRuY.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-Cs81v_Dp.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-COGZYRuY.js", include_bytes!("main-COGZYRuY.js"), include_bytes!("main-COGZYRuY.js.gz")),
    ("main-Cs81v_Dp.css", include_bytes!("main-Cs81v_Dp.css"), include_bytes!("main-Cs81v_Dp.css.gz")),
];
