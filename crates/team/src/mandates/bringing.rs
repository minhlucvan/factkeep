//! The mandates that a plugin carries. A yes to the plugin hands them in, and is no yes to them.

use std::collections::BTreeMap;

use factkeep_contract::{
    Act, At, Bundle, Dependency, Expected, Fact, FileRef, Key, Kind, Mandate, Record, Review, Status, Store,
    Value, Version, Write,
};
use serde_json::json;

use super::{first_title, read_mandate, too_far};
use crate::Error;
use crate::querying::folder_of;
use crate::team::Team;

/// What a yes to a plugin writes beside the decision.
#[derive(Default)]
pub(crate) struct Brought {
    pub writes: Vec<Write>,
    pub expected: Vec<Expected>,
    /// The versions that wait after it.
    pub mandates: Vec<Dependency>,
}

/// The files of each mandate in the folder of a plugin, by the address where it is handed in.
fn carried(plugin: &Key, value: &Value) -> Result<BTreeMap<Key, BTreeMap<String, FileRef>>, String> {
    let mut all: BTreeMap<Key, BTreeMap<String, FileRef>> = BTreeMap::new();
    let folder = Mandate::FOLDER;
    let home = Bundle::scope(plugin).map(|home| format!("{home}/")).unwrap_or_default();
    for (path, file) in folder_of(value).unwrap_or_default() {
        let Some(inside) = path.strip_prefix(folder).and_then(|rest| rest.strip_prefix('/')) else {
            continue;
        };
        let Some((name, rest)) = inside.split_once('/') else {
            return Err(format!("`{path}` belongs to no mandate: put it into a folder at `{folder}/NAME`"));
        };
        if rest.ends_with(Mandate::FILE) && rest != Mandate::FILE {
            return Err(format!(
                "`{path}` would stand inside another mandate, and a plugin brings none that does: put it at \
                 `{folder}/NAME`, and a person can move it"
            ));
        }
        let key = Key::parse(&format!("{home}{folder}/{name}"))
            .map_err(|_| format!("`{folder}/{name}` is no name for a mandate: use a-z, 0-9 and `-`"))?;
        all.entry(key).or_default().insert(rest.to_owned(), file);
    }
    Ok(all)
}

/// The version of a plugin that this version of a mandate came with. An agent cannot say that of its own.
pub(crate) fn plugin_of(record: &Record) -> Option<&Dependency> {
    let link = record.fact.rests_on.iter().find(|link| Bundle::is_place(&link.key));
    link.filter(|_| record.by.agent.is_none())
}

impl<S: Store> Team<S> {
    /// Refuses a plugin with a mandate that could not be handed in, before it is written.
    pub(crate) fn carries_mandates(&self, plugin: &Key, value: &Value) -> Result<(), Error> {
        let wrong = |why: String| Error::Invalid(format!("`{plugin}`: {why}"));
        for (key, files) in carried(plugin, value).map_err(wrong)? {
            self.may_be_carried(plugin, &key, &files)?;
        }
        Ok(())
    }

    fn may_be_carried(
        &self,
        plugin: &Key,
        key: &Key,
        files: &BTreeMap<String, FileRef>,
    ) -> Result<(), Error> {
        let wrong = |why: String| {
            Error::Invalid(format!("`{plugin}`: `{}/{}`: {why}", Mandate::FOLDER, Mandate::name(key)))
        };
        let read =
            read_mandate(key, files, |sha256| self.small_file(sha256)).map_err(|unread| wrong(unread.why))?;
        too_far(&read.mandate, self.now()).map_err(|error| wrong(error.to_string()))
    }

    /// What a yes to this version of a page hands in. Nothing if it is no plugin.
    pub(crate) async fn brought_by(&self, about: &Dependency, value: &Value) -> Result<Brought, Error> {
        if Bundle::is_place(&about.key) { self.handed_in(about, value).await } else { Ok(Brought::default()) }
    }

    /// What a yes to this version of a plugin hands in. One that is as this plugin brought it last is left as it is, also
    /// if a person changed or refused it since. One that a person moved gets its new version where it stands now.
    async fn handed_in(&self, plugin: &Dependency, value: &Value) -> Result<Brought, Error> {
        let mut brought = Brought::default();
        let wrong = |why: String| Error::Invalid(format!("`{}`: {why}", plugin.key));
        let carried = carried(&plugin.key, value).map_err(wrong)?;
        if carried.is_empty() {
            return Ok(brought);
        }
        self.refresh().await?;
        let keys: Vec<Key> = carried.keys().cloned().collect();
        let histories = self.store().history(&keys, At::Latest).await?;
        for ((mut key, files), versions) in carried.into_iter().zip(histories) {
            let words = files.get(Mandate::WORDS).and_then(|file| self.small_file(&file.sha256).ok());
            let title = first_title(&key, words.and_then(|words| String::from_utf8(words).ok()).as_deref());
            let body = json!({"title": title, "body": {"folder": files}});
            let value = json!({"_artifact": body});
            let newest = versions.last();
            if let Some(newest) = newest {
                let is_ours = |record: &&Record| {
                    plugin_of(record).is_some_and(|of| self.index().names.link(of).key == plugin.key)
                };
                let now = newest.now().clone();
                let Some(last) = versions.iter().rev().find(is_ours) else {
                    return Err(Error::NameTaken(Dependency::new(now, newest.version)));
                };
                // Out of every `mandates` a person put it away.
                if last.fact.value == value || !Mandate::is_place(&now) {
                    brought.expected.push(Expected { key: now, version: Some(newest.version) });
                    continue;
                }
                key = now;
            }
            self.may_be_carried(&plugin.key, &key, &files)?;
            let version = newest.map(|newest| newest.version);
            let mut fact = Fact::new(value, Kind::Derived, Status::Proposed);
            fact.rests_on = vec![plugin.clone()];
            brought
                .mandates
                .push(Dependency::new(key.clone(), Version(version.map_or(1, |last| last.0 + 1))));
            brought.expected.push(Expected { key: key.clone(), version });
            brought.writes.push(Write::new(key, fact));
        }
        Ok(brought)
    }

    /// The same for each yes to a plugin among these writes.
    pub(crate) async fn handed_in_by(&self, writes: &[Write]) -> Result<Brought, Error> {
        let mut all = Brought::default();
        for Write { key, fact, .. } in writes.iter().filter(|write| write.from.is_none()) {
            let said = Review::read(fact).and_then(Result::ok);
            let plugin = Review::decides(key).filter(Bundle::is_place);
            let Some(of) = plugin.filter(|_| said.is_some_and(|said| said.act == Act::Approve)) else {
                continue;
            };
            self.refresh().await?;
            let Some(about) = self.index().names.about(&of, &fact.rests_on) else { continue };
            let versions = self.history(std::slice::from_ref(&of)).await?.pop().unwrap_or_default();
            let there = versions.iter().find(|record| record.version == about.version);
            // A plugin and its yes can come in one commit.
            let new = || writes.iter().find(|write| write.key == of).map(|write| &write.fact.value);
            let Some(value) = there.map(|record| &record.fact.value).or_else(new) else { continue };
            let Brought { writes: new, expected, mandates } = self.handed_in(&about, value).await?;
            if new.iter().any(|new| writes.iter().chain(&all.writes).any(|one| one.key == new.key)) {
                return Err(Error::Invalid(format!(
                    "`{of}` brings a mandate that this commit also writes: write that one, or say yes to the plugin, on \
                     its own"
                )));
            }
            all.writes.extend(new);
            all.expected.extend(expected);
            all.mandates.extend(mandates);
        }
        Ok(all)
    }
}
