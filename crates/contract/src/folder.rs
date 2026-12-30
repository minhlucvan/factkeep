use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::artifact::{InvalidShape, unwrap, wrap};
use crate::reserved::FOLDER;
use crate::{Fact, Key, path};

const KEEPER: &str = "say which login keeps the folder in step, such as `agents/admin`";

/// The rule of a folder outside that stays in step with this workspace. It is the value of a fact at
/// `sys/folders/NAME`, under the name `_folder`.
///
/// An agent may suggest one. Only a version that a person approved counts.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Folder {
    /// The parts that come in. Whatever is in none of them stays out.
    pub parts: Vec<Part>,
    /// What stays out, and why, for the person who reads the rule. It holds inside a part too.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub out: Vec<LeftOut>,
    /// How much in the parts the program itself held back when it suggested the rule. `None` means that nobody knows,
    /// and an empty list that it was nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held: Option<Vec<HeldBack>>,
    /// Whether Excel, Word and PowerPoint files come in too. A rule without this word keeps them back, and whoever approved
    /// it was told so. An older program refuses a rule with it, and then keeps nothing in step.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub office: bool,
    /// The login that keeps the folder in step, such as `agents/admin`. Nobody else can say which file a page is.
    pub kept_by: Key,
}

/// A part of the folder that comes in.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    /// Its path from the top of the folder, such as `Notes/Weekly`. The whole folder is `.`.
    pub path: String,
    /// Its pages lie below this key.
    pub to: Key,
    /// How many files it had when the rule was suggested.
    pub files: u32,
}

/// A part of the folder that stays out.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeftOut {
    /// Its path from the top of the folder.
    pub path: String,
    /// Why.
    pub why: String,
}

/// How many files and folders stay on the computer for one reason. A folder counts once, with all that is in it.
///
/// This is all that leaves the computer about them. So the reason is one of a few and no text, or a name could be in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeldBack {
    /// The reason.
    pub why: HeldFor,
    /// How many.
    pub count: u32,
}

/// Why the program holds something back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HeldFor {
    /// The name or the text looks like one for keys or logins.
    Key,
    /// Its name begins with a dot.
    Hidden,
    /// Git ignores it.
    Ignored,
    /// It is a link.
    Link,
    /// It is larger than a page can be.
    TooLarge,
    /// It is neither text nor a picture.
    NoText,
    /// Not every computer can hold a file with this name.
    BadName,
    /// Something else, such as a file that cannot be read.
    Other,
}

/// The file of a folder outside that a page is. It stays with the page in every version, also after a change here.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FromFile {
    /// The rule of the folder, such as `sys/folders/shop`.
    pub folder: Key,
    /// The path from the top of the folder, exactly as it is there.
    pub path: String,
    /// The SHA-256 of the bytes that last came from there, as 64 lower case hex digits. A version came from the folder
    /// if it holds these bytes, so nobody takes the change of a person for one of the folder.
    pub sha256: String,
}

impl FromFile {
    /// The words that the program of the folder puts beside a page that it brings. They say nothing that the page does
    /// not know by itself.
    #[must_use]
    pub fn words(&self) -> String {
        let folder = self.folder.as_str().rsplit('/').next().unwrap_or_default();
        format!("From the folder {folder}.\n")
    }

    pub(crate) fn problem(&self) -> Option<String> {
        if !Folder::is_place(&self.folder) {
            return Some(format!(
                "`{}` is no place for the rule of a folder: use one such as `{}/shop`",
                self.folder,
                Folder::SCOPE
            ));
        }
        path::problem([self.path.as_str()])
    }
}

impl Folder {
    /// Every rule is directly below this key.
    pub const SCOPE: &str = "sys/folders";
    /// What the path of the whole folder is.
    pub const WHOLE: &str = ".";

    /// Whether the rule of a folder can be at this key.
    pub fn is_place(key: &Key) -> bool {
        key.as_str().rsplit_once('/').is_some_and(|(place, _)| place == Self::SCOPE)
    }

    /// Reads the rule in a fact. `None` means that the fact is no rule of a folder.
    pub fn read(fact: &Fact) -> Option<Result<Self, InvalidShape>> {
        Self::read_value(&fact.value)
    }

    pub(crate) fn read_value(value: &Value) -> Option<Result<Self, InvalidShape>> {
        let wrong = |problem| InvalidShape { mark: FOLDER, problem };
        if value.get(FOLDER).is_some_and(|rule| rule.is_object() && rule.get("kept_by").is_none()) {
            return Some(Err(wrong(format!("it has no `kept_by`: {KEEPER}"))));
        }
        Some(unwrap::<Self>(value, FOLDER)?.and_then(|folder| match folder.problem() {
            Some(problem) => Err(wrong(problem)),
            None => Ok(folder),
        }))
    }

    /// The value to store.
    pub fn to_value(&self) -> Value {
        wrap(self, FOLDER)
    }

    fn problem(&self) -> Option<String> {
        if self.parts.is_empty() {
            return Some("it names no part of the folder: say what comes in, and where it goes".into());
        }
        let has_a_name = ["agents/", "people/"].iter().any(|place| self.kept_by.as_str().starts_with(place));
        if !has_a_name {
            return Some(format!("`{}` in `kept_by` is no whole name: {KEEPER}", self.kept_by));
        }
        let paths = self.parts.iter().map(|part| &part.path).chain(self.out.iter().map(|out| &out.path));
        let wrong = paths.filter(|path| *path != Self::WHOLE).find_map(|path| path::problem([path.as_str()]));
        wrong.or_else(|| {
            let part = self.parts.iter().find(|part| part.to.is_within(&Key::known("sys".into())))?;
            Some(format!(
                "`{}` would go to `{}`, which belongs to Factkeep: use another key",
                part.path, part.to
            ))
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::{Kind, Status, StoreError, Write, belongs_to_tasks, is_kept};

    fn key(text: &str) -> Key {
        Key::parse(text).unwrap()
    }

    fn rule(path: &str, to: &str) -> Folder {
        let out = LeftOut { path: "raw".into(), why: "raw data".into() };
        Folder {
            parts: vec![Part { path: path.into(), to: key(to), files: 41 }],
            out: vec![out],
            held: None,
            office: false,
            kept_by: key("agents/admin"),
        }
    }

    fn fact(value: Value) -> Fact {
        Fact::new(value, Kind::Asserted, Status::Proposed)
    }

    #[test]
    fn a_rule_is_read_as_it_was_written() {
        for path in [".", "Notes/Weekly plan"] {
            let rule = rule(path, "notes");
            assert_eq!(Folder::read(&fact(rule.to_value())), Some(Ok(rule)));
        }
        assert_eq!(Folder::read(&fact(json!(1))), None);
    }

    #[test]
    fn a_rule_that_leads_astray_is_refused() {
        let none = Folder {
            parts: Vec::new(),
            out: Vec::new(),
            held: None,
            office: false,
            kept_by: key("agents/admin"),
        };
        for (wrong, says) in [
            (rule("../other", "notes"), "`..`"),
            (rule("/etc", "notes"), "empty name"),
            (rule("notes", "sys/tasks"), "belongs to Factkeep"),
            (none, "names no part"),
            (Folder { kept_by: key("admin"), ..rule(".", "notes") }, "`agents/admin`"),
        ] {
            let refused = Folder::read(&fact(wrong.to_value())).unwrap().unwrap_err().to_string();
            assert!(refused.contains(says), "{refused}");
        }
    }

    /// Scenario: folder-sync: The program holds something back
    #[test]
    fn what_is_held_back_has_a_number_and_no_name() {
        let two = HeldBack { why: HeldFor::Key, count: 2 };
        for held in [None, Some(Vec::new()), Some(vec![two])] {
            let rule = Folder { held, ..rule(".", "notes") };
            assert_eq!(Folder::read(&fact(rule.to_value())), Some(Ok(rule)), "nothing and unknown differ");
        }
        for wrong in [
            json!([{"why": "notes/bank.txt", "count": 1}]),
            json!([{"why": "key", "count": 1, "path": "notes/bank.txt"}]),
            json!([{"why": "key", "count": "bank.txt"}]),
        ] {
            let mut value = rule(".", "notes").to_value();
            value["_folder"]["held"] = wrong;
            assert!(Folder::read(&fact(value)).unwrap().is_err());
        }
    }

    /// Scenario: agent-documents: A rule from before Office files
    #[test]
    fn a_rule_says_that_office_files_come_in() {
        // Without the word nothing is another, to the byte, so an older program goes on reading it.
        let old = r#"{"_folder":{"kept_by":"agents/admin","out":[{"path":"raw","why":"raw data"}],"parts":[{"files":41,"path":".","to":"notes"}]}}"#;
        let read = |text: &str| Folder::read(&fact(serde_json::from_str(text).unwrap())).unwrap();
        assert_eq!(read(old), Ok(rule(".", "notes")));
        assert_eq!(rule(".", "notes").to_value().to_string(), old);
        let new = Folder { office: true, ..rule(".", "notes") };
        assert!(new.to_value().to_string().contains(r#""office":true"#));
        assert_eq!(read(&new.to_value().to_string()), Ok(new));
        // Every program refuses a word that it does not know, as one of before this does with `office`.
        let refused = read(&old.replace(r#""parts""#, r#""later":true,"parts""#)).unwrap_err().to_string();
        assert!(refused.contains("later"), "{refused}");
    }

    #[test]
    fn a_rule_says_who_keeps_the_folder() {
        let mut value = rule(".", "notes").to_value();
        value["_folder"].as_object_mut().unwrap().remove("kept_by");
        let refused = Folder::read(&fact(value)).unwrap().unwrap_err().to_string();
        assert!(refused.contains("kept_by") && refused.contains("agents/admin"), "{refused}");
    }

    #[test]
    fn a_rule_has_a_place_of_its_own() {
        let at = key("sys/folders/shop");
        assert!(Folder::is_place(&at) && is_kept(&at));
        assert!(!belongs_to_tasks(&at), "an agent may suggest one");
        assert!(!Folder::is_place(&key("sys/folders/shop/more")) && !Folder::is_place(&key("notes/shop")));
        let write = |key: &Key, value| Write::new(key.clone(), fact(value)).check();
        write(&at, rule(".", "notes").to_value()).unwrap();
        for (key, value) in [(&at, json!(1)), (&key("notes/shop"), rule(".", "notes").to_value())] {
            assert!(matches!(write(key, value), Err(StoreError::WrongFolder { .. })), "{key}");
        }
    }
}
