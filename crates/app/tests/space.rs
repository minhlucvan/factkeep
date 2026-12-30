//! A space as files, there and back, over a store.
#![allow(clippy::unwrap_used, reason = "a failure should stop the test")]

mod common;

use common::{World, block_on, key};
use factkeep_app::{SpaceCheck, SpaceNow, SpaceText, both_sides, space_file};
use serde_json::{Value, json};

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
