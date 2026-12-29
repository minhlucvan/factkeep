use super::*;

fn one(words: &str) -> FieldValue {
    FieldValue::One(words.into())
}

fn many(words: &[&str]) -> FieldValue {
    FieldValue::Many(words.iter().map(|word| (*word).to_owned()).collect())
}

const PAGE: &str = "---\nname: Autumn King   # our own\nstock_g:  810\n\n# how it sprouts\ntested: 2026-02-06\nsupplier: \"[[suppliers/Salt\\\"water]]\"\nnote: 'it''s good'\ntags: [balcony, \"easy, small\"]\nalso:\n  - one\n  - 'two: 2'\nempty:\nlong: |\n  many\n\n  lines\ndeep:\n  a: 1\nsays: more\n  words\nlink: https://example.com/#a\n---\n\n# Autumn King\n\nstock_g: 1\n";

#[test]
fn each_field_is_read() {
    let found = fields(PAGE);
    let held = |name: &str| found.iter().find(|field| field.name == name).unwrap().held.clone();
    assert_eq!(found.len(), 12, "{found:?}");
    assert_eq!(held("name"), one("Autumn King"));
    assert_eq!(held("stock_g"), one("810"));
    assert_eq!(held("supplier"), one("[[suppliers/Salt\"water]]"));
    assert_eq!(held("note"), one("it's good"));
    assert_eq!(held("tags"), many(&["balcony", "easy, small"]));
    assert_eq!(held("also"), many(&["one", "two: 2"]));
    assert_eq!(held("empty"), FieldValue::Nothing);
    assert_eq!(held("long"), FieldValue::AsIs("|\n  many\n\n  lines".into()));
    assert!(matches!(held("deep"), FieldValue::AsIs(_)) && matches!(held("says"), FieldValue::AsIs(_)));
    assert_eq!(held("link"), one("https://example.com/#a"));
    assert_eq!(fields("# No fields\n\na: 1\n"), []);
}

/// Scenario: page-editing: A property is changed
#[test]
fn only_the_value_changes() {
    let change = |name: &str, held: &FieldValue| with_field(PAGE, name, held).unwrap();
    let swap = |old: &str, new: &str| {
        assert_eq!(PAGE.matches(old).count(), 1, "{old}");
        PAGE.replace(old, new)
    };
    assert_eq!(change("stock_g", &one("90")), swap("stock_g:  810", "stock_g:  90"));
    assert_eq!(change("name", &one("Nantes")), swap("Autumn King   #", "Nantes   #"));
    assert_eq!(change("empty", &one("not: so")), swap("empty:\n", "empty: \"not: so\"\n"));
    assert_eq!(change("note", &one("so")), swap("'it''s good'", "'so'"), "with the signs that stood there");
    assert_eq!(change("tags", &many(&["a", "b, c"])), swap("[balcony, \"easy, small\"]", "[a, \"b, c\"]"));
    assert_eq!(change("also", &many(&["x", "y"])), swap("  - one\n  - 'two: 2'\n", "  - x\n  - y\n"));
    assert_eq!(change("also", &FieldValue::Nothing), swap("also:\n  - one\n  - 'two: 2'\n", "also:\n"));
    assert_eq!(change("stock_g", &FieldValue::Nothing), swap("stock_g:  810", "stock_g:"));
    assert_eq!(change("new one", &one("5")), swap("/#a\n---", "/#a\nnew one: 5\n---"));
    assert_eq!(change("tested", &one("2026-02-06")), PAGE, "the same again writes nothing");
}

#[test]
fn a_page_without_fields_gets_some() {
    assert_eq!(with_field("# Tea\n", "kind", &one("green")).unwrap(), "---\nkind: green\n---\n\n# Tea\n");
    assert_eq!(
        with_field("# Tea\r\n", "kind", &one("green")).unwrap(),
        "---\r\nkind: green\r\n---\r\n\r\n# Tea\r\n"
    );
    assert_eq!(with_field("---\r\na: 1\r\n---\r\n", "a", &one("2")).unwrap(), "---\r\na: 2\r\n---\r\n");
    assert_eq!(with_field("", "a", &FieldValue::Nothing).unwrap(), "", "nothing is no new field");
}

#[test]
fn what_cannot_be_written_is_refused() {
    for name in ["long", "deep", "says"] {
        assert!(matches!(with_field(PAGE, name, &one("x")), Err(Unwritten::AsIs(_))), "{name}");
    }
    assert!(
        matches!(with_field("---\na: 1\na: 2\n---\n", "a", &one("3")), Err(Unwritten::AsIs(_))),
        "it stands twice"
    );
    assert!(matches!(with_field("---\n{a: 1}\n---\n", "b", &one("3")), Err(Unwritten::NoFields)));
    for name in ["", " a", "a: b", "- a", "#a", "a\nb", "\"a"] {
        assert!(matches!(with_field(PAGE, name, &one("x")), Err(Unwritten::Unsayable(_))), "{name:?}");
    }
    assert!(matches!(with_field(PAGE, "a", &one("one\ntwo")), Err(Unwritten::Unsayable(_))));
    assert!(matches!(with_field(PAGE, "a", &FieldValue::AsIs("x".into())), Err(Unwritten::Unsayable(_))));
}

/// Whatever a person types comes back as they typed it, and the other fields and the text stay.
#[test]
fn any_words_can_stand_in_any_field() {
    let odd = [
        "",
        " ",
        "-",
        "- a",
        "a - b",
        "a: b",
        "a:",
        ": a",
        "a # b",
        "#a",
        "a#b",
        "[a]",
        "[[a]]",
        "{a}",
        "a, b",
        "'",
        "\"",
        "it's",
        "say \"so\"",
        "\\",
        "\\n",
        "|",
        ">",
        "&a",
        "*a",
        "!a",
        "%a",
        "@a",
        "`a`",
        "?",
        "? a",
        "---",
        "...",
        "a ",
        " a",
        "true",
        "null",
        "~",
        "3.20",
        "2026-01-02",
        "é ñ 茶",
        "a\tb",
        "[",
        "]",
        ",",
        "a]",
        "x: [y",
    ];
    let names = ["stock_g", "name", "supplier", "note", "tags", "also", "empty", "fresh"];
    let mut written = 0;
    for name in names {
        for word in odd {
            for held in [one(word), many(&[word, "b"]), many(&[word])] {
                let new = with_field(PAGE, name, &held)
                    .unwrap_or_else(|problem| panic!("{name} {word:?}: {problem}"));
                let (before, after) = (fields(PAGE), fields(&new));
                let now = after.iter().find(|field| field.name == name).unwrap();
                assert_eq!(now.held, held, "{name}\n{new}");
                let others =
                    |all: Vec<Field>| all.into_iter().filter(|field| field.name != name).collect::<Vec<_>>();
                assert_eq!(others(before), others(after), "{new}");
                assert!(new.ends_with("---\n\n# Autumn King\n\nstock_g: 1\n"));
                written += 1;
            }
        }
    }
    assert!(written > 1_000, "{written}");
}

/// Scenario: page-editing: A person reads the properties of a page
#[test]
fn what_is_no_field_is_told_as_it_is_written() {
    assert_eq!(beside_fields(PAGE), ["name: Autumn King   # our own", "# how it sprouts"]);
    let odd = "---\n- no field\nempty: # later\n\nlist: [a, b] # two\nurl: https://example.com/#a\n---\nText # one\n";
    assert_eq!(beside_fields(odd), ["- no field", "empty: # later", "list: [a, b] # two"]);
    assert_eq!(beside_fields("# No fields\n"), [""; 0]);
}

/// Scenario: kind-values: A page with old values that nobody can write
#[test]
fn a_field_goes_back_to_the_lines_it_had() {
    let old = "---\nstate: Ready\nsprouts:\n  a: 1\n  b: 2 # twice\nstate: Done\n---\n\nOld.\n";
    let is_state = |name: &str| name == "state";
    let is_grows = |name: &str| matches!(name, "sprouts" | "grows");
    let new = "---\nplant: bean\nstate: Broken\ngrows: 120\n---\n\nNew words.\n";
    assert_eq!(
        with_fields_of(new, old, is_state).unwrap(),
        "---\nplant: bean\nstate: Ready\nstate: Done\ngrows: 120\n---\n\nNew words.\n",
        "a field that stands there twice"
    );
    assert_eq!(
        with_fields_of(new, old, is_grows).unwrap(),
        "---\nplant: bean\nstate: Broken\nsprouts:\n  a: 1\n  b: 2 # twice\n---\n\nNew words.\n",
        "a value of many lines, under the word that it had"
    );
    assert_eq!(
        with_fields_of("New.\n", "---\nstate: Ready\n---\n", is_state).unwrap(),
        "---\nstate: Ready\n---\n\nNew.\n"
    );
    assert_eq!(with_fields_of(new, "Old.\n", is_state).unwrap(), new.replace("state: Broken\n", ""));
    let windows = with_fields_of(&new.replace('\n', "\r\n"), old, is_grows).unwrap();
    assert!(windows.contains("sprouts:\r\n  a: 1\r\n") && !windows.replace("\r\n", "").contains('\n'));
}
