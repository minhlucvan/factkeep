//! What a bundle must be before anyone may ask it, and what an answer must be before it is kept.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{AppPart, Bundle, BundlePage, Harness, Key, Tool, ToolAnswer, Trigger};

use crate::circle;
use crate::outlet::host_problem;
use crate::triggers::trigger_problem;

/// So many seconds may a script take at most.
pub const LONGEST_RUN: u32 = 900;
/// So many facts may one answer have.
pub const MOST_FOUND: usize = 500;
/// So long may the key of a bundle be, so that its answers have room below it.
const LONGEST_KEY: usize = 300;
const LONGEST_NAME: usize = 40;
const LONGEST_ABOUT: usize = 300;
const MOST_TOOLS: usize = 50;
const MOST_WORDS: usize = 100;
const MOST_READS: usize = 20;
const MOST_FIRST: usize = 20;
/// So many places stay of the home folder of an agent.
const MOST_KEPT: usize = 8;
const MOST_HOSTS: usize = 50;
const MOST_PAGES: usize = 5;
const LONGEST_TITLE: usize = 60;
const AGENTS: &str = "agents/";
/// The settings of the computer and those of ours. A bundle cannot ask for them.
const OWN: [&str; 2] = ["PATH", "HOME"];
const OURS: &str = "FACTKEEP";

/// Says what is wrong with a bundle at this key, or `None` if it can be asked.
pub fn bundle_problem(key: &Key, bundle: &Bundle) -> Option<String> {
    let name = key.as_str().rsplit('/').next().unwrap_or_default();
    if key.as_str().len() > LONGEST_KEY {
        return Some(format!("the key has more than {LONGEST_KEY} characters: use a shorter one"));
    }
    if bundle.name != name {
        return Some(format!("`name` is `{}`, and the key ends with `{name}`: make them equal", bundle.name));
    }
    if bundle.version.trim().is_empty() {
        return Some("`version` is empty: give one, such as 0.1.0".into());
    }
    if bundle.protocol != Bundle::PROTOCOL {
        let (is, knows) = (bundle.protocol, Bundle::PROTOCOL);
        return Some(format!("`protocol` is {is}, and this version of Factkeep knows only {knows}"));
    }
    if let Some(harness) = &bundle.harness
        && let Some(problem) = harness_problem(harness)
    {
        return Some(format!("`harness`: {problem}"));
    }
    if bundle.tools.is_empty() && bundle.harness.is_none() || bundle.tools.len() > MOST_TOOLS {
        let has = bundle.tools.len();
        return Some(format!("it has {has} tools, and needs 1 to {MOST_TOOLS}: add one as `[tools.NAME]`"));
    }
    if bundle.pages.len() > MOST_PAGES {
        return Some(format!("it brings more than {MOST_PAGES} pages: put some together"));
    }
    if let Some(problem) = bundle.pages.iter().find_map(|(name, page)| page_problem(name, page, bundle)) {
        return Some(problem);
    }
    let scope = Bundle::scope(key);
    let wrong = |(name, tool): (&String, &Tool)| {
        tool_problem(name, tool, scope.as_ref()).map(|problem| format!("`tools.{name}`: {problem}"))
    };
    let wrong_trigger = |(name, trigger): (&String, &Trigger)| {
        let problem = if is_name(name, LONGEST_NAME) {
            trigger_problem(trigger, &bundle.tools, scope.as_ref())
        } else {
            Some(format!("a name has 1 to {LONGEST_NAME} of a-z, 0-9 and `-`"))
        };
        problem.map(|problem| format!("`triggers.{name}`: {problem}"))
    };
    if bundle.triggers.len() > MOST_TOOLS {
        return Some(format!("it has more than {MOST_TOOLS} triggers: make two bundles"));
    }
    bundle
        .tools
        .iter()
        .find_map(wrong)
        .or_else(|| order_problem(&bundle.tools))
        .or_else(|| bundle.triggers.iter().find_map(wrong_trigger))
}

fn page_problem(name: &str, page: &BundlePage, bundle: &Bundle) -> Option<String> {
    let title = page.title.trim();
    let problem = if !is_name(name, LONGEST_NAME) {
        format!("a name has 1 to {LONGEST_NAME} of a-z, 0-9 and `-`")
    } else if title.is_empty() || title.chars().count() > LONGEST_TITLE || title.chars().any(char::is_control)
    {
        format!("`title` must be one line of 1 to {LONGEST_TITLE} characters")
    } else if page.shows == AppPart::Agents && bundle.harness.is_none() {
        "it shows the agents of a harness, and this bundle has no `[harness]`".into()
    } else {
        return None;
    };
    Some(format!("`pages.{name}`: {problem}"))
}

fn harness_problem(harness: &Harness) -> Option<String> {
    if let Some(problem) = about_problem(&harness.about) {
        return Some(problem);
    }
    let is_inside = |part: &str| !matches!(part, "" | "." | "..") && !part.contains(['\\', '\0']);
    if !harness.lock.split('/').all(is_inside) {
        return Some("`lock` must be the path of a file in the bundle, such as package-lock.json".into());
    }
    if let Some(bad) = harness.env.keys().find(|name| !is_setting(name)) {
        return Some(format!(
            "`env` names `{bad}`: use a name of A-Z, 0-9 and `_` that is not one of the computer or of Factkeep"
        ));
    }
    if harness.env.len() > MOST_WORDS || harness.env.values().any(|value| value.contains('\0')) {
        return Some(format!("`env` holds at most {MOST_WORDS} settings, each of them text"));
    }
    if harness.run.first().is_none_or(String::is_empty) || !are_words(&harness.run) {
        return Some(format!(
            "`run` must be a program and its words, at most {MOST_WORDS}, such as [\"dsh\", \"--profile\", \
             \"acp\"]"
        ));
    }
    if harness.hosts.len() > MOST_HOSTS {
        return Some(format!(
            "`hosts` names more than {MOST_HOSTS}: name only those that it cannot do without"
        ));
    }
    if harness.keeps.len() > MOST_KEPT || !harness.keeps.iter().all(|kept| kept.split('/').all(is_inside)) {
        return Some(format!(
            "`keeps` names at most {MOST_KEPT} places inside the home folder of the agent, such as .dsh/sessions"
        ));
    }
    if let Some(bad) = harness.calls.iter().find(|call| Harness::CALLS.iter().all(|(name, ..)| name != call))
    {
        let all: Vec<_> = Harness::CALLS.iter().map(|(name, ..)| *name).collect();
        return Some(format!("`calls` names `{bad}`: a harness can ask only for {}", all.join(", ")));
    }
    harness.hosts.iter().find_map(|host| host_problem(host)).map(|problem| format!("`hosts`: {problem}"))
}

fn about_problem(about: &str) -> Option<String> {
    let about = about.trim();
    let is_wrong =
        about.is_empty() || about.chars().count() > LONGEST_ABOUT || about.chars().any(char::is_control);
    is_wrong.then(|| format!("`about` must say what it does, in one line of 1 to {LONGEST_ABOUT} characters"))
}

fn are_words(run: &[String]) -> bool {
    run.len() <= MOST_WORDS && !run.iter().any(|word| word.contains('\0'))
}

fn tool_problem(name: &str, tool: &Tool, scope: Option<&Key>) -> Option<String> {
    if !is_name(name, LONGEST_NAME) {
        return Some(format!("a name has 1 to {LONGEST_NAME} of a-z, 0-9 and `-`"));
    }
    if let Some(problem) = about_problem(&tool.about) {
        return Some(problem);
    }
    match (tool.run.is_empty(), &tool.agent) {
        (true, None) => return Some("it has neither `run` nor `agent`: give one".into()),
        (false, Some(_)) => return Some("it has both `run` and `agent`: keep one".into()),
        _ => {}
    }
    if let Some(problem) = agent_problem(tool) {
        return Some(problem);
    }
    if tool.first.len() > MOST_FIRST {
        return Some(format!(
            "`first` names more than {MOST_FIRST} tools: let one of them put some together"
        ));
    }
    if tool.run.first().is_some_and(String::is_empty) || !are_words(&tool.run) {
        return Some(format!(
            "`run` must be a program and its words, at most {MOST_WORDS}, such as [\"python3\", \"lines.py\"]"
        ));
    }
    if tool.reads.len() > MOST_READS {
        return Some(format!("`reads` has more than {MOST_READS} scopes: name one above"));
    }
    for read in &tool.reads {
        if read.as_str().split('/').next() == Some("sys") {
            return Some(format!("`reads` names `{read}`, and what is below `sys/` belongs to Factkeep"));
        }
        if let Some(scope) = scope.filter(|scope| !read.is_within(scope)) {
            return Some(format!(
                "`reads` names `{read}`, which is outside `{scope}`, where the bundle lies: move the bundle up, or \
                 leave this out"
            ));
        }
    }
    if let Some(bad) = tool.env.iter().find(|name| !is_setting(name)) {
        return Some(format!(
            "`env` names `{bad}`: use a name of A-Z, 0-9 and `_` that is not one of the computer or of Factkeep"
        ));
    }
    if tool.time_limit.is_some_and(|seconds| !(1..=LONGEST_RUN).contains(&seconds)) {
        return Some(format!("`time_limit` must be 1 to {LONGEST_RUN} seconds"));
    }
    None
}

/// What is wrong with the agent that answers, if one does.
fn agent_problem(tool: &Tool) -> Option<String> {
    let Some(agent) = &tool.agent else {
        return tool
            .instructions
            .is_some()
            .then(|| "`instructions` are for an `agent`: leave them out".into());
    };
    if agent.as_str().strip_prefix(AGENTS).is_none_or(|name| name.contains('/')) {
        return Some(format!("`agent` is `{agent}`: write the name of an agent, such as `agents/analyst`"));
    }
    if tool.instructions.is_none() {
        return Some(
            "an `agent` needs `instructions`: name the file of the bundle that says what it does".into(),
        );
    }
    // An agent hands in by itself, so nobody could take the values out of what it writes.
    let words = "an `agent` gets no settings, because it could write them into its answer: leave `env` out, and let a \
                 script in `first` use them";
    (!tool.env.is_empty()).then(|| words.into())
}

/// What is wrong with the order in which the tools run.
fn order_problem(tools: &BTreeMap<String, Tool>) -> Option<String> {
    let first = |tool: &Tool| tool.first.iter().find(|name| !tools.contains_key(*name)).cloned();
    if let Some((name, missing)) = tools.iter().find_map(|(name, tool)| Some((name, first(tool)?))) {
        return Some(format!("`tools.{name}.first` names `{missing}`, which is no tool of this bundle"));
    }
    let after = tools
        .iter()
        .map(|(name, tool)| (name.as_str(), tool.first.iter().map(String::as_str).collect()))
        .collect();
    let names: Vec<_> = circle(&after)?.into_iter().map(|name| format!("`{name}`")).collect();
    Some(format!("the tools {} wait for each other in a circle, so none could ever start", names.join(", ")))
}

pub(crate) fn is_name(name: &str, longest: usize) -> bool {
    let letters = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
    name.starts_with(letters) && name.len() <= longest && name.chars().all(|c| letters(c) || c == '-')
}

fn is_setting(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_uppercase() || c == '_')
        && name.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        && !OWN.contains(&name)
        && !name.starts_with(OURS)
}

/// Says why an answer cannot be kept, given the facts that the tool got, or `None` if it can.
pub fn answer_problem(answer: &ToolAnswer, given: &BTreeSet<&Key>) -> Option<String> {
    if answer.protocol != Bundle::PROTOCOL {
        return Some(format!("`protocol` must be {}", Bundle::PROTOCOL));
    }
    if answer.report.trim().is_empty() {
        return Some("`report` is empty: say the answer in words".into());
    }
    if answer.facts.len() > MOST_FOUND {
        return Some(format!("it has {} facts, and at most {MOST_FOUND} are kept", answer.facts.len()));
    }
    let mut names = BTreeSet::new();
    answer.facts.iter().find_map(|fact| {
        let name: String = fact.name.chars().take(80).collect();
        if !is_name(&fact.name, 2 * LONGEST_NAME) {
            return Some(format!("a fact has the name `{name}`: use 1 to 80 of a-z, 0-9 and `-`"));
        }
        if !names.insert(&fact.name) {
            return Some(format!("the fact `{name}` is there twice"));
        }
        let other = fact.rests_on.iter().find(|key| !given.contains(key))?;
        Some(format!("the fact `{name}` rests on `{other}`, which the tool was not given"))
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn bundle(change: impl Fn(&mut serde_json::Value)) -> Option<String> {
        let mut value = json!({"name": "sales", "version": "0.1.0", "protocol": 1, "tools": {
            "lines": {"about": "The sales of a month", "run": ["python3", "lines.py"], "reads": ["shop/orders"],
                "env": ["SHOP_DB"]},
            "stock": {"about": "What is left", "run": ["python3", "stock.py"]},
        }});
        change(&mut value);
        let key = Key::parse("shop/plugins/sales").unwrap();
        bundle_problem(&key, &serde_json::from_value(value).unwrap())
    }

    #[test]
    fn a_whole_bundle_is_good() {
        assert_eq!(bundle(|_| ()), None);
    }

    /// Scenario: bundle-pages: A part that the app does not have
    /// Scenario: bundle-pages: A page with a script
    #[test]
    fn a_page_names_a_part_and_holds_no_code() {
        let harness = json!({"about": "Runs agents", "lock": "package-lock.json", "run": ["dsh"]});
        let read = |page: serde_json::Value, harness: &serde_json::Value| {
            let value = json!({"name": "dsh", "version": "1", "protocol": 1, "harness": harness, "pages": {"agents": page}});
            let bundle: Bundle = serde_json::from_value(value).map_err(|error| error.to_string())?;
            bundle_problem(&Key::parse("plugins/dsh").unwrap(), &bundle).map_or(Ok(()), Err)
        };
        let good = json!({"title": "DeepAgent", "shows": "agents"});
        assert_eq!(read(good.clone(), &harness), Ok(()));
        let unknown = read(json!({"title": "A", "shows": "map"}), &harness).unwrap_err();
        assert!(unknown.contains("`map`") && unknown.contains("`agents`"), "{unknown}");
        for field in ["script", "style", "html", "url"] {
            let mut page = good.clone();
            page[field] = json!("https://example.com/a.js");
            let refused = read(page, &harness).unwrap_err();
            assert!(refused.contains(&format!("`{field}`")), "{refused}");
        }
        for title in ["", " ", "a\nb", &"x".repeat(61)] {
            let refused = read(json!({"title": title, "shows": "agents"}), &harness).unwrap_err();
            assert!(refused.contains("`pages.agents`") && refused.contains("`title`"), "{refused}");
        }
        let none = read(good, &serde_json::Value::Null).unwrap_err();
        assert!(none.contains("harness") || none.contains("tools"), "{none}");
    }

    #[test]
    fn each_wrong_part_is_named() {
        for (path, value, named) in [
            ("/name", json!("other"), "`name`"),
            ("/version", json!(" "), "`version`"),
            ("/protocol", json!(2), "`protocol`"),
            ("/tools", json!({}), "0 tools"),
            ("/tools/lines/about", json!(" "), "`about`"),
            ("/tools/lines/about", json!("a\nb"), "`about`"),
            ("/tools/lines/run", json!([]), "neither `run`"),
            ("/tools/lines/run", json!([""]), "`run`"),
            ("/tools/lines/reads", json!(["shops"]), "outside `shop`"),
            ("/tools/lines/reads", json!(["sys/tasks"]), "`sys/`"),
            ("/tools/lines/env", json!(["PATH"]), "`PATH`"),
            ("/tools/lines/env", json!(["FACTKEEP_KEY"]), "`FACTKEEP_KEY`"),
            ("/tools/lines/env", json!(["a b"]), "`a b`"),
        ] {
            let found = bundle(|bundle| *bundle.pointer_mut(path).unwrap() = value.clone());
            let found = found.unwrap_or_else(|| panic!("{path} {value} is taken"));
            assert!(found.contains(named), "{path}: {found}");
        }
        for seconds in [0, 901] {
            let found = bundle(|bundle| bundle["tools"]["lines"]["time_limit"] = json!(seconds)).unwrap();
            assert!(found.contains("`time_limit`"), "{found}");
        }
        let found = bundle(|bundle| bundle["tools"]["Bad Name"] = bundle["tools"]["lines"].clone()).unwrap();
        assert!(found.contains("`tools.Bad Name`"), "{found}");
    }

    /// Each number is written out here, so nobody moves a limit without a test that says so.
    #[test]
    fn each_part_has_a_limit() {
        let many = |more: usize, one: &serde_json::Value| -> serde_json::Value {
            (0..more).map(|number| (format!("more-{number}"), one.clone())).collect()
        };
        let set = |path: &str, value: serde_json::Value| {
            bundle(|bundle| *bundle.pointer_mut(path).unwrap() = value.clone())
        };
        let trigger = json!({"on": "time", "at": "07:00", "ask": "stock", "question": "What is new?"});
        let triggers = |number: usize| bundle(|bundle| bundle["triggers"] = many(number, &trigger));
        let tool = json!({"about": "x", "run": ["a"]});
        for (what, good, bad, named) in [
            ("tools", set("/tools", many(50, &tool)), set("/tools", many(51, &tool)), "51 tools"),
            ("triggers", triggers(50), triggers(51), "50 triggers"),
            (
                "words",
                set("/tools/lines/run", json!(vec!["a"; 100])),
                set("/tools/lines/run", json!(vec!["a"; 101])),
                "`run`",
            ),
            (
                "scopes",
                set("/tools/lines/reads", json!(vec!["shop/a"; 20])),
                set("/tools/lines/reads", json!(vec!["shop/a"; 21])),
                "`reads`",
            ),
            (
                "about",
                set("/tools/lines/about", json!("a".repeat(300))),
                set("/tools/lines/about", json!("a".repeat(301))),
                "`about`",
            ),
        ] {
            assert_eq!(good, None, "{what}");
            assert!(bad.unwrap_or_else(|| panic!("too many {what}")).contains(named), "{what}");
        }
        let answer = |facts: usize| {
            let facts: Vec<_> = (0..facts)
                .map(|number| json!({"name": format!("a-{number}"), "value": 1, "rests_on": []}))
                .collect();
            let answer = json!({"protocol": 1, "report": "Green", "facts": facts});
            answer_problem(&serde_json::from_value(answer).unwrap(), &BTreeSet::new())
        };
        assert_eq!(answer(500), None);
        assert!(answer(501).unwrap().contains("501 facts"));
    }

    #[test]
    fn what_comes_later_is_refused_by_name() {
        let both = bundle(|bundle| bundle["tools"]["lines"]["agent"] = json!("agents/analyst")).unwrap();
        assert!(both.contains("both `run` and `agent`"), "{both}");
        let agent = |change: serde_json::Value| {
            let mut tool = json!({"about": "x", "agent": "agents/analyst", "instructions": "report.md"});
            for (name, value) in change.as_object().unwrap() {
                tool[name] = value.clone();
            }
            bundle(|bundle| bundle["tools"]["report"] = tool.clone())
        };
        assert_eq!(agent(json!({"first": ["lines"], "time_limit": 900})), None);
        for (change, named) in [
            (json!({"instructions": null}), "`instructions`"),
            (json!({"agent": "people/ana"}), "`people/ana`"),
            (json!({"agent": "agents/a/b"}), "`agents/a/b`"),
            (json!({"env": ["SHOP_DB"]}), "`env`"),
            (json!({"run": ["a"]}), "`run`"),
            (json!({"time_limit": 901}), "`time_limit`"),
            (json!({"first": vec!["lines"; 21]}), "`first`"),
        ] {
            let found = agent(change).unwrap();
            assert!(found.contains(named) && found.contains("`tools.report`"), "{named}: {found}");
        }
        let found = bundle(|bundle| bundle["tools"]["lines"]["instructions"] = json!("a.md")).unwrap();
        assert!(found.contains("`instructions`"), "{found}");
        let trigger =
            json!({"morning": {"on": "time", "at": "7", "ask": "lines", "question": "What is new?"}});
        let found = bundle(|bundle| bundle["triggers"] = trigger.clone()).unwrap();
        assert!(found.contains("`triggers.morning`") && found.contains("`at`"), "{found}");
        let found = bundle(|bundle| bundle["tools"]["lines"]["first"] = json!(["gone"])).unwrap();
        assert!(found.contains("`gone`"), "{found}");
    }

    #[test]
    fn a_harness_needs_no_tool_and_each_wrong_part_is_named() {
        let only = |change: fn(&mut serde_json::Value)| {
            bundle(|bundle| {
                bundle["tools"] = json!({});
                bundle["harness"] = json!({"about": "Runs agents", "lock": "package-lock.json",
                    "env": {"DSH_HOME": "{home}/.dsh"},
                    "run": ["dsh", "--profile", "acp"], "hosts": ["api.deepseek.com"]});
                change(&mut bundle["harness"]);
            })
        };
        assert_eq!(only(|_| ()), None);
        type Change = fn(&mut serde_json::Value);
        let changes: [(Change, &str); 16] = [
            (|harness| harness["about"] = json!(" "), "`about`"),
            (|harness| harness["about"] = json!("a\nb"), "`about`"),
            (|harness| harness["lock"] = json!("../package-lock.json"), "`lock`"),
            (|harness| harness["env"] = json!({"PATH": "/"}), "`PATH`"),
            (|harness| harness["env"] = json!({"FACTKEEP_KEY": "a"}), "`FACTKEEP_KEY`"),
            (|harness| harness["keeps"] = json!([".dsh/../.."]), "`keeps`"),
            (|harness| harness["keeps"] = json!(["/etc"]), "`keeps`"),
            (|harness| harness["keeps"] = json!([""]), "`keeps`"),
            (|harness| harness["keeps"] = json!(["a", "b", "c", "d", "e", "f", "g", "h", "i"]), "`keeps`"),
            (|harness| harness["calls"] = json!(["page.decide"]), "`page.decide`"),
            (|harness| harness["calls"] = json!(["/v1/me"]), "`/v1/me`"),
            (|harness| harness["run"] = json!([]), "`run`"),
            (|harness| harness["run"] = json!(["a\0"]), "`run`"),
            (|harness| harness["hosts"] = json!(["*.deepseek.com"]), "`*.deepseek.com`"),
            (|harness| harness["hosts"] = json!(["10.0.0.1"]), "`10.0.0.1`"),
            (|harness| harness["hosts"] = json!(vec!["a.example"; 51]), "`hosts`"),
        ];
        for (change, named) in changes {
            let found = only(change).unwrap_or_else(|| panic!("{named} is taken"));
            assert!(found.contains("`harness`") && found.contains(named), "{named}: {found}");
        }
    }

    #[test]
    fn an_answer_rests_only_on_what_was_given() {
        let key = Key::parse("shop/orders/may").unwrap();
        let given = BTreeSet::from([&key]);
        let problem = |change: serde_json::Value| {
            let mut answer = json!({"protocol": 1, "report": "Green", "facts": []});
            for (name, value) in change.as_object().unwrap() {
                answer[name] = value.clone();
            }
            answer_problem(&serde_json::from_value(answer).unwrap(), &given)
        };
        let fact = |name: &str, on: &str| json!({"name": name, "value": 1, "rests_on": [on]});
        assert_eq!(problem(json!({"facts": [fact("may-green", "shop/orders/may")]})), None);
        for (change, named) in [
            (json!({"protocol": 2}), "`protocol`"),
            (json!({"report": " "}), "`report`"),
            (json!({"facts": [fact("a/../b", "shop/orders/may")]}), "`a/../b`"),
            (json!({"facts": [fact("a", "shop/orders/may"), fact("a", "shop/orders/may")]}), "twice"),
            (json!({"facts": [fact("a", "shop/orders/june")]}), "`shop/orders/june`"),
        ] {
            let found = problem(change).unwrap();
            assert!(found.contains(named), "{found}");
        }
    }
}
