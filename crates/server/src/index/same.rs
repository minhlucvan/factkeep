//! Whether the index says the same as the lists that read every page. It decides whether they may take its place.

use std::collections::BTreeMap;

use factkeep_contract::{Act, Status};
use factkeep_review::FieldValue;
use serde_json::{Value, json};

use super::derive::Small;
use super::file::Index;
use super::take::tests::{Shelf, fill, on, open, page};
use crate::holds::Yes;
use crate::keys::random;
use crate::{listing, trash};

type Lines = BTreeMap<String, Value>;

/// The lines of the lists and those of the trash.
fn told(index: &Index) -> (Lines, Lines) {
    let query = "SELECT page, key, version, small, yes,
            EXISTS (SELECT 1 FROM rests WHERE thing = things.id AND moved)
        FROM things WHERE small IS NOT NULL";
    let mut query = index.connection.prepare(query).unwrap();
    let mut rows = query.query([]).unwrap();
    let (mut lists, mut trash) = (Lines::new(), Lines::new());
    while let Some(row) = rows.next().unwrap() {
        let (id, key): (String, String) = (row.get(0).unwrap(), row.get(1).unwrap());
        let version: i64 = row.get(2).unwrap();
        let small: Small = serde_json::from_str(&row.get::<_, String>(3).unwrap()).unwrap();
        let yes = row.get::<_, Option<String>>(4).unwrap();
        let yes: Option<Yes> = yes.map(|yes| serde_json::from_str(&yes).unwrap());
        let has_moved: bool = row.get(5).unwrap();
        let mut line = json!({
            "id": id, "version": version, "by": small.by, "at": small.at, "title": small.title, "opens": small.opens,
        });
        if small.trashed {
            line["key"] = key.clone().into();
            line["file"] = json!(small.file.map(|file| file.path));
            trash.insert(key, line);
            continue;
        }
        if small.is_table {
            line["table"] = true.into();
        }
        if let Some(FieldValue::One(icon)) =
            small.fields.iter().find(|one| one.name == "icon").map(|one| &one.held)
        {
            line["icon"] = icon.clone().into();
        }
        if let Some(yes) = yes {
            let is_older = yes.version.0 != version.cast_unsigned();
            line["checked"] =
                json!({"by": yes.by, "at": yes.at, "look": is_older || has_moved, "no_yes": is_older});
        }
        lists.insert(key, line);
    }
    (lists, trash)
}

/// Scenario: saved-index: Someone deletes the file
#[test]
fn the_index_says_what_the_lists_say() {
    let seed = u64::from_str_radix(&random().unwrap()[..15], 16).unwrap();
    let mut state = seed;
    let mut below = |most: usize| {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(state >> 33).unwrap() % most
    };
    let shelf = Shelf::new();
    let mut index = open(&shelf.folder, &shelf);
    let lists = listing::Listing::default();
    let mut names: Vec<String> = Vec::new();
    let mut seen = [0; 4];
    for step in 0..500 {
        let who = names.get(below(1_000) % names.len().max(1)).cloned();
        match (below(12), who) {
            // The lists of before do not know a source that moved, so these stay where they are.
            (0 | 1, _) => shelf.save(&format!("s{}", below(6)), page("Source", &format!("{step}"))),
            (2 | 3, _) | (_, None) => {
                let name = format!("p{step}");
                shelf.save(&name, page(&format!("Page {step}"), "---\nicon: leaf\n---\n"));
                names.push(name);
            }
            (4 | 5, Some(name)) => {
                let now = shelf.version(&format!("s{}", below(6))).unwrap_or(1);
                let source = (format!("s{}", below(6)), now.saturating_sub(below(2) as u64).max(1));
                shelf.save(&name, on(page(&format!("Page {step}"), "x"), &[(&source.0, source.1)]));
            }
            (6..=8, Some(name)) => {
                shelf.decide(&name, if below(4) == 0 { Act::Refuse } else { Act::Approve })
            }
            (9, Some(name)) => {
                let to = format!("m{step}");
                shelf.rename(&name, &to);
                names.retain(|one| *one != name);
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
                fill(&mut index, &shelf, 1 + below(9));
                let (mine, thrown) = told(&index);
                assert_eq!(mine, listing::told_all(&lists, &shelf, shelf.last()), "seed {seed}, step {step}");
                assert_eq!(thrown, trash::told_all(&shelf), "seed {seed}, step {step}");
                let checked = |look: bool| mine.values().filter(|one| one["checked"]["look"] == look).count();
                for (seen, now) in
                    seen.iter_mut().zip([mine.len(), thrown.len(), checked(true), checked(false)])
                {
                    *seen += now;
                }
            }
        }
    }
    assert!(seen.iter().all(|seen| *seen > 0), "seed {seed}: something never came up: {seen:?}");
}
