//! Tries each part of the look alone, in a real browser and with keys only, before a page is built with it.
//!
//! ```bash
//! pnpm --dir web run sample
//! cargo test -p factkeep --test server walk::parts -- --ignored
//! ```

use serde_json::{Value, json};

use super::trial::Trial;

/// What a person hears of how many there are. The library sets an unseen mark behind it, so that the same words are read
/// again.
const SAID: &str = "document.querySelector('.menu [role=status]').textContent.replace('\\u2060', '')";
const READ: &str = include_str!("parts.js");

/// The sample, as wide as this, in light or dark.
fn sample(width: u32, scheme: &str) -> Trial {
    let mut page = Trial::built_as("sample", "sample");
    sized(&mut page, width);
    let wanted = json!({"features": [{"name": "prefers-color-scheme", "value": scheme}]});
    page.browser.call("Emulation.setEmulatedMedia", &wanted);
    page
}

fn sized(page: &mut Trial, width: u32) {
    let size = json!({"width": width, "height": 900, "deviceScaleFactor": 1, "mobile": false});
    page.browser.call("Emulation.setDeviceMetricsOverride", &size);
}

#[track_caller]
fn has(heard: &[String], wanted: &str) {
    assert!(heard.iter().any(|one| one.contains(wanted)), "{wanted} is not among {heard:#?}");
}

#[track_caller]
fn can_be_read(page: &mut Trial, what: &str) {
    let found = page.run(READ);
    assert_eq!(found["wrong"], json!([]), "{what}");
    assert!(found["read"].as_u64().unwrap() > 40, "{what}: only {} words were looked at", found["read"]);
}

fn did(page: &mut Trial) -> Value {
    page.run("did.textContent")
}

/// Role, name and state of each part, as a screen reader is told.
#[test]
#[ignore = "it needs a browser"]
fn each_part_has_its_name_and_its_state() {
    let mut page = sample(1130, "light");
    let heard = page.heard();
    for wanted in [
        "button \"Pages in Shop\" expanded=true",
        "link \"Spring offer\"",
        "link \"Money , only for some people\"",
        "group \"Who is here\"",
        "button \"writer , agent, writes\"",
        "note \"\"",
        "region \"Products\"",
        "columnheader \"Price\"",
        "rowheader \"Milk\"",
        "heading \"Set up Corner shop\" level=2",
        "heading \"Start admin , done\" level=3",
        "button \"New page\" hasPopup=\"menu\" expanded=false",
        "button \"Put into the trash\" hasPopup=\"dialog\" expanded=false",
        "button \"Add to favourites\"",
        "textbox \"Name of the page\"",
        "says=\"People read it in the list.\"",
        "status \"\" live=\"polite\"",
    ] {
        has(&heard, wanted);
    }
    let marks = "[document.querySelectorAll('[aria-current=page]').length, document.querySelector('[aria-current=step] h3')?.textContent]";
    assert_eq!(page.run(marks), json!([1, "Choose what comes in"]));
    // No sign and no tile has words of its own.
    let signs = "[...document.querySelectorAll('svg, .tile, .mark')].every((one) => one.closest('[aria-hidden=true]'))";
    assert_eq!(page.run(signs), true);
    page.ends_clean();
}

#[test]
#[ignore = "it needs a browser"]
fn a_menu_and_a_dialog_give_the_keyboard_back() {
    for width in [1130, 375] {
        let mut page = sample(width, "light");
        page.run("document.getElementById('new').focus()");
        page.press(&["Enter"]);
        let heard = page.heard();
        has(&heard, "menu \"New page\"");
        has(&heard, "group \"New in Shop\"");
        has(&heard, "menuitem \"Space A place with members, pages and a journal\" focused=true");
        page.press(&["ArrowDown", "ArrowDown", "Enter"]);
        assert_eq!((page.at(), did(&mut page)), ("new".into(), json!("work")), "{width}");
        page.press(&["Enter", "d", "Enter"]);
        assert_eq!(did(&mut page), "work", "what is off cannot be chosen");
        page.press(&["Escape"]);
        assert_eq!(page.at(), "new", "{width}");

        page.press(&["Tab"]);
        assert_eq!(page.at(), "trash");
        page.press(&["Enter"]);
        let heard = page.heard();
        has(&heard, "dialog \"Put Milk into the trash?\"");
        has(&heard, "says=\"Three pages link to it. It can come back for 30 days.\"");
        let inside = "!!document.activeElement.closest('[role=dialog]')";
        for _ in 0..4 {
            assert_eq!(page.run(inside), true, "the keyboard left an open dialog");
            page.press(&["Tab"]);
        }
        page.press(&["Escape"]);
        assert_eq!((page.at(), did(&mut page)), ("trash".into(), json!("work")), "{width}");
        page.ends_clean();
    }
}

#[test]
#[ignore = "it needs a browser"]
fn one_of_two_hundred_names_is_found_with_keys() {
    for width in [1130, 375] {
        let mut page = sample(width, "light");
        page.run("document.querySelector('#boxes input').focus()");
        page.write("chl");
        let found = page.run("document.querySelectorAll('[role=option]').length");
        let heard = page.heard();
        has(&heard, "combobox \"Who should know this\"");
        has(&heard, "expanded=true");
        assert_eq!(page.run(SAID), format!("{found} people"));
        page.press(&["ArrowDown", "Enter"]);
        let name = page.run("document.activeElement.value");
        assert_eq!(name, "Chloé Brandt, Office", "{width}");
        page.press(&["ArrowDown"]);
        assert_eq!(page.run("document.querySelectorAll('[role=option]').length"), 200);
        assert_eq!(page.run(SAID), "200 people");
        page.press(&["Escape"]);
        assert_eq!(page.run("document.querySelectorAll('[role=option]').length"), 0);
        assert_eq!(page.run("document.activeElement.value"), name, "{width}");
        page.ends_clean();
    }
}

/// The order of the keyboard is that of the page, and a list that closes is said.
#[test]
#[ignore = "it needs a browser"]
fn the_keyboard_goes_through_the_page_in_order() {
    let mut page = sample(1130, "light");
    page.press(&["Tab"]);
    let name = "document.activeElement.ariaLabel || document.activeElement.textContent || document.activeElement.placeholder";
    assert_eq!(page.run(name), "Pages in Shop");
    page.press(&["Enter"]);
    has(&page.heard(), "button \"Pages in Shop\" focused=true expanded=false");
    page.press(&["Enter"]);
    let mut order = Vec::new();
    for _ in 0..22 {
        page.press(&["Tab"]);
        order.push(page.run(name).as_str().unwrap().split(',').next().unwrap().to_owned());
    }
    let wanted = [
        "Shop",
        "Spring offer",
        "Money",
        "A favourite with a name that is far too long",
        "Analooks after",
        "Bensays yes",
        "writer",
        "Still right",
        "Products",
        "Milk",
        "Honey",
        "Rye bread",
        "Coffee",
        "Yes",
        "New page",
        "Put into the trash",
        "Add to favourites",
        "Search for a person",
        "Untitled",
    ];
    assert_eq!(order[..wanted.len()], wanted);
    page.ends_clean();
}

#[test]
#[ignore = "it needs a browser"]
fn words_can_be_read_in_each_look() {
    for (width, scheme) in [(1130, "light"), (1130, "dark"), (375, "light"), (375, "dark")] {
        let mut page = sample(width, scheme);
        can_be_read(&mut page, &format!("{width} {scheme}"));
        page.run("document.getElementById('new').click()");
        page.press(&["ArrowDown"]);
        can_be_read(&mut page, &format!("{width} {scheme}, with the menu"));
        page.press(&["Escape"]);
        // Letters twice as large, as a person sets it in the browser.
        page.run("document.documentElement.style.fontSize = '200%'");
        can_be_read(&mut page, &format!("{width} {scheme}, large letters"));
        page.run("document.documentElement.style.fontSize = ''");
        // The accent is the colour of the page.
        let accent = if scheme == "light" { "oklch(1 0 0)" } else { "oklch(0.21 0 0)" };
        let theme =
            json!({"v": 1, "name": "Strange", "accent": accent, "neutral": "plain", "contrast": "soft"});
        page.run(&format!("location.search = new URLSearchParams({{ theme: '{theme}' }}); 0"));
        page.run("new Promise((done) => setTimeout(done, 1000))");
        assert_ne!(page.run("document.documentElement.style.getPropertyValue('--act')"), "");
        can_be_read(&mut page, &format!("{width} {scheme}, a strange theme"));
    }
}

/// Pictures to lay beside the approved design. Nothing is judged here.
#[test]
#[ignore = "it writes pictures into the folder in FACTKEEP_PICTURES"]
fn pictures_of_each_part() {
    let Ok(folder) = std::env::var("FACTKEEP_PICTURES") else { return };
    for (name, width, scheme) in [("wide", 1130, "light"), ("phone", 375, "light"), ("dark", 1130, "dark")] {
        let mut page = sample(width, scheme);
        for id in [
            "",
            "side",
            "tile",
            "people",
            "yellow",
            "properties",
            "table",
            "steps",
            "menu",
            "search",
            "dialog",
        ] {
            let open = match id {
                "menu" => "document.getElementById('new').click()",
                "search" => "document.querySelector('#boxes input').focus()",
                "dialog" => "document.getElementById('trash').click()",
                _ => "0",
            };
            page.run(open);
            if id == "search" {
                page.write("ch");
            }
            page.run("new Promise((done) => setTimeout(done, 300))");
            let of = match id {
                "" => "body".into(),
                "menu" | "search" => ".menu".into(),
                "dialog" => ".dialog".into(),
                _ => format!("#{id}"),
            };
            let at = page.run(&format!("(({{ x, y, width, height }}) => ({{ x: x + scrollX, y: y + scrollY, width, height, scale: 1.5 }}))(document.querySelector('{of}').getBoundingClientRect())"));
            let shot = page.browser.call(
                "Page.captureScreenshot",
                &json!({"format": "png", "clip": at, "captureBeyondViewport": true}),
            );
            let id = if id.is_empty() { "all" } else { id };
            std::fs::write(format!("{folder}/{id}-{name}.png.base64"), shot["data"].as_str().unwrap())
                .unwrap();
            page.press(&["Escape"]);
        }
    }
}
