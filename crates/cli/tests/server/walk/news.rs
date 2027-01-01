//! What others do comes by itself, over one open line for all tabs of a browser.

use std::time::{Duration, Instant};

use serde_json::json;

use super::browser::Browser;
use super::frame::Tab;

/// The page of the space has this place in its list.
fn lists(title: &str) -> String {
    format!("[...document.querySelectorAll('#main .lst b > a')].some((it) => it.textContent === '{title}')")
}

/// The same at the side, which stands beside every page.
fn at_the_side(title: &str) -> String {
    format!("[...document.querySelectorAll('#side .go > span[title]')].some((it) => it.title === '{title}')")
}

/// Waits in one tab, however long this may take.
#[track_caller]
fn comes(browser: &mut Browser, wanted: &str, most: Duration) -> Duration {
    let begun = Instant::now();
    let script = format!("Boolean((() => {{ try {{ return {wanted}; }} catch {{ return false; }} }})())");
    while browser.run(&script) != true {
        let words = begun.elapsed() > most;
        assert!(
            !words,
            "this never came: {wanted}. The page says: {}",
            browser.run("document.body.innerText")
        );
        std::thread::sleep(Duration::from_millis(30));
    }
    begun.elapsed()
}

/// Until the browser has this many lines.
#[track_caller]
fn has_lines(tab: &Tab, wanted: usize) {
    let begun = Instant::now();
    while tab.door.lines() != wanted {
        assert!(begun.elapsed().as_secs() < 10, "{} lines are open, and not {wanted}", tab.door.lines());
        std::thread::sleep(Duration::from_millis(30));
    }
}

/// Scenario: web-client: Eight tabs are open
/// Two real tabs show one page. What an agent writes stands in both, without a load.
#[test]
#[ignore = "it needs a browser"]
fn two_tabs_on_one_page_hear_of_a_change() {
    let mut tab = Tab::new();
    tab.page("teas/zhu", "Zhu", "leaf");
    tab.go("/pages", &lists("Teas"));
    has_lines(&tab, 1);
    let address = format!("http://{}/pages", tab.door.address);
    let mut second = tab.browser.beside(&address);
    let soon = Duration::from_secs(5);
    comes(&mut second, &lists("Teas"), soon);
    for browser in [&mut tab.browser, &mut second] {
        browser.run("window.isSame = true");
    }
    tab.page("coffee", "Coffee", "cup");
    comes(&mut second, &lists("Coffee"), soon);
    comes(&mut tab.browser, &lists("Coffee"), soon);
    assert_eq!(tab.door.lines(), 1, "one line is enough for both");

    // The tab with the line goes away, and the other one takes it.
    tab.browser.call("Page.navigate", &json!({"url": "about:blank"}));
    tab.page("milk", "Milk", "cup");
    comes(&mut second, &lists("Milk"), soon);
    has_lines(&tab, 1);
    tab.page("bread", "Bread", "cup");
    comes(&mut second, &lists("Bread"), soon);
    assert_eq!(second.run("window.isSame"), true, "nothing was loaded again");
}

/// Scenario: web-client: The login ends while a person types
/// Scenario: team-app: The server was away
/// Scenario: team-app: The server started again
/// Someone types while others write, while the line is cut, and while the server starts again.
#[test]
#[ignore = "it needs a browser"]
fn who_types_keeps_every_letter() {
    let (mut tab, _) = Tab::in_a_new_space("Corner shop");
    // The code box of the join page is a box that stays while others write and the server starts again.
    tab.go("/start", "document.querySelector('.let-in input')");
    has_lines(&tab, 1);
    tab.run("window.isSame = true; document.querySelector('.let-in input').focus()");
    tab.browser.write("bcd");
    tab.browser.press(&["ArrowLeft"]);
    let typed = "[document.activeElement.value, document.activeElement.selectionStart]";
    assert_eq!(tab.run(typed), json!(["bcd", 2]));
    tab.page("coffee", "Coffee", "cup");
    tab.until(&at_the_side("Coffee"));
    assert_eq!(tab.run(typed), json!(["bcd", 2]), "the words and the place in them");

    // The line is cut, and two pages come meanwhile.
    tab.door.set(&json!({"away": true}));
    tab.until("document.getElementById('news').innerText.includes('The server does not answer')");
    tab.page("milk", "Milk", "cup");
    tab.page("bread", "Bread", "cup");
    assert_eq!(tab.run(&at_the_side("Milk")), false);
    tab.door.set(&json!({"away": false}));
    tab.until(&format!("{} && {}", at_the_side("Milk"), at_the_side("Bread")));
    tab.until("document.getElementById('news').innerText === ''");
    assert_eq!(tab.run(typed), json!(["bcd", 2]));

    // The server forgets who is signed in when it starts again. Until then nobody reads anything here.
    tab.door.restart();
    tab.until("document.querySelector('h1').textContent === 'You are signed out'");
    assert_eq!(tab.run("document.body.innerText.includes('Milk')"), false);
    tab.page("sugar", "Sugar", "cup");
    tab.door.sign_in_with(&tab.key.clone());
    tab.run("document.dispatchEvent(new Event('visibilitychange'))");
    tab.until(&format!("{} && {}", at_the_side("Sugar"), at_the_side("Milk")));
    assert_eq!(tab.run("document.querySelector('.let-in input').value"), "bcd");
    tab.page("salt", "Salt", "cup");
    tab.until(&at_the_side("Salt"));
    assert_eq!(tab.run("window.isSame"), true, "nothing was loaded again");
    tab.ends_clean();
}

/// Scenario: web-client: A network holds the line back
#[test]
#[ignore = "it needs a browser"]
fn where_a_network_holds_the_line_back_it_asks() {
    let mut tab = Tab::new();
    tab.page("teas/zhu", "Zhu", "leaf");
    tab.go("/pages", &lists("Teas"));
    has_lines(&tab, 1);
    let held = Instant::now();
    tab.door.set(&json!({"held": true}));
    tab.page("coffee", "Coffee", "cup");
    comes(&mut tab.browser, &lists("Coffee"), Duration::from_secs(20));
    // The last word came up to 8 seconds before, and the app gives up 13 seconds after it.
    let took = held.elapsed();
    assert!(took >= Duration::from_secs(5), "it came through the line after {took:?}");
    assert_eq!(tab.run("document.getElementById('news').innerText"), "", "the server does answer");
    // From now on it asks and waits, so it hears at once.
    tab.page("milk", "Milk", "cup");
    comes(&mut tab.browser, &lists("Milk"), Duration::from_secs(4));
    assert_eq!(tab.door.lines(), 0);
    tab.ends_clean();
}
