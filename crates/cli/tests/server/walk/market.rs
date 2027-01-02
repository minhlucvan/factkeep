//! The marketplace: an agent of the program is added, and one from a folder of this computer comes in.

use serde_json::{Value, json};

use super::frame::Tab;

const WORDS: &str = "document.querySelector('#main').innerText";

/// How the handbook of an agent stands.
fn setup(tab: &Tab, agent: &str) -> (Value, Value) {
    let how = tab.get(&format!("/v1/agent/setup?agent={agent}"));
    (how["version"].clone(), how["approved"].clone())
}

/// Scenario: marketplace: A person looks for an agent
/// Scenario: marketplace: A folder of one's own
/// Scenario: marketplace: A preset comes built-in
#[test]
#[ignore = "it needs a browser"]
fn an_agent_is_added_from_the_marketplace_and_from_a_folder() {
    let (mut tab, _) = Tab::in_a_new_space("Corner shop");
    tab.go("/marketplace", "document.querySelectorAll('.wares > li').length === 6");
    tab.tab_to("Search the marketplace");
    tab.browser.write("answers");
    tab.until("document.querySelectorAll('.wares > li').length === 1");
    tab.run("document.querySelector('.wares a').click()");
    tab.until(&format!("{WORDS}.includes('sent to DeepSeek')"));
    // A desktop app of this space is there to start the built-in agent; Vault has no key yet.
    tab.get("/v1/desktop/next");
    tab.tab_to("Add researcher");
    tab.browser.press(&["Enter"]);
    // It lands on its own page, with its handbook on it and the one button that is its yes.
    tab.until("location.pathname.endsWith('/agents/researcher') && document.querySelector('#main .one-agent .handbook')");
    tab.until(&format!("{WORDS}.includes('Start researcher — you agree to this handbook')"));
    tab.until(&format!("{WORDS}.includes('Needs a DeepSeek key')"));
    assert_eq!(setup(&tab, "agents/researcher"), (json!(1), json!(null)));
    let words = tab.run(WORDS).as_str().unwrap().to_owned();
    for wanted in ["With", "Built-in", "I find answers in this space", "Needs a DeepSeek key"] {
        assert!(words.contains(wanted), "{wanted} is not in {words}");
    }
    for old in
        ["Set up researcher", "Choose the Mac", "Let it work in a window of my own", "factkeep runner setup"]
    {
        assert!(!words.contains(old), "{old} is in {words}");
    }

    let folder = tempfile::tempdir().unwrap();
    let place = folder.path().join("Stock Helper");
    std::fs::create_dir_all(place.join("skills/count")).unwrap();
    for (name, text) in [
        ("AGENTS.md", "# Role\n\nI count the shelf.\n"),
        ("skills/count/SKILL.md", "---\nname: count\ndescription: Counts.\n---\n\n# Count\n\nCount twice.\n"),
        (".hidden", "This stays here."),
    ] {
        std::fs::write(place.join(name), text).unwrap();
    }
    tab.go("/marketplace", "document.querySelector('.own-folder input[type=file]')");
    let input = json!({"expression": "document.querySelector('.own-folder input[type=file]')"});
    let input = tab.browser.call("Runtime.evaluate", &input)["result"]["objectId"].clone();
    tab.browser.call("DOM.setFileInputFiles", &json!({"files": [place], "objectId": input}));
    tab.until(&format!(
        "location.pathname.endsWith('agents/stock-helper') && {WORDS}.includes('I count the shelf.')"
    ));
    assert_eq!(setup(&tab, "agents/stock-helper"), (json!(1), json!(null)));
    let kept =
        tab.post("/v1/store/get", &json!({"keys": ["agents/stock-helper"], "at": "latest"})).to_string();
    assert!(kept.contains("skills/count/SKILL.md") && !kept.contains(".hidden"), "{kept}");
    tab.ends_clean();
}
