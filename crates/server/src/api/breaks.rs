//! What an old program would miss, between two descriptions of the server.
//!
//! The rules are the table in the design: a new address, a new field in an answer and a field that a request can leave out
//! change nothing for it. All else that is not only words does.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_team::shapes::Role;
use serde_json::{Value, json};

/// Which way a shape goes.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Way {
    Asked,
    Answered,
}

struct Breaks<'a> {
    old: &'a Value,
    new: &'a Value,
    /// The shapes that a program reads and may give back.
    both: BTreeSet<&'a str>,
    seen: BTreeSet<(Way, &'a str, &'a str)>,
    found: BTreeSet<String>,
}

/// Each line names one thing that breaks a program made for the old description.
pub(super) fn breaks(old: &Value, new: &Value) -> BTreeSet<String> {
    let mut asked = BTreeSet::new();
    let mut answered = BTreeSet::new();
    each_action(old, |_, action| {
        reach(old, &action["requestBody"], &mut asked);
        reach(old, &action["responses"], &mut answered);
    });
    let asked: BTreeSet<&str> = asked.iter().map(|name| plain(name)).collect();
    let both = answered.into_iter().filter(|name| asked.contains(plain(name))).collect();
    let mut breaks = Breaks { old, new, both, seen: BTreeSet::new(), found: BTreeSet::new() };
    each_action(old, |name, action| breaks.action(&name, action));
    breaks.found
}

fn each_action<'a>(said: &'a Value, mut each: impl FnMut(String, &'a Value)) {
    for (path, actions) in said["paths"].as_object().into_iter().flatten() {
        for (method, action) in actions.as_object().into_iter().flatten() {
            each(format!("{} {path}", method.to_uppercase()), action);
        }
    }
}

/// The name without what is added where the asked shape differs from the answered one.
fn plain(name: &str) -> &str {
    name.strip_suffix("Asked").unwrap_or(name)
}

fn target<'a>(said: &'a Value, shape: &'a Value) -> (Option<&'a str>, &'a Value) {
    match shape["$ref"].as_str().and_then(|to| to.strip_prefix(super::openapi::PLACE)) {
        Some(name) => (Some(name), &said["components"]["schemas"][name]),
        None => (None, shape),
    }
}

/// Collects the names of all shapes that this one leads to.
fn reach<'a>(said: &'a Value, shape: &'a Value, found: &mut BTreeSet<&'a str>) {
    if let (Some(name), inner) = target(said, shape)
        && found.insert(name)
    {
        reach(said, inner, found);
    }
    match shape {
        Value::Object(fields) => fields.values().for_each(|inner| reach(said, inner, found)),
        Value::Array(items) => items.iter().for_each(|inner| reach(said, inner, found)),
        _ => {}
    }
}

fn list(value: &Value) -> Vec<&Value> {
    match value {
        Value::Array(items) => items.iter().collect(),
        Value::Null => Vec::new(),
        one => vec![one],
    }
}

/// The words of a closed list, and the other forms that a value may have, each under what tells it from the others.
fn forms(shape: &Value) -> (BTreeSet<String>, BTreeMap<String, &Value>) {
    let mut words = BTreeSet::new();
    let mut others = BTreeMap::new();
    let told = |one: &Value| -> Vec<String> {
        let one = one.as_object();
        let word = one.and_then(|one| one.get("const")).into_iter();
        word.chain(one.and_then(|one| one.get("enum")).map(list).unwrap_or_default())
            .map(ToString::to_string)
            .collect()
    };
    words.extend(told(shape));
    for of in ["oneOf", "anyOf", "allOf"] {
        for one in list(&shape[of]) {
            let said = told(one);
            if !said.is_empty() {
                words.extend(said);
                continue;
            }
            let tag = one["properties"]
                .as_object()
                .into_iter()
                .flatten()
                .find_map(|(name, inner)| Some(format!("{name}={}", inner.get("const")?)));
            let name = one["$ref"].as_str().map(|name| plain(name).to_owned());
            let name = name.or(tag).unwrap_or_else(|| format!("{}{}", one["type"], one["required"]));
            others.insert(name, one);
        }
    }
    (words, others)
}

impl<'a> Breaks<'a> {
    fn say(&mut self, what: String) {
        self.found.insert(what);
    }

    fn action(&mut self, name: &str, old: &'a Value) {
        let (method, path) = name.split_once(' ').unwrap_or_default();
        let new = &self.new["paths"][path][method.to_ascii_lowercase()];
        if new.is_null() {
            return self.say(format!("{name} is gone"));
        }
        if old["operationId"] != new["operationId"] {
            self.say(format!("{name} is no longer called {}", old["operationId"]));
        }
        let role = |action: &Value| {
            // An action without a role needs no login at all.
            action.get("x-role").and_then(|role| serde_json::from_value::<Role>(role.clone()).ok())
        };
        if role(new) > role(old) {
            self.say(format!("{name} needs {}", new["x-role"]));
        }
        let find = |action: &'a Value, name: &Value| {
            list(&action["parameters"]).into_iter().find(|one| one["name"] == *name)
        };
        for one in list(&new["parameters"]) {
            if one["required"] == true && find(old, &one["name"]).is_none_or(|old| old["required"] != true) {
                self.say(format!("{name} needs {}", one["name"]));
            }
        }
        for one in list(&old["parameters"]) {
            match find(new, &one["name"]) {
                Some(new) => {
                    self.shape(
                        &one["schema"],
                        &new["schema"],
                        Way::Asked,
                        &format!("{name} {}", one["name"]),
                    );
                }
                None => self.say(format!("{name} takes no {}", one["name"])),
            }
        }
        self.content(&old["requestBody"], &new["requestBody"], Way::Asked, &format!("{name} asked"));
        for (status, answer) in old["responses"].as_object().into_iter().flatten() {
            // Which refusals there are may change. That a refusal has a code and a message may not.
            match new["responses"].get(status) {
                Some(new) => self.content(answer, new, Way::Answered, &format!("{name} {status}")),
                None if status.starts_with('2') => self.say(format!("{name} no longer answers {status}")),
                None => {}
            }
        }
    }

    fn content(&mut self, old: &'a Value, new: &'a Value, way: Way, at: &str) {
        let kinds = |of: &Value| -> Vec<String> {
            of["content"].as_object().map(|kinds| kinds.keys().cloned().collect()).unwrap_or_default()
        };
        if kinds(old) != kinds(new) {
            return self.say(format!("{at} is now {:?}", kinds(new)));
        }
        for kind in kinds(old) {
            let schema = |of: &'a Value| &of["content"][&kind]["schema"];
            self.shape(schema(old), schema(new), way, at);
        }
    }

    fn shape(&mut self, old: &'a Value, new: &'a Value, way: Way, at: &str) {
        let ((old_name, old), (new_name, new)) = (target(self.old, old), target(self.new, new));
        let mut at = at.to_owned();
        if let Some(name) = old_name {
            // Each shape is compared once, and named by its own name.
            if !self.seen.insert((way, name, new_name.unwrap_or_default())) {
                return;
            }
            name.clone_into(&mut at);
        }
        self.fields(old, new, way, &at, old_name.is_some_and(|name| self.both.contains(name)));
        let ((old_words, old_forms), (new_words, new_forms)) = (forms(old), forms(new));
        // Whoever asks loses what goes away. Whoever reads an answer does not know what is new.
        let (gone, more) = match way {
            Way::Asked => (old_words.difference(&new_words), "no longer takes"),
            Way::Answered => (new_words.difference(&old_words), "has the new word"),
        };
        gone.for_each(|word| self.say(format!("{at} {more} {word}")));
        for (name, one) in &old_forms {
            match new_forms.get(name) {
                Some(new) => self.shape(one, new, way, &at),
                None if way == Way::Asked => self.say(format!("{at} no longer takes the form {name}")),
                None => {}
            }
        }
        for name in new_forms.keys().filter(|name| way == Way::Answered && !old_forms.contains_key(*name)) {
            self.say(format!("{at} has the new form {name}"));
        }
        let types = |shape: &'a Value| -> BTreeSet<String> {
            list(&shape["type"]).into_iter().map(ToString::to_string).collect()
        };
        let (old_types, new_types) = (types(old), types(new));
        // With closed forms, each form has its own type.
        if old_types.is_empty() == new_types.is_empty() {
            let (gone, more) = match way {
                Way::Asked => (old_types.difference(&new_types), "no longer takes"),
                Way::Answered => (new_types.difference(&old_types), "can now be"),
            };
            gone.for_each(|kind| self.say(format!("{at} {more} {kind}")));
        }
        for word in ["pattern", "format", "minimum", "maximum"] {
            if old.get(word) != new.get(word) {
                self.say(format!("{at}: `{word}` was {} and is {}", old[word], new[word]));
            }
        }
        for word in ["items", "additionalProperties"] {
            match (&old[word], &new[word]) {
                (old, new) if old.is_object() && new.is_object() => {
                    self.shape(old, new, way, &format!("{at}/{word}"));
                }
                (old, new) if old != new => self.say(format!("{at}: `{word}` was {old} and is {new}")),
                _ => {}
            }
        }
    }

    fn fields(&mut self, old: &'a Value, new: &'a Value, way: Way, at: &str, given_back: bool) {
        let none = &Value::Null;
        for (name, inner) in old["properties"].as_object().into_iter().flatten() {
            match new["properties"].get(name) {
                Some(new) => self.shape(inner, new, way, &format!("{at}/{name}")),
                None => self.say(format!("{at}/{name} is gone")),
            }
        }
        let needed = |shape: &'a Value| -> BTreeSet<&'a str> {
            list(shape.get("required").unwrap_or(none)).into_iter().filter_map(Value::as_str).collect()
        };
        let (old_needed, new_needed) = (needed(old), needed(new));
        match way {
            Way::Asked => new_needed
                .difference(&old_needed)
                .for_each(|name| self.say(format!("{at}/{name} is needed now"))),
            Way::Answered => old_needed
                .difference(&new_needed)
                .filter(|name| new["properties"].get(name).is_some())
                .for_each(|name| self.say(format!("{at}/{name} can be left out now"))),
        }
        if given_back {
            let old = &old["properties"];
            for name in new["properties"].as_object().into_iter().flatten().map(|(name, _)| name) {
                if old.get(name).is_none() {
                    self.say(format!("{at}/{name} is new, and whoever gives a {at} back would lose it"));
                }
            }
        }
    }
}

/// Scenario: one-interface: Someone breaks the protocol without noticing
#[test]
fn a_break_is_named() {
    let old = super::openapi::now();
    let shapes = "/components/schemas";
    let set = |at: &str, value: Value| -> Value {
        let mut new = old.clone();
        let (parent, name) = at.rsplit_once('/').unwrap_or_default();
        let name = name.replace("~1", "/");
        let parent = new.pointer_mut(parent).unwrap_or_else(|| panic!("nothing is at {at}"));
        match value {
            Value::Null => drop(parent.as_object_mut().and_then(|fields| fields.remove(&name))),
            value => parent[name] = value,
        }
        new
    };
    let found = |new: &Value| breaks(&old, new).into_iter().collect::<Vec<_>>().join("\n");
    assert_eq!(found(&old), "");
    let text = || json!({"type": "string"});
    // What is new and disturbs nobody.
    for (at, value) in [
        ("/paths/~1v1~1new".to_owned(), json!({"get": {}})),
        (format!("{shapes}/Me/properties/new"), text()),
        (format!("{shapes}/Get/properties/new"), text()),
        (format!("{shapes}/Me/description"), json!("Other words.")),
    ] {
        assert_eq!(found(&set(&at, value)), "", "{at}");
    }
    let word = json!({"oneOf": [{"const": "read"}, {"const": "work"}, {"const": "approve"}, {"const": "manage"}, {"const": "own"}]});
    for (at, value, says) in [
        ("/paths/~1v1~1me".to_owned(), Value::Null, "GET /v1/me is gone"),
        ("/paths/~1v1~1store~1get/post/x-role".into(), json!("work"), "POST /v1/store/get needs \"work\""),
        (format!("{shapes}/Me/properties/title"), Value::Null, "Me/title is gone"),
        (
            format!("{shapes}/Me/properties/title/type"),
            json!(["string", "null"]),
            "Me/title can now be \"null\"",
        ),
        (format!("{shapes}/Me/required"), json!(["name"]), "Me/title can be left out now"),
        (format!("{shapes}/Get/required"), json!(["at", "keys", "new"]), "Get/new is needed now"),
        (format!("{shapes}/Scan/properties/scope"), Value::Null, "Scan/scope is gone"),
        (format!("{shapes}/Role"), word, "Role has the new word \"own\""),
        (format!("{shapes}/Fact/properties/new"), text(), "Fact/new is new, and whoever gives a Fact back"),
        (format!("{shapes}/Key/pattern"), json!("^x$"), "Key: `pattern` was"),
    ] {
        let said = found(&set(&at, value));
        assert!(said.contains(says), "{at}: {said:?}");
    }
}

/// From the first release on, `docs/openapi-1.json` is what the program 0.1 had, and nobody changes it.
#[test]
fn it_still_serves_what_was_released() {
    let name = format!("docs/openapi-{}.json", factkeep_contract::wire::PROTOCOL);
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(&name);
    // Before the first release there is none, and nothing is kept for old programs.
    let Ok(text) = std::fs::read(path) else { return };
    let released = serde_json::from_slice(&text).unwrap_or_else(|error| panic!("{name}: {error}"));
    let found = breaks(&released, &super::openapi::now());
    assert!(
        found.is_empty(),
        "a program that was made for {name} would miss this. Leave the old way in, or raise `PROTOCOL` in \
         crates/contract/src/wire.rs:\n{}",
        found.into_iter().collect::<Vec<_>>().join("\n")
    );
}
