//! The page behind the Today of a person. It is the one place below `sys` that a person writes with their own words.
//!
//! Every other way of writing refuses it, so whatever forgets to ask here changes nothing.

use factkeep_contract::{Artifact, Body, Expected, Fact, Key, Kind, Status, Store, Version, Write, today_of};

use crate::Error;
use crate::asking::is_agent;
use crate::shapes::{Role, Who};
use crate::team::Team;

/// Whether this key is the page behind the Today of whoever asks. A server that knows more about their key, such as that it
/// is the login of a program, asks for that too.
pub fn own_today(who: &Who, key: &Key) -> bool {
    !is_agent(who) && today_of(&who.name).as_ref() == Some(key)
}

impl<S: Store> Team<S> {
    /// Writes the page behind the Today of whoever asks. `None` means that someone was faster, such as they in another
    /// window. It is never proposed to anybody, and needs no yes.
    pub async fn write_today(
        &self,
        who: &Who,
        saw: Option<Version>,
        artifact: &Artifact,
    ) -> Result<Option<Version>, Error> {
        // An agent never gets more than `work`, and here it gets nothing.
        let Some(key) = today_of(&who.name) else {
            return Err(Error::Forbidden { what: "having a Today", needs: Role::Work, has: Role::Read });
        };
        self.may_work(who, "changing your Today").await?;
        if artifact.trashed || !matches!(artifact.body, Body::Markdown(_)) {
            return Err(Error::Invalid(format!("`{key}` is a page of text, and it is never in the trash")));
        }
        let fact = Fact::new(artifact.to_value(), Kind::Asserted, Status::Proposed);
        let expected = vec![Expected { key: key.clone(), version: saw }];
        let done = self.commit(who, vec![Write::new(key, fact)], expected).await?;
        Ok(done.and_then(|done| done.versions.first().copied()))
    }
}
