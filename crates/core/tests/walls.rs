//! The walls against a slow world, which keeps a picture of each commit and looks through all of them.
#![allow(clippy::unwrap_used, clippy::expect_used, reason = "a failure should stop the test")]

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::tree::{Asked, Tree};
use factkeep_contract::{Access, Author, Change, CommitId, FactId, Key, Level, Timestamp, WrongAccess};
use factkeep_core::{Readers, Rights, Wall, Walls};

fn key(text: &str) -> Key {
    Key::parse(text).unwrap()
}

/// A workspace that is built commit by commit, with the picture of each one.
#[derive(Default)]
struct World {
    tree: Tree,
    rights: Rights,
    last: u64,
    /// Where each item stood after each commit, as the item above it and its name.
    places: Vec<BTreeMap<FactId, (Option<FactId>, String)>>,
    /// What was said about access up to each commit, and in which one.
    said: Vec<BTreeMap<FactId, (usize, Access)>>,
}

impl World {
    fn new() -> Self {
        let mut world =
            Self { places: vec![BTreeMap::new()], said: vec![BTreeMap::new()], ..Self::default() };
        world.rights.keep(key("agents/writer"), key("people/ana"));
        world
    }

    fn walls(&self) -> Walls<'_> {
        Walls::new(&self.tree, &self.rights)
    }

    fn next(&mut self) -> CommitId {
        self.last += 1;
        self.places.push(self.places.last().unwrap().clone());
        self.said.push(self.said.last().unwrap().clone());
        CommitId(self.last)
    }

    /// Says whether it was done.
    fn change(&mut self, changes: &[Change], writes: &[&str]) -> bool {
        let time = Timestamp::from_millis(1_798_000_000_000 + i64::try_from(self.last).unwrap()).unwrap();
        let writes: Vec<(Key, bool)> = writes.iter().map(|at| (key(at), true)).collect();
        let asked = Asked { changes, writes: &writes, still: &[] };
        let Ok(planned) = self.tree.plan(&asked, CommitId(self.last + 1), time, &Author::default()) else {
            return false;
        };
        self.next();
        for entry in &planned.entries {
            let place = (entry.now.parent.clone(), entry.now.name.as_str().to_owned());
            self.places.last_mut().unwrap().insert(entry.item.clone(), place);
        }
        self.tree.take(&planned.entries).unwrap();
        true
    }

    fn write(&mut self, at: &str) -> FactId {
        assert!(self.change(&[], &[at]), "{at}");
        self.id(at)
    }

    fn go(&mut self, from: &str, to: &str) {
        assert!(self.change(&[Change::Move { from: key(from), to: key(to) }], &[]), "{from} to {to}");
    }

    fn id(&self, at: &str) -> FactId {
        self.tree.now().standing(&key(at)).expect(at)
    }

    fn say(&mut self, item: &FactId, access: Access) {
        let commit = self.next();
        self.rights.add(commit, item.clone(), Ok(access.clone()));
        let last = self.said.len() - 1;
        self.said[last].insert(item.clone(), (last, access));
    }

    fn close(&mut self, at: &str, members: &[&str]) -> FactId {
        let item = self.id(at);
        let members = members.iter().map(|name| (key(name), Level::Work));
        self.say(&item, Access { members: members.collect(), shared: Vec::new() });
        item
    }

    fn share(&mut self, at: &str, with: &[&FactId]) {
        let item = self.id(at);
        self.say(
            &item,
            Access { shared: with.iter().map(|one| (*one).clone()).collect(), ..Access::default() },
        );
    }

    // The slow rule, in words: the names from the top, and each picture by itself.

    fn above(&self, item: &FactId, commit: usize) -> Vec<(FactId, String)> {
        let mut line = Vec::new();
        let mut next = Some(item.clone());
        while let Some(item) = next {
            let (parent, name) = self.places[commit][&item].clone();
            line.push((item, name));
            next = parent;
        }
        line
    }

    fn wall(&self, item: &FactId, commit: usize) -> Wall {
        let line = self.above(item, commit);
        let address: Vec<&str> = line.iter().rev().map(|(_, name)| name.as_str()).collect();
        if let [of @ ("people" | "agents"), name, "desk", ..] = address[..] {
            return Wall::Desk(key(&format!("{of}/{name}")));
        }
        let closed =
            |item: &FactId| self.said[commit].get(item).is_some_and(|(_, access)| !access.members.is_empty());
        line.into_iter().map(|(item, _)| item).find(closed).map_or(Wall::Open, Wall::Space)
    }

    fn only(&self, wall: &Wall, item: &FactId, since: usize) -> bool {
        let there = |commit: &usize| self.places[*commit].contains_key(item);
        (since..self.places.len()).filter(there).all(|commit| self.wall(item, commit) == *wall)
    }

    fn members(&self, space: &FactId) -> BTreeSet<Key> {
        let said = self.said.last().unwrap().get(space);
        said.map(|(_, access)| access.members.keys().cloned().collect()).unwrap_or_default()
    }

    fn readers(&self, item: &FactId) -> Readers {
        let now = self.places.len() - 1;
        let wall = self.wall(item, now);
        let space = match &wall {
            Wall::Open => return Readers::All,
            Wall::Desk(owner) if owner.as_str() == "agents/writer" => {
                return Readers::Only([owner.clone(), key("people/ana")].into());
            }
            Wall::Desk(owner) => return Readers::Only([owner.clone()].into()),
            Wall::Space(space) => space,
        };
        let mut all = self.members(space);
        for (above, _) in self.above(item, now) {
            if let Some((since, access)) = self.said[now].get(&above)
                && self.only(&wall, &above, *since)
            {
                all.extend(access.shared.iter().flat_map(|other| self.members(other)));
            }
        }
        Readers::Only(all)
    }
}

fn names(names: &[&str]) -> Readers {
    Readers::Only(names.iter().map(|name| key(name)).collect())
}

/// Numbers that look random and are the same in each run.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, below: usize) -> usize {
        self.0 = self.0.wrapping_mul(0x5851_F42D_4C95_7F2D).wrapping_add(0x1405_7B7E_F767_814F);
        usize::try_from(self.0 >> 33).unwrap() % below
    }

    fn pick<'a>(&mut self, of: &[&'a str]) -> &'a str {
        of[self.roll(of.len())]
    }

    fn address(&mut self) -> String {
        let top =
            ["teas", "buyers", "offers", "people/ana", "people/ben", "agents/writer", "people/ana/desk"];
        let mut address = self.pick(&top).to_owned();
        for _ in 0..self.roll(3) {
            address = format!("{address}/{}", self.pick(&["desk", "a", "b", "c"]));
        }
        address
    }
}

const WHO: [&str; 4] = ["people/ana", "people/ben", "people/cleo", "agents/writer"];

/// Scenario: access: A member works in one space only
/// Scenario: access: A page is shared
/// Scenario: access: A shared page moves away
/// Scenario: access: A page would go to other people
#[test]
fn random_worlds_have_the_walls_of_the_slow_rule() {
    let (mut closed, mut shared, mut over, mut kept, mut broken) = (0, 0, 0, 0, 0);
    for seed in 0..250 {
        let mut dice = Dice(seed);
        let mut world = World::new();
        for step in 0..45 {
            let (one, other) = (dice.address(), dice.address());
            let ids: Vec<FactId> = world.places.last().unwrap().keys().cloned().collect();
            match dice.roll(14) {
                0..=3 => {
                    let at = world.walls().at(&key(&one));
                    if world.change(&[], &[&one]) {
                        assert_eq!(world.walls().around(&world.id(&one)), at, "{seed} {step} {one}");
                    }
                }
                4..=7 => {
                    let item = world.tree.now().standing(&key(&one));
                    let told = item.map(|item| (world.walls().moved(&item, &key(&other)), item));
                    if world.change(&[Change::Move { from: key(&one), to: key(&other) }], &[]) {
                        let (told, item) = told.unwrap();
                        assert_eq!(told.to, world.walls().around(&item), "{seed} {step} {one} to {other}");
                        assert_eq!(told.after, world.readers(&item), "{seed} {step} {one} to {other}");
                        over += usize::from(told.is_over_an_edge());
                    }
                }
                8 => drop(world.change(&[Change::Trash { at: key(&one) }], &[])),
                9 if !ids.is_empty() => {
                    let back = Change::BringBack { item: ids[dice.roll(ids.len())].clone(), to: None };
                    world.change(&[back], &[]);
                }
                10 if !ids.is_empty() => {
                    let tops: Vec<_> =
                        ids.iter().filter(|id| world.above(id, world.places.len() - 1).len() == 1).collect();
                    let item = tops[dice.roll(tops.len())].clone();
                    let members = WHO.iter().filter(|_| dice.roll(2) == 0).map(|who| (key(who), Level::Work));
                    let members = members.collect();
                    world.say(&item, Access { members, shared: Vec::new() });
                }
                _ => {
                    // With one of the spaces, a page that lies in another one.
                    let now = world.places.len() - 1;
                    let spaces: Vec<_> = ids.iter().filter(|id| !world.members(id).is_empty()).collect();
                    let inside: Vec<_> = ids
                        .iter()
                        .filter(|id| {
                            matches!(world.wall(id, now), Wall::Space(_)) && world.members(id).is_empty()
                        })
                        .collect();
                    if !inside.is_empty() {
                        let with = vec![spaces[dice.roll(spaces.len())].clone()];
                        let item = inside[dice.roll(inside.len())].clone();
                        world.say(&item, Access { shared: with, ..Access::default() });
                    }
                }
            }
        }
        let walls = world.walls();
        let now = world.places.len() - 1;
        let ids: Vec<&FactId> = world.places[now].keys().collect();
        let home = ids.get(dice.roll(ids.len().max(1))).map_or(Readers::All, |id| world.readers(id));
        for id in &ids {
            let (wall, readers) = (world.wall(id, now), world.readers(id));
            assert_eq!(
                (walls.around(id), walls.readers(id)),
                (wall.clone(), readers.clone()),
                "{seed} {id:?}"
            );
            closed += usize::from(wall != Wall::Open);
            shared += usize::from(
                matches!(&wall, Wall::Space(space) if readers != Readers::Only(world.members(space))),
            );
            for who in WHO {
                let sight = walls.sight(&key(who));
                assert_eq!(sight.sees(id), readers.has(&key(who)), "{seed} {who} {id:?}");
                let narrow = readers.has(&key(who)) && (wall == Wall::Open || readers.hold(&home));
                let is_somebody = home != Readers::Only(BTreeSet::new());
                assert_eq!(
                    sight.only_for(&home).sees(id),
                    narrow && (is_somebody || wall == Wall::Open),
                    "{seed} {who} {id:?} for {home:?}"
                );
            }
            for since in 0..=now {
                let only = world.only(&wall, id, since);
                assert_eq!(
                    walls.only(&wall, id, CommitId(since as u64)),
                    only,
                    "{seed} {id:?} since {since}"
                );
                if only { kept += 1 } else { broken += 1 }
            }
        }
    }
    let enough = [closed, shared, over, kept, broken].map(|count| count > 200);
    assert_eq!(enough, [true; 5], "{closed} {shared} {over} {kept} {broken}");
}

/// Scenario: access: Nothing has members yet
/// Scenario: access: The role in the company does not open a space
/// Scenario: access: Someone looks for the desk of a colleague
#[test]
fn a_page_is_open_until_it_has_members() {
    let mut world = World::new();
    let green = world.write("teas/green");
    let desk = world.write("people/ana/desk/draft");
    let notes = world.write("agents/writer/desk/notes");
    let own = world.write("agents/writer/handbook");
    let sees = |world: &World, who: &str, item: &FactId| world.walls().sight(&key(who)).sees(item);
    assert!(WHO.iter().all(|who| sees(&world, who, &green) && sees(&world, who, &own)));
    assert_eq!(WHO.map(|who| sees(&world, who, &desk)), [true, false, false, false]);
    assert_eq!(WHO.map(|who| sees(&world, who, &notes)), [true, false, false, true]);
    world.close("teas", &["people/ben"]);
    assert_eq!(WHO.map(|who| sees(&world, who, &green)), [false, true, false, false]);
    world.close("teas", &[]);
    assert!(WHO.iter().all(|who| sees(&world, who, &green)), "it was opened again");
    assert!(!world.walls().nothing().sees(&green), "who waits for a person sees nothing");
}

/// Scenario: access: Someone guesses
#[test]
fn closed_and_never_there_are_both_nothing() {
    let mut world = World::new();
    let plans = world.write("buyers/plans");
    let list = world.write("teas/list");
    world.write("teas/old");
    let buyers = world.close("buyers", &["people/ben"]);
    world.go("teas/old", "teas/new");
    let walls = world.walls();
    let behind = |wall: &Wall, at: &str| walls.behind(wall, &key(at));
    for at in ["buyers/plans", "buyers/none", "none/plans", "teas/none", "teas/old", "people/ana/desk/none"] {
        assert_eq!(behind(&Wall::Open, at), None, "{at}");
    }
    assert_eq!(behind(&Wall::Open, "teas/list"), Some(list));
    assert_eq!(behind(&Wall::Space(buyers.clone()), "buyers/plans"), Some(plans));
    assert_eq!(behind(&Wall::Space(buyers.clone()), "teas/list"), None);
    // The wall of an address is known before anything stands there.
    let at = |at: &str| walls.at(&key(at));
    assert_eq!((at("buyers/none/x"), at("none/x")), (Wall::Space(buyers), Wall::Open));
    assert_eq!(at("people/cleo/desk/x"), Wall::Desk(key("people/cleo")));
    let none = FactId::begun(CommitId(99), Timestamp::from_millis(0).unwrap(), &key("none"));
    assert!(!walls.sight(&key("people/ben")).sees(&none));
    assert_eq!((walls.around(&none), walls.readers(&none)), (Wall::Open, names(&[])));
}

/// What a mandate asks: a yes covers only what was behind its wall all the time.
///
/// Scenario: access: A page would go to other people
#[test]
fn a_wall_that_stood_there_for_a_moment_is_not_forgotten() {
    let mut world = World::new();
    let green = world.write("teas/green");
    let plans = world.write("buyers/plans");
    let old = world.write("archive/old");
    world.close("buyers", &["people/ben"]);
    let yes = CommitId(world.last);
    let only = |world: &World, item: &FactId| world.walls().only(&Wall::Open, item, yes);
    let made = world.write("teas/new/page");
    assert!(only(&world, &green) && only(&world, &made) && only(&world, &old) && !only(&world, &plans));

    world.close("teas", &["people/ana"]);
    world.close("teas", &[]);
    assert_eq!(world.walls().around(&green), Wall::Open);
    assert!(!only(&world, &green) && !only(&world, &made), "it was closed and opened between two changes");
    assert!(world.walls().only(&Wall::Open, &green, CommitId(world.last)), "a new yes counts from now on");

    world.go("archive/old", "buyers/old");
    world.go("buyers/old", "drinks/old");
    world.go("drinks/old", "archive/old");
    assert!(!only(&world, &old), "it was in a closed space, and is where it was again");
    world.go("buyers/plans", "archive/plans");
    assert!(!only(&world, &plans), "it came out of a closed space");
    let below = world.write("archive/plans/later");
    assert!(only(&world, &below), "it was made in the open, after the yes");
}

/// Scenario: access: A shared page moves away
#[test]
fn sharing_ends_with_the_space_and_does_not_come_back() {
    let mut world = World::new();
    let prices = world.write("buyers/prices/may");
    let plans = world.write("buyers/plans");
    world.write("teas/green");
    world.write("offers/spring");
    let teas = world.close("teas", &["people/ana"]);
    world.close("buyers", &["people/ben"]);
    world.close("offers", &["people/cleo"]);
    world.share("buyers/prices", &[&teas]);
    assert_eq!(world.walls().readers(&prices), names(&["people/ana", "people/ben"]));
    assert_eq!(world.walls().readers(&plans), names(&["people/ben"]));
    // From below the shared page to beside it: the same wall, and fewer readers.
    let moved = world.walls().moved(&prices, &key("buyers/may"));
    assert!(!moved.is_over_an_edge());
    assert_eq!((moved.before, moved.after), (names(&["people/ana", "people/ben"]), names(&["people/ben"])));

    let folder = world.id("buyers/prices");
    let moved = world.walls().moved(&folder, &key("offers/prices"));
    assert!(moved.is_over_an_edge());
    assert_eq!(moved.after, names(&["people/cleo"]));
    world.go("buyers/prices", "offers/prices");
    assert_eq!(world.walls().readers(&prices), names(&["people/cleo"]));
    world.go("offers/prices", "buyers/prices");
    assert_eq!(world.walls().readers(&prices), names(&["people/ben"]), "nobody shared it again");
}

/// Scenario: access: Someone asks an agent that sees more
/// Scenario: access: A result goes to another space
#[test]
fn work_shows_only_what_every_reader_of_its_home_can_read() {
    let mut world = World::new();
    let green = world.write("teas/green");
    let plans = world.write("buyers/plans");
    let open = world.write("notes/open");
    let desk = world.write("agents/writer/desk/notes");
    world.close("teas", &["people/ana", "people/ben", "agents/writer"]);
    world.close("buyers", &["people/ben", "agents/writer"]);
    let walls = world.walls();
    let sight = walls.sight(&key("agents/writer"));
    let all = [&open, &green, &plans, &desk];
    assert_eq!(all.map(|item| sight.sees(item)), [true; 4]);
    let shown = |homes: &[&FactId]| {
        let narrow = homes.iter().fold(sight.clone(), |sight, home| sight.only_for(&walls.readers(home)));
        all.map(|item| narrow.sees(item))
    };
    assert_eq!(shown(&[&open]), [true, false, false, false]);
    assert_eq!(shown(&[&plans]), [true, true, true, false]);
    assert_eq!(shown(&[&green]), [true, true, false, false]);
    assert_eq!(shown(&[&plans, &green]), [true, true, false, false]);
    // Ana and the agent read what lies on the desk, and both are members of `teas`.
    assert_eq!(shown(&[&desk]), [true, true, false, true]);
    // It never gives anything.
    let ana = walls.sight(&key("people/ana")).only_for(&walls.readers(&plans));
    assert!(!ana.sees(&plans));
}

/// A fact that nobody can read closes, and never opens.
#[test]
fn a_damaged_fact_closes_the_page() {
    let mut world = World::new();
    let green = world.write("teas/green");
    let teas = world.id("teas");
    world.rights.add(CommitId(9), teas.clone(), Err(WrongAccess::Alone));
    assert_eq!(
        (world.walls().around(&green), world.walls().readers(&green)),
        (Wall::Space(teas), names(&[]))
    );
    assert!(WHO.iter().all(|who| !world.walls().sight(&key(who)).sees(&green)));
    // Work for a page that nobody reads now shows only what is open, for nobody knows who will read it.
    let plans = world.write("buyers/plans");
    let open = world.write("notes/open");
    world.close("buyers", &["people/ben"]);
    let walls = world.walls();
    let sight = walls.sight(&key("people/ben"));
    assert!(sight.sees(&plans));
    let narrow = sight.only_for(&walls.readers(&green));
    assert!(!narrow.sees(&plans) && narrow.sees(&open));
}

/// Run it with `cargo test --release -p factkeep-core --test walls -- --ignored --nocapture`.
#[test]
#[ignore = "a measurement, not a check"]
fn how_long_it_takes() {
    let mut world = World::new();
    let mut pages: Vec<String> =
        (0..50_000).map(|n| format!("space-{}/f{}/page-{n}", n % 60, n % 700)).collect();
    pages.extend((0..100).map(|n| format!("agents/a{n}/desk/notes")));
    let writes: Vec<&str> = pages.iter().map(String::as_str).collect();
    assert!(world.change(&[], &writes));
    for space in 0..40 {
        world.close(&format!("space-{space}"), &["people/ana", "people/ben"]);
    }
    let with = world.id("space-1");
    for page in 0..100 {
        world.share(&format!("space-0/f{}/page-{}", page * 60 % 700, page * 60), &[&with]);
    }
    let ids: Vec<FactId> = pages.iter().map(|page| world.id(page)).collect();
    let time = |what: &str, times: u32, run: &mut dyn FnMut()| {
        let start = std::time::Instant::now();
        (0..times).for_each(|_| run());
        println!("{what}: {:?}", start.elapsed() / times);
    };
    let (walls, ana) = (world.walls(), key("people/ana"));
    time("a sight", 1_000, &mut || drop(walls.sight(&ana)));
    let sight = walls.sight(&ana);
    time("a narrower one", 1_000, &mut || drop(sight.clone().only_for(&walls.readers(&ids[3]))));
    time("all 50,100 pages", 20, &mut || {
        assert!(ids.iter().filter(|id| sight.sees(id)).count() > 50_000 - 1)
    });
    time("only this wall since the start, 50,100 pages", 5, &mut || {
        assert!(ids.iter().filter(|id| walls.only(&Wall::Open, id, CommitId(1))).count() > 10_000);
    });
}
