//! What was found in Office files. Every round reads every file, and to look into these takes long, so what was found is
//! remembered by the hash of the bytes.

use std::collections::BTreeMap;

use factkeep_app::{DocumentError, is_office, look_for_keys};
use factkeep_contract::{Artifact, Body, Bytes, File};
use factkeep_core::{Held, held_content};
use serde::{Deserialize, Serialize};

use crate::disk::hash;

/// What a program found. A newer one looks again, because its rules can be stricter.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Looked {
    #[serde(default)]
    program: String,
    /// Why a file with this hash stays in the folder, or nothing if it can come in. It never says what is in a file.
    #[serde(default)]
    files: BTreeMap<String, Option<String>>,
}

impl Looked {
    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    /// Why these bytes never leave the folder. `office` is what the rule says of Office files.
    pub fn held(&mut self, office: bool, path: &str, bytes: &[u8]) -> Option<String> {
        let why = held_content(path, bytes)?;
        if why != Held::NoText || !is_office(path) {
            return Some(why.to_string());
        }
        if !office {
            return Some(Held::Office.to_string());
        }
        let program = env!("CARGO_PKG_VERSION");
        if self.program != program {
            *self = Self { program: program.into(), files: BTreeMap::new() };
        }
        let sha256 = hash(bytes);
        if let Some(found) = self.files.get(&sha256) {
            return found.clone();
        }
        match look(path, bytes) {
            Ok(found) => {
                let found = found.map(|why| why.to_string());
                self.files.insert(sha256, found.clone());
                found
            }
            // Another round can do it.
            Err(why) => Some(format!("nobody could look for keys in it now: {why}")),
        }
    }

    /// Forgets what is about other bytes than these.
    pub fn keep_only(&mut self, is_there: impl Fn(&str) -> bool) {
        self.files.retain(|sha256, _| is_there(sha256));
    }
}

fn look(path: &str, bytes: &[u8]) -> Result<Option<Held>, String> {
    let name = path.rsplit('/').next().unwrap_or(path).to_owned();
    let outside = Bytes::Outside { sha256: hash(bytes), size: bytes.len() as u64 };
    let file = File { name, media: String::new(), bytes: outside };
    let artifact = Artifact {
        title: String::new(),
        body: Body::File(file),
        cites: Vec::new(),
        from_file: None,
        trashed: false,
        asks: None,
    };
    match look_for_keys(&artifact, &mut |_| Ok(bytes.to_vec())) {
        Ok(unseen) => Ok(unseen.into_iter().next().map(|note| Held::Unseen(note.says))),
        Err(DocumentError::Key(_) | DocumentError::KeyFile(_)) => Ok(Some(Held::KeyInside)),
        Err(why) => Err(why.to_string()),
    }
}
