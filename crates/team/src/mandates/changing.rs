//! Somebody changes the properties or the words of a mandate where they stand. That makes one new version, which waits.

use std::collections::BTreeMap;

use factkeep_contract::{Artifact, Body, Dependency, Expected, FileRef, Mandate, Review, Store};
use serde_json::json;

use crate::error::{Error, Moved};
use crate::files::Hash;
use crate::shapes::{ChangeMandate, Made, Push, Role, Who};
use crate::team::{ROUNDS, Team};

/// Words for people are at most so long, in bytes.
const LONGEST_WORDS: usize = 64 * 1024;
/// A title has at most so many letters, as one that is made from a heading.
const LONGEST_TITLE: usize = 200;

impl<S: Store> Team<S> {
    /// Hands in the next version of a mandate, with these changes and all else as it was. It accepts nothing before its yes,
    /// and the approved one goes on until then. Needs `work`.
    pub async fn change_mandate(&self, who: &Who, ask: &ChangeMandate) -> Result<Dependency, Error> {
        self.may(who, Role::Work, "changing a mandate")?;
        for _ in 0..ROUNDS {
            if let Some(changed) = self.try_change(who, ask).await? {
                return Ok(changed);
            }
        }
        Err(Error::Busy)
    }

    /// `None` means that something moved while this was planned, such as a person who said no.
    async fn try_change(&self, who: &Who, ask: &ChangeMandate) -> Result<Option<Dependency>, Error> {
        let ChangeMandate { mandate: key, saw, words, .. } = ask;
        let newest = self.newest([key.clone()].into()).await?.remove(key);
        let newest = newest.filter(|_| Mandate::is_place(key)).ok_or_else(|| Error::NotFound(key.clone()))?;
        self.refresh().await?;
        // It is read before all that depends on it, so a decision that comes later is noticed at the commit.
        let (_, decision) = self.index().mandate_seen(key);
        let given = self.mandates_given().await?;
        let given = given.iter().find(|given| given.key == *key);
        let approved = given.map(|given| given.version);
        // After a no, the approved one stands again, and nothing of the refused one may come back with a change of that.
        let stands = if Some(newest.version) == approved || self.index().mandate_waits(approved, &newest) {
            Some(&newest)
        } else {
            given.and_then(|given| given.record.as_ref())
        };
        let Some(stands) = stands.filter(|stands| stands.version == *saw) else {
            let now = stands.map(|stands| stands.version);
            return Err(Error::Conflict(vec![Moved { key: key.clone(), saw: Some(*saw), now }]));
        };
        let wrong = |why: String| Error::Invalid(format!("`{key}`: {why}"));
        let artifact = Artifact::read(&stands.fact).and_then(Result::ok);
        let Some(Artifact { body: Body::Folder(files), .. }) = &artifact else {
            return Err(wrong("it is a page without files: hand in a folder with a mandate.toml".into()));
        };
        let mut files = files.clone();
        let mut keep = |name: &str, text: &str| -> Result<(), Error> {
            self.keep_file(text.as_bytes())
                .map_err(|problem| wrong(format!("the new `{name}` cannot be kept: {problem}")))?;
            let file = FileRef { sha256: Hash::of(text.as_bytes()).to_string(), size: text.len() as u64 };
            files.insert(name.to_owned(), file);
            Ok(())
        };
        let settings = ask.settings();
        if !settings.is_empty() {
            let named = Mandate::FILE;
            let file = artifact.iter().find_map(|one| match &one.body {
                Body::Folder(files) => files.get(named),
                _ => None,
            });
            let file =
                file.ok_or_else(|| wrong(format!("it has no `{named}`: hand in a folder with one")))?;
            let bytes = self.small_file(&file.sha256).map_err(|why| wrong(format!("`{named}`: {why}")))?;
            let text =
                String::from_utf8(bytes).map_err(|_| wrong(format!("`{named}` is no text in UTF-8")))?;
            let text = factkeep_app::with_settings(&text, &settings)
                .map_err(|why| wrong(format!("`{named}`: {why}")))?;
            keep(named, &text)?;
        }
        if let Some(words) = words {
            if words.len() > LONGEST_WORDS {
                return Err(wrong(format!("its words have more than {LONGEST_WORDS} bytes: write fewer")));
            }
            keep(Mandate::WORDS, words)?;
        }
        let mut value = stands.fact.value.clone();
        value["_artifact"]["body"] = json!({"folder": files});
        if let Some(title) = &ask.title {
            let title = title.trim();
            if title.is_empty() || title.chars().count() > LONGEST_TITLE || title.contains(char::is_control) {
                return Err(wrong(format!(
                    "a title has 1 to {LONGEST_TITLE} letters in one line: write another one"
                )));
            }
            value["_artifact"]["title"] = json!(title);
        }
        if value == stands.fact.value {
            return Err(Error::Invalid(
                "nothing is different: change a property, the words or the title".into(),
            ));
        }
        let push = Push {
            held: None,
            used: Vec::new(),
            artifacts: vec![Made { key: key.clone(), saw: Some(newest.version), artifact: value }],
            edits: Vec::new(),
            rests_on: std::collections::BTreeMap::new(),
            facts: Vec::new(),
            done: false,
            note: String::new(),
            stays: BTreeMap::new(),
            next: Vec::new(),
            words: None,
            order: None,
            seen: Vec::new(),
            dry_run: false,
        };
        let unmoved = [Expected { key: Review::decision_key(key), version: decision }];
        let pushed = self.push_beside(who, &push, &unmoved).await?;
        Ok(pushed.and_then(|mut pushed| pushed.written.pop()))
    }
}
