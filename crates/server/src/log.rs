//! One line for each request: when, what route, what came of it, how long it took and whose key it was.
//!
//! It names the route as it is written in the code, never the address that was asked for: that can hold anything.

use std::sync::Arc;
use std::time::Instant;

use axum::extract::{MatchedPath, Request, State};
use axum::http::HeaderValue;
use axum::http::header::{CONTENT_SECURITY_POLICY, HeaderName, REFERRER_POLICY, X_CONTENT_TYPE_OPTIONS};
use axum::middleware::Next;
use axum::response::Response;
use factkeep_contract::Clock;

use crate::Server;
use crate::caller::LogName;

/// What a page of this server may load and do, unless it says something stricter.
const POLICY: &str =
    "default-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'";

struct Line {
    clock: Clock,
    started: Instant,
    method: &'static str,
    route: String,
    /// Stays empty if the client left before it had an answer.
    came: Option<(u16, String)>,
}

impl Drop for Line {
    fn drop(&mut self) {
        let (status, who) = self.came.take().unwrap_or((499, "-".into()));
        let took = self.started.elapsed().as_millis();
        eprintln!("{} {} {} {status} {took}ms {who}", (self.clock)(), self.method, self.route);
    }
}

pub(crate) async fn each(State(server): State<Arc<Server>>, request: Request, next: Next) -> Response {
    let route = request.extensions().get::<MatchedPath>().map_or("page", MatchedPath::as_str).to_owned();
    // A client can make up a method, and write anything into it.
    let known = ["GET", "HEAD", "POST", "PUT", "DELETE", "OPTIONS", "PATCH"];
    let method = known.into_iter().find(|name| *name == request.method().as_str()).unwrap_or("OTHER");
    let mut line = Line { clock: server.clock().clone(), started: Instant::now(), method, route, came: None };
    let mut response = next.run(request).await;
    let who = response.extensions().get::<LogName>().map(|LogName(space, name)| format!("{space} {name}"));
    line.came = Some((response.status().as_u16(), who.unwrap_or_else(|| "-".into())));

    let headers = response.headers_mut();
    let mut set = |name: HeaderName, value: &'static str| {
        headers.entry(name).or_insert(HeaderValue::from_static(value));
    };
    set(X_CONTENT_TYPE_OPTIONS, "nosniff");
    // With `no-referrer`, a browser would also leave out the origin of a form.
    set(REFERRER_POLICY, "same-origin");
    set(HeaderName::from_static("cache-control"), "no-store");
    set(CONTENT_SECURITY_POLICY, POLICY);
    response
}
