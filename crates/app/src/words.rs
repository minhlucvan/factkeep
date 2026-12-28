//! Compares words without regard to case or accents.

use factkeep_contract::{Author, Fact, Key, is_kept};
use factkeep_core::plain;
use serde_json::Value;

use crate::Search;

/// What of a fact is searched, besides its key: its text, value and evidence, without case and accents.
pub fn searched(fact: &Fact) -> String {
    let mut all = format!("{}\n", fact.text);
    collect(&fact.value, &mut all);
    for evidence in &fact.evidence {
        all += &evidence.source;
        all.push('\n');
        all += evidence.quote.as_deref().unwrap_or_default();
        all.push('\n');
    }
    plain(&all)
}

/// The names of whoever wrote it, as a search compares them.
pub fn writers(by: &Author) -> Vec<String> {
    by.names().iter().filter_map(|(_, name)| name.map(plain)).collect()
}

/// The part of a search that needs only what a fact says, and not what it rests on.
pub struct Looked<'a> {
    search: &'a Search,
    words: Vec<String>,
    by: Option<String>,
}

impl<'a> Looked<'a> {
    /// Reads what someone looks for.
    pub fn new(search: &'a Search) -> Self {
        let words = plain(&search.words).split_whitespace().map(str::to_owned).collect();
        Self { search, words, by: search.by.as_deref().map(plain) }
    }

    /// Whether a fact fits that stands here. The other two are what [`writers`] and [`searched`] say of it. The last one
    /// can be long, so it is asked for only if it counts.
    pub fn fits<T: AsRef<str>>(&self, key: &Key, by: &[impl AsRef<str>], says: impl FnOnce() -> T) -> bool {
        let Search { scope, after, .. } = self.search;
        is_about(scope.as_ref(), key)
            && after.as_ref().is_none_or(|after| key > after)
            && self.by.as_ref().is_none_or(|asked| by.iter().any(|name| name.as_ref().contains(asked)))
            && (self.words.is_empty() || {
                let says = says();
                // No word has a space in it, so none can begin in the key and end in the text. A key is compared as it
                // stands, because it can hold neither capitals nor accents.
                self.words.iter().all(|word| key.as_str().contains(word) || says.as_ref().contains(word))
            })
    }
}

/// Whether a fact belongs in an answer about a scope. A fact of ours can be loaded because another rests on it.
pub(crate) fn is_about(scope: Option<&Key>, key: &Key) -> bool {
    scope.map_or_else(|| !is_kept(key), |scope| key.is_within(scope))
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A search compares a key as it stands, and the words without capitals and accents.
    #[test]
    fn a_key_holds_only_what_a_search_leaves_as_it_is() {
        let signs = (char::MIN..=char::MAX).filter(|sign| Key::parse(&format!("a{sign}a")).is_ok());
        let signs: String = signs.collect();
        assert!(signs.len() > 36);
        assert_eq!(plain(&signs), signs);
    }
}
