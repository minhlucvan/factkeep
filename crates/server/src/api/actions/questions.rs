//! The actions of a question under a page.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use factkeep_contract::{At, Key, Store, Task};
use factkeep_team::shapes::{
    AskPage, AskedPage, CloseQuestion, Keep, KeepAnswer, Line, MakeWork, PageAt, Reply,
};
use pollster::block_on;

use crate::api::actions::{Did, It, act, act_as};
use crate::api::reads::named::{to_change, told};
use crate::caller::Caller;
use crate::refused::Refused;
use crate::routes::Answered;
use crate::{Server, asking};

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

pub(crate) async fn ask(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<AskedPage>> {
    act_as(&server, &caller, request, |caller, ask: AskPage| {
        to_change(caller, None, Some(&ask.page.key))?;
        Ok(block_on(caller.workspace.team.ask_page(&caller.who, &ask))?)
    })
    .await
}

pub(crate) async fn reply(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<Line>> {
    act(&server, &caller, request, |space, who, ask: Reply| block_on(space.team.reply(who, &ask))).await
}

pub(crate) async fn keep(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<PageAt>> {
    let own = Arc::clone(&server);
    let work = move |caller: &Caller, KeepAnswer { question, saw, page, text }| {
        let kept = if let Some(text) = text {
            block_on(caller.workspace.team.keep(&caller.who, &Keep { question, saw, page, text }))?
        } else {
            asking::at_the_end(&own, caller, &page_of(caller, &question)?, page, &question, saw)?
        };
        Ok(told(caller, kept.key, kept.version))
    };
    act_as(&server, &caller, request, work).await
}

/// The page under which the question stands.
fn page_of(caller: &Caller, question: &Key) -> Result<Key, Refused> {
    let found = block_on(caller.workspace.store.get_many(std::slice::from_ref(question), At::Latest))?;
    let task = found.into_iter().flatten().next().and_then(|record| Task::read(&record.fact));
    let under = task.and_then(|task| task.under);
    let help =
        || Refused::invalid(format!("`{question}` is no question under a page: look at the page again"));
    Ok(under.ok_or_else(help)?.page.key)
}

pub(crate) async fn make_work(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<Line>> {
    act(&server, &caller, request, |space, who, ask: MakeWork| block_on(space.team.make_work(who, &ask)))
        .await
}

pub(crate) async fn close(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<It>> {
    act(&server, &caller, request, |space, who, ask: CloseQuestion| {
        block_on(space.team.close(who, &ask)).map(|()| It {})
    })
    .await
}
