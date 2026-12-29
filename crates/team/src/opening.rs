//! Reading a document in parts: first its card, then what somebody asks for.

use factkeep_app::{DocumentError, document_card, document_part};
use factkeep_contract::{Artifact, At, Key, Record, Store};

use crate::Error;
use crate::asking::is_agent;
use crate::shapes::{DocumentRead, PartLine, ReadDocument, Role, Who};
use crate::team::Team;

impl<S: Store> Team<S> {
    /// The card of a document, or one part of it. Needs `read`. It opens files of Office, one at a time, so call it where
    /// a thread may wait.
    pub async fn read_document(&self, who: &Who, ask: &ReadDocument) -> Result<DocumentRead, Error> {
        self.may(who, Role::Read, "reading a document")?;
        let ReadDocument { key, file, part, .. } = ask;
        let record = self.document(who, ask).await?;
        let artifact = match Artifact::read(&record.fact) {
            Some(Ok(artifact)) => artifact,
            Some(Err(problem)) => return Err(Error::Invalid(format!("`{key}`: {problem}"))),
            None => {
                return Err(Error::Invalid(format!(
                    "`{key}` is a fact and no document, so it has no parts: read it with `factkeep get {key}`"
                )));
            }
        };
        let mut read = DocumentRead {
            key: record.key,
            version: record.version,
            title: artifact.title.clone(),
            file: file.clone(),
            what: None,
            parts: Vec::new(),
            more: 0,
            part: None,
            text: None,
            rest: Vec::new(),
            notes: Vec::new(),
        };
        let mut bring = |bytes: &_| self.bring(bytes);
        let refused = |refusal: DocumentError| {
            if refusal.is_busy() {
                Error::Later(refusal.to_string())
            } else {
                Error::Invalid(format!("`{key}`: {refusal}"))
            }
        };
        if let Some(part) = part {
            let found = document_part(&artifact, file.as_deref(), part, &mut bring).map_err(refused)?;
            read.part = Some(found.part);
            read.text = Some(found.text);
            read.rest = found.rest;
            read.notes = found.note.into_iter().collect();
        } else {
            let card = document_card(&artifact, file.as_deref(), &mut bring).map_err(refused)?;
            read.what = Some(card.what);
            read.parts = card
                .parts
                .into_iter()
                .map(|line| PartLine { file: line.file, part: line.part, says: line.says })
                .collect();
            read.more = card.more;
            read.notes = card.notes;
        }
        Ok(read)
    }

    /// The tasks that an agent has to name with its work. If it does not say which copy it is, those of all copies. A
    /// person may work beside their tasks.
    pub async fn has_to_name(&self, who: &Who) -> Result<Vec<Key>, Error> {
        self.may(who, Role::Read, "looking at your tasks")?;
        if !is_agent(who) {
            return Ok(Vec::new());
        }
        self.refresh().await?;
        Ok(self.index().grips(who, self.now()).into_iter().map(|grip| grip.task).collect())
    }

    /// The version that is asked for. Whoever may not read the page hears the same as if it were not there.
    async fn document(&self, who: &Who, ask: &ReadDocument) -> Result<Record, Error> {
        let missing = || Error::NotFound(ask.key.clone());
        let keys = std::slice::from_ref(&ask.key);
        let newest = self.store().get_many(keys, At::Latest).await?.pop().flatten();
        let newest = newest
            .filter(|record| record.id.as_ref().is_some_and(|page| self.reads_page(who, page)))
            .ok_or_else(missing)?;
        let Some(version) = ask.version.filter(|version| *version != newest.version) else {
            return Ok(newest);
        };
        let versions = self.store().history(keys, At::Latest).await?.pop().unwrap_or_default();
        let wanted = versions.into_iter().find(|record| record.version == version);
        wanted.ok_or_else(|| {
            Error::Invalid(format!(
                "`{}` has no version {}: its newest is {}",
                ask.key, version.0, newest.version.0
            ))
        })
    }
}
