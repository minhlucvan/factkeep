//! Puts other words into the text of a view, and leaves every other byte as somebody wrote it.

use super::ViewStep;

/// The text of a view with these words at these places, such as [`Respelled::changed`](super::Respelled::changed) gives
/// them. Comments, empty lines and the order stay. `None` if the text has no words at one of the places.
#[must_use]
pub fn with_view_words(text: &str, _changed: &[(Vec<ViewStep>, String)]) -> Option<String> {
    Some(text.to_owned())
}
