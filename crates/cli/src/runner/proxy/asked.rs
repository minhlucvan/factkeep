//! What an agent may ask a model for. The call is written anew: only what is known here goes on. A model can also fetch
//! pages and run programs by itself, and that would be a way around the closed network.

use serde_json::{Map, Value};

/// The parts of a call that go on. `model` and `max_tokens` are written here.
const FIELDS: [&str; 11] = [
    "messages",
    "system",
    "stream",
    "stop_sequences",
    "temperature",
    "top_k",
    "top_p",
    "thinking",
    "output_config",
    "tools",
    "tool_choice",
];
/// What a message can hold. All of it was made by the agent, or by the model for it.
const PARTS: [&str; 11] = [
    "text",
    "image",
    "document",
    "tool_use",
    "tool_result",
    "tool_reference",
    "tool_addition",
    "tool_removal",
    "thinking",
    "redacted_thinking",
    "search_result",
];
/// Pictures and documents come with the call. The model fetches none.
const SOURCES: [&str; 3] = ["base64", "text", "content"];
/// The only new thing of the model that `dsh` cannot do without: tools that change in the middle of a talk. All others
/// are left out, because nobody here knows what they open.
const NEW_THINGS: [&str; 1] = ["mid-conversation-tool-changes-2026-07-01"];

/// The call as it goes out, and how many tokens the model may write.
pub fn checked(body: &[u8], model: &str, most_written: u64) -> Result<(String, u64), String> {
    let mut asked: Value = serde_json::from_slice(body).map_err(|_| "this is not JSON")?;
    let fields = asked.as_object_mut().ok_or("this is not a call to a model")?;
    let wants = fields.get("max_tokens").and_then(Value::as_u64).unwrap_or(most_written);
    let written = wants.min(most_written);
    fields.retain(|name, _| FIELDS.contains(&name.as_str()));
    own_tools(fields);
    if let Some(system) = fields.get("system") {
        look_at(system)?;
    }
    for message in fields.get("messages").and_then(Value::as_array).into_iter().flatten() {
        look_at(&message["content"])?;
    }
    fields.insert("model".into(), model.into());
    fields.insert("max_tokens".into(), written.into());
    Ok((asked.to_string(), written))
}

/// Only tools that the agent runs in its container. Those of the model run elsewhere.
fn own_tools(fields: &mut Map<String, Value>) {
    let Some(tools) = fields.get_mut("tools") else { return };
    if let Some(tools) = tools.as_array_mut() {
        tools.retain(|tool| tool.get("type").is_none_or(|kind| kind == "custom"));
        if !tools.is_empty() {
            return;
        }
    }
    fields.remove("tools");
    fields.remove("tool_choice");
}

/// Refuses what the model would have to fetch, and each part that is not known here.
fn look_at(content: &Value) -> Result<(), String> {
    for part in content.as_array().into_iter().flatten() {
        let kind = part["type"].as_str().unwrap_or_default();
        if !PARTS.contains(&kind) {
            return Err(format!("a part `{kind}` of a message does not go to the model from here"));
        }
        if matches!(kind, "image" | "document") {
            let from = part["source"]["type"].as_str().unwrap_or_default();
            if !SOURCES.contains(&from) {
                return Err(format!(
                    "the model fetches nothing for an agent: send what is in the {kind}, and not `{from}`"
                ));
            }
            look_at(&part["source"]["content"])?;
        }
        if kind == "tool_result" {
            look_at(&part["content"])?;
        }
    }
    Ok(())
}

/// Those of these new things that go on.
pub fn new_things(asked: &str) -> Option<String> {
    let known: Vec<&str> = asked.split(',').map(str::trim).filter(|one| NEW_THINGS.contains(one)).collect();
    (!known.is_empty()).then(|| known.join(","))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn said(call: &Value) -> Result<Value, String> {
        let (text, _) = checked(call.to_string().as_bytes(), "small", 100)?;
        Ok(serde_json::from_str(&text).unwrap())
    }

    #[test]
    fn only_what_is_known_goes_on() {
        let call = json!({"model": "the-dearest", "max_tokens": 50, "messages": [], "stream": true,
            "service_tier": "priority", "metadata": {"user_id": "a"}, "mcp_servers": [{"url": "https://a.example"}],
            "container": "c", "context_management": {},
            "tools": [{"name": "ls", "input_schema": {}}, {"type": "custom", "name": "cat"},
                {"type": "web_search_20250305", "name": "web_search"}, {"type": "code_execution_20250522"}],
            "tool_choice": {"type": "auto"}});
        let good = json!({"model": "small", "max_tokens": 50, "messages": [], "stream": true,
            "tools": [{"name": "ls", "input_schema": {}}, {"type": "custom", "name": "cat"}],
            "tool_choice": {"type": "auto"}});
        assert_eq!(said(&call), Ok(good));
        let call = json!({"tools": [{"type": "web_fetch_20250910"}], "tool_choice": {"type": "any"}});
        assert_eq!(said(&call), Ok(json!({"model": "small", "max_tokens": 100})));
    }

    #[test]
    fn the_model_fetches_nothing() {
        let message = |part: Value| json!({"messages": [{"role": "user", "content": [part]}]});
        let by_url = json!({"type": "image", "source": {"type": "url", "url": "https://a.example/?secret"}});
        let by_file = json!({"type": "document", "source": {"type": "file", "file_id": "f"}});
        let inside = |part: &Value| json!({"type": "tool_result", "tool_use_id": "t", "content": [part]});
        let deep = json!({"type": "document", "source": {"type": "content", "content": [by_url]}});
        let bad = [
            by_url.clone(),
            by_file,
            inside(&by_url),
            deep,
            json!({"type": "server_tool_use", "name": "web_search"}),
            json!({"text": "without a type"}),
        ];
        for part in bad {
            assert!(said(&message(part.clone())).is_err(), "{part}");
        }
        assert!(said(&json!({"system": [by_url]})).is_err());
        // The words for a tool are free, so what looks like a source there is none.
        let words =
            json!({"type": "tool_use", "id": "t", "name": "draw", "input": {"source": {"type": "url"}}});
        let picture = json!({"type": "image", "source": {"type": "base64", "data": "AA=="}});
        for part in [words, inside(&picture), picture, json!({"type": "text", "text": "Hello"})] {
            assert!(said(&message(part.clone())).is_ok(), "{part}");
        }
        assert!(said(&json!({"messages": [{"role": "user", "content": "Hello"}]})).is_ok());
    }

    #[test]
    fn of_the_new_things_only_one_goes_on() {
        assert_eq!(new_things("files-api-2025-04-14, web-fetch-2025-09-10"), None);
        let both = "files-api-2025-04-14, mid-conversation-tool-changes-2026-07-01";
        assert_eq!(new_things(both).as_deref(), Some("mid-conversation-tool-changes-2026-07-01"));
    }
}
