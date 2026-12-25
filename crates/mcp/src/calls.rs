//! Does what a tool was called for. Everything here may block.

use factkeep_app::{Change, Error, Facts, Reason, Search, Seen, Source, View, first_moment, moment};
use factkeep_contract::{Author, Key, Timestamp, Version};
use pollster::block_on;
use rmcp::model::JsonObject;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

use crate::shown::{
    Answer, Older, Refusal, Shown, Wrote, WroteFact, fit, json, link_name, short_problem, unsaid,
};
use crate::tools::{FIELDS, Name, named};

/// How many rows a search shows unless asked otherwise.
const ROWS: usize = 20;
/// How many old versions one answer shows.
const VERSIONS: usize = 10;

/// The facts of one view, which never changes.
pub(crate) struct Calls {
    facts: Facts,
    pub view: View,
    utc_offset: i32,
    /// Who writes, as far as the environment says.
    author: Author,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Find {
    #[serde(default)]
    words: String,
    scope: Option<Key>,
    by: Option<String>,
    limit: Option<usize>,
    after: Option<Key>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Get {
    keys: Vec<Key>,
    #[serde(default)]
    from: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Explain {
    key: Key,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct History {
    key: Key,
    before: Option<Version>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Check {
    scope: Option<Key>,
    after: Option<Key>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Write {
    changes: Vec<Value>,
    #[serde(default)]
    dry_run: bool,
}

/// Reads the input of a tool. `null` counts as left out.
fn input<T: DeserializeOwned>(mut given: JsonObject) -> Result<T, Error> {
    given.retain(|_, value| !value.is_null());
    serde_json::from_value(Value::Object(given)).map_err(|error| Error::Invalid(error.to_string()))
}

impl Calls {
    /// Takes facts that are already fixed to this view.
    pub fn new(facts: Facts, view: View, utc_offset: i32, author: Author) -> Self {
        Self { facts, view, utc_offset, author }
    }

    /// Answers with JSON, also when it refuses. The client is the name that the caller gave itself.
    pub fn call(&self, tool: Name, given: JsonObject, client: Option<String>) -> Result<String, String> {
        let answer = match tool {
            Name::Find => input(given).and_then(|input| self.find(input)),
            Name::Get => input(given).and_then(|input| self.get(input)),
            Name::Explain => input(given).and_then(|input| self.explain(input)),
            Name::History => input(given).and_then(|input| self.history(input)),
            Name::Check => input(given).and_then(|input| self.check(input)),
            Name::Write => input(given).and_then(|input| self.write(input, client)),
        };
        answer.map_err(|error| json(&Refusal::from(error.report())))
    }

    fn answer(&self) -> Answer {
        Answer::stored(
            (self.view != View::Latest).then(|| {
                format!("the past, {}. Newer facts may exist that you cannot see", named(self.view))
            }),
        )
    }

    /// The recorded date can lie after the date of a public view, so that view keeps it back.
    fn shows_recorded(&self) -> bool {
        !matches!(self.view, View::PublicBy(_))
    }

    fn whole(&self, seen: Seen, from: usize) -> Shown {
        let mut shown = Shown::whole(seen.record, unsaid(seen.reasons), from);
        shown.recorded_at = shown.recorded_at.filter(|_| self.shows_recorded());
        shown
    }

    fn find(&self, Find { words, scope, by, limit, after }: Find) -> Result<String, Error> {
        let search = Search { words, scope, by, after, ..Search::default() };
        let found = block_on(self.facts.find(&search, limit.unwrap_or(ROWS)))?;
        let mut rows = fit(found.facts.into_iter().map(Shown::row).collect());
        if search.by.is_none() {
            // Who wrote it is only worth its words when someone asks.
            rows.iter_mut().for_each(|row| row.by = Author::default());
        }
        let more = found.total - rows.len();
        let next = rows.last().filter(|_| more > 0).map(|row| row.key.clone());
        let bad = !found.unreadable.is_empty();
        let hint = match (rows.is_empty(), search.words.trim().is_empty(), self.view) {
            (false, ..) => None,
            _ if bad => Some(
                "no fact that can be read fits, but those under `unreadable` might. No tool here can repair them: \
                 tell the person which file to fix",
            ),
            _ if search.by.is_some() => Some(
                "no fact here fits. `by` looks at who wrote the version that is there now, and many facts name \
                 nobody: try without `by`",
            ),
            (true, false, _) => {
                Some("no fact here holds all of these words: try fewer words, or none to list every fact")
            }
            (true, true, View::Latest) => Some("there are no facts here yet: add some with `write`"),
            (true, true, _) => Some("this view holds no facts here"),
        };
        let answer = self.answer().with_unreadable(found.unreadable);
        let hint = hint.or(answer.hint);
        Ok(json(&Answer { facts: Some(rows), more, next, hint, ..answer }))
    }

    fn get(&self, Get { keys, from }: Get) -> Result<String, Error> {
        let first = keys.first().ok_or_else(|| Error::Invalid("give at least one key".into()))?;
        let mut missing = Vec::new();
        let mut facts = Vec::new();
        for (key, seen) in keys.iter().zip(block_on(self.facts.get(&keys))?) {
            match seen {
                Some(seen) => facts.push(self.whole(seen, from)),
                None => missing.push(key.clone()),
            }
        }
        if facts.is_empty() {
            return Err(Error::NotFound(first.clone()));
        }
        let all: Vec<Key> = facts.iter().map(|fact| fact.key.clone()).collect();
        let facts = fit(facts);
        let not_shown = all[facts.len()..].to_vec();
        let next_from = facts.iter().find_map(|fact| fact.next_from(from));
        Ok(json(&Answer { facts: Some(facts), missing, not_shown, next_from, ..self.answer() }))
    }

    fn explain(&self, Explain { key }: Explain) -> Result<String, Error> {
        let explained = block_on(self.facts.explain(&key))?;
        let (sources, users) = (explained.rests_on.len(), explained.used_by.len());
        let rests_on = fit(explained.rests_on.into_iter().map(Into::into).collect());
        let used_by = fit(explained.used_by.into_iter().map(Into::into).collect());
        Ok(json(&Answer {
            fact: Some(self.whole(explained.fact, 0)),
            more_rests_on: sources - rests_on.len(),
            rests_on,
            more_used_by: users - used_by.len(),
            used_by,
            ..self.answer().with_unreadable(explained.unreadable)
        }))
    }

    fn history(&self, History { key, before }: History) -> Result<String, Error> {
        let mut versions = Older::compare(block_on(self.facts.history(&key))?);
        versions.retain(|one| before.is_none_or(|before| one.version < before));
        versions.reverse();
        let total = versions.len();
        versions.truncate(VERSIONS);
        let mut versions = fit(versions);
        if !self.shows_recorded() {
            versions.iter_mut().for_each(|one| one.recorded_at = None);
        }
        let more = total - versions.len();
        let next_before = versions.last().filter(|_| more > 0).map(|one| one.version);
        let hint = versions.is_empty().then_some("there is no version before that one");
        Ok(json(&Answer { key: Some(key), versions, more, next_before, hint, ..self.answer() }))
    }

    fn check(&self, Check { scope, after }: Check) -> Result<String, Error> {
        // A search gives the version with each reason, all from one moment. The app's own check does not.
        let search = Search { scope, ..Search::default() };
        let all = block_on(self.facts.find(&search, usize::MAX))?;
        let unreadable = if after.is_none() { all.unreadable } else { Vec::new() };
        let mut found = all.facts;
        found.retain(|seen| !seen.reasons.is_empty());
        let only_waits = |seen: &Seen| seen.reasons == [Reason::Proposed];
        found.sort_by_key(only_waits);
        if let Some(after) = &after {
            let place = found.iter().position(|seen| seen.record.key == *after).ok_or_else(|| {
                Error::Invalid(format!("`{after}` no longer needs attention: start again without `after`"))
            })?;
            found.drain(..=place);
        }
        let total = found.len();
        let keys: Vec<Key> = found.iter().map(|seen| seen.record.key.clone()).collect();
        let (waiting, weak): (Vec<_>, Vec<_>) = found.into_iter().partition(only_waits);
        let all_weak = weak.len();
        let facts = fit(weak.into_iter().map(Shown::finding).collect());
        let proposed = if facts.len() == all_weak {
            fit(waiting.iter().map(|seen| link_name(&seen.record.key, seen.record.version)).collect())
        } else {
            Vec::new()
        };
        let shown = facts.len() + proposed.len();
        let next = shown.checked_sub(1).filter(|_| shown < total).map(|last| keys[last].clone());

        let problems = match after {
            Some(_) => Vec::new(),
            None => block_on(self.facts.check(search.scope.as_ref()))?.problems.unwrap_or_default(),
        };
        let all_problems = problems.len();
        let problems = fit(problems.into_iter().map(short_problem).collect());
        let hint = (total + all_problems + unreadable.len() == 0).then_some("nothing here needs attention");
        let answer = self.answer().with_unreadable(unreadable);
        Ok(json(&Answer {
            hint: hint.or(answer.hint),
            facts: Some(facts),
            proposed,
            more_problems: all_problems - problems.len(),
            problems,
            more: total - shown,
            next,
            ..answer
        }))
    }

    fn write(&self, Write { changes, dry_run }: Write, client: Option<String>) -> Result<String, Error> {
        let changes = changes.into_iter().map(|one| change(one, self.utc_offset));
        let changes = changes.collect::<Result<Vec<Change>, Error>>()?;
        let mut author = self.author.clone();
        author.agent = author.agent.or_else(|| client.filter(|name| Author::fits(name)));
        let written = block_on(self.facts.at(View::Latest)?.by(author).apply(&changes, dry_run))?;
        let mut facts: Vec<WroteFact> = written
            .facts
            .into_iter()
            .map(|fact| WroteFact {
                key: fact.key,
                version: fact.version,
                unchanged: !fact.changed,
                attention: Vec::new(),
            })
            .collect();
        if !dry_run {
            // The facts are stored. If this reading fails, the author must still hear that.
            let keys: Vec<Key> = facts.iter().map(|fact| fact.key.clone()).collect();
            let now = block_on(self.facts.get(&keys)).unwrap_or_default();
            for (fact, seen) in facts.iter_mut().zip(now) {
                if let Some(seen) = seen.filter(|seen| seen.record.version == fact.version) {
                    // Its author has just said the status.
                    fact.attention = unsaid(seen.reasons);
                }
            }
            facts.sort_by_key(|fact| fact.attention.is_empty());
        }
        let total = facts.len();
        let facts = fit(facts);
        let commit = written.commit.map(|commit| commit.0);
        Ok(json(&Wrote { commit, dry_run, more: total - facts.len(), facts }))
    }
}

/// Turns the flat change an agent writes into the app's own, with days and links read.
fn change(given: Value, utc_offset: i32) -> Result<Change, Error> {
    let Value::Object(mut set) = given else {
        return Err(Error::Invalid(
            "a change is an object, such as {\"key\": \"team/price\", \"saw\": 1, \"value\": 20}".into(),
        ));
    };
    let key = set.remove("key").unwrap_or(Value::Null);
    let name = key.as_str().unwrap_or("a change without a key").to_owned();
    let wrong = |problem: String| Error::Invalid(format!("`{name}`: {problem}"));
    let saw = set.remove("saw").unwrap_or(Value::Null);
    if let Some(unknown) = set.keys().find(|field| !FIELDS.contains(&field.as_str())) {
        return Err(wrong(format!(
            "a change has no `{unknown}`. It has `key`, `saw` (the version you read) and `{}`",
            FIELDS.join("`, `")
        )));
    }
    let on = |field: &mut Value, read: fn(&str, i32) -> Result<Timestamp, Error>| -> Result<(), Error> {
        if let Some(text) = field.as_str() {
            *field = json!(read(text, utc_offset).map_err(|error| wrong(error.to_string()))?);
        }
        Ok(())
    };
    for name in ["public_at", "due"] {
        set.get_mut(name).map_or(Ok(()), |date| on(date, moment))?;
    }
    if let Some(Value::Object(valid)) = set.get_mut("valid") {
        valid.get_mut("from").map_or(Ok(()), |date| on(date, first_moment))?;
        valid.get_mut("until").map_or(Ok(()), |date| on(date, moment))?;
    }
    if let Some(Value::Array(links)) = set.get_mut("rests_on") {
        for link in links {
            if let Some(text) = link.as_str() {
                let source: Source = text.parse().map_err(|error: Error| wrong(error.to_string()))?;
                *link = json!({"key": source.key, "version": source.version});
            }
        }
    }
    let whole =
        Map::from_iter([("key".into(), key), ("saw".into(), saw), ("set".into(), Value::Object(set))]);
    serde_json::from_value(Value::Object(whole)).map_err(|error| wrong(error.to_string()))
}
