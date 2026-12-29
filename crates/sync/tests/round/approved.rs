//! Which text of a page a file gets, once someone has said yes to one.

use super::*;

const AT: &str = "wiki/notes/price";
const FILE: &str = "notes/price.md";

impl World {
    /// Someone decides about a version of a page.
    pub fn decide(&self, act: Act, at: &str, version: u64, by: Author) {
        let of = Dependency::new(key(at), Version(version));
        let name = by.agent.clone().or(by.person.clone()).unwrap();
        let fact = if act == Act::TakeBack {
            Review::taken_back(name, &of, None)
        } else {
            let mut fact = Fact::new(Review::new(act, name).to_value(), Kind::Asserted, Status::Proposed);
            fact.rests_on = vec![of];
            fact
        };
        write_by(&self.space.store, Review::decision_key(&key(at)).as_str(), fact, by);
    }

    pub fn yes(&self, at: &str, version: u64) {
        self.decide(Act::Approve, at, version, binh());
    }

    pub fn no(&self, at: &str, version: u64) {
        self.decide(Act::Refuse, at, version, binh());
    }

    /// A mandate accepts a version of a page.
    pub fn accept(&self, at: &str, version: u64) {
        let ruling = Ruling {
            mandate: Dependency::new(key("mandates/prices"), Version(1)),
            given_by: "binh".into(),
            accepted: true,
            stopped: None,
            checks: Vec::new(),
            sample: false,
            again: None,
            around: Vec::new(),
            also: Vec::new(),
        };
        let fact = ruling.fact(Dependency::new(key(at), Version(version)));
        write_by(&self.space.store, Ruling::key(&key(at)).as_str(), fact, agent_alone());
    }

    /// Another agent, and not the one that keeps the folder, writes the next version.
    pub fn agent_edits(&self, at: &str, text: &str) {
        let old = self.versions(at).pop().unwrap().fact;
        let artifact =
            Artifact { body: Body::Markdown(text.into()), ..Artifact::read(&old).unwrap().unwrap() };
        write_by(&self.space.store, at, Fact { value: artifact.to_value(), ..old }, writer());
    }

    pub fn newest(&self, at: &str) -> u64 {
        self.versions(at).len() as u64
    }

    pub fn delete(&self, path: &str) {
        fs::remove_file(self.root().join(path)).unwrap();
    }

    pub fn has(&self, path: &str) -> bool {
        self.root().join(path).exists()
    }
}

pub fn writer() -> Author {
    Author { agent: Some("agents/market".into()), ..Author::default() }
}

/// A page of the space that says 91, which someone approved, and its file, which this program wrote.
fn at_91() -> World {
    let world = World::new(&[]);
    world.edit(AT, "91");
    world.yes(AT, 1);
    assert_eq!(world.round().written, [FILE]);
    assert_eq!(world.file(FILE), "91");
    world
}

/// The same, and an agent wants 61.
fn waits_61() -> World {
    let world = at_91();
    world.agent_edits(AT, "61");
    world
}

fn keys(at: &str) -> BTreeMap<String, Key> {
    BTreeMap::from([(FILE.to_owned(), key(at))])
}

/// Nothing in the folder changed, and the page has no new version.
fn is_kept_back(world: &World, text: &str) -> Round {
    let round = world.assert_quiet();
    assert_eq!(world.file(FILE), text);
    assert_eq!((&round.kept_back, &round.not_approved), (&keys(AT), &BTreeMap::new()), "{round:?}");
    assert_eq!((round.in_step, &round.apart, &round.waits), (0, &BTreeSet::new(), &vec![]), "{round:?}");
    round
}

/// The file has a text that nobody approved, and it stays.
fn is_not_approved(world: &World, text: &str) -> Round {
    let round = world.assert_quiet();
    assert_eq!(world.file(FILE), text);
    assert_eq!((&round.kept_back, &round.not_approved), (&BTreeMap::new(), &keys(AT)), "{round:?}");
    assert_eq!((round.in_step, &round.apart, &round.waits), (0, &BTreeSet::new(), &vec![]), "{round:?}");
    round
}

fn is_in_step(world: &World, text: &str) {
    let round = world.assert_quiet();
    assert_eq!(world.file(FILE), text);
    assert_eq!(
        (round.in_step, &round.kept_back, &round.not_approved),
        (1, &BTreeMap::new(), &BTreeMap::new())
    );
    assert_eq!((&round.apart, &round.waits), (&BTreeSet::new(), &vec![]), "{round:?}");
}

/// Scenario: folder-sync: An approved page changes
#[test]
fn an_approved_page_changes() {
    let world = at_91();
    is_in_step(&world, "91");
    world.agent_edits(AT, "61");
    is_kept_back(&world, "91");
    // Also if a person writes it in the app, and also if the record is lost.
    world.edit(AT, "62");
    is_kept_back(&world, "91");
    world.lose_the_index();
    is_kept_back(&world, "91");
}

/// Scenario: folder-sync: The yes comes
#[test]
fn the_yes_comes() {
    let world = waits_61();
    is_kept_back(&world, "91");
    world.yes(AT, 2);
    let round = world.round();
    assert_eq!((round.written, world.file(FILE).as_str()), (vec![FILE.to_owned()], "61"));
    is_in_step(&world, "61");
}

/// Scenario: folder-sync: The yes comes
/// The yes is for a version that is not the newest any more, and the file gets that one.
#[test]
fn the_yes_is_for_an_older_change() {
    let world = waits_61();
    world.agent_edits(AT, "51");
    world.yes(AT, 2);
    assert_eq!(world.round().written, [FILE]);
    is_kept_back(&world, "61");
}

/// Scenario: folder-sync: The answer is no
#[test]
fn the_answer_is_no() {
    let world = waits_61();
    is_kept_back(&world, "91");
    world.no(AT, 2);
    is_kept_back(&world, "91");
}

/// Scenario: folder-sync: A mandate accepts a change
#[test]
fn a_mandate_accepts_a_change() {
    let world = waits_61();
    is_kept_back(&world, "91");
    world.accept(AT, 2);
    assert_eq!(world.round().written, [FILE]);
    is_in_step(&world, "61");
    // Where only a mandate ever said yes, a change waits too.
    let world = World::new(&[]);
    world.edit(AT, "91");
    world.accept(AT, 1);
    world.round();
    world.agent_edits(AT, "61");
    is_kept_back(&world, "91");
}

/// Scenario: folder-sync: An older version gets the first yes
#[test]
fn an_older_version_gets_the_first_yes() {
    let world = World::new(&[]);
    for text in ["one", "two", "three"] {
        world.edit(AT, text);
        world.round();
    }
    is_in_step(&world, "three");
    world.yes(AT, 2);
    assert_eq!(world.round().written, [FILE]);
    is_kept_back(&world, "two");
}

/// Scenario: folder-sync: A yes is taken back
#[test]
fn a_yes_is_taken_back() {
    let world = waits_61();
    world.yes(AT, 2);
    world.round();
    world.decide(Act::TakeBack, AT, 2, binh());
    assert_eq!(world.round().written, [FILE]);
    is_kept_back(&world, "91");
    // The last one goes too. Now nothing says what is right, so the file stays, also if the page changes.
    world.decide(Act::TakeBack, AT, 1, binh());
    is_not_approved(&world, "91");
    world.agent_edits(AT, "51");
    is_not_approved(&world, "91");
    world.yes(AT, 3);
    assert_eq!(world.round().written, [FILE]);
    is_in_step(&world, "51");
}

/// Scenario: folder-sync: An approved page goes to the trash
#[test]
fn an_approved_page_goes_to_the_trash() {
    let world = at_91();
    world.trash_page(AT);
    is_kept_back(&world, "91");
    world.no(AT, 2);
    is_kept_back(&world, "91");
    world.yes(AT, 2);
    assert_eq!(world.round().files_away, [FILE]);
    assert_eq!((world.has(FILE), world.trash()[FILE].as_str()), (false, "91"));
    assert_eq!(world.assert_quiet().apart, BTreeSet::new());
    // If that yes is taken back, the file is there again, because this program took it away.
    world.decide(Act::TakeBack, AT, 2, binh());
    assert_eq!(world.round().written, [FILE]);
    is_kept_back(&world, "91");
}

/// Scenario: folder-sync: An approved page moves into the handbook
/// Agents work by what stands below `tips`, as by the handbook.
#[test]
fn an_approved_page_moves_to_where_agents_work_by_it() {
    let world = at_91();
    let to = "wiki/notes/tips/price";
    world.go(AT, to);
    let round = world.round();
    assert_eq!(round.files_moved, [(FILE.to_owned(), "notes/tips/price.md".to_owned())]);
    assert_eq!(world.file("notes/tips/price.md"), "91");
    world.agent_edits(to, "61");
    let round = world.assert_quiet();
    assert_eq!(world.file("notes/tips/price.md"), "91");
    assert_eq!(round.not_approved, BTreeMap::from([("notes/tips/price.md".into(), key(to))]));
    world.yes(to, 2);
    world.round();
    assert_eq!(world.file("notes/tips/price.md"), "61");
}

/// Scenario: folder-sync: An approved page moves into the handbook
/// A change that waits stays out also if the page moves while it waits.
#[test]
fn a_page_moves_while_a_change_waits() {
    let world = waits_61();
    world.go(AT, "wiki/notes/shop/price");
    assert_eq!(world.round().files_moved.len(), 1);
    let round = world.assert_quiet();
    assert_eq!(world.file("notes/shop/price.md"), "91");
    assert_eq!(round.kept_back.len(), 1, "{round:?}");
    world.yes("wiki/notes/shop/price", 2);
    world.round();
    assert_eq!(world.file("notes/shop/price.md"), "61");
}

/// Scenario: folder-sync: A forged yes
#[test]
fn an_agent_writes_a_yes() {
    let world = waits_61();
    for by in [writer(), agent_alone(), agent()] {
        world.decide(Act::Approve, AT, 2, by);
        is_kept_back(&world, "91");
    }
    // Nor does one that is about another page.
    let of = Dependency::new(key("wiki/notes/other"), Version(2));
    let mut fact = Fact::new(Review::new(Act::Approve, "binh").to_value(), Kind::Asserted, Status::Proposed);
    fact.rests_on = vec![of];
    write(&world.space.store, Review::decision_key(&key(AT)).as_str(), fact);
    is_kept_back(&world, "91");
}

/// Scenario: folder-sync: A second computer
#[test]
fn a_second_computer() {
    let one = at_91();
    let mut two = World::new(&[]);
    two.space.store = Arc::clone(&one.space.store);
    assert_eq!(two.round().written, [FILE]);
    one.save(FILE, "81");
    assert_eq!(one.round().sent, [FILE]);
    is_not_approved(&one, "81");
    is_kept_back(&two, "91");
    // A computer that comes only now gets the approved one too.
    let mut three = World::new(&[]);
    three.space.store = Arc::clone(&one.space.store);
    assert_eq!(three.round().written, [FILE]);
    is_kept_back(&three, "91");
    one.yes(AT, 2);
    for world in [&one, &two, &three] {
        world.round();
        is_in_step(world, "81");
    }
}

/// Scenario: folder-sync: A person changes the file of an approved page
#[test]
fn a_person_changes_the_file() {
    let world = at_91();
    world.save(FILE, "81");
    assert_eq!(world.round().sent, [FILE]);
    assert_eq!((world.newest(AT), world.page(AT).as_deref()), (2, Some("81")));
    is_not_approved(&world, "81");
}

/// Scenario: folder-sync: Their text gets a no
#[test]
fn their_text_gets_a_no() {
    let world = at_91();
    world.save(FILE, "81");
    world.round();
    world.no(AT, 2);
    is_not_approved(&world, "81");
    // Nor does an agent bring the old one in by writing it again.
    world.agent_edits(AT, "91");
    is_not_approved(&world, "81");
}

/// Scenario: folder-sync: A newer text is approved after theirs
#[test]
fn a_newer_text_is_approved_after_theirs() {
    for refused in [false, true] {
        let world = at_91();
        world.save(FILE, "81");
        world.round();
        if refused {
            world.no(AT, 2);
        }
        world.agent_edits(AT, "71");
        is_not_approved(&world, "81");
        world.yes(AT, 3);
        assert_eq!(world.round().written, [FILE]);
        is_in_step(&world, "71");
        let theirs = Artifact::read(&world.versions(AT)[1].fact).unwrap().unwrap();
        assert_eq!(theirs.body, Body::Markdown("81".into()));
    }
}

/// An approved page with five lines, and an agent wants another first one.
fn waits_first_line() -> World {
    let world = World::new(&[]);
    world.edit(AT, LINES);
    world.yes(AT, 1);
    world.round();
    world.agent_edits(AT, &LINES.replace("one", "AGENT"));
    world
}

/// Scenario: folder-sync: The file changes while another change waits
#[test]
fn the_file_changes_while_another_change_waits() {
    let world = waits_first_line();
    let typed = |text: &str| LINES.replace("four", text);
    world.save(FILE, typed("t"));
    let round = world.round();
    assert_eq!((&round.joined, &round.written, &round.waits), (&vec![FILE.to_owned()], &vec![], &vec![]));
    assert_eq!(world.page(AT), Some(typed("t").replace("one", "AGENT")));
    is_not_approved(&world, &typed("t"));
    // They go on in the same line, as an editor saves it.
    for (number, text) in ["ty", "typed", "typed here"].into_iter().enumerate() {
        world.save(FILE, typed(text));
        let round = world.round();
        assert_eq!((&round.waits, round.joined.len()), (&vec![], 1), "{round:?}");
        assert_eq!(world.newest(AT), 4 + number as u64);
        assert_eq!(world.page(AT), Some(typed(text).replace("one", "AGENT")));
        is_not_approved(&world, &typed(text));
    }
    // A yes to the change of the agent alone is older than theirs. One to both brings both.
    world.yes(AT, 2);
    is_not_approved(&world, &typed("typed here"));
    world.yes(AT, 6);
    assert_eq!(world.round().written, [FILE]);
    is_in_step(&world, &typed("typed here").replace("one", "AGENT"));
}

/// Scenario: folder-sync: The file changes where another change waits
#[test]
fn the_file_changes_where_another_change_waits() {
    let world = waits_first_line();
    let typed = LINES.replace("one", "MINE");
    world.save(FILE, &typed);
    for _ in 0..2 {
        let round = world.assert_quiet();
        assert!(why(&round, FILE).contains("both changed in the same place"), "{round:?}");
        assert_eq!(round.apart, BTreeSet::from([key(AT)]));
    }
    assert_eq!((world.newest(AT), world.file(FILE)), (2, typed));
}

/// Scenario: folder-sync: A person deletes the file
#[test]
fn a_person_deletes_the_file() {
    let world = at_91();
    world.delete(FILE);
    assert_eq!(world.round().pages_away, [FILE]);
    assert!(world.is_trashed(AT));
    let stays_away = |world: &World| {
        let round = world.assert_quiet();
        assert!(!world.has(FILE), "{round:?}");
    };
    stays_away(&world);
    world.no(AT, 2);
    stays_away(&world);
    // Also if somebody brings the page back, until someone says yes to that.
    world.edit(AT, "91");
    stays_away(&world);
    world.yes(AT, 3);
    assert_eq!(world.round().written, [FILE]);
    is_in_step(&world, "91");
}

/// A person takes the file away while a change of the page waits. Nobody can say what they meant by that.
#[test]
fn a_person_deletes_the_file_while_a_change_waits() {
    let world = waits_61();
    world.round();
    world.delete(FILE);
    let round = world.assert_quiet();
    assert!(why(&round, FILE).contains("one side is gone"), "{round:?}");
    assert!(!world.has(FILE) && !world.is_trashed(AT));
}

/// What a person typed goes up also if it is the approved text again: they take back what they had typed.
#[test]
fn a_person_goes_back_to_the_approved_text() {
    let world = at_91();
    world.save(FILE, "81");
    world.round();
    world.save(FILE, "91");
    assert_eq!(world.round().sent, [FILE]);
    assert_eq!((world.newest(AT), world.page(AT).as_deref()), (3, Some("91")));
    is_in_step(&world, "91");
}

/// Makes the record one of the older program, which wrote each new text into the file.
fn as_before(world: &World) {
    let path = world.index();
    let mut index: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    index["format"] = 1.into();
    for (path, known) in index["files"].as_object_mut().unwrap() {
        let known = known.as_object_mut().unwrap();
        known.remove("follows");
        if world.has(path) {
            fs::write(world.root().join(path), world.page(known["key"].as_str().unwrap()).unwrap()).unwrap();
        }
        let page = known["page"].clone();
        known.insert("both".into(), page);
    }
    fs::write(path, index.to_string()).unwrap();
}

/// Scenario: folder-sync: The program wrote a waiting text
#[test]
fn an_older_program_wrote_a_waiting_text() {
    for refused in [false, true] {
        let world = waits_61();
        if refused {
            world.no(AT, 2);
        }
        world.round();
        as_before(&world);
        assert_eq!(world.file(FILE), "61");
        assert_eq!(world.round().written, [FILE]);
        is_kept_back(&world, "91");
    }
}

/// Scenario: folder-sync: It is not known who wrote it
#[test]
fn an_older_program_does_not_say_who_wrote_it() {
    // The text came from this folder, from that of another computer, or as one that was joined with the change of an agent.
    let world = at_91();
    world.save(FILE, "81");
    world.round();
    as_before(&world);
    is_not_approved(&world, "81");
    let mut two = World::new(&[]);
    two.space.store = Arc::clone(&world.space.store);
    two.round();
    as_before(&two);
    is_not_approved(&two, "81");

    let world = waits_first_line();
    let typed = LINES.replace("four", "typed");
    world.save(FILE, &typed);
    world.round();
    as_before(&world);
    is_not_approved(&world, &typed.replace("one", "AGENT"));
}

/// Scenario: folder-sync: Many would get another text
#[test]
fn many_get_the_approved_text_only_after_a_yes() {
    let world = World::new(&[]);
    let at = |number: usize| format!("wiki/notes/{number}");
    for number in 0..40 {
        world.edit(&at(number), "approved");
        world.yes(&at(number), 1);
    }
    world.round();
    (0..30).for_each(|number| world.agent_edits(&at(number), "waits"));
    world.round();
    as_before(&world);
    let before = everything(&world.root());
    for _ in 0..2 {
        let round = world.assert_quiet();
        assert_eq!((round.many_changed, everything(&world.root()) == before), (Some(30), true));
        assert!(why(&round, "notes").contains("30 of 40 files would get another text"), "{round:?}");
        assert!(why(&round, "notes").contains("--changed 30"), "{round:?}");
        assert_eq!((round.apart.len(), round.kept_back.len()), (30, 0), "{round:?}");
    }
    let round = world.try_with(How { changed: Some(30), ..how() }).unwrap();
    assert_eq!((round.written.len(), round.kept_back.len(), round.in_step), (30, 30, 10));
    assert!(everything(&world.root()).values().all(|text| text != b"waits"));
}

/// Scenario: folder-sync: An older program meets the new record
/// The older program knows this number, and refuses a newer one. So does this one.
#[test]
fn an_older_program_meets_the_new_record() {
    let world = waits_61();
    world.round();
    let index = fs::read_to_string(world.index()).unwrap();
    assert!(index.starts_with(r#"{"format":2,"#), "{index}");
    fs::write(world.index(), index.replace(r#""format":2"#, r#""format":3"#)).unwrap();
    world.save(FILE, "typed");
    let before = (world.commits(), everything(&world.root()));
    let refused = world.try_round().unwrap_err().to_string();
    assert!(refused.contains("newer Factkeep made") && refused.contains("update this one"), "{refused}");
    assert_eq!((world.commits(), everything(&world.root())), before);
}

/// Many files are gone, and a person is asked first. Until then nobody says that these files have a text.
#[test]
fn files_that_are_gone_have_no_text() {
    let world = World::new(&[]);
    let at = |number: usize| format!("wiki/notes/{number}");
    for number in 0..40 {
        world.edit(&at(number), "approved");
        world.yes(&at(number), 1);
    }
    world.round();
    (0..5).for_each(|number| world.agent_edits(&at(number), "waits"));
    (0..35).for_each(|number| world.delete(&format!("notes/{number}.md")));
    let round = world.assert_quiet();
    assert_eq!((round.many_gone, round.apart.len()), (Some(30), 35), "{round:?}");
    assert_eq!((round.kept_back.len(), round.in_step), (0, 5), "{round:?}");
}

/// The program is stopped after it changed the file, and before it wrote down that it did.
fn stopped_after_the_file(world: &World) -> Round {
    let before = fs::read(world.index()).unwrap();
    let first = world.round();
    assert_eq!(first.written.len() + first.files_away.len(), 1, "{first:?}");
    fs::write(world.index(), before).unwrap();
    world.round()
}

/// Scenario: folder-sync: The program is killed
/// Scenario: folder-sync: A yes is taken back
#[test]
fn a_round_is_stopped_after_a_yes_was_taken_back() {
    let world = waits_61();
    world.yes(AT, 2);
    world.round();
    world.decide(Act::TakeBack, AT, 2, binh());
    let again = stopped_after_the_file(&world);
    assert_eq!((again.sent, world.newest(AT)), (vec![], 2));
    is_kept_back(&world, "91");
}

/// Scenario: folder-sync: The program is killed
/// Scenario: folder-sync: An older version gets the first yes
#[test]
fn a_round_is_stopped_after_the_first_yes_to_an_older_version() {
    let world = World::new(&[]);
    for text in ["51", "61", "71"] {
        world.edit(AT, text);
        world.round();
    }
    world.yes(AT, 2);
    let again = stopped_after_the_file(&world);
    assert_eq!((again.sent, world.newest(AT)), (vec![], 3));
    is_kept_back(&world, "61");
}

/// The older text is not mixed into the change of somebody else.
///
/// Scenario: folder-sync: The program is killed
#[test]
fn a_round_is_stopped_while_another_change_waits() {
    let world = World::new(&[]);
    for text in ["one\n\nx\n\ny", "two\n\nx\n\ny", "three\n\nx\n\ny"] {
        world.edit(AT, text);
        world.round();
    }
    world.yes(AT, 2);
    let before = fs::read(world.index()).unwrap();
    world.round();
    fs::write(world.index(), before).unwrap();
    world.agent_edits(AT, "three\n\nx\n\nz");
    let again = world.round();
    assert_eq!((again.joined, again.sent, world.newest(AT)), (vec![], vec![], 4));
    assert_eq!(world.page(AT).as_deref(), Some("three\n\nx\n\nz"));
    is_kept_back(&world, "two\n\nx\n\ny");
}

/// The page came back out of the trash with a yes, and that yes was taken back: the older one to the trash counts again.
///
/// Scenario: folder-sync: The program is killed
/// Scenario: folder-sync: An approved page goes to the trash
#[test]
fn a_round_is_stopped_after_the_file_went_to_an_older_trash() {
    let world = at_91();
    world.trash_page(AT);
    world.yes(AT, 2);
    world.round();
    world.edit(AT, "61");
    world.yes(AT, 3);
    world.round();
    world.decide(Act::TakeBack, AT, 3, binh());
    let again = stopped_after_the_file(&world);
    assert_eq!((again.pages_away, world.newest(AT)), (vec![], 3));
    assert!(!world.has(FILE) && !world.is_trashed(AT));
}

/// The answer changes again before the next round, so what the stopped one wrote is not even the text that counts any more.
///
/// Scenario: folder-sync: The program is killed
/// Scenario: folder-sync: A yes is taken back
#[test]
fn a_round_is_stopped_and_the_answer_changes_again() {
    let world = World::new(&[]);
    world.edit(AT, "51");
    world.edit(AT, "61");
    world.round();
    world.yes(AT, 1);
    // The second call asks for the pages that are written, if nothing else is new.
    let calls = {
        let other = World::new(&[]);
        other.edit(AT, "51");
        other.edit(AT, "61");
        other.round();
        other.yes(AT, 1);
        other.space.calls.stop_at(None);
        assert_eq!(other.round().written, [FILE]);
        other.space.calls.count()
    };
    world.stopped_before_the_record(calls).unwrap_err();
    assert_eq!(world.file(FILE), "51");
    world.decide(Act::TakeBack, AT, 1, binh());
    let round = world.round();
    assert_eq!((round.sent, world.newest(AT)), (vec![], 2));
    assert_eq!(world.file(FILE), "51");
}

/// A file that a stopped round had just made is known to be its own, so it follows its page to another place.
///
/// Scenario: folder-sync: The program is killed
#[test]
fn a_round_is_stopped_after_it_made_a_file_and_the_page_moves() {
    let world = World::new(&[]);
    world.edit(AT, "91");
    let calls = {
        let other = World::new(&[]);
        other.edit(AT, "91");
        other.space.calls.stop_at(None);
        assert_eq!(other.round().written, [FILE]);
        other.space.calls.count()
    };
    world.stopped_before_the_record(calls).unwrap_err();
    assert_eq!(world.file(FILE), "91");
    world.edit(AT, "71");
    world.go(AT, "wiki/notes/tips/price");
    let round = world.round();
    assert_eq!((round.sent, round.waits), (vec![], vec![]));
    assert_eq!(
        (world.paths(), &*world.file("notes/tips/price.md")),
        (vec!["notes/tips/price.md".into()], "71")
    );
}

/// It is said once, though a round looks twice.
#[test]
fn a_damaged_decision_is_said_once() {
    let world = waits_61();
    world.save("notes/other.md", "sent, so that the round looks again");
    *world.space.damaged.lock().unwrap() = Some(Review::decision_key(&key(AT)));
    let round = world.round();
    assert_eq!((round.waits.len(), &*world.file(FILE)), (1, "91"), "{round:?}");
    assert!(why(&round, FILE).contains("which version of its page is approved"), "{round:?}");
}

#[test]
fn a_look_says_what_would_be_kept_back() {
    let world = waits_61();
    let before = (world.commits(), everything(world.home.path()));
    let round = world.try_with(How { dry: true, ..how() }).unwrap();
    assert_eq!((round.kept_back, round.written), (keys(AT), vec![]));
    assert_eq!((world.commits(), everything(world.home.path())), before);
}
