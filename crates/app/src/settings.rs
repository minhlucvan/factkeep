//! Changes single settings in a text of TOML and leaves all else as somebody wrote it, also the remarks.

use std::collections::BTreeMap;

use serde_json::Value as Json;
use toml::{Spanned, Value};

/// The same text with these settings of the first level. If one cannot be put in where it stands, all of it is written
/// anew, and then the remarks are lost, but never a setting.
pub fn with_settings(text: &str, changes: &BTreeMap<&str, Json>) -> Result<String, String> {
    let mut wanted: toml::Table = crate::from_toml(text)?;
    let mut now = text.to_owned();
    for (&name, value) in changes {
        let value = as_toml(value, wanted.get(name))?;
        now = put(&now, name, &value);
        wanted.insert(name.to_owned(), value);
        if crate::from_toml::<toml::Table>(&now).as_ref() != Ok(&wanted) {
            now = wanted.to_string();
        }
    }
    Ok(now)
}

/// The same text without this setting of the first level, and without the remark behind it. If it cannot be taken out where
/// it stands, all of it is written anew, as above.
pub fn without_setting(text: &str, name: &str) -> Result<String, String> {
    let mut wanted: toml::Table = crate::from_toml(text)?;
    if wanted.remove(name).is_none() {
        return Ok(text.to_owned());
    }
    let all: BTreeMap<String, Spanned<Value>> = toml::from_str(text).unwrap_or_default();
    let cut = all.get(name).map(Spanned::span).and_then(|span| {
        let start = text.get(..span.start)?.rfind('\n').map_or(0, |at| at + 1);
        let end = text.get(span.end..)?.find('\n').map_or(text.len(), |at| span.end + at + 1);
        Some([&text[..start], &text[end..]].concat())
    });
    let is_right = |now: &String| crate::from_toml::<toml::Table>(now).as_ref() == Ok(&wanted);
    Ok(cut.filter(is_right).unwrap_or_else(|| wanted.to_string()))
}

/// A day stays a day of TOML, if it was one.
fn as_toml(value: &Json, was: Option<&Value>) -> Result<Value, String> {
    if let (Some(Value::Datetime(_)), Some(Ok(day))) = (was, value.as_str().map(str::parse)) {
        return Ok(Value::Datetime(day));
    }
    Value::try_from(value).map_err(|error| error.to_string())
}

fn put(text: &str, name: &str, value: &Value) -> String {
    let all: BTreeMap<String, Spanned<Value>> = toml::from_str(text).unwrap_or_default();
    match all.get(name).map(Spanned::span).filter(|span| text.get(span.clone()).is_some()) {
        Some(span) => [&text[..span.start], &value.to_string(), &text[span.end..]].concat(),
        // Before all tables, or it would belong to one of them.
        None => {
            let at = first_line(text);
            [&text[..at], &format!("{name} = {value}\n"), &text[at..]].concat()
        }
    }
}

/// Where the first line begins that is no remark.
fn first_line(text: &str) -> usize {
    let is_remark = |line: &&str| line.trim().is_empty() || line.trim_start().starts_with('#');
    text.split_inclusive('\n').take_while(is_remark).map(str::len).sum()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

    use serde_json::json;

    use super::*;

    const TEXT: &str = "# Prices of tea\nuntil = 2027-06-30 # the season\nper_day = 7\ncovers = { from = [\"agents\"] }\n\n\
                        [[check]]\nrule = \"moves-at-most\" # of each step\npercent = 20\n";

    fn changed(text: &str, all: &[(&'static str, Json)]) -> String {
        with_settings(text, &all.iter().cloned().collect()).unwrap()
    }

    #[test]
    fn all_else_stays_as_it_was() {
        let now =
            changed(TEXT, &[("until", json!("2027-07-31")), ("per_day", json!(9)), ("sample", json!(5))]);
        let wanted = TEXT
            .replace("2027-06-30", "2027-07-31")
            .replace("per_day = 7", "per_day = 9")
            .replace("until", "sample = 5\nuntil");
        assert_eq!(now, wanted);
    }

    #[test]
    fn a_table_can_be_changed_however_it_is_written() {
        let covers = json!({"scope": "shop", "from": ["agents/reader"]});
        let wide =
            "until = \"2027-06-30\"\n[covers]\nfrom = [\"agents\"] # all\n[[check]]\nrule = \"new-only\"\n";
        for text in [TEXT, wide] {
            let now: Json = crate::from_toml(&changed(text, &[("covers", covers.clone())])).unwrap();
            assert_eq!(now["covers"], covers);
            assert!(now["check"][0]["rule"].is_string(), "{now}");
        }
    }

    #[test]
    fn a_setting_goes_however_it_is_written() {
        for line in ["runs = \"a\" # ours", "runs = 'a'", "\"runs\" = 'a'", "runs = \"\"\"\na\"\"\""] {
            let text = format!("# Mine\n{line}\nplace = \"sees\" # only\n\n[tools]\nruns = \"asks\"\n");
            let now = without_setting(&text, "runs").unwrap();
            assert_eq!(now, "# Mine\nplace = \"sees\" # only\n\n[tools]\nruns = \"asks\"\n", "{line}");
            assert_eq!(without_setting(&now, "runs").unwrap(), now, "it is gone already");
        }
        assert!(without_setting("runs =", "runs").is_err());
    }

    #[test]
    fn what_is_no_toml_is_not_changed() {
        assert!(with_settings("until =", &BTreeMap::new()).is_err());
    }
}
