//! The actions of other words that an agent tries beside a page.
//!
//! The team finds the page and the suggestion itself, so that whoever may not read the page hears from one place that
//! there is none.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use factkeep_contract::{Dependency, Key, TryAct, Version, Wrote};
use factkeep_team::shapes::{BeginTry, DecideTry, NameResult, WithdrawTry};
use pollster::block_on;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::api::actions::{Did, act, act_as};
use crate::caller::Caller;
use crate::refused::Refused;
use crate::routes::Answered;
use crate::{Server, holds};

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

pub(crate) async fn begin(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<Dependency>> {
    act(&server, &caller, request, |space, who, ask: BeginTry| block_on(space.team.begin_try(who, &ask)))
        .await
}

pub(crate) async fn tried(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<Dependency>> {
    act(&server, &caller, request, |space, who, ask: NameResult| block_on(space.team.name_result(who, &ask)))
        .await
}

pub(crate) async fn withdraw(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<Dependency>> {
    act(&server, &caller, request, |space, who, ask: WithdrawTry| {
        block_on(space.team.withdraw_try(who, &ask))
    })
    .await
}

/// What a person says about a suggestion.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct DecideSuggestion {
    /// The suggestion.
    suggestion: Key,
    /// The version of the suggestion that was read.
    saw: Version,
    /// Yes, longer, no, or taking a yes back.
    act: TryAct,
    /// The version of the page that was read. A yes and taking it back need it.
    #[serde(default)]
    page_saw: Option<Version>,
    /// The version of the page that comes back, if a yes is taken back. The person has read it.
    #[serde(default)]
    back: Option<Version>,
    /// The words. A no needs some.
    #[serde(default)]
    text: String,
    /// What must still be at these versions, such as `judged` of the suggestion that was read.
    #[serde(default)]
    unmoved: Vec<Dependency>,
    /// What was on the screen, as `shown` of the suggestion says. With it, the decision holds only if nothing of that has
    /// changed. A browser must send it.
    #[serde(default)]
    shown: Option<String>,
}

/// What a decision about a suggestion did.
#[derive(JsonSchema, Serialize)]
pub(crate) struct DecidedSuggestion {
    /// The suggestion with the decision.
    #[serde(flatten)]
    what: Dependency,
    /// The page with its new version, if this wrote one.
    #[serde(skip_serializing_if = "Option::is_none")]
    page: Option<Dependency>,
    /// What went wrong after the decision was written. The decision counts all the same.
    #[serde(skip_serializing_if = "Option::is_none")]
    problem: Option<String>,
}

pub(crate) async fn decide(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<DecidedSuggestion>> {
    let own = Arc::clone(&server);
    let work = move |caller: &Caller, ask: DecideSuggestion| {
        let DecideSuggestion { suggestion, saw, act, page_saw, back, text, mut unmoved, shown } = ask;
        let (team, who) = (&caller.workspace.team, &caller.who);
        match shown {
            Some(shown) => {
                let now = block_on(team.one_try(who, &suggestion))?;
                if shown != now.shown() {
                    let help = "the suggestion, the page or what was said about a result changed since you saw it, so \
                                nothing was written: look at it again";
                    return Err(Refused::new(StatusCode::CONFLICT, "conflict", help));
                }
                // Between this look and the write nothing of it may move either.
                unmoved.extend(now.judged);
            }
            // A screen that forgets it would take a yes for something that nobody saw.
            None if caller.in_browser => {
                let help =
                    "a decision from a browser says what was on the screen: send `shown` of the suggestion";
                return Err(Refused::invalid(help));
            }
            None => {}
        }
        let ask = DecideTry { suggestion, saw, act, page_saw, back, text, unmoved };
        let what = block_on(team.decide_try(who, &ask))?;
        if !matches!(act, TryAct::Yes | TryAct::TakeBack) {
            return Ok(DecidedSuggestion { what, page: None, problem: None });
        }
        Ok(after_a_yes(&own, caller, what))
    };
    act_as(&server, &caller, request, work).await
}

/// Finds the version that a yes wrote, and takes the marks away from its values, as after every yes.
///
/// The yes is written by then, so what goes wrong here must not look like a refusal of it.
fn after_a_yes(server: &Server, caller: &Caller, what: Dependency) -> DecidedSuggestion {
    let now = match block_on(caller.workspace.team.one_try(&caller.who, &what.key)) {
        Ok(now) => now,
        Err(error) => {
            eprintln!("factkeep: a suggestion could not be read after a decision: {error}");
            let help =
                "your decision counts, and only the page could not be read after it: do not decide again";
            return DecidedSuggestion { what, page: None, problem: Some(help.into()) };
        }
    };
    // Someone may have written the page since. Only what this decision wrote was seen.
    let wrote = now.said.and_then(|said| said.wrote).map(|Wrote { version, .. }| version);
    let version = wrote.unwrap_or(now.page.version);
    let page = Dependency::new(now.page.key, version);
    let problem = holds::take_marks(server, caller, &page.key, version);
    DecidedSuggestion { what, page: Some(page), problem }
}
