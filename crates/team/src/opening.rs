//! Reading a document in parts: first its card, then what somebody asks for.

use factkeep_app::{
    DocumentError, FileLine, LookAsk, document_card, document_part, look_at_file, words_of_files,
};
use factkeep_contract::{Artifact, At, Key, Record, Store, Version};

use crate::Error;
use crate::asking::is_agent;
use crate::shapes::{DocumentRead, FileLooked, LookAtFile, PartLine, ReadDocument, Role, Who};
use crate::team::Team;

impl<S: Store> Team<S> {
    /// The card of a document, or one part of it. Needs `read`. It opens files of Office, one at a time, so call it where
    /// a thread may wait.
    pub async fn read_document(&self, who: &Who, ask: &ReadDocument) -> Result<DocumentRead, Error> {
        self.may(who, Role::Read, "reading a document")?;
        let ReadDocument { key, file, part, .. } = ask;
        let record = self.document(who, key, ask.version).await?;
        let artifact = artifact(&record)?;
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
        let refused = |refusal: DocumentError| refused(key, &refusal);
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

    /// What a person sees of one file, and what changed since an older version. Needs `read`, for both versions. It opens
    /// files of Office, one at a time, so call it where a thread may wait.
    pub async fn look_at_file(&self, who: &Who, ask: &LookAtFile) -> Result<FileLooked, Error> {
        self.may(who, Role::Read, "looking at a file")?;
        let LookAtFile { key, version, since, file, sheet, from, at } = ask;
        let record = self.document(who, key, *version).await?;
        let now = artifact(&record)?;
        let old = match since {
            // One that is no document had no file.
            Some(since) => artifact(&self.document(who, key, Some(*since)).await?).ok(),
            None => None,
        };
        let part = LookAsk { file: file.as_deref(), sheet: sheet.as_deref(), from: *from, at: at.as_deref() };
        let file = look_at_file(&now, old.as_ref(), part, &mut |bytes| self.bring(bytes))
            .map_err(|refusal| refused(key, &refusal))?;
        Ok(FileLooked { version: record.version, since: *since, file })
    }

    /// The lines of all files of a document, for an index that asks for the right to read when somebody searches. An error
    /// means to try again later.
    pub fn words_of_files(&self, artifact: &Artifact) -> Result<Vec<FileLine>, DocumentError> {
        words_of_files(artifact, &mut |bytes| self.bring(bytes))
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
    async fn document(&self, who: &Who, key: &Key, version: Option<Version>) -> Result<Record, Error> {
        let missing = || Error::NotFound(key.clone());
        let keys = std::slice::from_ref(key);
        let newest = self.store().get_many(keys, At::Latest).await?.pop().flatten();
        let newest = newest
            .filter(|record| record.id.as_ref().is_some_and(|page| self.reads_page(who, page)))
            .ok_or_else(missing)?;
        let Some(version) = version.filter(|version| *version != newest.version) else {
            return Ok(newest);
        };
        let versions = self.store().history(keys, At::Latest).await?.pop().unwrap_or_default();
        let wanted = versions.into_iter().find(|record| record.version == version);
        wanted.ok_or_else(|| {
            Error::Invalid(format!(
                "`{key}` has no version {}: its newest is {}",
                version.0, newest.version.0
            ))
        })
    }
}

/// The document that a fact is.
fn artifact(record: &Record) -> Result<Artifact, Error> {
    let key = &record.key;
    match Artifact::read(&record.fact) {
        Some(Ok(artifact)) => Ok(artifact),
        Some(Err(problem)) => Err(Error::Invalid(format!("`{key}`: {problem}"))),
        None => Err(Error::Invalid(format!(
            "`{key}` is a fact and no document, so it has no parts: read it with `factkeep get {key}`"
        ))),
    }
}

/// That others are at work is no fault of the document.
fn refused(key: &Key, refusal: &DocumentError) -> Error {
    if refusal.is_busy() {
        Error::Later(refusal.to_string())
    } else {
        Error::Invalid(format!("`{key}`: {refusal}"))
    }
}
