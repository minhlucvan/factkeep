//! Office files in a folder that is kept in step.

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use factkeep_contract::Bytes;
use sha2::{Digest, Sha256};

use super::*;

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// What the person sees in the space of an Office file.
fn is_the_file(world: &World, at: &str, bytes: &[u8]) -> bool {
    let fact = world.versions(at).pop().unwrap().fact;
    let Body::File(file) = Artifact::read(&fact).unwrap().unwrap().body else { panic!("{fact:?}") };
    let Bytes::Base64(text) = file.bytes else { panic!("{file:?}") };
    BASE64_STANDARD.decode(text).unwrap() == bytes && file.media.contains("spreadsheet")
}

/// Scenario: agent-documents: Office files under a rule that says so
#[test]
fn office_files_come_in_only_if_the_rule_says_so() {
    let book = files::sales().pack();
    let mut world = World::new(&[("notes/may.xlsx", &book), ("notes/a.md", b"tea")]);
    // The rule of before says nothing of them, and nobody was told that they come in.
    let round = world.round();
    assert_eq!(round.sent, ["notes/a.md"]);
    assert!(round.held["notes/may.xlsx"].contains("the rule does not say"), "{round:?}");
    assert!(world.versions("wiki/notes/may.xlsx").is_empty());

    // Handing in is not enough.
    world.rule.office = true;
    let new = world.suggest();
    assert!(world.round().sent.is_empty());
    world.say(Act::Approve, new, binh());
    let round = world.round();
    assert_eq!((round.sent, round.held), (vec!["notes/may.xlsx".to_owned()], BTreeMap::new()));
    assert!(is_the_file(&world, "wiki/notes/may.xlsx", &book));
    world.assert_quiet();

    // Another version of the file is another version of the page. The page never writes the file.
    let newer = files::sales().with("xl/theme/theme1.xml", "<theme/>").pack();
    world.save("notes/may.xlsx", &newer);
    assert_eq!(world.round().sent, ["notes/may.xlsx"]);
    assert!(is_the_file(&world, "wiki/notes/may.xlsx", &newer));

    // Under a rule without the word again, the file and its page both stay as they are.
    world.rule.office = false;
    world.allow();
    world.save("notes/may.xlsx", &book);
    let round = world.round();
    assert!(round.sent.is_empty() && round.pages_away.is_empty(), "{round:?}");
    assert!(is_the_file(&world, "wiki/notes/may.xlsx", &newer));
    assert!(!world.is_trashed("wiki/notes/may.xlsx"));
}

/// Scenario: agent-documents: An Office file that stays in the folder
#[test]
fn an_office_file_with_a_key_or_macros_stays() {
    let comment = format!("<comments><comment><text><t>{}</t></text></comment></comments>", a_key());
    let with_a_key = files::sales().with("xl/comments1.xml", comment).pack();
    let with_macros = files::sales().with("xl/vbaProject.bin", b"\0\x01macro".to_vec()).pack();
    let mut world = World::new(&[
        ("notes/shops.xlsx", &with_a_key),
        ("notes/macros.xlsm", &with_macros),
        ("notes/old.xls", b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1"),
        ("notes/a.pdf", b"%PDF-1.7\n\xff\0"),
        ("notes/good.docx", &files::document(files::PLAN).pack()),
    ]);
    world.rule.office = true;
    world.allow();
    let round = world.round();
    assert_eq!(round.sent, ["notes/good.docx"]);
    let says = |path: &str, words: &str| assert!(round.held[path].contains(words), "{round:?}");
    says("notes/shops.xlsx", "looks like a key");
    says("notes/macros.xlsm", "vbaProject.bin");
    says("notes/old.xls", "nobody can look for keys");
    says("notes/a.pdf", "neither text");
    assert!(!world.all_facts().contains(&a_key()) && !format!("{round:?}").contains(&a_key()));

    // What was found is remembered by the bytes, and other bytes are looked at again.
    let index = || fs::read_to_string(world.home.path().join("state/index.json")).unwrap();
    assert!(index().contains(&sha256(&with_a_key)) && !index().contains(&a_key()));
    assert_eq!(world.round().held.len(), 4);
    // An older program found nothing in it, and this one looks for itself.
    let mut old: factkeep_contract::Value = serde_json::from_str(&index()).unwrap();
    old["looked"]["program"] = "0.0.1".into();
    old["looked"]["files"][sha256(&with_a_key)] = factkeep_contract::Value::Null;
    fs::write(world.home.path().join("state/index.json"), old.to_string()).unwrap();
    assert!(world.round().sent.is_empty());
    world.save("notes/shops.xlsx", files::sales().pack());
    assert_eq!(world.round().sent, ["notes/shops.xlsx"]);
    world.round();
    assert!(!index().contains(&sha256(&with_a_key)), "what is gone is forgotten");
    world.save("notes/good.docx", &with_a_key);
    assert!(world.round().sent.is_empty());
}

/// Scenario: agent-documents: A program that is older than the rule
#[test]
fn a_rule_with_an_unknown_word_stops_the_folder() {
    let mut world = World::new(&[("notes/a.md", b"tea")]);
    world.round();
    world.rule.out.push(LeftOut { path: "notes/raw".into(), why: "raw data".into() });
    world.allow();
    world.space.is_newer.store(true, Ordering::SeqCst);
    world.save("notes/a.md", "milk");
    world.save("notes/b.md", "salt");
    let (before, files) = (world.commits(), everything(&world.root()));
    // It does not go on under the first version either, although it can read that one, and a person approved it.
    for _ in 0..2 {
        let refusal = world.try_round().unwrap_err().to_string();
        assert!(refusal.contains("`later`") && refusal.contains("update"), "{refusal}");
    }
    assert_eq!((world.commits(), everything(&world.root())), (before, files));
}
