//! Approved and waiting pages while rounds are stopped, and any order of what people and agents do on two computers.

use super::*;

/// Every kind of change on both sides, on pages that someone approved.
fn busy_and_approved() -> World {
    let names = ["same", "here", "there", "both", "ask", "yes", "no", "gone", "trash", "trash-waits", "back"];
    let world = World::new(&[]);
    for name in names {
        world.edit(&format!("wiki/notes/{name}"), LINES);
        world.yes(&format!("wiki/notes/{name}"), 1);
    }
    world.round();
    let page = |name: &str| format!("wiki/notes/{name}");
    let file = |name: &str| format!("notes/{name}.md");
    for name in ["there", "both", "ask", "yes", "no"] {
        world.agent_edits(&page(name), &LINES.replace("one", "AGENT"));
    }
    world.save(&file("here"), LINES.replace("four", "MINE"));
    world.save(&file("both"), LINES.replace("four", "MINE"));
    world.save(&file("ask"), LINES.replace("one", "MINE"));
    world.yes(&page("yes"), 2);
    world.no(&page("no"), 2);
    world.delete(&file("gone"));
    world.trash_page(&page("trash"));
    world.yes(&page("trash"), 2);
    world.trash_page(&page("trash-waits"));
    world.decide(Act::TakeBack, &page("back"), 1, binh());
    world
}

/// Scenario: folder-sync: The program is killed
#[test]
fn a_round_with_waiting_pages_is_killed_at_every_call() {
    let world = busy_and_approved();
    world.space.calls.stop_at(None);
    world.round();
    let calls = world.space.calls.count();
    assert!(calls > 10, "{calls}");
    world.assert_quiet();
    let expected = both_sides(&world);
    let file = |name: &str| world.file(&format!("notes/{name}.md"));
    for name in ["same", "there", "no", "trash-waits", "back"] {
        assert_eq!(file(name), LINES, "{name}");
    }
    assert_eq!(file("both"), LINES.replace("four", "MINE"));
    assert_eq!(file("yes"), LINES.replace("one", "AGENT"));
    assert_eq!(world.trash().into_keys().collect::<Vec<_>>(), ["notes/trash.md"]);
    for (call, after) in (1..=calls).flat_map(|call| [(call, false), (call, true)]) {
        let world = busy_and_approved();
        world.space.calls.stop_at(Some((call, after)));
        let killed = world.try_round();
        world.space.calls.stop_at(None);
        // Whether a page is locked is asked for each one alone. If nobody can say it, that is told, and the others go on.
        let is_told = |round: &Round| round.waits.iter().any(|one| one.why.contains("killed"));
        assert!(killed.as_ref().map_or(true, is_told), "{call} {after}: {killed:?}");
        for (path, bytes) in everything(&world.root()) {
            let is_yes = path.ends_with("yes.md");
            let text = String::from_utf8(bytes).unwrap();
            assert!(is_yes || !text.contains("AGENT"), "killed at call {call}: {}", path.display());
        }
        world.round();
        world.assert_quiet();
        assert_eq!(both_sides(&world), expected, "killed at call {call}, after it: {after}");
    }
}

/// The same small numbers in the same order for the same seed.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % sides as u64) as usize
    }
}

/// One page, and what may stand in its files.
#[derive(Default)]
struct Told {
    at: String,
    /// The words of versions that counted for a file at some time.
    counted: BTreeSet<String>,
    /// Whether someone ever said yes.
    is_approved: bool,
    /// The words that a person typed on each computer, and did not take out again themselves.
    typed: [BTreeSet<String>; 2],
    /// All that was ever typed there.
    ever: [BTreeSet<String>; 2],
    /// What was typed there since the last yes. Nothing may take it out of the file.
    fresh: [BTreeSet<String>; 2],
}

const GAP: &str = "\n-\n-\n";

fn words(text: &str) -> BTreeSet<String> {
    text.split_whitespace().filter(|word| *word != "-").map(str::to_owned).collect()
}

fn words_of(version: &Record) -> BTreeSet<String> {
    match Artifact::read(&version.fact) {
        Some(Ok(Artifact { body: Body::Markdown(text), .. })) => words(&text),
        _ => BTreeSet::new(),
    }
}

/// The text with another word in one of its four places.
fn with_word(text: &str, place: usize, word: &str) -> (String, Option<String>) {
    let mut parts: Vec<&str> = text.split(GAP).collect();
    let Some(part) = parts.get_mut(place) else { return (text.to_owned(), None) };
    let old = std::mem::replace(part, word).to_owned();
    (parts.join(GAP), Some(old))
}

fn file_of(world: &World, name: &str) -> Option<String> {
    let end = format!("{name}.md");
    world.paths().into_iter().find(|path| path.rsplit('/').next() == Some(&*end))
}

/// Much of a folder went or changed within a day, so a person is asked, and until then nothing happens.
fn asks_about_many(round: &Round) -> bool {
    round.many_gone.is_some() || round.many_changed.is_some()
}

/// The words of pages that came in as a second one with the same name: a file was typed or written first where its page
/// had just left. Nobody ever says yes to them here, so all of them go into files.
fn words_of_doubles(world: &World, pages: &BTreeMap<&str, Told>) -> BTreeSet<String> {
    let changed = block_on(world.space.store.changed(CommitId(0), usize::MAX)).unwrap();
    let mut keys: Vec<Key> = changed.records.into_iter().map(|record| record.key).collect();
    keys.retain(|at| at.is_within(&key("wiki")) && pages.values().all(|told| told.at != at.as_str()));
    keys.iter().flat_map(|at| world.versions(at.as_str())).flat_map(|version| words_of(&version)).collect()
}

/// What must hold at every moment, also after a round that was killed.
fn holds(worlds: &[World; 2], pages: &mut BTreeMap<&str, Told>, what: &str) {
    let doubles = words_of_doubles(&worlds[0], pages);
    for (name, told) in pages {
        let versions = worlds[0].versions(&told.at);
        let in_page: BTreeSet<String> = versions.iter().flat_map(words_of).collect();
        told.counted.extend(doubles.iter().cloned());
        if !told.is_approved {
            // Until the first yes, everything in the space goes into the files.
            told.counted.extend(in_page.iter().cloned());
        }
        for (number, world) in worlds.iter().enumerate() {
            let there = file_of(world, name).map(|path| words(&world.file(&path))).unwrap_or_default();
            for word in &there {
                let is_fine = told.counted.contains(word) || told.ever[number].contains(word);
                assert!(is_fine, "{what}: {word} waits, and it is in {name} on computer {number}");
            }
            for word in &told.fresh[number] {
                assert!(
                    there.contains(word),
                    "{what}: {word} left {name} on computer {number} without a yes"
                );
            }
            let in_trash: BTreeSet<String> = world.trash().values().flat_map(|text| words(text)).collect();
            for word in &told.typed[number] {
                let is_kept = there.contains(word)
                    || in_page.contains(word)
                    || doubles.contains(word)
                    || in_trash.contains(word);
                assert!(is_kept, "{what}: {word}, typed in {name} on computer {number}, is lost");
            }
        }
    }
}

/// Scenario: folder-sync: The program is killed
/// Scenario: folder-sync: A second computer
#[test]
fn whatever_happens_nothing_typed_is_lost_and_nothing_waiting_comes_in() {
    for seed in 1..=20 {
        let dice = &mut Dice(0x9E37_79B9_7F4A_7C15_u64.wrapping_mul(seed));
        let one = World::new(&[]);
        let mut two = World::new(&[]);
        two.space.store = Arc::clone(&one.space.store);
        let worlds = [one, two];
        let mut pages: BTreeMap<&str, Told> = BTreeMap::new();
        for name in ["a", "b", "c"] {
            let at = format!("wiki/notes/{name}");
            let text = ["w0", "w1", "w2", "w3"].join(GAP);
            worlds[0].edit(&at, &text);
            pages.insert(name, Told { at, counted: words(&text), ..Told::default() });
        }
        let mut log = Vec::new();
        for turn in 0..60 {
            let name = ["a", "b", "c"][dice.roll(3)];
            let told = pages.get_mut(name).unwrap();
            let (space, number, place) = (&worlds[0], dice.roll(2), dice.roll(4));
            let world = &worlds[number];
            let newest = space.newest(&told.at);
            let some = 1 + dice.roll(newest as usize) as u64;
            let word = format!("s{seed}t{turn}");
            let does = dice.roll(20);
            log.push(format!("{does} {name} {number} {place} {some} {word}"));
            match does {
                0..=3 => {
                    let text = with_word(&space.page(&told.at).unwrap(), place, &word).0;
                    space.agent_edits(&told.at, &text);
                }
                4..=7 => {
                    if let Some(path) = file_of(world, name) {
                        let (text, old) = with_word(&world.file(&path), place, &word);
                        if let Some(old) = old {
                            told.typed[number].remove(&old);
                            told.fresh[number].remove(&old);
                            if told.is_approved {
                                told.fresh[number].insert(word.clone());
                            }
                            told.typed[number].insert(word.clone());
                            told.ever[number].insert(word);
                            world.save(&path, text);
                        }
                    }
                }
                8 | 9 => {
                    let which = if does == 8 { newest } else { some };
                    space.yes(&told.at, which);
                    told.is_approved = true;
                    told.fresh = Default::default();
                    told.counted.extend(words_of(&space.versions(&told.at)[which as usize - 1]));
                }
                10 => space.no(&told.at, some),
                11 => space.decide(Act::TakeBack, &told.at, some, binh()),
                12 if dice.roll(3) == 0 => {
                    if let Some(path) = file_of(world, name) {
                        // Whoever takes a file away takes their words back.
                        words(&world.file(&path)).iter().for_each(|word| _ = told.typed[number].remove(word));
                        told.fresh[number].clear();
                        world.delete(&path);
                    }
                }
                13 if dice.roll(3) == 0 => space.trash_page(&told.at),
                14 if dice.roll(3) == 0 => {
                    let to = if told.at.contains("/in/") {
                        format!("wiki/notes/{name}")
                    } else {
                        format!("wiki/notes/in/{name}")
                    };
                    space.go(&told.at, &to);
                    told.at = to;
                }
                _ => {
                    let stop = (dice.roll(3) == 0).then(|| (1 + dice.roll(14), dice.roll(2) == 0));
                    world.space.calls.stop_at(stop);
                    let round = world.try_round();
                    world.space.calls.stop_at(None);
                    assert!(round.is_ok() || stop.is_some(), "{seed}: {round:?}\n{log:#?}");
                }
            }
            holds(&worlds, &mut pages, &format!("seed {seed}, turn {turn}\n{log:#?}"));
        }
        // In the end each round has nothing to do any more.
        for _ in 0..4 {
            worlds.iter().for_each(|world| _ = world.round());
        }
        holds(&worlds, &mut pages, &format!("seed {seed}, the end"));
        for world in &worlds {
            let round = world.assert_quiet();
            // A page that is apart is said to a person, unless it has no file: none of its versions has a yes that
            // counts, or its file was deleted and nobody agreed to the trash.
            for (name, told) in pages.iter().filter(|(_, told)| round.apart.contains(&key(&told.at))) {
                let is_said = round.waits.iter().any(|one| one.key.as_ref() == Some(&key(&told.at)));
                let is_there = file_of(world, name).is_some();
                assert!(
                    is_said || !is_there || asks_about_many(&round),
                    "seed {seed}, {name}: {round:?}\n{log:#?}"
                );
            }
        }
        // A yes to what is newest brings all together that nobody is asked about.
        for told in pages.values_mut() {
            told.fresh = Default::default();
            worlds[0].yes(&told.at, worlds[0].newest(&told.at));
        }
        for _ in 0..2 {
            worlds.iter().for_each(|world| _ = world.round());
        }
        for (name, told) in &pages {
            for world in &worlds {
                let round = world.assert_quiet();
                // A round that was killed after it wrote a file for the first time did not write that down. If the page
                // moved before the next one, nobody can say whose the file is. So it stays, as a page of its own.
                let end = format!("/{name}.md");
                let is_double = world.paths().iter().filter(|path| path.ends_with(&end)).count() > 1;
                if is_double || round.apart.contains(&key(&told.at)) || asks_about_many(&round) {
                    continue;
                }
                let page = (!world.is_trashed(&told.at)).then(|| world.page(&told.at).unwrap());
                let file = file_of(world, name).map(|path| world.file(&path));
                assert_eq!(file, page, "seed {seed}, {name}: {round:?}\n{log:#?}");
            }
        }
    }
}
