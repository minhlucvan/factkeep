//! A person says what they need, an agent suggests the pages, and the drafts come: all of it in the window, with real keys.

use serde_json::{Value, json};

use super::frame::Tab;

const WINDOW: &str = "(document.querySelector('.dialog')?.innerText ?? '')";

fn a_shop() -> (Tab, String) {
    let (mut tab, _) = Tab::in_a_new_space("Corner shop");
    tab.page("shop", "Shop", "leaf");
    let writer = tab.door.folder().key(&tab.space(), "agents/writer", "work").1;
    tab.handbook("agents/writer", "Writes short texts.", "place = \"writes\"\nwindow = true\n", true);
    tab.post_as(&writer, "/v1/team/inbox", &json!({}));
    tab.go("/today", "document.querySelector('#side .nav')");
    (tab, writer)
}

fn tool(tab: &Tab, key: &str, name: &str, given: &Value) -> Value {
    let server = tab.door.server();
    server.as_ref().unwrap().tool(key, name, given).unwrap()
}

/// Opens the window for a new page, and writes in its box.
fn says(tab: &mut Tab, words: &str) {
    tab.run("[...document.querySelectorAll('#side .nav')].find((it) => it.innerText.trim() === 'New page').click()");
    let line = "document.querySelector('.dialog [aria-label=\"What do you need?\"]')";
    let send =
        "[...document.querySelectorAll('.dialog button')].find((it) => it.innerText.trim() === 'Send')";
    tab.until(&format!("{line} !== null && {send}?.disabled === false"));
    tab.run(&format!("{line}.focus()"));
    tab.browser.write(words);
}

fn press(tab: &mut Tab, name: &str) {
    let find = format!(
        "[...document.querySelectorAll('.dialog button')].find((it) => it.innerText.trim() === {})",
        json!(name)
    );
    tab.until(&format!("{find} && !{find}.disabled"));
    tab.run(&format!("{find}.focus()"));
    tab.browser.press(&["Enter"]);
}

/// Scenario: web-pages: Nobody said where the pages go
/// Scenario: web-pages: An agent suggests pages
/// Scenario: web-pages: The words of a brief are changed
/// Scenario: web-frame: What waits for an answer
#[test]
#[ignore = "it needs a browser"]
fn pages_are_asked_for_without_a_place() {
    let (mut tab, writer) = a_shop();
    says(&mut tab, "@writer Faro in May");
    press(&mut tab, "Send");
    tab.until(&format!("{WINDOW}.includes('writer thinks about which pages you need.')"));

    // Other words for the same brief, and no second one.
    press(&mut tab, "Change what I said");
    let line = "document.querySelector('.dialog [aria-label=\"What do you need?\"]')";
    tab.until(&format!("{line}?.value === 'Faro in May'"));
    tab.run(&format!("{line}.focus()"));
    tab.run(&format!("{line}.setSelectionRange(99, 99)"));
    tab.browser.write(", with the train");
    press(&mut tab, "Send");
    tab.until(&format!("{WINDOW}.includes('“Faro in May, with the train”')"));
    let briefs = tab.get("/v1/briefs")["briefs"].clone();
    assert_eq!(briefs.as_array().unwrap().len(), 1, "{briefs}");
    let place = briefs[0]["place"].as_str().unwrap().to_owned();
    assert!(place.starts_with("faro") && !place.contains('/'), "{place}");

    let claimed = tool(&tab, &writer, "claim", &json!({}));
    let pages = json!([{"key": place, "title": "Faro"}, {"key": format!("{place}/train"), "title": "Train"}]);
    let suggest =
        json!({"held": claimed["held"], "do": "suggest", "pages": pages, "text": "I guessed the days"});
    tool(&tab, &writer, "hold", &suggest);
    tab.until(&format!(
        "{WINDOW}.includes('writer would make this') && {WINDOW}.includes('I guessed the days')"
    ));
    super::writing::can_be_read(&mut tab);
    let nothing = tab.post("/v1/store/get", &json!({"keys": [place], "at": "latest"}));
    assert_eq!(nothing["records"], json!([null]), "a page is there before anyone said yes");

    // Whoever closes the window finds it among what waits in Today, and it opens again there.
    tab.browser.press(&["Escape"]);
    tab.until("!document.querySelector('.dialog')");
    let row = "[...document.querySelectorAll('[aria-label=\"What waits for you\"] li')].find((it) => it.innerText.includes('writer would make 2 pages'))";
    tab.until(&format!("{row}?.innerText.includes('Faro in May, with the train')"));
    // Whoever goes through what waits comes to it too.
    tab.run("document.querySelector('.today .part a.main').click()");
    let step = "[...document.querySelectorAll('.review nav button')].find((it) => it.innerText.includes('Faro in May, with the train'))";
    tab.until(&format!("!!{step}"));
    tab.run(&format!("{step}.click()"));
    let look = "[...document.querySelectorAll('.review-answers button')].find((it) => it.textContent === 'Look at them')";
    tab.until(&format!("!!{look}"));
    tab.run(&format!("{look}.focus()"));
    tab.browser.press(&["Enter"]);
    tab.until(&format!("{WINDOW}.includes('writer would make this')"));
    tab.browser.press(&["Escape"]);
    tab.until("!document.querySelector('.dialog')");
    tab.go("/today", &format!("!!{row}"));
    tab.run(&format!("{row}.querySelector('button').focus()"));
    tab.browser.press(&["Enter"]);
    tab.until(&format!("{WINDOW}.includes('writer would make this')"));

    press(&mut tab, "Write these 2");
    tab.until("!document.querySelector('.dialog') && document.querySelector('.toast')?.innerText.includes('writer writes')");
    let claimed = tool(&tab, &writer, "claim", &json!({}));
    let page = |key: &str, title: &str| json!({"key": key, "title": title, "markdown": "Words"});
    let push = json!({"held": claimed["held"], "documents": [page(&place, "Faro"), page(&format!("{place}/train"), "Train")],
        "done": true, "note": "Both are written"});
    tool(&tab, &writer, "push", &push);
    tab.sees("Faro");
    tab.ends_clean();
}
