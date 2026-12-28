//! Every way to say no, as JSON with a status.

use axum::body::Body;
use axum::http::header::{CONTENT_TYPE, RETRY_AFTER, WWW_AUTHENTICATE};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use factkeep_contract::wire::Refusal;
use factkeep_contract::{CommitId, StoreError};
use factkeep_review::OnlyPeople;
use factkeep_team::files::FilesError;
use serde::Serialize;
use serde_json::{Value, json};

use crate::index::Behind;

/// What a caller hears when this computer is at fault. The log has the rest.
const OUR_FAULT: &str = "the server could not do this: try again, and if it lasts, tell the person who runs it to look at its log";

/// A refusal on its way to the caller.
#[derive(Debug)]
pub struct Refused {
    status: StatusCode,
    body: Value,
    seeks: Option<String>,
}

impl Refused {
    /// A refusal with a word that does not change, and what to do.
    pub fn new(status: StatusCode, code: &str, message: impl Into<String>) -> Self {
        let message = message.into();
        Self { status, body: json!({"code": code, "message": message}), seeks: None }
    }

    /// A refusal that also says something for a program.
    pub(crate) fn with(status: StatusCode, code: &str, message: &str, mut more: Value) -> Self {
        more["code"] = code.into();
        more["message"] = message.into();
        Self { status, body: more, seeks: None }
    }

    /// The request makes no sense.
    pub fn invalid(message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, "invalid", message)
    }

    /// The same with a word of its own.
    pub(crate) fn invalid_as(code: &str, message: &str) -> Self {
        Self::new(StatusCode::BAD_REQUEST, code, message)
    }

    /// The same words whatever is wrong with the key, so that nobody learns which keys there were.
    pub(crate) fn no_key() -> Self {
        Self::new(
            StatusCode::UNAUTHORIZED,
            "no_key",
            "this needs a good key: send `Authorization: Bearer` and your key. If you did, it is wrong or has \
             ended: ask for a new one",
        )
    }

    /// The same words whether there is such a space or not.
    pub(crate) fn no_space() -> Self {
        Self::new(
            StatusCode::NOT_FOUND,
            "no_space",
            "you have no login for a space at this address: look for a wrong letter, or ask a person who looks after \
             it to let you in",
        )
    }

    /// Something that always needs a person, in the words of the list of these rules, and what to do now.
    pub(crate) fn only_people(rule: OnlyPeople, next: &str) -> Self {
        let message = format!("{} needs {}: {next}", rule.words(), rule.needs().words());
        Self::new(StatusCode::FORBIDDEN, "forbidden", message)
    }

    /// Whether it is the one with this word.
    pub(crate) fn is(&self, code: &str) -> bool {
        self.body["code"] == code
    }

    /// The same for a request that names a page by an address that none can have. Who asks is not known yet, and so
    /// neither is what may be named as near.
    pub(crate) fn seeking(self, page: &str) -> Self {
        Self { seeks: Some(page.to_owned()), ..self }
    }

    /// That address.
    pub(crate) fn seeks(&self) -> Option<&str> {
        self.seeks.as_deref()
    }

    pub(crate) fn busy(message: &str) -> Self {
        Self::new(StatusCode::TOO_MANY_REQUESTS, "busy", message)
    }

    pub(crate) fn not_found(message: impl Into<String>) -> Self {
        Self::new(StatusCode::NOT_FOUND, "not_found", message)
    }

    /// Something here is broken. The caller cannot repair it, and must not learn how this computer looks inside.
    pub(crate) fn broken(why: &str) -> Self {
        eprintln!("factkeep: {why}");
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, "storage", OUR_FAULT)
    }

    fn reported(code: &str, body: impl Serialize) -> Self {
        let body = json!(body);
        let status = match code {
            "forbidden" | "withdrawn" | "outside_scope" | "only_sees" | "out" => StatusCode::FORBIDDEN,
            "not_found" => StatusCode::NOT_FOUND,
            "conflict" | "exists" | "moved" | "lost" | "taken" | "not_ready" | "locked" | "place_taken"
            | "name_taken" | "words_gone" => StatusCode::CONFLICT,
            "busy" => StatusCode::SERVICE_UNAVAILABLE,
            "not_built" => StatusCode::NOT_IMPLEMENTED,
            "storage" | "address" | "project" => {
                return Self::broken(body["message"].as_str().unwrap_or_default());
            }
            _ => StatusCode::BAD_REQUEST,
        };
        Self { status, body, seeks: None }
    }

    pub(crate) fn long_answer() -> Self {
        let help = "the answer would be larger than 64 MB: ask for fewer facts at once";
        Self::new(StatusCode::PAYLOAD_TOO_LARGE, "too_large", help)
    }

    /// Says where an agent can read how to call this tool, if the form of its call was wrong.
    pub(crate) fn helped(mut self, tool: &str) -> Self {
        let help = self.body["code"].as_str().and_then(|code| factkeep_mcp::help(tool, code));
        if let Some(help) = help {
            self.body["hint"] = help.into();
        }
        self
    }

    /// The refusal as text, for an agent that calls a tool.
    pub(crate) fn json(&self) -> String {
        self.body.to_string()
    }
}

impl From<factkeep_app::Error> for Refused {
    fn from(error: factkeep_app::Error) -> Self {
        let report = error.report();
        Self::reported(report.code, &report)
    }
}

impl From<factkeep_review::Refusal> for Refused {
    fn from(factkeep_review::Refusal { status, problem }: factkeep_review::Refusal) -> Self {
        match status {
            404 => Self::not_found(problem),
            500.. => Self::broken(&problem),
            _ => Self::invalid(problem),
        }
    }
}

impl From<factkeep_team::Error> for Refused {
    fn from(error: factkeep_team::Error) -> Self {
        let report = error.report();
        Self::reported(report.code, &report)
    }
}

impl From<FilesError> for Refused {
    fn from(error: FilesError) -> Self {
        match error {
            FilesError::WrongBytes { .. } => Self::invalid(error.to_string()),
            FilesError::TooLarge { .. } => {
                Self::new(StatusCode::PAYLOAD_TOO_LARGE, "too_large", error.to_string())
            }
            FilesError::Reading(_) | FilesError::Writing(_) => Self::broken(&error.to_string()),
        }
    }
}

impl From<Behind> for Refused {
    fn from(Behind { upto, last, why }: Behind) -> Self {
        let message = if why.is_some() {
            "the lists of this space cannot be read now, but its pages can be opened and saved. The server tries again by \
             itself. If it lasts, tell the person who runs it to look at its log"
                .to_owned()
        } else {
            let done = upto.0.saturating_mul(100) / last.0.max(1);
            format!(
                "the lists of this space are being prepared, {done} % are done. Its pages can be opened and saved \
                 meanwhile: try again in a moment"
            )
        };
        Self::with(StatusCode::SERVICE_UNAVAILABLE, "behind", &message, json!({"upto": upto, "last": last}))
    }
}

impl From<StoreError> for Refused {
    fn from(error: StoreError) -> Self {
        if let StoreError::UnknownCommit(CommitId(commit)) = error {
            let message = format!(
                "there is no commit {commit} here. If you follow changes, this server was put back to an older \
                 state: start again from 0"
            );
            let refusal = Refusal {
                code: "unknown_commit".into(),
                message,
                current: None,
                store: Some(error),
                taken: None,
            };
            return Self { status: StatusCode::NOT_FOUND, body: json!(refusal), seeks: None };
        }
        let report = factkeep_app::Error::from(error.clone()).report();
        let store = match error {
            StoreError::Backend(_) => StoreError::Backend(OUR_FAULT.into()),
            other => other,
        };
        let mut refused = Self::reported(report.code, &report);
        let message = refused.body["message"].as_str().unwrap_or_default().to_owned();
        refused.body = json!(Refusal {
            code: report.code.into(),
            message,
            current: report.current,
            store: Some(store),
            taken: None
        });
        refused
    }
}

impl IntoResponse for Refused {
    fn into_response(self) -> Response {
        let mut response = Response::new(Body::from(self.body.to_string()));
        *response.status_mut() = self.status;
        let headers = response.headers_mut();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        if self.status == StatusCode::UNAUTHORIZED {
            headers.insert(WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
        }
        if matches!(self.status, StatusCode::TOO_MANY_REQUESTS | StatusCode::SERVICE_UNAVAILABLE) {
            headers.insert(RETRY_AFTER, HeaderValue::from_static("1"));
        }
        response
    }
}
