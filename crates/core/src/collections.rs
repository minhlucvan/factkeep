//! What a view of a collection shows: which pages, in which order and in which groups.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{FieldKind, Key, Layout, Only, Test, View};

use crate::fields::{Field, FieldValue};

/// A page of a collection.
#[derive(Clone, Copy, Debug)]
pub struct PageRow<'a> {
    /// Its key.
    pub key: &'a Key,
    /// Its title.
    pub title: &'a str,
    /// Its fields.
    pub fields: &'a [Field],
}

/// A field of a collection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    /// Its name.
    pub name: String,
    /// The kind that a person set, or that its values suggest.
    pub kind: FieldKind,
    /// The values to choose from, if there are some. Words have them only while they are few.
    pub values: Vec<String>,
}

/// Pages that stand together. A view without groups is one group without a name.
#[derive(Clone, Debug)]
pub struct Group<'a> {
    /// The value that they share.
    pub name: Option<String>,
    /// The pages.
    pub rows: Vec<PageRow<'a>>,
}

/// With more values than this, a field is no choice.
const MOST_CHOICES: usize = 30;

/// The fields of these pages. Those that most pages have come first, and else they stand as in the pages.
#[must_use]
pub fn columns(rows: &[PageRow<'_>], set: &BTreeMap<String, FieldKind>) -> Vec<Column> {
    let mut found: Vec<(&str, Vec<&FieldValue>)> = Vec::new();
    let mut places: BTreeMap<&str, usize> = BTreeMap::new();
    for field in rows.iter().flat_map(|row| row.fields) {
        let place = *places.entry(&field.name).or_insert_with(|| {
            found.push((&field.name, Vec::new()));
            found.len() - 1
        });
        found[place].1.push(&field.held);
    }
    found.sort_by_key(|(_, held)| std::cmp::Reverse(held.len()));
    let column = |(name, held): (&str, Vec<&FieldValue>)| {
        let values: BTreeSet<&str> = held.iter().flat_map(|held| words(held)).collect();
        let kind = set.get(name).copied().unwrap_or_else(|| guessed(&held, &values));
        let offered = match kind {
            FieldKind::Choice | FieldKind::Many => true,
            FieldKind::Words => values.len() <= MOST_CHOICES,
            _ => false,
        };
        let values = values.into_iter().filter(|_| offered).map(str::to_owned).collect();
        Column { name: name.to_owned(), kind, values }
    };
    found.into_iter().map(column).collect()
}

/// The fields that only say the title of their page again. In a table they would take the best place for nothing.
#[must_use]
pub fn repeats(rows: &[PageRow<'_>]) -> Vec<String> {
    let mut found: BTreeMap<&str, bool> = BTreeMap::new();
    for row in rows {
        for field in row.fields {
            let same = match &field.held {
                FieldValue::Nothing => continue,
                FieldValue::One(value) => value.trim() == row.title.trim(),
                FieldValue::Many(_) | FieldValue::AsIs(_) => false,
            };
            *found.entry(&field.name).or_insert(true) &= same;
        }
    }
    found.into_iter().filter(|(_, same)| *same).map(|(name, _)| name.to_owned()).collect()
}

fn guessed(held: &[&FieldValue], values: &BTreeSet<&str>) -> FieldKind {
    if held.iter().any(|held| matches!(held, FieldValue::Many(_))) {
        return FieldKind::Many;
    }
    if values.is_empty() || held.iter().any(|held| matches!(held, FieldValue::AsIs(_))) {
        return FieldKind::Words;
    }
    let all = |fits: fn(&str) -> bool| values.iter().all(|value| fits(value));
    let uses = held.iter().filter(|held| matches!(held, FieldValue::One(_))).count();
    if all(|value| matches!(value, "true" | "false")) {
        FieldKind::Check
    } else if all(is_day) {
        FieldKind::Date
    } else if all(|value| number(value).is_some()) {
        FieldKind::Number
    } else if all(|value| value.starts_with("[[") && value.ends_with("]]")) {
        FieldKind::Page
    } else if values.len() <= MOST_CHOICES && values.len() * 2 <= uses {
        FieldKind::Choice
    } else {
        FieldKind::Words
    }
}

/// The pages of a view, in their groups. Pages without the field that makes the groups stand together at the end.
#[must_use]
pub fn arranged<'a>(rows: &[PageRow<'a>], view: &View, columns: &[Column]) -> Vec<Group<'a>> {
    let column = |name: &str| columns.iter().find(|column| column.name == name);
    let kind = |name: &str| column(name).map_or(FieldKind::Words, |column| column.kind);
    let mut rows: Vec<PageRow<'a>> = rows
        .iter()
        .filter(|row| view.only.iter().all(|only| holds(row, only, kind(&only.field))))
        .copied()
        .collect();
    if let Some(sort) = &view.sort {
        let turned = |order: Ordering| if sort.down { order.reverse() } else { order };
        match &sort.field {
            None => rows.sort_by_cached_key(|row| row.title.to_lowercase()),
            Some(field) => {
                let kind = kind(field);
                rows.sort_by(|one, two| match (first(one, field), first(two, field)) {
                    (Some(one), Some(two)) => turned(compared(one, two, kind)),
                    // Whatever the order is, nothing comes last.
                    (one, two) => two.is_some().cmp(&one.is_some()),
                });
            }
        }
        if sort.field.is_none() && sort.down {
            rows.reverse();
        }
    }
    let is_calendar = view.layout == Layout::Calendar;
    let by = view.by.as_deref().filter(|by| !is_calendar || kind(by) == FieldKind::Date);
    let Some(by) = by else { return vec![Group { name: None, rows }] };
    // A value that every page lost through a condition keeps its group, so that a page can be moved there.
    let offered =
        column(by).filter(|_| !is_calendar).map(|column| column.values.as_slice()).unwrap_or_default();
    let mut groups: BTreeMap<&str, Vec<PageRow<'a>>> =
        offered.iter().map(|value| (value.as_str(), Vec::new())).collect();
    let mut without = Vec::new();
    for row in &rows {
        let values: BTreeSet<&str> = held(row, by).map(words).unwrap_or_default().into_iter().collect();
        if values.is_empty() {
            without.push(*row);
        }
        for value in values {
            groups.entry(value).or_default().push(*row);
        }
    }
    let kind = kind(by);
    let mut groups: Vec<_> = groups.into_iter().collect();
    groups.sort_by(|(one, _), (two, _)| compared(one, two, kind));
    let named = groups.into_iter().map(|(name, rows)| Group { name: Some(name.to_owned()), rows });
    named.chain([Group { name: None, rows: without }]).collect()
}

fn held<'a>(row: &PageRow<'a>, field: &str) -> Option<&'a FieldValue> {
    row.fields.iter().find(|one| one.name == field).map(|one| &one.held)
}

fn first<'a>(row: &PageRow<'a>, field: &str) -> Option<&'a str> {
    words(held(row, field)?).first().copied()
}

/// The values in a field. What we cannot read is one value, as it stands.
fn words(held: &FieldValue) -> Vec<&str> {
    match held {
        FieldValue::Nothing => Vec::new(),
        FieldValue::One(word) | FieldValue::AsIs(word) => vec![word],
        FieldValue::Many(words) => words.iter().map(String::as_str).collect(),
    }
}

fn holds(row: &PageRow<'_>, only: &Only, kind: FieldKind) -> bool {
    let values = held(row, &only.field).map(words).unwrap_or_default();
    let any = |fits: &dyn Fn(Ordering) -> bool| {
        values
            .iter()
            .any(|value| comparable(value, &only.value, kind) && fits(compared(value, &only.value, kind)))
    };
    match only.test {
        Test::Is => any(&Ordering::is_eq),
        Test::IsNot => !any(&Ordering::is_eq),
        Test::Has => {
            let wanted = only.value.to_lowercase();
            values.iter().any(|value| value.to_lowercase().contains(&wanted))
        }
        Test::Filled => !values.is_empty(),
        Test::Empty => values.is_empty(),
        Test::Over => any(&Ordering::is_gt),
        Test::Under => any(&Ordering::is_lt),
    }
}

/// Words are neither more nor less than a number.
fn comparable(one: &str, two: &str, kind: FieldKind) -> bool {
    kind != FieldKind::Number || number(one).is_some() == number(two).is_some()
}

fn compared(one: &str, two: &str, kind: FieldKind) -> Ordering {
    match (kind, number(one), number(two)) {
        (FieldKind::Number, Some(one), Some(two)) => one.total_cmp(&two),
        (FieldKind::Number, one, two) if one.is_some() != two.is_some() => two.is_some().cmp(&one.is_some()),
        _ => one.to_lowercase().cmp(&two.to_lowercase()),
    }
}

fn number(value: &str) -> Option<f64> {
    let plain = value.bytes().all(|sign| sign.is_ascii_digit() || matches!(sign, b'.' | b'-' | b'+'));
    // `-0` and `0` are one number.
    value.parse::<f64>().ok().filter(|_| plain).map(|number| number + 0.0)
}

/// Whether this begins with a day, such as `2026-02-06` or `2026-02-06 14:30`.
fn is_day(value: &str) -> bool {
    let bytes = value.as_bytes();
    let digits = |from: usize, to: usize| bytes[from..to].iter().all(u8::is_ascii_digit);
    let ends = bytes.len() == 10 || matches!(bytes.get(10), Some(b' ' | b'T'));
    ends && bytes.len() >= 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && digits(0, 4)
        && digits(5, 7)
        && digits(8, 10)
        && ("01"..="12").contains(&&value[5..7])
        && ("01"..="31").contains(&&value[8..10])
}

#[cfg(test)]
mod tests {
    use factkeep_contract::Sort;

    use super::*;
    use crate::fields::fields;

    const PAGES: [(&str, &str, &str); 6] = [
        (
            "teas/a",
            "Zhu",
            "kind: green\nleft: 90\ntested: 2026-02-06\ntags: [mild, fresh]\nsold: true\nfrom: \"[[farms/One]]\"",
        ),
        (
            "teas/b",
            "assam",
            "kind: black\nleft: 810\ntested: 2026-01-30\ntags: [mild]\nsold: false\nfrom: \"[[farms/Two]]\"",
        ),
        ("teas/c", "Keemun", "kind: black\nleft: 1200\ntested: 2025-12-01\nnote: long words here"),
        ("teas/d", "Oolong", "kind: green\nleft: 9.5\nnote: other words"),
        ("teas/e", "Bai", "kind:\nleft: -3\nnote: again others"),
        ("teas/f", "No fields", ""),
    ];

    fn with<T>(look: impl FnOnce(&[PageRow<'_>]) -> T) -> T {
        let pages: Vec<(Key, &str, Vec<Field>)> = PAGES
            .iter()
            .map(|(key, title, front)| {
                (Key::parse(key).unwrap(), *title, fields(&format!("---\n{front}\n---\n")))
            })
            .collect();
        let rows: Vec<PageRow<'_>> =
            pages.iter().map(|(key, title, fields)| PageRow { key, title, fields }).collect();
        look(&rows)
    }

    fn view(layout: Layout) -> View {
        View { name: "All".into(), layout, by: None, only: Vec::new(), sort: None, hide: Vec::new() }
    }

    /// The last letters of the keys, with the groups.
    fn seen(view: &View) -> String {
        with(|rows| {
            let groups = arranged(rows, view, &columns(rows, &BTreeMap::new()));
            let told = groups.iter().map(|group| {
                let rows: String = group.rows.iter().map(|row| &row.key.as_str()[5..]).collect();
                group.name.as_ref().map_or(rows.clone(), |name| format!("{name}:{rows}"))
            });
            told.collect::<Vec<_>>().join(" ")
        })
    }

    #[test]
    fn the_kind_of_a_field_comes_from_its_values() {
        let found = with(|rows| columns(rows, &BTreeMap::new()));
        let kind = |name: &str| found.iter().find(|column| column.name == name).unwrap().kind;
        assert_eq!(kind("kind"), FieldKind::Choice);
        assert_eq!(kind("left"), FieldKind::Number);
        assert_eq!(kind("tested"), FieldKind::Date);
        assert_eq!(kind("tags"), FieldKind::Many);
        assert_eq!(kind("sold"), FieldKind::Check);
        assert_eq!(kind("from"), FieldKind::Page);
        assert_eq!(kind("note"), FieldKind::Words);
        assert_eq!(found[0].values, ["black", "green"]);
        assert_eq!((found[0].name.as_str(), found[1].name.as_str()), ("kind", "left"));
        let set =
            BTreeMap::from([("left".to_owned(), FieldKind::Words), ("gone".to_owned(), FieldKind::Date)]);
        let found = with(|rows| columns(rows, &set));
        assert_eq!(found[1].kind, FieldKind::Words, "a person decides");
        assert_eq!(found.len(), 7, "a kind makes no field");
    }

    #[test]
    fn a_field_that_only_says_the_title_again_is_found() {
        let keys = ["a", "b"].map(|name| Key::parse(name).unwrap());
        let found = |one: &str, two: &str| {
            let fields = [one, two].map(crate::fields);
            let row = |at: usize, title| PageRow { key: &keys[at], title, fields: &fields[at] };
            repeats(&[row(0, "Ash"), row(1, "Birch")])
        };
        assert_eq!(
            found("---\nname: Ash\nkind: Ash\n---\n", "---\nname: Birch\nkind: tree\n---\n"),
            ["name"]
        );
        assert_eq!(
            found("---\nname: Ash\n---\n", "---\nname:\n---\n"),
            ["name"],
            "an empty one says nothing else"
        );
        assert!(found("---\nname: Ash\n---\n", "---\nname: [Birch]\n---\n").is_empty());
        assert!(found("---\nname:\n---\n", "x").is_empty(), "nobody says anything");
    }

    #[test]
    fn each_condition_holds() {
        let cases = [
            ("kind", Test::Is, "black", "bc"),
            ("kind", Test::Is, "Black", "bc"),
            ("tags", Test::Is, "mild", "ab"),
            ("kind", Test::IsNot, "black", "adef"),
            ("note", Test::Has, "WORDS", "cd"),
            ("tags", Test::Has, "res", "a"),
            ("kind", Test::Filled, "", "abcd"),
            ("kind", Test::Empty, "", "ef"),
            ("left", Test::Over, "90", "bc"),
            ("left", Test::Under, "90", "de"),
            ("left", Test::Is, "90.0", "a"),
            ("tested", Test::Over, "2026-01-01", "ab"),
            ("tested", Test::Under, "2026-01-30", "c"),
            ("nowhere", Test::Is, "x", ""),
            ("nowhere", Test::IsNot, "x", "abcdef"),
        ];
        for (field, test, value, wanted) in cases {
            let mut view = view(Layout::Table);
            view.only = vec![Only { field: field.into(), test, value: value.into() }];
            assert_eq!(seen(&view), wanted, "{field} {test:?} {value}");
        }
        let mut both = view(Layout::Table);
        both.only = vec![
            Only { field: "kind".into(), test: Test::Is, value: "black".into() },
            Only { field: "left".into(), test: Test::Over, value: "1000".into() },
        ];
        assert_eq!(seen(&both), "c");
    }

    #[test]
    fn the_order_follows_the_kind_and_nothing_comes_last() {
        for (field, down, wanted) in [
            (Some("left"), false, "edabcf"),
            (Some("left"), true, "cbadef"),
            (Some("tested"), true, "abcdef"),
            (Some("tested"), false, "cbadef"),
            (None, false, "becfda"),
            (Some("kind"), false, "bcadef"),
        ] {
            let mut view = view(Layout::List);
            view.sort = Some(Sort { field: field.map(str::to_owned), down });
            assert_eq!(seen(&view), wanted, "{field:?} {down}");
        }
        assert_eq!(seen(&view(Layout::Table)), "abcdef");
    }

    #[test]
    fn groups_are_there_even_when_empty() {
        let mut board = view(Layout::Board);
        board.by = Some("kind".into());
        assert_eq!(seen(&board), "black:bc green:ad ef");
        board.only = vec![Only { field: "left".into(), test: Test::Over, value: "100".into() }];
        assert_eq!(seen(&board), "black:bc green: ", "a page can be moved to an empty group");
        let mut tags = view(Layout::Table);
        tags.by = Some("tags".into());
        assert_eq!(seen(&tags), "fresh:a mild:ab cdef", "it stands in each of its groups");
        let mut days = view(Layout::Calendar);
        days.by = Some("tested".into());
        assert_eq!(seen(&days), "2025-12-01:c 2026-01-30:b 2026-02-06:a def");
        days.by = Some("left".into());
        assert_eq!(seen(&days), "abcdef", "a calendar needs days");
    }
}
