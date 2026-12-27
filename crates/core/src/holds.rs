//! Which rules hold for a place, and the one line that a place says about itself.

use factkeep_contract::{Key, Timestamp};
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

use crate::fields::{Field, FieldValue};
use crate::scopes::{HOW_WE_WORK, pages};

/// The places at the top of a space whose pages hold for all of it.
const FOR_ALL: [&str; 2] = ["handbook", "policies"];
/// Says the same as no `holds_for` at all.
const EVERYONE: &str = "everyone";
/// The longest line about a place, in letters.
const LONGEST_LINE: usize = 160;

/// Whether an approved rule holds now, by its own properties `holds_for`, `from` and `until`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Holds {
    /// It does. `only_for` has the words that name no place, such as a role: whoever reads must judge these.
    Yes {
        /// For whom, in its own words.
        only_for: Vec<String>,
        /// Whether it is for everyone in the space.
        for_all: bool,
    },
    /// Only for other places.
    Elsewhere,
    /// Its first day is still to come.
    NotYet,
    /// Its last day is over.
    Ended,
    /// This property is no day, so nobody can say. It is shown with this, because a rule must not vanish by a slip.
    Unclear(&'static str),
}

/// Whether what a person approves at this key is a rule for this place, or for the whole space if there is none.
#[must_use]
pub fn is_rule_for(key: &Key, scope: Option<&Key>) -> bool {
    key.as_str().split('/').next().is_some_and(|top| FOR_ALL.contains(&top))
        || match scope {
            Some(scope) => pages(scope).contains(key),
            None => key.as_str() == HOW_WE_WORK,
        }
}

/// Whether a rule with these properties holds on this day, such as `2026-06-01`. Both ends count. `is_place` knows which
/// words are places of the space. Without a scope, a rule for a place holds too, and says for which.
#[must_use]
pub fn holds_now(
    fields: &[Field],
    scope: Option<&Key>,
    today: &str,
    is_place: impl Fn(&Key) -> bool,
) -> Holds {
    let days = days(fields, today);
    match days.stands {
        Stands::Ended => return Holds::Ended,
        Stands::Later => return Holds::NotYet,
        Stands::Now => {}
    }
    if let Some(unclear) = days.unclear.first() {
        return Holds::Unclear(unclear);
    }
    let words = for_whom(fields);
    if words.is_empty() {
        return Holds::Yes { only_for: Vec::new(), for_all: true };
    }
    let place = |word: &String| Key::parse(word).ok().filter(|key| is_place(key));
    let is_here = |place: Key| scope.is_some_and(|scope| scope.is_within(&place));
    if words.iter().filter_map(place).any(is_here) {
        return Holds::Yes { only_for: Vec::new(), for_all: false };
    }
    let only_for: Vec<_> =
        words.into_iter().filter(|word| scope.is_none() || place(word).is_none()).collect();
    if only_for.is_empty() { Holds::Elsewhere } else { Holds::Yes { only_for, for_all: false } }
}

/// Where a rule stands between its first and its last day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stands {
    /// It holds now, as far as anyone can tell.
    Now,
    /// Its first day is still to come.
    Later,
    /// Its last day is over.
    Ended,
}

/// The first and the last day of a rule, as they can be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Days {
    /// Where it stands.
    pub stands: Stands,
    /// Its first day, such as `2026-06-01`.
    pub from: Option<String>,
    /// Its last day. It still holds then.
    pub until: Option<String>,
    /// The properties that are no day.
    pub unclear: Vec<&'static str>,
}

/// The days of a rule, seen on this day. One that nobody can read is told, and does not hide the rule.
#[must_use]
pub fn days(fields: &[Field], today: &str) -> Days {
    let (from, until) = (day(fields, "from"), day(fields, "until"));
    let unclear = [&from, &until].into_iter().filter_map(|day| day.as_ref().err().copied()).collect();
    let (from, until) = (from.unwrap_or_default(), until.unwrap_or_default());
    // What has ended for sure has ended, whatever the other day says.
    let stands = if until.as_deref().is_some_and(|last| last < today) {
        Stands::Ended
    } else if from.as_deref().is_some_and(|first| first > today) {
        Stands::Later
    } else {
        Stands::Now
    };
    Days { stands, from, until, unclear }
}

/// For whom a rule is, in its own words. None means everyone.
#[must_use]
pub fn for_whom(fields: &[Field]) -> Vec<String> {
    let words = words(fields, "holds_for");
    if words.iter().any(|word| word.eq_ignore_ascii_case(EVERYONE)) { Vec::new() } else { words }
}

/// The words of a property. Nothing and no words are the same here.
fn words(fields: &[Field], name: &str) -> Vec<String> {
    let held = fields.iter().find(|field| field.name == name).map(|field| &field.held);
    let words = match held {
        None | Some(FieldValue::Nothing) => Vec::new(),
        Some(FieldValue::One(word) | FieldValue::AsIs(word)) => vec![word.clone()],
        Some(FieldValue::Many(words)) => words.clone(),
    };
    words.into_iter().filter(|word| !word.trim().is_empty()).collect()
}

/// A day such as `2026-06-01`, written so that days can be compared as words.
fn day(fields: &[Field], name: &'static str) -> Result<Option<String>, &'static str> {
    match words(fields, name).as_slice() {
        [] => Ok(None),
        [day] if Timestamp::end_of_day(day, 0).is_ok() => Ok(Some(day.clone())),
        _ => Err(name),
    }
}

/// The first sentence of a page, without its properties and headings. Nothing if it has none: nobody makes one up.
#[must_use]
pub fn first_sentence(text: &str) -> Option<String> {
    let (mut said, mut is_in) = (String::new(), false);
    for event in Parser::new_ext(text, Options::ENABLE_YAML_STYLE_METADATA_BLOCKS | Options::ENABLE_TABLES) {
        match event {
            Event::Start(Tag::Paragraph) => is_in = true,
            Event::End(TagEnd::Paragraph) if !said.trim().is_empty() => break,
            // Only words that stand for themselves, and none of a list or a quotation, say what a place is.
            Event::Start(Tag::Item | Tag::BlockQuote(_)) if !is_in => return None,
            Event::Text(words) | Event::Code(words) if is_in => said.push_str(&words),
            Event::SoftBreak | Event::HardBreak if is_in => said.push(' '),
            _ => {}
        }
    }
    let line = said.split_whitespace().collect::<Vec<_>>().join(" ");
    let ends = |(at, sign): (usize, char)| {
        let end = at + sign.len_utf8();
        (matches!(sign, '.' | '!' | '?') && line[end..].starts_with(' ')).then_some(end)
    };
    let line = &line[..line.char_indices().find_map(ends).unwrap_or(line.len())];
    if line.chars().count() <= LONGEST_LINE {
        return (!line.is_empty()).then(|| line.to_owned());
    }
    Some(line.chars().take(LONGEST_LINE - 1).chain(['…']).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fields::fields;
    use crate::testing::key;

    fn holds(front: &str, scope: Option<&str>, today: &str) -> Holds {
        let fields = fields(&format!("---\n{front}\n---\n\nText\n"));
        let places = ["sales", "sales/eu", "travel"].map(key);
        holds_now(&fields, scope.map(key).as_ref(), today, |one| places.contains(one))
    }

    fn yes(words: &[&str]) -> Holds {
        Holds::Yes { only_for: words.iter().map(|word| (*word).to_owned()).collect(), for_all: false }
    }

    const ALL: Holds = Holds::Yes { only_for: Vec::new(), for_all: true };

    #[test]
    fn the_handbook_and_the_pages_above_a_place_are_its_rules() {
        let is = |name: &str, scope: Option<&str>| is_rule_for(&key(name), scope.map(key).as_ref());
        for scope in [None, Some("sales"), Some("sales/eu")] {
            assert!(is("handbook/travel", scope) && is("handbook", scope) && is("how-we-work", scope));
            assert!(!is("notes/handbook/travel", scope) && !is("sales/policies/travel", scope));
            assert!(is("policies/travel", scope), "a policy is a rule as much as the handbook");
            assert!(!is("agents/scout", scope) && !is("sales/tips/a", scope), "these come in their own way");
        }
        assert!(is("sales/how-we-work", Some("sales/eu")) && is("sales/how-we-work", Some("sales")));
        assert!(!is("sales/how-we-work", None) && !is("sales/how-we-work", Some("travel")));
        assert!(!is("sales/eu/how-we-work", Some("sales")));
    }

    #[test]
    fn a_rule_can_be_for_some_places() {
        assert_eq!(holds("type: policy", Some("sales"), "2026-06-01"), ALL);
        assert_eq!(holds("holds_for: Everyone", None, "2026-06-01"), ALL);
        assert_eq!(holds("holds_for: sales", Some("sales"), "2026-06-01"), yes(&[]));
        assert_eq!(holds("holds_for: sales", Some("sales/eu"), "2026-06-01"), yes(&[]));
        assert_eq!(holds("holds_for: sales", Some("travel"), "2026-06-01"), Holds::Elsewhere);
        assert_eq!(holds("holds_for: [travel, sales]", Some("sales"), "2026-06-01"), yes(&[]));
        assert_eq!(holds("holds_for: sales", None, "2026-06-01"), yes(&["sales"]));
    }

    #[test]
    fn a_role_is_told_and_not_judged() {
        assert_eq!(holds("holds_for: Drivers", Some("sales"), "2026-06-01"), yes(&["Drivers"]));
        assert_eq!(holds("holds_for: [travel, Drivers]", Some("sales"), "2026-06-01"), yes(&["Drivers"]));
    }

    /// Scenario: space-map: A policy has ended
    #[test]
    fn a_rule_has_a_first_and_a_last_day() {
        let on = |today| holds("from: 2026-02-01\nuntil: 2026-05-31", Some("sales"), today);
        assert_eq!(on("2026-01-31"), Holds::NotYet);
        assert_eq!([on("2026-02-01"), on("2026-05-31")], [ALL, ALL]);
        assert_eq!(on("2026-06-01"), Holds::Ended);
    }

    #[test]
    fn a_day_that_nobody_can_read_is_said() {
        assert_eq!(holds("until: May", Some("sales"), "2026-06-01"), Holds::Unclear("until"));
        assert_eq!(holds("from: 2026-2-1", Some("sales"), "2026-06-01"), Holds::Unclear("from"));
        assert_eq!(holds("until: 2026-02-31", Some("sales"), "2026-02-01"), Holds::Unclear("until"));
        assert_eq!(holds("until:", Some("sales"), "2026-06-01"), ALL);
        // What has ended for sure has ended, whatever the other day says.
        assert_eq!(holds("from: soon\nuntil: 2026-05-31", Some("sales"), "2026-06-01"), Holds::Ended);
    }

    /// Scenario: trust-page: A policy begins later
    /// Scenario: trust-page: A policy has ended
    #[test]
    fn a_rule_stands_before_within_or_after_its_days() {
        let on = |today| days(&fields("---\nfrom: 2026-02-01\nuntil: 2026-05-31\n---\n"), today);
        let stands = |today| on(today).stands;
        assert_eq!([stands("2026-01-31"), stands("2026-02-01")], [Stands::Later, Stands::Now]);
        assert_eq!([stands("2026-05-31"), stands("2026-06-01")], [Stands::Now, Stands::Ended]);
        let (from, until) = (Some("2026-02-01".to_owned()), Some("2026-05-31".to_owned()));
        assert_eq!(on("2026-06-01"), Days { stands: Stands::Ended, from, until, unclear: Vec::new() });
    }

    /// Scenario: trust-page: A date is wrong
    #[test]
    fn a_rule_whose_day_nobody_can_read_is_still_there() {
        let told = days(&fields("---\nfrom: 2026-02-01\nuntil: soon\n---\n"), "2026-03-01");
        assert_eq!((told.stands, told.until, told.unclear), (Stands::Now, None, vec!["until"]));
        let told = days(&fields("---\nfrom: soon\nuntil: 2026-02-01\n---\n"), "2026-03-01");
        assert_eq!((told.stands, told.unclear), (Stands::Ended, vec!["from"]));
    }

    #[test]
    fn a_rule_says_for_whom_it_is() {
        let whom = |front: &str| for_whom(&fields(&format!("---\n{front}\n---\n")));
        assert_eq!(whom("holds_for: [sales, Drivers]"), ["sales", "Drivers"]);
        for all in ["type: policy", "holds_for: Everyone", "holds_for: [sales, everyone]"] {
            assert!(whom(all).is_empty(), "{all}");
        }
    }

    /// Scenario: space-map: A place says nothing about itself
    #[test]
    fn a_place_says_its_first_sentence_or_nothing() {
        let says = |text: &str| first_sentence(text);
        let text = "---\ntype: place\n---\n\n# Prices\n\nWhat we `charge`,\nand *why*. More below.\n";
        assert_eq!(says(text).as_deref(), Some("What we charge, and why."));
        assert_eq!(says("Costs 3.50 each! Then").as_deref(), Some("Costs 3.50 each!"));
        assert_eq!(says("No end").as_deref(), Some("No end"));
        for nothing in ["", "# Only a heading", "---\na: b\n---\n", "- a list\n", "```\ncode.\n```\n"] {
            assert_eq!(says(nothing), None, "{nothing}");
        }
        let long = says(&"wörter ".repeat(100)).unwrap();
        assert!(long.chars().count() <= LONGEST_LINE && long.ends_with('…'), "{long}");
    }
}
