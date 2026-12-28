//! Does what a tool was called for. Everything here may block.

use factkeep_app::{
    AnyStore, Change, Error, Facts, Found, Place, Problem, Reason, Search, Seen, View, nearest,
};
use factkeep_contract::{
    Artifact, Author, Fact, Key, Kind, Recipe, Review, Status, Store, StoreError, Version,
};
use pollster::block_on;
use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer};
use serde_json::{Value, json};

use crate::manual::help;
use crate::shown::{
    Answer, Older, Refusal, Shown, Wrote, WroteFact, fit, json, link_name, names_of, short_problem, unsaid,
};
use crate::tools::{Name, named};

/// How many rows a search shows unless asked otherwise.
const ROWS: usize = 20;
/// How many old versions one answer shows.
const VERSIONS: usize = 10;

/// Finds what is wrong with the notes under the facts and with the files made from them, if there are any.
pub(crate) type Problems = Box<dyn Fn() -> Result<Vec<Problem>, Error> + Send + Sync>;

/// Finds facts faster than by reading all of them. Nothing if it cannot do so now.
pub(crate) type Finder = Box<dyn Fn(&Search, usize) -> Option<Found> + Send + Sync>;

/// What the caller may write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Writes {
    /// Nothing.
    Nothing,
    /// Only proposals. A change that says no status becomes one.
    Proposals,
    /// Everything.
    All,
}

/// The facts of one view, which never changes.
pub(crate) struct Calls<S = AnyStore> {
    facts: Facts<S>,
    pub view: View,
    pub writes: Writes,
    problems: Problems,
    /// Who is asked first when an agent finds.
    pub finder: Option<Finder>,
    /// The tools that this caller has apart from these.
    pub beside: Vec<&'static str>,
    utc_offset: i32,
    /// Whether the store lets nobody decide under a name that is not theirs.
    proved: bool,
    /// Who writes, as far as the environment says.
    author: Author,
}

// The words on these fields are for agents: see `takes.rs`.

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Find {
    /// A fact must hold each, so give one or two. Case and accents do not matter
    #[serde(default)]
    words: String,
    /// Only this and all below, such as team
    #[serde(default, deserialize_with = "scope")]
    #[schemars(with = "Option<Key>")]
    scope: Option<Key>,
    /// Only facts whose last writer gave a name with this in it: not proof
    by: Option<String>,
    /// Else 20
    limit: Option<usize>,
    /// The `next` it gave
    after: Option<Key>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Get {
    keys: Vec<Key>,
    /// The `next_from` it gave
    #[serde(default)]
    from: usize,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Explain {
    key: Key,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct History {
    key: Key,
    /// The `next_before` it gave
    before: Option<Version>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Check {
    /// Only this and all below, such as team
    #[serde(default, deserialize_with = "scope")]
    #[schemars(with = "Option<Key>")]
    scope: Option<Key>,
    /// The `next` it gave
    after: Option<Key>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Manual {
    topic: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Write {
    // Read one by one in [`nested`], so that a refusal names the fact.
    #[schemars(with = "Vec<Flat>")]
    changes: Vec<Value>,
    /// Write nothing
    #[serde(default)]
    dry_run: bool,
}

/// A change as an agent writes it: `key`, `saw`, and [`FIELDS`] beside them.
#[derive(JsonSchema)]
#[expect(dead_code, reason = "`nested` reads it, and this describes it: a test compares them")]
struct Flat {
    /// Lower case words joined by - and /, such as team/price
    key: Key,
    /// The version you read. A new fact has none, and needs `value` and `kind`
    saw: Option<Version>,
    /// The value alone, as any JSON: 20, not "20 EUR a month"
    #[schemars(default)]
    value: Value,
    /// What it is, such as the unit
    text: Option<String>,
    /// observed: read from a live system. extracted: quoted from a document. derived: worked out from other facts.
    /// asserted: a person told you
    kind: Option<Kind>,
    /// Your claim, not a person's approval. Leave it out, unless you were told to set it or the fact is wrong
    status: Option<Status>,
    /// The keys it was worked out from, at their version now, or key@3. Give it again with a new value
    rests_on: Option<Vec<String>>,
    /// Where it was read, with the exact words. Give it again with a new value
    evidence: Option<Vec<Read>>,
    valid: Option<Valid>,
    /// When anyone could have known it, such as 2026-12-25, if the source says so: never guess
    public_at: Option<String>,
    /// When to look again
    due: Option<String>,
    /// How it was made, such as {"how": "formula", "words": "spend / days"}. Never put a login in
    #[schemars(with = "Option<Value>")]
    made: Option<Recipe>,
}

// Any other name in these two is refused, which is not worth saying in every session.

#[derive(JsonSchema)]
#[expect(dead_code, reason = "it only describes")]
struct Read {
    source: String,
    quote: Option<String>,
}

#[derive(JsonSchema)]
#[expect(dead_code, reason = "it only describes")]
struct Valid {
    from: Option<String>,
    until: Option<String>,
}

/// Reads a scope, with or without a slash at the end.
fn scope<'de, D: Deserializer<'de>>(input: D) -> Result<Option<Key>, D::Error> {
    let place = String::deserialize(input)?.parse::<Place>().map_err(D::Error::custom)?;
    Ok(Some(place.into_key()))
}

fn input<T: DeserializeOwned>(given: JsonObject) -> Result<T, Error> {
    crate::takes::given(given).map_err(Error::Invalid)
}

impl<S: Store> Calls<S> {
    /// Takes facts that are already fixed to this view.
    pub fn new(
        facts: Facts<S>,
        view: View,
        writes: Writes,
        utc_offset: i32,
        author: Author,
        proved: bool,
        problems: Problems,
    ) -> Self {
        let writes = if view == View::Latest { writes } else { Writes::Nothing };
        Self { facts, view, writes, problems, finder: None, beside: Vec::new(), utc_offset, proved, author }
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
            Name::Manual => input(given).and_then(|Manual { topic }| {
                let own = Name::of(self.writes).map(Name::as_str);
                let has: Vec<&str> = own.chain(self.beside.iter().copied()).collect();
                crate::manual::look(topic.as_deref(), &has).map_err(Error::Invalid)
            }),
        };
        answer.map_err(|error| refusal(tool.as_str(), &error))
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
        shown.not_here = names_of(&seen.not_here);
        if let Some(decision) = seen.decision {
            shown.decided(decision, self.proved);
        }
        shown.recorded_at = shown.recorded_at.filter(|_| self.shows_recorded());
        shown
    }

    fn find(&self, Find { words, scope, by, limit, after }: Find) -> Result<String, Error> {
        let search = Search { words, scope, by, after, ..Search::default() };
        let limit = limit.unwrap_or(ROWS);
        let found = match self.finder.as_ref().and_then(|find| find(&search, limit)) {
            Some(found) => found,
            None => block_on(self.facts.find(&search, limit))?,
        };
        let mut rows = fit(found.facts.into_iter().map(|seen| Shown::row(seen, self.proved)).collect());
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
        let none = found.is_empty() && unreadable.is_empty() && after.is_none();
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
            None => (self.problems)()?,
        };
        let all_problems = problems.len();
        let problems = fit(problems.into_iter().map(short_problem).collect());
        let hint = if none {
            Some(
                "there are no facts here, so none was checked: look at the scope, or list the facts with `find`",
            )
        } else {
            (total + all_problems + unreadable.len() == 0).then_some("nothing here needs attention")
        };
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
        let changes = changes
            .into_iter()
            .map(|change| nested(change, self.writes))
            .collect::<Result<Vec<Value>, Error>>()?;
        let changes = Change::batch(&json!(changes).to_string(), self.utc_offset)?;
        leave_decisions(&changes)?;
        self.keep_documents(&changes)?;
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
        Ok(json(&Wrote { commit, dry_run, more: total - facts.len(), facts, warnings: written.warnings }))
    }

    /// Refuses a plain value for a key that holds a document. Whoever reads it next would find no document there.
    fn keep_documents(&self, changes: &[Change]) -> Result<(), Error> {
        let is_plain = |value: &Value| {
            Artifact::read(&Fact::new(value.clone(), Kind::Derived, Status::Proposed)).is_none()
        };
        let plain: Vec<Key> = changes
            .iter()
            .filter(|change| change.set.value.as_ref().is_some_and(is_plain))
            .map(|change| change.key.clone())
            .collect();
        let now = block_on(self.facts.at(View::Latest)?.get(&plain))?;
        let document = now.into_iter().flatten().find(|seen| Artifact::read(&seen.record.fact).is_some());
        let Some(document) = document else { return Ok(()) };
        Err(Error::Invalid(format!(
            "`{}` is a document, and this value would make it a plain fact, so nothing was written: send the whole \
             document as {{\"_artifact\": {{\"title\": …, \"body\": …}}}}, as `get` shows it, or use another key for a \
             plain fact",
            document.record.key
        )))
    }
}

/// What an agent hears that was refused.
fn refusal(tool: &str, error: &Error) -> String {
    let report = error.report();
    let help = help(tool, report.code);
    json(&Refusal::from(report).helped(help))
}

/// Refuses to write where a decision is kept, whatever the change says. Anything else there would hide what a person
/// decided. A program with the key of a person is still a program.
fn leave_decisions(changes: &[Change]) -> Result<(), Error> {
    let Some(about) = changes.iter().find_map(|change| Review::decides(&change.key)) else { return Ok(()) };
    Err(StoreError::NotAllowed(only_a_person(&about)).into())
}

/// What a program hears that tries to decide about this fact.
pub fn only_a_person(about: &Key) -> String {
    format!(
        "only a person decides about `{about}`, and no tool can do it, so nothing was written: ask them to run \
         `factkeep approve {about} --saw N` with the version they read, or to decide in the app"
    )
}

/// The parts of a change besides `key` and `saw`, which [`factkeep_app::Fields`] reads.
const FIELDS: [&str; 9] =
    ["value", "text", "kind", "status", "rests_on", "evidence", "valid", "public_at", "due"];

/// What the options of the command line call `evidence`, `public_at` and `valid`. They are taken, but a second name
/// for a thing is not worth describing in every session.
const ALSO: [&str; 5] = ["source", "quote", "public", "valid_from", "valid_until"];

/// Turns the flat change an agent writes into the form of a batch, which [`Change::batch`] reads.
pub fn nested(given: Value, writes: Writes) -> Result<Value, Error> {
    let Value::Object(mut set) = given else {
        return Err(Error::Invalid(
            "a change is an object, such as {\"key\": \"team/price\", \"saw\": 1, \"value\": 20}".into(),
        ));
    };
    let key = set.remove("key").unwrap_or(Value::Null);
    let name = key.as_str().unwrap_or("a change without a key").to_owned();
    let wrong = |problem: String| Error::Invalid(format!("`{name}`: {problem}"));
    let saw = set.remove("saw").unwrap_or(Value::Null);
    let made = set.remove("made").unwrap_or(Value::Null);
    if let Some(unknown) = set.keys().find(|field| !FIELDS.iter().chain(&ALSO).any(|name| name == field)) {
        let near = nearest(unknown, ["key", "saw", "made"].into_iter().chain(FIELDS));
        let near = near.map(|near| format!(": did you mean `{near}`?")).unwrap_or_default();
        return Err(wrong(format!(
            "a change has no `{unknown}`{near}. It has `key`, `saw` (the version you read), `made` and `{}`",
            FIELDS.join("`, `")
        )));
    }
    if writes == Writes::Proposals {
        // Without this, a change to an accepted fact would leave it accepted.
        let status = set.entry("status").or_insert_with(|| "proposed".into());
        if status != "proposed" {
            let refusal = format!("your key may only propose, so leave the status of `{name}` out");
            return Err(StoreError::NotAllowed(refusal).into());
        }
    }
    Ok(json!({"key": key, "saw": saw, "set": set, "made": made}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::takes::takes;

    /// What an agent is told of a change, what is taken, and what the batch reads must be the same.
    #[test]
    fn a_change_is_described_as_it_is_read() {
        let told = Value::from(takes::<Flat>());
        let told: Vec<&String> = told["properties"].as_object().unwrap().keys().collect();
        let mut taken = [&["key", "saw", "made"], &FIELDS[..]].concat();
        taken.sort_unstable();
        assert_eq!(told, taken);
        for name in taken {
            // No field takes this, so the batch must complain about the value, or take it. It must know the name.
            let mut change = json!({"key": "a", "saw": 1});
            change[name] = json!([{"nothing": 1}]);
            let flat = nested(change, Writes::All).unwrap();
            let said = Change::batch(&json!([flat]).to_string(), 0).err().map(|error| error.to_string());
            let unknown = format!("unknown field `{name}`");
            assert!(!said.as_deref().unwrap_or_default().contains(&unknown), "{said:?}");
        }
        let error = nested(json!({"key": "a", "values": 1}), Writes::All).unwrap_err().to_string();
        assert!(error.contains("a change has no `values`"), "{error}");
    }

    /// Scenario: agent-manual: A call has a wrong form
    /// Scenario: agent-manual: A refusal that the manual cannot help with
    #[test]
    fn only_a_wrong_form_names_its_page() {
        let hint = |tool: &str, error: Error| {
            serde_json::from_str::<Value>(&refusal(tool, &error)).unwrap()["hint"].clone()
        };
        let wrong = || input::<Get>(JsonObject::from_iter([("key".to_owned(), json!("a"))])).err().unwrap();
        let hinted = hint("get", wrong());
        assert!(
            hinted.as_str().is_some_and(|hint| hint.contains("`manual`") && hint.contains("`get`")),
            "{hinted}"
        );
        assert_eq!(hint("manual", wrong()), Value::Null, "that would lead nowhere");
        let key = Key::parse("a").unwrap();
        for other in [Error::NotFound(key), StoreError::NotAllowed("no".into()).into(), Error::Busy] {
            assert_eq!(hint("get", other), Value::Null);
        }
    }
}
