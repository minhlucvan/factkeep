use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::canvas::Canvas;
use crate::path;
use crate::reserved::{ARTIFACT, REVIEW, REVIEWS};
use crate::{Dependency, Fact, FromFile, Key, Kind, Record, Status, Version};

/// Something an agent made from facts. It is the value of a fact, under the single name `_artifact`.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Artifact {
    /// What a person calls it.
    pub title: String,
    /// What it holds.
    pub body: Body,
    /// Which places in it come from which facts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cites: Vec<Cite>,
    /// The file of a folder outside that it is, if it came from one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_file: Option<FromFile>,
    /// Whether it is in the trash. A version with this mark still holds what was there, so a new version without it
    /// brings all back.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub trashed: bool,
    /// What someone who may not decide it wants for the page, until a person answers. Only a server writes this, and the
    /// page stays as it is meanwhile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asks: Option<Asks>,
}

/// What someone wants for a page and only a person decides.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Asks {
    /// The page has the yes of a person and should go to the trash. It is not there yet.
    Trash,
    /// A person put the page into the trash, and it should come back. It is still there.
    Back,
}

/// What an artifact holds.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Body {
    /// A document in Markdown. HTML in it is read as plain words.
    Markdown(String),
    /// A page in HTML. It is shown without scripts or network.
    Html(String),
    /// Rows under named columns.
    Table(Table),
    /// Any other data.
    Json(Value),
    /// Anything else, such as an image.
    File(File),
    /// Many files, each under its path, such as `skills/search/SKILL.md`. The files are kept outside the store.
    ///
    /// [`Artifact::read`] refuses a path that leads out of the folder, or that some computer cannot hold. Two names
    /// can still be one on a Mac, if they write the same accent in two ways. So never write over a file you just made.
    Folder(BTreeMap<String, FileRef>),
    /// A canvas of elements, frames and references.
    Canvas(Canvas),
}

/// A file that is kept outside the store.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileRef {
    /// The SHA-256 of the bytes, as 64 lower case hex digits.
    pub sha256: String,
    /// How many bytes there are.
    pub size: u64,
}

/// Rows under named columns. The first cell of a row is its name.
#[derive(Clone, Debug, PartialEq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Table {
    /// The column names.
    pub columns: Vec<String>,
    /// The rows, each with one cell for every column.
    pub rows: Vec<Vec<Value>>,
}

/// A file with its type.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct File {
    /// Its name, for a download. It never decides where bytes are read.
    pub name: String,
    /// Its media type, such as `image/png`.
    pub media: String,
    /// The bytes, or where they are.
    pub bytes: Bytes,
}

/// The type of a file that people open with a program of their own, by the ending of its name. `None` for all others.
pub fn document_type(name: &str) -> Option<&'static str> {
    let (_, ending) = name.rsplit_once('.')?;
    match &*ending.to_ascii_lowercase() {
        "xlsx" => Some("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
        "docx" => Some("application/vnd.openxmlformats-officedocument.wordprocessingml.document"),
        "pptx" => Some("application/vnd.openxmlformats-officedocument.presentationml.presentation"),
        "pdf" => Some("application/pdf"),
        _ => None,
    }
}

/// The bytes of a file.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Bytes {
    /// A small file, kept in the fact.
    Base64(String),
    /// A large file, kept outside the store under its hash.
    Outside {
        /// The SHA-256 of the bytes, as 64 lower case hex digits.
        sha256: String,
        /// How many bytes there are.
        size: u64,
    },
}

/// One place in an artifact, and the fact it comes from.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cite {
    /// The place.
    pub at: Place,
    /// The fact. Its exact version is in the artifact's `rests_on`, and only there.
    pub key: Key,
}

/// A place in an artifact, named so that it can be found again in a later version.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Place {
    /// Exact words in one paragraph, heading or list item.
    Passage {
        /// The words.
        quote: String,
        /// The text just before them, to tell equal words apart.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        before: String,
        /// The text just after them.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        after: String,
    },
    /// One cell of a table.
    Cell {
        /// The first cell of the row.
        row: String,
        /// The name of the column.
        column: String,
        /// The heading above the table. It is needed only if two tables have this row and column.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        heading: Option<String>,
    },
    /// The part of a page with this `id`.
    Element(String),
}

/// What a person or an agent said about one version of a fact, under the single name `_review`.
///
/// The fact that holds it rests on that version, and its `text` holds the words.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Review {
    /// What was done.
    pub act: Act,
    /// Where, if it is about one place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<Place>,
    /// Who says so. This is a claim: only the seal can be checked.
    pub by: String,
    /// The comment or the question whose thread it goes on with, if it does not begin one. Such a one is never open by
    /// itself: its thread is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<Key>,
    /// Whom it names, such as `people/tom` or `agents/stock`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mentions: Vec<Key>,
    /// If it takes a decision back: the version that is approved after that, if one is. It stands in what the fact rests
    /// on, never in the value: see [`Review::taken_back`].
    #[serde(skip)]
    pub left: Option<Version>,
    /// The mark of the review app, which only the holder of its key can make.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seal: Option<String>,
}

/// What a review does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Act {
    /// Says something. It is open while its fact is proposed.
    Comment,
    /// Accepts this version.
    Approve,
    /// Asks for a better version.
    Refuse,
    /// Lets the work that made this version go on with it. A person has yet to sign that work, so this is no approval.
    LetOn,
    /// Takes back what was last decided about this version, as if nobody had said it.
    TakeBack,
}

impl Act {
    /// Whether work goes on after this. Only `Approve` says that a person approved something.
    pub fn goes_on(self) -> bool {
        matches!(self, Self::Approve | Self::LetOn)
    }

    /// What `LetOn` means, in the same words everywhere. `by` is the person, as a reader calls them.
    pub fn let_on(by: Option<&str>) -> String {
        format!("{} let the work go on with this, and it is not signed yet", by.unwrap_or("A person"))
    }
}

/// Why a value marked as an artifact, a review or a tip is not one.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("this value has the mark `{mark}` but cannot be read: {problem}")]
pub struct InvalidShape {
    pub(crate) mark: &'static str,
    pub(crate) problem: String,
}

impl Artifact {
    /// Reads the artifact in a fact. `None` means that the fact is not an artifact.
    pub fn read(fact: &Fact) -> Option<Result<Self, InvalidShape>> {
        Some(unwrap::<Self>(&fact.value, ARTIFACT)?.and_then(|artifact| match artifact.problem() {
            Some(problem) => Err(InvalidShape { mark: ARTIFACT, problem }),
            None => Ok(artifact),
        }))
    }

    /// Whether a fact is an artifact in the trash. No list and no search shows it, and who names it can still read it.
    pub fn is_trashed(fact: &Fact) -> bool {
        // Most are not, and reading each of them as a whole would take long.
        fact.value[ARTIFACT]["trashed"] == true
            && matches!(Self::read(fact), Some(Ok(Self { trashed: true, .. })))
    }

    /// What someone wants for the page that this fact holds, if a person has yet to answer.
    pub fn asks(fact: &Fact) -> Option<Asks> {
        // Most ask nothing, and reading each of them as a whole would take long.
        fact.value[ARTIFACT]["asks"].as_str()?;
        Self::read(fact)?.ok()?.asks
    }

    /// The value to store.
    pub fn to_value(&self) -> Value {
        wrap(self, ARTIFACT)
    }

    /// The hash and the size of each file that is kept outside the store.
    pub fn files(&self) -> Vec<(&str, u64)> {
        match &self.body {
            Body::File(File { bytes: Bytes::Outside { sha256, size }, .. }) => vec![(sha256, *size)],
            Body::Folder(files) => files.values().map(|file| (file.sha256.as_str(), file.size)).collect(),
            _ => Vec::new(),
        }
    }

    fn problem(&self) -> Option<String> {
        if let Some(problem) =
            self.from_file.as_ref().and_then(|file| file.problem().or_else(|| bad_hash(&file.sha256)))
        {
            return Some(format!("`from_file`: {problem}"));
        }
        match &self.body {
            Body::Table(Table { columns, rows }) => {
                let (index, row) = rows.iter().enumerate().find(|(_, row)| row.len() != columns.len())?;
                let (row, cells, columns) = (index + 1, row.len(), columns.len());
                Some(format!(
                    "row {row} has {cells} cells and there are {columns} columns: give each column a cell, or null"
                ))
            }
            Body::File(File { bytes: Bytes::Outside { sha256, .. }, .. }) => bad_hash(sha256),
            Body::Folder(files) => {
                let hash =
                    |(path, file): (&String, &FileRef)| Some(format!("{path}: {}", bad_hash(&file.sha256)?));
                path::problem(files.keys().map(String::as_str)).or_else(|| files.iter().find_map(hash))
            }
            Body::Canvas(canvas) => canvas.problem(),
            _ => None,
        }
    }
}

pub(crate) fn bad_hash(sha256: &str) -> Option<String> {
    let hex = |c: char| c.is_ascii_digit() || ('a'..='f').contains(&c);
    let good = sha256.len() == 64 && sha256.chars().all(hex);
    (!good).then(|| "`sha256` must be 64 lower case hex digits".to_owned())
}

impl Review {
    /// One that says no more than what was done and by whom.
    pub fn new(act: Act, by: impl Into<String>) -> Self {
        Self { act, at: None, by: by.into(), to: None, mentions: Vec::new(), left: None, seal: None }
    }

    /// Reads the review in a fact. `None` means that the fact is not a review.
    pub fn read(fact: &Fact) -> Option<Result<Self, InvalidShape>> {
        let mut said: Self = match unwrap(&fact.value, REVIEW)? {
            Ok(said) => said,
            Err(bad) => return Some(Err(bad)),
        };
        if said.act == Act::Refuse && fact.status == Status::Superseded {
            said.act = Act::TakeBack;
            let mut links = fact.rests_on.iter();
            let about = links.next().map(|link| &link.key);
            said.left = links.next().filter(|link| Some(&link.key) == about).map(|link| link.version);
        }
        Some(Ok(said))
    }

    /// The fact that takes back what was decided about this version. `left` is the version that is approved after that.
    ///
    /// Factkeep 0.1 leaves out a decision that it cannot read, so with a word that it does not know it would go on
    /// counting the yes. It reads this one as a refusal, and only the status says that it is none.
    #[must_use]
    pub fn taken_back(by: impl Into<String>, about: &Dependency, left: Option<Version>) -> Fact {
        let mut fact = Fact::new(Self::new(Act::Refuse, by).to_value(), Kind::Asserted, Status::Superseded);
        let left = left.map(|version| Dependency::new(about.key.clone(), version));
        fact.rests_on = std::iter::once(about.clone()).chain(left).collect();
        fact
    }

    /// The value to store.
    pub fn to_value(&self) -> Value {
        wrap(self, REVIEW)
    }

    /// The scope that holds every review of a fact. It also holds those of facts below it, so check what each
    /// review rests on.
    pub fn scope(of: &Key) -> Key {
        below(of, None)
    }

    /// The key of the latest decision about a fact. Its history holds the earlier ones.
    pub fn decision_key(of: &Key) -> Key {
        below(of, Some("decision"))
    }

    /// The fact that a key holds the decision about. `None` if it is no key of a decision.
    pub fn decides(key: &Key) -> Option<Key> {
        let of = key.as_str().strip_prefix(REVIEWS)?.strip_prefix('/')?.strip_suffix("/decision")?;
        Some(Key::known(of.into()))
    }

    /// The key of a comment about a fact. Take the first number that is free.
    pub fn comment_key(of: &Key, number: u64) -> Key {
        below(of, Some(&format!("c{number}")))
    }

    /// The fact that a key holds a comment about, and the number of the comment. `None` if it is no key of a comment.
    pub fn comments_on(key: &Key) -> Option<(Key, u64)> {
        let (of, number) = key.as_str().strip_prefix(REVIEWS)?.strip_prefix('/')?.rsplit_once("/c")?;
        let (of, number) = (Key::parse(of).ok()?, number.parse().ok()?);
        // Such as `c01`, which nobody gives.
        (Self::comment_key(&of, number) == *key).then_some((of, number))
    }

    /// Where every review is kept.
    pub fn place() -> Key {
        Key::known(REVIEWS.into())
    }

    /// Whether a key belongs to a review.
    pub fn is_review_key(key: &Key) -> bool {
        key.is_within(&Self::place())
    }

    /// The version of `of` that a stored review is about.
    pub fn version_of(record: &Record, of: &Key) -> Option<Version> {
        let about = |source: &&Dependency| source.key == *of;
        record.fact.rests_on.iter().find(about).map(|source| source.version)
    }
}

fn below(of: &Key, name: Option<&str>) -> Key {
    let name = name.map(|name| format!("/{name}")).unwrap_or_default();
    Key::known(format!("{REVIEWS}/{of}{name}"))
}

pub(crate) fn unwrap<T: DeserializeOwned>(
    value: &Value,
    mark: &'static str,
) -> Option<Result<T, InvalidShape>> {
    let object = value.as_object().filter(|object| object.len() == 1)?;
    let inner = object.get(mark)?;
    Some(serde_json::from_value(inner.clone()).map_err(|e| InvalidShape { mark, problem: e.to_string() }))
}

pub(crate) fn wrap(shape: &impl Serialize, mark: &str) -> Value {
    // These shapes hold only strings, numbers and JSON, so this cannot fail.
    serde_json::json!({ mark: shape })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn fact(value: Value) -> Fact {
        Fact::new(value, Kind::Derived, Status::Proposed)
    }

    fn refusal(value: Value) -> String {
        Artifact::read(&fact(value)).unwrap().unwrap_err().to_string()
    }

    /// Scenario: artifacts: Every kind of artifact is read back
    #[test]
    fn every_body_survives_a_round_trip() {
        let cell = Place::Cell { row: "Search".into(), column: "Spend".into(), heading: None };
        let quote = Place::Passage { quote: "41,200".into(), before: "was ".into(), after: String::new() };
        let key = Key::parse("spend/search").unwrap();
        let places = [cell, quote, Place::Element("total".into())];
        let cites: Vec<_> = places.into_iter().map(|at| Cite { at, key: key.clone() }).collect();
        let from = Some(FromFile {
            folder: Key::parse("sys/folders/shop").unwrap(),
            path: "Chi tiêu/Tháng 7.md".into(),
            sha256: "0f".repeat(32),
        });
        let file = |bytes| Body::File(File { name: "a.png".into(), media: "image/png".into(), bytes });
        for body in [
            Body::Markdown("# Spend\n".into()),
            Body::Html("<p id=\"total\">1</p>".into()),
            Body::Table(Table { columns: vec!["Channel".into()], rows: vec![vec![json!("Search")]] }),
            Body::Json(json!({"limits": [1, 2.5, null]})),
            file(Bytes::Base64("AAEC".into())),
            file(Bytes::Outside { sha256: "0f".repeat(32), size: 9_000_000 }),
            Body::Folder(BTreeMap::from([(
                "css/site.css".into(),
                FileRef { sha256: "0f".repeat(32), size: 120 },
            )])),
            Body::Folder(BTreeMap::new()),
        ] {
            let artifact = Artifact {
                title: "Chi tiêu".into(),
                body,
                cites: cites.clone(),
                from_file: from.clone(),
                trashed: from.is_some(),
                asks: from.as_ref().map(|_| Asks::Back),
            };
            let text = serde_json::to_string(&fact(artifact.to_value())).unwrap();
            let stored: Fact = serde_json::from_str(&text).unwrap();
            assert_eq!(Artifact::read(&stored).unwrap().unwrap(), artifact);
        }
    }

    #[test]
    fn a_file_outside_that_leads_astray_is_refused() {
        let file = |folder: &str, path: &str| {
            let from = json!({"folder": folder, "path": path, "sha256": "0f".repeat(32)});
            Artifact::read(&fact(
                json!({"_artifact": {"title": "A", "body": {"markdown": "x"}, "from_file": from}}),
            ))
        };
        file("sys/folders/shop", "Notes/Weekly plan.md").unwrap().unwrap();
        for (folder, path, says) in [
            ("sys/folders/shop", "../x", "`..`"),
            ("sys/folders/shop", "/etc/x", "empty name"),
            ("sys/folders/shop", "", "empty name"),
            ("notes/shop", "x", "no place for the rule"),
            ("sys/folders/shop/more", "x", "no place for the rule"),
        ] {
            let refused = file(folder, path).unwrap().unwrap_err().to_string();
            assert!(refused.contains(says) && refused.contains("from_file"), "{refused}");
        }
    }

    #[test]
    fn names_the_files_outside() {
        let hash = "a".repeat(64);
        for (body, files) in [
            (
                json!({"folder": {"x/a.md": {"sha256": hash, "size": 3}, "b": {"sha256": hash, "size": 4}}}),
                vec![4, 3],
            ),
            (
                json!({"file": {"name": "a", "media": "b", "bytes": {"outside": {"sha256": hash, "size": 5}}}}),
                vec![5],
            ),
            (json!({"file": {"name": "a", "media": "b", "bytes": {"base64": ""}}}), vec![]),
            (json!({"markdown": "words"}), vec![]),
        ] {
            let artifact =
                Artifact::read(&fact(json!({"_artifact": {"title": "A", "body": body}}))).unwrap().unwrap();
            assert_eq!(
                artifact.files(),
                files.into_iter().map(|size| (hash.as_str(), size)).collect::<Vec<_>>()
            );
        }
    }

    /// Scenario: artifacts: A field of an artifact is misspelled
    #[test]
    fn a_misspelled_field_is_named() {
        let good = json!({"title": "A", "body": {"markdown": ""}});
        for (field, part) in [("cite", &[] as &[&str]), ("collumns", &["body", "table"])] {
            let mut artifact = good.clone();
            if !part.is_empty() {
                artifact["body"] = json!({"table": {"columns": [], "rows": []}});
            }
            let at = part.iter().fold(&mut artifact, |value, name| &mut value[*name]);
            at[field] = json!([]);
            assert!(refusal(json!({"_artifact": artifact})).contains(field));
        }
        assert!(refusal(json!({"_artifact": 3})).contains("has the mark `_artifact`"));
    }

    #[test]
    fn a_ragged_table_and_a_hash_that_is_a_path_are_refused() {
        let table = json!({"table": {"columns": ["A", "B"], "rows": [[1, 2], [1]]}});
        assert!(refusal(json!({"_artifact": {"title": "A", "body": table}})).contains("row 2 has 1 cells"));
        for sha256 in ["../../etc/passwd".to_owned(), "0F".repeat(32), format!("../{}", "0".repeat(61))] {
            let bytes = json!({"outside": {"sha256": sha256, "size": 1}});
            let file = json!({"file": {"name": "a", "media": "a/b", "bytes": bytes}});
            assert!(
                refusal(json!({"_artifact": {"title": "A", "body": file}})).contains("64 lower case hex")
            );
        }
    }

    /// Scenario: artifacts: A folder holds a path that leads out of it
    #[test]
    fn a_folder_with_a_bad_path_or_hash_is_refused() {
        let hash = "0f".repeat(32);
        for (path, sha256, reason) in [
            ("a/../../b", &*hash, "a/../../b"),
            ("good.md", "../x", "good.md"),
            ("good.md", "../x", "64 lower case hex"),
        ] {
            let body = json!({"folder": {path: {"sha256": sha256, "size": 1}}});
            assert!(refusal(json!({"_artifact": {"title": "A", "body": body}})).contains(reason));
        }
    }

    /// Scenario: artifacts: An ordinary fact is not an artifact
    #[test]
    fn ordinary_facts_are_left_alone() {
        for value in
            [json!(7), json!({"artifact": 1}), json!({"_artifacts": 1}), json!({"_artifact": 1, "hours": 3})]
        {
            assert!(Artifact::read(&fact(value.clone())).is_none(), "{value}");
            assert!(Review::read(&fact(value)).is_none());
        }
    }

    #[test]
    fn reviews_have_keys_that_name_their_fact() {
        let report = Key::parse("reports/q3").unwrap();
        assert_eq!(Review::decision_key(&report).as_str(), "sys/reviews/reports/q3/decision");
        assert_eq!(Review::decides(&Review::decision_key(&report)), Some(report.clone()));
        for other in ["sys/reviews/decision", "sys/reviews/a/c1", "a/decision", "sys/reviews/a/decision/c1"] {
            assert_eq!(Review::decides(&Key::parse(other).unwrap()), None, "{other}");
        }
        assert_eq!(Review::comment_key(&report, 12), Key::parse("sys/reviews/reports/q3/c12").unwrap());
        assert!(Review::comment_key(&report, 1).is_within(&Review::scope(&report)));
        assert!(Review::is_review_key(&Review::scope(&report)));
        assert!(!Review::is_review_key(&Key::parse("sys/reviews-2025/a").unwrap()));
        assert!(!Review::is_review_key(&Key::parse("reviews/a").unwrap()));
    }

    /// Scenario: decide-today: The program from before reads it
    #[test]
    fn what_takes_back_is_a_refusal_for_0_1() {
        /// What 0.1 knows of a review. It leaves out what it cannot read.
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Before {
            act: ActBefore,
            #[allow(dead_code, reason = "0.1 refuses a field that it does not know")]
            by: String,
        }
        #[derive(Debug, PartialEq, Deserialize)]
        #[serde(rename_all = "snake_case")]
        enum ActBefore {
            Comment,
            Approve,
            Refuse,
            LetOn,
        }
        let page = Key::parse("shop/launch").unwrap();
        let about = Dependency::new(page.clone(), Version(9));
        for left in [None, Some(Version(7))] {
            let fact = Review::taken_back("people/ana", &about, left);
            let before: Before = serde_json::from_value(fact.value["_review"].clone()).unwrap();
            assert_eq!(before.act, ActBefore::Refuse);
            // 0.1 takes the first that is about the page.
            assert_eq!(fact.rests_on.iter().find(|link| link.key == page), Some(&about));
            let now = Review::read(&fact).unwrap().unwrap();
            assert_eq!((now.act, now.left), (Act::TakeBack, left));
        }
        let no =
            Fact::new(Review::new(Act::Refuse, "people/ana").to_value(), Kind::Asserted, Status::Disputed);
        assert_eq!(Review::read(&no).unwrap().unwrap().act, Act::Refuse);
    }

    /// The seal of the review app covers a value as text, so equal values must give equal text.
    #[test]
    fn equal_values_are_written_alike() {
        let (one, two) = (r#"{"b":1,"a":{"d":2,"c":3}}"#, r#"{"a":{"c":3,"d":2},"b":1}"#);
        let text = |json: &str| serde_json::from_str::<Value>(json).unwrap().to_string();
        assert_eq!(text(one), text(two));
    }
}
