//! A person asks for a view, an agent makes it, the person says yes, and another person sees it. Then the person
//! keeps one only for herself, and the other person sees nothing of it.

use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::frame::Tab;

/// The view that the agent makes for the person.
const FILE: &str = r#"view = 1
title = "What is in the shop"

[read.notes]
below = "shop"
fields = ["title"]

[work.count]
of = "notes"
how = "count"

[[show]]
look = "number"
value = "{count}"
label = "in the shop"

[[show]]
look = "list"
rows = "notes"
"#;

fn tool(tab: &Tab, key: &str, name: &str, given: &Value) -> Value {
    let server = tab.door.server();
    server.as_ref().unwrap().tool_as(key, Some("run-1"), name, given).unwrap()
}

fn main_words(tab: &mut Tab) -> String {
    tab.run("document.querySelector('#main').innerText").as_str().unwrap().to_owned()
}

/// The task that the person asked for at this scope, once the server has it.
fn task_of(tab: &Tab, scope: &str) -> Value {
    let path = format!("/v1/tasks?limit=50&names=true&scope={scope}&asked_by=people/ana");
    let until = Instant::now() + Duration::from_secs(10);
    loop {
        let server = tab.door.server();
        let answer = server.as_ref().unwrap().with(&tab.key, "GET", &path, b"");
        if answer.status == 200
            && let Some(one) = answer.json()["lines"].as_array().and_then(|all| all.first())
        {
            return one.clone();
        }
        assert!(Instant::now() < until, "no task for {scope}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Scenario: views: A draft on a page
/// Scenario: views: A view only for me
/// Scenario: views: Yours wherever it stands
#[test]
#[ignore = "it needs a browser"]
fn a_person_asks_an_agent_makes_and_another_sees_it() {
    let (mut tab, _) = Tab::in_a_new_space("Corner shop");
    tab.page("shop/a", "A", "leaf");
    tab.page("shop/b", "B", "leaf");
    let writer = tab.door.folder().key(&tab.space(), "agents/writer", "work").1;
    tab.handbook("agents/writer", "Makes views.", "place = \"writes\"\nwindow = true\n", true);
    tab.post_as(&writer, "/v1/team/inbox", &json!({}));

    // A person asks for a view, in the window that stands below the views.
    tab.go("/pages/views", "document.querySelector('#main') && [...document.querySelectorAll('#main button')].some((it) => it.innerText.trim() === 'New view')");
    tab.run("[...document.querySelectorAll('#main button')].find((it) => it.innerText.trim() === 'New view').click()");
    let box_ = "document.querySelector('.dialog [aria-label=\"What do you want to see?\"]')";
    tab.until(&format!("{box_} !== null"));
    tab.run(&format!("{box_}.focus()"));
    tab.browser.write("@writer What is in the shop");
    tab.run("[...document.querySelectorAll('.dialog button')].find((it) => it.innerText.trim() === 'Send').click()");
    tab.until("!document.querySelector('.dialog')");
    let task = task_of(&tab, "views");
    let view = task["scope"].as_str().unwrap().to_owned();
    assert!(view.starts_with("views/"), "{view}");
    // The list says that the agent is asked for it, and the page at its address says how far it is.
    tab.go("/pages/views", "document.querySelector('#main') && document.querySelector('#main').innerText.includes('has not begun')");
    assert!(main_words(&mut tab).contains(&task["title"].as_str().unwrap().to_owned()));
    tab.go(&format!("/pages/{view}"), "document.querySelector('#main') && document.querySelector('#main').innerText.includes('has not begun')");

    // An agent claims the task and makes the view as a draft. Whoever asked sees it, and nobody said yes yet.
    let claimed = tool(&tab, &writer, "claim", &json!({}));
    let held = claimed["held"].clone();
    assert!(held.is_object(), "{claimed}");
    let saved = tab.post_as(
        &writer,
        "/v1/do/view.save",
        &json!({"view": view, "file": FILE, "words": "# Shop\n", "held": held}),
    );
    assert_eq!(saved["view"], view);
    tab.go(&format!("/pages/{view}"), "document.querySelector('#main') && document.querySelector('#main').innerText.includes('waits for your yes')");
    let waiting = main_words(&mut tab);
    assert!(waiting.contains("What is in the shop") && waiting.contains("in the shop"), "{waiting}");

    // The person says yes, and the view shows its real rows.
    let approve = "[...document.querySelectorAll('button')].find((it) => it.innerText.trim() === 'Approve')";
    tab.until(&format!("!!{approve} && !{approve}.disabled"));
    tab.run(&format!("{approve}.click()"));
    tab.until("!document.querySelector('#main').innerText.includes('waits for your yes') && document.querySelector('#main').innerText.includes('in the shop') && document.querySelector('#main').innerText.includes('A') && document.querySelector('#main').innerText.includes('B')");
    let shown = main_words(&mut tab);
    assert!(shown.contains("What is in the shop") && shown.contains("2"), "{shown}");

    // Another person sees it, and no "Yours".
    let ben = tab.door.folder().key(&tab.space(), "people/ben", "work").1;
    tab.door.sign_in_with(&ben);
    tab.go(&format!("/pages/{view}"), "document.querySelector('#main') && document.querySelector('#main').innerText.includes('What is in the shop') && document.querySelector('#main').innerText.includes('A')");
    let his = main_words(&mut tab);
    assert!(his.contains("What is in the shop") && his.contains("2") && !his.contains("Yours"), "{his}");

    // The person keeps one only for herself. She sees it with "Yours" and may look at the one for all.
    tab.door.sign_in_with(&tab.key);
    let mine = FILE.replace("What is in the shop", "What is in the shop for me");
    let kept = tab.post(
        "/v1/do/view.save",
        &json!({"view": view, "file": mine, "words": "# Mine\n", "only_for_me": true}),
    );
    assert_eq!(kept["view"], view);
    tab.go(
        &format!("/pages/{view}"),
        "document.querySelector('#main') && document.querySelector('#main').innerText.includes('Yours')",
    );
    let hers = main_words(&mut tab);
    assert!(
        hers.contains("What is in the shop for me") && hers.contains("Look at the one for all"),
        "{hers}"
    );
    tab.run("[...document.querySelectorAll('#main button')].find((it) => it.innerText.trim() === 'Look at the one for all').click()");
    tab.until("document.querySelector('#main').innerText.includes('What is in the shop') && !document.querySelector('#main').innerText.includes('What is in the shop for me')");
    assert!(!main_words(&mut tab).contains("Yours"));

    // One that only she ever made is in her list with "Yours", and in nobody else's list or page.
    let only = tab.post("/v1/do/view.save", &json!({"view": "views/only-mine", "file": FILE.replace("What is in the shop", "Mine only"), "words": "# Only mine\n", "only_for_me": true}));
    assert_eq!(only["view"], "views/only-mine");
    // Its page opens for her too, with "Yours" and without a one for all to look at.
    tab.go("/pages/views/only-mine", "document.querySelector('#main') && document.querySelector('#main').innerText.includes('Mine only') && document.querySelector('#main').innerText.includes('Yours')");
    let her_only = main_words(&mut tab);
    assert!(her_only.contains("in the shop") && !her_only.contains("Look at the one for all"), "{her_only}");
    tab.go("/pages/views", "document.querySelector('#main') && document.querySelector('#main').innerText.includes('Mine only') && document.querySelector('#main').innerText.includes('Yours')");
    tab.door.sign_in_with(&ben);
    tab.go("/pages/views", "document.querySelector('#main') && !document.querySelector('#main .opening') && document.querySelector('#main').innerText.includes('What is in the shop')");
    let list = main_words(&mut tab);
    assert!(!list.contains("Mine only") && !list.contains("What is in the shop for me"), "{list}");
    tab.go(&format!("/pages/{view}"), "document.querySelector('#main') && document.querySelector('#main').innerText.includes('What is in the shop') && document.querySelector('#main').innerText.includes('A')");
    let again = main_words(&mut tab);
    assert!(
        again.contains("What is in the shop")
            && !again.contains("What is in the shop for me")
            && !again.contains("Mine only")
            && !again.contains("Yours"),
        "{again}"
    );
    tab.ends_clean();
}
