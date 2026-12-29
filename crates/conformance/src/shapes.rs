//! Whether a described shape and the code that reads it say the same.

use factkeep_contract::{CellAt, DocumentPart, FactId, Key, Timestamp};
use schemars::JsonSchema;
use schemars::generate::SchemaSettings;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

/// The description of what is read as `T`, and of what is written.
pub fn described<T: JsonSchema>() -> [Value; 2] {
    let settings = SchemaSettings::draft2020_12();
    [settings.clone().for_deserialize(), settings.for_serialize()]
        .map(|settings| settings.into_generator().into_root_schema_for::<T>().to_value())
}

/// Each value is good. All small changes to it are read or refused as the description says, and what is written fits
/// it.
///
/// # Panics
///
/// If the description and serde disagree. The message has each change about which they do.
pub fn agrees<T: JsonSchema + Serialize + DeserializeOwned>(good: &[Value]) {
    let name = T::schema_name();
    let [read, _] = described::<T>();
    for value in good {
        let known: T =
            serde_json::from_value(value.clone()).unwrap_or_else(|e| panic!("{name}: {e}: {value}"));
        let reads = |changed: &Value| serde_json::from_value::<T>(changed.clone()).is_ok();
        let wrong = disagreements(&read, value, reads);
        assert!(wrong.is_empty(), "{name}:\n{}", wrong.join("\n"));
        is_written_as_described(&known);
    }
}

/// What is written fits its description.
///
/// # Panics
///
/// If it does not.
pub fn is_written_as_described<T: JsonSchema + Serialize>(known: &T) {
    let [_, written] = described::<T>();
    let sent = json!(known);
    assert_eq!(misfit(&written, &sent), None, "{} is written as {sent}", T::schema_name());
}

/// Why `value` is not what `schema` describes. `None` means that it fits.
///
/// It knows only the words that our own shapes use, and fails on any other one, so none is passed over in silence.
pub fn misfit(schema: &Value, value: &Value) -> Option<String> {
    misfit_in(schema, schema, value)
}

/// The same for a part of a larger description, `root`, in which it finds what `schema` points to.
pub fn misfit_in(root: &Value, schema: &Value, value: &Value) -> Option<String> {
    Shape { root }.misfit(schema, value, "").err()
}

/// Changes a good value in small ways, and lists each change about which the description and the reader disagree.
///
/// Each field is left out once, each object gets a field that nobody knows, and each value becomes one of another type.
pub fn disagreements(schema: &Value, good: &Value, reads: impl Fn(&Value) -> bool) -> Vec<String> {
    let mut tried = vec![("as it is".to_owned(), good.clone())];
    change(good, "", &mut |what, value| tried.push((what, value)));
    let differs = |(what, value): &(String, Value)| {
        let problem = misfit(schema, value);
        match (reads(value), problem) {
            (true, Some(problem)) => {
                Some(format!("{what}: it is read, and the description says: {problem}: {value}"))
            }
            (false, None) => Some(format!("{what}: it is refused, and the description allows it: {value}")),
            _ => None,
        }
    };
    // If the good value itself is the trouble, all others would only say so again.
    differs(&tried[0]).map_or_else(|| tried.iter().filter_map(differs).collect(), |wrong| vec![wrong])
}

/// Gives each value that differs from `good` in one place.
fn change(good: &Value, at: &str, give: &mut dyn FnMut(String, Value)) {
    // No empty list: serde reads a struct from a list too. That is a habit of the library and no promise of ours.
    for other in [Value::Null, json!(true), json!(-1), json!("x"), json!({})] {
        if other != *good {
            give(format!("{at}/ is now {other}"), other);
        }
    }
    match good {
        Value::Object(fields) => {
            let mut more = fields.clone();
            more.insert("nobody_knows".into(), json!([[]]));
            give(format!("{at}/ has one more field"), more.into());
            for (name, inner) in fields {
                let mut less = fields.clone();
                less.remove(name);
                give(format!("{at}/{name} is left out"), less.into());
                change(inner, &format!("{at}/{name}"), &mut |what, value| {
                    let mut changed = fields.clone();
                    changed.insert(name.clone(), value);
                    give(what, changed.into());
                });
            }
        }
        Value::Array(items) => {
            for (index, item) in items.iter().enumerate() {
                change(item, &format!("{at}/{index}"), &mut |what, value| {
                    let mut changed = items.clone();
                    changed[index] = value;
                    give(what, changed.into());
                });
            }
        }
        _ => {}
    }
}

struct Shape<'a> {
    root: &'a Value,
}

impl Shape<'_> {
    fn misfit(&self, schema: &Value, value: &Value, at: &str) -> Result<(), String> {
        let words = match schema {
            Value::Bool(true) => return Ok(()),
            Value::Bool(false) => return Err(format!("`{at}` may not be there")),
            Value::Object(words) => words,
            _ => return Err(format!("`{at}`: {schema} is no description")),
        };
        for (word, says) in words {
            let fits = match word.as_str() {
                "$schema" | "$defs" | "$id" | "title" | "description" | "default" | "examples" => true,
                "$ref" => {
                    let path = says.as_str().and_then(|path| path.strip_prefix('#'));
                    let found = path.and_then(|path| self.root.pointer(path));
                    self.misfit(found.ok_or_else(|| format!("{says} leads nowhere"))?, value, at)?;
                    true
                }
                "type" => match says {
                    Value::Array(any) => any.iter().any(|one| is_a(one, value)),
                    one => is_a(one, value),
                },
                "const" => says == value,
                "enum" => list(says).contains(value),
                "minimum" => value.as_f64().is_none_or(|number| Some(number) >= says.as_f64()),
                "maximum" => value.as_f64().is_none_or(|number| Some(number) <= says.as_f64()),
                "format" => fits_format(says, value)?,
                "pattern" => fits_pattern(says, value)?,
                "oneOf" => self.fitting(says, value, at) == 1,
                "anyOf" => self.fitting(says, value, at) > 0,
                "allOf" => {
                    list(says).iter().try_for_each(|one| self.misfit(one, value, at))?;
                    true
                }
                "minItems" => value.as_array().is_none_or(|items| Some(items.len() as u64) >= says.as_u64()),
                "maxItems" => value.as_array().is_none_or(|items| Some(items.len() as u64) <= says.as_u64()),
                "prefixItems" => {
                    let items = value.as_array().into_iter().flatten();
                    for (index, (inner, item)) in list(says).iter().zip(items).enumerate() {
                        self.misfit(inner, item, &format!("{at}/{index}"))?;
                    }
                    true
                }
                "items" => {
                    let before = words.get("prefixItems").map_or(0, |first| list(first).len());
                    for (index, item) in value.as_array().into_iter().flatten().enumerate().skip(before) {
                        self.misfit(says, item, &format!("{at}/{index}"))?;
                    }
                    true
                }
                "required" => {
                    let missing = |name: &&Value| name.as_str().is_some_and(|name| value.get(name).is_none());
                    match value.is_object().then(|| list(says).iter().find(missing)).flatten() {
                        Some(name) => return Err(format!("`{at}` has no {name}")),
                        None => true,
                    }
                }
                "properties" => {
                    for (name, inner) in says.as_object().into_iter().flatten() {
                        if let Some(held) = value.get(name) {
                            self.misfit(inner, held, &format!("{at}/{name}"))?;
                        }
                    }
                    true
                }
                "patternProperties" => {
                    for (name, held) in value.as_object().into_iter().flatten() {
                        for (pattern, inner) in says.as_object().into_iter().flatten() {
                            if fits_pattern(&json!(pattern), &json!(name))? {
                                self.misfit(inner, held, &format!("{at}/{name}"))?;
                            }
                        }
                    }
                    true
                }
                "additionalProperties" => {
                    let known = words.get("properties").and_then(Value::as_object);
                    let patterns = words.get("patternProperties").and_then(Value::as_object);
                    for (name, held) in value.as_object().into_iter().flatten() {
                        let fits = |pattern| fits_pattern(&json!(pattern), &json!(name)) == Ok(true);
                        if !known.is_some_and(|known| known.contains_key(name))
                            && !patterns.is_some_and(|patterns| patterns.keys().any(fits))
                        {
                            self.misfit(says, held, &format!("{at}/{name}"))?;
                        }
                    }
                    true
                }
                _ => {
                    return Err(format!(
                        "the check does not know the word `{word}`: teach it in `shapes.rs`"
                    ));
                }
            };
            if !fits {
                return Err(format!("`{at}` does not fit `{word}`: {says}"));
            }
        }
        Ok(())
    }

    fn fitting(&self, any: &Value, value: &Value, at: &str) -> usize {
        list(any).iter().filter(|one| self.misfit(one, value, at).is_ok()).count()
    }
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

fn is_a(name: &Value, value: &Value) -> bool {
    match name.as_str() {
        Some("null") => value.is_null(),
        Some("boolean") => value.is_boolean(),
        Some("integer") => value.is_i64() || value.is_u64(),
        Some("number") => value.is_number(),
        Some("string") => value.is_string(),
        Some("array") => value.is_array(),
        Some("object") => value.is_object(),
        _ => false,
    }
}

fn fits_format(format: &Value, value: &Value) -> Result<bool, String> {
    let number = value.as_i64().is_none_or(|number| number >= 0);
    match format.as_str() {
        Some("date-time") => Ok(value.as_str().is_none_or(|text| text.parse::<Timestamp>().is_ok())),
        Some("uint" | "uint64") => Ok(number),
        Some("uint32") => Ok(number && value.as_u64().is_none_or(|number| u32::try_from(number).is_ok())),
        Some("uint8") => Ok(number && value.as_u64().is_none_or(|number| u8::try_from(number).is_ok())),
        Some("int32" | "int64" | "double") => Ok(true),
        _ => Err(format!("the check does not know the format {format}: teach it in `shapes.rs`")),
    }
}

/// We describe only a few patterns, such as a key and a SHA-256. So it needs no library for patterns.
fn fits_pattern(pattern: &Value, value: &Value) -> Result<bool, String> {
    let Some(text) = value.as_str() else { return Ok(true) };
    match pattern.as_str() {
        Some(Key::PATTERN) => Ok(Key::parse(text).is_ok()),
        Some(CellAt::PATTERN) => Ok(text.parse::<CellAt>().is_ok()),
        Some(DocumentPart::PATTERN) => Ok(text.parse::<DocumentPart>().is_ok()),
        Some(FactId::PATTERN) => Ok(FactId::parse(text).is_ok()),
        Some(Key::PLACE_PATTERN) => Ok(Key::parse(text.strip_suffix('/').unwrap_or(text)).is_ok()),
        Some("^[0-9a-f]{64}$") => {
            Ok(text.len() == 64 && text.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
        }
        _ => Err(format!("the check does not know the pattern {pattern}: teach it in `shapes.rs`")),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Map;

    use super::*;

    #[test]
    fn it_finds_what_does_not_fit() {
        let schema = json!({
            "type": "object", "additionalProperties": false, "required": ["key"],
            "properties": {
                "key": {"$ref": "#/$defs/Key"},
                "at": {"type": ["string", "null"], "format": "date-time"},
                "many": {"type": "array", "items": {"type": "integer", "minimum": 0}},
                "one": {"oneOf": [{"const": "a"}, {"const": "b"}]},
                "pair": {
                    "type": "array", "prefixItems": [{"type": "integer"}, {"type": "string"}], "minItems": 2,
                    "maxItems": 2,
                },
            },
            "$defs": {"Key": {"type": "string", "pattern": Key::PATTERN}},
        });
        for good in [
            json!({"key": "a/b"}),
            json!({"key": "a", "at": null, "many": [], "one": "b"}),
            json!({"key": "a", "at": "2026-12-25T09:30:00Z", "many": [0, 7]}),
            json!({"key": "a", "pair": [1, "x"]}),
        ] {
            assert_eq!(misfit(&schema, &good), None, "{good}");
        }
        for (bad, why) in [
            (json!([]), "`type`"),
            (json!({}), "has no \"key\""),
            (json!({"key": "A"}), "/key"),
            (json!({"key": "a", "at": "yesterday"}), "/at"),
            (json!({"key": "a", "many": [1, -1]}), "/many/1"),
            (json!({"key": "a", "one": "c"}), "/one"),
            (json!({"key": "a", "new": 1}), "/new"),
            (json!({"key": "a", "pair": [1]}), "`minItems`"),
            (json!({"key": "a", "pair": [1, "x", 2]}), "`maxItems`"),
            (json!({"key": "a", "pair": ["x", 1]}), "/pair/0"),
        ] {
            let said = misfit(&schema, &bad).unwrap_or_default();
            assert!(said.contains(why), "{bad}: {said:?}");
        }
        assert!(misfit(&json!({"minLength": 3}), &json!("a")).is_some_and(|said| said.contains("teach it")));
    }

    /// A description that forgets a field, or that allows what is refused, must be found.
    #[test]
    fn it_finds_a_wrong_description() {
        let reads = |value: &Value| {
            let is_good = |fields: &Map<String, Value>| {
                fields.keys().all(|name| name == "a") && fields.get("a").is_some_and(Value::is_boolean)
            };
            value.as_object().is_some_and(is_good)
        };
        let right = json!({
            "type": "object", "additionalProperties": false, "required": ["a"],
            "properties": {"a": {"type": "boolean"}},
        });
        assert_eq!(disagreements(&right, &json!({"a": true}), reads), Vec::<String>::new());
        for (word, wrong) in [
            ("additionalProperties", json!(true)),
            ("required", json!([])),
            ("properties", json!({"a": true})),
        ] {
            let mut schema = right.clone();
            schema[word] = wrong;
            assert!(!disagreements(&schema, &json!({"a": true}), reads).is_empty(), "{word}");
        }
    }
}
