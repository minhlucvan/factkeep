//! Compares words without regard to case or accents.

use factkeep_contract::{Fact, Key};
use factkeep_core::plain;
use serde_json::Value;

/// Whether every word is somewhere in the fact. Expects words that went through [`plain`].
pub(crate) fn holds_all(key: &Key, fact: &Fact, words: &[String]) -> bool {
    if words.is_empty() {
        return true;
    }
    let mut all = format!("{key}\n{}\n", fact.text);
    collect(&fact.value, &mut all);
    for evidence in &fact.evidence {
        all += &evidence.source;
        all.push('\n');
        all += evidence.quote.as_deref().unwrap_or_default();
        all.push('\n');
    }
    let all = plain(&all);
    words.iter().all(|word| all.contains(word.as_str()))
}

/// Adds the words of a value, without the quotes and escapes that JSON puts around them.
fn collect(value: &Value, all: &mut String) {
    match value {
        Value::String(text) => *all += text,
        Value::Array(items) => items.iter().for_each(|item| collect(item, all)),
        Value::Object(fields) => {
            for (name, inner) in fields {
                *all += name;
                all.push('\n');
                collect(inner, all);
            }
        }
        plain => *all += &plain.to_string(),
    }
    all.push('\n');
}
