//! What the index keeps of one fact. All of it follows from the newest record alone, so it can always be made again.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_app::{is_shown, searched, searched_files, writers};
use factkeep_contract::{
    Artifact, Author, Body, Dependency, FactId, FromFile, Key, Record, Status, Timestamp, Version, is_kept,
};
use factkeep_review::{Field, FieldValue, Link, Names, PagePart, fields, links, parts};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::words::cut;
use crate::listing::is_listed;

/// Goes up whenever the lines of [`Derived`] change for a record that stayed the same, also if only a rule in the core
/// did. An index with another number is built anew.
pub(crate) const FORMAT: u32 = 7;

/// The lines of one fact.
#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub(crate) struct Derived {
    /// Which fact it is, wherever it stands.
    pub(crate) id: Option<FactId>,
    /// The addresses that it left, each with its last version there.
    pub(crate) earlier: Vec<(Key, Version)>,
    /// What it rests on, as it was written. Also of what is no page, or a chain would end there.
    pub(crate) rests_on: Vec<Dependency>,
    /// What the lists say of it. Nothing if no list shows it, not even the trash.
    pub(crate) small: Option<Small>,
    /// Its links to other pages: how each is written, and under which words it is looked for. Where it leads is worked
    /// out when someone asks, because that changes with other pages.
    pub(crate) links: BTreeMap<String, BTreeSet<String>>,
    /// Its title, its address and its text, cut into words. Nothing if no search finds it.
    pub(crate) words: Option<[String; 3]>,
    /// Its files that a search looks into, as the JSON of an artifact without a title. Reading them takes long, so their
    /// words come later: see `files.rs`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) files: Option<String>,
    /// What whoever finds facts over MCP looks through. Nothing if no list of facts shows it.
    pub(crate) says: Option<Says>,
}

/// What a fact says and who wrote it, both as a search compares them.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub(crate) struct Says {
    pub(crate) writers: Vec<String>,
    pub(crate) says: String,
}

/// What lists and tables need of a page, without its text. It is kept as JSON.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Small {
    pub(crate) title: String,
    /// Its properties as they are written, also two for one word.
    #[serde(default, with = "as_written", skip_serializing_if = "Vec::is_empty")]
    pub(crate) fields: Vec<Field>,
    /// Whether the editor can open it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) opens: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) is_table: bool,
    #[serde(default, skip_serializing_if = "Author::is_empty")]
    pub(crate) by: Author,
    pub(crate) at: Timestamp,
    /// Its file, if it came from a folder outside.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) file: Option<FromFile>,
    /// What it shows, if it is the page of a part: `table`, `tasks` or `pages`. Then it is no row of a table.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) whole: Option<String>,
    /// Whether it is in the trash, and in no other list.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) trashed: bool,
    /// The addresses that it left, the first one first, each with its last version there. A link can still name one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) left: Vec<(Key, Version)>,
}

impl Derived {
    /// Works out the lines of a fact from its newest record.
    pub(crate) fn of(record: &Record) -> Self {
        let earlier: Vec<_> = record.addresses.iter().map(|left| (left.key.clone(), left.version)).collect();
        let rests_on = record.fact.rests_on.clone();
        let mut derived = Self { id: record.id.clone(), earlier, rests_on, ..Self::default() };
        if is_shown(&record.key, &record.fact) && !is_kept(&record.key) {
            derived.says = Some(Says { writers: writers(&record.by), says: searched(&record.fact) });
        }
        if !is_listed(&record.key) || matches!(record.fact.status, Status::Wrong | Status::Superseded) {
            return derived;
        }
        let Some(artifact) = Artifact::read(&record.fact) else { return derived };
        let name = record.key.as_str();
        // One that cannot be read is still in the list, by its address.
        let (title, body, file, trashed) = match artifact {
            Ok(Artifact { title, body, from_file, trashed, .. }) => (title, Some(body), from_file, trashed),
            Err(_) => (name.to_owned(), None, None, false),
        };
        let text = if let Some(Body::Markdown(text)) = &body { Some(text.as_str()) } else { None };
        let small = Small {
            title,
            fields: text.map(fields).unwrap_or_default(),
            opens: text.is_some(),
            is_table: matches!(body, Some(Body::Table(_))),
            by: record.by.clone(),
            at: record.recorded_at,
            file,
            whole: text.and_then(whole),
            trashed,
            left: derived.earlier.clone(),
        };
        if !trashed {
            let text = text.unwrap_or_default();
            // Its links can have been written where it stood before. See `Says::froms`.
            let mut from = small.left_names();
            from.push(small.names(&record.key));
            let wanted = |link: &Link| from.iter().flat_map(|from| link.wanted(from)).collect();
            // Each value is read alone, as the page shows it, so none can change what another one says.
            let links =
                links(text).into_iter().chain(small.fields.iter().flat_map(|field| in_value(&field.held)));
            // One without a path leads to a heading of the same page.
            let away = links.filter(|(_, link)| !link.place().1.is_empty());
            derived.links = away.map(|(written, link)| (written, wanted(&link))).collect();
            derived.words = Some([cut(&small.title), cut(name), cut(text)]);
            let files = body.as_ref().and_then(searched_files);
            derived.files = files.map(|body| {
                let bare = Artifact {
                    title: String::new(),
                    body,
                    cites: Vec::new(),
                    from_file: None,
                    trashed: false,
                    asks: None,
                };
                json!(bare).to_string()
            });
        }
        derived.small = Some(small);
        derived
    }
}

/// The links in a value.
fn in_value(held: &FieldValue) -> BTreeMap<String, Link> {
    let words = match held {
        FieldValue::One(word) => std::slice::from_ref(word),
        FieldValue::Many(words) => words,
        FieldValue::Nothing | FieldValue::AsIs(_) => &[],
    };
    words.iter().filter(|word| word.contains("[[")).flat_map(|word| links(word)).collect()
}

/// What the first part with `whole` in this text shows.
fn whole(text: &str) -> Option<String> {
    // Most pages have none, and reading one costs more than looking for the word.
    let shown = text.contains("whole").then(|| parts(text))?;
    let mut shown = shown.iter().filter_map(|part| PagePart::of(&part.kind));
    shown.find(|part| part.whole).map(|part| part.shows.word().to_owned())
}

impl Small {
    /// What the page can be called by, for a link that looks for it.
    pub(crate) fn names(&self, key: &Key) -> Names {
        Names::new(key, &self.title, self.file.as_ref())
    }

    /// The same at each address that it left, the first one first.
    pub(crate) fn left_names(&self) -> Vec<Names> {
        self.left.iter().map(|(key, _)| self.names(key)).collect()
    }
}

/// A list of names and values, because a page can have one name twice, and the order counts.
mod as_written {
    use serde::{Deserializer, Serializer};

    use super::{Deserialize as _, Field, FieldValue, Serialize as _};
    use crate::collection::told;

    pub(super) fn serialize<S: Serializer>(fields: &[Field], to: S) -> Result<S::Ok, S::Error> {
        let all: Vec<_> = fields.iter().map(|one| (one.name.as_str(), told(&one.held))).collect();
        all.serialize(to)
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<Field>, D::Error> {
        let all = Vec::<(String, Held)>::deserialize(from)?;
        let field = |(name, held)| {
            let held = match held {
                Held::Nothing(()) => FieldValue::Nothing,
                Held::One(word) => FieldValue::One(word),
                Held::Many(words) => FieldValue::Many(words),
                Held::AsIs { as_is } => FieldValue::AsIs(as_is),
            };
            Field { name, held }
        };
        Ok(all.into_iter().map(field).collect())
    }

    /// A value in the form that [`told`] gives it.
    #[derive(super::Deserialize)]
    #[serde(untagged)]
    enum Held {
        Nothing(()),
        One(String),
        Many(Vec<String>),
        AsIs { as_is: String },
    }
}

#[cfg(test)]
mod tests;
