//! From what is stored to the files of a kind.

use std::collections::BTreeMap;

use factkeep_contract::{
    Choice, Collection, Condition, FromPages, Key, KindRule, Property, Test, Then, When, Whom,
};
use toml_edit::{Array, InlineTable, Value};

use super::closed::{CLOSED, in_a_file, is_closed_sum};
use super::keeping::{Entry, Part, Row, Sheet, kept};
use super::{KindFiles, all_whole, read_kinds, title_in};
use crate::formula::formula_in_words;

/// The files of the kind at `key`, given all kinds as they are stored now. Nothing if it is not among them. `title` is what
/// people call it.
///
/// With the files from `before`, a file that says all this already stays as it is, letter by letter. In any other one only
/// what differs is changed, and the comments stay with what they stand at. A file that nobody can read is written anew.
///
/// What was taken off is not written, and neither is what belongs to this space alone, such as where a card stands. If
/// something names what is gone, its id stands there in braces.
#[must_use]
pub fn write_kind(
    key: &Key,
    title: Option<&str>,
    kinds: &BTreeMap<Key, Collection>,
    before: Option<&KindFiles>,
) -> Option<KindFiles> {
    let now = kinds.get(key)?;
    let all = all_whole(kinds);
    let has = all.get(key).map(Vec::as_slice).unwrap_or_default();
    let (kind, rules) = (kind_sheet(title, now, has, &all), rules_sheet(now, has));
    let fresh = KindFiles { kind: kept(&kind, ""), rules: kept(&rules, "") };
    let Some(before) = before else { return Some(fresh) };
    // Each file is looked at beside a fresh other one, so a fault in one of them does not touch the other.
    let read = |files: KindFiles| {
        let files = BTreeMap::from([(key.clone(), files)]);
        read_kinds(&files, kinds, || "?".into()).ok()?.into_values().next()
    };
    let says_kind = |text: &str| {
        let read = read(KindFiles { kind: text.into(), rules: fresh.rules.clone() });
        read.is_some_and(|one| one.properties == now.properties && one.kind.works == now.kind.works)
            && title_in(text).as_deref() == title
    };
    let says_rules = |text: &str| {
        let read = read(KindFiles { kind: fresh.kind.clone(), rules: text.into() });
        read.is_some_and(|one| one.kind.does == now.kind.does && one.kind.checks == now.kind.checks)
    };
    Some(KindFiles {
        kind: mended(&before.kind, &kind, &fresh.kind, says_kind),
        rules: mended(&before.rules, &rules, &fresh.rules, says_rules),
    })
}

/// The text from before if it says all, or else the same with what is new.
fn mended(before: &str, sheet: &Sheet, fresh: &str, says: impl Fn(&str) -> bool) -> String {
    if says(before) {
        return before.into();
    }
    let mended = kept(sheet, before);
    // What is stored is worth more than a comment: if they cannot stand together, the file is written anew.
    if says(&mended) { mended } else { fresh.into() }
}

/// The entries of a table, in their order.
#[derive(Default)]
struct Entries(Vec<Entry>);

impl Entries {
    fn with(mut self, name: &str, value: impl Into<Value>) -> Self {
        self.0.push((name.into(), value.into()));
        self
    }

    fn text(self, name: &str, text: Option<&str>) -> Self {
        match text {
            Some(text) => self.with(name, text),
            None => self,
        }
    }

    fn yes(self, name: &str, yes: bool) -> Self {
        if yes { self.with(name, true) } else { self }
    }

    fn list(self, name: &str, all: Array) -> Self {
        if all.is_empty() { self } else { self.with(name, all) }
    }

    fn inline(self) -> InlineTable {
        self.0.into_iter().collect()
    }
}

// kind.toml

fn kind_sheet(
    title: Option<&str>,
    now: &Collection,
    has: &[Property],
    all: &BTreeMap<Key, Vec<Property>>,
) -> Sheet {
    let works: Array = now.kind.works.iter().map(in_a_file).collect();
    let rows = now.properties.iter().filter(|one| !one.removed).map(|one| property(one, has, all));
    let rows = Part { name: "property", same: &[], rows: rows.collect() };
    Sheet { top: Entries::default().text("title", title).list("works", works).0, parts: vec![rows] }
}

fn property(one: &Property, has: &[Property], all: &BTreeMap<Key, Vec<Property>>) -> Row {
    // Whatever a property gets one day must be thought of here.
    let Property {
        id: _,
        name,
        field,
        was,
        kind,
        choices,
        other_side,
        means,
        to,
        unit,
        min,
        max,
        only_one,
        needed,
        formula,
        from,
        removed: _,
    } = one;
    // What is worked out has the type that this gives.
    let kind = kind.filter(|_| !one.is_worked_out());
    let mut entries = Entries::default()
        .text("name", name.as_deref())
        .with("field", field.as_str())
        .list("was", was.iter().map(String::as_str).collect())
        .text("type", kind.map(|kind| kind.word()))
        .list("choices", choices.iter().filter(|one| !one.removed).map(choice).collect())
        .text("other_side", other_side.as_deref())
        .text("means", means.map(|means| means.word()))
        .text("to", to.as_ref().map(|to| in_a_file(&to.key)))
        .text("unit", unit.as_deref());
    for (name, number) in [("min", min), ("max", max)] {
        let Some(number) = number else { continue };
        let value = match (number.as_i64(), number.as_u64(), number.as_f64()) {
            (Some(whole), ..) => Value::from(whole),
            // TOML has no whole number that is so large.
            (None, Some(large), _) => Value::from(large.to_string()),
            (None, None, float) => Value::from(float.unwrap_or_default()),
        };
        entries = entries.with(name, value);
    }
    let formula = formula.as_deref().map(|stored| formula_in_words(stored, has));
    entries = entries.yes("only_one", *only_one).yes("needed", *needed).text("formula", formula.as_deref());
    if is_closed_sum(one) {
        entries = entries.with("from", CLOSED);
    } else if let Some(from) = from {
        entries = entries.with("from", from_pages(from, all));
    }
    Row { words: std::iter::once(field).chain(was).cloned().collect(), entries: entries.0 }
}

fn choice(one: &Choice) -> Value {
    if one.was.is_empty() {
        return one.word.as_str().into();
    }
    let was: Array = one.was.iter().map(String::as_str).collect();
    Entries::default().with("word", one.word.as_str()).with("was", was).inline().into()
}

fn from_pages(from: &FromPages, all: &BTreeMap<Key, Vec<Property>>) -> InlineTable {
    let FromPages { kind, through, how, field, only } = from;
    let has = all.get(&kind.key).map(Vec::as_slice).unwrap_or_default();
    let field = field.as_deref().map(|id| named(id, has));
    let entries = Entries::default()
        .with("kind", kind.key.as_str())
        .with("through", named(through, has))
        .with("how", how.word())
        .text("field", field.as_deref());
    match only {
        Some(only) => entries.with("only", condition(only, has)).inline(),
        None => entries.inline(),
    }
}

fn condition(one: &Condition, has: &[Property]) -> InlineTable {
    let several = |all: &[Condition]| -> Array { all.iter().map(|one| condition(one, has)).collect() };
    let entries = Entries::default();
    let ask = match one {
        Condition::All(all) => return entries.with("all", several(all)).inline(),
        Condition::Any(all) => return entries.with("any", several(all)).inline(),
        Condition::Not(one) => return entries.with("not", condition(one, has)).inline(),
        Condition::One(ask) => ask,
    };
    let choices = has.iter().find(|one| one.id == ask.property).map(|one| one.choices.as_slice());
    let choice = ask.choice.as_deref().map(|id| {
        let live = || choices.unwrap_or_default().iter().filter(|one| !one.removed);
        let word = live().find(|one| one.id == id).map(|one| one.word.as_str());
        clear(word, id, |word| live().filter(|one| one.word == word).count() == 1)
    });
    entries
        .with("property", named(&ask.property, has))
        .with("test", test_word(ask.test))
        .text("value", Some(ask.value.as_str()).filter(|value| !value.is_empty()))
        .text("choice", choice.as_deref())
        .inline()
}

/// The word of a property in the pages, or its id in braces if no word means it any more.
fn named(id: &str, has: &[Property]) -> String {
    let live = || has.iter().filter(|one| !one.removed);
    let word = live().find(|one| one.id == id).map(|one| one.field.as_str());
    clear(word, id, |word| live().filter(|one| one.field == word).count() == 1)
}

fn clear(word: Option<&str>, id: &str, is_alone: impl Fn(&str) -> bool) -> String {
    let word = word.filter(|word| !word.starts_with('{') && is_alone(word));
    word.map_or_else(|| format!("{{{id}}}"), str::to_owned)
}

// rules.toml

fn rules_sheet(now: &Collection, has: &[Property]) -> Sheet {
    let rules = now.kind.does.iter().map(|one| {
        let entries = Entries::default().with("says", one.words.as_str());
        let entries = if one.on { entries } else { entries.with("on", false) };
        let entries = match &one.rule {
            Some(KindRule { when, then }) => {
                entries.with("when", when_of(when, has)).with("then", then_of(then, has))
            }
            None => entries,
        };
        Row { words: vec![one.words.clone()], entries: entries.0 }
    });
    let checks = now.kind.checks.iter().map(|one| {
        let holds = formula_in_words(&one.holds, has);
        let entries = Entries::default().with("says", one.words.as_str()).with("holds", holds);
        Row { words: vec![one.words.clone()], entries: entries.0 }
    });
    let rules = Part { name: "rule", same: &["when", "then"], rows: rules.collect() };
    let checks = Part { name: "check", same: &["holds"], rows: checks.collect() };
    Sheet { top: Vec::new(), parts: vec![rules, checks] }
}

fn when_of(when: &When, has: &[Property]) -> InlineTable {
    let of = |id: &str| Entries::default().with("property", named(id, has));
    let entries = match when {
        When::Becomes { property, test, value } => {
            let value = Some(value.as_str()).filter(|value| !value.is_empty());
            of(property).with("becomes", test_word(*test)).text("value", value)
        }
        When::Changes { property } => of(property).with("changes", true),
        When::Before { property, days } => of(property).with("days_before", i64::from(*days)),
        When::Approved => Entries::default().with("approved", true),
        When::Quiet { days } => Entries::default().with("quiet_days", i64::from(*days)),
    };
    entries.inline()
}

fn then_of(then: &Then, has: &[Property]) -> InlineTable {
    let (name, words, whom) = match then {
        Then::Task { words, whom } => ("task", words, whom.as_ref()),
        Then::Tell { words, whom } => ("tell", words, Some(whom)),
    };
    let entries = Entries::default().with(name, words.as_str());
    let entries = match whom {
        Some(Whom::Is(key)) => entries.with("for", in_a_file(key)),
        Some(Whom::Property(id)) => {
            entries.with("for", Entries::default().with("property", named(id, has)).inline())
        }
        None => entries,
    };
    entries.inline()
}

/// The word for it in a file.
pub(super) fn test_word(test: Test) -> &'static str {
    match test {
        Test::Is => "is",
        Test::IsNot => "is_not",
        Test::Has => "has",
        Test::Filled => "filled",
        Test::Empty => "empty",
        Test::Missing => "missing",
        Test::Unfit => "unfit",
        Test::Over => "over",
        Test::Under => "under",
    }
}
