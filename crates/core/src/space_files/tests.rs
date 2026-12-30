use factkeep_contract::{AddUp, Choice, FieldKind, Means, Test, When};
use serde_json::json;

use super::*;
use crate::testing::key;

type Kinds = BTreeMap<Key, Collection>;

fn collection(data: serde_json::Value) -> Collection {
    serde_json::from_value(data).unwrap()
}

/// A nursery: varieties, and batches that lead to them.
fn nursery() -> Kinds {
    let variety = json!({
        "format": 4,
        "properties": [
            {"id": "p-1", "name": "Stock", "field": "stock", "was": ["left"], "type": "number", "unit": "g", "min": 0},
            {"id": "p-0", "field": "old", "removed": true},
            {"id": "p-2", "name": "Germination", "field": "germination", "type": "number", "unit": "%", "max": 100},
            {"id": "p-3", "name": "Good", "field": "good", "type": "number", "unit": "g",
             "formula": "{p-1} * {p-2} / 100"},
            {"id": "p-4", "field": "state", "type": "status", "means": "status", "needed": true, "choices": [
                {"id": "c-1", "word": "Growing", "was": ["Grows"]}, {"id": "c-9", "word": "Lost", "removed": true},
                {"id": "c-2", "word": "Sold"}]},
            {"id": "p-5", "name": "Batches", "field": "batches", "type": "number", "unit": "g", "from": {
                "kind": {"key": "types/batch"}, "through": "b-1", "how": "sum", "field": "b-2",
                "only": {"all": [{"property": "b-3", "test": "is", "choice": "s-1"}, {"not":
                    {"property": "b-2", "test": "under", "value": "5"}}]}}},
            {"id": "p-6", "name": "Looks after it", "field": "looks_after_it", "type": "who"}
        ],
        "views": [{"id": "v-1", "name": "All", "layout": "table", "by": "p-4"}],
        "pages": ["a-page"],
        "kind": {
            "does": [
                {"id": "s-1", "words": "When little is left, order again", "on": true, "rule": {
                    "when": {"becomes": {"property": "p-1", "test": "under", "value": "100"}},
                    "then": {"task": {"words": "Order seeds", "for": {"property": "p-6"}}}}},
                {"id": "s-2", "words": "Ana likes these", "on": false},
                {"id": "s-3", "words": "Tell Ana about quiet ones", "on": true, "rule": {
                    "when": {"quiet": {"days": 30}},
                    "then": {"tell": {"words": "Nobody looked at it", "for": {"is": "people/ana"}}}}}
            ],
            "checks": [{"id": "k-1", "words": "Germination is at most 100", "holds": "{p-2} <= 100"}],
            "works": ["agents/penna"],
            "at": [40, 80],
            "set": "Nursery"
        }
    });
    let batch = json!({
        "format": 2,
        "properties": [
            {"id": "b-1", "name": "Variety", "field": "variety", "type": "page", "to": {"key": "types/variety"},
             "other_side": "Batches"},
            {"id": "b-2", "name": "Weight", "field": "weight", "type": "number", "unit": "g"},
            {"id": "b-3", "field": "state", "type": "choice", "choices": [{"id": "s-1", "word": "Ready"}]}
        ]
    });
    [(key("types/variety"), collection(variety)), (key("types/batch"), collection(batch))].into()
}

fn written(kinds: &Kinds) -> BTreeMap<Key, KindFiles> {
    kinds.keys().map(|key| (key.clone(), write_kind(key, None, kinds, None).unwrap())).collect()
}

fn ids() -> impl FnMut() -> String {
    let mut last = 0;
    move || {
        last += 1;
        format!("new-{last}")
    }
}

/// Reads the varieties again after these words changed in one of their files.
fn changed(file: &str, changes: &[(&str, &str)]) -> Result<Collection, FileProblem> {
    let kinds = nursery();
    let variety = key("types/variety");
    let mut files = written(&kinds);
    let both = files.get_mut(&variety).unwrap();
    let text = if file == KindFiles::KIND { &mut both.kind } else { &mut both.rules };
    for (from, to) in changes {
        assert_eq!(text.matches(from).count(), 1, "{from} in\n{text}");
        *text = text.replace(from, to);
    }
    read_kinds(&files, &kinds, ids()).map(|mut all| all.remove(&variety).unwrap())
}

fn variety() -> Collection {
    nursery().remove(&key("types/variety")).unwrap()
}

// There and back

/// Scenario: space-code: There and back
#[test]
fn what_nobody_changed_is_the_same() {
    let kinds = nursery();
    let files = written(&kinds);
    assert_eq!(read_kinds(&files, &kinds, ids()).unwrap(), kinds);
    for (key, before) in &files {
        assert_eq!(write_kind(key, None, &kinds, Some(before)).as_ref(), Some(before));
    }
}

#[test]
fn a_file_is_read_by_people() {
    let files = written(&nursery()).remove(&key("types/variety")).unwrap();
    let kind = r#"works = ["agents/penna"]

[[property]]
name = "Stock"
field = "stock"
was = ["left"]
type = "number"
unit = "g"
min = 0

[[property]]
name = "Germination"
field = "germination"
type = "number"
unit = "%"
max = 100

[[property]]
name = "Good"
field = "good"
unit = "g"
formula = "Stock * Germination / 100"

[[property]]
field = "state"
type = "status"
choices = [{ word = "Growing", was = ["Grows"] }, "Sold"]
means = "status"
needed = true

[[property]]
name = "Batches"
field = "batches"
unit = "g"
from = { kind = "types/batch", through = "variety", how = "sum", field = "weight", only = { all = [{ property = "state", test = "is", choice = "Ready" }, { not = { property = "weight", test = "under", value = "5" } }] } }

[[property]]
name = "Looks after it"
field = "looks_after_it"
type = "who"
"#;
    let rules = r#"[[rule]]
says = "When little is left, order again"
when = { property = "stock", becomes = "under", value = "100" }
then = { task = "Order seeds", for = { property = "looks_after_it" } }

[[rule]]
says = "Ana likes these"
on = false

[[rule]]
says = "Tell Ana about quiet ones"
when = { quiet_days = 30 }
then = { tell = "Nobody looked at it", for = "people/ana" }

[[check]]
says = "Germination is at most 100"
holds = "Germination <= 100"
"#;
    assert_eq!(files.kind, kind);
    assert_eq!(files.rules, rules);
}

/// The folder goes to another space, or into a plugin.
#[test]
fn no_id_and_nothing_of_the_space_is_in_a_file() {
    let kinds = nursery();
    let files = written(&kinds);
    for both in files.values() {
        for id in ["p-", "c-1", "b-1", "s-1", "k-1", "v-1", "a-page", "\"old\"", "Lost", "Nursery"] {
            assert!(!both.kind.contains(id) && !both.rules.contains(id), "{id} in {both:?}");
        }
    }
    // In an empty space it says the same again, with ids of that space.
    let there = read_kinds(&files, &Kinds::new(), ids()).unwrap();
    assert_eq!(written(&there), files);
}

#[test]
fn a_kind_with_factkeep_names_what_comes_with_it() {
    let project = key("types/project");
    let does = json!([{"id": "s-1", "words": "Tell Ana before the end", "on": true, "rule": {
        "when": {"before": {"property": "project_until", "days": 3}},
        "then": {"tell": {"words": "It ends soon", "for": {"property": "looked_after_by"}}}}}]);
    let own = collection(json!({"format": 3, "kind": {"does": does}}));
    let kinds: Kinds = [(project.clone(), own)].into();
    let files = written(&kinds);
    assert_eq!(files[&project].kind, "");
    assert!(files[&project].rules.contains("days_before = 3"), "{files:?}");
    assert_eq!(read_kinds(&files, &kinds, ids()).unwrap(), kinds);
    // Whoever writes over one of its things keeps its id.
    let mut files = files;
    files.get_mut(&project).unwrap().kind =
        "[[property]]\nname = \"Until\"\nfield = \"until\"\nneeded = true\n".into();
    let field = whole(&project, &[])[1].field.clone();
    let text = &mut files.get_mut(&project).unwrap().kind;
    *text = text.replace("\"until\"", &format!("\"{field}\""));
    let read = read_kinds(&files, &kinds, ids()).unwrap();
    assert_eq!(read[&project].properties[0].id, "project_until");
}

#[test]
fn every_letter_comes_back() {
    let odd = "a \"b\" 'c' \\ # d\n{e} [f] = \u{202e}ü€\t''' \"\"\" 😀";
    let properties = json!([
        {"id": "1", "name": odd, "field": odd, "was": [odd, ""], "type": "choice",
         "choices": [{"id": "x", "word": odd}, {"id": "y", "word": "", "was": ["{z}"]}]},
        {"id": "2", "field": "{1}", "type": "number", "min": -1.5, "max": 18_446_744_073_709_551_615_u64},
        {"id": "3", "field": "true", "type": "number", "min": 1e300, "max": 2.0}
    ]);
    let rule = json!({"when": {"changes": {"property": "2"}}, "then": {"task": {"words": odd}}});
    let does = json!([{"id": "1", "words": odd, "on": true, "rule": rule}]);
    let one = collection(json!({"format": 3, "properties": properties, "kind": {"does": does}}));
    let kinds: Kinds = [(key("types/odd"), one)].into();
    let files = written(&kinds);
    assert_eq!(read_kinds(&files, &kinds, ids()).unwrap(), kinds, "{files:?}");
}

// What an agent changes in a file

#[test]
fn what_no_file_says_stays() {
    let after = changed(KindFiles::KIND, &[("unit = \"g\"\nmin", "unit = \"kg\"\nmin")]).unwrap();
    let mut wanted = variety();
    wanted.properties[0].unit = Some("kg".into());
    assert_eq!(after, wanted);
}

#[test]
fn another_name_and_another_word_are_the_same_property() {
    let name = changed(KindFiles::KIND, &[("name = \"Stock\"", "name = \"On the shelf\"")]).unwrap();
    let mut wanted = variety();
    wanted.properties[0].name = Some("On the shelf".into());
    // The formula still says Stock in the file, and means the same property.
    assert_eq!(name, wanted);

    let word = [("field = \"stock\"\nwas = [\"left\"]", "field = \"grams\"\nwas = [\"left\", \"stock\"]")];
    let word = changed(KindFiles::KIND, &word).unwrap();
    let mut wanted = variety();
    wanted.properties[0].field = "grams".into();
    wanted.properties[0].was.push("stock".into());
    assert_eq!(word, wanted);

    let choice = changed(KindFiles::KIND, &[("\"Sold\"", "{ word = \"Gone\", was = [\"Sold\"] }")]).unwrap();
    let choice = &choice.properties[4].choices[2];
    assert_eq!(
        (choice.id.as_str(), choice.word.as_str(), &choice.was[..]),
        ("c-2", "Gone", &["Sold".into()][..])
    );
}

#[test]
fn what_is_new_gets_an_id_and_what_is_gone_is_kept_as_removed() {
    let new = "[[property]]\nname = \"Bed number\"\ntype = \"number\"\n\n[[property]]\nfield = \"state\"";
    let after =
        changed(KindFiles::KIND, &[("[[property]]\nfield = \"state\"", new), ("\"Sold\"", "\"New\"")]);
    let after = after.unwrap();
    let bed = after.properties.iter().find(|one| one.field == "bed_number").unwrap();
    assert!(bed.id.starts_with("new-") && bed.called() == "Bed number", "{bed:?}");
    let state = after.properties.iter().find(|one| one.id == "p-4").unwrap();
    let choices: Vec<_> = state.choices.iter().map(|one| (one.word.as_str(), one.removed)).collect();
    assert!(choices.contains(&("Sold", true)) && choices.contains(&("New", false)), "{choices:?}");

    let gone = changed(
        KindFiles::KIND,
        &[("[[property]]\nname = \"Looks after it\"\nfield = \"looks_after_it\"\ntype = \"who\"\n", "")],
    );
    // The rule names it, so the file with the rules is wrong now.
    let problem = gone.unwrap_err();
    assert_eq!((problem.file, problem.line), (KindFiles::RULES, Some(4)));
    assert!(problem.why.contains("looks_after_it"), "{problem}");
}

#[test]
fn what_was_taken_off_can_come_back_with_its_id() {
    let after = changed(
        KindFiles::KIND,
        &[("\"Sold\"]", "\"Sold\", \"Lost\"]"), ("field = \"state\"", "field = \"state\"\nwas = []")],
    );
    let after = after.unwrap();
    let lost = after.properties[4].choices.iter().find(|one| one.word == "Lost").unwrap();
    assert_eq!((lost.id.as_str(), lost.removed), ("c-9", false));
}

/// A yes hangs on the id, so another sentence must not get the id of one that is gone.
#[test]
fn a_sentence_keeps_its_id_by_its_words_or_by_its_rule() {
    let words = changed(KindFiles::RULES, &[("When little is left, order again", "Order in time")]).unwrap();
    assert_eq!((words.kind.does[0].id.as_str(), words.kind.does[0].words.as_str()), ("s-1", "Order in time"));
    let rule = changed(KindFiles::RULES, &[("value = \"100\"", "value = \"50\"")]).unwrap();
    assert_eq!(rule.kind.does[0].id, "s-1");
    assert_ne!(rule.kind.does[0].rule, variety().kind.does[0].rule);
    let both = [("When little is left, order again", "Order in time"), ("value = \"100\"", "value = \"50\"")];
    let both = changed(KindFiles::RULES, &both).unwrap();
    assert!(both.kind.does[0].id.starts_with("new-"), "{both:?}");
    let note = changed(KindFiles::RULES, &[("Ana likes these", "Ben likes these")]).unwrap();
    assert!(note.kind.does[1].id.starts_with("new-"), "two notes have no rule that could be the same");
}

#[test]
fn a_new_formula_waits_for_its_unit_and_its_type() {
    let after = changed(KindFiles::KIND, &[("Stock * Germination / 100", "Stock * 2")]).unwrap();
    let good = &after.properties[3];
    assert_eq!((good.id.as_str(), good.formula.as_deref(), good.kind), ("p-3", Some("Stock * 2"), None));
    // `settled` makes of it what is stored.
    let all = |kinds: &Kinds, at: &str| whole(&key(at), &kinds[&key(at)].properties);
    let kinds = nursery();
    let batch = (key("types/batch"), all(&kinds, "types/batch"));
    let batch = crate::KindOf { key: &batch.0, called: "Batch", properties: &batch.1, checks: &[] };
    let at = key("types/variety");
    let one = crate::KindOf {
        key: &at,
        called: "Variety",
        properties: &after.properties,
        checks: &after.kind.checks,
    };
    let settled = crate::settled(one, &[batch]).unwrap();
    assert_eq!(settled.properties[3].formula.as_deref(), Some("{p-1} * 2"));
    assert_eq!(settled.properties[3].kind, Some(FieldKind::Number));
}

/// Two names that change places must not turn a formula round.
#[test]
fn a_formula_after_two_names_changed_places_is_read_anew() {
    let swap = [
        ("name = \"Stock\"", "name = \"Neither\""),
        ("name = \"Germination\"", "name = \"Stock\""),
        ("name = \"Neither\"", "name = \"Germination\""),
    ];
    let after = changed(KindFiles::KIND, &swap).unwrap();
    assert_eq!(after.properties[3].formula.as_deref(), Some("Stock * Germination / 100"));
}

#[test]
fn a_new_kind_and_one_that_adds_it_up_come_together() {
    let kinds = nursery();
    let mut files = written(&kinds);
    let order = "[[property]]\nname = \"Variety\"\ntype = \"page\"\nto = \"types/variety\"\n\n[[property]]\nname = \"Grams\"\ntype = \"number\"\nunit = \"g\"\n";
    files.insert(key("types/order"), KindFiles { kind: order.into(), rules: String::new() });
    let sum = "\n[[property]]\nname = \"Ordered\"\nfrom = { kind = \"types/order\", through = \"variety\", how = \"sum\", field = \"grams\" }\n";
    files.get_mut(&key("types/variety")).unwrap().kind.push_str(sum);
    let after = read_kinds(&files, &kinds, ids()).unwrap();
    let grams = &after[&key("types/order")].properties[1];
    let from = after[&key("types/variety")].properties.last().unwrap().from.clone().unwrap();
    assert_eq!(
        (from.field.as_ref(), from.through.as_str()),
        (Some(&grams.id), after[&key("types/order")].properties[0].id.as_str())
    );
}

// What is wrong

/// Scenario: space-code: One part does not fit
#[test]
fn a_problem_names_the_file_and_the_line() {
    let kind = |from: &str, to: &str| changed(KindFiles::KIND, &[(from, to)]).unwrap_err();
    let cases = [
        (kind("min = 0", "least = 0"), 9, "least"),
        (kind("min = 0", "min = \"none\""), 9, "number"),
        (kind("min = 0", "min = inf"), 9, "number"),
        (
            kind("field = \"germination\"\ntype = \"number\"", "field = \"germination\"\ntype = \"numbr\""),
            14,
            "numbr",
        ),
        (kind("field = \"germination\"", "field = \"stock\""), 13, "twice"),
        (kind("through = \"variety\"", "through = \"varieties\""), 35, "varieties"),
        (kind("choice = \"Ready\"", "choice = \"Redy\""), 35, "Redy"),
        (kind("kind = \"types/batch\"", "kind = \"types/bach\""), 35, "types/bach"),
        (kind("means = \"status\"", "means = \"stat\""), 28, "stat"),
        (kind("needed = true", "needed = 1"), 29, "true or false"),
        (kind("unit = \"g\"\nmin = 0", "unit = \"g\nmin = 0"), 8, ""),
        (kind("works = [", "[more]\nworks = ["), 1, "more"),
    ];
    for (problem, line, word) in cases {
        assert_eq!((problem.file, problem.line), (KindFiles::KIND, Some(line)), "{problem}");
        assert!(problem.why.contains(word), "{problem}");
        assert!(problem.to_string().starts_with("`types/variety/kind.toml`, line "), "{problem}");
    }
    let rules = |from: &str, to: &str| changed(KindFiles::RULES, &[(from, to)]).unwrap_err();
    let cases = [
        (rules("property = \"stock\"", "property = \"stok\""), 3, "stok"),
        (rules("quiet_days = 30", "quiet_days = -3"), 12, "quiet_days"),
        (rules("quiet_days = 30", "days = 30"), 12, "days"),
        (rules("quiet_days = 30", "quiet_days = 30, approved = true"), 12, "one"),
        (rules("for = \"people/ana\"", "for = 3"), 13, "for"),
        (rules("then = { tell = \"Nobody looked at it\", for = \"people/ana\" }\n", ""), 10, "then"),
        (rules("says = \"Ana likes these\"\n", ""), 6, "says"),
    ];
    for (problem, line, word) in cases {
        assert_eq!((problem.file, problem.line), (KindFiles::RULES, Some(line)), "{problem}");
        assert!(problem.why.contains(word), "{problem}");
    }
}

/// The words of the files are those that are stored, so a new one in the contract is not forgotten here.
#[test]
fn the_files_know_every_word_of_the_contract() {
    let known = |error: serde_json::Error| {
        let error = error.to_string();
        let words: Vec<String> = error.split('`').skip(3).step_by(2).map(str::to_owned).collect();
        assert!(words.len() > 3, "{error}");
        words
    };
    let nothing = "\"-\"";
    assert_eq!(
        known(serde_json::from_str::<FieldKind>(nothing).unwrap_err()),
        reading::KINDS.map(FieldKind::word)
    );
    assert_eq!(
        known(serde_json::from_str::<Test>(nothing).unwrap_err()),
        reading::TESTS.map(writing::test_word)
    );
    assert_eq!(known(serde_json::from_str::<Means>(nothing).unwrap_err()), reading::MEANS.map(Means::word));
}

// Comments

const COMMENTED: &str = r#"# The varieties of the nursery.
# Ana looks after this file.

works = ["agents/penna"] # Penna counts the bags

# ---- What we count ----

# Weighed each Monday
[[property]] # the shelf
name = "Stock"   # not the cellar
field = "stock"
was = ["left"]
type = "number"
# Grams, because the scale shows them
unit = "g"
min = 0

[[property]]
name = "Germination"
field = "germination"
type = "number"
unit = "%"
max = 100
[[property]]
name = "Good"
field = "good"
unit = "g"
formula = "Stock * Germination / 100" # see the handbook

[[property]]
field = "state"
type = "status"
choices = [
    # in the beds
    { word = "Growing", was = ["Grows"] },
    "Sold", # the end
]
means = "status"
needed = true

[[property]]
name = "Batches"
field = "batches"
unit = "g"

[property.from]
kind = "types/batch" # the bags
through = "variety"
how = "sum"
field = "weight"
only.all = [{ property = "state", test = "is", choice = "Ready" }, { not = { property = "weight", test = "under", value = "5" } }]

[[property]]
name = "Looks after it"
type = "who"
# That is all.
"#;

fn commented() -> KindFiles {
    KindFiles { kind: COMMENTED.into(), ..written(&nursery()).remove(&key("types/variety")).unwrap() }
}

/// The file after somebody changed the kind in the app.
fn after(change: impl FnOnce(&mut Collection)) -> (String, Kinds) {
    let mut kinds = nursery();
    let at = key("types/variety");
    change(kinds.get_mut(&at).unwrap());
    let files = write_kind(&at, None, &kinds, Some(&commented())).unwrap();
    let mut all = written(&kinds);
    all.insert(at, files.clone());
    assert_eq!(read_kinds(&all, &kinds, ids()).unwrap(), kinds, "{}", files.kind);
    (files.kind, kinds)
}

#[test]
fn a_file_in_the_hand_of_its_writer_is_left_as_it_is() {
    assert_eq!(after(|_| {}).0, COMMENTED);
}

/// Scenario: space-code: Changed in the app
#[test]
fn a_change_in_the_app_changes_one_line_and_no_comment() {
    let (name, _) = after(|one| one.properties[0].name = Some("In stock".into()));
    let line = "name = \"In stock\"   # not the cellar";
    // The formula names it, so it has the new name there.
    let wanted = COMMENTED.replace("name = \"Stock\"   # not the cellar", line);
    assert_eq!(name, wanted.replace("\"Stock * Germination / 100\"", "\"In stock * Germination / 100\""));

    let (unit, _) = after(|one| one.properties[0].unit = Some("kg".into()));
    assert_eq!(unit, COMMENTED.replacen("unit = \"g\"", "unit = \"kg\"", 1));

    let (sum, _) = after(|one| one.properties[5].from.as_mut().unwrap().how = AddUp::Largest);
    assert_eq!(sum, COMMENTED.replace("how = \"sum\"", "how = \"largest\""));
}

fn comments(text: &str) -> Vec<&str> {
    let mut all: Vec<&str> =
        text.lines().filter_map(|line| line.split_once('#')).map(|(_, words)| words.trim()).collect();
    all.sort_unstable();
    all
}

#[test]
fn comments_stay_when_things_come_go_and_change_places() {
    let choice = |id: &str, word: &str| Choice { id: id.into(), word: word.into(), ..Default::default() };
    let (more, _) = after(|one| one.properties[4].choices.push(choice("c-3", "Eaten")));
    assert_eq!(
        more,
        COMMENTED.replace("    \"Sold\", # the end\n", "    \"Sold\", # the end\n    \"Eaten\",\n")
    );
    let (fewer, _) = after(|one| one.properties[4].choices[2].removed = true);
    assert_eq!(comments(&fewer), comments(COMMENTED), "{fewer}");
    let (turned, _) = after(|one| one.properties[4].choices.swap(0, 2));
    assert_eq!(comments(&turned), comments(COMMENTED), "{turned}");

    let (order, _) = after(|one| one.properties.swap(0, 3));
    assert_eq!(comments(&order), comments(COMMENTED), "{order}");
    assert!(
        order.starts_with("# The varieties of the nursery.\n# Ana looks after this file.\n\nworks"),
        "{order}"
    );

    // What stands right above a thing belongs to it and goes with it. What stands apart stays.
    let (gone, _) = after(|one| {
        one.properties[0].removed = true;
        one.properties[3].formula = Some("{p-2} * 2".into());
        one.properties[3].unit = Some("%".into());
        one.kind.does[0].rule = None;
    });
    assert!(gone.contains("# ---- What we count ----") && !gone.contains("Weighed each Monday"), "{gone}");
    let (nobody, _) = after(|one| one.kind.works.clear());
    assert!(
        nobody.starts_with("# The varieties of the nursery.\n# Ana looks after this file.\n\n"),
        "{nobody}"
    );
}

#[test]
fn a_new_property_stands_at_its_place() {
    let bed = Property {
        id: "p-9".into(),
        field: "bed".into(),
        kind: Some(FieldKind::Words),
        ..Property::default()
    };
    let (first, _) = after(|one| one.properties.insert(0, bed.clone()));
    assert_eq!(comments(&first), comments(COMMENTED), "{first}");
    let place = |text: &str, word: &str| text.find(&format!("field = \"{word}\"")).unwrap();
    assert!(place(&first, "bed") < place(&first, "stock"), "{first}");
    let (middle, _) = after(|one| one.properties.insert(3, bed.clone()));
    assert!(
        middle.contains(
            "max = 100\n\n[[property]]\nfield = \"bed\"\ntype = \"words\"\n[[property]]\nname = \"Good\""
        ),
        "{middle}"
    );
    let (last, _) = after(|one| one.properties.push(bed));
    assert!(
        last.ends_with("type = \"who\"\n\n[[property]]\nfield = \"bed\"\ntype = \"words\"\n# That is all.\n"),
        "{last}"
    );
}

#[test]
fn a_file_that_is_only_a_comment_keeps_it() {
    let kinds = nursery();
    let at = key("types/variety");
    let before = KindFiles { rules: "# Nothing yet\n".into(), ..commented() };
    let files = write_kind(&at, None, &kinds, Some(&before)).unwrap();
    assert!(files.rules.starts_with("# Nothing yet\n\n[[rule]]\n"), "{}", files.rules);
    assert_eq!(files.kind, COMMENTED);
}

#[test]
fn a_file_with_the_line_ends_of_windows_can_be_changed() {
    let mut kinds = nursery();
    let at = key("types/variety");
    let text = COMMENTED.replace('\n', "\r\n");
    let before = KindFiles { kind: text.clone(), ..commented() };
    assert_eq!(write_kind(&at, None, &kinds, Some(&before)).unwrap().kind, text);
    kinds.get_mut(&at).unwrap().properties[0].unit = Some("kg".into());
    let now = write_kind(&at, None, &kinds, Some(&before)).unwrap();
    assert_eq!(comments(&now.kind), comments(COMMENTED));
    let mut all = written(&kinds);
    all.insert(at, now);
    assert_eq!(read_kinds(&all, &kinds, ids()).unwrap(), kinds);
}

// Random kinds

/// Numbers that are the same in each run.
struct Dice(u64);

impl Dice {
    fn below(&mut self, most: usize) -> usize {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(self.0 >> 40).unwrap() % most
    }

    fn often(&mut self) -> bool {
        self.below(3) == 0
    }

    fn word(&mut self, number: usize) -> String {
        let all = ["Stock", "in the bed", "a # b", "\"so\"", "ü-€", "x.y", "[z]", "{w", "1", "true"];
        format!("{} {number}", all[self.below(all.len())])
    }

    fn property(&mut self, id: usize) -> Property {
        let kind = reading::KINDS[self.below(reading::KINDS.len())];
        let number = |dice: &mut Self| json!([0, -3, 2.5, 1e20])[dice.below(4)].clone();
        let mut one = json!({"id": format!("p{id}"), "field": self.word(id)});
        let mut put = |name: &str, value: serde_json::Value| {
            drop(one.as_object_mut().unwrap().insert(name.into(), value))
        };
        if self.often() {
            put("name", json!(self.word(id + 100)));
        }
        if self.often() {
            put("was", json!([self.word(id + 200), self.word(id + 300)]));
        }
        if !self.often() {
            put("type", json!(kind));
        }
        if self.often() {
            let choice = |dice: &mut Self, at: usize| {
                let was = if dice.often() { vec![dice.word(at + 50)] } else { Vec::new() };
                json!({"id": format!("c{at}"), "word": dice.word(at), "was": was, "removed": dice.often()})
            };
            let many = self.below(5);
            put("choices", (0..many).map(|at| choice(self, at)).collect());
        }
        if self.often() {
            put("other_side", json!(self.word(7)));
        }
        if self.often() {
            put("means", json!(reading::MEANS[self.below(reading::MEANS.len())]));
        }
        if self.often() {
            put("to", json!({"key": "types/other"}));
        }
        if self.often() {
            put("unit", json!("EUR/h"));
        }
        if self.often() {
            let least = number(self);
            put("min", least);
        }
        if self.often() {
            let most = number(self);
            put("max", most);
        }
        put("only_one", json!(self.often()));
        put("needed", json!(self.often()));
        put("removed", json!(self.often()));
        serde_json::from_value(one).unwrap()
    }

    fn kind(&mut self) -> Collection {
        let many = 1 + self.below(6);
        let properties: Vec<Property> = (0..many).map(|id| self.property(id)).collect();
        let some = |dice: &mut Self| format!("p{}", dice.below(many));
        // Two sentences sometimes have the same words.
        let sentence = |dice: &mut Self, at: usize| {
            let property = some(dice);
            let test = reading::TESTS[dice.below(reading::TESTS.len())];
            let when = [
                json!({"becomes": {"property": property, "test": test, "value": dice.word(3)}}),
                json!({"changes": {"property": property}}),
                json!({"before": {"property": property, "days": dice.below(9)}}),
                json!("approved"),
                json!({"quiet": {"days": 1 + dice.below(9)}}),
            ];
            let whom =
                [json!({"property": some(dice)}), json!({"is": "agents/penna"})][dice.below(2)].clone();
            let then = [
                json!({"task": {"words": dice.word(4)}}),
                json!({"task": {"words": dice.word(4), "for": whom}}),
                json!({"tell": {"words": dice.word(4), "for": whom}}),
            ];
            let mut one = json!({"id": format!("s{at}"), "words": dice.word(at / 2), "on": dice.often()});
            if dice.often() {
                one["rule"] = json!({"when": when[dice.below(5)], "then": then[dice.below(3)]});
            }
            one
        };
        let does: Vec<_> = (0..self.below(5)).map(|at| sentence(self, at)).collect();
        let checks: Vec<_> = (0..self.below(3))
            .map(|at| json!({"id": format!("k{at}"), "words": self.word(at), "holds": format!("not empty({{{}}})", some(self))}))
            .collect();
        let works = if self.often() { json!(["agents/penna", "agents/ben"]) } else { json!([]) };
        let kind = json!({"does": does, "checks": checks, "works": works});
        Collection { properties, ..collection(json!({"format": 4, "kind": kind})) }
    }
}

/// Scenario: space-code: There and back
#[test]
fn random_kinds_come_back_and_keep_their_comments() {
    let at = key("types/one");
    for seed in 0..2_000 {
        let mut dice = Dice(seed);
        let one = dice.kind();
        let kinds: Kinds = [(at.clone(), one.clone()), (key("types/other"), dice.kind())].into();
        let files = written(&kinds);
        assert_eq!(read_kinds(&files, &kinds, ids()).unwrap(), kinds, "{seed}: {files:#?}");

        // Somebody writes a comment over each part, and then a person changes one thing in the app.
        let parts = files[&at].kind.matches("[[property]]\n").count();
        let mut text = files[&at].kind.clone();
        for number in (0..parts).rev() {
            let (place, _) = text.match_indices("[[property]]\n").nth(number).unwrap();
            text.insert_str(place, &format!("# note {number}\n"));
        }
        let before = KindFiles { kind: text, rules: files[&at].rules.clone() };
        assert_eq!(write_kind(&at, None, &kinds, Some(&before)).as_ref(), Some(&before), "{seed}");
        let live: Vec<usize> =
            (0..one.properties.len()).filter(|place| !one.properties[*place].removed).collect();
        let mut now = one.clone();
        if let Some(place) = live.get(dice.below(live.len().max(1))) {
            let changed = &mut now.properties[*place];
            match dice.below(4) {
                0 => changed.name = Some("Quite new".into()),
                1 => changed.unit = Some("kg".into()),
                2 => changed.choices.clear(),
                _ => changed.needed = !changed.needed,
            }
        }
        if dice.often() {
            now.properties.reverse();
        }
        if dice.often() {
            let new = Property { id: "p99".into(), field: "quite_new".into(), ..Property::default() };
            now.properties.insert(dice.below(now.properties.len() + 1), new);
        }
        if dice.often() {
            now.kind.does.reverse();
        }
        let kinds: Kinds =
            [(at.clone(), now), (key("types/other"), kinds[&key("types/other")].clone())].into();
        let after = write_kind(&at, None, &kinds, Some(&before)).unwrap();
        let notes = after.kind.lines().filter(|line| line.starts_with("# note ")).count();
        assert_eq!(notes, parts, "{seed}: {}", after.kind);
        let mut all = written(&kinds);
        all.insert(at.clone(), after.clone());
        assert_eq!(read_kinds(&all, &kinds, ids()).unwrap(), kinds, "{seed}: {}", after.kind);
    }
}

#[test]
fn a_broken_file_is_refused_and_never_a_crash() {
    let kinds = nursery();
    let files = written(&kinds);
    let at = key("types/variety");
    let mut dice = Dice(7);
    for _ in 0..3_000 {
        let mut broken = files.clone();
        let both = broken.get_mut(&at).unwrap();
        let text = if dice.often() { &mut both.rules } else { &mut both.kind };
        let mut letters: Vec<char> = text.chars().collect();
        for _ in 0..=dice.below(3) {
            let place = dice.below(letters.len());
            match dice.below(3) {
                0 => drop(letters.remove(place)),
                1 => letters.insert(place, ['"', '[', '=', '\n', '{', '#', '\u{0}'][dice.below(7)]),
                _ => letters.truncate(place.max(1)),
            }
        }
        *text = letters.into_iter().collect();
        let both = both.clone();
        if let Err(problem) = read_kinds(&broken, &kinds, ids()) {
            assert!(!problem.why.is_empty());
        }
        let anew = write_kind(&at, None, &kinds, Some(&both)).unwrap();
        let mut all = files.clone();
        all.insert(at.clone(), anew);
        assert_eq!(read_kinds(&all, &kinds, ids()).unwrap(), kinds, "{both:?}");
    }
}

// What is closed to whoever reads

/// The nursery for somebody who may read neither the batches nor who Ana and Penna are.
fn some_closed(address: &Key) -> bool {
    !["types/batch", "people/ana", "agents/penna"].contains(&address.as_str())
}

fn seen() -> (Kinds, BTreeMap<Key, KindFiles>) {
    let seen = kinds_as_seen(&nursery(), some_closed);
    let files = written(&seen);
    (seen, files)
}

/// What is stored after these words changed in a file of somebody who does not see all.
fn handed_in(file: &str, from: &str, to: &str) -> Result<Collection, FileProblem> {
    let (seen, mut files) = seen();
    let variety = key("types/variety");
    let both = files.get_mut(&variety).unwrap();
    let text = if file == KindFiles::KIND { &mut both.kind } else { &mut both.rules };
    assert_eq!(text.matches(from).count(), 1, "{from} in\n{text}");
    *text = text.replace(from, to);
    let read = read_kinds(&files, &seen, ids())?;
    let mut all = with_closed(read, &files, &nursery(), some_closed)?;
    Ok(all.remove(&variety).unwrap())
}

/// Scenario: space-code: What the agent may not read
/// Scenario: space-code: Something closed inside a kind that the agent may read
#[test]
fn what_is_closed_is_named_in_the_same_words() {
    let (_, files) = seen();
    assert_eq!(files.keys().map(Key::as_str).collect::<Vec<_>>(), ["types/variety"]);
    let both = &files[&key("types/variety")];
    for line in
        ["works = [\"something here is closed to you\"]", "from = \"something here is closed to you\""]
    {
        assert!(both.kind.lines().any(|one| one == line), "{line} in\n{}", both.kind);
    }
    assert!(both.rules.contains("for = \"something here is closed to you\" }"), "{}", both.rules);
    for word in ["batch\"", "people/", "agents/", "sys/", "weight", "Ready", "sum"] {
        assert!(!both.kind.contains(word) && !both.rules.contains(word), "{word} in {both:?}");
    }
}

/// Scenario: space-code: Something closed inside a kind that the agent may read
#[test]
fn what_is_closed_stays_when_the_rest_changes() {
    let after = handed_in(KindFiles::KIND, "max = 100", "max = 90").unwrap();
    let mut wanted = variety();
    wanted.properties[2].max = Some(90.into());
    assert_eq!(after, wanted);
    // Another name for the property, and another place for the rule.
    let after = handed_in(KindFiles::KIND, "name = \"Batches\"", "name = \"All batches\"").unwrap();
    assert_eq!(after.properties[5].from, variety().properties[5].from);
    let after = handed_in(KindFiles::RULES, "quiet_days = 30", "quiet_days = 60").unwrap();
    assert_eq!(
        after.kind.does[2].rule.as_ref().unwrap().then,
        variety().kind.does[2].rule.as_ref().unwrap().then
    );
}

/// Scenario: space-code: Somebody edits the closed line
#[test]
fn a_closed_line_is_neither_edited_nor_taken_out() {
    let closed = "\"something here is closed to you\"";
    let whole = format!("name = \"Batches\"\nfield = \"batches\"\nunit = \"g\"\nfrom = {closed}\n");
    let rule = format!("then = {{ tell = \"Nobody looked at it\", for = {closed} }}");
    let tell = "says = \"Tell Ana about quiet ones\"\n";
    let (_, files) = seen();
    let both = &files[&key("types/variety")];
    let line = |text: &str, part: &str| Some(text.lines().position(|line| line.contains(part)).unwrap() + 1);
    let from = line(&both.kind, "from = ");
    let then = line(&both.rules, "Nobody looked");
    let cases = [
        (KindFiles::KIND, format!("works = [{closed}]"), "works = []".into(), Some(1), "works"),
        (KindFiles::KIND, format!("works = [{closed}]\n"), String::new(), None, "works"),
        (
            KindFiles::KIND,
            format!("works = [{closed}]"),
            format!("works = [{closed}, {closed}]"),
            Some(1),
            "works",
        ),
        (
            KindFiles::KIND,
            format!("from = {closed}"),
            "formula = \"Stock\"".into(),
            from.map(|at| at - 4),
            "Batches",
        ),
        (KindFiles::KIND, format!("[[property]]\n{whole}"), String::new(), None, "Batches"),
        // Nothing closed stood here.
        (
            KindFiles::KIND,
            "type = \"who\"".into(),
            format!("type = \"page\"\nto = {closed}"),
            from.map(|at| at + 6),
            "to",
        ),
        (
            KindFiles::RULES,
            rule.clone(),
            "then = { tell = \"Nobody looked at it\", for = \"people/ben\" }".into(),
            then,
            "quiet ones",
        ),
        (
            KindFiles::RULES,
            format!("[[rule]]\n{tell}when = {{ quiet_days = 30 }}\n{rule}\n"),
            String::new(),
            None,
            "quiet ones",
        ),
        (
            KindFiles::RULES,
            format!("{tell}when = {{ quiet_days = 30 }}\n{rule}"),
            tell.into(),
            then.map(|at| at - 3),
            "quiet ones",
        ),
    ];
    for (file, from, to, line, part) in cases {
        let problem = handed_in(file, &from, &to).unwrap_err();
        assert_eq!((problem.file, problem.line), (file, line), "{from} -> {to}: {problem}");
        assert!(problem.why.contains(part), "{part} in {problem}");
        for word in ["types/batch", "Batch.", "ana", "penna", "sys/"] {
            assert!(!problem.to_string().contains(word), "{word} in {problem}");
        }
    }
}

#[test]
fn whoever_reads_all_sees_nothing_closed() {
    let kinds = nursery();
    assert_eq!(kinds_as_seen(&kinds, |_| true), kinds);
    assert_eq!(with_closed(kinds.clone(), &written(&kinds), &kinds, |_| true).unwrap(), kinds);
}

// The title

#[test]
fn the_title_stands_first_and_changes_alone() {
    let (kinds, at) = (nursery(), key("types/variety"));
    let first = write_kind(&at, Some("Variety"), &kinds, None).unwrap();
    assert!(first.kind.starts_with("title = \"Variety\"\nworks = "), "{}", first.kind);
    assert_eq!(first.title().as_deref(), Some("Variety"));
    let before = KindFiles { kind: format!("# Ours\n\n{}", first.kind), ..first };
    assert_eq!(write_kind(&at, Some("Variety"), &kinds, Some(&before)).as_ref(), Some(&before));
    let after = write_kind(&at, Some("Sort \"a\""), &kinds, Some(&before)).unwrap();
    assert_eq!(after.title().as_deref(), Some("Sort \"a\""));
    assert!(after.kind.starts_with("# Ours\n\ntitle = "), "{}", after.kind);
    let read = read_kinds(&[(at.clone(), after)].into(), &kinds, ids()).unwrap();
    assert_eq!(read[&at], kinds[&at]);
    let wrong = KindFiles { kind: "title = 3".into(), rules: String::new() };
    assert_eq!(read_kinds(&[(at, wrong)].into(), &kinds, ids()).unwrap_err().line, Some(1));
}

// All kinds together

/// What would be stored after these changes of the files.
fn checked(changes: &[(&str, &str, &str, &str)]) -> Result<Kinds, FileProblem> {
    let kinds = nursery();
    let mut files = written(&kinds);
    for (kind, file, from, to) in changes {
        let both = files.get_mut(&key(kind)).unwrap();
        let text = if *file == KindFiles::KIND { &mut both.kind } else { &mut both.rules };
        assert_eq!(text.matches(from).count(), 1, "{from} in\n{text}");
        *text = text.replace(from, to);
    }
    let read = read_kinds(&files, &kinds, ids()).unwrap();
    checked_kinds(read, &files, &kinds, |key| key.to_string())
}

const GRAMS: &str = "field = \"weight\"\ntype = \"number\"\nunit = \"g\"";

#[test]
fn what_nobody_changed_passes_as_it_is() {
    assert_eq!(checked(&[]).unwrap(), nursery());
}

#[test]
fn a_new_formula_gets_its_type_and_its_unit() {
    let double =
        ("types/variety", "kind.toml", "formula = \"Stock * Germination / 100\"", "formula = \"Stock * 2\"");
    let after = checked(&[double]).unwrap();
    let good = &after[&key("types/variety")].properties[3];
    assert_eq!(
        (good.formula.as_deref(), good.kind, good.unit.as_deref()),
        (Some("{p-1} * 2"), Some(FieldKind::Number), Some("g"))
    );
}

/// One of them alone is refused, and both together fit.
#[test]
fn two_kinds_change_together() {
    let batch = ("types/batch", "kind.toml", GRAMS, "field = \"weight\"\ntype = \"number\"\nunit = \"kg\"");
    let sum = (
        "types/variety",
        "kind.toml",
        "field = \"batches\"\nunit = \"g\"",
        "field = \"batches\"\nunit = \"kg\"",
    );
    assert!(checked(&[batch]).unwrap_err().why.contains("change both together"));
    let problem = checked(&[sum]).unwrap_err();
    assert_eq!(problem.key, key("types/variety"));
    assert!(problem.line.is_some() && problem.why.contains("Batches"), "{problem}");
    let after = checked(&[batch, sum]).unwrap();
    assert_eq!(after[&key("types/variety")].properties[5].unit.as_deref(), Some("kg"));
}

/// Scenario: space-code: One part does not fit
#[test]
fn what_does_not_fit_is_told_with_its_line() {
    let variety = "types/variety";
    let cases = [
        (
            "kind.toml",
            "formula = \"Stock * Germination / 100\"",
            "formula = \"Stock + Germination\"",
            "[[property]]\nname = \"Good\"",
            "Good",
        ),
        (
            "kind.toml",
            "type = \"who\"",
            "type = \"who\"\nmeans = \"amount\"",
            "[[property]]\nname = \"Looks after it\"",
            "amount",
        ),
        (
            "rules.toml",
            "becomes = \"under\", value = \"100\"",
            "becomes = \"under\", value = \"few\"",
            "[[rule]]\nsays = \"When little is left",
            "few",
        ),
        (
            "rules.toml",
            "holds = \"Germination <= 100\"",
            "holds = \"Germination\"",
            "[[check]]\nsays = \"Germination is at most",
            "yes or no",
        ),
    ];
    for (file, from, to, stands_at, says) in cases {
        let problem = checked(&[(variety, file, from, to)]).unwrap_err();
        let files = &written(&nursery())[&key(variety)];
        let text = if file == "kind.toml" { &files.kind } else { &files.rules };
        let first = text[..text.find(stands_at).unwrap()].matches('\n').count() + 1;
        let line = problem.line.unwrap();
        assert_eq!(problem.file, file);
        assert!((first..first + 5).contains(&line) && problem.why.contains(says), "{first}: {problem}");
    }
}

/// Nobody who does not see the batches can be told that something of theirs does not fit.
#[test]
fn a_closed_sum_is_no_fault() {
    let (seen, mut files) = seen();
    let text = &mut files.get_mut(&key("types/variety")).unwrap().kind;
    *text = text.replace("formula = \"Stock * Germination / 100\"", "formula = \"Stock + Batches\"");
    let read = read_kinds(&files, &seen, ids()).unwrap();
    let after = checked_kinds(read, &files, &seen, |key| key.to_string()).unwrap();
    assert_eq!(after[&key("types/variety")].properties[3].formula.as_deref(), Some("{p-1} + {p-5}"));
    let all = with_closed(after, &files, &nursery(), some_closed).unwrap();
    assert_eq!(all[&key("types/variety")].properties[5], variety().properties[5]);
}

/// Nor that a link leads to them.
#[test]
fn a_closed_link_is_no_fault() {
    let mut all = nursery();
    let first = json!({"id": "p-7", "field": "first", "type": "page", "to": {"key": "types/batch"}});
    let variety = all.get_mut(&key("types/variety")).unwrap();
    variety.properties.push(serde_json::from_value(first).unwrap());
    let seen = kinds_as_seen(&all, some_closed);
    let mut files = written(&seen);
    let text = &mut files.get_mut(&key("types/variety")).unwrap().kind;
    *text = text.replace("max = 100", "max = 90");
    let read = read_kinds(&files, &seen, ids()).unwrap();
    let after = checked_kinds(read, &files, &seen, |key| key.to_string()).unwrap();
    let after = with_closed(after, &files, &all, some_closed).unwrap();
    assert_eq!(after[&key("types/variety")].properties.last(), all[&key("types/variety")].properties.last());
}

// What differs

fn differences(change: impl FnOnce(&mut Kinds)) -> Vec<Difference> {
    let before = nursery();
    let mut after = nursery();
    change(&mut after);
    let named = |kinds: &'static Kinds| -> BTreeMap<Key, NamedKind<'static>> {
        let called = |key: &Key| match key.as_str() {
            "types/variety" => "Variety",
            "types/batch" => "Batch",
            _ => "Order",
        };
        kinds.iter().map(|(key, all)| (key.clone(), NamedKind { called: called(key), all })).collect()
    };
    let (before, after) = (Box::leak(Box::new(before)), Box::leak(Box::new(after)));
    kind_differences(&named(before), &named(after), |key| match key.as_str() {
        "people/ana" => "Ana".into(),
        "agents/penna" => "Penna".into(),
        other => other.into(),
    })
}

/// What differs after a change of the varieties, each with whether it must be looked at closely.
fn told(change: impl FnOnce(&mut Collection)) -> Vec<(String, bool)> {
    let all = differences(|kinds| change(kinds.get_mut(&key("types/variety")).unwrap()));
    all.into_iter().map(|one| (one.says, one.look)).collect()
}

fn one_line(change: impl FnOnce(&mut Collection)) -> (String, bool) {
    let mut all = told(change);
    assert_eq!(all.len(), 1, "{all:?}");
    all.remove(0)
}

#[test]
fn nothing_differs_if_nobody_changed_anything() {
    assert_eq!(differences(|_| {}), []);
}

#[test]
fn what_is_closed_is_told_as_closed() {
    let before = kinds_as_seen(&nursery(), some_closed);
    let mut after = before.clone();
    let rule = after.get_mut(&key("types/variety")).unwrap().kind.does[2].rule.as_mut().unwrap();
    rule.when = When::Quiet { days: 60 };
    let named = |kinds: &'static Kinds| -> BTreeMap<Key, NamedKind<'static>> {
        kinds.iter().map(|(key, all)| (key.clone(), NamedKind { called: "Variety", all })).collect()
    };
    let (before, after) = (Box::leak(Box::new(before)), Box::leak(Box::new(after)));
    let all = kind_differences(&named(before), &named(after), ToString::to_string);
    assert_eq!(all.len(), 1, "{all:?}");
    assert!(all[0].says.contains(CLOSED) && !all[0].says.contains("sys/"), "{all:?}");
}

/// Scenario: space-code: The yes
#[test]
fn a_new_kind_says_what_its_pages_have() {
    let order = collection(json!({"format": 3, "properties": [
        {"id": "1", "name": "Supplier", "field": "supplier", "type": "page", "to": {"key": "types/batch"}},
        {"id": "2", "name": "Amount", "field": "amount", "type": "number", "unit": "g", "needed": true},
        {"id": "3", "name": "Status", "field": "page_status", "type": "status",
         "choices": [{"id": "a", "word": "Open"}, {"id": "b", "word": "Came"}]}],
        "kind": {"does": [{"id": "s", "words": "Say when it came", "on": true, "rule": {
            "when": {"becomes": {"property": "3", "test": "is", "value": "Came"}},
            "then": {"tell": {"words": "It is here", "for": {"is": "people/ana"}}}}}]}}));
    let all = differences(|kinds| drop(kinds.insert(key("types/order"), order)));
    assert_eq!(all.len(), 2, "{all:?}");
    assert_eq!((all[0].how, all[0].look), (Differs::New, false));
    assert_eq!(all[0].says, "A new kind: Order, with Supplier, Amount and Status.");
    assert_eq!(
        all[0].more,
        [
            "Supplier: it is a link to a page, and it leads to pages of the kind Batch (types/batch).",
            "Amount: it is a number, its unit is g, and every page needs it.",
            "Status: it is one of a few that say how far something is, and one can choose Open and Came.",
        ]
    );
    assert_eq!((all[1].how, all[1].look), (Differs::New, true));
    assert_eq!(
        all[1].says,
        "A new rule of Order: “Say when it came”. What it does: When Status becomes Came: tell Ana (people/ana) “It is here”."
    );
}

#[test]
fn a_changed_property_says_what_was_and_what_is() {
    assert_eq!(
        one_line(|one| one.properties[0].name = Some("Seeds".into())),
        ("Variety: Stock is now called Seeds.".into(), false)
    );
    assert_eq!(
        one_line(|one| one.properties[4].choices[2].removed = true),
        ("Variety, state: one can no longer choose Sold.".into(), true)
    );
    assert_eq!(
        one_line(|one| one.properties[4].choices[2].word = "Gone".into()),
        ("Variety, state: the choice Sold is now called Gone.".into(), false)
    );
    assert_eq!(
        one_line(|one| one.properties[2].max = None).0,
        "Variety, Germination: it has no upper limit any more, and before it was 100."
    );
    let removed = told(|one| one.properties[6].removed = true);
    assert!(removed.contains(&("Variety no longer has Looks after it.".into(), true)), "{removed:?}");
}

#[test]
fn a_rule_is_told_by_what_it_does_and_not_by_what_it_says() {
    let value = |one: &mut Collection| {
        let rule = one.kind.does[0].rule.as_mut().unwrap();
        rule.when =
            serde_json::from_value(json!({"becomes": {"property": "p-1", "test": "under", "value": "1"}}))
                .unwrap();
    };
    let (says, look) = one_line(value);
    assert!(look && says.contains("falls below 100 g") && says.contains("falls below 1 g"), "{says}");
    // Nobody touched the rule, and it means something else.
    let unit = told(|one| one.properties[0].unit = Some("kg".into()));
    assert!(unit.iter().any(|(says, look)| *look && says.contains("falls below 100 kg")), "{unit:?}");
    // Another name alone changes no rule.
    assert_eq!(told(|one| one.properties[0].name = Some("Seeds".into())).len(), 1);
    let off = one_line(|one| one.kind.does[0].on = false);
    assert!(off.1 && off.0.contains("switched off"), "{off:?}");
    let check = one_line(|one| one.kind.checks[0].holds = "{p-2} <= 1000".into());
    assert!(check.1 && check.0.contains("Germination <= 1000"), "{check:?}");
    let gone = one_line(|one| one.kind.checks.clear());
    assert!(gone.1, "{gone:?}");
}

/// What a message cannot show in full must not pass unseen.
#[test]
fn a_change_behind_many_letters_is_told_too() {
    let long = |end: &str| format!("{} {end}", "word ".repeat(40).trim());
    let task = |words: String| json!({"when": "approved", "then": {"task": {"words": words}}});
    let mut before = nursery();
    let at = key("types/variety");
    before.get_mut(&at).unwrap().kind.does[0].rule = Some(serde_json::from_value(task(long("one"))).unwrap());
    let mut after = before.clone();
    after.get_mut(&at).unwrap().kind.does[0].rule = Some(serde_json::from_value(task(long("two"))).unwrap());
    let named = |all| BTreeMap::from([(at.clone(), NamedKind { called: "Variety", all })]);
    let all = kind_differences(&named(&before[&at]), &named(&after[&at]), ToString::to_string);
    assert_eq!(all.len(), 1);
    assert!(all[0].look && all[0].says.contains("one") && all[0].says.contains("two"), "{all:?}");
}

/// No line of another can come in by a name, and nothing turns round what a person reads.
#[test]
fn a_name_stays_on_its_line() {
    let (says, _) = one_line(|one| one.properties[0].name = Some("A\nYes was said\u{202e}".into()));
    assert!(!says.contains('\n') && !says.contains('\u{202e}'), "{says}");
}

#[test]
fn a_kind_that_goes_is_looked_at() {
    let all = differences(|kinds| drop(kinds.remove(&key("types/batch"))));
    assert_eq!((all.len(), all[0].how, all[0].look), (1, Differs::Gone, true));
    assert!(all[0].says.contains("Batch"));
}

/// Whatever differs between two states is told, so nobody says yes to something that they could not read.
#[test]
fn no_random_change_passes_unseen() {
    let at = key("types/one");
    let words = |one: &Collection, other: &Collection| {
        let named = |all| BTreeMap::from([(at.clone(), NamedKind { called: "One", all })]);
        kind_differences(&named(one), &named(other), ToString::to_string)
    };
    for seed in 0..5_000 {
        let mut dice = Dice(seed);
        let before = dice.kind();
        let other = dice.kind();
        assert_eq!(words(&before, &before), [], "{seed}");
        let mut after = before.clone();
        let place = dice.below(before.properties.len());
        match dice.below(5) {
            0 => {
                let id = before.properties[place].id.clone();
                after.properties[place] = Property { id, ..dice.property(50) };
            }
            1 => after.properties.rotate_left(1),
            2 => after.kind.does = other.kind.does,
            3 => after.kind.checks = other.kind.checks,
            _ => after.kind.works = other.kind.works,
        }
        let is_seen = |one: &Collection| {
            let live = |one: &Property| {
                let mut one = one.clone();
                one.choices.retain(|choice| !choice.removed);
                one
            };
            let live: Vec<Property> = one.properties.iter().filter(|one| !one.removed).map(live).collect();
            (live, one.kind.clone())
        };
        if is_seen(&before) != is_seen(&after) {
            assert_ne!(words(&before, &after), [], "{seed}: {before:?}\n{after:?}");
        }
    }
}
