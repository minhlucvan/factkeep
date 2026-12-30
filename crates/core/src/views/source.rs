//! Where the rows of a read come from, and what each of them has.

use factkeep_contract::{
    Choice, FieldKind, Property, ReadFrom, ViewFile, ViewNamed, ViewNamedThere, ViewRead, type_name,
};

use super::slots::fits_in_braces;
use super::{ViewSource, ViewWorld};
use crate::nearest::nearest;
use crate::plain::{quoted, short};

/// Every page has one, so it is never one too many.
pub(super) const TITLE: &str = "title";
/// The page itself.
pub(super) const PAGE: &str = "page";
/// The page above it.
pub(super) const PLACE: &str = "page.place";
/// The day on which a read with `over` looks at the page.
pub(super) const DAY: &str = "page.day";

/// What a read can give.
#[derive(Clone, Debug)]
pub(super) struct Source<'a> {
    /// The kind or the place, if it has something of its own.
    own: Option<ViewSource<'a>>,
    /// Whether that is a place. A kind and a place can have one word.
    pub is_place: bool,
    /// What people call the rows, for a message.
    called: String,
    /// What each row has, whatever anybody described.
    fixed: Vec<Property>,
    /// All kinds, for the page that a property leads to.
    kinds: &'a [ViewSource<'a>],
    /// Whether each row is a page on one day of several.
    pub is_over: bool,
}

/// Why nothing is called now what a view needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum NoWord {
    /// Somebody took it off.
    TakenOff {
        /// The property.
        word: String,
        /// What people call the kind or the place.
        from: String,
    },
    /// Something else, in a sentence.
    Other(String),
}

impl NoWord {
    /// For whoever writes the file.
    pub(super) fn for_the_file(&self) -> String {
        match self {
            Self::TakenOff { word, from } => taken_off(word, from),
            Self::Other(says) => says.clone(),
        }
    }

    /// For whoever only looks at the view.
    pub(super) fn for_people(&self) -> String {
        match self {
            Self::TakenOff { word, from } => format!("This needs {word}, which was taken off {from}."),
            Self::Other(says) => says.clone(),
        }
    }
}

/// A property that a word means.
#[derive(Clone, Debug)]
pub(super) struct Meaning {
    /// The property. One of another page is called as the view calls it, such as `Grower.Hours`.
    pub property: Property,
    /// How to know it again. `None` for what every row has, because nobody can call that something else.
    pub named: Option<ViewNamed>,
    /// The property that leads to the page on which it stands, if that is another one.
    pub through: Option<Box<Meaning>>,
}

impl Meaning {
    /// Whether every page has it, and nobody described it.
    pub(super) fn is_fixed(&self) -> bool {
        match (&self.through, &self.named) {
            (None, named) => named.is_none(),
            (Some(_), _) => is_of_pages(&self.property.id),
        }
    }
}

/// Whether every page has this.
fn is_of_pages(id: &str) -> bool {
    of_pages().iter().any(|one| one.id == id)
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
        fixed(PLACE, FieldKind::Page),
        fixed(PAGE, FieldKind::Page),
    ]
}

/// What a page has on a day of several. Who changed it last and what waits is known only for now.
fn of_pages_over_time() -> Vec<Property> {
    vec![
        fixed(TITLE, FieldKind::Words),
        fixed(PAGE, FieldKind::Page),
        fixed(PLACE, FieldKind::Page),
        fixed(DAY, FieldKind::Date),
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
    let kinds = world.kinds;
    if let Some(from) = read.from {
        return Some(Source {
            own: None,
            is_place: false,
            called: from.word().into(),
            fixed: of(from),
            kinds,
            is_over: false,
        });
    }
    match (&read.kind, &read.below) {
        (Some(word), _) => Some(Source::of_kind(kind(word, world)?, world)),
        (None, Some(below)) => {
            let own = world.places.iter().find(|one| one.word == place(below)).copied();
            let called = own.map_or_else(|| "a page".into(), |own| short(own.called));
            Some(Source { own, is_place: true, called, fixed: of_pages(), kinds, is_over: false })
        }
        (None, None) => None,
    }
}

/// Where the rows of the read with this name come from in the end.
pub(super) fn source<'a>(view: &ViewFile, name: &str, world: &ViewWorld<'a>) -> Option<Source<'a>> {
    let mut read = view.read.get(name)?;
    let mut is_over = false;
    // More steps than there are reads would be a circle.
    for _ in 0..view.read.len() {
        is_over |= read.over.is_some();
        match &read.read {
            None if is_over => {
                let of_now = named(read, world)?;
                return Some(Source { fixed: of_pages_over_time(), is_over, ..of_now });
            }
            None => return named(read, world),
            Some(other) => read = view.read.get(other)?,
        }
    }
    None
}

impl<'a> Source<'a> {
    /// The rows of a kind, or its open page.
    pub(super) fn of_kind(own: ViewSource<'a>, world: &ViewWorld<'a>) -> Self {
        let called = short(own.called);
        Self {
            own: Some(own),
            is_place: false,
            called,
            fixed: of_pages(),
            kinds: world.kinds,
            is_over: false,
        }
    }

    /// What people call the rows.
    pub(super) fn called(&self) -> &str {
        &self.called
    }

    /// The word of the kind or the place, if it has something of its own.
    pub(super) fn word(&self) -> Option<&'a str> {
        self.own.map(|own| own.word)
    }

    /// The property with this word, or why there is none.
    ///
    /// What every row has goes first, so a property that people call `title` is known by its field or its id. A name with
    /// a point in it goes before a step to another page.
    pub(super) fn find(&self, word: &str) -> Result<Meaning, String> {
        let found = self.meant(word)?;
        if self.is_over && found.through.is_some() {
            return Err(format!(
                "{} stands on another page, and `over` follows only the pages of its own read: follow those pages instead",
                quoted(word)
            ));
        }
        if self.is_over && found.property.is_worked_out() {
            return Err(format!(
                "{} is worked out, and nobody knows it for an earlier day: if it is added up from other pages, follow those \
                 with `over`, and add their values up by `{DAY}`",
                quoted(word)
            ));
        }
        Ok(found)
    }

    /// The same, whether a read can give it or not.
    fn meant(&self, word: &str) -> Result<Meaning, String> {
        if let Some(found) = self.here(word) {
            return found;
        }
        // `page.` is how the words begin that every page has. Of a task, `page` is the page that it is about.
        let is_of_the_page = |first: &str| first == PAGE && self.fixed.iter().any(|one| one.field == PLACE);
        for (at, _) in word.match_indices('.').filter(|(at, _)| !is_of_the_page(&word[..*at])) {
            if let Some(Ok(first)) = self.here(&word[..at]) {
                return self.step(&first, word, &word[at + 1..]);
            }
        }
        let described = self.own.map(|own| own.properties).unwrap_or_default();
        let known = described.iter().filter(|one| !one.removed).chain(&self.fixed).map(Property::called);
        Err(not_there(&format!("{} has no", self.called), word, "", &known.collect::<Vec<_>>()))
    }

    /// The same for the rows themselves.
    fn here(&self, word: &str) -> Option<Result<Meaning, String>> {
        if let Some(fixed) = self.fixed.iter().find(|one| one.field == word) {
            return Some(Ok(Meaning { property: fixed.clone(), named: None, through: None }));
        }
        let found = found_in(self.own.as_ref()?, word)?;
        Some(found.map(|property| Meaning {
            named: Some(ViewNamed { id: property.id.clone(), there: None }),
            property: property.clone(),
            through: None,
        }))
    }

    /// What stands on the page that `first` leads to.
    fn step(&self, first: &Meaning, word: &str, rest: &str) -> Result<Meaning, String> {
        let name = quoted(first.property.called());
        if !matches!(first.property.kind, Some(FieldKind::Page | FieldKind::Who)) {
            return Err(format!("{name} leads to no page, so there is no {}", quoted(word)));
        }
        let Some(to) = kind_at_the_end(&first.property) else {
            return Err(format!(
                "{name} does not say to which kind of page it leads: say it in its kind first"
            ));
        };
        let Some(there) = self.kinds.iter().find(|one| one.word == to) else {
            let known: Vec<&str> = self.kinds.iter().map(|one| one.word).collect();
            return Err(not_there(&format!("{name} leads to a kind that is not there:"), to, "", &known));
        };
        let there = Source { own: Some(*there), called: short(there.called), ..self.of_a_page() };
        let found = match there.here(rest) {
            Some(found) => found?,
            None => {
                let goes_on =
                    rest.match_indices('.').any(|(at, _)| matches!(there.here(&rest[..at]), Some(Ok(_))));
                if goes_on {
                    return Err(format!(
                        "{} goes further than one step: a view reads the next page and no more",
                        quoted(word)
                    ));
                }
                // It is not there, so this is the message.
                return there.meant(rest);
            }
        };
        if found.named.is_some() && is_of_pages(&found.property.id) {
            return Err(format!(
                "{} has the id {}, and that is what every page has: a view cannot tell them apart",
                quoted(found.property.called()),
                quoted(&found.property.id)
            ));
        }
        let end = ViewNamedThere { kind: to.to_owned(), id: found.property.id.clone() };
        Ok(Meaning {
            property: Property { name: Some(word.to_owned()), ..found.property },
            named: first.named.clone().map(|named| ViewNamed { there: Some(end), ..named }),
            through: Some(Box::new(first.clone())),
        })
    }

    fn of_a_page(&self) -> Self {
        Self {
            own: None,
            is_place: false,
            called: String::new(),
            fixed: of_pages(),
            kinds: self.kinds,
            is_over: false,
        }
    }

    /// The word of now for a property that a word meant, or why there is none. It always leads back to that property.
    pub(super) fn respell(&self, word: &str, named: &ViewNamed, in_braces: bool) -> Result<String, NoWord> {
        let off = |word: &str, from: String| NoWord::TakenOff { word: short(word), from };
        let gone = |word: &str| off(word, self.called.clone());
        let own = self.own.map(|own| own.properties).unwrap_or_default();
        let first = own.iter().find(|one| one.id == named.id).ok_or_else(|| gone(word))?;
        if first.removed {
            return Err(gone(first.called()));
        }
        let mut words = words_for(first);
        if let Some(end) = &named.there {
            if kind_at_the_end(first) != Some(end.kind.as_str()) {
                return Err(NoWord::Other(format!(
                    "the view needs {}, and {} does not lead to {} any more: say again what is meant",
                    quoted(word),
                    quoted(first.called()),
                    quoted(&end.kind)
                )));
            }
            let there = self.kinds.iter().find(|one| one.word == end.kind);
            let there =
                there.ok_or_else(|| NoWord::Other(format!("there is no kind {}", quoted(&end.kind))))?;
            let last = match there.properties.iter().find(|one| one.id == end.id) {
                _ if is_of_pages(&end.id) => vec![end.id.as_str()],
                Some(last) if last.removed => return Err(off(last.called(), short(there.called))),
                Some(last) => words_for(last),
                None => return Err(off(word, short(there.called))),
            };
            let both = words.iter().flat_map(|first| last.iter().map(move |last| format!("{first}.{last}")));
            let both = both.collect::<Vec<_>>();
            return self.leading_back(&both, named, in_braces).ok_or_else(|| NoWord::Other(no_word(word)));
        }
        words.dedup();
        let words: Vec<String> = words.into_iter().map(str::to_owned).collect();
        self.leading_back(&words, named, in_braces).ok_or_else(|| NoWord::Other(no_word(word)))
    }

    fn leading_back(&self, words: &[String], named: &ViewNamed, in_braces: bool) -> Option<String> {
        let leads_back = |word: &&String| {
            (!in_braces || fits_in_braces(word))
                && self.meant(word).is_ok_and(|found| found.named.as_ref() == Some(named))
        };
        words.iter().find(leads_back).cloned()
    }
}

/// What a file can call this property, the best first.
fn words_for(property: &Property) -> Vec<&str> {
    vec![property.called(), &property.field, &property.id]
}

pub(super) fn kind_at_the_end(property: &Property) -> Option<&str> {
    type_name(&property.to.as_ref()?.key)
}

fn no_word(word: &str) -> String {
    format!("what the view calls {} has no name now that means it alone: give it another name", quoted(word))
}

/// What is said of something that a view needs and that nobody has any more.
fn taken_off(word: &str, from: &str) -> String {
    format!("the view needs {}, which was taken off {from}: bring it back, or take it out here", short(word))
}

/// The property that a word of a file means among those that people described, or why two could be meant.
fn found_in<'a>(source: &ViewSource<'a>, word: &str) -> Option<Result<&'a Property, String>> {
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
    gone.map(|gone| Err(taken_off(gone.called(), &short(source.called))))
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
