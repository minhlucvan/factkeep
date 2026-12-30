//! What a person sees of an Excel, Word, PowerPoint or PDF file, and who sees it.

use serde_json::{Value, json};

use crate::client::{Answer, Folder, Server};

/// All of them are invented. The programs that made them stand in `crates/office/tests/by_others.rs`.
pub const SALES: &[u8] = include_bytes!("../../../office/tests/files/by-openpyxl.xlsx");
pub const PLAN: &[u8] = include_bytes!("../../../office/tests/files/by-python-docx.docx");
pub const DECK: &[u8] = include_bytes!("../../../office/tests/files/by-python-pptx.pptx");
pub const NO_CHART: &[u8] = include_bytes!("../../../office/tests/files/by-openpyxl-no-chart.xlsx");
const SAVED_AGAIN: &[u8] = include_bytes!("../../../office/tests/files/by-openpyxl-saved-again.xlsx");
const PDF: &[u8] = b"%PDF-1.7 invented";

pub struct Office {
    pub folder: Folder,
    pub server: Server,
    pub writer: String,
    pub ana: String,
}

impl Office {
    pub fn new() -> Self {
        let folder = Folder::new();
        let writer = folder.key("acme", "agents/writer", "work").1;
        let ana = folder.key("acme", "people/ana", "manage").1;
        let server = folder.serve();
        Self { folder, server, writer, ana }
    }

    pub fn keep(&self, key: &str, bytes: &[u8]) -> Value {
        let sha = factkeep_team::files::Hash::of(bytes).to_string();
        self.server.with(key, "PUT", &format!("/v1/files/{sha}"), bytes);
        json!({"sha256": sha, "size": bytes.len()})
    }

    /// Puts a page in whose body is this.
    pub fn put(&self, key: &str, name: &str, saw: Option<u64>, title: &str, body: &Value) {
        let page = json!({"_artifact": {"title": title, "body": body}});
        let push = json!({"artifacts": [{"key": name, "saw": saw, "artifact": page}]});
        self.server.post(key, "/v1/team/push", &push).is(200);
    }

    /// The same for one file.
    pub fn file(&self, key: &str, name: &str, saw: Option<u64>, called: &str, bytes: &[u8]) {
        let file = json!({"name": called, "media": "application/octet-stream", "bytes": {"outside": self.keep(key, bytes)}});
        self.put(key, name, saw, "A document", &json!({"file": file}));
    }

    pub fn ask(&self, key: &str, more: &str) -> Answer {
        self.server.with(key, "GET", &format!("/v1/page/look?{more}"), b"")
    }

    /// What a person sees.
    pub fn look(&self, more: &str) -> Value {
        self.ask(&self.ana, more).is(200).json()
    }
}

/// The addresses of the cells or paragraphs, each with what it shows.
fn shown(look: &Value, list: &str) -> Vec<String> {
    let one =
        |one: &Value| format!("{}: {}", one["at"].as_str().unwrap(), one["shows"].as_str().unwrap_or("-"));
    look["file"][list].as_array().unwrap().iter().map(one).collect()
}

fn not_shown(look: &Value) -> Vec<&str> {
    look["file"]["not_shown"].as_array().unwrap().iter().map(|one| one["what"].as_str().unwrap()).collect()
}

/// Scenario: file-views: Excel
/// Scenario: file-views: A chart and a comment
#[test]
fn a_workbook_shows_its_cells_and_names_what_is_left_out() {
    let office = Office::new();
    office.file(&office.writer, "sales/may", None, "may.xlsx", SALES);
    let look = office.look("key=sales/may");
    let file = &look["file"];
    assert_eq!((&look["key"], &look["version"]), (&json!("sales/may"), &json!(1)), "{look}");
    assert_eq!(
        (&file["name"], &file["kind"], &file["sheet"]),
        (&json!("may.xlsx"), &json!("excel"), &json!("May"))
    );
    let sheets: Vec<_> = file["sheets"].as_array().unwrap().iter().map(|sheet| &sheet["name"]).collect();
    assert_eq!(sheets, ["May", "Year's sum"]);
    let cells = shown(&look, "cells");
    assert_eq!(cells.len(), 22, "{cells:?}");
    assert_eq!((cells[0].as_str(), cells[5].as_str()), ("A1: Tea", "C2: 2026-05-02"));
    // The program that made it calculated nothing, and nobody may take that for an empty cell.
    let sum = file["cells"].as_array().unwrap().last().unwrap();
    assert_eq!((&sum["at"], &sum["formula"], sum.get("shows")), (&json!("B9"), &json!("SUM(B2:B7)"), None));
    let left_out = not_shown(&look);
    assert!(left_out.contains(&"chart") && left_out.contains(&"no_result"), "{left_out:?}");

    let second = office.look("key=sales/may&sheet=Year%27s%20sum");
    assert_eq!(second["file"]["cells"][0]["formula"], "May!B9*2", "{second}");
    office.ask(&office.ana, "key=sales/may&sheet=June").refused(400, "invalid");
}

/// Scenario: file-views: Something without a mark
/// Scenario: file-views: Only saved anew
#[test]
fn a_chart_that_was_taken_out_is_named_without_a_mark() {
    let office = Office::new();
    for (saw, bytes) in [(None, SALES), (Some(1), SAVED_AGAIN), (Some(2), NO_CHART)] {
        office.file(&office.writer, "sales/may", saw, "may.xlsx", bytes);
    }
    let unseen =
        |more: &str| office.look(&format!("key=sales/may&{more}"))["file"].get("unseen_changes").cloned();
    assert_eq!(unseen("version=2&since=1"), Some(json!([])));
    assert_eq!(unseen("version=3&since=1"), Some(json!([{"what": "chart", "change": "gone", "count": 1}])));
    // Nobody asked for a comparison.
    assert_eq!(unseen("version=3"), None);
}

/// Scenario: file-views: Word
#[test]
fn a_word_file_shows_headings_words_and_tables_in_order() {
    let office = Office::new();
    office.file(&office.writer, "plans/week", None, "week.docx", PLAN);
    let look = office.look("key=plans/week");
    assert_eq!(look["file"]["kind"], "word", "{look}");
    let all = shown(&look, "paragraphs");
    assert_eq!(all[..2], ["paragraph 1: Weekly plan", "paragraph 2: Order 40 boxes of milk."]);
    let paragraphs = look["file"]["paragraphs"].as_array().unwrap();
    assert_eq!((&paragraphs[0]["level"], paragraphs[1].get("level")), (&json!(1), None));
    let cell = |at: usize| (&paragraphs[at]["shows"], &paragraphs[at]["table"]);
    assert_eq!(cell(2), (&json!("Tea"), &json!({"number": 1, "row": 1, "column": 1})));
    assert_eq!(cell(3), (&json!("7 boxes"), &json!({"number": 1, "row": 1, "column": 2})));
}

#[test]
fn slides_come_with_their_titles_and_notes() {
    let office = Office::new();
    office.file(&office.writer, "decks/milk", None, "milk.pptx", DECK);
    let look = office.look("key=decks/milk");
    assert_eq!(look["file"]["kind"], "powerpoint", "{look}");
    let titles: Vec<_> = look["file"]["slides"].as_array().unwrap().iter().map(|one| &one["title"]).collect();
    assert_eq!(titles, ["Milk plan", "40 boxes"]);
    let second = &look["file"]["paragraphs"][1];
    assert_eq!((&second["slide"], &second["shows"]), (&json!(1), &json!("We need 40 boxes")), "{look}");
    assert!(look["file"]["paragraphs"].as_array().unwrap().iter().any(|one| one["area"] == "slide_notes"));
}

/// Scenario: file-views: One cell
#[test]
fn a_new_version_marks_one_cell_and_what_follows_from_it() {
    let office = Office::new();
    office.file(&office.writer, "sales/may", None, "may.xlsx", SALES);
    let edits = json!({"edits": [{"key": "sales/may", "saw": 1,
        "edits": [{"cell": "May!B7", "value": 443}]}]});
    office.server.tool_as(&office.writer, Some("run-1"), "push", &edits).unwrap();
    let look = office.look("key=sales/may&since=1");
    assert_eq!((&look["version"], &look["since"]), (&json!(2), &json!(1)));
    let marked: Vec<_> =
        look["file"]["cells"].as_array().unwrap().iter().filter(|one| one.get("change").is_some()).collect();
    assert_eq!(marked.len(), 1, "{marked:?}");
    let [at, was, shows, change] = ["at", "was", "shows", "change"].map(|name| &marked[0][name]);
    assert_eq!((at, was, shows, change), (&json!("B7"), &json!("70"), &json!("443"), &json!("changed")));
    assert_eq!(look["file"]["sheets"][0]["changed"], 1, "{look}");
    // The older version is still what it was.
    assert!(shown(&office.look("key=sales/may&version=1"), "cells").contains(&"B7: 70".to_owned()));
}

/// Scenario: file-views: Without the right
#[test]
fn whoever_may_not_read_the_file_hears_that_nothing_is_there() {
    let office = Office::new();
    office.file(&office.writer, "sales/may", None, "may.xlsx", SALES);
    let bob = office.folder.key("beta", "people/bob", "manage").1;
    let (hidden, missing) = (office.ask(&bob, "key=sales/may"), office.ask(&bob, "key=sales/june"));
    assert_eq!((hidden.status, missing.status), (404, 404));
    assert_eq!(hidden.text().replace("sales/may", "sales/june"), missing.text());
    let id = office.look("key=sales/may")["id"].as_str().unwrap().to_owned();
    assert_eq!(office.ask(&bob, &format!("id={id}")).status, 404);
    // A key that may only read sees all of it, and one that has ended sees nothing.
    let (guest, secret) = office.folder.key("acme", "people/guest", "read");
    office.ask(&secret, "key=sales/may").is(200);
    crate::client::said(&["server", "key", "end", &guest, "--dir", office.folder.text()]);
    office.ask(&secret, "key=sales/may").refused(401, "no_key");
}

/// Scenario: file-views: Too large, locked or damaged
/// Scenario: file-views: PDF
#[test]
fn what_cannot_be_opened_says_why() {
    let office = Office::new();
    let files = json!({"offer.pdf": office.keep(&office.writer, PDF), "broken.xlsx": office.keep(&office.writer, &SALES[..900]),
        "old.xls": office.keep(&office.writer, b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1 invented"),
        "notes.txt": office.keep(&office.writer, b"tea"), "may.xlsx": office.keep(&office.writer, SALES)});
    office.put(&office.writer, "shop", None, "Shop", &json!({"folder": files}));
    let look = |path: &str| office.look(&format!("key=shop&path={path}"))["file"].clone();
    for path in ["broken.xlsx", "old.xls"] {
        let file = look(path);
        assert!(file["unopened"]["why"].is_string(), "{path}: {file}");
        assert_eq!((file.get("cells"), &file["search"]), (None, &json!("nothing")), "{path}: {file}");
    }
    assert_eq!(look("broken.xlsx")["unopened"]["why"], "damaged");
    // The browser opens a PDF, and the words in it are not found.
    let pdf = look("offer.pdf");
    assert_eq!(
        (&pdf["kind"], &pdf["search"], &pdf["size"]),
        (&json!("pdf"), &json!("nothing"), &json!(PDF.len()))
    );
    assert_eq!(pdf.get("unopened"), None, "{pdf}");
    assert_eq!(look("notes.txt")["kind"], "other");
    // One that cannot be opened is in nobody's way.
    assert_eq!(look("may.xlsx")["sheet"], "May");
    office.ask(&office.ana, "key=shop").refused(400, "invalid");
    office.ask(&office.ana, "key=shop&path=june.xlsx").refused(400, "invalid");
    office.put(&office.writer, "plan", None, "Plan", &json!({"markdown": "Four."}));
    office.ask(&office.ana, "key=plan").refused(400, "invalid");
}
