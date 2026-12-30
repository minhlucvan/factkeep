//! A file that an agent hands in: a person sees what is in it, on its page, before they say yes.

use serde_json::{Value, json};

use super::frame::Tab;
use crate::looked_files::{NO_CHART, SALES};

const YES: &str =
    "[...document.querySelectorAll('#main button')].find((it) => it.innerText.trim() === 'Yes')";

/// Whether the page says these words.
fn says(words: &str) -> String {
    format!("document.querySelector('#main').innerText.includes({})", json!(words))
}

/// Hands in this version of a page that is a file.
fn hands_in(tab: &Tab, key: &str, page: &str, saw: Option<u64>, called: &str, bytes: &[u8]) {
    let sha = factkeep_team::files::Hash::of(bytes).to_string();
    let server = tab.door.server();
    server.as_ref().unwrap().with(key, "PUT", &format!("/v1/files/{sha}"), bytes);
    drop(server);
    let kept = json!({"outside": {"sha256": sha, "size": bytes.len()}});
    let file = json!({"name": called, "media": "application/octet-stream", "bytes": kept});
    let artifact = json!({"_artifact": {"title": "Tea in May", "body": {"file": file}}});
    let push = json!({"artifacts": [{"key": page, "saw": saw, "artifact": artifact}]});
    tab.post_as(key, "/v1/team/push", &push);
}

/// The newest version, and whether somebody approved it.
fn stands(tab: &Tab, page: &str) -> (Value, Value) {
    let read = tab.get(&format!("/api/artifact?key={page}"));
    (read["version"].clone(), read["standing"].clone())
}

/// Scenario: file-views: Excel
/// Scenario: file-views: Something without a mark
#[test]
#[ignore = "it needs a browser"]
fn a_person_looks_into_a_workbook_and_says_yes() {
    let (mut tab, address) = Tab::in_a_new_space("Tea shop");
    let writer = tab.door.folder().key(&address, "agents/writer", "work").1;
    hands_in(&tab, &writer, "sales/may", None, "may.xlsx", SALES);
    tab.go("/w/sales/may", &says("2026-05-02"));
    tab.until(&says("Not shown here: 1 chart"));
    tab.until(YES);
    assert_eq!(stands(&tab, "sales/may"), (json!(1), json!("waiting")));
    tab.run(&format!("{YES}.click()"));
    tab.until(&format!("!{YES}"));
    assert_eq!(stands(&tab, "sales/may"), (json!(1), json!("approved")));

    // No cell changed, so only these words tell that the chart is gone.
    hands_in(&tab, &writer, "sales/may", Some(1), "may.xlsx", NO_CHART);
    tab.go("/w/sales/may", &says("Different from version 1, but not shown here: 1 chart is gone."));
    tab.until(YES);
    assert_eq!(stands(&tab, "sales/may"), (json!(2), json!("waiting")));
    tab.run(&format!("{YES}.click()"));
    tab.until(&format!("!{YES}"));
    assert_eq!(stands(&tab, "sales/may"), (json!(2), json!("approved")));
    tab.ends_clean();
}

const FRAME: &str = "document.querySelector('#main iframe')";

/// Three empty pages. The reader finds its parts without a table of them.
const PDF: &[u8] = b"%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n\
2 0 obj<</Type/Pages/Kids[3 0 R 4 0 R 5 0 R]/Count 3>>endobj\n\
3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 612 792]>>endobj\n\
4 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 612 792]>>endobj\n\
5 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 612 792]>>endobj\n\
trailer<</Root 1 0 R>>\n%%EOF\n";

/// Scenario: file-views: PDF
#[test]
#[ignore = "it needs a browser"]
fn a_pdf_stands_in_a_closed_frame() {
    let (mut tab, address) = Tab::in_a_new_space("Tea shop");
    let writer = tab.door.folder().key(&address, "agents/writer", "work").1;
    hands_in(&tab, &writer, "papers/note", None, "note.pdf", PDF);
    // Each page is higher than the frame is wide, and the frame gets its height from what was drawn.
    tab.go("/w/papers/note", &format!("{FRAME}.offsetHeight > 3 * {FRAME}.offsetWidth"));
    assert_eq!(tab.run(&format!("{FRAME}.sandbox.value")), "allow-scripts");
    assert_eq!(tab.run(&format!("{FRAME}.contentDocument")), Value::Null);
    tab.ends_clean();
}
