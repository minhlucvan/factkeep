//! One provider call: the path below its base URL, the header that carries its key, and what a status means for a route.

use std::time::Duration;

use factkeep_store_remote::{Forward, ForwardOptions, Lost, Passed, is_public};

use crate::access::{Attempt, Door};

/// How long a provider may take before its answer begins. One that is still thinking after this counts as one that
/// failed, so that the route can try the next model. The silence while a stream goes on stays as it was.
pub(crate) const ANSWER: Duration = Duration::from_secs(120);

/// The path below a provider's base URL for each door.
pub(crate) fn path(door: Door) -> &'static str {
    match door {
        Door::Anthropic => "/v1/messages",
        Door::OpenAi => "/chat/completions",
    }
}

/// The headers that carry the provider's key, by the protocol that the provider speaks.
fn adds(attempt: &Attempt) -> Vec<(&'static str, String)> {
    match attempt.protocol {
        Door::Anthropic => vec![("x-api-key", attempt.key.clone())],
        Door::OpenAi => vec![("authorization", format!("Bearer {}", attempt.key))],
    }
}

/// Whether an answer is a stream of server-sent events.
pub(crate) fn is_stream(content_type: &str) -> bool {
    content_type.trim().to_ascii_lowercase().starts_with("text/event-stream")
}

/// What a status of a provider means for the attempts after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// The answer began: it goes to the client, and no other model is tried.
    Begin,
    /// The model failed, timed out, was rate-limited or ran out: try the next one.
    Next,
    /// The call itself was wrong: tell the one who asked, and try no other model.
    Client,
}

/// The statuses that try the next model: key or money, timeout, conflict, rate limit, and every failure of the provider.
/// A call that is wrong (400, 413, 422, and any other 4xx) is the caller's to fix and does not move to another model.
pub(crate) fn outcome(status: u16) -> Outcome {
    match status {
        200..=299 => Outcome::Begin,
        401 | 402 | 403 | 408 | 409 | 425 | 429 | 500..=599 => Outcome::Next,
        _ => Outcome::Client,
    }
}

/// Passes one call on to a provider, with its key. The error never names the key.
pub(crate) fn call(
    attempt: &Attempt,
    door: Door,
    keeps: &[(&str, &str)],
    body: &[u8],
) -> Result<Passed, Lost> {
    call_within(attempt, door, keeps, body, ANSWER)
}

/// The same, with its own wait for the answer to begin, for tests of a timeout.
pub(crate) fn call_within(
    attempt: &Attempt,
    door: Door,
    keeps: &[(&str, &str)],
    body: &[u8],
    answer: Duration,
) -> Result<Passed, Lost> {
    // A provider that a person named on this computer may be a loopback stand-in. Every other address must be public.
    let options = ForwardOptions { answer: Some(answer), local: true, ..ForwardOptions::default() };
    let forward = Forward::with_options(&attempt.base_url, is_public, adds(attempt), options)
        .map_err(|why| Lost { words: why, went_out: false })?;
    forward.pass("POST", path(door), keeps, Some(body))
}
