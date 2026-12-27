// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-BFKm7mP0.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-CbJ6X_en.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-CB1PQZhL.js", include_bytes!("agents-CB1PQZhL.js"), include_bytes!("agents-CB1PQZhL.js.gz")),
    ("agents-DmKJOug4.css", include_bytes!("agents-DmKJOug4.css"), include_bytes!("agents-DmKJOug4.css.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-BFKm7mP0.js", include_bytes!("main-BFKm7mP0.js"), include_bytes!("main-BFKm7mP0.js.gz")),
    ("main-CbJ6X_en.css", include_bytes!("main-CbJ6X_en.css"), include_bytes!("main-CbJ6X_en.css.gz")),
    ("rest-BY4dCE-H.css", include_bytes!("rest-BY4dCE-H.css"), include_bytes!("rest-BY4dCE-H.css.gz")),
    ("rest-Djg6vWlP.js", include_bytes!("rest-Djg6vWlP.js"), include_bytes!("rest-Djg6vWlP.js.gz")),
];
