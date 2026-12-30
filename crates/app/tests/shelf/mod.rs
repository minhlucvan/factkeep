//! Documents with their files, for the tests of documents. Each test file uses a part of it.
#![allow(dead_code, reason = "no test file uses all of it")]
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

use std::collections::BTreeMap;

use factkeep_app::{DocumentChanged, DocumentError, PartText, change_document, document_card, document_part};
use factkeep_contract::{Artifact, Body, Bytes, DocumentEdit, File, FileRef};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// Where the bytes of files lie, by their hash.
#[derive(Default)]
pub struct Shelf(pub BTreeMap<String, Vec<u8>>);

impl Shelf {
    pub fn keep(&mut self, bytes: Vec<u8>) -> FileRef {
        let sha256: String = Sha256::digest(&bytes).iter().map(|byte| format!("{byte:02x}")).collect();
        let file = FileRef { sha256: sha256.clone(), size: bytes.len() as u64 };
        self.0.insert(sha256, bytes);
        file
    }

    pub fn bring(&self, bytes: &Bytes) -> Result<Vec<u8>, String> {
        let Bytes::Outside { sha256, .. } = bytes else { return Err("not here".into()) };
        self.0.get(sha256).cloned().ok_or_else(|| format!("the file {sha256} is not here"))
    }

    pub fn file(&mut self, name: &str, bytes: Vec<u8>) -> Artifact {
        let FileRef { sha256, size } = self.keep(bytes);
        let file = File { name: name.into(), media: String::new(), bytes: Bytes::Outside { sha256, size } };
        artifact(Body::File(file))
    }

    pub fn folder(&mut self, files: &[(&str, &[u8])]) -> Artifact {
        let one = |(name, bytes): &(&str, &[u8])| ((*name).to_owned(), self.keep(bytes.to_vec()));
        artifact(Body::Folder(files.iter().map(one).collect()))
    }

    pub fn card(&self, artifact: &Artifact, file: Option<&str>) -> Value {
        json!(document_card(artifact, file, &mut |bytes| self.bring(bytes)).unwrap())
    }

    pub fn part(
        &self,
        artifact: &Artifact,
        file: Option<&str>,
        part: &str,
    ) -> Result<PartText, DocumentError> {
        document_part(artifact, file, &part.parse().unwrap(), &mut |bytes| self.bring(bytes))
    }

    /// What a part says.
    pub fn says(&self, artifact: &Artifact, part: &str) -> String {
        self.part(artifact, None, part).unwrap().text
    }

    pub fn change(&self, artifact: &Artifact, edits: &Value) -> Result<DocumentChanged, DocumentError> {
        let edits: Vec<DocumentEdit> = serde_json::from_value(edits.clone()).unwrap();
        change_document(artifact, &edits, &mut |bytes| self.bring(bytes))
    }

    /// The changed document, whose new files are kept.
    pub fn changed(&mut self, artifact: &Artifact, edits: &Value) -> DocumentChanged {
        let done = self.change(artifact, edits).unwrap();
        for file in &done.files {
            assert_eq!(self.keep(file.bytes.clone()).sha256, file.sha256);
        }
        done
    }

    pub fn refused(&self, artifact: &Artifact, edits: &Value) -> String {
        self.change(artifact, edits).unwrap_err().to_string()
    }
}

pub fn artifact(body: Body) -> Artifact {
    Artifact {
        title: "A document".into(),
        body,
        cites: Vec::new(),
        from_file: None,
        trashed: false,
        asks: None,
    }
}

pub fn page(text: &str) -> Artifact {
    artifact(Body::Markdown(text.into()))
}
