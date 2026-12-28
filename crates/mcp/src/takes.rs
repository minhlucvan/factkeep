//! What a tool takes, made from the type that reads it.
//!
//! An agent reads this in every session, so whatever says nothing to it is left out. The comments on the fields of these
//! types are therefore words for agents, and each one costs. A note for us is written with `//`.

use factkeep_app::nearest;
use rmcp::model::JsonObject;
use schemars::generate::SchemaSettings;
use schemars::{JsonSchema, Schema};
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

/// Reads the input of a tool. `null` counts as left out. If a name is wrong, the refusal has the nearest right one,
/// because the list of the tools does not say that others are refused.
pub fn given<T: DeserializeOwned>(mut given: JsonObject) -> Result<T, String> {
    given.retain(|_, value| !value.is_null());
    serde_json::from_value(Value::Object(given)).map_err(|error| with_nearest(error.to_string()))
}

/// Adds the nearest right name to what serde says about one that it does not know.
fn with_nearest(said: String) -> String {
    let Some((wrong, known)) =
        said.strip_prefix("unknown field `").and_then(|rest| rest.split_once("`, expected "))
    else {
        return said;
    };
    match nearest(wrong, known.split('`').skip(1).step_by(2)) {
        Some(near) => format!("{said}: did you mean `{near}`?"),
        None => said,
    }
}

/// The input of a tool that is read as `T`.
pub fn takes<T: JsonSchema>() -> JsonObject {
    let settings = SchemaSettings::draft2020_12().for_deserialize();
    let mut root = Schema::to_value(settings.into_generator().into_root_schema_for::<T>());
    let known = root["$defs"].take();
    let mut input = match short(&root, &known) {
        Value::Object(input) => input,
        _ => Map::new(),
    };
    // What the tool does is its own description.
    input.remove("description");
    input.entry("properties").or_insert_with(|| json!({}));
    input
}

/// The same shape in fewer words. Whoever sends something that does not fit hears so from the type itself.
fn short(shape: &Value, known: &Value) -> Value {
    let Value::Object(shape) = shape else { return json!({}) };
    let mut said = Map::new();
    // What a named shape is for stands in our code. The words of the field that uses it count.
    if let Some(name) = shape.get("$ref").and_then(Value::as_str).and_then(|to| to.strip_prefix("#/$defs/"))
        && let Value::Object(named) = short(&known[name], known)
    {
        said = named;
        said.remove("description");
    }
    for (word, says) in shape {
        match word.as_str() {
            "type" => drop(said.insert(word.clone(), without_null(says))),
            "enum" | "required" => drop(said.insert(word.clone(), says.clone())),
            "description" => {
                // Where our line ends says nothing.
                let words = says.as_str().unwrap_or_default().replace('\n', " ");
                said.insert(word.clone(), words.into());
            }
            "items" => drop(said.insert(word.clone(), short(says, known))),
            "properties" => {
                let fields = says.as_object().into_iter().flatten();
                said.insert(
                    word.clone(),
                    fields.map(|(name, inner)| (name.clone(), short(inner, known))).collect(),
                );
            }
            // That other names are refused is not said here: [`given`] says it to whoever sends one.
            // One that can be left out, or a closed list of words.
            "anyOf" | "oneOf" => said.extend(one_of(says, known)),
            _ => {}
        }
    }
    if said.contains_key("enum") {
        said.remove("type");
    }
    said.into()
}

fn without_null(kind: &Value) -> Value {
    match kind.as_array().map(|kinds| kinds.iter().filter(|kind| **kind != "null").collect::<Vec<_>>()) {
        Some(kinds) if kinds.len() == 1 => kinds[0].clone(),
        _ => kind.clone(),
    }
}

fn one_of(forms: &Value, known: &Value) -> Map<String, Value> {
    let forms: Vec<&Value> =
        forms.as_array().into_iter().flatten().filter(|form| form["type"] != "null").collect();
    let words: Option<Vec<Value>> = forms.iter().map(|form| form.get("const").cloned()).collect();
    let mut said = Map::new();
    match (words, forms.as_slice()) {
        (Some(words), _) => drop(said.insert("enum".into(), words.into())),
        (None, [only]) => {
            if let Value::Object(only) = short(only, known) {
                said = only;
                said.remove("description");
            }
        }
        // No tool takes one so far. An agent is told nothing wrong: only that anything may stand there.
        (None, _) => {}
    }
    said
}

#[cfg(test)]
mod tests {
    use factkeep_contract::{Key, Kind, Version};
    use serde::Deserialize;

    use super::*;

    /// For us.
    #[derive(Deserialize, JsonSchema)]
    #[serde(deny_unknown_fields)]
    #[expect(dead_code)]
    struct Input {
        key: Key,
        /// Else the
        /// newest
        version: Option<Version>,
        #[serde(default)]
        many: Vec<Key>,
        #[serde(rename = "new")]
        more: Option<Kind>,
        any: Value,
        #[serde(default)]
        why: std::collections::BTreeMap<Key, String>,
        #[serde(default)]
        #[schemars(!default)]
        said: String,
    }

    /// Scenario: mcp-over-http: A field of a tool changes
    #[test]
    fn a_tool_takes_what_its_type_reads() {
        let input = Value::from(takes::<Input>());
        let kinds = ["observed", "extracted", "derived", "asserted"];
        let expected = json!({
            "type": "object",
            "properties": {
                "key": {"type": "string"},
                "version": {"type": "integer", "description": "Else the newest"},
                "many": {"type": "array", "items": {"type": "string"}},
                "new": {"enum": kinds},
                "any": {},
                "why": {"type": "object"},
                "said": {"type": "string"},
            },
            "required": ["key", "any", "said"],
        });
        assert_eq!(input, expected, "{input:#}");
    }
}
