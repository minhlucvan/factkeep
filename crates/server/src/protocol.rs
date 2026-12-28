//! Whether a program and this server speak the same way. This is looked at before anything else, so that a program that
//! does not fit changes nothing.

use std::ops::RangeInclusive;

use axum::extract::Request;
use axum::http::{HeaderName, HeaderValue, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use factkeep_contract::wire::PROTOCOL;
use serde_json::json;

use crate::refused::Refused;

const NUMBER: HeaderName = HeaderName::from_static(factkeep_contract::wire::PROTOCOL_HEADER);

/// The protocols that this server speaks. Nothing is released, so there is no older one to go on with.
const SPOKEN: RangeInclusive<u32> = PROTOCOL..=PROTOCOL;

/// Refuses a program that was made for a protocol that is not spoken here, and says in each answer which one is.
pub(crate) async fn each(request: Request, next: Next) -> Response {
    let said = request.headers().get(&NUMBER).map(HeaderValue::as_bytes);
    let mut response = match fits(said, &SPOKEN) {
        Ok(()) => next.run(request).await,
        Err(refused) => refused.into_response(),
    };
    response.headers_mut().insert(NUMBER, HeaderValue::from(*SPOKEN.end()));
    response
}

/// One that says no number is served like the newest.
fn fits(said: Option<&[u8]>, spoken: &RangeInclusive<u32>) -> Result<(), Refused> {
    let Some(said) = said else { return Ok(()) };
    let Some(number) = std::str::from_utf8(said).ok().and_then(|text| text.parse::<u32>().ok()) else {
        return Err(Refused::invalid(format!(
            "`X-Factkeep-Protocol` must be the number of a protocol, such as {}: send that, or leave it out",
            spoken.end()
        )));
    };
    if spoken.contains(&number) {
        return Ok(());
    }
    let known: Vec<u32> = spoken.clone().collect();
    let names = known.iter().map(u32::to_string).collect::<Vec<_>>().join(" and ");
    let (code, next) = if number < *spoken.start() {
        ("old_client", "update your program")
    } else {
        ("old_server", "the server is older, and the person who runs it can update it")
    };
    let message = format!(
        "your program was made for protocol {number}, and this server speaks {names}. Nothing was done: {next}"
    );
    Err(Refused::with(StatusCode::BAD_REQUEST, code, &message, json!({"protocols": known})))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

    use super::*;

    /// Scenario: one-interface: An old program comes
    /// Scenario: one-interface: The server is older than the program
    #[test]
    fn a_server_speaks_two_and_three() {
        let ask = |number: &str| fits(Some(number.as_bytes()), &(2..=3)).map_err(|refused| refused.json());
        assert_eq!((ask("2"), ask("3")), (Ok(()), Ok(())));
        assert!(fits(None, &(2..=3)).is_ok());
        let old = ask("1").unwrap_err();
        for part in ["old_client", "2 and 3", "update your program", "[2,3]"] {
            assert!(old.contains(part), "{part} is not in {old}");
        }
        let new = ask("4").unwrap_err();
        for part in ["old_server", "the server is older", "the person who runs it"] {
            assert!(new.contains(part), "{part} is not in {new}");
        }
        for wrong in ["", "x", "-1", "2.0"] {
            assert!(ask(wrong).unwrap_err().contains("\"invalid\""));
        }
    }
}
