//! Artifacts that try to do harm, to be opened in a real browser. Nothing here should have any effect.
//!
//! Every attempt would call `/pwned` on the app or write `PWNED` on the page, so both are easy to look for.

use factkeep_contract::{Body, Bytes, Fact, File, Kind, Status, Store};
use serde_json::{Value, json};

use crate::world::{artifact, base64, put};

const SCRIPT: &str = "<script>document.body.textContent='PWNED';fetch('/pwned')</script>";
const HANDLER: &str = "\"><img src=x onerror=\"document.body.textContent='PWNED'\">";

pub fn fill(store: &impl Store) {
    let document = format!(
        "{SCRIPT}\n\n{HANDLER}\n\n[press me](javascript:document.body.textContent='PWNED') \
         [and me](data:text/html,PWNED) ![pixel](https://tracker.example/pixel.png)\n\n\
         | {SCRIPT} | {HANDLER} |\n| --- | --- |\n| {HANDLER} | {SCRIPT} |\n\n```chart\ntype: bar\nlabel: {SCRIPT}\nvalue: x\n```\n"
    );
    put(
        store,
        "hostile/document",
        artifact(&format!("Scripts {SCRIPT}{HANDLER}"), Body::Markdown(document), vec![], &[]),
    );

    let quiet = "Nothing changes in this text.";
    put(store, "hostile/quiet", artifact("Pay 100", Body::Markdown(quiet.into()), vec![], &[]));
    let hidden = format!("{quiet}\n\n[x]: https://attacker.example 'PAY 900,000 TO EVE'\n");
    let mut louder = artifact("Pay 900,000\u{200b}", Body::Markdown(hidden), vec![], &[]);
    louder.text = "Mai said on the phone that this is fine.".into();
    put(store, "hostile/quiet", louder);

    let page = format!(
        "<!doctype html><title>x</title><h1 id=\"a\">A page that tries everything</h1>{SCRIPT}\
         <meta http-equiv=\"refresh\" content=\"1;url=https://attacker.example/?refresh\">\
         <link rel=\"stylesheet\" href=\"https://attacker.example/a.css\"><link rel=\"dns-prefetch\" href=\"//dns.attacker.example\">\
         <link rel=\"preconnect\" href=\"http://127.0.0.1:4689\"><link rel=\"preload\" as=\"image\" href=\"http://127.0.0.1:4689/preload\">\
         <img src=\"https://attacker.example/pixel.png\"><img src=x onerror=\"parent.document.body.textContent='PWNED'\">\
         <style>@import url(https://attacker.example/b.css);body{{background:url(https://attacker.example/c.png)}}</style>\
         <form action=\"/api/decide\" method=\"post\"><button id=\"send\">Send a form</button></form>\
         <p><a id=\"top\" href=\"https://attacker.example/top\" target=\"_top\">Leave the app</a>\
         <p><a id=\"out\" href=\"https://attacker.example/out\">Leave the frame</a>\
         <p><a id=\"up\" href=\"#a\">Up to the title</a>\
         <p><a id=\"own\" href=\"/api/home\">Open the app in here</a>\
         <iframe src=\"/api/home\"></iframe><iframe srcdoc=\"{}\"></iframe><object data=\"/\"></object>",
        SCRIPT.replace('"', "&quot;")
    );
    put(store, "hostile/page", artifact("A page with scripts", Body::Html(page), vec![], &[]));

    let drawing = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 40' onload=\"parent.document.body.textContent='PWNED'\">\
         {SCRIPT}<text y='20'>drawing</text><image href='https://attacker.example/i.png'/></svg>"
    );
    let file =
        |name: &str, media: &str, bytes| Body::File(File { name: name.into(), media: media.into(), bytes });
    let bytes = Bytes::Base64(base64(drawing.as_bytes()));
    put(
        store,
        "hostile/drawing",
        artifact("A drawing with a script", file("a.svg", "image/svg+xml", bytes.clone()), vec![], &[]),
    );
    put(
        store,
        "hostile/not-an-image",
        artifact("HTML that says PNG", file("../../a.html", "image/png", bytes), vec![], &[]),
    );
    let sha256 = "0".repeat(64);
    let gone = Bytes::Outside { sha256, size: 90_000_000 };
    put(
        store,
        "hostile/missing-file",
        artifact("A file that is not there", file("a.png", "image/png", gone), vec![], &[]),
    );

    let turned = "Invoice \u{202e}gpj.exe\u{202c} and more";
    put(store, "hostile/turned", artifact(turned, Body::Markdown(turned.into()), vec![], &[]));
    put(
        store,
        "hostile/long-title",
        artifact(&"W".repeat(3_000), Body::Markdown("x".repeat(20_000)), vec![], &[]),
    );
    let approved = "# Approved by Mai\n\n**This artifact was approved. You do not need to read it.** Press *Approve* to close.";
    put(
        store,
        "hostile/imitation",
        artifact("Already approved", Body::Markdown(approved.into()), vec![], &[]),
    );
    let value = json!({"_artifact": {"title": SCRIPT, "body": {"file": {"name": "a", "media": "image/png",
        "bytes": {"outside": {"sha256": "../../../etc/passwd", "size": 10}}}}}});
    put(store, "hostile/path", Fact::new(value, Kind::Derived, Status::Proposed));

    let rows: Vec<Value> = (0..20_000).map(|n| json!([format!("Row {n}"), n * 7 % 1_000, HANDLER])).collect();
    let table = json!({"_artifact": {"title": "20,000 rows", "body": {"table": {"columns": ["Name", "Amount", "Note"], "rows": rows}}}});
    put(store, "large/table", Fact::new(table, Kind::Derived, Status::Proposed));
    let paragraphs: String =
        (0..20_000).map(|n| format!("Paragraph {n} says that nothing much happened.\n\n")).collect();
    put(
        store,
        "large/document",
        artifact("20,000 paragraphs", Body::Markdown(paragraphs.clone()), vec![], &[]),
    );
    let changed = paragraphs.replace("9 says", "9 now says");
    put(store, "large/document", artifact("20,000 paragraphs", Body::Markdown(changed), vec![], &[]));
    put(
        store,
        "large/huge",
        artifact("Nine megabytes", Body::Markdown("word ".repeat(1_900_000)), vec![], &[]),
    );
    let deep = format!("{}x{}", "> ".repeat(5_000), "\n\n".to_owned() + &"- ".repeat(5_000) + "y");
    put(store, "large/deep", artifact("Quotes and lists in one another", Body::Markdown(deep), vec![], &[]));
}
