//! The actions of a page.
//!
//! Each finds the page first, by its `id` or its address, and then goes the way that the older addresses go too.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{Request, State};
use factkeep_contract::{Act, Key, Version, views_of};
use factkeep_team::shapes::{
    CommentPage, CommentedPage, ConfirmedPage, DecidePage, Decided, DecidedPage, Edit, EditedPage, Framed,
    Judge, LockedPage, PageAt, Push, SavePage, SavedPage, SeenAsk, SetLook, SetProperty, SettleComment,
    ShowPage, StillRight, TakeBack, TakeValue, TookBack, TurnPage, TurnedPage,
};
use pollster::block_on;
use serde_json::{Value, json};

use crate::api::actions::{Did, It, act_as};
use crate::api::reads::named::{named_or_today, there, there_or_today, to_change, told, unmoved};
use crate::caller::Caller;
use crate::collection::{SetField, put_field};
use crate::editor::{self, Now, Saved, Turned, is_page};
use crate::frame::{self, OpenAsk};
use crate::inside::{FileSaved, SaveFile, save as save_file};
use crate::refused::Refused;
use crate::routes::Answered;
use crate::{Server, app, day, faces, holds, trash, values};

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

/// It is kept for this person alone and is no fact, so it makes no commit.
pub(crate) async fn seen(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<It>> {
    let own = Arc::clone(&server);
    let work = move |caller: &Caller, ask: SeenAsk| day::see(&own, caller, &ask).map(|()| It {});
    act_as(&server, &caller, request, work).await
}

pub(crate) async fn save(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<SavedPage>> {
    act_as(&server, &caller, request, |caller, ask: SavePage| {
        let SavePage { id, key, saw, title, text, parts, edits } = ask;
        let find = if saw.is_some() { there_or_today } else { named_or_today };
        let key = unmoved(find(caller, id.as_ref(), key.as_ref())?)?;
        let now_there = match (&text, &parts, edits) {
            (Some(text), None, None) => Now::Text(text),
            (None, Some(parts), None) => Now::Parts(parts),
            (None, None, Some(edits)) => return edit(caller, key, saw, title.as_deref(), edits),
            _ => {
                let help = "say once what stands on the page: give `text`, `parts` or `edits`";
                return Err(Refused::invalid(help));
            }
        };
        let Saved { record, written, joined, not_taken, .. } =
            editor::saved(caller, &key, saw, title.as_deref(), &now_there)?;
        let locked = told_locked(caller, record.now(), written)?;
        let page = PageAt { id: record.id, key: record.key, version: record.version };
        Ok(SavedPage { page, written, joined, locked, not_taken })
    })
    .await
}

fn edit(
    caller: &Caller,
    key: Key,
    saw: Option<Version>,
    title: Option<&str>,
    edits: Vec<Edit>,
) -> Result<SavedPage, Refused> {
    is_page(&key)?;
    let saw = saw.ok_or_else(|| {
        Refused::invalid("`edits` change a page that is there: give the version that you read as `saw`")
    })?;
    if title.is_some() {
        return Err(Refused::invalid("`edits` change words and no title: give the new title with `text`"));
    }
    let edits = edits.into_iter().map(Into::into).collect();
    let push = Push { edits: vec![EditedPage { key: key.clone(), saw, edits }], ..Push::default() };
    let pushed = block_on(caller.workspace.team.push(&caller.who, &push))?;
    let version = pushed.written.first().ok_or_else(|| editor::gone(&key))?.version;
    let written = version != saw;
    let locked = told_locked(caller, &key, written)?;
    Ok(SavedPage { page: told(caller, key, version), written, joined: false, locked, not_taken: Vec::new() })
}

/// Who locked a page that an agent wrote. A person sees it in the app before they write.
fn told_locked(caller: &Caller, key: &Key, written: bool) -> Result<Option<LockedPage>, Refused> {
    if !written || !caller.key.is_agent() {
        return Ok(None);
    }
    Ok(LockedPage::read(key, &editor::history(caller, &views_of(Some(key)))?))
}

pub(crate) async fn decide(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<DecidedPage>> {
    let own = Arc::clone(&server);
    let work = move |caller: &Caller, ask: DecidePage| {
        let DecidePage { id, key, mut saw, act, text, mut shown, moved, place, leave } = ask;
        // A screen that forgets it would take a yes for something that nobody saw.
        if caller.in_browser && shown.is_none() {
            let help = "a decision from a browser says what was on the screen: send `review.shown` of the page as `shown`";
            return Err(Refused::invalid(help));
        }
        let key = to_change(caller, id.as_ref(), key.as_ref())?;
        let act = Act::from(act);
        if let Some(moved) = &moved {
            if act != Act::Approve || place.is_some() || leave {
                let help = "`moved` goes only with a yes to a page that stays where it is: leave it out";
                return Err(Refused::invalid(help));
            }
            // The yes is for the page with what is below it now, and no other version says that.
            (saw, shown) = holds::brought_up(&own, caller, &key, saw, shown, moved)?;
        }
        let judge = Judge { key: key.clone(), saw, act, text, at: None, unmoved: Vec::new(), place, leave };
        let decided = app::judged(caller, shown.as_deref(), judge)?;
        let is_yes = act == Act::Approve;
        let problem = if is_yes { holds::take_marks(&own, caller, &key, saw) } else { None };
        let page = told(caller, key, saw);
        let Some(Decided { at, opened, begun, opened_tasks, begun_tasks, stands, mandates, .. }) = decided
        else {
            return Ok(DecidedPage {
                page,
                decision: None,
                stands: None,
                opened: Vec::new(),
                begun: Vec::new(),
                opened_tasks: Vec::new(),
                begun_tasks: Vec::new(),
                mandates: Vec::new(),
                problem,
            });
        };
        let stands = stands.map(|one| told(caller, one.key, one.version));
        let mandates = mandates.into_iter().map(|one| told(caller, one.key, one.version)).collect();
        Ok(DecidedPage {
            page,
            decision: Some(at),
            stands,
            opened,
            begun,
            opened_tasks,
            begun_tasks,
            mandates,
            problem,
        })
    };
    act_as(&server, &caller, request, work).await
}

pub(crate) async fn take_back(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<TookBack>> {
    act_as(&server, &caller, request, |caller, ask: TakeBack| {
        let key = to_change(caller, ask.id.as_ref(), ask.key.as_ref())?;
        let ask = TakeBack { id: None, key: Some(key), ..ask };
        Ok(block_on(caller.workspace.team.take_back(&caller.who, &ask))?)
    })
    .await
}

pub(crate) async fn comment(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<CommentedPage>> {
    act_as(&server, &caller, request, |caller, ask: CommentPage| {
        let CommentPage { id, key, saw, text, at, shown } = ask;
        let key = to_change(caller, id.as_ref(), key.as_ref())?;
        let (act, unmoved) = (Act::Comment, Vec::new());
        let judge = Judge { key: key.clone(), saw, act, text, at, unmoved, place: None, leave: false };
        let said = app::judged(caller, shown.as_deref(), judge)?;
        let comment = said.ok_or_else(|| editor::gone(&key))?.at.key;
        Ok(CommentedPage { page: told(caller, key, saw), comment })
    })
    .await
}

pub(crate) async fn settle(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<It>> {
    act_as(&server, &caller, request, |caller, SettleComment { comment }| {
        block_on(caller.workspace.team.settle(&caller.who, &comment))?;
        Ok(It {})
    })
    .await
}

pub(crate) async fn still_right(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<ConfirmedPage>> {
    let own = Arc::clone(&server);
    let work = move |caller: &Caller, StillRight { id, key, saw, moved }| {
        let key = to_change(caller, id.as_ref(), key.as_ref())?;
        let version = holds::confirmed(caller, &app::desk(caller), &key, saw, &moved)?;
        let problem = holds::take_marks(&own, caller, &key, version);
        Ok(ConfirmedPage { page: told(caller, key, version), problem })
    };
    act_as(&server, &caller, request, work).await
}

pub(crate) async fn trash(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<TurnedPage>> {
    act_as(&server, &caller, request, |caller, TurnPage { id, key, saw }| {
        let key = to_change(caller, id.as_ref(), key.as_ref())?;
        let Turned { version, waits } = editor::turned(caller, &key, saw, true)?;
        Ok(TurnedPage { page: told(caller, key, version), waits })
    })
    .await
}

pub(crate) async fn restore(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<TurnedPage>> {
    act_as(&server, &caller, request, |caller, TurnPage { id, key, saw }| {
        let key = to_change(caller, id.as_ref(), key.as_ref())?;
        let Turned { version, waits } = trash::restored(caller, &key, saw)?;
        Ok(TurnedPage { page: told(caller, key, version), waits })
    })
    .await
}

pub(crate) async fn set(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<PageAt>> {
    act_as(&server, &caller, request, |caller, ask: SetProperty| {
        let SetProperty { id, key, name, place, was, now, from } = ask;
        let key = unmoved(there_or_today(caller, id.as_ref(), key.as_ref())?)?;
        let ask = SetField { key, name, place, was, now, from };
        let version = put_field(caller, &ask)?.version;
        Ok(told(caller, ask.key, version))
    })
    .await
}

pub(crate) async fn take_value(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<PageAt>> {
    act_as(&server, &caller, request, |caller, ask: TakeValue| {
        let key = unmoved(there_or_today(caller, ask.id.as_ref(), Some(&ask.key))?)?;
        let version = values::take(caller, &key, &ask)?;
        Ok(told(caller, key, version))
    })
    .await
}

pub(crate) async fn look(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<PageAt>> {
    act_as(&server, &caller, request, |caller, SetLook { id, key, was, now }| {
        let key = match there_or_today(caller, id.as_ref(), key.as_ref()) {
            Ok(stands) => unmoved(stands)?,
            Err(refused)
                if refused.code() == "unknown_name"
                    && key.as_ref().is_some_and(crate::faces::is_an_agent) =>
            {
                return Err(Refused::not_found("there is no agent with this name"));
            }
            Err(refused) => return Err(refused),
        };
        let version = faces::put(caller, &key, &was, &now)?;
        Ok(told(caller, key, version))
    })
    .await
}

/// It writes nothing. It is an action because the address that it gives is kept for a while.
pub(crate) async fn show(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<Framed>> {
    let own = Arc::clone(&server);
    act_as(&server, &caller, request, move |caller, ShowPage { id, key, version, path }| {
        let key = there(caller, id.as_ref(), key.as_ref())?.key;
        // The same opener as `/api/frame`, so the address it gives is one the server knows and its trust counts.
        let ask = OpenAsk { key, version, path, past: false, as_of: None, public_by: None };
        let answer = frame::open(&own, caller, &app::desk(caller), ask)?;
        let said: Value = serde_json::from_slice(&answer.body)
            .map_err(|_| Refused::broken("a frame came without its address"))?;
        let frame =
            said["frame"].as_str().ok_or_else(|| Refused::broken("a frame came without its address"))?;
        Ok(Framed { frame: frame.to_owned() })
    })
    .await
}

/// Saves one Markdown file of a folder of a page, as a new version of the folder.
pub(crate) async fn file_save(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<Did<FileSaved>> {
    act_as(&server, &caller, request, |caller, ask: SaveFile| save_file(caller, ask)).await
}
