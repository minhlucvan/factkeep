//! Other words that agents try beside a page, on the command line.

use std::fmt::Write as _;

use factkeep_app::{Error, Source, visible};
use factkeep_contract::{Dependency, Key, SaidOfTry, Tried, TryAct, TryState, Version};
use factkeep_team::shapes::{
    BeginTry, DecideTry, Edit, NameResult, TriedWords, Tries, TryResult, TryShown, WithdrawTry,
};
use serde_json::json;

use super::args::{Shown, Stands, SuggestionCommand};
use super::{Desktop, pairs};
use crate::Said;
use crate::problem::Problem;

pub fn run(command: SuggestionCommand, desktop: &Desktop) -> Result<Said, Problem> {
    Ok(match command {
        SuggestionCommand::Begin { page, saw, path, old, new, edits, why } => {
            let edits = pairs("suggestion begin", &page, saw, old, new, edits.as_deref())?;
            let edits = edits.into_iter().map(|Edit { old, new }| Tried { old, new }).collect();
            let began = desktop.office_to_write()?.begin_try(&BeginTry { page, saw, path, edits, why })?;
            let text = format!(
                "{}  begun\nThe page stays as it is. You get your words with your next tasks. Name what you make with them:\n  \
                 factkeep suggestion tried {} KEY@VERSION\n",
                began.key, began.key
            );
            Said::new(text, json!(began))
        }
        SuggestionCommand::Tried { suggestion, result: Source { key, version } } => {
            let Some(version) = version else {
                let problem = format!(
                    "say which version of `{key}` came of the new words, such as {key}@1: a person judges that one"
                );
                return Err(Error::Invalid(problem).into());
            };
            let ask = NameResult { suggestion, result: Dependency::new(key, version) };
            let named = desktop.office_to_write()?.name_result(&ask)?;
            let text = format!(
                "{}@{} is a result of {}. A person approves it or sends it back\n",
                ask.result.key, version.0, named.key
            );
            Said::new(text, json!(named))
        }
        SuggestionCommand::Withdraw { suggestion } => {
            let done = desktop.office_to_write()?.withdraw_try(&WithdrawTry { suggestion })?;
            Said::new(format!("{}  taken back\n", done.key), json!(done))
        }
        SuggestionCommand::List { page, by, state } => {
            let all = desktop.office()?.0.tries(page.as_ref(), by.as_ref(), state.map(stands))?;
            Said::new(list(&all), json!(all))
        }
        SuggestionCommand::Show { suggestion } => {
            let one = desktop.office()?.0.one_try(&suggestion)?;
            let shown = one.shown();
            let mut json = json!(one);
            json["shown"] = json!(shown);
            Said::new(whole(&one, &shown), json)
        }
        SuggestionCommand::Yes { what } => decided(desktop, what, TryAct::Yes, String::new(), None)?,
        SuggestionCommand::Longer { what } => decided(desktop, what, TryAct::Longer, String::new(), None)?,
        SuggestionCommand::No { suggestion, why, shown } => {
            decided(desktop, Shown { suggestion, shown }, TryAct::No, why, None)?
        }
        SuggestionCommand::TakeBack { what, back } => {
            decided(desktop, what, TryAct::TakeBack, String::new(), back)?
        }
    })
}

fn stands(state: Stands) -> TryState {
    match state {
        Stands::Open => TryState::Open,
        Stands::Yes => TryState::Yes,
        Stands::No => TryState::No,
        Stands::Withdrawn => TryState::Withdrawn,
    }
}

/// Decides only about what the person read: the word of `show` names the suggestion, the page and each judgement.
fn decided(
    desktop: &Desktop,
    Shown { suggestion, shown }: Shown,
    act: TryAct,
    text: String,
    back: Option<Version>,
) -> Result<Said, Problem> {
    let office = desktop.office()?.0;
    let now = office.one_try(&suggestion)?;
    let Some(shown) = shown else {
        office.may_decide_here(&now.page.key)?;
        return Err(Error::Invalid(format!(
            "say what you read: run `factkeep suggestion show {suggestion}`, which gives the word for `--shown`"
        ))
        .into());
    };
    if shown != now.shown() {
        let help = format!(
            "`{suggestion}`, its page or what was said about a result is not as you read it, so nothing was written: run \
             `factkeep suggestion show {suggestion}` again"
        );
        return Err(Problem::new("conflict", help));
    }
    let (saw, page_saw) = (now.what.version, Some(now.page.version));
    let ask = DecideTry { suggestion, saw, act, page_saw, back, text, unmoved: now.judged };
    let done = office.decide_try(&ask).map_err(|refusal| office.not_decided(refusal, &now.page.key))?;
    let page = &now.page.key;
    let text = match act {
        TryAct::Yes => format!("{page} has the new words, for everybody\n"),
        TryAct::Longer => "It goes on, until three more results are there\n".into(),
        TryAct::No => format!("{page} stays as it is. The agent gets your sentence with its next task\n"),
        TryAct::TakeBack => format!("The old words of {page} stand again\n"),
    };
    Ok(Said::new(text, json!(done)))
}

fn word(state: TryState) -> &'static str {
    match state {
        TryState::Open => "open",
        TryState::Yes => "a person said yes",
        TryState::No => "a person said no",
        TryState::Withdrawn => "taken back by the agent",
    }
}

fn list(Tries { suggestions, unreadable, .. }: &Tries) -> String {
    let mut text = String::new();
    if suggestions.is_empty() {
        text += "No agent tries other words here. How to begin: factkeep suggestion begin --help\n";
    }
    for one in suggestions {
        _ = writeln!(text, "{}  {}\n  {}", one.what.key, word(one.state), of_page(one));
        _ = writeln!(text, "  {}", counts(one));
    }
    for one in unreadable {
        _ = writeln!(text, "{}  cannot be read: {}", one.key, visible(&one.problem));
    }
    if let Some(first) = suggestions.first() {
        text += &format!("\nNext:\n  factkeep suggestion show {}\n", first.what.key);
    }
    text
}

fn of_page(one: &TryShown) -> String {
    let file = one.path.as_ref().map(|path| format!(", in {}", visible(path))).unwrap_or_default();
    format!("{} tries other words for {}{file}", one.by, one.page.key)
}

fn counts(one: &TryShown) -> String {
    let has = one.results.len() + one.hidden;
    let good = one.results.iter().filter(|result| result.good == Some(true)).count();
    let back = one.results.iter().filter(|result| result.good == Some(false)).count();
    format!("{has} of {} results, {good} good and {back} sent back", one.wants)
}

/// The words of an agent and of a person stand behind a mark, line by line, so that none of them looks like ours.
fn quoted(mark: &str, words: &str) -> String {
    words.lines().map(|line| format!("  {mark} {}\n", visible(line))).collect()
}

fn whole(one: &TryShown, shown: &str) -> String {
    let mut text = format!("{}\n{}, {}\n", one.what.key, of_page(one), word(one.state));
    for TriedWords { old, new, stands } in &one.edits {
        text += &(quoted("-", old) + &quoted("+", new));
        if !stands && one.state == TryState::Open {
            text += "  The old words do not stand there once any more\n";
        }
    }
    text += &format!("Why:\n{}{}\n", quoted(">", &one.why), counts(one));
    for TryResult { what, title, good, text: said, .. } in &one.results {
        let good = match good {
            Some(true) => "good",
            Some(false) => "sent back",
            None => "nobody has judged it",
        };
        _ = writeln!(text, "  {}@{}  {}: {good}", what.key, what.version.0, visible(title));
        text += &quoted(">", said);
    }
    if one.hidden > 0 {
        _ = writeln!(text, "  and {} that you may not read", one.hidden);
    }
    if let Some(SaidOfTry { by, at, text: said, .. }) = &one.said {
        _ = writeln!(text, "{} decided at {at}", visible(by));
        text += &quoted(">", said);
    }
    if let Some(why) = &one.why_not {
        _ = writeln!(text, "Not now: {}", visible(why));
    }
    if let Some(person) = one.decides.as_ref().filter(|_| one.can.is_empty()) {
        _ = writeln!(text, "{person} decides about it");
    }
    if !one.can.is_empty() {
        text += "\nNext:\n";
        for act in &one.can {
            text += &how(one, *act, shown);
        }
    }
    text
}

fn how(one: &TryShown, act: TryAct, shown: &str) -> String {
    let key: &Key = &one.what.key;
    match act {
        TryAct::Yes => format!("  factkeep suggestion yes {key} --shown {shown}\n"),
        TryAct::Longer => format!("  factkeep suggestion longer {key} --shown {shown}\n"),
        TryAct::No => format!("  factkeep suggestion no {key} WHY --shown {shown}\n"),
        TryAct::TakeBack => {
            let before = one.said.as_ref().and_then(|said| said.wrote).map_or(0, |wrote| wrote.before.0);
            format!(
                "  factkeep artifact get {}@{before}\n  factkeep suggestion take-back {key} --back {before} --shown {shown}\n",
                one.page.key
            )
        }
    }
}
