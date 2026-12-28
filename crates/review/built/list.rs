// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-BqyDYfZa.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-BUxXFm1d.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-CLb8GstQ.js", include_bytes!("agents-CLb8GstQ.js"), include_bytes!("agents-CLb8GstQ.js.gz")),
    ("agents-pH-8JR6e.css", include_bytes!("agents-pH-8JR6e.css"), include_bytes!("agents-pH-8JR6e.css.gz")),
    ("editor-DBKADw65.js", include_bytes!("editor-DBKADw65.js"), include_bytes!("editor-DBKADw65.js.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-BUxXFm1d.css", include_bytes!("main-BUxXFm1d.css"), include_bytes!("main-BUxXFm1d.css.gz")),
    ("main-BqyDYfZa.js", include_bytes!("main-BqyDYfZa.js"), include_bytes!("main-BqyDYfZa.js.gz")),
    ("one-C-UZaHls.js", include_bytes!("one-C-UZaHls.js"), include_bytes!("one-C-UZaHls.js.gz")),
    ("one-DFQb7pZH.css", include_bytes!("one-DFQb7pZH.css"), include_bytes!("one-DFQb7pZH.css.gz")),
    ("parts-CTR5DzY3.css", include_bytes!("parts-CTR5DzY3.css"), include_bytes!("parts-CTR5DzY3.css.gz")),
    ("parts-g7UwporT.js", include_bytes!("parts-g7UwporT.js"), include_bytes!("parts-g7UwporT.js.gz")),
    ("rest-CX5YGrcJ.css", include_bytes!("rest-CX5YGrcJ.css"), include_bytes!("rest-CX5YGrcJ.css.gz")),
    ("rest-D95PNfPv.js", include_bytes!("rest-D95PNfPv.js"), include_bytes!("rest-D95PNfPv.js.gz")),
    ("tasks-BjtlHDVc.js", include_bytes!("tasks-BjtlHDVc.js"), include_bytes!("tasks-BjtlHDVc.js.gz")),
    ("tasks-DVBTGV-o.css", include_bytes!("tasks-DVBTGV-o.css"), include_bytes!("tasks-DVBTGV-o.css.gz")),
];
