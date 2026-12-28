//! Tries each part of the look alone, in a real browser and with keys only, before a page is built with it.
//!
//! ```bash
//! pnpm --dir web run sample
//! cargo test -p factkeep --test server walk::parts -- --ignored
//! ```

use serde_json::{Value, json};

use super::browser::Browser;
use super::trial::Trial;

/// What a person hears of how many there are. The library sets an unseen mark behind it, so that the same words are read
/// again.
const SAID: &str = "document.querySelector('.menu [role=status]').textContent.replace('\\u2060', '')";
pub(super) const READ: &str = include_str!("parts.js");

/// The sample, as wide as this, in light or dark.
fn sample(width: u32, scheme: &str) -> Trial {
    let mut page = Trial::built_as("sample", "sample");
    sized(&mut page, width, 900);
    let wanted = json!({"features": [{"name": "prefers-color-scheme", "value": scheme}]});
    page.browser.call("Emulation.setEmulatedMedia", &wanted);
    page
}

pub(super) fn sized(page: &mut Browser, width: u32, height: u32) {
    let size = json!({"width": width, "height": height, "deviceScaleFactor": 1, "mobile": false});
    page.call("Emulation.setDeviceMetricsOverride", &size);
}

#[track_caller]
pub(super) fn has(heard: &[String], wanted: &str) {
    assert!(heard.iter().any(|one| one.contains(wanted)), "{wanted} is not among {heard:#?}");
}

#[track_caller]
fn can_be_read(page: &mut Browser, what: &str) {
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
        "list \"Who is here\"",
        "link \"writer , agent, writes\"",
        "note \"\"",
        "region \"Products\"",
        "columnheader \"Price\"",
        "rowheader \"Milk\"",
        "heading \"Set up Corner shop\" level=2",
        "heading \"Start admin , done\" level=3",
        "button \"New page\" hasPopup=\"menu\" expanded=false",
        "button \"Put into the trash\"",
        "button \"End the key\" hasPopup=\"dialog\" expanded=false",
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
    let signs = "[...document.querySelectorAll('svg, .glyph, .pic, .mark')].every((one) => one.closest('[aria-hidden=true]'))";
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

        page.run("document.getElementById('end').focus()");
        page.press(&["Enter"]);
        let heard = page.heard();
        has(&heard, "dialog \"End the key of writer?\"");
        has(&heard, "says=\"Its computer is out at once. This cannot be undone.\"");
        let inside = "!!document.activeElement.closest('[role=dialog]')";
        for _ in 0..4 {
            assert_eq!(page.run(inside), true, "the keyboard left an open dialog");
            page.press(&["Tab"]);
        }
        page.press(&["Escape"]);
        assert_eq!((page.at(), did(&mut page)), ("end".into(), json!("work")), "{width}");
        page.ends_clean();
    }
}

/// What can be undone asks nothing. It is done, and below stands the way back.
#[test]
#[ignore = "it needs a browser"]
fn what_can_be_undone_asks_nothing() {
    for width in [1130, 375] {
        let mut page = sample(width, "light");
        has(&page.heard(), "status \"\" live=\"polite\"");
        page.run("document.getElementById('trash').focus()");
        page.press(&["Enter"]);
        assert_eq!(did(&mut page), "In the trash", "it is done at once");
        let toast = "document.querySelector('.toast')";
        assert_eq!(page.run(&format!("{toast}.innerText.replace(/\\s+/g, ' ')")), "In the trash. Undo");
        let place = page.run(&format!("(({{ left, right, bottom }}) => [Math.round(innerHeight - bottom), Math.abs(left - (document.documentElement.clientWidth - right)) < 2])({toast}.querySelector('p').getBoundingClientRect())"));
        assert_eq!(place, json!([22, true]), "{width}");
        // Whoever is about to press it still finds it there, however long that takes.
        page.run(&format!("{toast}.querySelector('button').focus()"));
        page.run("new Promise((done) => setTimeout(done, 7000))");
        has(&page.heard(), "button \"Undo\" focused=true");
        page.press(&["Enter"]);
        assert_eq!((did(&mut page), page.at()), (json!("Back again"), "trash".into()), "{width}");
        assert_eq!(page.run(&format!("{toast}.textContent")), "");
        page.press(&["Enter"]);
        page.run("new Promise((done) => setTimeout(done, 7000))");
        assert_eq!(page.run(&format!("{toast}.textContent")), "", "it goes away by itself");
        page.ends_clean();
    }
}

#[test]
#[ignore = "it needs a browser"]
fn one_of_two_hundred_names_is_found_with_keys() {
    let shown = "document.querySelectorAll('[role=option]').length";
    for width in [1130, 375] {
        let mut page = sample(width, "light");
        page.run("document.getElementById('who').focus()");
        page.press(&["Enter"]);
        assert_eq!(page.run("!!document.activeElement.closest('.menu')"), true, "the box is in the menu");
        page.write("chl");
        let found = page.run(shown);
        let heard = page.heard();
        has(&heard, "combobox \"Who should know this\"");
        assert_eq!(page.run(SAID), format!("{found} people"));
        let row = "(({ children: [sign, words] }) => [sign.matches('svg.i'), words.firstChild.textContent, words.querySelector('small').textContent])(document.querySelector('[role=option]'))";
        assert_eq!(page.run(row), json!([true, "Chloé Abel", "Office"]));
        page.press(&["ArrowDown", "Enter"]);
        assert_eq!(
            (page.at(), page.run("who.textContent")),
            ("who".into(), json!("Chloé Brandt")),
            "{width}"
        );
        page.press(&["Enter"]);
        assert_eq!(page.run(shown), 200, "all of them are offered again");
        assert_eq!(page.run(SAID), "200 people");
        // The second word finds someone too.
        page.write("workshop");
        assert_eq!(page.run(shown), 100);
        page.press(&["Escape"]);
        assert_eq!(page.run(shown), 0);
        assert_eq!(
            (page.at(), page.run("who.textContent")),
            ("who".into(), json!("Chloé Brandt")),
            "{width}"
        );
        page.ends_clean();
    }
}

#[test]
#[ignore = "it needs a browser"]
fn the_parts_have_the_sizes_of_the_design() {
    let mut page = sample(1130, "light");
    let quiet = page.run("(({ fontSize, padding, height }) => [fontSize, padding, parseFloat(height) < 34])(getComputedStyle(document.querySelector('.button.quiet')))");
    assert_eq!(quiet, json!(["14.5px", "5px 8px", true]));
    page.run("document.getElementById('who').click()");
    let count = page.run("document.querySelector('.menu [role=status]').getBoundingClientRect().width");
    assert_eq!(count, 1);
    page.press(&["Escape"]);
    // The whole cell with the name can be pressed, and says so with its ground alone.
    page.run("document.getElementById('table').scrollIntoView()");
    let at = page.run("(({ right, bottom }) => ({ x: right - 4, y: bottom - 4 }))(document.querySelector('#table tbody th').getBoundingClientRect())");
    for kind in ["mouseMoved", "mousePressed", "mouseReleased"] {
        let count = u8::from(kind != "mouseMoved");
        page.browser.call(
            "Input.dispatchMouseEvent",
            &json!({"type": kind, "x": at["x"], "y": at["y"], "button": "left", "clickCount": count}),
        );
    }
    assert_eq!(did(&mut page), "milk");
    let cell = page.run("(() => { const cell = document.querySelector('#table tbody th'); const probe = document.body.appendChild(document.createElement('i')); probe.style.setProperty('background-color', 'var(--hover)'); const wanted = getComputedStyle(probe).backgroundColor; probe.remove(); const link = cell.querySelector('a'); return [getComputedStyle(link).backgroundColor === wanted, getComputedStyle(link).textDecorationLine, Math.round(cell.getBoundingClientRect().height)]; })()");
    assert_eq!(cell, json!([true, "none", 38]));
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
        "Ana looks after",
        "Ben says yes",
        "writer",
        "Members",
        "Still right",
        "Products",
        "Milk",
        "Honey",
        "Rye bread",
        "Coffee",
        "Yes",
        "New page",
        "Put into the trash",
        "End the key",
        "Add to favourites",
        "Who should know this",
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
        let address = format!("`${{location.pathname}}?${{new URLSearchParams({{ theme: '{theme}' }})}}`");
        let address = page.run(&format!("new URL({address}, location.href).href"));
        // This answers when the new page has come, so that nobody asks the one that goes.
        page.browser.call("Page.navigate", &json!({"url": address}));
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
            "toast",
        ] {
            let open = match id {
                "menu" => "document.getElementById('new').click()",
                "search" => "document.getElementById('who').click()",
                "dialog" => "document.getElementById('end').click()",
                "toast" => "document.getElementById('trash').click()",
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
                "toast" => ".toast p".into(),
                _ => format!("#{id}"),
            };
            let at = page.run(&format!("(({{ x, y, width, height }}) => ({{ x: x + scrollX, y: y + scrollY, width, height, scale: 1.5 }}))(document.querySelector('{of}').getBoundingClientRect())"));
            let shot = page.browser.call(
                "Page.captureScreenshot",
                &json!({"format": "png", "clip": at, "captureBeyondViewport": true}),
            );
            let id = if id.is_empty() { "all" } else { id };
            // The walk of the frame has pictures of its own that are called `people` and `side`.
            std::fs::write(format!("{folder}/part-{id}-{name}.png.base64"), shot["data"].as_str().unwrap())
                .unwrap();
            page.press(&["Escape"]);
        }
    }
}
