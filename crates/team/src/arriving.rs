//! A document of which only the file is still on its way: first its name and size come, and its bytes later.

use factkeep_contract::{
    Artifact, At, Body, Bytes, Fact, File, Input, Key, Kind, State, Status, Store, StoreError, Task,
    path_problem,
};
use serde_json::Value;

use crate::Error;
use crate::artifact::{can_be_readable, media, readable};
use crate::claiming::is_mine;
use crate::files::{Files, Unnamed};
use crate::shapes::{Held, Made, Push, Pushed, Who};
use crate::team::Team;

/// Why the bytes of a document were not taken in. Nothing was written.
#[derive(Debug, thiserror::Error)]
pub enum NotTaken {
    /// The look for keys and passwords refused it.
    #[error("{0}")]
    Looked(Error),
    /// It was announced without a task, and its agent holds one now. The page would be lost for that task.
    #[error("you hold a task now: announce the file again with the `held` of that task")]
    NamesNoTask,
    /// Everything else for which a push is refused.
    #[error(transparent)]
    Refused(#[from] Error),
}

/// A document whose file is not here yet. The bytes take the place of an empty file.
pub fn announced(title: &str, name: &str) -> Result<Value, String> {
    if name.trim().is_empty() || name.contains('/') {
        return Err(
            "`file.name` must be the name of one file, without its folder, such as \"offer.pdf\"".into()
        );
    }
    // A quote or a colon is fine here, because no folder on a disk is made of it.
    let plain = name.replace(['"', ':', '*', '?', '<', '>', '|'], "_");
    if let Some(problem) = path_problem([plain.as_str()]) {
        return Err(format!("`file.name`: {problem}"));
    }
    let bytes = Bytes::Base64(String::new());
    Ok(document(
        title.to_owned(),
        Body::File(File { name: name.to_owned(), media: media(name).into(), bytes }),
    ))
}

fn document(title: String, body: Body) -> Value {
    Artifact { title, body, cites: Vec::new(), from_file: None, trashed: false, asks: None }.to_value()
}

impl<S: Store> Team<S> {
    /// Makes every check of a push with an [`announced`] document that needs no bytes, and writes nothing. It gives the
    /// push to try again with the bytes: each source has the version of now, because the author worked from that one.
    pub async fn announce(&self, who: &Who, push: &Push) -> Result<Push, Error> {
        self.may_work(who, "sending a file").await?;
        let mut push = self.led_on(push).await?;
        self.pin(&mut push).await?;
        // This looks at the title and the name.
        self.look_into(&push, None).await?;
        push.dry_run = true;
        let tried = self.push(who, &push).await;
        push.dry_run = false;
        match tried {
            Ok(_) => Ok(push),
            Err(refused) => Err(self.told(who, refused).await),
        }
    }

    /// [`Team::push_told`] for the push that [`Team::announce`] gave, now that all bytes of its file are here.
    ///
    /// Everything is tried while the file has no name. Whatever refuses it then leaves nothing behind.
    pub async fn push_unnamed(
        &self,
        who: &Who,
        push: &Push,
        file: Unnamed,
        files: &Files,
    ) -> Result<Pushed, NotTaken> {
        self.may_work(who, "sending a file").await?;
        let mut push = push.clone();
        if let Some(held) = &mut push.held {
            self.follow_claim(who, held).await?;
        } else if !self.has_to_name(who).await?.is_empty() {
            return Err(NotTaken::NamesNoTask);
        }
        for made in &mut push.artifacts {
            made.artifact = with_bytes(made, &file)?;
        }
        let unseen = self.look_into(&push, Some(&file)).await.map_err(|refused| match refused {
            Error::Invalid(_) => NotTaken::Looked(refused),
            other => NotTaken::Refused(other),
        })?;
        push.dry_run = true;
        self.push_over(who, &push, None, Some(&file)).await?;
        push.dry_run = false;
        // A small text became a page, and then no file is kept.
        if push.artifacts.iter().any(|made| names_a_file(&made.artifact)) {
            files.name(file).map_err(|error| StoreError::Backend(error.to_string())).map_err(Error::from)?;
        }
        // The look was at these very bytes, and at the version that this push must still find.
        Ok(Pushed { unseen, ..self.push(who, &push).await? })
    }

    /// Gives a claim its number of now, because each push of its holder counts it up. It must have been theirs all the time
    /// since: whoever gave it back and claimed it again works on something new.
    async fn follow_claim(&self, who: &Who, held: &mut Held) -> Result<(), Error> {
        let all = self.store().history(std::slice::from_ref(&held.task), At::Latest).await?.pop();
        let since = held.claim;
        for record in all.unwrap_or_default().iter().filter(|record| record.version >= since) {
            let task = Task::read(&record.fact);
            if !task.is_some_and(|task| matches!(&task.state, State::Claimed(claim) if is_mine(claim, who))) {
                return Err(Error::Lost { task: held.task.clone(), why: "it was given back since".into() });
            }
            held.claim = record.version;
        }
        Ok(())
    }

    /// Says of each source without a version which one it has now.
    async fn pin(&self, push: &mut Push) -> Result<(), Error> {
        let open = |input: &&mut Input| input.version.is_none();
        let mut open: Vec<&mut Input> = push.rests_on.values_mut().flatten().filter(open).collect();
        let keys: Vec<Key> = open.iter().map(|input| input.key.clone()).collect();
        let there = self.store().get_many(&keys, At::Latest).await?;
        for (input, record) in open.iter_mut().zip(there) {
            // The push itself refuses one that is not there.
            input.version = record.map(|record| record.version);
        }
        Ok(())
    }
}

fn read(value: &Value) -> Option<Artifact> {
    Artifact::read(&Fact::new(value.clone(), Kind::Asserted, Status::Proposed))?.ok()
}

fn names_a_file(value: &Value) -> bool {
    read(value).is_some_and(|document| !document.files().is_empty())
}

/// The announced document with its file, as `factkeep artifact put` makes it: a small text is a page.
fn with_bytes(made: &Made, file: &Unnamed) -> Result<Value, Error> {
    let Some(Artifact { title, body: Body::File(File { name, media, .. }), .. }) = read(&made.artifact)
    else {
        return Err(Error::Invalid(format!("`{}` was not announced as a file", made.key)));
    };
    let kept = file.kept();
    if can_be_readable(kept.size) {
        let bytes = file.whole().map_err(StoreError::Backend)?;
        if let Some(body) = readable(&name, &bytes) {
            return Ok(document(title, body));
        }
    }
    let bytes = Bytes::Outside { sha256: kept.sha256.to_string(), size: kept.size };
    Ok(document(title, Body::File(File { name, media, bytes })))
}
