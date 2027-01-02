//! The page behind the Today of a person, as the app opens and changes it.
//!
//! Only five things ask here: to open it, to save it, its look, its properties and the star beside it. Every other route
//! behaves as if nothing stood there, for everybody.

use axum::http::StatusCode;
use factkeep_contract::{Artifact, Body, Key, Version};

use crate::caller::Caller;
use crate::collection::newest;
use crate::editor::{field_text, gone, is_page};
use crate::refused::Refused;

/// Whether this is the Today of whoever asks, with their own key. A program on their computer has their name, and is not
/// them.
pub(crate) fn own_today(caller: &Caller, key: &Key) -> bool {
    caller.key.is_own() && factkeep_team::own_today(&caller.who, key)
}

/// Refuses what is no page that this caller may change here.
pub(crate) fn may_change(caller: &Caller, key: &Key) -> Result<(), Refused> {
    if own_today(caller, key) { Ok(()) } else { is_page(key) }
}

/// What stands on a page now, and which version that is. The own Today begins without one, and with nothing on it.
pub(crate) fn stands_now(caller: &Caller, key: &Key) -> Result<(Option<Version>, Artifact, String), Refused> {
    if let Some(record) = newest(caller, key)? {
        let (artifact, text) = field_text(&record)?;
        return Ok((Some(record.version), artifact, text));
    }
    if own_today(caller, key) { Ok((None, begun(), String::new())) } else { Err(gone(key)) }
}

/// The page before anybody changed it.
pub(crate) fn begun() -> Artifact {
    let (title, body) = ("Today".into(), Body::Markdown(String::new()));
    Artifact { title, body, cites: Vec::new(), from_file: None, trashed: false, asks: None }
}

/// Nothing is stored before the first change.
pub(crate) fn not_begun() -> Refused {
    let help = "nothing stands on your Today yet: the first thing that you change there begins it";
    Refused::new(StatusCode::NOT_FOUND, "not_found", help)
}
