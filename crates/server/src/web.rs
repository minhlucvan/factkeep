//! The web app. Everything that no other route takes comes here.
//!
//! The page may use every `/v1` route with its cookie. `fetch` sends the origin by itself.

use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::header::{CONTENT_TYPE, LOCATION};
use axum::http::request::Parts;
use axum::http::{HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};

use crate::Server;
use crate::caller::{Caller, find};
use crate::page::ask_for_key;
use crate::refused::Refused;

/// Answers the browser of someone who is signed in, and asks everyone else for their key.
pub(crate) async fn handle(State(server): State<Arc<Server>>, request: Request) -> Response {
    let (request, _body) = request.into_parts();
    let reads = matches!(request.method, Method::GET | Method::HEAD);
    match find(&server, &request).await {
        Ok(caller) => {
            let mut response = app(&caller, &request).unwrap_or_else(IntoResponse::into_response);
            response.extensions_mut().insert(caller.log_name());
            response
        }
        Err(_) if reads && request.uri.path() == "/" => ask_for_key(false),
        Err(_) if reads => {
            (StatusCode::SEE_OTHER, [(LOCATION, HeaderValue::from_static("/"))]).into_response()
        }
        Err(refused) => refused.into_response(),
    }
}

/// Stands here until the app is built: it shows only that signing in worked.
fn app(caller: &Caller, request: &Parts) -> Result<Response, Refused> {
    if request.uri.path() != "/" || request.method != Method::GET {
        return Err(Refused::not_found("there is no such page: go to /"));
    }
    // A workspace, a name and a role have only letters, digits and a few signs, none of which mean anything in HTML.
    let (name, space) = (&caller.key.name, &caller.key.workspace);
    let page = format!(
        "<!doctype html><html lang=\"en\"><meta charset=\"utf-8\"><title>Factkeep</title>\
         <h1>{space}</h1><p>You are signed in as {name}.</p>\
         <form method=\"post\" action=\"/sign-out\"><button>Sign out</button></form></html>"
    );
    Ok(([(CONTENT_TYPE, HeaderValue::from_static("text/html; charset=utf-8"))], page).into_response())
}
