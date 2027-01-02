//! The reads of pages: what they were, who made them, and what people call them.

use std::sync::Arc;

use axum::Extension;
use axum::extract::{RawQuery, Request, State};
use axum::http::HeaderMap;
use axum::response::Response;
use factkeep_contract::{FactId, Key, Version};
use factkeep_review::{FileShown, Form, Home, Saved};
use factkeep_team::shapes::{
    CanvasPageShown, DocumentRead, FileLooked, LookAtFile, Outbox, PageOfJob, ReadDocument, ValueAsk,
    ValueStory, WorkPage, address,
};
use pollster::block_on;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Server;
use crate::api::lists::Part;
use crate::api::reads::asked::asked;
use crate::api::reads::lists::{Lost, whole};
use crate::api::reads::named::{self, Stands, there, there_or_today};
use crate::api::reads::on;
use crate::api::unknown;
use crate::app::{self, MadeBy, NamesAsk, NamesShown, StartAsk, StartText};
use crate::caller::Caller;
use crate::comparing::{Compared, handoff_of, named};
use crate::editor::{self, Opened, TRIES, Versions};
use crate::favourites::{self, Favourites};
use crate::inside::{FileOpened, OpenFile, open as open_file};
use crate::refused::Refused;
use crate::routes::{Answered, Json, Nothing};
use crate::today::{not_begun, own_today};
use crate::{space, values, web};

type Asker = Extension<Caller>;
type Here = State<Arc<Server>>;

/// Something about one page, and which one it is.
#[derive(JsonSchema, Serialize)]
#[schemars(rename = "{T}OfPage")]
pub(crate) struct Of<T> {
    #[serde(flatten)]
    page: Stands,
    #[serde(flatten)]
    more: T,
}

/// Which page.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct OfPage {
    /// What the page is, wherever it stands.
    #[serde(default)]
    pub(super) id: Option<FactId>,
    /// Where it stands, or stood before. Name this or the `id`.
    #[serde(default, deserialize_with = "address")]
    pub(super) key: Option<Key>,
}

/// The card of a document or one part of it. Opening an Office file takes a moment, so it runs on a thread that may
/// block.
pub(crate) async fn document(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<DocumentRead> {
    let ask: ReadDocument = unknown::content(request.into_body()).await?;
    let work = move |caller: &Caller| Ok(block_on(caller.workspace.team.read_document(&caller.who, &ask))?);
    Ok(Json(caller.run(&server, work).await?))
}

pub(crate) async fn versions(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<Of<Versions>>> {
    whole(server, &caller, query, Lost::Nothing, |_, caller, ask: &OfPage| {
        let page = there_or_today(caller, ask.id.as_ref(), ask.key.as_ref())?;
        let more = editor::versions(caller, &page.key)?;
        Ok(Of { page, more })
    })
    .await
}

/// Who wrote one value, from what, and what stood there before.
pub(crate) async fn value(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<ValueStory> {
    on(server, &caller, query, |_, caller, ask: &ValueAsk| {
        let page = there_or_today(caller, None, Some(&ask.key))?;
        values::story(caller, &page.key, &ask.name)
    })
    .await
}

pub(crate) async fn made(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<Of<MadeBy>>> {
    whole(server, &caller, query, Lost::Nothing, |_, caller, ask: &OfPage| {
        let page = there(caller, ask.id.as_ref(), ask.key.as_ref())?;
        let more = app::made(caller, &page.key)?;
        Ok(Of { page, more })
    })
    .await
}

/// What to save of a page.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ContentAsk {
    /// What the page is, wherever it stands.
    #[serde(default)]
    id: Option<FactId>,
    /// Where it stands, or stood before. Name this or the `id`.
    #[serde(default, deserialize_with = "address")]
    key: Option<Key>,
    /// Without it, the newest.
    #[serde(default)]
    version: Option<Version>,
    /// One file, if the page is a folder of files.
    #[serde(default)]
    path: Option<String>,
    /// Whether to give all that is stored, as JSON, and not only the content.
    #[serde(default)]
    all: bool,
}

pub(crate) async fn content(
    State(server): Here,
    Extension(caller): Asker,
    RawQuery(query): RawQuery,
) -> Result<Response, Refused> {
    let ContentAsk { id, key, version, path, all } =
        named::near(&server, &caller, asked(query.as_deref().unwrap_or_default())).await?;
    let part = match path {
        Some(_) if all => return Err(Refused::invalid("name a `path` or say `all`, and not both")),
        Some(path) => Saved::File(path),
        None if all => Saved::All,
        None => Saved::Body,
    };
    let work = move |caller: &Caller| {
        let page = there(caller, id.as_ref(), key.as_ref())?;
        Ok(block_on(app::desk(caller).saved(&page.key, version, part))?)
    };
    Ok(web::send(caller.run(&server, work).await?))
}

pub(crate) async fn names(
    State(server): Here,
    Extension(caller): Asker,
    request: Request,
) -> Answered<NamesShown> {
    let ask: NamesAsk = unknown::content(request.into_body()).await?;
    Ok(Json(caller.run(&server, move |caller| app::names(caller, &ask)).await?))
}

pub(crate) async fn favourites(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Part<Favourites>> {
    whole(server, &caller, query, Lost::Nothing, |server, caller, Nothing {}| {
        favourites::look(server, caller)
    })
    .await
}

/// How the text of a page in Markdown is given. All three at once are six times as long as the text.
#[derive(Clone, Copy, Default, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum TextAs {
    /// As it is stored, in `text.markdown`.
    #[default]
    Markdown,
    /// As the editor of the app holds it, in `text.doc`.
    Editor,
    /// To judge it, in `review.blocks`, with what changed.
    Blocks,
}

/// Which page to read.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct PageAsk {
    /// What the page is, wherever it stands.
    #[serde(default)]
    id: Option<FactId>,
    /// Where it stands, or stood before. Name this or the `id`.
    #[serde(default, deserialize_with = "address")]
    key: Option<Key>,
    /// Without it, the newest.
    #[serde(default)]
    version: Option<Version>,
    /// The older version to compare with. Without it, the one that a person decided on last.
    #[serde(default)]
    since: Option<Version>,
    /// The form of the text. A page that is not in Markdown always comes in `review.blocks`.
    #[serde(default)]
    form: TextAs,
}

/// A page, or any other fact.
#[derive(JsonSchema, Serialize)]
pub(crate) struct PageRead {
    #[serde(flatten)]
    page: Stands,
    version: Version,
    /// The newest version.
    newest: Version,
    /// The text, if the page is in Markdown.
    text: Option<PageText>,
    /// The job that it belongs to, if it is the page of one or its plan.
    #[serde(skip_serializing_if = "Option::is_none")]
    job: Option<PageOfJob>,
    /// What it says of its work, if a task was opened as this page.
    #[serde(skip_serializing_if = "Option::is_none")]
    work: Option<WorkPage>,
    /// The view that stands on top of the pages of its kind, if a person said yes to one.
    #[serde(skip_serializing_if = "Option::is_none")]
    view_on_top: Option<Key>,
    /// What a page made from a canvas says of where it comes from, its approval and its tasks. Absent for other pages.
    #[serde(skip_serializing_if = "Option::is_none")]
    handoff: Option<CanvasPageShown>,
    /// What a person needs to judge this version.
    review: Compared,
}

/// A page in Markdown, open to be read and changed.
#[derive(JsonSchema, Serialize)]
pub(crate) struct PageText {
    /// The text as it is stored.
    #[serde(skip_serializing_if = "Option::is_none")]
    markdown: Option<String>,
    #[serde(flatten)]
    page: Opened,
}

pub(crate) async fn page(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<PageRead> {
    on(server, &caller, query, |server, caller, ask: &PageAsk| {
        let desk = app::desk(caller);
        for _ in 0..TRIES {
            let stands = there_or_today(caller, ask.id.as_ref(), ask.key.as_ref())?;
            if stands.id.is_none() && own_today(caller, &stands.key) {
                return Err(not_begun());
            }
            let mut review = block_on(desk.artifact(&stands.key, ask.version, ask.since))?;
            let (version, newest) = (review.version, review.latest);
            let text = if review.kind == Form::Document {
                let (markdown, mut page) = editor::with_text(server, caller, &stands.key, version)?;
                if page.shown.newest != newest {
                    // Someone wrote between the two looks, so they are not of one moment.
                    continue;
                }
                if ask.form != TextAs::Editor {
                    page.shown.doc = None;
                }
                if ask.form != TextAs::Blocks {
                    review.blocks = None;
                }
                Some(PageText { markdown: (ask.form == TextAs::Markdown).then_some(markdown), page })
            } else {
                None
            };
            let mut review = named(caller, review)?;
            review.handoff = handoff_of(caller, &stands.key, Some(version));
            let handoff = review.handoff.clone();
            let job = block_on(caller.workspace.team.job_of_page(&caller.who, &stands.key))?;
            let work = block_on(caller.workspace.team.page_of_work(&caller.who, &stands.key))?;
            let view_on_top = match &text {
                Some(text) => editor::view_on_top(caller, &text.page)?,
                None => None,
            };
            return Ok(PageRead {
                page: stands,
                version,
                newest,
                text,
                job,
                work,
                view_on_top,
                handoff,
                review,
            });
        }
        Err(Refused::busy("many people change this page at this moment: read it again"))
    })
    .await
}

/// Which file of a folder.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct FileOfPage {
    /// What the page is, wherever it stands.
    #[serde(default)]
    id: Option<FactId>,
    /// Where it stands, or stood before. Name this or the `id`.
    #[serde(default, deserialize_with = "address")]
    key: Option<Key>,
    version: Version,
    /// The older version to compare with.
    #[serde(default)]
    since: Option<Version>,
    /// Where the file stands in the folder.
    path: String,
}

pub(crate) async fn file(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<FileShown> {
    on(server, &caller, query, |_, caller, ask: &FileOfPage| {
        let page = there(caller, ask.id.as_ref(), ask.key.as_ref())?;
        Ok(block_on(app::desk(caller).file(&page.key, ask.version, ask.since, &ask.path))?)
    })
    .await
}

/// Which part of which file to look at.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct LookOfPage {
    /// What the page is, wherever it stands.
    #[serde(default)]
    id: Option<FactId>,
    /// Where it stands, or stood before. Name this or the `id`.
    #[serde(default, deserialize_with = "address")]
    key: Option<Key>,
    /// Without it, the newest.
    #[serde(default)]
    version: Option<Version>,
    /// The older version to compare with. Without it, nothing is marked as changed.
    #[serde(default)]
    since: Option<Version>,
    /// Where the file stands, if the page is a folder of files.
    #[serde(default)]
    path: Option<String>,
    /// The sheet of a workbook. Without it, the first one that is not hidden.
    #[serde(default)]
    sheet: Option<String>,
    /// The `next` of the part before. Name the same sheet with it.
    #[serde(default)]
    from: Option<usize>,
    /// A place to begin at, such as `May!B7`, as a search gives it. It counts instead of `sheet` and `from`.
    #[serde(default)]
    at: Option<String>,
}

/// What a person sees of a file of Office. It takes a moment, and `on` runs it on a thread that may block.
pub(crate) async fn look(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Of<FileLooked>> {
    on(server, &caller, query, |_, caller, ask: &LookOfPage| {
        let page = there(caller, ask.id.as_ref(), ask.key.as_ref())?;
        let ask = LookAtFile {
            key: page.key.clone(),
            version: ask.version,
            since: ask.since,
            file: ask.path.clone(),
            sheet: ask.sheet.clone(),
            from: ask.from.unwrap_or_default(),
            at: ask.at.clone(),
        };
        let more = block_on(caller.workspace.team.look_at_file(&caller.who, &ask))?;
        Ok(Of { page, more })
    })
    .await
}

/// What waits for a person, and what became of the work of whoever asks.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Waits {
    #[serde(flatten)]
    all: Home,
    /// What whoever asks has asked for, and what of their own work waits.
    yours: Outbox,
}

pub(crate) async fn waiting(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<Waits> {
    on(server, &caller, query, |_, caller, Nothing {}| {
        let all = block_on(app::desk(caller).home())?;
        Ok(Waits { all, yours: block_on(caller.workspace.team.outbox(&caller.who))? })
    })
    .await
}

pub(crate) async fn start_text(
    State(server): Here,
    Extension(caller): Asker,
    headers: HeaderMap,
    query: RawQuery,
) -> Answered<StartText> {
    let address = space::address(&server, &headers, &caller.key.workspace);
    let work = move |server: &Server, caller: &Caller, ask: &StartAsk| {
        app::start_text(server, caller, ask, &address)
    };
    on(server, &caller, query, work).await
}

/// One Markdown file of a folder of a page, as the editor holds it.
pub(crate) async fn file_edit(
    State(server): Here,
    Extension(caller): Asker,
    query: RawQuery,
) -> Answered<FileOpened> {
    on(server, &caller, query, |_, caller, ask: &OpenFile| open_file(caller, ask)).await
}
