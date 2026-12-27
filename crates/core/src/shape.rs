//! Whether a value has the shape that a place asks for, in the part of JSON Schema 2020-12 that we know.

use std::cmp::Ordering;

use factkeep_contract::Value;

use crate::plain::{quoted, short};

/// The words that a shape can have. D-schemas-are-json-schema names `pattern`
/// too. It needs regular expressions, which no part of the program has, so for now it is refused.
const WORDS: [&str; 11] = [
    "type",
    "properties",
    "required",
    "additionalProperties",
    "items",
    "enum",
    "const",
    "minimum",
    "maximum",
    "title",
    "description",
];
const TYPES: [&str; 7] = ["string", "number", "integer", "boolean", "object", "array", "null"];

/// The most misfits that are looked for in one value.
const MOST: usize = 10;

/// One place in a value that does not fit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Misfit {
    /// Where it is, such as `rows[2].price`. Empty for the whole value.
    pub at: String,
    /// What is wrong, and what would fit.
    pub why: String,
}

/// Why this shape cannot be used, or nothing.
#[must_use]
pub fn shape_problem(shape: &Value) -> Option<String> {
    // `true` lets everything through, and `false` nothing.
    if shape.is_boolean() {
        return None;
    }
    let Some(shape) = shape.as_object() else {
        return Some("a shape is a list of words such as `type` and `properties`".into());
    };
    shape.iter().find_map(|(word, value)| {
        let is_text = |value: &Value| value.is_string();
        let is_type = |value: &Value| value.as_str().is_some_and(|name| TYPES.contains(&name));
        let some_of = |fits: fn(&Value) -> bool| value.as_array().is_some_and(|all| all.iter().all(fits));
        let (is_good, what) = match word.as_str() {
            "type" => {
                let all = value.as_array().is_some_and(|all| !all.is_empty() && all.iter().all(is_type));
                (
                    all || is_type(value),
                    "one of `string`, `number`, `integer`, `boolean`, `object`, `array`, `null`",
                )
            }
            "properties" => match value.as_object() {
                Some(inner) => return inner.values().find_map(shape_problem),
                None => (false, "a shape for each name"),
            },
            "additionalProperties" | "items" => return shape_problem(value),
            "required" => (some_of(is_text), "a list of names"),
            "enum" => (value.as_array().is_some_and(|all| !all.is_empty()), "a list with at least one value"),
            "minimum" | "maximum" => (value.is_number(), "a number"),
            "title" | "description" => (is_text(value), "a text"),
            "const" => return None,
            _ => {
                let (word, known) = (quoted(word), WORDS.join("`, `"));
                return Some(format!("a shape cannot have the word {word} here. It can have `{known}`"));
            }
        };
        (!is_good).then(|| format!("in a shape, `{word}` is {what}"))
    })
}

/// Where this value does not fit the shape, at most the first ten places.
#[must_use]
pub fn misfits(shape: &Value, value: &Value) -> Vec<Misfit> {
    let mut found = Vec::new();
    look(shape, value, "", &mut found);
    found.truncate(MOST);
    found
}

fn look(shape: &Value, value: &Value, at: &str, found: &mut Vec<Misfit>) {
    let mut wrong = |at: &str, why: String| found.push(Misfit { at: at.into(), why });
    if shape == false {
        return wrong(at, "nothing can stand here: leave it out".into());
    }
    let says = |word: &str| shape.get(word);
    let here = || quoted(&value.to_string());
    if let Some(types) = says("type") {
        let types = types.as_array().map_or_else(|| vec![types], |all| all.iter().collect());
        let types: Vec<&str> = types.into_iter().filter_map(Value::as_str).collect();
        if !types.iter().any(|name| is_of(value, name)) {
            return wrong(
                at,
                format!("it is {}, and must be of the type `{}`", here(), types.join("` or `")),
            );
        }
    }
    if let Some(all) = says("enum").and_then(Value::as_array)
        && !all.iter().any(|one| is_same(one, value))
    {
        let all = short(&all.iter().map(Value::to_string).collect::<Vec<_>>().join(", "));
        wrong(at, format!("it is {}, and must be one of {}", here(), quoted(&all)));
    }
    if let Some(one) = says("const").filter(|one| !is_same(one, value)) {
        wrong(at, format!("it is {}, and must be {}", here(), quoted(&one.to_string())));
    }
    if let Some(least) = says("minimum").filter(|least| compared(value, least) == Some(Ordering::Less)) {
        wrong(at, format!("it is {}, and must be at least {least}", here()));
    }
    if let Some(most) = says("maximum").filter(|most| compared(value, most) == Some(Ordering::Greater)) {
        wrong(at, format!("it is {}, and must be at most {most}", here()));
    }
    if let Some(fields) = value.as_object() {
        let below = |name: &str| if at.is_empty() { short(name) } else { format!("{at}.{}", short(name)) };
        let required =
            says("required").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str);
        for name in required.filter(|name| !fields.contains_key(*name)) {
            wrong(&below(name), "it is missing".into());
        }
        let known = says("properties").and_then(Value::as_object);
        for (name, inner) in fields {
            let shape = known.and_then(|known| known.get(name)).or_else(|| says("additionalProperties"));
            if let Some(shape) = shape.filter(|_| found.len() < MOST) {
                look(shape, inner, &below(name), found);
            }
        }
    }
    if let (Some(items), Some(shape)) = (value.as_array(), says("items")) {
        for (place, inner) in items.iter().enumerate() {
            if found.len() >= MOST {
                return;
            }
            look(shape, inner, &format!("{at}[{place}]"), found);
        }
    }
}

fn is_of(value: &Value, name: &str) -> bool {
    match name {
        "string" => value.is_string(),
        "number" => value.is_number(),
        // `5.0` is a whole number too.
        "integer" => whole(value).is_some() || value.as_f64().is_some_and(|number| number.fract() == 0.0),
        "boolean" => value.is_boolean(),
        "object" => value.is_object(),
        "array" => value.is_array(),
        "null" => value.is_null(),
        _ => false,
    }
}

fn whole(value: &Value) -> Option<i128> {
    value.as_i64().map(i128::from).or_else(|| value.as_u64().map(i128::from))
}

/// Compares two numbers. Large whole ones are compared exactly.
fn compared(one: &Value, two: &Value) -> Option<Ordering> {
    match (whole(one), whole(two)) {
        (Some(one), Some(two)) => Some(one.cmp(&two)),
        _ => one.as_f64()?.partial_cmp(&two.as_f64()?),
    }
}

/// Whether two values are the same for JSON Schema, where `1` and `1.0` are one number.
fn is_same(one: &Value, two: &Value) -> bool {
    match (one, two) {
        (Value::Array(one), Value::Array(two)) => {
            one.len() == two.len() && one.iter().zip(two).all(|(one, two)| is_same(one, two))
        }
        (Value::Object(one), Value::Object(two)) => {
            one.len() == two.len()
                && one.iter().all(|(name, one)| two.get(name).is_some_and(|two| is_same(one, two)))
        }
        _ => one == two || compared(one, two) == Some(Ordering::Equal),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn price() -> Value {
        json!({
            "type": "object", "required": ["number", "unit"], "title": "A price", "description": "Without tax",
            "properties": {"number": {"type": "number", "minimum": 0}, "unit": {"const": "EUR"}},
        })
    }

    /// Scenario: schemas: An agent writes a wrong unit
    #[test]
    fn a_misfit_says_where_and_what_would_fit() {
        assert_eq!(shape_problem(&price()), None);
        assert_eq!(misfits(&price(), &json!({"number": 5, "unit": "EUR", "note": "x"})), []);
        let wrong = misfits(&price(), &json!({"number": 5, "unit": "USD"}));
        assert_eq!(wrong.len(), 1);
        assert_eq!(wrong[0].at, "unit");
        assert!(wrong[0].why.contains("USD") && wrong[0].why.contains("EUR"), "{}", wrong[0].why);
        let missing = misfits(&price(), &json!({"number": -1}));
        let places: Vec<&str> = missing.iter().map(|one| one.at.as_str()).collect();
        assert_eq!(places, ["unit", "number"]);
        assert_eq!(misfits(&price(), &json!("5 EUR"))[0].at, "");
    }

    #[test]
    fn each_word_counts() {
        for (shape, good, bad) in [
            (json!({"type": "integer"}), json!(5.0), json!(5.5)),
            (json!({"type": ["string", "null"]}), json!(null), json!(1)),
            (json!({"type": "array", "items": {"type": "boolean"}}), json!([true, false]), json!([true, 1])),
            (json!({"enum": ["a", 1, null]}), json!(1.0), json!("b")),
            (json!({"const": {"a": [1]}}), json!({"a": [1.0]}), json!({"a": [2]})),
            (json!({"minimum": 1, "maximum": 2.5}), json!(2.5), json!(2.6)),
            (json!({"minimum": 1}), json!("no number"), json!(0)),
            (
                json!({"minimum": 9_007_199_254_740_993_u64}),
                json!(9_007_199_254_740_993_u64),
                json!(9_007_199_254_740_992_u64),
            ),
            (json!({"required": ["a"]}), json!([]), json!({"b": 1})),
            (
                json!({"properties": {"a": {}}, "additionalProperties": false}),
                json!({"a": 1}),
                json!({"b": 1}),
            ),
            (json!({"additionalProperties": {"type": "number"}}), json!({"b": 1}), json!({"b": "x"})),
            (json!({"properties": {"a": false}}), json!({}), json!({"a": 1})),
            (json!(true), json!(1), json!(null)),
        ] {
            assert_eq!(shape_problem(&shape), None, "{shape}");
            assert_eq!(misfits(&shape, &good), [], "{shape} {good}");
            if shape != json!(true) {
                assert_eq!(misfits(&shape, &bad).len(), 1, "{shape} {bad}");
            }
        }
        let deep = json!({"properties": {"rows": {"items": {"properties": {"price": {"type": "number"}}}}}});
        assert_eq!(misfits(&deep, &json!({"rows": [{"price": 1}, {"price": "x"}]}))[0].at, "rows[1].price");
        let many = misfits(&json!({"items": {"type": "number"}}), &json!(vec!["x"; 50_000]));
        assert_eq!(many.len(), 10);
    }

    #[test]
    fn a_word_that_we_do_not_know_is_named() {
        for (shape, named) in [
            (json!({"pattern": "^a"}), "`pattern`"),
            (json!({"properties": {"a": {"$ref": "https://a.example/x"}}}), "`$ref`"),
            (json!({"items": {"oneOf": []}}), "`oneOf`"),
            (json!({"additionalProperties": {"format": "date"}}), "`format`"),
            (json!({"type": "text"}), "`type`"),
            (json!({"type": []}), "`type`"),
            (json!({"required": "a"}), "`required`"),
            (json!({"enum": []}), "`enum`"),
            (json!({"minimum": "0"}), "`minimum`"),
            (json!({"properties": []}), "`properties`"),
            (json!({"title": 1}), "`title`"),
            (json!("object"), "shape"),
        ] {
            let problem = shape_problem(&shape).unwrap_or_else(|| panic!("{shape} is no good shape"));
            assert!(problem.contains(named), "{shape}: {problem}");
        }
    }

    #[test]
    fn what_someone_wrote_is_shown_short_and_plain() {
        let value = json!({"unit": format!("\u{202e}{}", "x".repeat(5_000)), "number": 1});
        let wrong = misfits(&price(), &value);
        assert!(wrong[0].why.len() < 400 && !wrong[0].why.contains('\u{202e}'), "{}", wrong[0].why);
        let odd = json!({"additionalProperties": false});
        let at = &misfits(&odd, &json!({(format!("a\n{}", "b".repeat(5_000))): 1}))[0].at;
        assert!(at.len() < 200 && !at.contains('\n'), "{at}");
    }
}
