//! An agent that knows nothing of the app. It gets a store and does what the stored reviews ask for.
//!
//! What it can fix is small and invented: a comment that asks to leave out refunds.

use std::collections::BTreeMap;

use factkeep_contract::{
    Act, Artifact, At, Author, Body, Dependency, Expected, Fact, Key, Page, Place, Record, Review, Status,
    Store, Version, Write,
};
use factkeep_core::{Reason, blocks, find, review};
use pollster::block_on;

fn everything(store: &impl Store) -> BTreeMap<Key, Record> {
    let page = Page { after: None, limit: usize::MAX };
    let keys = block_on(store.scan(None, page, At::Latest)).unwrap_or_default();
    let records = block_on(store.get_many(&keys, At::Latest)).unwrap_or_default();
    records.into_iter().flatten().map(|record| (record.key.clone(), record)).collect()
}

/// Looks for refusals in the review list, fixes what they ask for, and says what it did.
pub fn repair(store: &impl Store) -> Vec<String> {
    let all = everything(store);
    let latest: Vec<Record> = all.values().cloned().collect();
    let Some(newest) = latest.iter().map(|record| record.recorded_at).max() else { return Vec::new() };
    let refused = review(&latest, newest)
        .into_iter()
        .filter(|finding| finding.reasons == [Reason::Disputed])
        .filter_map(|finding| all.get(&finding.key))
        .filter(|record| matches!(Review::read(&record.fact), Some(Ok(review)) if review.act == Act::Refuse))
        .filter_map(|record| record.fact.rests_on.first().cloned());
    refused.flat_map(|about| fix(store, &all, &about)).collect()
}

fn fix(store: &impl Store, all: &BTreeMap<Key, Record>, about: &Dependency) -> Vec<String> {
    let Some(artifact) = all.get(&about.key) else { return Vec::new() };
    let Some(Ok(content)) = Artifact::read(&artifact.fact) else { return Vec::new() };
    let shown = blocks(&content.body);
    let mut done = Vec::new();
    for record in all.values().filter(|record| record.key.is_within(&Review::scope(&about.key))) {
        let Some(Ok(Review { act: Act::Comment, at: Some(at), .. })) = Review::read(&record.fact) else {
            continue;
        };
        let words = record.fact.text.to_lowercase();
        if record.fact.status != Status::Proposed || !words.contains("refund") {
            continue;
        }
        // The place leads to the fact it cites, and that is where the number must be fixed.
        let spot = find(&content.body, &shown, &at).map(|found| found.spot);
        let same_spot = |place: &Place| find(&content.body, &shown, place).map(|found| found.spot) == spot;
        let Some(cite) = content.cites.iter().find(|cite| spot.is_some() && same_spot(&cite.at)) else {
            continue;
        };
        done.push(format!("{} asks: {}", record.key, record.fact.text));
        done.extend(correct(store, all, &cite.key));
    }
    done
}

/// Takes the refund off a source, then brings everything that rests on it up to date, step by step.
fn correct(store: &impl Store, all: &BTreeMap<Key, Record>, source: &Key) -> Vec<String> {
    let channel = source.as_str().rsplit('/').next().unwrap_or_default();
    let refund = Key::parse(&format!("refunds/{channel}")).ok().and_then(|key| all.get(&key));
    let (Some(refund), Some(old)) = (refund, all.get(source)) else { return Vec::new() };
    let (Some(spent), Some(back)) = (old.fact.value.as_i64(), refund.fact.value.as_i64()) else {
        return Vec::new();
    };
    let mut fact = old.fact.clone();
    fact.value = (spent - back).into();
    fact.text = "The invoice less the refund for invalid clicks.".into();
    fact.evidence.extend(refund.fact.evidence.clone());
    fact.rests_on = vec![Dependency { key: refund.key.clone(), version: refund.version }];
    let mut done = vec![write(store, source, fact, old.version)];

    // Each round repairs the facts and artifacts whose sources are all current except those just fixed.
    loop {
        let now = everything(store);
        let records: Vec<Record> = now.values().cloned().collect();
        let stale = factkeep_core::stale(&records);
        let ready = records.iter().find(|record| {
            stale.contains(&record.key)
                && !Review::is_review_key(&record.key)
                && record.fact.rests_on.iter().all(|source| !stale.contains(&source.key))
        });
        let Some(record) = ready else { return done };
        done.push(write(store, &record.key, renewed(store, &now, record), record.version));
    }
}

/// The same fact on the present versions of its sources.
fn renewed(store: &impl Store, now: &BTreeMap<Key, Record>, record: &Record) -> Fact {
    let mut fact = record.fact.clone();
    let mut changes = Vec::new();
    for source in &mut fact.rests_on {
        let Some(latest) = now.get(&source.key) else { continue };
        let history =
            block_on(store.history(std::slice::from_ref(&source.key), At::Latest)).unwrap_or_default();
        let used = history.iter().flatten().find(|record| record.version == source.version);
        if let Some(used) = used.filter(|used| used.version != latest.version) {
            changes.push((shown(&used.fact), shown(&latest.fact)));
        }
        source.version = latest.version;
    }
    let Some(Ok(mut artifact)) = Artifact::read(&fact) else {
        let sum =
            fact.rests_on.iter().filter_map(|source| now.get(&source.key)?.fact.value.as_i64()).sum::<i64>();
        fact.value = sum.into();
        return fact;
    };
    for (old, new) in changes {
        let renew = |text: &mut String| *text = text.replace(&old, &new);
        match &mut artifact.body {
            Body::Markdown(text) => {
                renew(text);
                *text = text.lines().map(cost_per_order).collect::<Vec<_>>().join("\n");
            }
            Body::Html(text) => renew(text),
            _ => {}
        }
        for cite in &mut artifact.cites {
            if let Place::Passage { quote, before, after } = &mut cite.at {
                [quote, before, after].into_iter().for_each(renew);
            }
        }
    }
    fact.value = artifact.to_value();
    fact
}

/// A table row of the report with its last cell worked out again: spend divided by orders.
fn cost_per_order(line: &str) -> String {
    let cells: Vec<&str> = line.split('|').map(str::trim).collect();
    let number = |text: &str| text.replace(',', "").parse::<f64>().ok();
    match cells[..] {
        ["", name, spend, orders, _, ""] => match (number(spend), number(orders)) {
            (Some(spent), Some(count)) => format!("| {name} | {spend} | {orders} | {:.2} |", spent / count),
            _ => line.to_owned(),
        },
        _ => line.to_owned(),
    }
}

/// A number as the artifacts write it: 41,200.
fn shown(fact: &Fact) -> String {
    let digits = fact.value.to_string();
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

fn write(store: &impl Store, key: &Key, fact: Fact, seen: Version) -> String {
    let expected = vec![Expected { key: key.clone(), version: Some(seen) }];
    let by = Author { agent: Some("repair-agent".into()), ..Author::default() };
    match block_on(store.commit(vec![Write { key: key.clone(), fact }], expected, by)) {
        Ok(done) => format!("wrote {key}, version {}", done.versions[0].0),
        Err(error) => format!("could not write {key}: {error}"),
    }
}
