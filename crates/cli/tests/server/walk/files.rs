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

/// Drops a file of this computer on the first line of the text, as a person does.
#[track_caller]
fn drops(tab: &mut Tab, path: &str) {
    let line = "document.querySelector('#doc [contenteditable=true] > p')";
    tab.until(line);
    let at = tab.run(&format!("(({{ left, top }}) => [left + 20, top + 9])({line}.getBoundingClientRect())"));
    let data = json!({"items": [], "files": [path], "dragOperationsMask": 1});
    for kind in ["dragEnter", "dragOver", "drop"] {
        let event = json!({"type": kind, "x": at[0], "y": at[1], "data": data});
        tab.browser.call("Input.dispatchDragEvent", &event);
    }
}

/// The line of the text that is this file, and what it leads to.
const FILE: &str = "document.querySelector('#doc .file-line .men')";

/// Presses the file with the mouse, and its page shows it in the closed frame.
#[track_caller]
fn opens(tab: &mut Tab) {
    // The line of a file can be there for a moment, go while the page draws again, and come back. It may also be below the fold.
    let open = format!("{FRAME} && {FRAME}.offsetHeight > 3 * {FRAME}.offsetWidth");
    for _ in 0..5 {
        let mut at = Value::Null;
        for _ in 0..40 {
            let scrolled = tab.run(&format!(
                "(() => {{ const one = {FILE}; if (!one) return false; one.scrollIntoView({{ block: 'center', behavior: 'instant' }}); return true; }})()"
            ));
            if scrolled != Value::Bool(true) {
                std::thread::sleep(std::time::Duration::from_millis(50));
                continue;
            }
            std::thread::sleep(std::time::Duration::from_millis(120));
            at = tab.run(&format!(
                "(() => {{ const one = {FILE}; if (!one) return null; const r = one.getBoundingClientRect(); if (r.top < 0 || r.bottom > innerHeight) return null; return [r.left + 5, r.top + r.height / 2]; }})()"
            ));
            if !at.is_null() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        if at.is_null() {
            continue;
        }
        for kind in ["mousePressed", "mouseReleased"] {
            let event = json!({"type": kind, "x": at[0], "y": at[1], "button": "left", "clickCount": 1});
            tab.browser.call("Input.dispatchMouseEvent", &event);
        }
        // The viewer takes a moment to grow into its frame.
        let began = std::time::Instant::now();
        while began.elapsed() < std::time::Duration::from_secs(2) {
            if tab.run(&format!("!!({open})")) == Value::Bool(true) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
    }
    tab.until(&open);
}

/// Scenario: agent-documents: Dropped on a page
#[test]
#[ignore = "it needs a browser"]
fn a_person_drops_a_pdf_on_a_page_and_on_work() {
    let (mut tab, address) = Tab::in_a_new_space("Tea shop");
    let writer = tab.door.folder().key(&address, "agents/writer", "work").1;
    let folder = tempfile::tempdir().unwrap();
    let note = folder.path().join("note.pdf");
    std::fs::write(&note, PDF).unwrap();
    let note = note.to_str().unwrap();

    tab.page("shop", "Shop", "cup");
    tab.page("shop/letter", "Letter", "leaf");
    tab.go("/pages/shop/letter", &says("Words about Letter."));
    drops(&mut tab, note);
    tab.until(&format!("{FILE}.innerText === 'note.pdf'"));
    tab.until("document.querySelector('#saved').textContent === 'Saved'");
    // It stands in the text already, so no table of the pages in here comes for it.
    tab.go("/pages/shop/letter", FILE);
    assert_eq!(tab.run(&says("Filter")), false);
    let file = tab.get("/api/artifact?key=shop/letter/note-pdf");
    assert_eq!((&file["title"], &file["version"]), (&json!("note.pdf"), &json!(1)), "{file}");
    assert_eq!(file["by"], "people/ana", "{file}");
    opens(&mut tab);

    // The same on work that nobody has yet.
    let begin = json!({"title": "Read the note", "text": "Say what is in it.", "writing": true});
    let job = tab.post("/v1/do/job.begin", &begin);
    let page = job["page"]["key"].as_str().unwrap().to_owned();
    tab.go(&format!("/pages/{page}"), &says("Say what is in it."));
    drops(&mut tab, note);
    tab.until(&format!("{FILE}.innerText === 'note.pdf'"));
    tab.until("document.querySelector('#saved').textContent === 'Saved'");
    assert_eq!(tab.post_as(&writer, "/v1/team/claim", &json!({})), Value::Null, "it is not handed over");
    let hand_over =
        "[...document.querySelectorAll('#main button')].find((it) => it.innerText.trim() === 'Hand over')";
    tab.run(&format!("{hand_over}.click()"));
    tab.until("document.querySelector('[aria-label=Work]').innerText.includes('To do')");

    // The agent hears of the file in its order.
    let (claimed, read) = {
        let server = tab.door.server();
        let server = server.as_ref().unwrap();
        let claimed = server.tool(&writer, "claim", &json!({"task": job["task"]})).unwrap();
        let read = server.tool(&writer, "read", &json!({"key": format!("{page}/note-pdf")})).unwrap();
        (claimed, read)
    };
    let link = format!("[[{page}/note-pdf|note.pdf]]");
    assert!(claimed["goal"].as_str().unwrap().contains(&link), "{claimed}");
    // It is no text, so the agent hears how it gets the file, and no bytes of it.
    assert_eq!((&read["files"][0]["file"], &read["files"][0]["text"]), (&json!("note.pdf"), &Value::Null));
    assert!(read["hint"].as_str().unwrap().contains("factkeep artifact get"), "{read}");

    tab.go(&format!("/pages/{page}"), FILE);
    opens(&mut tab);
    tab.ends_clean();
}

/// Scenario: agent-documents: Dropped on a page
/// New work has no page on the server before its first letter. A file can come before that, and nothing gets lost.
#[test]
#[ignore = "it needs a browser"]
fn a_file_is_the_first_thing_in_new_work() {
    let (mut tab, _) = Tab::in_a_new_space("Tea shop");
    let folder = tempfile::tempdir().unwrap();
    let note = folder.path().join("note.pdf");
    std::fs::write(&note, PDF).unwrap();

    tab.go("/tasks", &says("New task"));
    let new =
        "[...document.querySelectorAll('#main button')].find((it) => it.innerText.trim() === 'New task')";
    tab.until(new);
    tab.run(&format!("{new}.click()"));
    tab.until("location.search.includes('new=')");
    drops(&mut tab, note.to_str().unwrap());
    tab.until(&format!("{FILE}.innerText === 'note.pdf'"));
    tab.until("document.querySelector('#saved').textContent === 'Saved'");
    tab.until("location.pathname.startsWith('/pages/')");
    let page = tab.run("location.pathname.slice('/pages/'.length)").as_str().unwrap().to_owned();
    let file = tab.get(&format!("/api/artifact?key={page}/note-pdf"));
    assert_eq!(file["title"], "note.pdf", "it lies below the page that the server made: {file}");
    tab.go(&format!("/pages/{page}"), FILE);
    opens(&mut tab);
    tab.ends_clean();
}
