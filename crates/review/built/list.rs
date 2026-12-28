// Written by `cargo xtask app`. Never change it by hand.

/// The script that a page of the app starts with.
pub const SCRIPT: &str = "main-BFLKSkDF.js";
/// The styles that a page of the app starts with.
pub const STYLES: &[&str] = &["main-BR-V-ooA.css"];
/// Every built file by its name, plain and packed with gzip.
pub const FILES: &[(&str, &[u8], &[u8])] = &[
    ("agents-D67NrFdU.js", include_bytes!("agents-D67NrFdU.js"), include_bytes!("agents-D67NrFdU.js.gz")),
    ("agents-pH-8JR6e.css", include_bytes!("agents-pH-8JR6e.css"), include_bytes!("agents-pH-8JR6e.css.gz")),
    ("editor-ChqyJlXO.js", include_bytes!("editor-ChqyJlXO.js"), include_bytes!("editor-ChqyJlXO.js.gz")),
    ("licences.txt", include_bytes!("licences.txt"), include_bytes!("licences.txt.gz")),
    ("main-BFLKSkDF.js", include_bytes!("main-BFLKSkDF.js"), include_bytes!("main-BFLKSkDF.js.gz")),
    ("main-BR-V-ooA.css", include_bytes!("main-BR-V-ooA.css"), include_bytes!("main-BR-V-ooA.css.gz")),
    ("one-TUedNmIv.css", include_bytes!("one-TUedNmIv.css"), include_bytes!("one-TUedNmIv.css.gz")),
    ("one-VCKqsI1J.js", include_bytes!("one-VCKqsI1J.js"), include_bytes!("one-VCKqsI1J.js.gz")),
    ("reading-CTR5DzY3.css", include_bytes!("reading-CTR5DzY3.css"), include_bytes!("reading-CTR5DzY3.css.gz")),
    ("reading-dYuJXODN.js", include_bytes!("reading-dYuJXODN.js"), include_bytes!("reading-dYuJXODN.js.gz")),
    ("rest-D4S-Ya2L.css", include_bytes!("rest-D4S-Ya2L.css"), include_bytes!("rest-D4S-Ya2L.css.gz")),
    ("rest-i1DH4mOc.js", include_bytes!("rest-i1DH4mOc.js"), include_bytes!("rest-i1DH4mOc.js.gz")),
    ("rolldown-runtime-BLXQ4ufn.js", include_bytes!("rolldown-runtime-BLXQ4ufn.js"), include_bytes!("rolldown-runtime-BLXQ4ufn.js.gz")),
    ("title-CMPeKKoI.js", include_bytes!("title-CMPeKKoI.js"), include_bytes!("title-CMPeKKoI.js.gz")),
    ("title-D4S7NIzt.css", include_bytes!("title-D4S7NIzt.css"), include_bytes!("title-D4S7NIzt.css.gz")),
];
