//! A space as files, there and back, over a store.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use std::collections::BTreeMap;

use common::{World, block_on, key};
use factkeep_app::{HandedProblem, SpaceCheck, SpaceNow, SpaceProblem, SpaceText, both_sides, space_file};
use factkeep_contract::{
    Body, Collection, Expected, Fact, HandIn, HandedKind, HandedNow, HandedPart, KeptView, Key, Kind, Status,
    Version, ViewNames, Write,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn page(title: &str, text: &str) -> Value {
    json!({"value": {"_artifact": {"title": title, "body": {"markdown": text}}}, "kind": "derived"})
}

fn beside(properties: &Value) -> Value {
    let body = json!({"json": {"format": 4, "properties": properties, "kind": {"works": ["agents/penna"], "does": [
        {"id": "s-1", "words": "Look after what is quiet", "on": true, "rule": {
            "when": {"quiet": {"days": 30}},
            "then": {"tell": {"words": "Nobody looked", "for": {"is": "people/ana"}}}}}]}}});
    json!({"value": {"_artifact": {"title": "Views", "body": body}}, "kind": "derived"})
}

fn stock(limit: u64) -> Value {
    json!([
        {"id": "p-1", "name": "Stock", "field": "stock", "type": "number", "unit": "g", "max": limit},
        {"id": "p-2", "name": "Color", "field": "color", "type": "words"},
        {"id": "p-3", "name": "Place", "field": "place", "type": "words"},
        {"id": "p-4", "name": "Weight", "field": "weight", "type": "number", "unit": "g",
         "from": {"kind": {"key": "types/batch"}, "through": "b-1", "how": "sum", "field": "b-2"}}
    ])
}

/// Varieties, and batches that lead to them.
fn nursery() -> World {
    let world = World::new();
    world.add(
        "types/variety",
        page("Variety", "---\nicon: 🌱\n---\nWhat we grow. ![A leaf](/files/leaf.png)\n"),
    );
    world.add("types/variety/begins", page("Variety", "## How it grows\n\n- [ ] Sown\n"));
    world.add("types/batch", page("Batch", ""));
    let batch = json!([
        {"id": "b-1", "name": "Variety", "field": "variety", "type": "page", "to": {"key": "types/variety"}},
        {"id": "b-2", "name": "Kept", "field": "kept", "type": "number", "unit": "g"}
    ]);
    world.add("types/batch/collection.views", beside(&batch));
    world.add("types/variety/collection.views", beside(&stock(100)));
    world.add("varieties/moss-rose", page("Moss rose", "---\nstock: 40\n---\n"));
    world
}

fn now(world: &World) -> SpaceNow {
    block_on(SpaceNow::read(world.store(), |_| false)).unwrap()
}

fn got(world: &World) -> SpaceText {
    let mut files = now(world).files(&SpaceText::new());
    files.extend([space_file("moss-nursery")]);
    files
}

fn edit(files: &mut SpaceText, path: &str, from: &str, to: &str) {
    let text = files.get_mut(path).unwrap();
    assert_eq!(text.matches(from).count(), 1, "{from} in\n{text}");
    *text = text.replace(from, to);
}

fn says(check: &SpaceCheck) -> Vec<&str> {
    assert_eq!(check.wrong, []);
    check.differs.iter().map(|one| one.says.as_str()).collect()
}

const KIND: &str = "types/variety/kind.toml";

/// Scenario: space-code: There and back
#[test]
fn a_space_that_nobody_changed_is_no_change() {
    let world = nursery();
    let files = got(&world);
    let paths: Vec<&str> = files.keys().map(String::as_str).collect();
    assert_eq!(
        paths,
        [
            "space.toml",
            "types/batch/README.md",
            "types/batch/kind.toml",
            "types/batch/rules.toml",
            "types/variety/README.md",
            "types/variety/begins.md",
            "types/variety/kind.toml",
            "types/variety/rules.toml",
        ]
    );
    assert_eq!(files["types/variety/begins.md"], "## How it grows\n\n- [ ] Sown\n");
    // A file on the page is named there, and its bytes are not here.
    assert!(files["types/variety/README.md"].contains("](/files/leaf.png)"));
    let before = world.everything();
    let check = now(&world).check(&files, &files);
    assert_eq!(says(&check), [""; 0]);
    assert!(check.joined.left.is_empty() && check.joined.came.is_empty(), "{:?}", check.joined);
    assert_eq!(world.everything(), before);
}

/// Scenario: space-code: Changed in the app
#[test]
fn a_new_name_comes_and_the_comments_stay() {
    let world = nursery();
    let files = got(&world);
    let mut here = files.clone();
    edit(&mut here, KIND, "name = \"Color\"", "# As the buyers say it.\nname = \"Color\"");
    let mut renamed = stock(100);
    renamed[0]["name"] = json!("Seeds");
    world.set("types/variety/collection.views", 1, beside(&renamed));
    let joined = now(&world).joined(&files, &here);
    assert_eq!((joined.came, joined.both), (vec![KIND.to_owned()], SpaceText::new()));
    let text = &joined.files[KIND];
    assert!(text.contains("name = \"Seeds\"") && text.contains("# As the buyers say it."), "{text}");
    // It is got again, and then nothing is left to say.
    let again = now(&world).files(&joined.files);
    assert_eq!(again[KIND], *text);
    assert_eq!(says(&now(&world).check(&again, &joined.files)), [""; 0]);
}

/// Scenario: space-code: Different lines
#[test]
fn two_sides_change_different_lines() {
    let world = nursery();
    let files = got(&world);
    let mut here = files.clone();
    edit(
        &mut here,
        KIND,
        "field = \"place\"\ntype = \"words\"",
        "field = \"place\"\ntype = \"words\"\nneeded = true",
    );
    world.set("types/variety/collection.views", 1, beside(&stock(90)));
    let check = now(&world).check(&files, &here);
    assert_eq!(says(&check), ["Variety, Place: every page needs it."]);
    assert!(check.joined.files[KIND].contains("max = 90"));
}

/// Scenario: space-code: Both changed the same line
#[test]
fn two_sides_change_the_same_line() {
    let world = nursery();
    let files = got(&world);
    let mut here = files.clone();
    edit(&mut here, KIND, "max = 100", "max = 80");
    world.set("types/variety/collection.views", 1, beside(&stock(90)));
    let check = now(&world).check(&files, &here);
    assert_eq!(check.wrong.len(), 1);
    assert_eq!(check.wrong[0].file, KIND);
    assert!(check.joined.files[KIND].contains("max = 80") && check.joined.both[KIND].contains("max = 90"));
    assert_eq!(check.differs, []);
    // Both stand in the file after it was got again, and nobody can hand it in like this.
    let both = both_sides(&check.joined.files[KIND], &check.joined.both[KIND]);
    assert!(
        both.contains("<<<<<<< in this folder\nmax = 80\n=======\nmax = 90\n>>>>>>> in the space\n"),
        "{both}"
    );
    let line = both.lines().position(|line| line.starts_with("<<<")).unwrap() + 1;
    here.insert(KIND.into(), both);
    let check = now(&world).check(&got(&world), &here);
    assert_eq!(check.wrong.len(), 1);
    assert_eq!((check.wrong[0].file.as_str(), check.wrong[0].line), (KIND, Some(line)));
}

/// Scenario: space-code: A folder is gone
#[test]
fn what_is_missing_stays() {
    let world = nursery();
    let files = got(&world);
    let mut here = files.clone();
    here.retain(|path, _| !path.starts_with("types/batch/") && path != "types/variety/rules.toml");
    let check = now(&world).check(&files, &here);
    assert_eq!(says(&check), [""; 0]);
    assert_eq!(check.joined.left.len(), 4, "{:?}", check.joined.left);
    // Whoever takes the lines out means it.
    let mut here = files.clone();
    here.insert("types/variety/rules.toml".into(), String::new());
    let check = now(&world).check(&files, &here);
    assert_eq!(check.differs.len(), 1, "{:?}", check.differs);
    assert!(check.differs[0].look && check.differs[0].says.contains("goes"));
}

/// Scenario: space-code: A kind in the trash
#[test]
fn a_kind_in_the_trash_stays_there() {
    let world = nursery();
    let files = got(&world);
    let mut thrown = page("Variety", "What we grow.\n");
    thrown["value"]["_artifact"]["trashed"] = json!(true);
    world.set("types/variety", 1, thrown);
    let here = files.clone();
    // Nobody touched it here, so it is nobody's wish.
    let check = now(&world).check(&files, &here);
    assert!(check.wrong.is_empty() && !check.joined.files.contains_key(KIND), "{check:?}");
    let mut here = here;
    edit(&mut here, KIND, "max = 100", "max = 80");
    let check = now(&world).check(&files, &here);
    assert!(check.wrong.iter().all(|one| one.file == KIND) && !check.wrong.is_empty(), "{:?}", check.wrong);
    assert!(check.wrong.iter().any(|one| one.why.contains("trash") && one.why.contains("bring it back")));
}

#[test]
fn a_new_kind_and_its_texts_are_told() {
    let world = nursery();
    let files = got(&world);
    let mut here = files.clone();
    let order =
        "title = \"Order\"\n\n[[property]]\nname = \"Variety\"\ntype = \"page\"\nto = \"types/variety\"\n";
    here.insert("types/order/kind.toml".into(), order.into());
    here.insert("types/order/README.md".into(), "What we ordered.\n".into());
    here.insert("types/order/begins.md".into(), "## What we need\n".into());
    let check = now(&world).check(&files, &here);
    assert_eq!(
        says(&check),
        [
            "A new kind: Order, with Variety.",
            "The text of Order is new.",
            "The text that a new Order begins with is new.",
        ]
    );
    assert!(check.differs.iter().all(|one| one.key == key("types/order")));
}

/// Scenario: space-code: A key in a script
#[test]
fn a_wrong_file_is_named() {
    let world = nursery();
    let files = got(&world);
    let secret = format!("sk-{}", "a1b2c3d4".repeat(5));
    let cases = [
        ("types/variety/README.md", format!("Use {secret}\n"), "key or a password", Some(1)),
        ("types/variety/notes.md", "Hello\n".into(), "nobody reads this file", None),
        ("types/Order/kind.toml", "title = \"Order\"\n".into(), "cannot be that of a kind", None),
        ("types/order/README.md", "An order.\n".into(), "a new kind needs this file", None),
        ("types/order/kind.toml", "works = []\n".into(), "title", None),
        ("types/order/kind.toml", "title = \"Order\"\n\n[[property]]\ntype = \"word\"\n".into(), "", Some(3)),
        ("logic/a.js", "1".into(), "cannot hand in this folder yet", None),
        ("notes.md", "Hello\n".into(), "nobody reads this file", None),
        ("space.toml", "form = 2\nname = \"x\"\n".into(), "update Factkeep", None),
    ];
    for (path, text, why, line) in cases {
        let mut here = files.clone();
        here.insert(path.into(), text);
        let check = now(&world).check(&files, &here);
        assert_eq!(check.wrong.len(), 1, "{path}: {:?}", check.wrong);
        let wrong = &check.wrong[0];
        assert!(wrong.why.contains(why) && wrong.line == line, "{path}: {wrong:?}");
        assert!(!format!("{:?}", check.wrong).contains(&secret));
        assert_eq!(check.differs, []);
    }
}

/// Scenario: space-code: What the agent may not read
/// Scenario: space-code: Something closed inside a kind that the agent may read
#[test]
fn a_reader_who_does_not_see_all() {
    let world = nursery();
    let closed = |key: &factkeep_contract::Key| ["types/batch", "people/ana"].contains(&key.as_str());
    let space = block_on(SpaceNow::read(world.store(), closed)).unwrap();
    let files = space.files(&SpaceText::new());
    assert!(files.keys().all(|path| path.starts_with("types/variety/")), "{:?}", files.keys());
    let text: String = files.values().cloned().collect();
    assert_eq!(text.matches("something here is closed to you").count(), 2, "{text}");
    assert!(!text.contains("batch") && !text.contains("ana\""), "{text}");
    assert_eq!(says(&space.check(&files, &files)), [""; 0]);
    let mut here = files.clone();
    edit(&mut here, KIND, "from = \"something here is closed to you\"\n", "");
    let check = space.check(&files, &here);
    assert!(check.wrong[0].why.contains("closed to you") && check.differs.is_empty(), "{:?}", check.wrong);
    assert!(!format!("{:?}", check.wrong).contains("atch"), "{:?}", check.wrong);
}

fn handed(
    space: &SpaceNow,
    files: &SpaceText,
    here: &SpaceText,
) -> Result<Vec<HandedPart>, Vec<SpaceProblem>> {
    let mut last = 0;
    space.handed(files, here, || {
        last += 1;
        format!("id-{last}")
    })
}

fn wants(parts: &[HandedPart]) -> Vec<(&str, Option<Version>)> {
    parts.iter().map(|one| (one.key.as_str(), one.saw)).collect()
}

fn text(part: &HandedPart) -> (&str, Option<&str>) {
    let HandedNow::Page { title, text } = &part.now else { panic!("{part:?}") };
    (title, text.as_deref())
}

fn has(part: &HandedPart) -> &HandedKind {
    let HandedNow::Kind(has) = &part.now else { panic!("{part:?}") };
    has
}

fn stored(world: &World, name: &str) -> Collection {
    Collection::read(&world.seen(name).record.fact).unwrap().unwrap()
}

/// Scenario: space-code: There and back
/// Scenario: space-code: The yes
#[test]
fn a_hand_in_has_only_what_is_different() {
    let world = nursery();
    let files = got(&world);
    assert_eq!(handed(&now(&world), &files, &files).unwrap(), []);
    let mut here = files.clone();
    edit(&mut here, KIND, "max = 100", "max = 80");
    here.insert("types/variety/begins.md".into(), "## Where it stands\n".into());
    here.insert(
        "types/order/kind.toml".into(),
        "title = \"Order\"\n\n[[property]]\nname = \"Variety\"\ntype = \"page\"\nto = \"types/variety\"\n"
            .into(),
    );
    let before = world.everything();
    let parts = handed(&now(&world), &files, &here).unwrap();
    // Nobody wrote anything yet.
    assert_eq!(world.everything(), before);
    let one = Some(Version(1));
    assert_eq!(
        wants(&parts),
        [
            ("types/order", None),
            ("types/order/collection.views", None),
            ("types/variety/begins", one),
            ("types/variety/collection.views", one),
        ]
    );
    assert_eq!(text(&parts[0]), ("Order", None));
    assert_eq!(text(&parts[2]), ("Variety", Some("## Where it stands\n")));
    assert_eq!(has(&parts[1]).properties[0].id, "id-1");
    // What the file does not say, such as the ids, is as it was.
    let variety = has(&parts[3]);
    assert_eq!((variety.properties[0].id.as_str(), variety.does[0].id.as_str()), ("p-1", "s-1"));
    assert_eq!(variety.properties[0].max.as_ref().and_then(serde_json::Number::as_u64), Some(80));
}

/// Scenario: space-code: A file on the page of a kind
#[test]
fn a_new_text_keeps_the_rest_of_the_page() {
    let world = nursery();
    let files = got(&world);
    let mut here = files.clone();
    edit(&mut here, "types/variety/README.md", "What we grow.", "What we grow and sell.");
    let parts = handed(&now(&world), &files, &here).unwrap();
    assert_eq!(wants(&parts), [("types/variety", Some(Version(1)))]);
    let (title, text) = text(&parts[0]);
    let text = text.unwrap();
    assert_eq!(title, "Variety");
    assert!(text.contains("icon: 🌱") && text.contains("![A leaf](/files/leaf.png)"), "{text}");
}

/// Scenario: space-code: One part does not fit
#[test]
fn nothing_is_handed_in_if_one_part_is_wrong() {
    let world = nursery();
    let files = got(&world);
    let mut here = files.clone();
    edit(&mut here, KIND, "max = 100", "max = 80");
    // Its sum names something that batches would no longer have.
    edit(&mut here, "types/batch/kind.toml", "field = \"kept\"", "field = \"left\"");
    let wrong = handed(&now(&world), &files, &here).unwrap_err();
    assert_eq!(wrong.len(), 1);
    assert_eq!(wrong[0].file, KIND, "{wrong:?}");
}

/// These are closed to whoever hands in, or to whoever reads it.
fn is_closed(key: &Key) -> bool {
    ["types/batch", "people/ana", "agents/penna"].contains(&key.as_str())
}

fn is_open(key: &Key) -> bool {
    !is_closed(key)
}

fn sees_all(_: &Key) -> bool {
    true
}

/// Somebody to whom some things are closed changes a limit, and it is kept as it waits for a yes.
fn waits_with_closed_parts() -> (World, Vec<HandedPart>) {
    let world = nursery();
    let space = block_on(SpaceNow::read(world.store(), is_closed)).unwrap();
    let files = space.files(&SpaceText::new());
    let mut here = files.clone();
    edit(&mut here, KIND, "max = 100", "max = 80");
    let parts = handed(&space, &files, &here).unwrap();
    assert_eq!(wants(&parts), [("types/variety/collection.views", Some(Version(1)))]);
    world.put(
        "sys/hand-ins/one",
        HandIn { title: "Less stock".into(), parts: parts.clone(), ended: None }.fact(),
    );
    (world, parts)
}

/// None of their addresses, their names and what is said of them.
fn says_nothing_closed(text: &str) {
    let text = text.to_lowercase();
    for word in ["batch", "people/ana", "penna", "b-1", "b-2", "sum"] {
        assert!(!text.contains(word), "{word} in {text}");
    }
}

/// Scenario: space-code: What waits is read past the app
#[test]
fn who_reads_a_hand_in_finds_nothing_closed() {
    let (world, _) = waits_with_closed_parts();
    let seen = world.seen("sys/hand-ins/one");
    assert!(HandIn::read(&seen.record.fact).unwrap().is_ok());
    says_nothing_closed(&serde_json::to_string(&seen.record).unwrap());
}

/// Scenario: space-code: What waits is read past the app
#[test]
fn the_history_of_a_hand_in_has_nothing_closed() {
    let (world, parts) = waits_with_closed_parts();
    let again = HandIn { title: "Less stock, again".into(), parts, ended: None }.fact();
    world.put_by("Mai", vec![("sys/hand-ins/one", Some(1), again)]);
    let all = block_on(world.facts.history(&key("sys/hand-ins/one"))).unwrap();
    assert_eq!(all.len(), 2);
    all.iter().for_each(|one| says_nothing_closed(&serde_json::to_string(one).unwrap()));
}

/// Scenario: space-code: What waits is read past the app
#[test]
fn no_search_for_something_closed_finds_a_hand_in() {
    let (world, _) = waits_with_closed_parts();
    let finds = |text: &str| {
        let search = factkeep_app::Search { words: text.into(), ..common::scope("sys") };
        let found = common::found(&world.facts, &search);
        found.contains(&"sys/hand-ins/one".to_owned())
    };
    // It is found by its own words, so the others would be found too if they were in it.
    assert!(finds("stock"));
    for text in ["batch", "penna", "people/ana"] {
        assert!(!finds(text), "{text}");
    }
}

/// Scenario: space-code: What waits is read past the app
#[test]
fn a_space_that_is_got_has_no_hand_in() {
    let (world, _) = waits_with_closed_parts();
    let files = block_on(SpaceNow::read(world.store(), is_closed)).unwrap().files(&SpaceText::new());
    says_nothing_closed(&format!("{files:?}"));
    assert!(files[KIND].contains("max = 100"), "nothing counts before the yes");
    assert!(files.keys().all(|path| path.starts_with("types/variety/")), "{:?}", files.keys());
}

/// Scenario: space-code: A yes from a person who may not read all of it
#[test]
fn a_yes_leaves_what_is_closed_as_it_is_stored() {
    let (world, parts) = waits_with_closed_parts();
    let space = now(&world);
    let before = stored(&world, "types/variety/collection.views");
    // Closed to whoever handed it in and to whoever says yes, or to one of them.
    for may_read in [is_open as fn(&Key) -> bool, sees_all] {
        let shown = space.shown(&parts, may_read).unwrap();
        assert!(!shown.closed, "{shown:?}");
        assert_eq!(shown.differs.len(), 1, "{shown:?}");
        let writes = space.to_write(&parts, may_read).unwrap();
        assert_eq!(writes.len(), 1);
        let Body::Json(data) = &writes[0].page.body else { panic!("{writes:?}") };
        let after: Collection = serde_json::from_value(data.clone()).unwrap();
        assert_eq!(after.properties[3], before.properties[3]);
        assert_eq!((&after.kind.does, &after.kind.works), (&before.kind.does, &before.kind.works));
        assert_eq!(after.properties[0].max.as_ref().and_then(serde_json::Number::as_u64), Some(80));
    }
}

/// Scenario: space-code: A yes from a person who may not read all of it
#[test]
fn nobody_says_yes_to_what_is_closed_to_them() {
    let world = nursery();
    let files = got(&world);
    // Whoever hands in sees all, and the person does not.
    let sum = "how = \"sum\", field = \"kept\"";
    let cases = [
        (KIND, sum, "how = \"average\", field = \"kept\""),
        ("types/variety/kind.toml", "works = [\"agents/penna\"]", "works = []"),
        ("types/variety/rules.toml", "for = \"people/ana\"", "for = \"people/bo\""),
        ("types/batch/README.md", "", "Seeds of one day.\n"),
    ];
    for (path, from, to) in cases {
        let mut here = files.clone();
        if from.is_empty() {
            here.insert(path.into(), to.into());
        } else {
            edit(&mut here, path, from, to);
        }
        edit(&mut here, KIND, "max = 100", "max = 80");
        let parts = handed(&now(&world), &files, &here).unwrap();
        let space = now(&world);
        assert_eq!(space.to_write(&parts, is_open), Err(HandedProblem::Closed), "{path}: {to}");
        assert!(space.to_write(&parts, |_| true).is_ok(), "{path}: {to}");
        let shown = space.shown(&parts, is_open).unwrap();
        assert!(shown.closed, "{path}: {to}");
        says_nothing_closed(&format!("{:?}", shown.differs));
    }
}

/// Scenario: space-code: Something changed before the yes
#[test]
fn a_hand_in_is_out_of_date_when_something_moved() {
    let (world, parts) = waits_with_closed_parts();
    // Only the closed sum is another one.
    let mut moved = stock(100);
    moved[3]["from"] =
        json!({"kind": {"key": "types/batch"}, "through": "b-1", "how": "average", "field": "b-2"});
    world.set("types/variety/collection.views", 1, beside(&moved));
    let space = now(&world);
    let place = key("types/variety/collection.views");
    let old = Err(HandedProblem::OutOfDate(vec![place]));
    assert_eq!(space.to_write(&parts, |_| true), old);
    // The kind itself is closed to this one, so its address is not named.
    let nobody = space.to_write(&parts, |key| !key.as_str().starts_with("types/")).unwrap_err();
    assert_eq!(nobody, HandedProblem::OutOfDate(Vec::new()));
    assert!(space.shown(&parts, |_| true).is_err());
}

/// Scenario: space-code: The yes
#[test]
fn what_a_yes_writes_is_what_the_files_said() {
    let world = nursery();
    let files = got(&world);
    let mut here = files.clone();
    edit(&mut here, KIND, "max = 100", "max = 80");
    here.insert("types/variety/begins.md".into(), "## Where it stands\n".into());
    here.insert("types/order/kind.toml".into(), "title = \"Order\"\n".into());
    let parts = handed(&now(&world), &files, &here).unwrap();
    let writes = now(&world).to_write(&parts, |_| true).unwrap();
    let expected = writes.iter().map(|one| Expected { key: one.key.clone(), version: one.saw }).collect();
    let writes = writes
        .into_iter()
        .map(|one| Write::new(one.key, Fact::new(one.page.to_value(), Kind::Derived, Status::Proposed)));
    let by = factkeep_contract::Author::default();
    block_on(factkeep_contract::Store::commit(world.store(), writes.collect(), expected, by)).unwrap();
    let after = now(&world).files(&SpaceText::new());
    assert_eq!(after["types/variety/begins.md"], here["types/variety/begins.md"]);
    assert!(after[KIND].contains("max = 80") && after["types/order/kind.toml"].contains("Order"));
    assert_eq!(says(&now(&world).check(&files, &here)), [""; 0]);
}

/// Scenario: space-code: Something closed inside a kind that the agent may read
#[test]
fn an_address_that_is_taken_does_not_say_by_what() {
    let world = nursery();
    let space = block_on(SpaceNow::read(world.store(), is_closed)).unwrap();
    let files = space.files(&SpaceText::new());
    let mut here = files.clone();
    here.insert("types/batch/kind.toml".into(), "title = \"Mine\"\n".into());
    let wrong = handed(&space, &files, &here).unwrap_err();
    assert!(wrong[0].why.contains("another name") && !wrong[0].why.contains("Batch"), "{wrong:?}");
}

/// Scenario: space-code: One part does not fit
#[test]
fn a_kind_of_factkeep_keeps_its_name() {
    let world = nursery();
    let files = got(&world);
    let mut here = files.clone();
    here.insert("types/task/kind.toml".into(), "title = \"Errand\"\n".into());
    let wrong = handed(&now(&world), &files, &here).unwrap_err();
    assert!(wrong[0].why.contains("keeps its name"), "{wrong:?}");
    // The first change writes its page too, with the text and the sign that it comes with.
    let mine = "title = \"Task\"\n\n[[property]]\nname = \"Hours\"\ntype = \"number\"\n";
    here.insert("types/task/kind.toml".into(), mine.into());
    let parts = handed(&now(&world), &files, &here).unwrap();
    assert_eq!(wants(&parts), [("types/task", None), ("types/task/collection.views", None)]);
    let (title, text) = text(&parts[0]);
    assert!(title == "Task" && text.is_some_and(|text| text.contains("icon:")), "{text:?}");
}

const VIEW_FILE: &str = r#"# What Ana looks at each morning.
view = 1
title = 'What to order'

[read.low]
kind = "variety"
only = [ { property = 'Stock', test = "under", value = 100 } ]
fields = ["title", "Stock"]   # the number that counts

[[show]]
look = "table"
rows = "low"
"#;

const MANDATE_FILE: &str = "covers = { from = [\"agents\"] }\nuntil = \"2026-06-30\"\n";

fn sha(text: &str) -> String {
    Sha256::digest(text.as_bytes()).iter().map(|byte| format!("{byte:02x}")).collect()
}

fn folder_fields(title: &str, files: &[(&str, &str)], kept: &mut BTreeMap<String, Vec<u8>>) -> Value {
    let mut all = serde_json::Map::new();
    for (name, text) in files {
        let hash = sha(text);
        kept.insert(hash.clone(), text.as_bytes().to_vec());
        all.insert((*name).to_owned(), json!({"sha256": hash, "size": text.len()}));
    }
    json!({"value": {"_artifact": {"title": title, "body": {"folder": all}}}, "kind": "derived"})
}

/// Varieties with a view over them and a mandate. The bytes of each kept file are here.
fn with_a_view_and_a_mandate() -> (World, BTreeMap<String, Vec<u8>>) {
    let world = nursery();
    let mut kept = BTreeMap::new();
    world.add(
        "views/to-order",
        folder_fields(
            "What to order",
            &[("README.md", "# What to order\n"), ("view.toml", VIEW_FILE)],
            &mut kept,
        ),
    );
    let names: ViewNames =
        serde_json::from_value(json!({"kinds": {"variety": {"Stock": {"id": "p-1"}}}})).unwrap();
    let at = KeptView::key(&key("views/to-order"), &sha(VIEW_FILE)).to_string();
    world.put(&at, KeptView { names, asked_by: Default::default() }.fact());
    world.add(
        "mandates/small-orders",
        folder_fields(
            "Small orders",
            &[("README.md", "# Small orders\n"), ("mandate.toml", MANDATE_FILE)],
            &mut kept,
        ),
    );
    (world, kept)
}

fn space_with_files(
    world: &World,
    kept: &BTreeMap<String, Vec<u8>>,
    closed: impl Fn(&Key) -> bool,
) -> SpaceNow {
    block_on(SpaceNow::read_with_files(
        world.store(),
        |one| kept.get(one).cloned().ok_or_else(|| "the file is not here".into()),
        closed,
    ))
    .unwrap()
}

/// Scenario: space-code: There and back
#[test]
fn views_and_mandates_are_written_and_handed_in_as_files() {
    let (world, kept) = with_a_view_and_a_mandate();
    let space = space_with_files(&world, &kept, |_| false);
    let files = space.files(&SpaceText::new());
    assert_eq!(files["views/to-order/view.toml"], VIEW_FILE);
    assert_eq!(files["views/to-order/README.md"], "# What to order\n");
    assert_eq!(files["mandates/small-orders/mandate.toml"], MANDATE_FILE);
    assert_eq!(files["mandates/small-orders/README.md"], "# Small orders\n");
    let check = space.check(&files, &files);
    assert_eq!((&check.wrong, &check.differs), (&Vec::new(), &Vec::new()));
    // A comment in a view and a word in a mandate are handed in as they stand.
    let mut here = files.clone();
    edit(&mut here, "views/to-order/view.toml", "# What Ana", "# What Bo");
    edit(&mut here, "mandates/small-orders/README.md", "# Small", "# Tiny");
    let parts = handed(&space, &files, &here).unwrap();
    assert_eq!(
        parts.iter().map(|one| (one.key.as_str(), one.saw)).collect::<Vec<_>>(),
        [("views/to-order", Some(Version(1))), ("mandates/small-orders", Some(Version(1)))]
    );
    for part in &parts {
        let HandedNow::Files { files, .. } = &part.now else { panic!("{part:?}") };
        assert!(files.contains_key("view.toml") || files.contains_key("mandate.toml"), "{files:?}");
    }
    let writes = space.to_write(&parts, |_| true).unwrap();
    assert!(writes.iter().all(|one| matches!(one.page.body, Body::Folder(_))), "{writes:?}");
}

/// Scenario: space-code: A view after a rename
#[test]
fn a_renamed_property_stands_in_a_view_file_and_the_comments_stay() {
    let (world, kept) = with_a_view_and_a_mandate();
    let before = space_with_files(&world, &kept, |_| false);
    let files = before.files(&SpaceText::new());
    let mut renamed = stock(100);
    renamed[0]["name"] = json!("Seeds");
    world.set("types/variety/collection.views", 1, beside(&renamed));
    let after = space_with_files(&world, &kept, |_| false);
    let now = after.files(&files);
    let wanted = VIEW_FILE.replace("'Stock'", "\"Seeds\"").replace("\"Stock\"", "\"Seeds\"");
    assert_eq!(now["views/to-order/view.toml"], wanted);
    assert!(now["views/to-order/view.toml"].contains("# What Ana looks at each morning."));
    for (after, before) in now["views/to-order/view.toml"].lines().zip(VIEW_FILE.lines()) {
        assert!(after == before || after.contains("Seeds"), "{after} is not {before}");
    }
    assert_eq!((&after.problems(), &after.check(&now, &now).wrong), (&Vec::new(), &Vec::new()));
}

/// Scenario: space-code: A view that needs something that is gone
#[test]
fn a_view_whose_property_is_gone_keeps_its_word_and_names_the_line() {
    let (world, kept) = with_a_view_and_a_mandate();
    let before = space_with_files(&world, &kept, |_| false);
    let files = before.files(&SpaceText::new());
    let mut gone = stock(100);
    gone[0]["removed"] = json!(true);
    gone.as_array_mut()
        .unwrap()
        .push(json!({"id": "o", "name": "Stock", "field": "other", "type": "number"}));
    world.set("types/variety/collection.views", 1, beside(&gone));
    let after = space_with_files(&world, &kept, |_| false);
    let now = after.files(&files);
    assert_eq!(now["views/to-order/view.toml"], VIEW_FILE, "the old word stays");
    let problems = after.problems();
    assert!(!problems.is_empty(), "{problems:?}");
    assert_eq!((problems[0].file.as_str(), problems[0].line), ("views/to-order/view.toml", Some(7)));
    assert!(problems[0].why.contains("Stock") && problems[0].why.contains("taken off"), "{problems:?}");
    let check = after.check(&files, &files);
    assert_eq!(check.differs, Vec::new());
    assert!(
        check.wrong.iter().any(|one| one.file == "views/to-order/view.toml" && one.line == Some(7)),
        "{:?}",
        check.wrong
    );
}
