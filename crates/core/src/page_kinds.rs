//! The kinds of pages that come with Factkeep, and the words of a property that somebody adds.
//!
//! Nothing of this stands in a space until somebody changes it there. So a space from before opens as it was.

use std::collections::BTreeSet;

use factkeep_contract::{
    Artifact, Choice, Collection, Color, FieldKind, Key, KindCheck, KindRule, Mandate, Pointer, Property,
    Sentence, Then, When, Whom, type_at,
};

use crate::formula::reading::ids_in;
use crate::hints::OF_VAULT;

/// A kind that comes with Factkeep.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Standard {
    /// Its page.
    pub key: Key,
    /// What people call one page of it.
    pub name: &'static str,
    /// Its sign.
    pub icon: &'static str,
    /// Its colour.
    pub color: Color,
    /// What it is for.
    pub about: &'static str,
    /// The text of a new page.
    pub begins: &'static str,
    /// What each page of it has.
    pub has: Vec<Property>,
    /// Those of its properties that Factkeep itself needs, by their ids.
    pub locked: &'static [&'static str],
    /// What it does. Factkeep itself does these, so each must be true: a comment beside it names the test that shows it.
    pub does: Vec<Fixed>,
}

/// Something that a kind with Factkeep does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fixed {
    /// Its name for programs.
    pub id: &'static str,
    /// What people read.
    pub words: &'static str,
}

const fn fixed(id: &'static str, words: &'static str) -> Fixed {
    Fixed { id, words }
}

fn property(id: &str, name: &str, kind: FieldKind) -> Property {
    Property {
        id: id.into(),
        name: Some(name.into()),
        field: id.into(),
        kind: Some(kind),
        ..Property::default()
    }
}

/// The kinds that come with Factkeep, in the order that people see.
#[must_use]
pub fn standard() -> Vec<Standard> {
    let at = |name: &str| type_at(name).map(|key| Pointer { id: None, key });
    let states = ["To do", "In work", "Waits for a yes", "Done"];
    let states = states.iter().map(|word| Choice {
        id: word.to_lowercase().replace(' ', "_"),
        word: (*word).into(),
        ..Choice::default()
    });
    let all = [
        (
            "task",
            ("Task", "tick", Color::Pink),
            "Work for a person or an agent. It stands where the work belongs.",
            "",
            vec![
                property("task_who", "Who", FieldKind::Who),
                property("task_until", "Until", FieldKind::Date),
                Property { choices: states.collect(), ..property("task_state", "State", FieldKind::Status) },
                property("task_page", "Page", FieldKind::Page),
            ],
            &["task_who", "task_until", "task_state", "task_page"][..],
            // A page of this kind says nothing to anybody by itself: a list of tasks reads the tasks, and not these fields.
            Vec::new(),
        ),
        (
            "project",
            ("Project", "flag", Color::Yellow),
            "A page with an end: what we want, by when, and the tasks on the way.",
            "## What we want\n\n## Done means\n",
            vec![
                Property { needed: true, ..property("looked_after_by", "Looks after it", FieldKind::Who) },
                property("project_until", "Until", FieldKind::Date),
            ],
            &[],
            Vec::new(),
        ),
        (
            "decision",
            ("Decision", "bulb", Color::Yellow),
            "What we decided and why, so that nobody has to ask again.",
            "## What we decided\n\n## Why\n\n## What would change our mind\n",
            vec![
                Property { needed: true, ..property("decided_by", "Who decided", FieldKind::Who) },
                property("decided_on", "On", FieldKind::Date),
                Property { to: at("project"), ..property("decided_about", "About", FieldKind::Page) },
            ],
            &[],
            vec![
                // an_agent_cannot_approve_with_a_tool
                fixed("yes", "Only a person can say yes to it"),
                fixed("stale", "Pages that rest on it are out of date when it changes"),
            ],
        ),
        (
            "meeting",
            ("Meeting", "people", Color::Blue),
            "Who was there and what came out of it.",
            "## What we talked about\n\n## What we decided\n",
            vec![
                Property { needed: true, ..property("met_on", "When", FieldKind::Date) },
                property("met_who", "Who was there", FieldKind::Who),
                Property { to: at("project"), ..property("met_about", "About", FieldKind::Page) },
            ],
            &[],
            Vec::new(),
        ),
        (
            "policy",
            ("Policy", "policy", Color::Green),
            "What we want. Agents find these among the rules of a place.",
            "## What we want, in one sentence\n",
            Vec::new(),
            &[],
            vec![
                // the test of the rules in crates/cli/tests/server/map.rs
                fixed("given", "Agents find it among the rules of a place"),
                // the_approved_policy_holds_while_a_newer_one_waits
                fixed("people", "A change holds only after a person says yes"),
            ],
        ),
        (
            "mandate",
            ("Mandate", "seal", Color::Yellow),
            "What an agent may do without asking.",
            "",
            vec![
                property("mandate_who", "Who", FieldKind::Who),
                property("mandate_where", "Where", FieldKind::Page),
                property("mandate_limit", "How far", FieldKind::Words),
            ],
            &["mandate_who", "mandate_where", "mandate_limit"],
            vec![
                fixed("yes", "Says yes in the place of a person, as far as it goes"),
                // a_mandate_stops_when_who_gave_it_may_no_longer_approve
                fixed("stops", "Stops when who gave it may no longer say yes"),
            ],
        ),
    ];
    let made = all.into_iter().filter_map(|(word, (name, icon, color), about, begins, has, locked, does)| {
        Some(Standard { key: type_at(word)?, name, icon, color, about, begins, has, locked, does })
    });
    made.collect()
}

/// Whether a kind with Factkeep has this address.
#[must_use]
pub fn is_standard(key: &Key) -> bool {
    standard().iter().any(|one| one.key == *key)
}

/// Why the page of a kind with Factkeep cannot be written like this, or nothing. `from` is where it stood before.
#[must_use]
pub fn standard_page_problem(key: &Key, from: Option<&Key>, page: Option<&Artifact>) -> Option<String> {
    let is_moved = from.is_some_and(is_standard);
    let key = from.filter(|_| is_moved).unwrap_or(key);
    let standard = standard().into_iter().find(|one| one.key == *key)?;
    let name = standard.name;
    let help = "Factkeep itself needs it. You can write in its page, and add things to it";
    if is_moved {
        return Some(format!("the kind {name} stays where it is: {help}"));
    }
    let page = page?;
    if page.trashed {
        return Some(format!("the kind {name} cannot be thrown away: {help}"));
    }
    (page.title != name).then(|| format!("the kind {name} keeps its name: {help}"))
}

/// The kind that a page has because of where it stands, whatever it says itself.
#[must_use]
pub fn kind_by_place(key: &Key) -> Option<Key> {
    let is_policy = key.as_str().strip_prefix("policies/").is_some_and(|name| !name.is_empty());
    let word = if Mandate::is_place(key) {
        "mandate"
    } else if is_policy {
        "policy"
    } else {
        return None;
    };
    type_at(word)
}

/// What a kind with Factkeep has here: its own things, and what people changed or added. What Factkeep needs stays as it
/// is, whatever somebody wrote.
#[must_use]
pub fn with_standard(standard: &Standard, stored: &[Property]) -> Vec<Property> {
    let is_locked = |id: &str| standard.locked.contains(&id);
    let own = standard.has.iter().map(|one| {
        let stored = stored.iter().find(|other| other.id == one.id).filter(|_| !is_locked(&one.id));
        stored.unwrap_or(one).clone()
    });
    let more = stored.iter().filter(|one| !standard.has.iter().any(|own| own.id == one.id));
    own.chain(more.cloned()).collect()
}

/// The sentences of a kind that count: they are on, and exactly the same as a person approved. So a change of a sentence
/// stops it until the next yes, and so does a change of a property that it names. Nobody can switch one on by writing it.
///
/// Give both with the things that come with Factkeep: see [`with_standard`].
#[must_use]
pub fn counting<'a>(now: &'a Collection, approved: Option<&Collection>) -> Vec<&'a Sentence> {
    let is_same = |one: &Sentence, other: &Sentence| (&one.id, &one.words) == (&other.id, &other.words);
    let is_approved = |one: &&Sentence| {
        let Some((rule, then)) = one.rule.as_ref().zip(approved) else { return false };
        then.kind.does.iter().any(|other| is_same(one, other) && other.rule.as_ref() == Some(rule))
            && named_in(rule).all(|id| means_the_same(id, &now.properties, &then.properties))
    };
    now.kind.does.iter().filter(|one| one.on).filter(is_approved).collect()
}

/// The checks of a kind that count: exactly the same as a person approved, with all that they ask. So nobody can keep
/// others from writing with a check that no person said yes to.
///
/// Give both with the things that come with Factkeep: see [`with_standard`].
#[must_use]
pub fn checks_that_count<'a>(now: &'a Collection, approved: Option<&Collection>) -> Vec<&'a KindCheck> {
    let Some(then) = approved else { return Vec::new() };
    let has_its_unit = |id: &str| {
        let unit =
            |all: &Collection| all.properties.iter().find(|one| one.id == id).map(|one| one.unit.clone());
        unit(now) == unit(then)
    };
    let counts = |one: &&KindCheck| {
        let ids = ids_in(&one.holds);
        then.kind.checks.contains(one)
            && ids.iter().all(|id| means_the_same(id, &now.properties, &then.properties))
            && named_through(ids.iter().map(String::as_str), &now.properties)
                .iter()
                .all(|id| has_its_unit(id))
    };
    now.kind.checks.iter().filter(counts).collect()
}

/// These properties and all that they are worked out from on the same page, by their ids. A circle ends too.
pub(crate) fn named_through<'a>(
    ids: impl IntoIterator<Item = &'a str>,
    properties: &[Property],
) -> BTreeSet<String> {
    let mut left: Vec<String> = ids.into_iter().map(str::to_owned).collect();
    let mut found = BTreeSet::new();
    while let Some(id) = left.pop() {
        let formula = properties.iter().find(|one| one.id == id).and_then(|one| one.formula.as_deref());
        if found.insert(id) {
            left.extend(formula.map(ids_in).unwrap_or_default());
        }
    }
    found
}

/// The properties that a rule names, by their ids.
fn named_in(rule: &KindRule) -> impl Iterator<Item = &str> {
    let waits = match &rule.when {
        When::Becomes { property, .. } | When::Changes { property } | When::Before { property, .. } => {
            Some(property)
        }
        When::Approved | When::Quiet { .. } => None,
    };
    let whom = match &rule.then {
        Then::Task { whom, .. } => whom.as_ref(),
        Then::Tell { whom, .. } => Some(whom),
    };
    let whom = whom.and_then(|whom| match whom {
        Whom::Property(id) => Some(id),
        Whom::Is(_) => None,
    });
    waits.into_iter().chain(whom).map(String::as_str)
}

/// Whether a property is read as it was when a person said yes to a rule that names it. What people call it does not
/// matter, nor do more choices. A worked-out one is read as it was if all that it is worked out from is.
fn means_the_same(id: &str, now: &[Property], then: &[Property]) -> bool {
    named_through([id], now).iter().all(|id| is_read_the_same(id, now, then))
}

fn is_read_the_same(id: &str, now: &[Property], then: &[Property]) -> bool {
    let find = |all: &[Property]| all.iter().find(|one| one.id == id && !one.removed).cloned();
    let Some((now, then)) = find(now).zip(find(then)) else { return false };
    (&now.field, &now.was, now.kind) == (&then.field, &then.was, then.kind)
        && (&now.formula, &now.from) == (&then.formula, &then.from)
        && then.choices.iter().all(|choice| now.choices.contains(choice))
}

/// What an agent would change about a kind that only a person changes, in words. An agent can add a thing, a choice, a limit
/// where there is none, a sentence, and the rule of a sentence or a check, which both wait for a yes.
#[must_use]
pub fn beyond_an_agent(before: &Collection, after: &Collection) -> Option<String> {
    for was in &before.properties {
        let Some(is) = after.properties.iter().find(|one| one.id == was.id) else {
            return Some(format!("takes {} away", was.called()));
        };
        let choices_stay = was.choices.iter().all(|one| is.choices.contains(one));
        let has_limits = was.min.is_some() || was.max.is_some();
        let same = Property { choices: was.choices.clone(), ..is.clone() };
        let same = if has_limits { same } else { Property { min: None, max: None, ..same } };
        if !choices_stay || same != *was {
            return Some(format!("changes {}", was.called()));
        }
    }
    for was in &before.kind.does {
        let is = after.kind.does.iter().find(|one| one.id == was.id);
        if is.is_none_or(|is| (&is.words, is.on) != (&was.words, was.on)) {
            return Some(format!("changes the sentence \u{201c}{}\u{201d}", was.words));
        }
    }
    if let Some(was) = before.kind.checks.iter().find(|was| !after.kind.checks.contains(was)) {
        return Some(format!("changes the check \u{201c}{}\u{201d}", was.words));
    }
    if before.gives != after.gives {
        return Some("changes which kind the pages have".into());
    }
    let said = |one: &Collection| (one.kind.works.clone(), one.kind.set.clone());
    (said(before) != said(after)).then(|| "changes who works with it".into())
}

/// These words mean something in every page, so no property gets one of them.
const OF_PAGES: [&str; 3] = ["icon", "color", "cover"];

/// The word in the pages for a property that people call this. It is plain, belongs to nobody else, and `is_taken` says
/// which words mean something already.
#[must_use]
pub fn word_for(name: &str, is_taken: impl Fn(&str) -> bool) -> String {
    let mut word = String::new();
    for sign in name.trim().to_lowercase().chars() {
        if sign.is_alphanumeric() {
            word.push(sign);
        } else if !word.is_empty() && !word.ends_with('_') {
            word.push('_');
        }
    }
    let word = word.trim_end_matches('_');
    let word = if word.is_empty() { "property" } else { word };
    let is_kept = |word: &str| OF_VAULT.contains(&word) || OF_PAGES.contains(&word);
    let word = if is_kept(word) { format!("page_{word}") } else { word.to_owned() };
    let more = (2..).map(|number| format!("{word}_{number}"));
    std::iter::once(word.clone()).chain(more).find(|word| !is_taken(word)).unwrap_or(word)
}

#[cfg(test)]
mod tests {
    use factkeep_contract::{PageKind, Test};

    use super::*;

    fn key(text: &str) -> Key {
        Key::parse(text).unwrap()
    }

    /// Scenario: page-kinds: The kinds with Factkeep
    #[test]
    fn the_kinds_with_factkeep_are_right_as_they_are() {
        let all = standard();
        let names: Vec<_> = all.iter().map(|one| one.name).collect();
        assert_eq!(names, ["Task", "Project", "Decision", "Meeting", "Policy", "Mandate"]);
        let meeting = &all[3];
        let has: Vec<_> = meeting.has.iter().map(Property::called).collect();
        assert_eq!(has, ["When", "Who was there", "About"]);
        assert_eq!(meeting.begins, "## What we talked about\n\n## What we decided\n");
        for one in &all {
            let alone = Collection { properties: one.has.clone(), ..Collection::default() };
            assert_eq!(alone.clash(), None, "{}", one.name);
            assert!(one.has.iter().all(|has| !OF_VAULT.contains(&has.field.as_str())), "{}", one.name);
            assert!(one.locked.iter().all(|id| one.has.iter().any(|has| has.id == **id)), "{}", one.name);
        }
    }

    /// Scenario: page-kinds: Somebody writes over what Factkeep needs
    #[test]
    fn what_factkeep_needs_stays() {
        let task = standard().remove(0);
        let mut stored = task.has.clone();
        stored[0].name = Some("Anybody".into());
        stored[2].removed = true;
        stored.push(property("effort", "Effort", FieldKind::Number));
        let has = with_standard(&task, &stored);
        assert_eq!(has[..4], task.has[..]);
        assert_eq!(has[4].called(), "Effort");
        let project = standard().remove(1);
        let mut stored = project.has.clone();
        stored[1].name = Some("Ends".into());
        assert_eq!(with_standard(&project, &stored)[1].called(), "Ends");
    }

    /// Scenario: page-kinds: The place says the kind
    #[test]
    fn policies_and_mandates_are_known_by_their_place() {
        assert_eq!(kind_by_place(&key("policies/seeds")), Some(key("types/policy")));
        assert_eq!(kind_by_place(&key("varieties/mandates/stock")), Some(key("types/mandate")));
        for other in ["policies", "varieties/policies/seeds", "varieties/krim"] {
            assert_eq!(kind_by_place(&key(other)), None, "{other}");
        }
    }

    /// Scenario: page-kinds: An agent adds and changes nothing
    #[test]
    fn an_agent_adds_to_a_kind_and_changes_nothing() {
        let sentence = |id: &str, on| Sentence { id: id.into(), words: "Ask".into(), on, rule: None };
        let before = Collection {
            properties: vec![Property {
                choices: vec![Choice { id: "1".into(), word: "red".into(), ..Choice::default() }],
                ..property("colour", "Colour", FieldKind::Choice)
            }],
            kind: PageKind { does: vec![sentence("a", true)], ..PageKind::default() },
            ..Collection::default()
        };
        let with = |change: &dyn Fn(&mut Collection)| {
            let mut after = before.clone();
            change(&mut after);
            beyond_an_agent(&before, &after)
        };
        let more = |all: &mut Collection| {
            all.properties[0].choices.push(Choice {
                id: "2".into(),
                word: "blue".into(),
                ..Choice::default()
            });
            all.properties[0].max = Some(3.into());
            all.properties.push(property("size", "Size", FieldKind::Number));
            all.kind.does.push(sentence("b", true));
            all.kind.does[0].rule =
                Some(KindRule { when: When::Approved, then: Then::Task { words: "Ask".into(), whom: None } });
        };
        assert_eq!(with(&more), None);
        assert_eq!(with(&|all| all.properties.clear()).unwrap(), "takes Colour away");
        for change in [
            |all: &mut Collection| all.properties[0].field = "paint".into(),
            |all: &mut Collection| all.properties[0].needed = true,
            |all: &mut Collection| all.properties[0].removed = true,
            |all: &mut Collection| all.properties[0].choices[0].word = "pink".into(),
            |all: &mut Collection| all.kind.does[0].on = false,
            |all: &mut Collection| all.kind.does.clear(),
            |all: &mut Collection| all.kind.works.push(key("agents/stock")),
        ] {
            assert!(with(&change).is_some());
        }
    }

    /// Scenario: kind-actions: A rule that nobody approved
    #[test]
    fn only_what_a_person_approved_counts() {
        let rule = |days| KindRule {
            when: When::Quiet { days },
            then: Then::Task { words: "Ask".into(), whom: None },
        };
        let one = |on, rule| Collection {
            kind: PageKind {
                does: vec![Sentence { id: "a".into(), words: "Ask".into(), on, rule }],
                ..PageKind::default()
            },
            ..Collection::default()
        };
        let approved = one(true, Some(rule(30)));
        assert_eq!(counting(&approved, None).len(), 0);
        assert_eq!(counting(&approved, Some(&approved)).len(), 1);
        assert_eq!(
            counting(&one(true, Some(rule(1))), Some(&approved)).len(),
            0,
            "it says something else now"
        );
        assert_eq!(counting(&one(false, Some(rule(30))), Some(&approved)).len(), 0);
        assert_eq!(counting(&one(true, None), Some(&one(true, None))).len(), 0, "a note does nothing");
        let mut reworded = approved.clone();
        reworded.kind.does[0].words = "Tell nobody".into();
        assert_eq!(counting(&reworded, Some(&approved)).len(), 0, "people read something else now");
    }

    /// Scenario: kind-actions: What a rule names changes
    #[test]
    fn a_rule_stops_if_what_it_names_means_something_else() {
        let choice = |id: &str, word: &str| Choice { id: id.into(), word: word.into(), ..Choice::default() };
        let state = Property {
            choices: vec![choice("a", "low"), choice("b", "high")],
            ..property("p-1", "How bad", FieldKind::Choice)
        };
        let when = When::Becomes { property: "p-1".into(), test: Test::Is, value: "high".into() };
        let whom = Some(Whom::Property("p-2".into()));
        let rule = KindRule { when, then: Then::Task { words: "Look".into(), whom } };
        let does = vec![Sentence { id: "s".into(), words: "Look at it".into(), on: true, rule: Some(rule) }];
        let approved = Collection {
            properties: vec![
                state,
                property("p-2", "Owner", FieldKind::Who),
                property("p-3", "On", FieldKind::Date),
            ],
            kind: PageKind { does, ..PageKind::default() },
            ..Collection::default()
        };
        let after = |change: &dyn Fn(&mut Vec<Property>)| {
            let mut now = approved.clone();
            change(&mut now.properties);
            counting(&now, Some(&approved)).len()
        };
        assert_eq!(after(&|_| {}), 1);
        assert_eq!(after(&|all| all[0].name = Some("Damage".into())), 1, "only people read the name");
        assert_eq!(after(&|all| all[0].choices.push(choice("c", "worse"))), 1);
        assert_eq!(after(&|all| all[2].field = "day".into()), 1, "the rule does not name it");
        assert_eq!(after(&|all| all[0].field = "place".into()), 0);
        assert_eq!(after(&|all| all[0].kind = Some(FieldKind::Words)), 0);
        assert_eq!(after(&|all| all[0].choices[1].word = "low".into()), 0);
        assert_eq!(after(&|all| all[1].removed = true), 0);
        assert_eq!(after(&|all| drop(all.remove(1))), 0);
    }

    /// Scenario: computed-values: A check that nobody approved
    /// Scenario: computed-values: What a formula stands on changes
    #[test]
    fn a_yes_ends_when_what_is_worked_out_means_something_else() {
        let worked = |id: &str, formula: &str| Property {
            formula: Some(formula.into()),
            ..property(id, id, FieldKind::Number)
        };
        let when = When::Becomes { property: "left".into(), test: Test::Under, value: "100".into() };
        let rule = KindRule { when, then: Then::Task { words: "Order".into(), whom: None } };
        let approved = Collection {
            properties: vec![
                property("stock", "Stock", FieldKind::Number),
                worked("good", "{stock} / 2"),
                worked("left", "{good} - 1"),
                property("note", "Note", FieldKind::Words),
            ],
            kind: PageKind {
                does: vec![Sentence { id: "s".into(), words: "Order".into(), on: true, rule: Some(rule) }],
                checks: vec![KindCheck { id: "c".into(), words: "Some".into(), holds: "{left} > 0".into() }],
                ..PageKind::default()
            },
            ..Collection::default()
        };
        let after = |change: &dyn Fn(&mut Collection)| {
            let mut now = approved.clone();
            change(&mut now);
            (counting(&now, Some(&approved)).len(), checks_that_count(&now, Some(&approved)).len())
        };
        assert_eq!(checks_that_count(&approved, None).len(), 0);
        assert_eq!(after(&|_| {}), (1, 1));
        assert_eq!(after(&|all| all.properties[3].kind = None), (1, 1));
        assert_eq!(
            after(&|all| all.properties[1].formula = Some("{stock}".into())),
            (0, 0),
            "two steps away"
        );
        assert_eq!(after(&|all| all.properties[0].field = "left_over".into()), (0, 0));
        assert_eq!(after(&|all| all.properties[0].unit = Some("kg".into())), (1, 0));
        assert_eq!(after(&|all| all.kind.checks[0].holds = "{left} > 1".into()), (1, 0));
        assert_eq!(after(&|all| all.kind.checks[0].words = "None".into()), (1, 0));
        // A circle that somebody stored by hand ends.
        let mut round = approved.clone();
        round.properties[1].formula = Some("{left}".into());
        assert_eq!(counting(&round, Some(&round)).len(), 1);

        // An agent adds a check, which waits for a yes, and changes none. Nor does it change a formula.
        let beyond = |change: &dyn Fn(&mut Collection)| {
            let mut now = approved.clone();
            change(&mut now);
            beyond_an_agent(&approved, &now)
        };
        let new = KindCheck { id: "d".into(), words: "More".into(), holds: "{stock} > 0".into() };
        assert_eq!(beyond(&|all| all.kind.checks.push(new.clone())), None);
        assert_eq!(beyond(&|all| all.properties.push(worked("more", "{stock}"))), None);
        assert!(beyond(&|all| all.kind.checks.clear()).unwrap().contains("\u{201c}Some\u{201d}"));
        assert!(beyond(&|all| all.kind.checks[0].holds = "yes".into()).is_some());
        assert!(beyond(&|all| all.properties[1].formula = Some("1".into())).is_some());
        let new = crate::since_a_yes(&approved.properties, &round.properties).first;
        assert_eq!(new, ["good"], "a page of the kind says that its formula is new");
    }

    #[test]
    fn a_new_property_gets_a_word_of_its_own() {
        let word = |name: &str| word_for(name, |word| word == "stock");
        assert_eq!(word("Next visit"), "next_visit");
        assert_eq!(word("Stock"), "stock_2");
        assert_eq!(word("Status"), "page_status", "a vault reads `status` for itself");
        assert_eq!(word("Cover"), "page_cover");
        assert_eq!(word("Größe (cm)"), "größe_cm");
        assert_eq!(word("?"), "property");
    }
}
