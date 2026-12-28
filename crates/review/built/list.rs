// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-CwsmTFpV.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-Bg8AuwLn.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-CpDbW5Ud.js", include_bytes!("agents-CpDbW5Ud.js"), include_bytes!("agents-CpDbW5Ud.js.gz")),
    ("agents-pH-8JR6e.css", include_bytes!("agents-pH-8JR6e.css"), include_bytes!("agents-pH-8JR6e.css.gz")),
    ("editor-yM3mNkO1.js", include_bytes!("editor-yM3mNkO1.js"), include_bytes!("editor-yM3mNkO1.js.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-Bg8AuwLn.css", include_bytes!("main-Bg8AuwLn.css"), include_bytes!("main-Bg8AuwLn.css.gz")),
    ("main-CwsmTFpV.js", include_bytes!("main-CwsmTFpV.js"), include_bytes!("main-CwsmTFpV.js.gz")),
    ("one-CZGPZEb0.css", include_bytes!("one-CZGPZEb0.css"), include_bytes!("one-CZGPZEb0.css.gz")),
    ("one-a2UUO-Lx.js", include_bytes!("one-a2UUO-Lx.js"), include_bytes!("one-a2UUO-Lx.js.gz")),
    ("reading-CTR5DzY3.css", include_bytes!("reading-CTR5DzY3.css"), include_bytes!("reading-CTR5DzY3.css.gz")),
    ("reading-CkSe0i9m.js", include_bytes!("reading-CkSe0i9m.js"), include_bytes!("reading-CkSe0i9m.js.gz")),
    ("rest-C966AkwB.js", include_bytes!("rest-C966AkwB.js"), include_bytes!("rest-C966AkwB.js.gz")),
    ("rest-e5fuLm0u.css", include_bytes!("rest-e5fuLm0u.css"), include_bytes!("rest-e5fuLm0u.css.gz")),
];
