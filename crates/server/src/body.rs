//! Reading what a client sends, with limits for its size and for how slow it may be.

use std::pin::Pin;
use std::time::Duration;

use axum::body::{Body, Bytes, HttpBody};
use axum::http::StatusCode;
use serde::de::DeserializeOwned;
use tokio::time::Instant;

use crate::refused::Refused;

/// The most that a request with JSON may hold.
pub(crate) const MOST_JSON: usize = 8 * 1024 * 1024;
/// A client may take this long, and a second more for each [`SLOWEST`] bytes.
const PATIENCE: Duration = Duration::from_secs(20);
const SLOWEST: u64 = 16 * 1024;

/// Reads a body piece by piece.
pub(crate) struct Coming {
    body: Body,
    started: Instant,
    so_far: u64,
    most: u64,
}

impl Coming {
    pub(crate) fn new(body: Body, most: u64) -> Result<Self, Refused> {
        // Refused at once, if the client says the size.
        if body.size_hint().lower() > most {
            return Err(too_large(most));
        }
        Ok(Self { body, started: Instant::now(), so_far: 0, most })
    }

    /// The next piece, or `None` at the end.
    pub(crate) async fn next(&mut self) -> Result<Option<Bytes>, Refused> {
        loop {
            let deadline = self.started + PATIENCE + Duration::from_secs(self.so_far / SLOWEST);
            let frame = std::future::poll_fn(|cx| Pin::new(&mut self.body).poll_frame(cx));
            let frame = tokio::time::timeout_at(deadline, frame).await.map_err(|_| {
                Refused::new(
                    StatusCode::REQUEST_TIMEOUT,
                    "slow",
                    "the request came too slowly: send it again",
                )
            })?;
            let Some(frame) = frame else { return Ok(None) };
            let frame =
                frame.map_err(|_| Refused::invalid("the request stopped too early: send it again"))?;
            // Anything else is a trailer, which says nothing to us.
            let Ok(data) = frame.into_data() else { continue };
            self.so_far += data.len() as u64;
            if self.so_far > self.most {
                return Err(too_large(self.most));
            }
            return Ok(Some(data));
        }
    }
}

fn too_large(most: u64) -> Refused {
    let most = most / (1024 * 1024);
    Refused::new(
        StatusCode::PAYLOAD_TOO_LARGE,
        "too_large",
        format!("this is more than {most} MB: send less"),
    )
}

/// Reads a whole body of JSON as bytes.
pub(crate) async fn whole(body: Body) -> Result<Vec<u8>, Refused> {
    let mut coming = Coming::new(body, MOST_JSON as u64)?;
    let mut all = Vec::new();
    while let Some(piece) = coming.next().await? {
        all.extend_from_slice(&piece);
    }
    Ok(all)
}

/// Reads a body as JSON. An empty one counts as `{}`.
pub(crate) async fn json<T: DeserializeOwned>(body: Body) -> Result<T, Refused> {
    let bytes = whole(body).await?;
    let bytes = if bytes.is_empty() { b"{}".as_slice() } else { &bytes };
    serde_json::from_slice(bytes)
        .map_err(|error| Refused::invalid(format!("the request is not right: {error}")))
}
