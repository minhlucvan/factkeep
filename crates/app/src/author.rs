use factkeep_contract::{Author, MAX_NAME};

use crate::Error;

/// What Factkeep reads, and then what an agent's own program sets.
const NAMES: [(&str, Option<&str>); 4] = [
    ("FACTKEEP_AGENT", Some("AI_AGENT")),
    ("FACTKEEP_MODEL", None),
    ("FACTKEEP_SESSION", Some("CLAUDE_CODE_SESSION_ID")),
    ("FACTKEEP_PERSON", None),
];

/// Names the author from environment variables, which `variable` reads.
///
/// A name that was given to Factkeep must be usable. One that another program set is left out if it is not.
pub fn author_from(variable: impl Fn(&str) -> Option<String>) -> Result<Author, Error> {
    let mut names = NAMES.iter().map(|(ours, theirs)| {
        let given = variable(ours).filter(|name| !name.is_empty());
        if given.as_deref().is_some_and(|name| !Author::fits(name)) {
            return Err(Error::Invalid(format!(
                "{ours} cannot be used as a name: give 1 to {MAX_NAME} characters, with no line break and no \
                 space at the ends"
            )));
        }
        Ok(given.or_else(|| theirs.and_then(&variable).filter(|name| Author::fits(name))))
    });
    let mut next = || names.next().unwrap_or(Ok(None));
    Ok(Author { agent: next()?, model: next()?, session: next()?, person: next()? })
}
