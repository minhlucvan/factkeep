//! Whether the lines in memory are those of a new start, and those of the store itself. Nobody else could notice that a
//! list is wrong.

use std::collections::BTreeMap;

use factkeep_contract::{Act, At, Page, Status, Store as _};
use pollster::block_on;
use serde_json::{Value, json};

use super::derive::Derived;
use super::lines::{Changed, Changes, Known, Line};
use super::take::tests::{Shelf, key, on, open, page};
use crate::holds;
use crate::keys::random;

type Lines = BTreeMap<String, Value>;

/// All that the lists and the trash say.
fn told(known: &Known) -> (Lines, Lines) {
    let line = |(key, line): (&factkeep_contract::Key, &Line)| {
        let file = line.file.as_ref().map(|file| &file.path);
        let fields: Vec<_> = line.fields.iter().map(|one| format!("{one:?}")).collect();
        (
            key.to_string(),
            json!([
                line.told(factkeep_contract::Face::default()),
                line.yes,
                line.is_refused,
                line.commit,
                line.trashed,
                file,
                fields
            ]),
        )
    };
    (known.pages.iter().map(line).collect(), known.trash.iter().map(line).collect())
}

/// The same from the store, where each fact is read with all its versions, one after the other.
fn by_hand(shelf: &Shelf) -> (Lines, Lines) {
    let page = Page::first(10_000);
    let keys = block_on(shelf.scan(None, page, At::Latest)).unwrap();
    let now = block_on(shelf.get_many(&keys, At::Latest)).unwrap();
    let mut all = (Lines::new(), Lines::new());
    for (at, record) in keys.iter().zip(now) {
        let record = record.unwrap();
        let Some(small) = Derived::of(&record).small else { continue };
        let history = |key| block_on(shelf.history(&[key], At::Latest)).unwrap().remove(0);
        let (yes, is_refused) =
            holds::yes(&history(at.clone()), &history(factkeep_contract::Review::decision_key(at)));
        let stands = |source: &factkeep_contract::Dependency| {
            let now =
                block_on(shelf.get_many(std::slice::from_ref(&source.key), At::Latest)).unwrap().remove(0);
            now.is_some_and(|now| now.version == source.version)
        };
        let has_moved = !record.fact.rests_on.iter().all(stands);
        let mut line = json!({
            "id": record.id, "version": record.version, "by": record.by, "at": record.recorded_at,
            "title": small.title, "opens": small.opens,
        });
        let said = json!(yes);
        if let Some(yes) = yes.filter(|_| !is_refused) {
            let is_older = yes.version != record.version;
            line["checked"] =
                json!({"by": yes.by, "at": yes.at, "look": is_older || has_moved, "no_yes": is_older});
        }
        let fields: Vec<_> = small.fields.iter().map(|one| format!("{one:?}")).collect();
        let list = if small.trashed { &mut all.1 } else { &mut all.0 };
        list.insert(
            at.to_string(),
            json!([line, said, is_refused, record.commit, small.trashed, null, fields]),
        );
    }
    all
}

/// Scenario: saved-index: Someone deletes the file
#[test]
fn the_lines_in_memory_are_those_of_the_store() {
    let seed = u64::from_str_radix(&random().unwrap()[..15], 16).unwrap();
    let mut state = seed;
    let mut below = |most: usize| {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(state >> 33).unwrap() % most
    };
    let shelf = Shelf::new();
    let mut index = open(&shelf.folder, &shelf);
    let mut known = Known::all(&index).unwrap();
    let mut names: Vec<String> = Vec::new();
    let mut seen = [0; 4];
    for step in 0..500 {
        let who = names.get(below(1_000) % names.len().max(1)).cloned();
        let source = format!("s{}", below(6));
        match (below(13), who) {
            (0 | 1, _) => {
                if shelf.version(&source).is_some() || step < 100 {
                    shelf.save(&source, page("Source", &format!("{step}")));
                }
            }
            (2 | 3, _) | (_, None) => {
                let name = format!("p{step}");
                shelf.save(&name, page(&format!("Page {step}"), "---\nicon: leaf\n---\n"));
                names.push(name);
            }
            (4 | 5, Some(name)) => {
                let now = shelf.version(&source).unwrap_or(1);
                let saw = now.saturating_sub(below(2) as u64).max(1);
                shelf.save(&name, on(page(&format!("Page {step}"), "x"), &[(&source, saw)]));
            }
            (6..=8, Some(name)) => {
                shelf.decide(&name, if below(4) == 0 { Act::Refuse } else { Act::Approve })
            }
            (9, Some(name)) => {
                let to = format!("m{step}");
                shelf.rename(&name, &to);
                names.retain(|one| *one != name);
                // Sometimes another page takes the address at once.
                if below(2) == 0 {
                    shelf.save(&name, page(&format!("Heir {step}"), "x"));
                    names.push(name);
                }
                names.push(to);
            }
            (10, Some(name)) => {
                let mut fact = page(&format!("Away {step}"), "x");
                if below(3) == 0 {
                    fact.status = Status::Superseded;
                } else {
                    fact.value["_artifact"]["trashed"] = true.into();
                }
                shelf.save(&name, fact);
            }
            _ => {
                let (part, mut changes) = (1 + below(9), Changes::default());
                loop {
                    let taken = index.take(&shelf, part).unwrap_or_else(|_| panic!("the index works"));
                    changes.add(taken.changes);
                    if taken.stands.whole {
                        break;
                    }
                }
                known.take(Changed::of(&index, changes).unwrap());
                let (mine, anew) = (told(&known), told(&Known::all(&index).unwrap()));
                assert_eq!(mine, anew, "seed {seed}, step {step}: a new start says something else");
                assert_eq!(mine, by_hand(&shelf), "seed {seed}, step {step}: the store says something else");
                assert_eq!(known.upto, shelf.last());
                let checked =
                    |look: bool| mine.0.values().filter(|one| one[0]["checked"]["look"] == look).count();
                for (seen, now) in
                    seen.iter_mut().zip([mine.0.len(), mine.1.len(), checked(true), checked(false)])
                {
                    *seen += now;
                }
            }
        }
    }
    assert!(seen.iter().all(|seen| *seen > 0), "seed {seed}: something never came up: {seen:?}");
    assert!(known.pages.keys().all(|one| *one != key("sys")));
}
