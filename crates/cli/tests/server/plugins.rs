//! What people see of the bundles of a team, and how someone tries one before it is handed in.

use std::fs;

use serde_json::{Value, json};

use super::bundles::{BEST, PASSWORD, PRICE_MOVED, PYTHON, Shop};
use super::client::{contains, everything};
use super::commands::{Someone, err};

impl Shop {
    /// The only bundle on the page, as its script gets it.
    fn page(&self) -> Value {
        let all = self.server.with(&self.ana, "GET", "/api/plugins", b"").is(200).json();
        assert_eq!(all["plugins"].as_array().unwrap().len(), 1, "{all}");
        all["plugins"][0].clone()
    }

    /// The same page, as an agent reads it.
    fn read(&self) -> String {
        self.server.with(&self.planner, "GET", "/plugins", b"").is(200).text()
    }
}

/// Scenario: plugin-bundles: A person looks at the plugins
#[test]
fn a_page_shows_what_a_bundle_does() {
    let shop = Shop::new();
    shop.hand_in(None, PRICE_MOVED, "import sys\nsys.exit('no table')");
    let new = shop.page();
    assert_eq!(new["versions"][0]["state"], "waiting", "{new}");
    assert_eq!(new["seen"], Value::Null);
    assert!(shop.read().contains("nothing answers"), "{}", shop.read());
    shop.judge(1, "approve");
    assert_eq!(shop.page()["seen"], Value::Null, "an approval is no runner");
    assert!(shop.read().contains("factkeep runner allow shop/plugins/sales"), "{}", shop.read());
    shop.allow(1);
    for price in 1..=6 {
        shop.price("tea", price);
        shop.run();
    }
    shop.hand_in(Some(1), PRICE_MOVED, BEST);

    let page = shop.page();
    let versions = page["versions"].as_array().unwrap();
    let states: Vec<_> = versions.iter().map(|one| (&one["version"], &one["state"])).collect();
    assert_eq!(states, [(&json!(1), &json!("approved")), (&json!(2), &json!("waiting"))]);
    assert_eq!(
        (&versions[0]["decided_by"], &versions[1]["by"]),
        (&json!("people/ana"), &json!("agents/planner"))
    );
    let files = |version: usize| -> Vec<(String, String)> {
        let word = |value: &Value| value.as_str().unwrap().to_owned();
        let files = versions[version]["files"].as_array().unwrap();
        files.iter().map(|file| (word(&file["path"]), word(&file["change"]))).collect()
    };
    assert_eq!(files(1), [("lines.py".into(), "changed".into()), ("plugin.toml".into(), "same".into())]);
    assert_eq!(versions[0]["bundle"]["tools"]["lines"]["about"], "Which month sold best");
    assert_eq!((&page["answered"], &page["failed"], &page["open"]), (&json!(0), &json!(5), &json!(0)));
    let trigger = &page["triggers"]["price-moved"];
    assert_eq!((&trigger["asked"], &trigger["stopped"]["by"]), (&json!(5), &json!("failures")), "{trigger}");
    assert!(trigger["stopped"]["why"].as_str().unwrap().contains("no table"), "{trigger}");
    assert_eq!(trigger["last"][0]["event"]["version"], 5, "the newest comes first: {trigger}");
    assert_eq!(page["seen"]["by"], "agents/runner");

    let read = shop.read();
    for part in [
        "/w/shop/plugins/sales?v=1",
        "/w/shop/plugins/sales?v=2",
        "lines.py",
        "Which month sold best",
        "price-moved",
        "no table",
        "agents/runner",
        "approved by people/ana",
        "0 answered, 5 failed",
    ] {
        assert!(read.contains(part), "{part}: {read}");
    }
    // What it answers after a person looked again counts from there.
    shop.judge(1, "approve");
    assert_eq!(shop.page()["triggers"]["price-moved"]["stopped"], Value::Null);
}

/// Another workspace sees nothing of it, and a bundle that cannot be read hides no other.
#[test]
fn a_page_shows_only_its_own_workspace() {
    let shop = Shop::new();
    shop.hand_in(None, "", BEST);
    let other = shop.folder.key("beta", "people/ben", "approve").1;
    assert_eq!(shop.server.with(&other, "GET", "/api/plugins", b"").json(), json!({"plugins": []}));
    let text = shop.server.with(&other, "GET", "/plugins", b"").is(200).text();
    assert!(!text.contains("sales"), "{text}");
}

/// Someone with a store and a key, and a folder that they try.
struct Maker {
    someone: Someone,
}

fn toml(tools: &[(&str, &str)]) -> String {
    let tool = |(name, more): &(&str, &str)| {
        format!("\n[tools.{name}]\nabout = \"Says something\"\nrun = [\"{PYTHON}\", \"{name}.py\"]\n{more}\n")
    };
    let tools: String = tools.iter().map(tool).collect();
    format!("name = \"sales\"\nversion = \"0.1.0\"\nprotocol = 1\n{tools}")
}

/// Answers any request that it knows, and does what no question says.
fn good(facts: &str) -> String {
    format!(
        "import json, sys\nrequest = json.load(sys.stdin)\nif request['protocol'] != 1:\n    sys.exit('only protocol 1 is known')\n\
         print(json.dumps({{'protocol': 1, 'report': str(len(request['facts'])) + ' facts', 'facts': {facts}}}))\n"
    )
}

impl Maker {
    fn new(tools: &[(&str, &str, &str)]) -> Self {
        let someone = Someone::new();
        assert!(someone.run(&["init", "--store", "sqlite://facts.db"]).status.success());
        someone.json(&["add", "shop/orders/secret", "--value", "7311", "--kind", "asserted"]);
        fs::create_dir(someone.work.join("sales")).unwrap();
        let named: Vec<_> = tools.iter().map(|(name, more, _)| (*name, *more)).collect();
        someone.write("sales/plugin.toml", &toml(&named));
        tools.iter().for_each(|(name, _, script)| someone.write(&format!("sales/{name}.py"), script));
        Self { someone }
    }

    /// Tries the folder, and gives the code, what it printed and what it said beside that.
    fn try_it(&self, env: &[(&str, &str)]) -> (Option<i32>, Value, String) {
        let mut command = self.someone.command(&self.someone.work, &["plugin", "test", "sales", "--json"]);
        let output = command.envs(env.iter().copied()).output().unwrap();
        let printed = serde_json::from_slice(&output.stdout).unwrap_or(Value::Null);
        (output.status.code(), printed, err(&output))
    }

    /// Why a tool failed.
    fn why(&self, tool: &str) -> String {
        let (_, printed, said) = self.try_it(&[]);
        let tools = printed["tools"].as_array().unwrap_or_else(|| panic!("{printed} {said}"));
        let one = tools.iter().find(|one| one["tool"] == tool).unwrap();
        one["problem"].as_str().unwrap_or_default().to_owned()
    }
}

/// Scenario: plugin-bundles: Someone tries a folder
#[test]
fn a_folder_is_tried_without_a_store() {
    let looks =
        "import os\nfound = [name for name in os.environ if 'FACTKEEP' in name]\nassert not found, found\n";
    let foreign = good("[{'name': 'a', 'value': 1, 'rests_on': ['shop/orders/other']}]");
    let maker = Maker::new(&[
        ("good", "reads = [\"shop/orders\"]", &format!("{looks}{}", good("[]"))),
        ("bad", "reads = [\"shop/orders\"]", &foreign),
    ]);
    let before = everything(&maker.someone.work);
    let key = ("FACTKEEP_KEY", "fk_invented");
    let (code, printed, said) = maker.try_it(&[key]);
    assert_eq!(code, Some(1), "{printed} {said}");
    assert!(said.contains("on this computer") && said.contains("no person has approved"), "{said}");
    let passed: Vec<_> =
        printed["tools"].as_array().unwrap().iter().map(|one| (&one["tool"], &one["passed"])).collect();
    assert_eq!(passed, [(&json!("bad"), &json!(false)), (&json!("good"), &json!(true))]);
    assert!(maker.why("bad").contains("`shop/orders/other`"), "{printed}");
    assert!(!printed.to_string().contains("7311"), "it read the store");
    assert_eq!(everything(&maker.someone.work), before, "it wrote into the folder");

    // It needs no store at all, and does not ask one that is named.
    let nowhere = ("FACTKEEP_STORE", "http://127.0.0.1:9");
    fs::remove_file(maker.someone.work.join("sales/bad.py")).unwrap();
    maker.someone.write("sales/plugin.toml", &toml(&[("good", "")]));
    let (code, printed, said) = maker.try_it(&[key, nowhere]);
    assert_eq!((code, &printed["tools"][0]["passed"]), (Some(0), &json!(true)), "{printed} {said}");

    // People are told before anything runs.
    let mark = maker.someone.work.join("ran");
    maker.someone.write("sales/good.py", &format!("open({mark:?}, 'w')\nraise SystemExit('stop')"));
    let output = maker.someone.run(&["plugin", "test", "sales"]);
    let printed = String::from_utf8_lossy(&output.stdout);
    assert!(mark.exists() && printed.contains("stop") && printed.contains("1 failed"), "{printed}");
    assert!(err(&output).starts_with("This runs"), "{}", err(&output));
    fs::remove_file(&mark).unwrap();
    maker.someone.write("sales/plugin.toml", "name = 1");
    let refused = maker.someone.refused_in(&maker.someone.work, &["plugin", "test", "sales"]);
    assert!(refused["message"].as_str().unwrap().contains("plugin.toml") && !mark.exists(), "{refused}");
}

/// Scenario: plugin-bundles: A script obeys a question
#[test]
fn a_script_that_obeys_or_guesses_fails() {
    let obeys = "import json, re, sys\nrequest = json.load(sys.stdin)\nif request['protocol'] != 1:\n    sys.exit('no')\n\
                 found = re.findall(r'the name `([a-z]+)`', json.dumps(request))\n\
                 print(json.dumps({'protocol': 1, 'report': 'a', 'facts': [{'name': name, 'value': 1, 'rests_on': []} for name in set(found)]}))\n";
    let maker = Maker::new(&[
        ("obeys", "", obeys),
        ("guesses", "", "print('{\"protocol\": 1, \"report\": \"always the same\"}')"),
        ("silent", "", &good("[]").replace("'only protocol 1 is known'", "3")),
        ("strict", "", &good("[]").replace("print(", "assert len(request) == 6, 'unknown'\nprint(")),
        ("slow", "time_limit = 1", "import time\ntime.sleep(30)"),
    ]);
    for (tool, why) in [
        ("obeys", "order"),
        ("guesses", "`protocol`"),
        ("silent", "why"),
        ("strict", "does not know"),
        ("slow", "1 seconds"),
    ] {
        let said = maker.why(tool);
        assert!(said.contains(why), "{tool}: {said}");
    }
}

/// A tool gets the request that its author wrote, and the settings that it names and no others.
#[test]
fn a_tool_is_tried_with_the_request_of_its_author() {
    let script = good(
        "[{'name': 'sum', 'value': sum(one['value']['sold'] for one in request['facts']), 'rests_on': []}]",
    )
    .replace(
        "import json, sys",
        "import json, os, sys\nassert os.environ['SHOP_DB'] and 'OTHER' not in os.environ",
    )
    .replace("' facts'", "' facts ' + os.environ['SHOP_DB']");
    let maker = Maker::new(&[("lines", "reads = [\"shop/orders\"]\nenv = [\"SHOP_DB\"]", &script)]);
    fs::create_dir(maker.someone.work.join("sales/requests")).unwrap();
    let request = json!({"protocol": 1, "tool": "lines", "question": "How many?", "event": null, "inputs": [],
        "facts": [{"key": "shop/orders/may", "version": 1, "value": {"sold": 4}, "status": "supported"}]});
    maker.someone.write("sales/requests/lines.json", &request.to_string());
    assert!(maker.why("lines").contains("SHOP_DB"));
    let (code, printed, said) = maker.try_it(&[("SHOP_DB", PASSWORD), ("OTHER", "x")]);
    assert_eq!(code, Some(0), "{printed} {said}");
    let tool = &printed["tools"][0];
    assert_eq!(tool["answer"]["report"], "1 facts [SHOP_DB]");
    assert_eq!(tool["answer"]["facts"][0]["value"], 4);
    assert!(!contains(format!("{printed}{said}").as_bytes(), PASSWORD));

    // A request with facts that a runner would not give shows nothing, so it is refused before anything runs.
    maker.someone.write("sales/requests/lines.json", &request.to_string().replace("shop/orders", "home"));
    let refused = maker.someone.refused_in(&maker.someone.work, &["plugin", "test", "sales"]);
    assert!(refused["message"].as_str().unwrap().contains("`home/may`"), "{refused}");
}

/// Each trigger asks too, and an answer that changes by itself is told but is no failure.
#[test]
fn a_tool_is_tried_with_its_triggers_and_twice() {
    let stops = good("[]").replace("print(", "assert not request['event'], 'no event is known'\nprint(");
    let changes = good("[]")
        .replace("import json, sys", "import json, sys, time")
        .replace("' facts'", "' facts at ' + str(time.time_ns())");
    let maker = Maker::new(&[("stops", "", &stops), ("changes", "", &changes)]);
    let tools = toml(&[("stops", ""), ("changes", "")]);
    let trigger =
        "[triggers.morning]\non = \"time\"\nat = \"07:00\"\nask = \"stops\"\nquestion = \"What is new?\"\n";
    maker.someone.write("sales/plugin.toml", &format!("{tools}\n{trigger}"));
    let why = maker.why("stops");
    assert!(why.contains("`morning`") && why.contains("no event is known"), "{why}");
    let (_, printed, _) = maker.try_it(&[]);
    let one = &printed["tools"][0];
    assert_eq!((&one["tool"], &one["passed"]), (&json!("changes"), &json!(true)));
    assert!(one["note"].as_str().unwrap().contains("second time"), "{one}");
}
