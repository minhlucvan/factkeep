//! A name that is not there: the refusal says which one, of what kind, and what is near.

use axum::body::Body;
use axum::http::StatusCode;
use factkeep_app::near;
use factkeep_team::shapes::NO_ADDRESS;
use serde::de::DeserializeOwned;
use serde_json::json;

use crate::body;
use crate::refused::Refused;

/// The most letters of a name that are said again. It can be a text of many megabytes.
const LONGEST: usize = 200;

/// `known` must be only what the asker may see. `help` says where to look, if nothing is near.
pub(crate) fn unknown<'a>(
    status: StatusCode,
    kind: &str,
    name: &str,
    known: impl IntoIterator<Item = &'a str>,
    help: &str,
) -> Refused {
    let name = start_of(name);
    refusal(status, kind, &name, known, &format!("there is no {kind} `{name}`"), help)
}

/// A page is asked for by an address that none can have.
pub(crate) fn no_address<'a>(name: &str, known: impl IntoIterator<Item = &'a str>) -> Refused {
    let name = start_of(name);
    let rule = "one has parts with `/` between them, of a-z, 0-9, `.`, `_` and `-`, and each begins with a letter or digit";
    let what = format!("{NO_ADDRESS}{name}`, because {rule}");
    refusal(StatusCode::NOT_FOUND, "page", &name, known, &what, "look for its name in the list of pages")
}

fn start_of(name: &str) -> String {
    let start: String = name.chars().take(LONGEST).collect();
    if start.len() < name.len() { format!("{start}…") } else { start }
}

fn refusal<'a>(
    status: StatusCode,
    kind: &str,
    name: &str,
    known: impl IntoIterator<Item = &'a str>,
    what: &str,
    help: &str,
) -> Refused {
    let near = near(name, known);
    let words: Vec<String> = near.iter().map(|one| format!("`{one}`")).collect();
    let message = match &words[..] {
        [] => format!("{what}, and nothing here has a name like it: {help}"),
        [one] => format!("{what}: did you mean {one}?"),
        [first @ .., last] => {
            format!("{what}: did you mean {} or {last}?", first.join(", "))
        }
    };
    let more = json!({"kind": kind, "name": name, "nearest": near});
    Refused::with(status, "unknown_name", &message, more)
}

/// Reads the content of a request, as [`body::json`] does.
pub(crate) async fn content<T: DeserializeOwned>(body: Body) -> Result<T, Refused> {
    let bytes = body::whole(body, body::MOST_JSON).await?;
    let bytes = if bytes.is_empty() { b"{}".as_slice() } else { &bytes };
    serde_json::from_slice(bytes).map_err(|error| misread("the request is not right", &error.to_string()))
}

/// Why something could not be read. A field or a choice that its type does not have is an unknown name.
pub(crate) fn misread(what: &str, said: &str) -> Refused {
    if let Some((page, _)) = said.strip_prefix(NO_ADDRESS).and_then(|rest| rest.rsplit_once('`')) {
        return no_address(page, []).seeking(page);
    }
    let Some((kind, name, known)) = unknown_in(said) else {
        return Refused::invalid(format!("{what}: {said}"));
    };
    let help = if known.is_empty() {
        "leave it out, because nothing can be said here".to_owned()
    } else {
        format!("there is `{}`", known.join("`, `"))
    };
    unknown(StatusCode::BAD_REQUEST, kind, name, known, &help)
}

/// The kind, the name and the right names in the words of `serde`, which has no other way to say them. The sender chose
/// the name, and it can look like these words. The right names come from our types and never do, so the last place
/// counts.
fn unknown_in(said: &str) -> Option<(&'static str, &str, Vec<&str>)> {
    let field = said.strip_prefix("unknown field `").map(|rest| ("field", rest));
    let (kind, rest) = field.or_else(|| Some(("choice", said.strip_prefix("unknown variant `")?)))?;
    let some = rest.rfind("`, expected ").map(|at| (at, at + 1));
    let none = rest.rfind("`, there are no ").map(|at| (at, rest.len()));
    let (end, from) = some.max(none)?;
    Some((kind, &rest[..end], rest[from..].split('`').skip(1).step_by(2).collect()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_of_serde_are_understood() {
        for (said, wanted) in [
            ("unknown field `a`, expected `b` at line 1 column 3", Some(("field", "a", vec!["b"]))),
            ("unknown field `a`, expected `b` or `c`", Some(("field", "a", vec!["b", "c"]))),
            (
                "unknown variant `a`, expected one of `b`, `c`, `d`",
                Some(("choice", "a", vec!["b", "c", "d"])),
            ),
            ("unknown field `a`, there are no fields at line 1 column 3", Some(("field", "a", vec![]))),
            ("unknown field `x`, expected `y`, expected `b`", Some(("field", "x`, expected `y", vec!["b"]))),
            ("missing field `a`", None),
        ] {
            assert_eq!(unknown_in(said), wanted, "{said}");
        }
    }
}
