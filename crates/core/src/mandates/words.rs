//! A mandate in words for people, made from the mandate itself, so that they cannot say something else than what it does.

use factkeep_contract::{AskJudge, AskTool, Check, CheckInWords, Key, Mandate, Rule, Value, Word};

fn text(words: impl Into<String>) -> Word {
    Word::Text(words.into())
}

/// Several, with commas and a last word between them.
fn listed(all: impl ExactSizeIterator<Item = Word>, last: &str) -> Vec<Word> {
    let many = all.len();
    let mut words = Vec::new();
    for (at, one) in all.enumerate() {
        if at > 0 {
            words.push(text(if at + 1 == many { format!(" {last} ") } else { ", ".into() }));
        }
        words.push(one);
    }
    words
}

/// What it covers, such as "Changes from all agents in Buying". It has no limits, so an agent may read it too.
#[must_use]
pub fn covers_in_words(mandate: &Mandate) -> Vec<Word> {
    let who = |from: &Key| match from.as_str() {
        "agents" => text("all agents"),
        "people" => text("all people"),
        _ => Word::Place(from.clone()),
    };
    let mut words = vec![text("Changes from ")];
    words.extend(listed(mandate.covers.from.iter().map(who), "and"));
    match &mandate.covers.scope {
        Some(scope) => words.extend([text(" in "), Word::Place(scope.clone())]),
        None => words.push(text(" in all open pages")),
    }
    words
}

/// What a yes to it means, for a person.
#[must_use]
pub fn told(mandate: &Mandate) -> Vec<Word> {
    let mut words = covers_in_words(mandate);
    words.extend([text(" are taken over without asking you, until "), Word::Day(mandate.until.clone())]);
    words.push(text(format!(". At most {} a day.", mandate.per_day)));
    if mandate.over_people {
        words.push(text(" That includes new versions of what people wrote or approved, and putting such a page into the trash."));
    }
    words
}

/// One check in words. The caller gives it as it was written, because a mandate can have one that is newer than this
/// program, and that one must not go missing.
#[must_use]
pub fn check_told(written: &Value) -> CheckInWords {
    let known = |name: &str, says: Vec<Word>, but: Option<&str>| CheckInWords {
        name: Some(name.into()),
        says,
        but: but.map(Into::into),
    };
    match Check::read(written) {
        Some(Check::Rule(rule)) => {
            let (name, says, but) = rule_told(&rule);
            known(name, says, but)
        }
        Some(Check::Tool(AskTool { tool })) => known(
            "A script says yes",
            vec![Word::Place(tool)],
            Some("No script can be asked here yet, so every change is left to you."),
        ),
        Some(Check::Judge(AskJudge { judge, instructions })) => known(
            "Another agent says yes",
            vec![Word::Place(judge), text(format!(": “{instructions}”"))],
            Some("No other agent can be asked here yet, so every change is left to you."),
        ),
        None => CheckInWords { name: None, says: vec![text(written.to_string())], but: None },
    }
}

fn rule_told(rule: &Rule) -> (&'static str, Vec<Word>, Option<&'static str>) {
    match rule {
        Rule::MovesAtMost { percent } => (
            "Changes only a little",
            vec![text(format!("By at most {percent} percent, up or down"))],
            Some("Many small changes can add up to a big one if nobody has ever approved the value."),
        ),
        Rule::OneOf { values } => {
            let value = |value: &Value| {
                text(value.as_str().map_or_else(|| value.to_string(), |one| format!("“{one}”")))
            };
            ("One of these", listed(values.iter().map(value), "or"), None)
        }
        Rule::AgreesWith { scope, percent, first } => {
            let mut says =
                vec![text("The same page in "), Word::Place(scope.clone()), text(" says the same")];
            if percent.as_f64() != Some(0.0) {
                says.push(text(format!(", or at most {percent} percent more or less")));
            }
            if let Some(first) = first {
                says.extend([text(". If not, "), Word::Place(first.clone()), text(" counts")]);
            }
            ("Agrees with another place", says, None)
        }
        Rule::SaidBy { names } => {
            let who = |name: &Key| match name.as_str() {
                "people" => text("a person"),
                _ => Word::Place(name.clone()),
            };
            let mut says = vec![text("With a quote from ")];
            says.extend(listed(names.iter().map(who), "or"));
            let but = "The agent itself gives the quote, and nobody compares it with the source.";
            ("Somebody said it", says, Some(but))
        }
        Rule::NewOnly {} => ("Only new", vec![text("It replaces nothing")], None),
    }
}

/// The same words where nothing can be pressed.
#[must_use]
pub fn in_one_line(words: &[Word]) -> String {
    let word = |word: &Word| match word {
        Word::Text(words) | Word::Day(words) => words.clone(),
        Word::Place(key) => key.to_string(),
    };
    words.iter().map(word).collect()
}
