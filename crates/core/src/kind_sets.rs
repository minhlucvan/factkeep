//! Ready-made sets of kinds to begin with. They are examples that people change as they like.

use factkeep_contract::{Choice, Color, FieldKind, Key, Pointer, Property, type_at};

/// A set of kinds that can be taken at once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadySet {
    /// What people read, and what programs name it by.
    pub name: &'static str,
    /// Its sign.
    pub icon: &'static str,
    /// Its kinds.
    pub kinds: Vec<ReadyKind>,
}

/// A kind of a set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadyKind {
    /// Its page.
    pub key: Key,
    /// What people call one page of it.
    pub name: &'static str,
    /// Its sign.
    pub icon: &'static str,
    /// Its colour.
    pub color: Color,
    /// What each page of it has.
    pub has: Vec<Property>,
    /// What it does. No program does any of it before there is a rule with a yes.
    pub does: &'static [&'static str],
}

fn thing(name: &str, kind: FieldKind) -> Property {
    let field = crate::word_for(name, |_| false);
    Property { id: field.clone(), name: Some(name.into()), field, kind: Some(kind), ..Property::default() }
}

fn needed(one: Property) -> Property {
    Property { needed: true, ..one }
}

fn leads(name: &str, to: &str) -> Property {
    Property { to: type_at(to).map(|key| Pointer { id: None, key }), ..thing(name, FieldKind::Page) }
}

fn status(name: &str, words: &[&str]) -> Property {
    let choices =
        words.iter().map(|word| Choice { id: (*word).into(), word: (*word).into(), ..Choice::default() });
    Property { choices: choices.collect(), ..thing(name, FieldKind::Choice) }
}

fn kind(
    word: &str,
    (name, icon, color): (&'static str, &'static str, Color),
    has: Vec<Property>,
    does: &'static [&'static str],
) -> Option<ReadyKind> {
    Some(ReadyKind { key: type_at(word)?, name, icon, color, has, does })
}

/// The sets, in the order that people see.
#[must_use]
pub fn ready_sets() -> Vec<ReadySet> {
    let agency = [
        kind(
            "client",
            ("Client", "people", Color::Blue),
            vec![needed(thing("Contact", FieldKind::Who)), thing("Since", FieldKind::Date)],
            &["When nobody wrote here for a month, tell Contact"],
        ),
        kind(
            "contract",
            ("Contract", "doc", Color::Grey),
            vec![
                needed(leads("Client", "client")),
                thing("Ends", FieldKind::Date),
                thing("Worth", FieldKind::Number),
            ],
            &["One month before Ends, make a task: ask whether they go on"],
        ),
        kind(
            "invoice",
            ("Invoice", "sheet", Color::Green),
            vec![
                needed(leads("Contract", "contract")),
                thing("Amount", FieldKind::Number),
                status("Status", &["draft", "sent", "paid"]),
            ],
            &["Sending it needs a yes"],
        ),
    ];
    let software = [
        kind(
            "release",
            ("Release", "flag", Color::Yellow),
            vec![thing("On", FieldKind::Date), status("Status", &["planned", "out"])],
            &["Needs a yes before it goes out"],
        ),
        kind(
            "feature",
            ("Feature", "bulb", Color::Blue),
            vec![
                leads("Release", "release"),
                needed(thing("Owner", FieldKind::Who)),
                status("Status", &["idea", "building", "done"]),
            ],
            &["When Status becomes building, make a task for Owner"],
        ),
        kind(
            "bug",
            ("Bug", "drop", Color::Red),
            vec![leads("Feature", "feature"), status("How bad", &["low", "high"])],
            &["When How bad is high, make a task at once"],
        ),
    ];
    let price =
        Property { min: Some(0.into()), max: Some(10_000.into()), ..thing("Price", FieldKind::Number) };
    let shop = [
        kind(
            "customer",
            ("Customer", "people", Color::Blue),
            vec![needed(thing("Address", FieldKind::Words)), thing("Contact", FieldKind::Who)],
            &[],
        ),
        kind(
            "product",
            ("Product", "box", Color::Orange),
            vec![price, thing("Stock", FieldKind::Number)],
            &["When Stock falls below 10, make a task: order again"],
        ),
        kind(
            "order",
            ("Order", "cart", Color::Green),
            vec![
                needed(leads("Customer", "customer")),
                needed(leads("Product", "product")),
                status("Status", &["new", "packed", "sent"]),
            ],
            &["When Status becomes sent, tell Contact of Customer"],
        ),
    ];
    let set = |name, icon, kinds: [Option<ReadyKind>; 3]| ReadySet {
        name,
        icon,
        kinds: kinds.into_iter().flatten().collect(),
    };
    vec![
        set("An agency", "people", agency),
        set("A software team", "box", software),
        set("A shop", "cart", shop),
    ]
}

#[cfg(test)]
mod tests {
    use factkeep_contract::{Collection, Face};

    use super::*;
    use crate::is_standard;

    /// Scenario: page-kinds: A set is taken and put back
    #[test]
    fn each_set_is_whole_and_leads_to_its_own_kinds() {
        let all = ready_sets();
        assert_eq!(all.iter().map(|set| set.kinds.len()).collect::<Vec<_>>(), [3, 3, 3]);
        for set in &all {
            let keys: Vec<&Key> = set.kinds.iter().map(|kind| &kind.key).collect();
            for kind in &set.kinds {
                assert!(!is_standard(&kind.key) && Face::is_sign(kind.icon), "{}", kind.name);
                let alone = Collection { properties: kind.has.clone(), ..Collection::default() };
                assert_eq!(alone.clash(), None, "{}", kind.name);
                for to in kind.has.iter().filter_map(|one| one.to.as_ref()) {
                    assert!(keys.contains(&&to.key), "{} leads out of its set", kind.name);
                }
                let mut fields: Vec<_> = kind.has.iter().map(|one| &one.field).collect();
                fields.sort();
                fields.dedup();
                assert_eq!(fields.len(), kind.has.len(), "{}", kind.name);
            }
        }
    }
}
