//! The reads of what agents try beside the words of a page.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{RawQuery, State};
use axum::http::StatusCode;
use factkeep_contract::{CommitId, Key, TryState};
use factkeep_team::shapes::{Tries, TriesAsk, TryShown};
use pollster::block_on;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Server;
use crate::api::lists::{Part, Question};
use crate::api::reads::on;
use crate::caller::Caller;
use crate::refused::Refused;
use crate::routes::Answered;

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

/// Which suggestions to list.
#[derive(Default, Deserialize, JsonSchema, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct SuggestionsAsk {
    /// Only those for the page at this address.
    page: Option<Key>,
    /// Only those of this agent.
    by: Option<Key>,
    /// Only those that stand like this. Without it, all of them.
    state: Option<TryState>,
    /// The `next` of the part before.
    cursor: Option<String>,
    /// How many, 1 to 100. Without it, 50.
    limit: Option<usize>,
}

/// What agents try beside the words of pages, the one that changed last first.
#[derive(JsonSchema, Serialize)]
pub(crate) struct SuggestionList {
    suggestions: Vec<TryShown>,
    /// How many fit the question, in all parts.
    total: usize,
}

pub(crate) async fn list(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<SuggestionList>> {
    on(server, &caller, query, |_, caller, ask: &SuggestionsAsk| {
        let question = Question::new("suggestions", ask)?;
        let after: Option<Key> = question.after(ask.cursor.as_deref())?;
        // What is written during the work may be in it, and all that was written before is.
        let upto: CommitId = caller.workspace.store.last();
        let tries = TriesAsk {
            page: ask.page.clone(),
            by: ask.by.clone(),
            state: ask.state,
            after: after.clone(),
            limit: ask.limit,
        };
        let found = block_on(caller.workspace.team.tries(&caller.who, &tries));
        let Tries { suggestions, total, next, unreadable } = found.map_err(|error| match error {
            // The last one of the part before no longer fits, so nobody can say where to go on.
            factkeep_team::Error::NotFound(key) if after.as_ref() == Some(&key) => {
                let help = "the list changed since the part before: ask again without `cursor`";
                Refused::new(StatusCode::BAD_REQUEST, "wrong_cursor", help)
            }
            error => error.into(),
        })?;
        let next = next.map(|last| question.next(&last)).transpose()?;
        Ok(Part::new(SuggestionList { suggestions, total }, next, upto, unreadable))
    })
    .await
}

/// Which suggestion.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct SuggestionAsk {
    /// Its key, as the list says it.
    key: Key,
}

/// One suggestion, with all that a person needs to decide about it.
#[derive(JsonSchema, Serialize)]
pub(crate) struct SuggestionShown {
    #[serde(flatten)]
    one: TryShown,
    /// Names all that is shown here. Send it back with a decision, so that it holds only for what the person saw.
    shown: String,
}

pub(crate) async fn one(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<SuggestionShown> {
    on(server, &caller, query, |_, caller, SuggestionAsk { key }: &SuggestionAsk| {
        let one = block_on(caller.workspace.team.one_try(&caller.who, key))?;
        Ok(SuggestionShown { shown: one.shown(), one })
    })
    .await
}
