//! The mark of an answer, so that a read that brings nothing new is short.
//!
//! It is made from the whole answer, and not from the version of a page: a yes, a comment or a new title of another page
//! changes the answer and not that version. The answer is made each time, and so is the look at the right to read.

use axum::body::{Body, to_bytes};
use axum::extract::Request;
use axum::http::header::{CONTENT_LENGTH, CONTENT_TYPE, ETAG, IF_NONE_MATCH};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use factkeep_team::files::Hash;

use crate::refused::Refused;

/// Puts the mark on an answer, or leaves its content out if whoever asks has it already.
pub(crate) async fn each(request: Request, next: Next) -> Response {
    let known = request.headers().clone();
    let (mut parts, body) = next.run(request).await.into_parts();
    if parts.status != StatusCode::OK {
        return Response::from_parts(parts, body);
    }
    // The answer is in memory already, and what may be large has limits of its own.
    let Ok(bytes) = to_bytes(body, usize::MAX).await else {
        return Refused::broken("an answer ended too early").into_response();
    };
    let mark = format!("\"{}\"", Hash::of(&bytes));
    let has_it = has(&known, &mark);
    let Ok(value) = HeaderValue::try_from(mark) else {
        return Refused::broken("a mark could not be written").into_response();
    };
    parts.headers.insert(ETAG, value);
    if has_it {
        parts.status = StatusCode::NOT_MODIFIED;
        parts.headers.remove(CONTENT_TYPE);
        parts.headers.remove(CONTENT_LENGTH);
        return Response::from_parts(parts, Body::empty());
    }
    Response::from_parts(parts, bytes.into())
}

fn has(headers: &HeaderMap, mark: &str) -> bool {
    let given = headers.get_all(IF_NONE_MATCH).iter().filter_map(|value| value.to_str().ok());
    let mut given = given.flat_map(|value| value.split(',')).map(str::trim);
    // A proxy that packs an answer puts `W/` before its mark.
    given.any(|one| one == "*" || one.strip_prefix("W/").unwrap_or(one) == mark)
}
