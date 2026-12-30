//! What differs between two states of the kinds of a space, in plain words.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    Choice, Collection, Condition, FieldKind, FromPages, Key, KindCheck, Means, PageKind, Pointer, Property,
    Sentence, Test,
};

use super::closed::{CLOSED, is_mark};
use super::whole;
use crate::formula::{added_in_words, formula_in_words};
use crate::kind_rules::{kind_rule_in_words, kind_rule_problem};
use crate::page_kinds::word_for;
use crate::plain::{safe, short, visible};

/// Whether something comes, changes or goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Differs {
    /// It was not there before.
    New,
    /// It is another one now.
    Changed,
    /// It is no longer there.
    Gone,
}

/// One thing that differs, for a person who has to say yes or no.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference {
    /// Whether it comes, changes or goes.
    pub how: Differs,
    /// The kind that it is about.
    pub key: Key,
    /// One sentence without the marks of any file. It holds words that others wrote, so it is no Markdown and gives no
    /// orders.
    pub says: String,
    /// What belongs to it, one sentence each, such as what the pages of a new kind have.
    pub more: Vec<String>,
    /// Whether a person must look at it closely, because it decides something by itself or takes something away.
    pub look: bool,
}

/// A kind with the name that people read.
#[derive(Clone, Copy, Debug)]
pub struct NamedKind<'a> {
    /// What people call one page of it.
    pub called: &'a str,
    /// What is stored of it.
    pub all: &'a Collection,
}

/// What differs between two states of the kinds, in the order of their keys. `called` says what people call a person, an agent
/// or a mandate.
///
/// Give both as they are stored, so after [`settled`](crate::settled). Whatever differs is told, but for the marks that no
/// person sees, such as ids, and what was taken off before.
#[must_use]
pub fn kind_differences(
    before: &BTreeMap<Key, NamedKind<'_>>,
    after: &BTreeMap<Key, NamedKind<'_>>,
    called: impl Fn(&Key) -> String,
) -> Vec<Difference> {
    let called = |key: &Key| if is_mark(key) { CLOSED.to_owned() } else { called(key) };
    let keys: BTreeSet<&Key> = before.keys().chain(after.keys()).collect();
    let mut all = Vec::new();
    for key in keys {
        let told = Told { key, before, after, called: &called };
        match (before.get(key), after.get(key)) {
            (None, Some(new)) => told.begins(new, &mut all),
            (Some(old), None) => {
                let says = format!("The kind {} goes, with all that it does.", short(old.called));
                all.push(told.one(Differs::Gone, says, true));
            }
            (Some(old), Some(new)) => told.changes(old, new, &mut all),
            (None, None) => {}
        }
    }
    all
}

/// All that is needed to tell of one kind.
struct Told<'a> {
    key: &'a Key,
    before: &'a BTreeMap<Key, NamedKind<'a>>,
    after: &'a BTreeMap<Key, NamedKind<'a>>,
    called: &'a dyn Fn(&Key) -> String,
}

/// What people call one property.
fn name(one: &Property) -> String {
    safe(one.called())
}

/// `one, two and three`
fn list(all: &[String]) -> String {
    match all {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

fn live(all: &[Property]) -> impl Iterator<Item = &Property> {
    all.iter().filter(|one| !one.removed)
}

fn type_in_words(kind: FieldKind) -> &'static str {
    match kind {
        FieldKind::Words => "any words",
        FieldKind::Number => "a number",
        FieldKind::Date => "a day",
        FieldKind::Check => "a yes or a no",
        FieldKind::Choice => "one of a few",
        FieldKind::Many => "several of a few",
        FieldKind::Page => "a link to a page",
        FieldKind::Status => "one of a few that say how far something is",
        FieldKind::DateTime => "a day with a time",
        FieldKind::Who => "a person or an agent",
        FieldKind::File => "a file",
    }
}

fn meaning_in_words(means: Means) -> &'static str {
    match means {
        Means::When => "the day of the page",
        Means::Until => "the last day of the page",
        Means::Who => "whoever the page is about",
        Means::Status => "how far the page is",
        Means::Amount => "how much the page is",
        Means::PartOf => "the page that it is a part of",
    }
}

/// Whether the same ones stand in another order. One that comes or goes is told by itself.
fn is_another_order<'a>(before: impl Iterator<Item = &'a str>, after: impl Iterator<Item = &'a str>) -> bool {
    let (before, after): (Vec<&str>, Vec<&str>) = (before.collect(), after.collect());
    let both = |all: &[&'a str], other: &[&'a str]| -> Vec<&'a str> {
        all.iter().copied().filter(|one| other.contains(one)).collect()
    };
    both(&before, &after) != both(&after, &before)
}

impl Told<'_> {
    fn one(&self, how: Differs, says: String, look: bool) -> Difference {
        Difference { how, key: self.key.clone(), says, more: Vec::new(), look }
    }

    /// What people call a kind, now or before.
    fn kind(&self, key: &Key) -> String {
        let found = self.after.get(key).or_else(|| self.before.get(key));
        found.map_or_else(|| safe(&(self.called)(key)), |one| safe(one.called))
    }

    fn begins(&self, new: &NamedKind<'_>, all: &mut Vec<Difference>) {
        let title = safe(new.called);
        let has: Vec<String> = live(&new.all.properties).map(name).collect();
        let with = if has.is_empty() { String::new() } else { format!(", with {}", list(&has)) };
        let mut kind = self.one(Differs::New, format!("A new kind: {title}{with}."), false);
        for one in live(&new.all.properties) {
            kind.more.push(self.whole_property(one, &new.all.properties));
        }
        all.push(kind);
        self.beside(&Collection::default(), new.all, &title, all);
    }

    fn changes(&self, old: &NamedKind<'_>, new: &NamedKind<'_>, all: &mut Vec<Difference>) {
        let title = safe(new.called);
        if old.called != new.called {
            let says = format!("The kind {} is now called {title}.", safe(old.called));
            all.push(self.one(Differs::Changed, says, false));
        }
        let (before, after) = (&old.all.properties[..], &new.all.properties[..]);
        for one in live(after) {
            match before.iter().find(|other| other.id == one.id) {
                Some(other) if !other.removed => self.property(&title, (other, before), (one, after), all),
                other => {
                    let again = if other.is_some() { " again" } else { "" };
                    let says = format!("{title} has {}{again}.", name(one));
                    let more = vec![self.whole_property(one, after)];
                    all.push(Difference { more, ..self.one(Differs::New, says, false) });
                }
            }
        }
        for one in live(before).filter(|one| !live(after).any(|other| other.id == one.id)) {
            all.push(self.one(Differs::Gone, format!("{title} no longer has {}.", name(one)), true));
        }
        let ids = |all| live(all).map(|one| one.id.as_str());
        if is_another_order(ids(before), ids(after)) {
            let says = format!("What {title} has stands in another order.");
            all.push(self.one(Differs::Changed, says, false));
        }
        self.beside(old.all, new.all, &title, all);
    }

    // One property

    /// All that is said of a property, in one sentence.
    fn whole_property(&self, one: &Property, all: &[Property]) -> String {
        let nothing = Property { name: one.name.clone(), field: one.field.clone(), ..Property::default() };
        let mut facts: Vec<String> =
            self.facts((&nothing, &[]), (one, all)).into_iter().map(|(fact, _)| fact).collect();
        if word_for(one.called(), |_| false) != one.field {
            facts.push(format!("it stands in the pages as `{}`", safe(&one.field)));
        }
        let facts = if facts.is_empty() { "nothing is said of its values".into() } else { list_of(&facts) };
        format!("{}: {facts}.", name(one))
    }

    fn property(
        &self,
        title: &str,
        (old, before): (&Property, &[Property]),
        (new, after): (&Property, &[Property]),
        all: &mut Vec<Difference>,
    ) {
        if old.called() != new.called() {
            let says = format!("{title}: {} is now called {}.", name(old), name(new));
            all.push(self.one(Differs::Changed, says, false));
        }
        let mut facts = self.facts((old, before), (new, after));
        if old.field != new.field {
            let fact = format!(
                "it stands in the pages as `{}` now, and before as `{}`",
                safe(&new.field),
                safe(&old.field)
            );
            facts.push((fact, true));
        }
        // What nobody can see here is told all the same, or a yes would cover more than was read.
        let is_told = !facts.is_empty() || old.called() != new.called();
        if old != new && !is_told && !is_only_removed(old, new) {
            facts.push(("something in it changes that is too long to show here: open the kind".into(), true));
        }
        for (fact, look) in facts {
            all.push(self.one(Differs::Changed, format!("{title}, {}: {fact}.", name(new)), look));
        }
    }

    /// What is said of a property and was not before, each with whether a person must look at it closely.
    fn facts(
        &self,
        (old, before): (&Property, &[Property]),
        (new, after): (&Property, &[Property]),
    ) -> Vec<(String, bool)> {
        // Whatever a property gets one day must be told here too.
        let Property {
            id: _,
            name: _,
            field: _,
            was,
            kind,
            choices: _,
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
        } = new;
        let mut facts = Vec::new();
        let mut say = |fact: String, look: bool| facts.push((fact, look));
        if *kind != old.kind {
            say(
                turned("it is", old.kind.map(type_in_words), kind.map(type_in_words), "it has no type"),
                false,
            );
        }
        let words = |all: &[String]| all.iter().map(|one| format!("“{}”", safe(one))).collect::<Vec<_>>();
        let only = |all: &[String], other: &[String]| -> Vec<String> {
            all.iter().filter(|one| !other.contains(one)).cloned().collect()
        };
        let (more, less) = (only(was, &old.was), only(&old.was, was));
        if !more.is_empty() {
            say(format!("a page that says {} has it too", list(&words(&more))), false);
        }
        if !less.is_empty() {
            say(format!("a page that says {} no longer has it", list(&words(&less))), true);
        }
        if *was != old.was && more.is_empty() && less.is_empty() {
            say("its older words stand in another order".into(), false);
        }
        choices(old, new, &mut say);
        if *unit != old.unit {
            say(turned("its unit is", quoted(&old.unit), quoted(unit), "it has no unit"), false);
        }
        for (what, was, is) in [("lower", &old.min, min), ("upper", &old.max, max)] {
            if was != is {
                let (was, is) = (was.as_ref().map(ToString::to_string), is.as_ref().map(ToString::to_string));
                let none = format!("it has no {what} limit");
                say(turned(&format!("its {what} limit is"), was, is, &none), false);
            }
        }
        for (was, is, yes, no) in [
            (old.needed, *needed, "every page needs it", "a page no longer needs it"),
            (old.only_one, *only_one, "no two pages have the same", "two pages can have the same again"),
        ] {
            if was != is {
                let fact = if is { yes } else { no };
                say(fact.into(), false);
            }
        }
        if *to != old.to {
            let kind = |one: &Option<Pointer>| {
                one.as_ref().map(|one| format!("{} ({})", self.kind(&one.key), one.key))
            };
            let none = "it leads to pages of any kind";
            say(turned("it leads to pages of the kind", kind(&old.to), kind(to), none), false);
        }
        if *other_side != old.other_side {
            let begin = "the pages at its other end call these";
            let none = "the pages at its other end have no name for these";
            say(turned(begin, quoted(&old.other_side), quoted(other_side), none), false);
        }
        if *means != old.means {
            let none = "it means nothing for programs";
            say(
                turned(
                    "for programs it is",
                    old.means.map(meaning_in_words),
                    means.map(meaning_in_words),
                    none,
                ),
                false,
            );
        }
        if *formula != old.formula {
            let text = |one: &Option<String>, has: &[Property]| {
                one.as_deref().map(|stored| visible(&formula_in_words(stored, has)))
            };
            let none = "it is not worked out by a formula";
            say(turned("it is worked out as", text(&old.formula, before), text(formula, after), none), true);
        }
        if *from != old.from {
            let was = old.from.as_ref().map(|one| self.added(one, self.before));
            let is = from.as_ref().map(|one| self.added(one, self.after));
            say(turned("it is", was, is, "it is not added up from other pages"), true);
        }
        facts
    }

    /// What is added up, also of which pages.
    fn added(&self, from: &FromPages, kinds: &BTreeMap<Key, NamedKind<'_>>) -> String {
        if is_mark(&from.kind.key) {
            return CLOSED.to_owned();
        }
        let has = kinds.get(&from.kind.key).map(|one| whole(&from.kind.key, &one.all.properties));
        let has = has.unwrap_or_default();
        let called = format!("{} ({})", self.kind(&from.kind.key), from.kind.key);
        let all = added_in_words(from, &called, &has);
        let Some(only) = &from.only else { return all };
        format!("{all}: only where {}", asked(only, &has))
    }

    // What a kind does

    /// What stands beside the properties.
    fn beside(&self, old: &Collection, new: &Collection, title: &str, all: &mut Vec<Difference>) {
        // Whatever a collection or a kind gets one day must be told here too.
        let Collection { format: _, properties: _, views, pages, gives, page, kind } = new;
        let PageKind { does, checks, works, at, set } = kind;
        self.sentences(old, new, title, all);
        self.checks(old, new, title, all);
        let ids = |all: &[Sentence]| all.iter().map(|one| one.id.clone()).collect::<Vec<_>>();
        let (before, after) = (ids(&old.kind.does), ids(does));
        let is_turned = is_another_order(before.iter().map(String::as_str), after.iter().map(String::as_str));
        let check_ids = |all: &[KindCheck]| all.iter().map(|one| one.id.clone()).collect::<Vec<_>>();
        let (before, after) = (check_ids(&old.kind.checks), check_ids(checks));
        let are_checks_turned =
            is_another_order(before.iter().map(String::as_str), after.iter().map(String::as_str));
        let mut say = |says: String| all.push(self.one(Differs::Changed, says, false));
        if is_turned {
            say(format!("What {title} does stands in another order."));
        }
        if are_checks_turned {
            say(format!("The checks of {title} stand in another order."));
        }
        for who in works.iter().filter(|who| !old.kind.works.contains(who)) {
            say(format!("{} works with {title}. That gives no right.", short(&(self.called)(who))));
        }
        for who in old.kind.works.iter().filter(|who| !works.contains(who)) {
            say(format!("{} no longer works with {title}.", short(&(self.called)(who))));
        }
        if is_another_order(old.kind.works.iter().map(Key::as_str), works.iter().map(Key::as_str)) {
            say(format!("Who works with {title} stands in another order."));
        }
        let more = [
            (*views != old.views, "The views of"),
            (*pages != old.pages, "The order of the pages below"),
            (*gives != old.gives, "The kind that is given to the pages below"),
            (*page != old.page, "The look of the page of"),
            (*at != old.kind.at, "The place on the map of"),
            (*set != old.kind.set, "The ready-made set of"),
        ];
        for (_, what) in more.into_iter().filter(|(is_other, _)| *is_other) {
            say(format!("{what} {title} is another one."));
        }
    }

    fn sentences(&self, old: &Collection, new: &Collection, title: &str, all: &mut Vec<Difference>) {
        let after = whole(self.key, &new.properties);
        let before = with_names_of(whole(self.key, &old.properties), &after);
        let told = |one: &Sentence, has: &[Property]| {
            let rule = one.rule.as_ref().map_or_else(
                || "It is a note, and no program does it.".to_owned(),
                |rule| format!("What it does: {}", kind_rule_in_words(rule, has, self.called)),
            );
            let off = if one.on { "" } else { " It is switched off." };
            format!("“{}”. {rule}{off}", safe(&one.words))
        };
        let what = |one: &Sentence| if one.rule.is_some() { "rule" } else { "sentence" };
        for one in &new.kind.does {
            let Some(other) = old.kind.does.iter().find(|other| other.id == one.id) else {
                let says = format!("A new {} of {title}: {}", what(one), told(one, &after));
                all.push(self.one(Differs::New, says, one.rule.is_some()));
                continue;
            };
            let (was, is) = (told(other, &before), told(one, &after));
            let look = one.rule.is_some() || other.rule.is_some();
            if was != is {
                let says = format!("A {} of {title} changes. Before: {was} Now: {is}", what(one));
                all.push(self.one(Differs::Changed, says, look));
            } else if let Some(rule) = one.rule.as_ref()
                && kind_rule_problem(rule, &old.properties).is_some()
                && kind_rule_problem(rule, &new.properties).is_none()
            {
                let says = format!("A {} of {title} counts again: {}", what(one), told(one, &after));
                all.push(self.one(Differs::Changed, says, look));
            } else if one != other {
                let says = format!(
                    "A {} of {title} changes in a part that is too long to show here: open the kind. {is}",
                    what(one)
                );
                all.push(self.one(Differs::Changed, says, look));
            }
        }
        for one in old.kind.does.iter().filter(|one| !new.kind.does.iter().any(|other| other.id == one.id)) {
            let says = format!("A {} of {title} goes: {}", what(one), told(one, &before));
            all.push(self.one(Differs::Gone, says, one.rule.is_some()));
        }
    }

    fn checks(&self, old: &Collection, new: &Collection, title: &str, all: &mut Vec<Difference>) {
        let after = whole(self.key, &new.properties);
        let before = with_names_of(whole(self.key, &old.properties), &after);
        let told = |one: &KindCheck, has: &[Property]| {
            let holds = safe(&formula_in_words(&one.holds, has));
            format!("“{}”. What must hold: {holds}", safe(&one.words))
        };
        for one in &new.kind.checks {
            let says = match old.kind.checks.iter().find(|other| other.id == one.id) {
                None => {
                    self.one(Differs::New, format!("A new check of {title}: {}", told(one, &after)), true)
                }
                Some(other) if other != one => {
                    let (was, is) = (told(other, &before), told(one, &after));
                    let says = format!("A check of {title} changes. Before: {was}. Now: {is}");
                    self.one(Differs::Changed, says, true)
                }
                Some(_) => continue,
            };
            all.push(says);
        }
        let is_gone = |one: &&KindCheck| !new.kind.checks.iter().any(|other| other.id == one.id);
        for one in old.kind.checks.iter().filter(is_gone) {
            let says = format!("A check of {title} goes: {}", told(one, &before));
            all.push(self.one(Differs::Gone, says, true));
        }
    }
}

/// These with the names and words of now, so that another name alone changes no rule. Their units stay.
fn with_names_of(before: Vec<Property>, after: &[Property]) -> Vec<Property> {
    let named = |mut one: Property| {
        if let Some(now) = live(after).find(|other| other.id == one.id) {
            one.name.clone_from(&now.name);
            one.field.clone_from(&now.field);
        }
        one
    };
    before.into_iter().map(named).collect()
}

/// Several facts as one sentence.
fn list_of(facts: &[String]) -> String {
    match facts {
        [] => String::new(),
        [one] => one.clone(),
        [one, other] => format!("{one}, and {other}"),
        [first @ .., last] => format!("{}, and {last}", first.join(", ")),
    }
}

fn quoted(one: &Option<String>) -> Option<String> {
    one.as_deref().map(safe)
}

/// What something is now, and what it was before if there was something.
fn turned<T: ToString>(begins: &str, was: Option<T>, is: Option<T>, none: &str) -> String {
    match (was, is) {
        (None, Some(is)) => format!("{begins} {}", is.to_string()),
        (Some(was), Some(is)) => {
            format!("{begins} {} now, and before it was {}", is.to_string(), was.to_string())
        }
        (Some(was), None) => format!("{none} any more, and before it was {}", was.to_string()),
        (None, None) => none.into(),
    }
}

/// What one can choose, and could not before.
fn choices(old: &Property, new: &Property, say: &mut impl FnMut(String, bool)) {
    let live = |one: &Property| one.choices.iter().filter(|one| !one.removed).cloned().collect::<Vec<_>>();
    let (before, after) = (live(old), live(new));
    let (mut more, mut renamed) = (Vec::new(), Vec::new());
    for one in &after {
        match before.iter().find(|other| other.id == one.id) {
            None => {
                more.push(safe(&one.word));
                if !one.was.is_empty() {
                    renamed.push((format!("for the choice {} {}", safe(&one.word), also(&one.was)), false));
                }
            }
            Some(other) => {
                if other.word != one.word {
                    let fact =
                        format!("the choice {} is now called {}", safe(&other.word), safe(&one.word));
                    renamed.push((fact, false));
                }
                if other.was != one.was {
                    renamed.push((format!("for the choice {} {}", safe(&one.word), also(&one.was)), true));
                }
            }
        }
    }
    let less: Vec<String> = before
        .iter()
        .filter(|one| !after.iter().any(|other| other.id == one.id))
        .map(|one| safe(&one.word))
        .collect();
    if !more.is_empty() {
        say(format!("one can choose {}", list(&more)), false);
    }
    if !less.is_empty() {
        say(format!("one can no longer choose {}", list(&less)), true);
    }
    renamed.into_iter().for_each(|(fact, look)| say(fact, look));
    let ids = |all: &[Choice]| all.iter().map(|one| one.id.clone()).collect::<Vec<_>>();
    let (before, after) = (ids(&before), ids(&after));
    if is_another_order(before.iter().map(String::as_str), after.iter().map(String::as_str)) {
        say("its choices stand in another order".into(), false);
    }
}

/// Which older words count for a choice.
fn also(was: &[String]) -> String {
    let words: Vec<String> = was.iter().map(|one| format!("“{}”", safe(one))).collect();
    if words.is_empty() { "no older word counts".into() } else { format!("{} counts too", list(&words)) }
}

/// Whether two properties differ only in choices that were taken off before.
fn is_only_removed(old: &Property, new: &Property) -> bool {
    let live = |one: &Property| {
        let mut one = one.clone();
        one.choices.retain(|choice| !choice.removed);
        one
    };
    live(old) == live(new)
}

/// A condition in words.
fn asked(one: &Condition, has: &[Property]) -> String {
    let several = |all: &[Condition], between: &str| {
        let all: Vec<String> = all.iter().map(|one| asked(one, has)).collect();
        format!("({})", all.join(between))
    };
    let ask = match one {
        Condition::All(all) => return several(all, " and "),
        Condition::Any(all) => return several(all, " or "),
        Condition::Not(one) => return format!("not {}", asked(one, has)),
        Condition::One(ask) => ask,
    };
    let property = has.iter().find(|one| one.id == ask.property);
    let called = property.map_or_else(|| "something that is gone".into(), name);
    let choice = ask.choice.as_deref().map(|id| {
        let found = property.and_then(|one| one.choices.iter().find(|one| one.id == id));
        found.map_or_else(|| "a choice that is gone".into(), |one| safe(&one.word))
    });
    let value = [choice, Some(safe(&ask.value)).filter(|value| !value.is_empty())];
    let value: Vec<String> = value.into_iter().flatten().collect();
    let says = match ask.test {
        Test::Is => "is",
        Test::IsNot => "is not",
        Test::Has => "has in it",
        Test::Filled => "has a value",
        Test::Empty => "is empty",
        Test::Missing => "is not there",
        Test::Unfit => "does not fit",
        Test::Over => "is over",
        Test::Under => "is under",
    };
    [&[called, says.to_owned()][..], &value].concat().join(" ")
}
