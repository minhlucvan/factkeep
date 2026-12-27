//! The description of the table in OpenAPI 3.1, whose shapes are JSON Schema 2020-12.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use axum::http::HeaderValue;
use axum::http::header::CONTENT_TYPE;
use axum::response::{IntoResponse, Response};
use factkeep_contract::wire::PROTOCOL;
use factkeep_team::files::Hash;
use factkeep_team::shapes::Role;
use schemars::generate::SchemaSettings;
use schemars::{Schema, SchemaGenerator, json_schema};
use serde_json::{Map, Value, json};

use crate::api::table::{ELSEWHERE, Holds, Needs, ROUTES, Refusal, Route, UNCHANGED};

const ABOUT: &str = "The one described way to read a space of Factkeep and to change it. Each address below `/v1` can have \
`/s/SPACE` in front. Without it, a login that opens one space means that one.\n\nSend `X-Factkeep-Protocol` with the \
`version` of this description. Each answer has the number that the server speaks. A new field in an answer does not change \
it, so pass over fields that you do not know. In a request, an unknown field is refused.\n\nSend `X-Factkeep-Instance` with \
a name that each run of your program chooses once, and `X-Factkeep-Model` with the name of your model, if you have one.";

static DESCRIPTION: LazyLock<String> = LazyLock::new(|| format!("{:#}\n", describe(ROUTES)));

/// Gives the description. It is the same for everybody, so it needs no key.
pub(crate) async fn give() -> Response {
    ([(CONTENT_TYPE, HeaderValue::from_static("application/json"))], DESCRIPTION.as_str()).into_response()
}

/// The description, for a test that compares it.
#[cfg(test)]
pub(super) fn now() -> Value {
    describe(ROUTES)
}

/// The shape of a description, which is a standard and not described again.
pub(crate) fn itself(_: &mut SchemaGenerator) -> Schema {
    json_schema!({"type": "object", "description": "OpenAPI 3.1.", "required": ["openapi", "info", "paths"]})
}

/// Describes these routes. The keys are in order, so two descriptions differ only where the routes do.
fn describe(routes: &[Route]) -> Value {
    let settings = || {
        SchemaSettings::draft2020_12().with(|settings| {
            settings.definitions_path = "/components/schemas".into();
            settings.meta_schema = None;
        })
    };
    let mut read = settings().for_deserialize().into_generator();
    let mut written = settings().for_serialize().into_generator();
    let refusal = written.subschema_for::<factkeep_contract::wire::Refusal>().to_value();

    let mut asked = Map::new();
    let mut answered = Map::new();
    for route in routes.iter().filter(|route| route.is_described()) {
        asked.insert(route.name.into(), requests(route, &mut read));
        answered.insert(route.name.into(), answers(route, &mut written, &refusal));
    }
    let mut asked = Value::from(asked);
    let schemas = join(&mut asked, read.take_definitions(true), written.take_definitions(true));

    let mut paths = Map::new();
    for route in routes.iter().filter(|route| route.is_described()) {
        let mut operation = asked[route.name].take();
        operation["operationId"] = route.name.into();
        operation["summary"] = route.says.into();
        operation["responses"] = answered[route.name].take();
        match route.needs {
            Needs::Nothing => operation["security"] = json!([]),
            Needs::AnyLogin => operation["x-role"] = Role::Read.word().into(),
            Needs::Role(role) => operation["x-role"] = role.word().into(),
        }
        let path = paths.entry(route.path).or_insert_with(|| json!({}));
        path[route.method.to_ascii_lowercase()] = operation;
    }
    json!({
        "openapi": "3.1.0",
        "info": {"title": "Factkeep", "version": PROTOCOL.to_string(), "description": ABOUT},
        "servers": [
            {"url": "/"},
            {"url": "/s/{space}", "variables": {"space": {"default": "SPACE", "description": "The address of a space."}}},
        ],
        "security": [{"key": []}, {"browser": []}],
        "paths": paths,
        "components": {
            "schemas": schemas,
            "securitySchemes": {
                "key": {"type": "http", "scheme": "bearer", "description": "A key, which begins with `fk_`."},
                "browser": {"type": "apiKey", "in": "cookie", "name": "factkeep", "description":
                    "The cookie of someone who signed in. A change must come from a page of the server itself."},
            },
        },
    })
}

fn requests(route: &Route, read: &mut SchemaGenerator) -> Value {
    let mut operation = json!({});
    let names = route.path.split('/').filter_map(|part| part.strip_prefix('{')?.strip_suffix('}'));
    let mut parameters: Vec<Value> = names
        .map(|name| {
            // The only name in an address so far is that of a file.
            json!({"name": name, "in": "path", "required": true, "schema": read.subschema_for::<Hash>()})
        })
        .collect();
    if let Some(asks) = route.asks {
        let shape = asks(read).to_value();
        let shape = named(&shape).and_then(|name| read.definitions().get(name)).cloned().unwrap_or(shape);
        let needed = shape["required"].as_array().cloned().unwrap_or_default();
        for (name, schema) in shape["properties"].as_object().into_iter().flatten() {
            let mut schema = schema.clone();
            let says = schema.as_object_mut().and_then(|schema| schema.remove("description"));
            let needed = needed.contains(&json!(name));
            parameters.push(json!({
                "name": name, "in": "query", "required": needed, "description": says, "schema": schema,
            }));
        }
        // It stands in the parameters, and nowhere else.
        if let Some(name) = named(&asks(read).to_value()).map(str::to_owned) {
            read.definitions_mut().remove(&name);
        }
    }
    if !parameters.is_empty() {
        operation["parameters"] = parameters.into();
    }
    if let Some(content) = content(route.takes, read) {
        operation["requestBody"] = json!({"required": true, "content": content});
    }
    operation
}

fn answers(route: &Route, written: &mut SchemaGenerator, refusal: &Value) -> Value {
    let mut all = Map::new();
    for status in route.good {
        let says = match *status {
            UNCHANGED => "Nothing has changed since the answer with this mark.",
            ELSEWHERE => "The bytes are at the address in `Location`.",
            _ => "It is done.",
        };
        let mut answer = json!({"description": says});
        if route.is_marked() && *status != ELSEWHERE {
            answer["headers"] = json!({"ETag": {
                "description": "The mark of this answer. Send it as `If-None-Match` the next time.",
                "schema": {"type": "string"},
            }});
        }
        if ![UNCHANGED, ELSEWHERE].contains(status)
            && let Some(content) = content(route.gives, written)
        {
            answer["content"] = content;
        }
        all.insert(status.to_string(), answer);
    }
    let refusals: Vec<Refusal> = route.refusals();
    let statuses: BTreeSet<u16> = refusals.iter().map(|(status, _)| *status).collect();
    for status in statuses {
        let codes = refusals.iter().filter(|(of, _)| *of == status).map(|(_, code)| *code);
        let codes: Vec<&str> = codes.collect();
        let says = codes.iter().map(|code| format!("`{code}`")).collect::<Vec<_>>().join(", ");
        let answer = json!({
            "description": format!("Refused, with the code {says}."), "x-codes": codes,
            "content": {"application/json": {"schema": refusal}},
        });
        all.insert(status.to_string(), answer);
    }
    all.into()
}

fn content(holds: Holds, shapes: &mut SchemaGenerator) -> Option<Value> {
    match holds {
        Holds::Nothing | Holds::Other => None,
        Holds::Json(shape) => Some(json!({"application/json": {"schema": shape(shapes)}})),
        Holds::Bytes => Some(json!({"application/octet-stream": {}})),
    }
}

pub(super) const PLACE: &str = "#/components/schemas/";

/// The name that a schema points to, if it does no more than that.
fn named(schema: &Value) -> Option<&str> {
    schema["$ref"].as_str()?.strip_prefix(PLACE)
}

/// Puts the shapes that are read beside those that are written. Many are the same. Where one differs, such as in the fields
/// that a request may leave out, the one that is read is called `Asked` at its end.
fn join(asked: &mut Value, mut read: Map<String, Value>, written: Map<String, Value>) -> Map<String, Value> {
    let differs = |name: &String| written.get(name).is_some_and(|other| *other != read[name]);
    let mut other: BTreeSet<String> = read.keys().filter(|name| differs(name)).cloned().collect();
    loop {
        // Whatever points to one that differs, differs too.
        let more: Vec<String> = read
            .iter()
            .filter(|(name, shape)| {
                written.contains_key(*name) && !other.contains(*name) && points_to(shape, &other)
            })
            .map(|(name, _)| name.clone())
            .collect();
        if more.is_empty() {
            break;
        }
        other.extend(more);
    }
    rename(asked, &other);
    read.values_mut().for_each(|shape| rename(shape, &other));
    let called = |name: String| if other.contains(&name) { format!("{name}Asked") } else { name };
    let mut all: Map<String, Value> = read.into_iter().map(|(name, shape)| (called(name), shape)).collect();
    all.extend(written);
    all
}

fn points_to(shape: &Value, names: &BTreeSet<String>) -> bool {
    match shape {
        Value::Object(fields) => {
            named(shape).is_some_and(|name| names.contains(name))
                || fields.values().any(|inner| points_to(inner, names))
        }
        Value::Array(items) => items.iter().any(|inner| points_to(inner, names)),
        _ => false,
    }
}

fn rename(shape: &mut Value, names: &BTreeSet<String>) {
    if let Some(name) = named(shape).filter(|name| names.contains(*name)) {
        shape["$ref"] = format!("{PLACE}{name}Asked").into();
    }
    match shape {
        Value::Object(fields) => fields.values_mut().for_each(|inner| rename(inner, names)),
        Value::Array(items) => items.iter_mut().for_each(|inner| rename(inner, names)),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

    use std::fs;
    use std::path::PathBuf;

    use super::*;

    fn stored() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/openapi.json")
    }

    /// Lists each place where two descriptions differ.
    fn differences(old: &Value, new: &Value, at: &str, found: &mut Vec<String>) {
        match (old, new) {
            (Value::Object(old), Value::Object(new)) => {
                let names: BTreeSet<&String> = old.keys().chain(new.keys()).collect();
                for name in names {
                    let at = format!("{at}/{name}");
                    match (old.get(name), new.get(name)) {
                        (Some(old), Some(new)) => differences(old, new, &at, found),
                        (None, _) => found.push(format!("{at} is new")),
                        (_, None) => found.push(format!("{at} is gone")),
                    }
                }
            }
            _ if old == new => {}
            _ => found.push(format!("{at} was {old} and is {new}")),
        }
    }

    /// Scenario: one-interface: A shape changes
    #[test]
    fn it_is_the_stored_one() {
        let old = fs::read(stored()).ok().and_then(|text| serde_json::from_slice(&text).ok());
        let mut found = Vec::new();
        differences(&old.unwrap_or_default(), &serde_json::from_str(&DESCRIPTION).unwrap(), "", &mut found);
        assert!(
            found.is_empty(),
            "docs/openapi.json does not say what the server does. If this change is meant, write it with \
             `cargo xtask openapi`:\n{}",
            found.join("\n")
        );
    }

    #[test]
    #[ignore = "it writes docs/openapi.json, and `cargo xtask openapi` runs it"]
    fn write() {
        fs::write(stored(), DESCRIPTION.as_str()).unwrap();
    }

    /// Whoever writes a program from it follows each of these.
    #[test]
    fn nothing_leads_nowhere() {
        fn follow(value: &Value, all: &Map<String, Value>) {
            if let Some(to) = value["$ref"].as_str() {
                assert!(to.strip_prefix(PLACE).is_some_and(|name| all.contains_key(name)), "{to}");
            }
            match value {
                Value::Object(fields) => fields.values().for_each(|inner| follow(inner, all)),
                Value::Array(items) => items.iter().for_each(|inner| follow(inner, all)),
                _ => {}
            }
        }
        let said = describe(ROUTES);
        let all = said["components"]["schemas"].as_object().unwrap();
        follow(&said, all);
        let used = said.to_string();
        for name in all.keys() {
            assert!(used.contains(&format!("\"{PLACE}{name}\"")), "nobody uses {name}");
        }
    }

    #[test]
    fn each_line_of_the_table_is_one_of_a_kind() {
        let mut names = BTreeSet::new();
        let mut places = BTreeSet::new();
        for route in ROUTES {
            assert!(names.insert(route.name), "{} is there twice", route.name);
            assert!(places.insert((route.path, route.method)), "{} {}", route.method, route.path);
            assert!(route.says.ends_with('.'), "{}: {}", route.name, route.says);
        }
    }

    /// A request may leave out what an answer always has, so both must be described where they differ.
    #[test]
    fn what_is_asked_and_what_is_answered_can_differ() {
        let shape = |needed: &[&str]| json!({"type": "object", "required": needed});
        let map = |value: Value| value.as_object().unwrap().clone();
        let holds = json!({"properties": {"a": {"$ref": format!("{PLACE}A")}}});
        let read = map(json!({"A": shape(&[]), "Same": shape(&["b"]), "HoldsA": holds, "OnlyAsked": holds}));
        let written = map(json!({"A": shape(&["a"]), "Same": shape(&["b"]), "HoldsA": holds}));
        let mut asked = json!([{"$ref": format!("{PLACE}HoldsA")}, {"$ref": format!("{PLACE}Same")}]);
        let all = join(&mut asked, read, written);
        let names: Vec<&str> = all.keys().map(String::as_str).collect();
        assert_eq!(names, ["A", "AAsked", "HoldsA", "HoldsAAsked", "OnlyAsked", "Same"]);
        assert_eq!(asked[0]["$ref"], format!("{PLACE}HoldsAAsked"));
        assert_eq!(asked[1]["$ref"], format!("{PLACE}Same"));
        for name in ["HoldsAAsked", "OnlyAsked"] {
            assert_eq!(all[name]["properties"]["a"]["$ref"], format!("{PLACE}AAsked"));
        }
    }
}
