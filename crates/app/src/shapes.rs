//! What goes in and what comes out. The JSON of the command line and of the MCP server is these types.

use std::fmt;
use std::marker::PhantomData;
use std::str::FromStr;

use factkeep_contract::{
    Act, AlsoLeft, Checked, CommitId, Dependency, Edge, Evidence, Fact, InvalidKey, Key, Kind, Period,
    Recipe, Record, Ruling, Status, Timestamp, Version,
};
use factkeep_store_vault::Problem;
use serde::de::value::{MapAccessDeserializer, StrDeserializer};
use serde::de::{MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use crate::{Error, first_moment, moment};

/// Which facts every question is asked of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View {
    /// What the store holds now.
    #[default]
    Latest,
    /// What we knew at this moment.
    AsOf(Timestamp),
    /// What anyone could have known by this moment.
    PublicBy(Timestamp),
}

/// Why a fact needs attention.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "reason", rename_all = "snake_case")]
pub enum Reason {
    /// These sources moved, are missing or are stale themselves. Empty if someone marked the fact stale.
    Stale {
        /// The sources at fault.
        sources: Vec<Key>,
    },
    /// These sources are marked wrong, superseded or disputed.
    WeakSource {
        /// The sources at fault.
        sources: Vec<Key>,
    },
    /// It is marked supported, but has neither evidence nor sources.
    Unsupported,
    /// The date to look again.
    Due {
        /// That date.
        date: Timestamp,
    },
    /// Someone must accept or refuse it.
    Proposed,
    /// Someone refused this version, so it needs a better one.
    Refused {
        /// Who, as far as the writer said.
        #[serde(skip_serializing_if = "Option::is_none")]
        by: Option<String>,
        /// What they said with it.
        #[serde(skip_serializing_if = "Option::is_none")]
        why: Option<String>,
    },
    /// Another fact contradicts it.
    Disputed,
    /// The store holds something here that it cannot read.
    Unreadable {
        /// What is wrong and what to do.
        problem: String,
    },
}

impl From<factkeep_core::Reason> for Reason {
    fn from(reason: factkeep_core::Reason) -> Self {
        use factkeep_core::Reason as Core;
        match reason {
            Core::Stale(sources) => Self::Stale { sources },
            Core::WeakSource(sources) => Self::WeakSource { sources },
            Core::Unsupported => Self::Unsupported,
            Core::Due(date) => Self::Due { date },
            Core::Proposed => Self::Proposed,
            Core::Disputed => Self::Disputed,
        }
    }
}

/// A fact as its view shows it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Seen {
    /// The stored version.
    #[serde(flatten)]
    pub record: Record,
    /// Why it needs attention. Empty if it can be relied on, or if it is superseded or wrong.
    pub reasons: Vec<Reason>,
    /// The sources that a copy of one scope does not have, because they lie outside it. Whether they moved is known
    /// only where the copy comes from.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub not_here: Vec<Dependency>,
    /// What someone decided about this version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decision: Option<Decision>,
    /// The mandate that accepted this version. That is no approval of a person.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accepted: Option<UnderMandate>,
    /// The mandate that covers this version and did not accept it, so it waits for a person.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub held: Option<UnderMandate>,
}

/// What a mandate said about one version.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct UnderMandate {
    /// The mandate.
    pub mandate: Key,
    /// Its version, which a person had approved.
    pub version: Version,
    /// The others around it that said yes too.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub around: Vec<Dependency>,
    /// Who approved it, as far as the writer said. A server proves it.
    pub given_by: String,
    /// Why the version waits. Nothing if it is accepted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// Each check with its answer, in order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub checks: Vec<Checked>,
    /// The version that stands here again, because a person took back what came after it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub again: Option<Version>,
    /// The other mandates that left it to a person too, each with its own reason.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub also: Vec<AlsoLeft>,
}

impl From<Ruling> for UnderMandate {
    fn from(Ruling { mandate, around, given_by, stopped, checks, again, also, .. }: Ruling) -> Self {
        let Dependency { key, version, .. } = mandate;
        Self {
            mandate: key,
            version,
            around,
            given_by,
            why: stopped.map(|stopped| stopped.why),
            checks,
            again,
            also,
        }
    }
}

/// An approval or a refusal of one version.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Decision {
    /// Which of the two.
    pub act: Act,
    /// Who, as far as the writer said. A server proves it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    /// What they said with it. A list leaves out the words of an approval.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// What to read: one fact, or a folder of facts.
///
/// As text: `team/spend`, or `team/` for `team` and everything below it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// The fact with this key.
    One(Key),
    /// The fact with this key, and every fact below it.
    Folder(Key),
}

impl Place {
    /// The key, without the slash. A scope means the same with it and without it.
    pub fn into_key(self) -> Key {
        match self {
            Self::One(key) | Self::Folder(key) => key,
        }
    }
}

impl FromStr for Place {
    type Err = InvalidKey;

    fn from_str(text: &str) -> Result<Self, InvalidKey> {
        match text.strip_suffix('/').map(Key::parse) {
            Some(Ok(key)) => Ok(Self::Folder(key)),
            // The error then shows what was typed.
            _ => Key::parse(text).map(Self::One),
        }
    }
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::One(key) => write!(f, "{key}"),
            Self::Folder(key) => write!(f, "{key}/"),
        }
    }
}

impl Serialize for Place {
    fn serialize<S: Serializer>(&self, output: S) -> Result<S::Ok, S::Error> {
        output.collect_str(self)
    }
}

/// The facts that were asked for by their place.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Read {
    /// Each fact once, in the order of the places, and in key order within a folder.
    pub facts: Vec<Seen>,
    /// The places without a fact.
    pub missing: Vec<Place>,
    /// How many facts these are, if a folder or everything was asked for. Agents miscount long lists.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<usize>,
    /// The facts in the folders that cannot be read.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unreadable: Vec<Finding>,
}

/// What to look for. Every part that is given must fit.
#[derive(Clone, Debug, Default)]
pub struct Search {
    /// Words that must all be in the key, value, text or evidence. Case and accents do not matter.
    pub words: String,
    /// Only this key and everything below it.
    pub scope: Option<Key>,
    /// Only facts with this status. `Stale` also finds facts whose sources moved.
    pub status: Option<Status>,
    /// Only facts of this kind.
    pub kind: Option<Kind>,
    /// Only facts whose shown version was written by an agent, model, session or person with this in its name.
    pub by: Option<String>,
    /// Only keys after this one: the `next` of the answer before.
    pub after: Option<Key>,
}

/// The facts a search found, in key order.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Found {
    /// The facts, at most as many as the limit.
    pub facts: Vec<Seen>,
    /// How many facts fit, from `after` on.
    pub total: usize,
    /// If there are more, search again after this key.
    pub next: Option<Key>,
    /// The facts in the scope that cannot be read, so nobody knows if they fit. Only the first page has them.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unreadable: Vec<Finding>,
}

/// What a fact was built from, and what is built on it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Explanation {
    /// The fact.
    pub fact: Seen,
    /// Everything below it. A source follows the fact that rests on it, one `depth` further in.
    pub rests_on: Vec<SourceSeen>,
    /// The facts that rest directly on it, in key order.
    pub used_by: Vec<Dependent>,
    /// The facts in the store that cannot be read. Any of them may rest on it too.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unreadable: Vec<Finding>,
}

/// A source in an explanation.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SourceSeen {
    /// 1 for what the fact rests on, 2 for what that rests on, and so on.
    pub depth: usize,
    /// The source.
    pub key: Key,
    /// The version that was used.
    pub used: Version,
    /// The version it has now, if it still exists.
    pub current: Option<Version>,
    /// This store is a copy of one scope, and the source lies outside it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub not_here: bool,
    /// The content of the version that was used, without its text. `None` if it cannot be found.
    pub fact: Option<Fact>,
    /// Why the source needs attention now.
    pub reasons: Vec<Reason>,
    /// The sources of this version were already listed above.
    pub repeated: bool,
}

/// A fact that rests on the one explained.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Dependent {
    /// The fact.
    pub key: Key,
    /// The version it was built on.
    pub used: Version,
    /// Why it needs attention.
    pub reasons: Vec<Reason>,
}

/// A fact that needs attention, with every reason.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Finding {
    /// The fact.
    pub key: Key,
    /// Why.
    pub reasons: Vec<Reason>,
}

/// Everything a check found.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Check {
    /// How many facts were looked at, so that a check of none never looks like a clean one.
    pub checked: usize,
    /// What a person should fix in the notes. `None` if the store has no notes, or in a past view, where they
    /// were not looked at.
    pub problems: Option<Vec<Problem>>,
    /// If this store is a copy of one scope of a server: of which, and how far it goes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edge: Option<Edge>,
    /// The facts that need attention.
    pub findings: Vec<Finding>,
    /// Files made from facts that do not show what the store holds now.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<Problem>,
}

/// What `build` did, or would do.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Built {
    /// The files that changed.
    pub files: Vec<String>,
    /// The files that it left alone, and why.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub problems: Vec<Problem>,
}

impl Check {
    /// Whether there is nothing to do.
    pub fn is_clean(&self) -> bool {
        self.findings.is_empty() && self.files.is_empty() && self.problems.as_ref().is_none_or(Vec::is_empty)
    }
}

/// A fact to rest on. Without a version, it means the version at the moment of writing.
///
/// As text, also in JSON: `team/spend` or `team/spend@3`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    /// The fact to rest on.
    pub key: Key,
    /// The version that was used.
    pub version: Option<Version>,
}

impl<'de> Deserialize<'de> for Source {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Parts {
            key: Key,
            #[serde(default)]
            version: Option<Version>,
        }
        struct TextOrParts;
        impl<'de> Visitor<'de> for TextOrParts {
            type Value = Source;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a key such as \"team/spend\" or \"team/spend@3\"")
            }

            fn visit_str<E: serde::de::Error>(self, text: &str) -> Result<Source, E> {
                text.parse().map_err(E::custom)
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Source, A::Error> {
                let Parts { key, version } = Parts::deserialize(MapAccessDeserializer::new(map))?;
                Ok(Source { key, version })
            }
        }
        input.deserialize_any(TextOrParts)
    }
}

impl FromStr for Source {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Error> {
        let (key, version) = match text.split_once('@') {
            Some((key, version)) => (key, Some(version)),
            None => (text, None),
        };
        let key = Key::parse(key).map_err(|error| Error::Invalid(error.to_string()))?;
        let wrong =
            |_| Error::Invalid(format!("`{text}` has no usable version: write `{key}@3`, or `{key}`"));
        let version = version.map(str::parse).transpose().map_err(wrong)?.map(Version);
        Ok(Self { key, version })
    }
}

/// The parts of a fact to write. What is left out stays as it was. In JSON, `null` empties `valid`,
/// `public_at` and `due`; an empty text or list empties the others.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fields {
    /// The value. In JSON, `null` is a value too.
    pub value: Option<Value>,
    /// Words that explain it, in Markdown.
    pub text: Option<String>,
    /// How it came to be known. A new fact needs it.
    pub kind: Option<Kind>,
    /// Whether it can be relied on. A new fact is proposed.
    pub status: Option<Status>,
    /// Everything it rests on, in place of what was there.
    pub rests_on: Option<Vec<Source>>,
    /// Where it comes from, in place of what was there.
    pub evidence: Option<Vec<Evidence>>,
    /// When it was true. An end that is left out stays as it was.
    pub valid: Option<Option<Period>>,
    /// When anyone could have known it.
    pub public_at: Option<Option<Timestamp>>,
    /// When someone must look at it again.
    pub due: Option<Option<Timestamp>>,
}

/// One change in a batch.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    /// The fact to write.
    pub key: Key,
    /// The version its author saw. Leave it out to add a new fact.
    pub saw: Option<Version>,
    /// That a new fact is meant, though another one stood at this address before and moved away.
    pub anew: bool,
    /// What to write.
    pub set: Fields,
    /// How this version is made.
    pub made: Option<Recipe>,
}

impl Change {
    /// Reads a batch from JSON, such as `[{"key": "team/spend", "saw": 1, "set": {"value": 5}}]`. A date may be a
    /// day, and days are `utc_offset` minutes ahead of UTC.
    pub fn batch(json: &str, utc_offset: i32) -> Result<Vec<Self>, Error> {
        let typed: Vec<TypedChange> =
            serde_json::from_str(json).map_err(|error| Error::Invalid(mistake(json, &error)))?;
        let read = |change: TypedChange| {
            let key = change.key.clone();
            change.read(utc_offset).map_err(|error| Error::Invalid(format!("`{key}`: {error}")))
        };
        typed.into_iter().map(read).collect()
    }
}

/// Says which change of a batch is wrong. If that is not what is wrong, it says where and shows an example.
fn mistake(json: &str, error: &serde_json::Error) -> String {
    let changes: Vec<Value> = serde_json::from_str(json).unwrap_or_default();
    for (index, change) in changes.into_iter().enumerate() {
        let key = change.get("key").and_then(Value::as_str).and_then(|key| Key::parse(key).ok());
        let name = key.map_or_else(|| format!("change {}", index + 1), |key| format!("`{key}`"));
        if let Err(error) = serde_json::from_value::<TypedChange>(change) {
            return format!("{name}: {error}");
        }
    }
    let example = r#"[{"key": "team/spend", "saw": 1, "set": {"value": 5}}]"#;
    format!("the batch cannot be read: {error}. It looks like {example}")
}

/// A [`Change`] as it is typed, with dates that may be days.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TypedChange {
    key: Key,
    #[serde(default)]
    saw: Option<Version>,
    #[serde(default)]
    anew: bool,
    set: TypedFields,
    #[serde(default)]
    made: Option<Recipe>,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct TypedFields {
    #[serde(deserialize_with = "given")]
    value: Option<Value>,
    text: Option<String>,
    kind: Option<Kind>,
    status: Option<Status>,
    rests_on: Option<OneOrMore<Source>>,
    evidence: Option<Vec<Evidence>>,
    #[serde(deserialize_with = "given")]
    valid: Option<Option<TypedPeriod>>,
    #[serde(deserialize_with = "given")]
    public_at: Option<Option<String>>,
    #[serde(deserialize_with = "given")]
    due: Option<Option<String>>,
    // What the options of the command line call `evidence`, `public_at` and `valid`.
    source: Option<OneOrMore<String>>,
    quote: Option<String>,
    #[serde(deserialize_with = "given")]
    public: Option<Option<String>>,
    valid_from: Option<String>,
    valid_until: Option<String>,
}

/// A list, or one text that stands for a list of one.
struct OneOrMore<T>(Vec<T>);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for OneOrMore<T> {
    fn deserialize<D: Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        struct TextOrList<T>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for TextOrList<T> {
            type Value = Vec<T>;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a text or a list")
            }

            fn visit_str<E: serde::de::Error>(self, text: &str) -> Result<Vec<T>, E> {
                T::deserialize(StrDeserializer::new(text)).map(|one| vec![one])
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut list: A) -> Result<Vec<T>, A::Error> {
                let mut all = Vec::new();
                while let Some(one) = list.next_element()? {
                    all.push(one);
                }
                Ok(all)
            }
        }
        input.deserialize_any(TextOrList(PhantomData)).map(Self)
    }
}

/// Evidence from its two names. Only one source can have the quote.
fn evidence(
    evidence: Option<Vec<Evidence>>,
    source: Option<OneOrMore<String>>,
    mut quote: Option<String>,
) -> Result<Option<Vec<Evidence>>, Error> {
    if evidence.is_some() && source.is_some() {
        return Err(twice("source", "evidence"));
    }
    if quote.is_some() && source.as_ref().is_none_or(|source| source.0.len() != 1) {
        return Err(Error::Invalid(
            "a `quote` needs exactly one `source` beside it: for more, write `evidence`, such as \
             [{\"source\": \"a.md\", \"quote\": \"exact words\"}]"
                .into(),
        ));
    }
    let from = |source| Evidence { source, quote: quote.take() };
    Ok(evidence.or(source.map(|source| source.0.into_iter().map(from).collect())))
}

fn twice(one: &str, other: &str) -> Error {
    Error::Invalid(format!("`{one}` and `{other}` say the same thing: give one of them"))
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct TypedPeriod {
    from: Option<String>,
    until: Option<String>,
}

impl TypedChange {
    fn read(self, utc_offset: i32) -> Result<Change, Error> {
        let TypedFields { value, text, kind, status, due, .. } = self.set;
        let TypedFields { rests_on, source, quote, valid, valid_from, valid_until, .. } = self.set;
        let evidence = evidence(self.set.evidence, source, quote)?;
        let public_at = match (self.set.public_at, self.set.public) {
            (Some(_), Some(_)) => return Err(twice("public", "public_at")),
            (long, short) => long.or(short),
        };
        let valid = match (valid, &valid_from, &valid_until) {
            (valid, None, None) => valid,
            (Some(_), Some(_), _) => return Err(twice("valid_from", "valid")),
            (Some(_), ..) => return Err(twice("valid_until", "valid")),
            (None, ..) => Some(Some(TypedPeriod { from: valid_from, until: valid_until })),
        };
        let end = |date: Option<String>| date.map(|date| moment(&date, utc_offset)).transpose();
        let start = |date: Option<String>| date.map(|date| first_moment(&date, utc_offset)).transpose();
        let period = |valid: TypedPeriod| -> Result<Period, Error> {
            Ok(Period { from: start(valid.from)?, until: end(valid.until)? })
        };
        let set = Fields {
            value,
            text,
            kind,
            status,
            rests_on: rests_on.map(|sources| sources.0),
            evidence,
            valid: valid.map(|valid| valid.map(period).transpose()).transpose()?,
            public_at: public_at.map(end).transpose()?,
            due: due.map(end).transpose()?,
        };
        Ok(Change { key: self.key, saw: self.saw, anew: self.anew, set, made: self.made })
    }
}

/// Keeps "it was null" apart from "it was left out".
fn given<'de, T: Deserialize<'de>, D: Deserializer<'de>>(input: D) -> Result<Option<T>, D::Error> {
    T::deserialize(input).map(Some)
}

/// The result of a change.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Written {
    /// The commit that holds it. `None` if it was only tried.
    pub commit: Option<CommitId>,
    /// When the store recorded it. `None` if it was only tried.
    pub recorded_at: Option<Timestamp>,
    /// The facts, in the order given.
    pub facts: Vec<WrittenFact>,
    /// What went wrong after the facts were stored.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}

/// One fact in a change.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct WrittenFact {
    /// The fact.
    pub key: Key,
    /// The version it has after the change.
    pub version: Version,
    /// `false` if it already said exactly this.
    pub changed: bool,
}

/// The result of a move.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Moved {
    /// Each fact that moved, at its new key. What belongs to one, such as its comments, is only counted.
    #[serde(flatten)]
    pub written: Written,
    /// Where each of them was and where it is now, in the same order.
    pub went: Vec<Went>,
    /// How many comments, decisions and views went with them.
    pub along: usize,
    /// Facts whose yes does not count at the new key: agents work by what stands there, or the move changed the fact.
    pub needs_yes: Vec<Key>,
    /// Facts that rest on an older version of one that moved. They were stale before, and still are.
    pub still_stale: Vec<Key>,
    /// Files in folders of people that go along when the folder is next compared. Each keeps its name.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<String>,
}

/// One fact that moved.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Went {
    /// Where it was.
    pub from: Key,
    /// Where it is now.
    pub to: Key,
}
