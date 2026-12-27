//! Every address that this server answers, one line for each.
//!
//! The routes and the description are both made from these lines, so an address that nobody described does not exist. What
//! is still beside them is in `routes.rs`, on a list that may only get shorter.

use std::sync::Arc;

use axum::Router;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::middleware::{Next, from_fn};
use axum::response::{IntoResponse, Response};
use axum::routing::{MethodRouter, any, get, post, put};
use factkeep_contract::wire::{Commit, Get, Histories, Keys, Records, Scan, Since};
use factkeep_contract::{Changed, Committed};
use factkeep_team::shapes::Role;
use schemars::{JsonSchema, Schema, SchemaGenerator};

use crate::api::openapi;
use crate::caller::Caller;
use crate::refused::Refused;
use crate::{Server, join, mcp, page, routes, space};

/// Who may ask.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Needs {
    /// Everybody.
    Nothing,
    /// Whoever is logged in, whichever space that is for. The route looks for itself.
    AnyLogin,
    /// Whoever is logged in to the space with at least this role.
    Role(Role),
}

/// How a type is described.
pub(crate) type Shape = fn(&mut SchemaGenerator) -> Schema;

/// What a request or an answer holds.
#[derive(Clone, Copy)]
pub(crate) enum Holds {
    Nothing,
    Json(Shape),
    /// Bytes that nobody reads here.
    Bytes,
    /// Something with rules of its own, such as a page for a browser. It is not described further.
    Other,
}

/// A status and the word of the refusal.
pub(crate) type Refusal = (u16, &'static str);

/// Any address may give these.
pub(crate) const ALWAYS: &[Refusal] =
    &[(400, "invalid"), (400, "old_client"), (400, "old_server"), (429, "busy"), (500, "storage")];
/// Any address with a body.
pub(crate) const BODY: &[Refusal] = &[(408, "slow"), (413, "too_large")];
/// Any address that needs a login.
pub(crate) const LOGIN: &[Refusal] = &[(400, "which_space"), (401, "no_key"), (404, "no_space")];
/// Any address that works in a space.
pub(crate) const SPACE: &[Refusal] = &[(403, "forbidden"), (503, "busy")];

pub(crate) struct Route {
    pub method: &'static str,
    pub path: &'static str,
    /// What programs call it. It never changes.
    pub name: &'static str,
    /// What it does, in one sentence.
    pub says: &'static str,
    pub needs: Needs,
    /// What stands behind `?`, as a type with a field for each.
    pub asks: Option<Shape>,
    pub takes: Holds,
    pub gives: Holds,
    /// How it can end well.
    pub good: &'static [u16],
    /// What it refuses besides what is common to all.
    pub refuses: &'static [Refusal],
    open: fn() -> MethodRouter<Arc<Server>>,
}

/// How `T` is described.
const fn json<T: JsonSchema>() -> Holds {
    Holds::Json(SchemaGenerator::subschema_for::<T>)
}

impl Route {
    const fn new(
        method: &'static str,
        path: &'static str,
        name: &'static str,
        says: &'static str,
        open: fn() -> MethodRouter<Arc<Server>>,
    ) -> Self {
        Self {
            method,
            path,
            name,
            says,
            needs: Needs::Role(Role::Read),
            asks: None,
            takes: Holds::Nothing,
            gives: Holds::Nothing,
            good: &[200],
            refuses: &[],
            open,
        }
    }

    /// Whether it is one of the pages and doors that have rules of their own.
    pub(crate) fn is_described(&self) -> bool {
        self.path.starts_with("/v1/") || self.path == "/healthz"
    }

    /// Whatever it can refuse.
    pub(crate) fn refusals(&self) -> Vec<Refusal> {
        let body: &[Refusal] = if matches!(self.takes, Holds::Nothing) { &[] } else { BODY };
        let login: &[Refusal] = if self.needs == Needs::Nothing { &[] } else { LOGIN };
        let space: &[Refusal] = if matches!(self.needs, Needs::Role(_)) { SPACE } else { &[] };
        let mut all = [ALWAYS, body, login, space, self.refuses].concat();
        all.sort_unstable();
        all.dedup();
        all
    }
}

pub(crate) const ROUTES: &[Route] = &[
    Route {
        needs: Needs::Nothing,
        gives: json::<routes::Health>(),
        ..Route::new("GET", "/healthz", "health", "Says that the server runs.", || get(routes::health))
    },
    Route {
        needs: Needs::Nothing,
        gives: Holds::Json(openapi::itself),
        ..Route::new("GET", "/v1/openapi.json", "description", "Gives this description.", || {
            get(openapi::give)
        })
    },
    Route {
        gives: json::<routes::Me>(),
        ..Route::new("GET", "/v1/me", "me", "Says who asks, in which space, and what they may do.", || {
            get(routes::me)
        })
    },
    Route {
        needs: Needs::AnyLogin,
        gives: json::<space::Spaces>(),
        ..Route::new(
            "GET",
            "/v1/spaces",
            "spaces",
            "Lists the spaces that this browser or key opens. It needs no space in front.",
            || get(space::list),
        )
    },
    Route {
        needs: Needs::Nothing,
        takes: json::<join::JoinAsk>(),
        gives: json::<join::Code>(),
        ..Route::new(
            "POST",
            "/v1/join",
            "join",
            "Gives a computer without a key a code to show, and a secret to wait with.",
            || post(join::ask),
        )
    },
    Route {
        needs: Needs::Nothing,
        takes: json::<join::WaitAsk>(),
        gives: json::<join::Decided>(),
        refuses: &[(404, "not_found")],
        ..Route::new(
            "POST",
            "/v1/join/wait",
            "join_wait",
            "Says whether a person let the computer in. A yes or a no is said once.",
            || post(join::wait),
        )
    },
    Route {
        takes: json::<Get>(),
        gives: json::<Records>(),
        refuses: STORE,
        ..Route::new(
            "POST",
            "/v1/store/get",
            "store_get",
            "Reads one version of each fact, as of a moment.",
            || post(routes::store_get),
        )
    },
    Route {
        takes: json::<Get>(),
        gives: json::<Histories>(),
        refuses: STORE,
        ..Route::new(
            "POST",
            "/v1/store/history",
            "store_history",
            "Reads every version of each fact.",
            || post(routes::store_history),
        )
    },
    Route {
        takes: json::<Scan>(),
        gives: json::<Keys>(),
        refuses: STORE,
        ..Route::new(
            "POST",
            "/v1/store/scan",
            "store_scan",
            "Lists the keys of a scope in order, in parts.",
            || post(routes::store_scan),
        )
    },
    Route {
        takes: json::<Since>(),
        gives: json::<Changed>(),
        refuses: STORE,
        ..Route::new(
            "POST",
            "/v1/store/changed",
            "store_changed",
            "Gives what changed after a commit, in parts.",
            || post(routes::store_changed),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: json::<Commit>(),
        gives: json::<Committed>(),
        refuses: &[(400, "unreadable"), (404, "unknown_commit"), (409, "conflict")],
        ..Route::new(
            "POST",
            "/v1/store/commit",
            "store_commit",
            "Writes all of these versions, or none. A key that may only work writes what is `proposed`.",
            || post(routes::store_commit),
        )
    },
    Route {
        asks: Some(SchemaGenerator::subschema_for::<routes::FileAsk>),
        gives: Holds::Bytes,
        refuses: &[(404, "not_found")],
        ..Route::new(
            "GET",
            "/v1/files/{sha}",
            "file_get",
            "Gives a file, named by the SHA-256 of its bytes. `HEAD` says only whether it is here.",
            || get(routes::file_get),
        )
    },
    Route {
        needs: Needs::Role(Role::Work),
        takes: Holds::Bytes,
        gives: json::<routes::Kept>(),
        good: &[200, 201],
        refuses: &[(403, "only_sees"), (403, "out")],
        ..Route::new(
            "PUT",
            "/v1/files/{sha}",
            "file_put",
            "Keeps a file, if its bytes have this SHA-256.",
            || put(routes::file_put),
        )
    },
    Route {
        takes: Holds::Other,
        gives: Holds::Other,
        ..Route::new("POST", "/mcp", "mcp", "The tools, over MCP, which has versions of its own.", || {
            any(mcp::handle)
        })
    },
    page("GET", "/begin.js", "begin_script", || get(space::script)),
    page("GET", "/begun.js", "begun_script", || get(space::copying)),
    page("GET", "/begin", "begin", || get(space::open)),
    page("POST", "/begin", "begin_make", || post(space::make)),
    page("GET", "/sign-in", "sign_in_page", || get(page::asked)),
    page("POST", "/sign-in", "sign_in", || post(page::sign_in)),
    page("POST", "/sign-out", "sign_out", || post(page::sign_out)),
];

const STORE: &[Refusal] = &[(400, "unreadable"), (404, "unknown_commit")];

/// A page for a browser that nobody needs to be logged in for.
const fn page(
    method: &'static str,
    path: &'static str,
    name: &'static str,
    open: fn() -> MethodRouter<Arc<Server>>,
) -> Route {
    Route {
        needs: Needs::Nothing,
        gives: Holds::Other,
        ..Route::new(method, path, name, "A page for a browser.", open)
    }
}

/// The addresses that work in a space, which must stand behind the look at the key, and those that check for themselves.
pub(crate) fn routers() -> (Router<Arc<Server>>, Router<Arc<Server>>) {
    let (mut keyed, mut open) = (Router::new(), Router::new());
    for route in ROUTES {
        let (router, how) = match route.needs {
            Needs::Nothing | Needs::AnyLogin => (&mut open, (route.open)()),
            Needs::Role(Role::Read) => (&mut keyed, (route.open)()),
            Needs::Role(needed) => (
                &mut keyed,
                (route.open)().route_layer(from_fn(move |request, next| at_least(needed, request, next))),
            ),
        };
        *router = std::mem::take(router).route(route.path, how);
    }
    (keyed, open)
}

/// Refuses whoever may do less than the table says, before anything of the request is read.
async fn at_least(needed: Role, request: Request, next: Next) -> Response {
    let has = request.extensions().get::<Caller>().map(|caller| caller.who.role);
    if has.is_some_and(|has| has >= needed) {
        return next.run(request).await;
    }
    let (may, needed) = (has.map_or("not ask", Role::word), needed.word());
    let help = format!("your key may only {may}, and this needs {needed}: ask for a key that may {needed}");
    Refused::new(StatusCode::FORBIDDEN, "forbidden", help).into_response()
}
