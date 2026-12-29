//! What stands under a page in the web app: the answers as an editor shows them, and an answer that goes into its page.
//!
//! The team keeps the questions. Here is only what a browser cannot do by itself, because it never has the text.

use axum::http::StatusCode;
use factkeep_contract::{Dependency, Key, Record, Version};
use factkeep_review::{below, to_editor};
use factkeep_team::Error;
use factkeep_team::shapes::{Keep, Said, Threads, UnderAsk};
use pollster::block_on;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::Server;
use crate::caller::Caller;
use crate::editor::{at, gone, history, page, stands};
use crate::listing::leads;
use crate::members::questions;
use crate::refused::Refused;

/// The questions under a page. Each answer comes in the shape of a page, and says in `kept` which version it went into.
pub(crate) fn look(server: &Server, caller: &Caller, ask: &UnderAsk) -> Result<Value, Refused> {
    let under = questions(server, caller, ask)?;
    let history = history(caller, &ask.page)?;
    let newest = history.iter().max_by_key(|record| record.version).ok_or_else(|| gone(&ask.page))?;
    let (about, _) = page(newest)?;
    let told = |one: &factkeep_team::shapes::UnderPage| {
        let mut told = json!(one);
        if let Some(answer) = &one.answer {
            told["doc"] = to_editor(&answer.text);
            // It goes into this page, so its links are read from there.
            told["links"] = json!(leads(caller, newest, &about, &answer.text).unwrap_or_default());
        }
        told["kept"] = json!(went_into(&history, &one.question));
        Ok(told)
    };
    Ok(json!({
        "questions": under.questions.iter().map(told).collect::<Result<Vec<_>, Refused>>()?,
        "total": under.total, "newest": under.newest,
    }))
}

/// Gives each answer in these threads the shape of a page, with the version of the page that it went into.
pub(crate) fn show_answers(caller: &Caller, page: &Key, threads: &mut Threads) -> Result<(), Refused> {
    let said = threads.threads.iter_mut().flat_map(|thread| &mut thread.said);
    let answers: Vec<&mut Said> = said.filter(|said| said.is_answer).collect();
    if answers.is_empty() {
        return Ok(());
    }
    let history = history(caller, page)?;
    let newest = history.iter().max_by_key(|record| record.version).ok_or_else(|| gone(page))?;
    let (about, _) = self::page(newest)?;
    for answer in answers {
        answer.doc = Some(to_editor(&answer.text));
        // It goes into this page, so its links are read from there.
        answer.links = Some(json!(leads(caller, newest, &about, &answer.text).unwrap_or_default()));
        answer.kept = went_into(&history, &answer.key);
    }
    Ok(())
}

/// The first version of a page that an answer was put into.
fn went_into(history: &[Record], question: &Key) -> Option<Version> {
    let names = |record: &&Record| record.fact.evidence.iter().any(|from| from.source == question.as_str());
    history.iter().filter(names).map(|record| record.version).min()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct KeepAsk {
    /// The page.
    key: Key,
    /// The version of it that was read.
    page: Version,
    question: Key,
    /// The version of the question.
    saw: Version,
}

/// Puts an answer at the end of its page. All that stands there stays as it is, byte for byte.
pub(crate) fn keep(server: &Server, caller: &Caller, ask: &KeepAsk) -> Result<Value, Refused> {
    let KeepAsk { key, page, question, saw } = ask;
    Ok(json!(at_the_end(server, caller, key, *page, question, *saw)?))
}

pub(crate) fn at_the_end(
    server: &Server,
    caller: &Caller,
    key: &Key,
    read: Version,
    question: &Key,
    saw: Version,
) -> Result<Dependency, Refused> {
    let asked = questions(server, caller, &UnderAsk { page: key.clone() })?.questions;
    let answer = asked.into_iter().find(|one| one.question == *question).and_then(|one| one.answer);
    let answer = answer.ok_or_else(|| {
        Refused::invalid(format!("no answer to `{question}` stands under `{key}`: open the page again"))
    })?;
    let history = history(caller, key)?;
    let newest = history.iter().max_by_key(|record| record.version).ok_or_else(|| gone(key))?;
    stands(key, &page(newest)?.0)?;
    let text = below(&page(at(&history, read)?)?.1, &answer.text).ok_or_else(|| {
        let help = "the answer cannot stand at the end of this page without changing what the page says there: make work of it instead";
        Refused::invalid_as("no_room", help)
    })?;
    let keep = Keep { question: question.clone(), saw, page: read, text };
    match block_on(caller.workspace.team.keep(&caller.who, &keep)) {
        Err(Error::Conflict(_)) => {
            let help = format!(
                "`{key}` or this question changed since you looked at it: read it again, and then put the answer into it"
            );
            Err(Refused::new(StatusCode::CONFLICT, "conflict", help))
        }
        kept => Ok(kept?),
    }
}
