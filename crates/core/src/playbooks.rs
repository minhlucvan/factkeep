//! What a playbook must be before anyone may start it.

use std::collections::BTreeSet;

use factkeep_contract::{Key, Playbook, PlaybookStep};

use crate::bundles::is_name;
use crate::circle;

/// So many steps, and so many kinds of artifacts, may a playbook have.
const MOST: usize = 20;
/// So long may the key of a playbook be.
const LONGEST_KEY: usize = 300;
const LONGEST_NAME: usize = 40;
const LONGEST_TITLE: usize = 200;
/// The longest of the other texts, in characters. An agent reads those of its step each time.
const LONGEST_TEXT: usize = 2_000;

/// Says what is wrong with a playbook at this key, or `None` if it can be started.
pub fn playbook_problem(key: &Key, playbook: &Playbook) -> Option<String> {
    let name = key.as_str().rsplit('/').next().unwrap_or_default();
    if key.as_str().len() > LONGEST_KEY {
        return Some(format!("the key has more than {LONGEST_KEY} characters: use a shorter one"));
    }
    if !is_name(name, LONGEST_NAME) {
        return Some(format!(
            "the key ends with `{name}`, and the name of a playbook has 1 to {LONGEST_NAME} of a-z, 0-9 and `-`"
        ));
    }
    let head = title_problem(&playbook.title).or_else(|| text_problem("when", &playbook.when));
    if head.is_some() {
        return head;
    }
    match &playbook.owner {
        None => {
            return Some(
                "it has no `owner`: name the person who looks after it, such as `people/ana`".into(),
            );
        }
        Some(owner) if owner.as_str().strip_prefix("people/").is_none_or(|name| name.contains('/')) => {
            return Some(format!(
                "`owner` is `{owner}`: name the person who looks after it, such as `people/ana`"
            ));
        }
        Some(_) => {}
    }
    if playbook.never.len() > MOST {
        return Some(format!("`never` has more than {MOST} lines: keep those that matter"));
    }
    if let Some(problem) = playbook.never.iter().find_map(|text| text_problem("never", text)) {
        return Some(problem);
    }
    if playbook.works_on.is_empty() || playbook.works_on.len() > MOST {
        return Some(format!(
            "it works on {} kinds of artifacts, and needs 1 to {MOST}: write each below `[works_on]`",
            playbook.works_on.len()
        ));
    }
    for (kind, about) in &playbook.works_on {
        if !is_name(kind, LONGEST_NAME) {
            return Some(format!("`works_on.{kind}`: a name has 1 to {LONGEST_NAME} of a-z, 0-9 and `-`"));
        }
        if let Some(problem) = text_problem(kind, about) {
            return Some(format!("`works_on`: {problem}"));
        }
    }
    if playbook.steps.is_empty() || playbook.steps.len() > MOST {
        return Some(format!(
            "it has {} steps, and needs 1 to {MOST}: write each below `[[steps]]`",
            playbook.steps.len()
        ));
    }
    let mut names = BTreeSet::new();
    for step in &playbook.steps {
        if !is_name(&step.name, LONGEST_NAME) {
            return Some(format!(
                "`{}` cannot be the name of a step: use 1 to {LONGEST_NAME} of a-z, 0-9 and `-`",
                step.name
            ));
        }
        if !names.insert(step.name.as_str()) {
            return Some(format!("two steps have the name `{}`: give each its own", step.name));
        }
    }
    let wrong = |step: &PlaybookStep| {
        step_problem(step, playbook).map(|problem| format!("the step `{}`: {problem}", step.name))
    };
    playbook.steps.iter().find_map(wrong).or_else(|| order_problem(&playbook.steps))
}

fn step_problem(step: &PlaybookStep, playbook: &Playbook) -> Option<String> {
    let texts = title_problem(&step.title).or_else(|| text_problem("done_when", &step.done_when));
    if texts.is_some() {
        return texts;
    }
    if let Some(agent) = &step.agent
        && agent.as_str().strip_prefix("agents/").is_none_or(|name| name.contains('/'))
    {
        return Some(format!("`for` is `{agent}`: write the name of an agent, such as `agents/writer`"));
    }
    let has_step = |name: &String| playbook.steps.iter().any(|step| step.name == *name);
    for (field, steps) in [("after", &step.after), ("not_by", &step.not_by)] {
        if let Some(missing) = steps.iter().find(|name| !has_step(name)) {
            return Some(format!("`{field}` names `{missing}`, which is no step of this playbook"));
        }
    }
    if step.not_by.contains(&step.name) {
        return Some("`not_by` names the step itself, so nobody could try it twice: leave that out".into());
    }
    for (field, kinds) in [("reads", &step.reads), ("gives", &step.gives)] {
        if let Some(missing) = kinds.iter().find(|kind| !playbook.works_on.contains_key(*kind)) {
            return Some(format!("`{field}` names `{missing}`, which is not in `[works_on]`"));
        }
    }
    if step.needs_yes && step.gives.is_empty() {
        return Some(
            "`needs_yes` is set, but the step gives nothing that a person could approve: say in `gives` what it \
             gives"
                .into(),
        );
    }
    None
}

/// What is wrong with the order of the steps.
fn order_problem(steps: &[PlaybookStep]) -> Option<String> {
    let after =
        steps.iter().map(|step| (step.name.as_str(), step.after.iter().map(String::as_str).collect()));
    let names: Vec<_> = circle(&after.collect())?.into_iter().map(|name| format!("`{name}`")).collect();
    Some(format!("the steps {} wait for each other in a circle, so none could ever start", names.join(", ")))
}

fn title_problem(title: &str) -> Option<String> {
    let fits = !title.trim().is_empty()
        && title.chars().count() <= LONGEST_TITLE
        && !title.chars().any(char::is_control);
    (!fits).then(|| format!("`title` must be one line of 1 to {LONGEST_TITLE} characters"))
}

fn text_problem(name: &str, text: &str) -> Option<String> {
    if text.trim().is_empty() {
        Some(format!("`{name}` is empty: say it in words"))
    } else if text.chars().count() > LONGEST_TEXT {
        Some(format!("`{name}` has more than {LONGEST_TEXT} characters: say it shorter"))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::testing::key;

    fn step(name: &str) -> PlaybookStep {
        PlaybookStep {
            name: name.into(),
            title: format!("Do {name}"),
            done_when: "It is there".into(),
            agent: None,
            after: Vec::new(),
            reads: Vec::new(),
            gives: vec!["offer".into()],
            needs_yes: false,
            not_by: Vec::new(),
            details: None,
        }
    }

    fn playbook(steps: Vec<PlaybookStep>) -> Playbook {
        Playbook {
            title: "Win a customer".into(),
            when: "Someone asks for a price".into(),
            owner: Some(key("people/ana")),
            never: vec!["Promise a discount".into()],
            works_on: BTreeMap::from([("offer".into(), "What we offer".into())]),
            steps,
            based_on: None,
        }
    }

    fn wrong(change: impl Fn(&mut Playbook)) -> String {
        let mut playbook = playbook(vec![step("research"), step("offer")]);
        change(&mut playbook);
        playbook_problem(&key("sales/playbooks/win"), &playbook).unwrap_or_default()
    }

    #[test]
    fn a_whole_one_is_fine() {
        assert_eq!(wrong(|_| {}), "");
        assert_eq!(wrong(|book| book.steps = (0..20).map(|n| step(&format!("s{n}"))).collect()), "");
    }

    #[test]
    fn each_part_that_is_missing_is_named() {
        let named = |change: fn(&mut Playbook), words: &[&str]| {
            let problem = wrong(change);
            assert!(words.iter().all(|word| problem.contains(word)), "{words:?}: {problem}");
        };
        named(|book| book.title.clear(), &["`title`"]);
        named(|book| book.when = " ".into(), &["`when`"]);
        named(|book| book.owner = None, &["`owner`", "person"]);
        named(|book| book.owner = Some(key("agents/writer")), &["`agents/writer`", "person"]);
        named(|book| book.owner = Some(key("people/a/b")), &["`people/a/b`", "person"]);
        named(|book| book.never.push(String::new()), &["`never`"]);
        named(|book| book.never = vec!["No".into(); 21], &["`never`", "20"]);
        named(|book| book.works_on.clear(), &["0 kinds", "`[works_on]`"]);
        named(|book| drop(book.works_on.insert("Offer".into(), "A".into())), &["`works_on.Offer`"]);
        named(|book| drop(book.works_on.insert("notes".into(), String::new())), &["`notes`", "empty"]);
        named(|book| book.steps.clear(), &["0 steps", "`[[steps]]`"]);
        named(|book| book.steps = (0..21).map(|n| step(&format!("s{n}"))).collect(), &["21 steps", "20"]);
        named(|book| book.steps[1].name = "research".into(), &["two steps", "`research`"]);
        named(|book| book.steps[1].name = "The offer".into(), &["`The offer`"]);
        named(|book| book.steps[1].title.clear(), &["`offer`", "`title`"]);
        named(|book| book.steps[1].done_when.clear(), &["`offer`", "`done_when`"]);
        named(|book| book.steps[1].done_when = "x".repeat(2_001), &["`offer`", "`done_when`", "2000"]);
        named(|book| book.steps[1].agent = Some(key("people/ana")), &["`offer`", "`people/ana`", "agent"]);
        named(|book| book.steps[1].after = vec!["price".into()], &["`offer`", "`after`", "`price`"]);
        named(|book| book.steps[1].not_by = vec!["price".into()], &["`offer`", "`not_by`", "`price`"]);
        named(|book| book.steps[1].not_by = vec!["offer".into()], &["`offer`", "`not_by`", "itself"]);
        named(|book| book.steps[1].reads = vec!["notes".into()], &["`offer`", "`reads`", "`notes`"]);
        named(|book| book.steps[1].gives = vec!["notes".into()], &["`offer`", "`gives`", "`notes`"]);
        named(
            |book| {
                book.steps[1].gives.clear();
                book.steps[1].needs_yes = true;
            },
            &["`offer`", "`needs_yes`", "`gives`"],
        );
        named(
            |book| {
                book.steps[0].after = vec!["offer".into()];
                book.steps[1].after = vec!["research".into()];
            },
            &["`research`", "`offer`", "circle"],
        );
    }

    #[test]
    fn a_name_that_nobody_could_type_is_refused() {
        let whole = playbook(vec![step("offer")]);
        let problem = playbook_problem(&key("sales/playbooks/win.it"), &whole).unwrap();
        assert!(problem.contains("`win.it`"), "{problem}");
        let long = format!("{}/playbooks/win", "a".repeat(300));
        assert!(playbook_problem(&key(&long), &whole).unwrap().contains("300"));
    }
}
