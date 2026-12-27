#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]
//! Whoever knows which facts fit reads only their rows. Each must say the same as if every fact had been read.

mod common;

use common::{World, block_on, given, key};
use factkeep_app::{Change, Looked, Search, Seen, is_shown, plain, searched, writers};
use factkeep_contract::{
    Act, At, Author, Dependency, Expected, Fact, Key, Kind, Page, Record, Review, Status, Store, Version,
    Write,
};
use serde_json::{Value, json};

const NAMES: [&str; 9] =
    ["a", "b", "teas/a", "teas/b", "teas/old/c", "costs/20", "costs/d", "notes", "notes/e"];

/// A store after many steps in any order, and a source of chance.
struct Trial {
    world: World,
    random: u64,
}

impl Trial {
    fn pick(&mut self, below: usize) -> usize {
        self.random =
            self.random.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(self.random >> 33).unwrap() % below
    }

    fn name(&mut self) -> &'static str {
        NAMES[self.pick(NAMES.len())]
    }

    /// Everything that stands somewhere now.
    fn all(&self) -> Vec<Record> {
        let store = self.world.store();
        let keys = block_on(store.scan(None, Page { after: None, limit: 10_000 }, At::Latest)).unwrap();
        block_on(store.get_many(&keys, At::Latest)).unwrap().into_iter().flatten().collect()
    }

    /// Something that a person or an agent does. What the store refuses is no step.
    fn step(&mut self, number: usize) {
        let name = self.name();
        let now = block_on(self.world.store().get_many(&[key(name)], At::Latest)).unwrap().remove(0);
        let now = now.filter(|now| now.key == key(name));
        let saw = now.as_ref().map(|now| now.version.0);
        match self.pick(10) {
            0..=3 => {
                let value = match self.pick(4) {
                    0 => json!("20% Café"),
                    1 => json!({"monthly_cost": number, "in": ["Đà Nẵng", true]}),
                    2 => json!({"_artifact": {"title": "Green tea", "body": {"markdown": "Steep 3 min"}}}),
                    _ => json!(number),
                };
                let status = ["proposed", "supported", "disputed", "wrong", "superseded"][self.pick(5)];
                let mut set =
                    json!({"value": value, "kind": "asserted", "status": status, "text": "See c++."});
                if self.pick(2) == 0 {
                    set["evidence"] = json!([{"source": "invoice-7.pdf", "quote": "Total 20"}]);
                }
                if self.pick(2) == 0 {
                    let on = self.name();
                    set["rests_on"] = json!([on]);
                }
                if self.pick(5) == 0 {
                    set["due"] = json!("2026-02-01");
                }
                let who = ["Scout", "Émile"][self.pick(2)];
                let batch = json!([{"key": name, "saw": saw, "anew": saw.is_none(), "set": set}]).to_string();
                let batch = Change::batch(&batch, 0).unwrap();
                drop(block_on(self.world.agent(who).apply(&batch, false)));
            }
            4 | 5 => {
                let to = self.name();
                drop(block_on(self.world.facts.rename(&key(name), &key(to), false, false)));
            }
            6 => {
                // Into the trash, or back.
                let Some(now) = now else { return };
                let mut fact = now.fact.clone();
                if fact.value["_artifact"].is_object() {
                    let was = fact.value["_artifact"]["trashed"] == true;
                    fact.value["_artifact"]["trashed"] = json!(!was);
                    self.commit(vec![(key(name), Some(now.version), fact)]);
                }
            }
            _ => {
                let Some(now) = now else { return };
                let act = [Act::Approve, Act::Approve, Act::Refuse, Act::Comment][self.pick(4)];
                self.decide(act, &now, number);
            }
        }
    }

    /// A decision with its words, about this version or the one before it.
    fn decide(&mut self, act: Act, now: &Record, number: usize) {
        let version = Version(now.version.0.saturating_sub(u64::from(self.pick(4) == 0)).max(1));
        self.write_decision(act, &now.key, version, number, "Without tax.");
    }

    /// The same about the first version, in these words.
    fn say(&self, act: Act, name: &str, words: &str) {
        self.write_decision(act, &key(name), Version(1), 0, words);
    }

    fn write_decision(&self, act: Act, of: &Key, version: Version, number: usize, words: &str) {
        let fact = |act, text: &str| {
            let value = Review { act, at: None, by: "people/ana".into(), seal: None }.to_value();
            let status = if act == Act::Approve { Status::Supported } else { Status::Proposed };
            let rests_on = vec![Dependency { key: of.clone(), version }];
            Fact { rests_on, text: text.into(), ..Fact::new(value, Kind::Asserted, status) }
        };
        let decision = Review::decision_key(of);
        let there =
            block_on(self.world.store().get_many(std::slice::from_ref(&decision), At::Latest)).unwrap();
        let there = there[0].as_ref().map(|there| there.version);
        let comment = Review::comment_key(of, u64::try_from(number).unwrap() + 1);
        self.commit(vec![(decision, there, fact(act, "")), (comment, None, fact(Act::Comment, words))]);
    }

    fn commit(&self, all: Vec<(Key, Option<Version>, Fact)>) {
        let expected = all.iter().map(|(key, version, _)| Expected { key: key.clone(), version: *version });
        let expected = expected.collect();
        let writes = all.into_iter().map(|(key, _, fact)| Write::new(key, fact)).collect();
        let by = Author { person: Some("people/ana".into()), ..Author::default() };
        drop(block_on(self.world.store().commit(writes, expected, by)));
    }

    fn search(&mut self) -> Search {
        let words =
            ["", "20", "20%", "cafe 20", "y_c", "7.p", "e", "da nang", "c++", "tea", "teas/", "true", "zz"];
        let scope = [None, None, None, Some("teas"), Some("costs"), Some("notes"), Some("sys")];
        let by = [None, None, None, Some("scout"), Some("EMILE"), Some("o")];
        let after = (self.pick(4) == 0).then(|| key(self.name()));
        Search {
            words: words[self.pick(words.len())].into(),
            scope: scope[self.pick(scope.len())].map(key),
            by: by[self.pick(by.len())].map(Into::into),
            after,
            ..Search::default()
        }
    }
}

/// The rule for words as it was before two places asked it: all that a fact says in one text.
fn has_all(record: &Record, words: &str) -> bool {
    fn leaves(value: &Value, all: &mut Vec<String>) {
        match value {
            Value::String(text) => all.push(text.clone()),
            Value::Array(items) => items.iter().for_each(|item| leaves(item, all)),
            Value::Object(fields) => fields.iter().for_each(|(name, inner)| {
                all.push(name.clone());
                leaves(inner, all);
            }),
            other => all.push(other.to_string()),
        }
    }
    let mut all = vec![record.key.to_string(), record.fact.text.clone()];
    leaves(&record.fact.value, &mut all);
    for evidence in &record.fact.evidence {
        all.extend([evidence.source.clone(), evidence.quote.clone().unwrap_or_default()]);
    }
    let all = plain(&all.join("\n"));
    plain(words).split_whitespace().all(|word| all.contains(word))
}

/// Whether a fact belongs in the answer, said a second time and in plain words. Both ways of finding share one rule, so
/// they would be wrong together.
fn should_fit(record: &Record, search: &Search) -> bool {
    let key = record.key.as_str();
    let is_in = |place: &str| key == place || key.starts_with(&format!("{place}/"));
    let in_scope = search.scope.as_ref().map_or(!is_in("sys"), |scope| is_in(scope.as_str()));
    let Author { agent, model, session, person } = &record.by;
    let names: Vec<String> =
        [agent, model, session, person].into_iter().flatten().map(|one| plain(one)).collect();
    let by = search.by.as_ref().map(|by| plain(by));
    in_scope
        && record.fact.value["_artifact"]["trashed"] != true
        && search.after.as_ref().is_none_or(|after| key > after.as_str())
        && by.is_none_or(|by| names.iter().any(|name| name.contains(&by)))
        && has_all(record, &search.words)
}

/// Scenario: saved-index: Any question is asked twice
#[test]
fn rows_say_the_same_as_a_look_at_everything() {
    let (mut rows, mut decided, mut stale) = (0, 0, 0);
    for seed in 1..=60 {
        let mut trial = Trial { world: World::new(), random: seed };
        for step in 0..60 {
            trial.step(step);
            if step % 6 != 5 {
                continue;
            }
            // Some facts are due by now, and some not yet.
            trial.world.on(if step < 30 { "01-15" } else { "03-01" });
            let all = trial.all();
            let last =
                block_on(trial.world.store().changed(factkeep_contract::CommitId(0), 10_000)).unwrap().last;
            for _ in 0..6 {
                let search = trial.search();
                let limit = 1 + trial.pick(6);
                let said = format!("seed {seed}, step {step}, {search:?}, at most {limit}");
                let found = block_on(trial.world.facts.find(&search, limit)).unwrap();
                let looked = Looked::new(&search);
                let mut fits: Vec<Key> = Vec::new();
                for one in &all {
                    let fit = is_shown(&one.key, &one.fact)
                        && looked.fits(&one.key, &writers(&one.by), || searched(&one.fact));
                    assert_eq!(fit, should_fit(one, &search), "{said}: {}", one.key);
                    if fit {
                        fits.push(one.key.clone());
                    }
                }
                fits.sort();
                assert_eq!(found.total, fits.len(), "{said}");
                fits.truncate(limit);
                let seen: Vec<Seen> = block_on(trial.world.facts.rows(&fits, last)).unwrap();
                assert_eq!(seen, found.facts, "{said}");
                rows += seen.len();
                decided += seen.iter().filter(|one| one.decision.is_some()).count();
                stale += seen.iter().filter(|one| !one.reasons.is_empty()).count();
            }
        }
    }
    // Otherwise it would show nothing.
    assert!(
        rows > 2_000 && decided > 100 && stale > 500,
        "{rows} rows, {decided} decided, {stale} with reasons"
    );
}

/// Scenario: saved-index: A commit lands during the question
#[test]
fn rows_are_of_the_commit_that_was_asked_for() {
    let world = World::new();
    world.add("price", json!({"value": 1, "kind": "asserted", "status": "supported"}));
    world.add("total", json!({"value": 9, "kind": "derived", "status": "supported", "rests_on": ["price"]}));
    let before = block_on(world.store().changed(factkeep_contract::CommitId(0), 100)).unwrap().last;
    let old = world.everything();
    world.set("price", 1, json!({"value": 2}));
    block_on(world.facts.add(key("later"), given(json!({"value": 1, "kind": "asserted"})), false)).unwrap();
    let keys = ["later", "price", "total"].map(key);
    assert_eq!(block_on(world.facts.rows(&keys, before)).unwrap(), old);
    assert_ne!(world.everything(), old);
}

/// Scenario: saved-index: Any question is asked twice
#[test]
fn a_list_leaves_out_the_words_of_an_approval_whatever_was_said_about_a_neighbour() {
    let world = World::new();
    for name in ["notes", "notes/e"] {
        world.add(name, json!({"value": 1, "kind": "asserted", "status": "proposed"}));
    }
    let trial = Trial { world, random: 1 };
    let said = |trial: &Trial| -> Vec<(Act, Option<String>)> {
        let found = block_on(trial.world.facts.find(&Search::default(), 10)).unwrap().facts;
        found.into_iter().filter_map(|seen| seen.decision).map(|one| (one.act, one.why)).collect()
    };
    trial.say(Act::Approve, "notes/e", "I counted it");
    assert_eq!(said(&trial), [(Act::Approve, None)]);
    trial.say(Act::Refuse, "notes", "Too old");
    // The words of the refusal are its own, and those of the approval still stay out.
    assert_eq!(said(&trial), [(Act::Refuse, Some("Too old".into())), (Act::Approve, None)]);
    // Whoever asks for the approved one by its address gets them.
    let one = block_on(trial.world.facts.get(&[key("notes/e")])).unwrap().remove(0).unwrap();
    assert_eq!(one.decision.unwrap().why.as_deref(), Some("I counted it"));
}
