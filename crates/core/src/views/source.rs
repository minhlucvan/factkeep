//! Where the rows of a read come from, and what each of them has.

use factkeep_contract::{Choice, FieldKind, Property, ReadFrom, ViewFile, ViewRead};

use super::{ViewSource, ViewWorld};
use crate::nearest::nearest;
use crate::plain::{quoted, short};

/// Every page has one, so it is never one too many.
pub(super) const TITLE: &str = "title";

/// What a read can give.
#[derive(Clone, Debug)]
pub(super) struct Source<'a> {
    /// The kind or the place, if it has something of its own.
    pub own: Option<ViewSource<'a>>,
    /// What people call the rows, for a message.
    called: String,
    /// What each row has, whatever anybody described.
    fixed: Vec<Property>,
}

fn fixed(word: &str, kind: FieldKind) -> Property {
    Property { id: word.into(), field: word.into(), kind: Some(kind), ..Property::default() }
}

fn chosen(word: &str, choices: &[&str]) -> Property {
    let choice = |word: &&str| Choice { id: (*word).into(), word: (*word).into(), ..Choice::default() };
    Property { choices: choices.iter().map(choice).collect(), ..fixed(word, FieldKind::Choice) }
}

fn of_pages() -> Vec<Property> {
    vec![
        fixed(TITLE, FieldKind::Words),
        chosen("page.state", &["waits", "approved", "let_on", "refused"]),
        fixed("page.changed", FieldKind::Date),
        fixed("page.changed_by", FieldKind::Who),
        fixed("page.place", FieldKind::Page),
    ]
}

fn of(from: ReadFrom) -> Vec<Property> {
    match from {
        ReadFrom::Tasks => vec![
            fixed(TITLE, FieldKind::Words),
            fixed("who", FieldKind::Who),
            fixed("until", FieldKind::Date),
            chosen("state", &["open", "claimed", "waiting", "done", "dropped"]),
            fixed("page", FieldKind::Page),
            fixed("asked_by", FieldKind::Who),
            fixed("asked_on", FieldKind::Date),
        ],
        ReadFrom::Journal => vec![
            fixed("when", FieldKind::Date),
            fixed("who", FieldKind::Who),
            fixed("what", FieldKind::Words),
            fixed("page", FieldKind::Page),
        ],
        ReadFrom::Facts => vec![
            fixed(TITLE, FieldKind::Words),
            // Of two facts one can be a number and one a text, so nothing adds these up.
            fixed("value", FieldKind::Words),
            fixed("day", FieldKind::Date),
            chosen("status", &["unverified", "supported", "disputed"]),
        ],
    }
}

/// The place as the world names it.
pub(super) fn place(below: &str) -> &str {
    below.trim_matches('/')
}

/// The kind with this word.
pub(super) fn kind<'a>(word: &str, world: &ViewWorld<'a>) -> Option<ViewSource<'a>> {
    world.kinds.iter().find(|one| one.word == word).copied()
}

/// What the read itself names. `None` if it names nothing, or something that is not there.
fn named<'a>(read: &ViewRead, world: &ViewWorld<'a>) -> Option<Source<'a>> {
    if let Some(from) = read.from {
        return Some(Source { own: None, called: from.word().into(), fixed: of(from) });
    }
    let own = match (&read.kind, &read.below) {
        (Some(word), _) => Some(kind(word, world)?),
        (None, Some(below)) => world.places.iter().find(|one| one.word == place(below)).copied(),
        (None, None) => return None,
    };
    let called = own.map_or_else(|| "a page".into(), |own| short(own.called));
    Some(Source { own, called, fixed: of_pages() })
}

/// Where the rows of the read with this name come from in the end.
pub(super) fn source<'a>(view: &ViewFile, name: &str, world: &ViewWorld<'a>) -> Option<Source<'a>> {
    let mut read = view.read.get(name)?;
    // More steps than there are reads would be a circle.
    for _ in 0..view.read.len() {
        match &read.read {
            None => return named(read, world),
            Some(other) => read = view.read.get(other)?,
        }
    }
    None
}

impl<'a> Source<'a> {
    /// The rows of a kind, or its open page.
    pub(super) fn of_kind(own: ViewSource<'a>) -> Self {
        Self { own: Some(own), called: short(own.called), fixed: of_pages() }
    }

    /// The property with this word, or why there is none.
    pub(super) fn find(&self, word: &str) -> Result<&Property, String> {
        if let Some(fixed) = self.fixed.iter().find(|one| one.field == word) {
            return Ok(fixed);
        }
        let own = self.own.as_ref();
        if let Some(found) = own.and_then(|own| find(own, word)) {
            return found;
        }
        let described = own.map(|own| own.properties).unwrap_or_default().iter().filter(|one| !one.removed);
        let known: Vec<&str> = described.chain(&self.fixed).map(Property::called).collect();
        Err(not_there(&format!("{} has no", self.called), word, "", &known))
    }
}

/// The property that a word of a file means among those that people described, or why two could be meant.
pub(super) fn find<'a>(source: &ViewSource<'a>, word: &str) -> Option<Result<&'a Property, String>> {
    let used = || source.properties.iter().filter(|one| !one.removed);
    let called: Vec<&Property> = used().filter(|one| one.called() == word).collect();
    if let [_, _, ..] = called[..] {
        let words: Vec<String> = called.iter().map(|one| quoted(&one.field)).collect();
        return Some(Err(format!(
            "{} has {} things called {}: write one of {} instead",
            short(source.called),
            called.len(),
            quoted(word),
            words.join(", ")
        )));
    }
    let by_word = || used().find(|one| one.field == word).or_else(|| used().find(|one| one.id == word));
    if let Some(found) = called.first().copied().or_else(by_word) {
        return Some(Ok(found));
    }
    let gone = source.properties.iter().find(|one| one.removed && one.called() == word);
    gone.map(|gone| Err(taken_off(gone.called(), source)))
}

/// What is said of something that a view needs and that nobody has any more.
pub(super) fn taken_off(word: &str, source: &ViewSource<'_>) -> String {
    format!(
        "the view needs {}, which was taken off {}: bring it back, or take it out here",
        short(word),
        short(source.called)
    )
}

/// The word that a file has for this property. It always leads back to it.
pub(super) fn word_of<'a>(property: &'a Property, source: &ViewSource<'_>) -> &'a str {
    let leads_back = |word: &&str| matches!(find(source, word), Some(Ok(found)) if found.id == property.id);
    [property.called(), &property.field].into_iter().find(leads_back).unwrap_or(&property.id)
}

/// The most words that a message lists.
const MOST_LISTED: usize = 12;

/// That something is not there, with the word that was probably meant, or else with those that there are.
pub(super) fn not_there(says: &str, word: &str, around: &str, known: &[&str]) -> String {
    let written = |word: &str| match around {
        "{" => quoted(&format!("{{{word}}}")),
        _ => quoted(word),
    };
    let says = format!("{says} {}", written(word));
    if let Some(near) = nearest(word, known.iter().copied()) {
        return format!("{says}: did you mean {}?", written(near));
    }
    let mut list: Vec<String> = known.iter().take(MOST_LISTED).map(|one| written(one)).collect();
    if known.len() > MOST_LISTED {
        list.push(format!("and {} more", known.len() - MOST_LISTED));
    }
    match list[..] {
        [] => format!("{says}, and there is none at all"),
        _ => format!("{says}. There is {}", list.join(", ")),
    }
}
