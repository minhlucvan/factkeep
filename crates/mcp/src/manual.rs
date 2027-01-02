//! What an agent can look up when the short words of a tool are not enough: a page for each tool, and one for each
//! whole job.
//!
//! The pages come with the program and fit its version. Nothing from a store ever stands in an answer here, so an agent
//! can trust these words as much as those of the tools.

use std::fmt::Write as _;

use factkeep_app::nearest;

/// A page, and the tools without which it is of no use.
struct Page {
    topic: &'static str,
    needs: &'static [&'static str],
    text: &'static str,
}

/// The file with this name in `docs/manual`.
macro_rules! page {
    ($topic:literal, $needs:expr) => {
        Page {
            topic: $topic,
            needs: &$needs,
            text: include_str!(concat!("../../../docs/manual/", $topic, ".md")),
        }
    };
}

/// A page for each tool, in the order in which an agent needs them.
const TOOLS: [Page; 18] = [
    page!("map", ["map"]),
    page!("inbox", ["inbox"]),
    page!("claim", ["claim"]),
    page!("read", ["read"]),
    page!("push", ["push"]),
    page!("assign", ["assign"]),
    page!("hold", ["hold"]),
    page!("query", ["query"]),
    page!("playbook", ["playbook"]),
    page!("canvas_read", ["canvas_read"]),
    page!("canvas_comment", ["canvas_comment"]),
    page!("canvas_propose", ["canvas_propose"]),
    page!("find", ["find"]),
    page!("get", ["get"]),
    page!("explain", ["explain"]),
    page!("history", ["history"]),
    page!("check", ["check"]),
    page!("write", ["write"]),
];

const JOBS: [Page; 7] = [
    page!("task", ["claim", "push"]),
    page!("facts", []),
    page!("pages", ["push"]),
    page!("questions", ["hold"]),
    page!("mandates", ["push"]),
    page!("views", ["query"]),
    page!("errors", []),
];

impl Page {
    fn is_for(&self, has: &[&str]) -> bool {
        self.needs.iter().all(|tool| has.contains(tool))
    }

    /// The first line below its title.
    fn about(&self) -> &'static str {
        self.text.lines().skip(1).find(|line| !line.is_empty()).unwrap_or_default()
    }
}

/// Where whoever called this tool can read how, if it was refused for its form. The code of any other refusal says that
/// the form was right.
pub fn help(tool: &str, code: &str) -> Option<String> {
    (code == "invalid" && TOOLS.iter().any(|page| page.topic == tool))
        .then(|| format!("each field and an example: `manual` with the topic `{tool}`"))
}

/// The codes that the page about errors explains.
fn explained(errors: &str) -> impl Iterator<Item = &str> {
    errors.lines().filter_map(|line| line.strip_prefix("| `")?.split_once('`')).map(|(code, _)| code)
}

/// The page about this topic, or all topics that are of use to someone with these tools.
pub(crate) fn look(topic: Option<&str>, has: &[&str]) -> Result<String, String> {
    let topic = topic.unwrap_or_default().trim().trim_matches('`').to_lowercase();
    if topic.is_empty() {
        return Ok(list(has));
    }
    let page = |topic: &str| pages().find(|page| page.topic == topic);
    let errors = || page("errors").filter(|errors| explained(errors.text).any(|code| code == topic));
    let page = page(&topic).or_else(errors).ok_or_else(|| {
        let known = || pages().filter(|page| page.is_for(has)).map(|page| page.topic);
        // `pushing` is too far from `push` for a slip, and still nobody means anything else.
        let near = nearest(&topic, known()).or_else(|| known().find(|known| topic.starts_with(known)));
        let near = near.map(|near| format!(": did you mean `{near}`?")).unwrap_or_default();
        format!("the manual has no topic `{topic}`{near}. Call `manual` without `topic` to list them all")
    })?;
    Ok(match page.needs.iter().find(|tool| !has.contains(tool)) {
        Some(tool) => format!(
            "You do not have the tool `{tool}` here: your key does not allow it, or this is a view of the past.\n\n{}",
            page.text
        ),
        None => page.text.to_owned(),
    })
}

fn pages() -> impl Iterator<Item = &'static Page> {
    TOOLS.iter().chain(&JOBS)
}

fn list(has: &[&str]) -> String {
    let mut list = "How to use Factkeep. Call `manual` with one of these as `topic`.\n".to_owned();
    for (heading, pages) in [("Tools", &TOOLS[..]), ("Whole jobs, and trouble", &JOBS)] {
        // Writing into a text cannot fail.
        let _ = write!(list, "\n## {heading}\n\n");
        for page in pages.iter().filter(|page| page.is_for(has)) {
            let _ = writeln!(list, "- `{}`: {}", page.topic, page.about());
        }
    }
    list
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

    use std::collections::BTreeSet;

    use serde_json::Value;

    use super::*;
    use crate::calls::Writes;
    use crate::tools::Name;

    const ALL: [&str; 15] = [
        "map", "inbox", "claim", "read", "push", "assign", "hold", "query", "playbook", "find", "get",
        "explain", "history", "check", "write",
    ];
    const CANVAS: [&str; 3] = ["canvas_read", "canvas_comment", "canvas_propose"];
    const READS: [&str; 8] = ["map", "inbox", "read", "find", "get", "explain", "history", "check"];
    /// So long that a page says what it must, and so short that looking it up stays cheap.
    const LONGEST: usize = 4_000;

    fn topics(list: &str) -> Vec<&str> {
        list.lines()
            .filter_map(|line| line.strip_prefix("- `")?.split_once('`'))
            .map(|(topic, _)| topic)
            .collect()
    }

    /// A server has the tools of a team and of a canvas, beside those of the facts. The local server of a file has no
    /// canvas tool, so the list that it prints is the one without them.
    fn with_canvas() -> Vec<&'static str> {
        [&ALL[..9], &CANVAS, &ALL[9..]].concat()
    }

    /// Scenario: agent-manual: An agent asks what there is
    #[test]
    fn the_list_names_each_topic_with_one_line() {
        let list = look(None, &ALL).unwrap();
        let wanted =
            [&ALL[..], &["task", "facts", "pages", "questions", "mandates", "views", "errors"]].concat();
        assert_eq!(topics(&list), wanted);
        assert!(list.len() <= 1_500, "{} characters", list.len());
        let full = look(None, &with_canvas()).unwrap();
        let wanted =
            [&with_canvas()[..], &["task", "facts", "pages", "questions", "mandates", "views", "errors"]]
                .concat();
        assert_eq!(topics(&full), wanted);
        assert!(full.len() <= 2_000, "{} characters", full.len());
        for page in pages() {
            let about = page.about();
            assert!((10..=90).contains(&about.chars().count()), "{}: {about}", page.topic);
            assert!(full.contains(&format!("- `{}`: {about}\n", page.topic)), "{full}");
            if page.is_for(&ALL) {
                assert!(list.contains(&format!("- `{}`: {about}\n", page.topic)), "{list}");
            }
        }
        assert_eq!(look(Some(" "), &ALL).unwrap(), list, "an empty topic is none");
        assert_eq!(look(Some(" "), &with_canvas()).unwrap(), full, "an empty topic is none");
    }

    /// Scenario: agent-manual: An agent asks for one topic
    #[test]
    fn each_topic_gives_its_page() {
        let has = with_canvas();
        for page in pages() {
            let given = look(Some(page.topic), &has).unwrap();
            assert_eq!(given, page.text);
            assert!(given.starts_with(&format!("# {}\n\n", page.topic)), "{}", page.topic);
            assert!(given.len() <= LONGEST, "{}: {} characters", page.topic, given.len());
        }
        for page in &TOOLS {
            for part in ["## Fields\n", "## Example\n", "## Mistakes\n"] {
                assert!(page.text.contains(part), "{} has no {part}", page.topic);
            }
        }
        assert_eq!(look(Some("`Push`"), &has), look(Some("push"), &has), "as an agent types it");
    }

    /// Scenario: agent-manual: A topic that is not there
    #[test]
    fn a_wrong_topic_is_refused_with_a_right_one() {
        let has = with_canvas();
        for (wrong, right) in
            [("pushing", "push"), ("pusch", "push"), ("fact", "facts"), ("histroy", "history")]
        {
            let said = look(Some(wrong), &has).unwrap_err();
            assert!(said.contains(&format!("`{wrong}`")) && said.contains(&format!("`{right}`")), "{said}");
            assert!(said.contains("without `topic`"), "{said}");
        }
        let said = look(Some("weather"), &has).unwrap_err();
        assert!(said.contains("without `topic`") && !said.contains("did you mean"), "{said}");
    }

    /// Scenario: agent-manual: A tool that this agent does not have
    #[test]
    fn whoever_lacks_a_tool_hears_so() {
        let list = look(None, &READS).unwrap();
        assert_eq!(topics(&list), [&READS[..], &["facts", "errors"]].concat());
        let page = look(Some("push"), &READS).unwrap();
        assert!(page.starts_with("You do not have the tool `push` here"), "{page}");
        assert!(page.ends_with(look(Some("push"), &ALL).unwrap().as_str()));
        let page = look(Some("questions"), &READS).unwrap();
        assert!(page.starts_with("You do not have the tool `hold` here"), "{page}");
    }

    /// The names of the fields in the table of a page.
    fn described(page: &str) -> BTreeSet<String> {
        let fields = page.split("## Fields\n").nth(1).unwrap().split("\n## ").next().unwrap();
        let name = |line: &str| Some(line.strip_prefix("| `")?.split_once('`')?.0.to_owned());
        fields.lines().filter_map(name).collect()
    }

    fn fields(shape: &Value, above: &str, found: &mut BTreeSet<String>) {
        for (name, field) in shape["properties"].as_object().into_iter().flatten() {
            let name = format!("{above}{name}");
            fields(field.get("items").unwrap_or(field), &format!("{name}."), found);
            found.insert(name);
        }
    }

    /// The same for the tools of a team is a test of the server.
    ///
    /// Scenario: agent-manual: A tool changes
    #[test]
    fn a_page_names_each_field_of_its_tool() {
        for tool in Name::of(Writes::All).filter(|tool| *tool != Name::Manual) {
            let mut wanted = BTreeSet::new();
            fields(&Value::from((*tool.tool().input_schema).clone()), "", &mut wanted);
            let page = look(Some(tool.as_str()), &ALL).unwrap();
            assert_eq!(described(&page), wanted, "{}", tool.as_str());
        }
    }

    /// The documents test follows the example in `docs/commands.md`, so this one works as long as it is the same.
    #[test]
    fn the_example_of_a_mandate_is_the_tested_one() {
        let block = |text: &str| Some(text.split("covers = {").nth(1)?.split("\n```").next()?.to_owned());
        let page = look(Some("mandates"), &ALL).unwrap();
        let tested = include_str!("../../../docs/commands.md").split("mandate.toml <<'END'").nth(1).unwrap();
        let tested = tested.split("\nEND\n").next().unwrap();
        assert_eq!(block(&page).unwrap(), tested.split("covers = {").nth(1).unwrap());
    }

    /// Codes that no tool answers with, and why.
    const ELSEWHERE: [(&str, &str); 9] = [
        ("address", "the command line opens the store"),
        ("project", "the command line reads the project"),
        ("not_a_vault", "only `factkeep build` says it"),
        ("edge", "only `factkeep edge` says it"),
        ("away", "only `factkeep edge` says it"),
        ("foreign_commit", "only `factkeep edge` says it"),
        ("past_view", "a view of the past has no tool that writes"),
        ("fixed_view", "only a program with the library can ask for another view"),
        ("place_taken", "only the yes of a person puts a draft in its place"),
    ];

    /// The words that `code` of these errors gives.
    fn codes(file: &str) -> BTreeSet<String> {
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(file);
        let text = std::fs::read_to_string(file).unwrap();
        let body =
            text.split("fn code(&self) -> &'static str {").nth(1).unwrap().split("\n    }\n").next().unwrap();
        body.split("=> \"").skip(1).map(|rest| rest.split_once('"').unwrap().0.to_owned()).collect()
    }

    /// Scenario: agent-manual: A new code
    #[test]
    fn each_code_is_explained() {
        let mut wanted = codes("app/src/error.rs");
        wanted.append(&mut codes("team/src/error.rs"));
        for (code, _) in ELSEWHERE {
            assert!(wanted.remove(code), "`{code}` is no code any more");
        }
        // The server says these before any tool is called.
        wanted.extend(["no_key", "no_space"].map(str::to_owned));
        let page = look(Some("errors"), &ALL).unwrap();
        let missing: Vec<_> = wanted.iter().filter(|code| !page.contains(&format!("| `{code}` |"))).collect();
        assert!(missing.is_empty(), "`errors` does not explain {missing:?}");
        let more: Vec<_> = explained(&page).filter(|code| !wanted.contains(*code)).collect();
        assert!(more.is_empty(), "nothing answers with {more:?}");
    }

    /// Scenario: agent-manual: An agent was refused with a code
    #[test]
    fn a_code_is_a_topic_too() {
        let errors = look(Some("errors"), &ALL).unwrap();
        for code in ["conflict", "lost", "no_key", "`forbidden`"] {
            assert_eq!(look(Some(code), &ALL).unwrap(), errors);
        }
        assert!(errors.contains("## No code, but it does not work\n"), "{errors}");
    }
}
