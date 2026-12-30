//! Work that follows a page: people write how it is done, the steps are read from their words, and a person says yes to
//! exactly these steps.

mod describing;
mod doing;
mod reading;
mod returning;
mod signing;
mod starting;
mod telling;

pub(crate) use reading::words;
pub(crate) use signing::{drafts_under, stand};
pub(crate) use starting::{MOST_ALIKE, name_for};

use factkeep_contract::{Key, Steps};

/// What to tell someone who writes steps by hand, if this key is a place for them.
pub(crate) fn not_by_hand(key: &Key) -> Option<String> {
    Steps::page(key)?;
    Some(format!(
        "`{key}` holds the steps of a page, and nobody writes them: change the words, and read them from the page"
    ))
}
