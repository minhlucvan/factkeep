use factkeep_contract::{Address, CommitId, Fact, Kind, Table};
use serde_json::{Value, json};

use super::super::words::Asked;
use super::*;

fn key(text: &str) -> Key {
    Key::parse(text).unwrap()
}

fn at() -> Timestamp {
    "2026-12-27T09:30:00Z".parse().unwrap()
}

fn page(title: &str, text: &str) -> Artifact {
    let body = Body::Markdown(text.into());
    Artifact { title: title.into(), body, cites: Vec::new(), from_file: None, trashed: false, asks: None }
}

fn record(name: &str, artifact: &Artifact) -> Record {
    Record {
        trashed: false,
        since: Vec::new(),
        id: Some(FactId::begun(CommitId(4), at(), &key("teas/zhu"))),
        key: key(name),
        version: Version(3),
        commit: CommitId(7),
        recorded_at: at(),
        by: Author { person: Some("people/ana".into()), ..Author::default() },
        made: None,
        addresses: Vec::new(),
        before: Vec::new(),
        fact: Fact::new(artifact.to_value(), Kind::Asserted, Status::Proposed),
    }
}

fn source(name: &str, version: u64) -> Dependency {
    Dependency::new(key(name), Version(version))
}

fn from_file(path: &str) -> FromFile {
    FromFile { folder: key("sys/folders/work"), path: path.into(), sha256: "0f".repeat(32) }
}

const ZHU: &str =
    "---\nkind: green\nicon: 🍵\n---\n\nFrom [[Ana Müller|Ana]] and [the bill](../bills/may.md#Sum).\n";

#[test]
fn a_page_gives_its_line_its_links_and_its_words() {
    let mut zhu = record("teas/zhu", &page("Zhú 竹", ZHU));
    zhu.fact.rests_on = vec![source("prices/zhu", 2)];
    let derived = Derived::of(&zhu);
    assert_eq!((&derived.id, &derived.rests_on), (&zhu.id, &zhu.fact.rests_on));
    let small = derived.small.unwrap();
    assert_eq!(
        (small.title.as_str(), small.opens, small.is_table, small.trashed),
        ("Zhú 竹", true, false, false)
    );
    assert_eq!((&small.by, small.at), (&zhu.by, zhu.recorded_at));
    assert_eq!(small.fields.iter().map(|one| one.name.as_str()).collect::<Vec<_>>(), ["kind", "icon"]);
    let links: Vec<&str> = derived.links.keys().map(String::as_str).collect();
    assert_eq!(links, ["../bills/may.md#Sum", "[[Ana Müller|Ana]]"]);
    let [title, address, text] = derived.words.unwrap();
    assert_eq!((title.as_str(), address.as_str()), ("zhu 竹", "teas zhu"));
    assert!(text.contains("green") && text.contains("ana muller"), "{text}");
}

/// What a link is looked for by, and what a page is called by, must meet in at least one word. Else nobody who asks from
/// the other end learns of the link.
#[test]
fn a_link_is_found_from_the_other_end() {
    let from = Derived::of(&record("teas/zhu", &page("Zhu", ZHU)));
    for (written, name, artifact) in [
        ("[[Ana Müller|Ana]]", "people/ana", page("Ana Müller", "")),
        ("[[Ana Müller|Ana]]", "people/ana-muller", page("Someone", "")),
        (
            "[[Ana Müller|Ana]]",
            "x/y",
            Artifact { from_file: Some(from_file("People/Ana Müller.md")), ..page("Someone", "") },
        ),
        ("../bills/may.md#Sum", "bills/may", page("The bill", "")),
    ] {
        let target = record(name, &artifact);
        let called = Derived::of(&target).small.unwrap().names(&target.key).index();
        let wanted = &from.links[written];
        assert!(
            !called.is_disjoint(wanted),
            "{written} looks for {wanted:?}, and {name} is called {called:?}"
        );
    }
    let alone = Derived::of(&record(
        "teas/zhu",
        &page("Zhu", "[Up](#top), [out](https://a.example/x) and [[#Taste]]"),
    ));
    assert!(alone.links.is_empty(), "nothing leads to another page: {:?}", alone.links);
    // The same words stand for another place if the page moves, so they follow from its address.
    let moved = Derived::of(&record("old/teas/zhu", &page("Zhu", ZHU)));
    assert_eq!(from.links["../bills/may.md#Sum"], BTreeSet::from(["bills/may".to_owned()]));
    assert_eq!(moved.links["../bills/may.md#Sum"], BTreeSet::from(["bills/may".to_owned()]));
    let deep = Derived::of(&record("may", &page("Zhu", "[x](a/b.md)")));
    assert_eq!(deep.links["a/b.md"], BTreeSet::from(["a/b".to_owned()]));
}

/// Scenario: saved-index: A draft waits
///
/// A draft, the views of a collection and what was taken back give no line. What they rest on stays, for the chains.
#[test]
fn what_no_list_shows_gives_nothing_to_find() {
    let text = "A secretword, see [[Zhu]]";
    let draft = record("sys/drafts/may/1", &page("Draft", text));
    let views = record("teas/collection.views", &page("Views", text));
    let ended = [Status::Wrong, Status::Superseded].map(|status| {
        let mut ended = record("teas/zhu", &page("Zhu", text));
        ended.fact.status = status;
        ended
    });
    let mut value = record("prices/zhu", &page("", ""));
    value.fact.value = json!({"number": 5});
    for mut record in [draft, views, value].into_iter().chain(ended) {
        record.fact.rests_on = vec![source("prices/a", 1)];
        let derived = Derived::of(&record);
        assert_eq!((&derived.small, &derived.words), (&None, &None), "{}", record.key);
        assert!(derived.links.is_empty(), "{}", record.key);
        assert_eq!((&derived.id, &derived.rests_on), (&record.id, &record.fact.rests_on), "{}", record.key);
    }
}

#[test]
fn what_is_in_the_trash_is_only_in_the_trash() {
    let derived = Derived::of(&record("teas/zhu", &Artifact { trashed: true, ..page("Zhu", ZHU) }));
    let small = derived.small.unwrap();
    assert_eq!((small.trashed, small.opens, small.title.as_str()), (true, true, "Zhu"));
    assert_eq!((derived.words, derived.links.len()), (None, 0));
}

#[test]
fn what_is_no_text_has_a_title_and_an_address() {
    let table = Table { columns: vec!["a".into()], rows: vec![vec![json!("rareword")]] };
    let derived =
        Derived::of(&record("sums/may", &Artifact { body: Body::Table(table), ..page("Sums", "") }));
    let small = derived.small.unwrap();
    assert_eq!((small.is_table, small.opens), (true, false));
    assert_eq!(derived.words.unwrap(), ["sums".to_owned(), "sums may".into(), String::new()]);
    // One that cannot be read is still in the list, by its address.
    let mut odd = record("teas/odd", &page("Odd", ""));
    odd.fact.value = json!({"_artifact": {"title": 1}});
    let small = Derived::of(&odd).small.unwrap();
    assert_eq!((small.title.as_str(), small.opens), ("teas/odd", false));
}

#[test]
fn a_page_that_moved_says_where_it_was() {
    let mut moved = record("old/zhu", &page("Zhu", ""));
    let left = |name: &str, last| Address {
        key: key(name),
        version: Version(last),
        to: key("old/zhu"),
        commit: CommitId(8),
        moved_at: at(),
        by: Author::default(),
    };
    moved.addresses = vec![left("teas/zhu", 2), left("teas/green/zhu", 3)];
    let earlier = Derived::of(&moved).earlier;
    assert_eq!(earlier, [(key("teas/zhu"), Version(2)), (key("teas/green/zhu"), Version(3))]);
    // A link on it can have been written at each of its places.
    moved.fact = record("old/zhu", &page("Zhu", "[x](next.md)")).fact;
    let links = &Derived::of(&moved).links["next.md"];
    assert_eq!(*links, ["old/next", "teas/next", "green/next"].map(str::to_owned).into());
}

/// From the file must come what went into it: also the difference between nothing and two quotation marks, a name that
/// stands there twice, and what we cannot read.
#[test]
fn a_small_line_comes_back_as_it_was() {
    let text = "---\na:\nb: \"\"\nc: [x, \"1\"]\nd: []\na: again\nraw: {x: 1}\nn: 007\n---\n";
    let file = from_file("Teas/Zhu.md");
    let artifact = Artifact { from_file: Some(file), ..page("Zhú", text) };
    let mut small = Derived::of(&record("teas/zhu", &artifact)).small.unwrap();
    small.left = vec![(key("old/zhu"), Version(3)), (key("older/zhu"), Version(3))];
    assert_eq!(small.fields, fields(text));
    assert_eq!(small.fields.len(), 7);
    let kept = serde_json::to_string(&small).unwrap();
    assert_eq!(serde_json::from_str::<Small>(&kept).unwrap(), small, "{kept}");
}

/// Scenario: file-views: Words in a file
#[test]
fn files_for_people_are_read_later_and_programs_never() {
    let named = |names: &[&str]| {
        let file = factkeep_contract::FileRef { sha256: "0f".repeat(32), size: 1 };
        let all = names.iter().map(|name| ((*name).to_owned(), file.clone())).collect();
        Artifact { body: Body::Folder(all), ..page("Kit", "") }
    };
    let files = |artifact: &Artifact| Derived::of(&record("kits/one", artifact)).files;
    let both = files(&named(&["app.js", "may.xlsx"])).unwrap();
    assert!(both.contains("may.xlsx") && !both.contains("app.js") && !both.contains("Kit"), "{both}");
    assert_eq!(files(&named(&["app.js", "offer.pdf"])), None);
    assert_eq!(files(&Artifact { trashed: true, ..named(&["may.xlsx"]) }), None);
    assert_eq!(files(&page("May", "Tea")), None);
    let draft = record("sys/drafts/may/1", &named(&["may.xlsx"]));
    assert_eq!(Derived::of(&draft).files, None);
}

/// The records of the held example. Take none out and change none: add one if something is missing.
fn example() -> Vec<Record> {
    let mut all: Vec<Record> = [
        ("teas/zhu", "Zhú 竹", ZHU),
        ("notes/de", "Größe & Maß", "Die Reisekosten: 5 €, siehe [Tee](../teas/zhu.md)."),
        ("notes/vi", "Đường phố", "Một *con* đường ở Huế."),
        ("notes/ja", "東京の会議", "ガードとカート。会議は３時。"),
        ("notes/hi", "हिन्दी", "यह एक छोटा पाठ है।"),
        ("notes/th", "ภาษาไทย", "น้ำชา"),
        ("notes/ar", "مَدرَسة", "كِتاب جديد"),
        ("notes/el", "Οδός", "ΟΔΟΣ και οδός"),
        ("notes/ko", "한국어", "녹차 한 잔"),
        ("notes/ru", "Ёлка", "Чай, C++ и [[Zhu#Вкус]]"),
        ("notes/he", "שָׁלוֹם", "תה ירוק"),
        ("notes/tr", "İstanbul", "ılık çay"),
    ]
    .iter()
    .map(|(name, title, text)| record(name, &page(title, text)))
    .collect();
    let table = Table { columns: vec!["a".into()], rows: vec![vec![json!(1)]] };
    all.push(record("sums/may", &Artifact { body: Body::Table(table), ..page("Sums", "") }));
    all.push(record("teas/gone", &Artifact { trashed: true, ..page("Gone", ZHU) }));
    let mut fields = page("Fields", "---\na:\nb: \"\"\nc: [x, y]\nraw: {x: 1}\na: 2\n---\n");
    fields.from_file = Some(from_file("Teas/Fields.md"));
    all.push(record("teas/fields", &fields));
    all.push(record("sys/drafts/may/1", &page("Draft", "Not to be found")));
    let mut odd = record("teas/odd", &page("Odd", ""));
    odd.fact.value = json!({"_artifact": {"title": 1}});
    let mut ended = record("teas/ended", &page("Ended", "Not to be found"));
    ended.fact.status = Status::Superseded;
    all.extend([odd, ended, record("teas/own", &page("Own", "[Up](#top) and [[#Taste]]"))]);
    let mut moved = record("old/plan", &page("Plan", "[[../teas/zhu]]"));
    moved.fact.rests_on = vec![source("prices/zhu", 2)];
    moved.addresses = vec![Address {
        key: key("plan"),
        version: Version(2),
        to: key("old/plan"),
        commit: CommitId(8),
        moved_at: at(),
        by: Author::default(),
    }];
    all.push(moved);
    all
}

/// Scenario: page-kinds: A link in a property
#[test]
fn a_link_in_a_property_is_a_link_of_the_page() {
    let text = "---\nabout: \"[[Ash]]\"\nalso: [\"[[Elm]]\", plain]\n---\n\nSee [[Fig]].\n";
    let links = Derived::of(&record("notes/may", &page("May", text))).links;
    let written: Vec<&str> = links.keys().map(|link| &**link).collect();
    assert_eq!(written, ["[[Ash]]", "[[Elm]]", "[[Fig]]"]);
}

/// An index that an earlier program made is only used if it would be the same today.
#[test]
fn a_change_of_the_lines_needs_a_new_format() {
    let held: Value = serde_json::from_str(include_str!("../held.json")).unwrap();
    let lines: BTreeMap<String, Derived> =
        example().iter().map(|record| (record.key.to_string(), Derived::of(record))).collect();
    let tables: Vec<&str> =
        include_str!("../schema.sql").lines().filter(|line| !line.trim_start().starts_with("--")).collect();
    let now =
        json!({"format": FORMAT, "tables": crate::keys::hash(tables.join("\n").as_bytes()), "lines": lines});
    if held == now {
        return;
    }
    let help = if held["format"] == FORMAT {
        "The index keeps something else than before for the same pages. Raise the format, which is `FORMAT` in derive.rs, \
         so that every server builds its index anew. Then put this into held.json"
    } else {
        "The format is new. Put this into held.json"
    };
    panic!("{help}:\n{}", serde_json::to_string_pretty(&now).unwrap());
}

/// Search cuts what someone types in the same way as what was kept.
#[test]
fn what_someone_types_is_in_the_words() {
    let mut looked = 0;
    for record in example() {
        let Some([title, ..]) = Derived::of(&record).words else { continue };
        let Some(Artifact { title: typed, .. }) = Artifact::read(&record.fact).and_then(Result::ok) else {
            continue;
        };
        for word in Asked::read(&typed).words {
            let question = word.question();
            let signs = question.trim_matches(['"', '*']);
            assert!(title.contains(signs), "{typed}: {signs} is not in {title}");
            looked += 1;
        }
    }
    assert!(looked > 15, "only {looked} words");
}
