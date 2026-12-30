//! Goes through a view once and notes what is wrong, and at the end what nobody uses.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use factkeep_contract::{
    FieldKind, Given, Key, Property, ReadFrom, Test, ViewAsk, ViewFile, ViewOver, ViewRead, ViewSetting,
    ViewWork, WorkHow, type_name,
};

use super::limits::{counts_days, counts_points, limits};
use super::over::{count_of_points, wrong_points};
use super::slots::{Days, Piece, Slot, TAKEN, alone, is_days, is_name, pieces};
use super::source::{DAY, Source, TITLE, kind, not_there, source};
use super::{Place, ViewFault, ViewSource, ViewWorld};
use crate::fields::{FieldValue, fits};
use crate::plain::{quoted, short};

/// Everything that is wrong with this view. `name` is its own, so that it cannot stand in itself.
///
/// If this is empty, the view can be shown. If it has too much of something, only that is told. What is never used is named only if nothing else is wrong, because one wrong
/// word can leave much without a use.
#[must_use]
pub fn view_faults(name: &str, view: &ViewFile, world: &ViewWorld<'_>) -> Vec<ViewFault> {
    let too_much = limits(view);
    if !too_much.is_empty() {
        return too_much;
    }
    let sources = view.read.keys().filter_map(|read| Some((read.as_str(), source(view, read, world)?)));
    let mut check = Check {
        name,
        view,
        world,
        sources: sources.collect(),
        this: view.stands_on().and_then(|word| kind(word, world)),
        used: BTreeSet::new(),
        fields: BTreeSet::new(),
        others: RefCell::default(),
        faults: Vec::new(),
    };
    check.all();
    if check.faults.is_empty() {
        check.unused();
    }
    check.faults
}

/// What a value is, for whoever compares or draws it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Class {
    Number,
    Day,
    Check,
    Page,
    Who,
    File,
    Words,
}

impl Class {
    pub(super) fn of(kind: FieldKind) -> Self {
        match kind {
            FieldKind::Number => Self::Number,
            FieldKind::Date | FieldKind::DateTime => Self::Day,
            FieldKind::Check => Self::Check,
            FieldKind::Page => Self::Page,
            FieldKind::Who => Self::Who,
            FieldKind::File => Self::File,
            FieldKind::Words | FieldKind::Choice | FieldKind::Many | FieldKind::Status => Self::Words,
        }
    }

    fn in_words(self) -> &'static str {
        match self {
            Self::Number => "a number",
            Self::Day => "a day",
            Self::Check => "yes or no",
            Self::Page => "a page",
            Self::Who => "a person or an agent",
            Self::File => "a file",
            Self::Words => "words",
        }
    }
}

/// What something in braces gives. Without a class nobody said what it is.
#[derive(Clone, Debug, Default)]
pub(super) struct Meant {
    pub class: Option<Class>,
    pub unit: Option<String>,
    /// The kind of the page that it is.
    leads_to: Option<String>,
    choices: Vec<String>,
}

impl Meant {
    pub(super) fn by(property: &Property) -> Self {
        let to = property.to.as_ref().and_then(|to| type_name(&to.key));
        let choices = property.choices.iter().filter(|one| !one.removed).map(|one| one.word.clone());
        Self {
            class: property.kind.map(Class::of),
            unit: property.unit.clone(),
            leads_to: to.map(str::to_owned),
            choices: choices.collect(),
        }
    }

    fn just(class: Class) -> Self {
        Self { class: Some(class), ..Self::default() }
    }
}

pub(super) struct Check<'a> {
    name: &'a str,
    pub(super) view: &'a ViewFile,
    pub(super) world: &'a ViewWorld<'a>,
    /// Where the rows of each read come from, if that is known.
    sources: BTreeMap<&'a str, Source<'a>>,
    this: Option<ViewSource<'a>>,
    /// The settings, reads and works that something uses.
    used: BTreeSet<String>,
    /// The same for the fields of a read.
    fields: BTreeSet<(String, String)>,
    /// The other views that were asked for already.
    others: RefCell<BTreeMap<String, Option<Rc<ViewFile>>>>,
    faults: Vec<ViewFault>,
}

impl<'a> Check<'a> {
    pub(super) fn wrong(&mut self, at: &Place, says: impl Into<String>) {
        self.faults.push(ViewFault { at: at.0.clone(), says: says.into() });
    }

    /// Another view by its name. It is loaded once, however often it stands there.
    pub(super) fn other(&self, name: &str) -> Option<Rc<ViewFile>> {
        if let Some(known) = self.others.borrow().get(name) {
            return known.clone();
        }
        let loaded = (self.world.view)(name).map(Rc::new);
        self.others.borrow_mut().insert(name.to_owned(), loaded.clone());
        loaded
    }

    fn all(&mut self) {
        let (view, top) = (self.view, Place::default());
        if view.view != ViewFile::FORMAT {
            let says = format!(
                "it has the format {}, and this program knows only {}: update Factkeep",
                view.view,
                ViewFile::FORMAT
            );
            return self.wrong(&top.word("view"), says);
        }
        if view.show.is_empty() {
            return self.wrong(&top.word("show"), "the view shows nothing: write at least one `[[show]]`");
        }
        if view.title.trim().is_empty() {
            self.wrong(&top.word("title"), "the view has no title: write what people call it");
        }
        match (&view.top_of, &view.on) {
            (Some(_), Some(_)) => {
                let says = "the view stands on top of each page already, as `top_of` says: take `on` out";
                self.wrong(&top.word("on"), says);
            }
            (Some(word), _) if self.this.is_none() => self.no_kind(word, &top.word("top_of")),
            (_, Some(word)) if self.this.is_none() => self.no_kind(word, &top.word("on")),
            _ => {}
        }
        self.names();
        for (name, setting) in &view.can_set {
            self.setting(name, setting, &top.word("can_set").word(name));
        }
        for (name, read) in &view.read {
            self.read(name, read, &top.word("read").word(name));
        }
        for (name, work) in &view.work {
            self.work(work, &top.word("work").word(name));
        }
        self.may_reach(&top.word("may_reach"));
        self.looks(&view.show, &top.word("show"));
    }

    /// The addresses in `may_reach` are origins that a content policy can allow, or `anywhere`.
    fn may_reach(&mut self, at: &Place) {
        for (number, address) in self.view.may_reach.iter().enumerate() {
            let here = at.at(number);
            if address == "anywhere" {
                continue;
            }
            let rest = address.strip_prefix("https://").or_else(|| address.strip_prefix("http://"));
            let plain = |byte: u8| byte.is_ascii_alphanumeric() || b".-:[]".contains(&byte);
            let is_host = rest.is_some_and(|rest| {
                !rest.is_empty() && rest.bytes().all(plain) && rest.split('.').any(|part| !part.is_empty())
            });
            if !is_host {
                let says = "each address in `may_reach` is `anywhere` or an address such as `https://cdn.example.org`";
                self.wrong(&here, says);
            }
        }
    }

    /// Reads, works and settings are called by one word each, so one word is one thing.
    fn names(&mut self) {
        let view = self.view;
        let all = [
            ("can_set", "a setting", view.can_set.keys().collect::<Vec<_>>()),
            ("read", "a read", view.read.keys().collect()),
            ("work", "something worked out", view.work.keys().collect()),
        ];
        let mut before: BTreeMap<&str, &str> = BTreeMap::new();
        for (part, what, names) in all {
            for name in names {
                let at = Place::default().word(part).word(name);
                if TAKEN.contains(&name.as_str()) {
                    self.wrong(
                        &at,
                        format!("the name {} means something already: take another", quoted(name)),
                    );
                } else if !is_name(name) {
                    let says = format!(
                        "{} cannot be a name: it begins with a letter, and has only letters, digits and `_`",
                        quoted(name)
                    );
                    self.wrong(&at, says);
                } else if let Some(other) = before.insert(name, what) {
                    self.wrong(&at, format!("{} is {other} already: take another name", quoted(name)));
                }
            }
        }
    }

    fn no_kind(&mut self, word: &str, at: &Place) {
        let known: Vec<&str> = self.world.kinds.iter().map(|one| one.word).collect();
        self.wrong(at, not_there("there is no kind", word, "", &known));
    }

    fn setting(&mut self, name: &str, setting: &ViewSetting, at: &Place) {
        if let Some(start) = &setting.start {
            let at = at.word("start");
            self.compared(&as_property(name, setting), Test::Is, start, &at);
            self.days(self.view, name, start, &at);
            let next = |name: &str| match alone(
                &pieces(&self.view.can_set.get(name)?.start.as_ref()?.to_string()).ok()?,
            )? {
                Slot::Name(name) | Slot::Today(Some(Days::Setting { name, .. })) => Some(name),
                _ => None,
            };
            if let Some(circle) = circle(name, self.view.can_set.len(), next) {
                self.wrong(&at, format!("the settings go in a circle: {circle}"));
            }
        }
    }

    fn read(&mut self, name: &str, read: &'a ViewRead, at: &Place) {
        self.takes_from(name, read, at);
        if let Some(over) = &read.over {
            self.over(read, over, &at.word("over"));
        }
        let source = self.sources.get(name).cloned();
        for (number, ask) in read.only.iter().enumerate() {
            self.ask(ask, source.as_ref(), &at.word("only").at(number), true);
        }
        if let (Some(sort), Some(source)) = (&read.sort, &source) {
            self.find(source, &sort.property, &at.word("sort").word("property"));
        }
        if read.fields.is_empty() {
            self.wrong(
                &at.word("fields"),
                "it gives nothing: name what is needed, such as `fields = [\"title\"]`",
            );
        }
        for (number, word) in read.fields.iter().enumerate() {
            if let Some(source) = &source {
                self.find(source, word, &at.word("fields").at(number));
            }
        }
    }

    /// Whether these pages can be followed over time, and over how many days.
    fn over(&mut self, read: &ViewRead, over: &ViewOver, at: &Place) {
        if let Some(from) = read.from {
            let says =
                format!("only pages are followed over time, and {} are none: take `over` out", from.word());
            self.wrong(at, says);
        }
        let next = |read: &&ViewRead| self.view.read.get(read.read.as_deref()?);
        // With a circle this ends too.
        let mut before = std::iter::successors(next(&read), next).take(self.view.read.len());
        if before.any(|read| read.over.is_some()) {
            self.wrong(at, "the read whose rows it takes has `over` already: take one of the two out");
        }
        let place = at.word("last");
        let points = Property {
            id: "last".into(),
            field: "last".into(),
            kind: Some(FieldKind::Number),
            ..Property::default()
        };
        self.compared(&points, Test::Is, &over.last, &place);
        let text = over.last.to_string();
        match pieces(&text).ok().as_deref().map(alone) {
            // What is no number at all was told already.
            Some(None) if literal(&points, Test::Is, &text).is_none() && count_of_points(&text).is_none() => {
                self.wrong(&place, wrong_points(&text));
            }
            Some(Some(Slot::OfThis(_))) => {
                self.wrong(
                    &place,
                    "how many days a read looks at is a number or a setting, and not what a page says",
                );
            }
            _ => {}
        }
    }

    /// Whether the rows of this read are pages on several days.
    fn is_over(&self, read: &str) -> bool {
        self.sources.get(read).is_some_and(|source| source.is_over)
    }

    /// Whether the read names one thing, and one that is there.
    fn takes_from(&mut self, name: &str, read: &'a ViewRead, at: &Place) {
        if let Some(other) = &read.read {
            let more = [
                ("kind", read.kind.is_some()),
                ("below", read.below.is_some()),
                ("from", read.from.is_some()),
            ];
            for (word, _) in more.into_iter().filter(|(_, is_there)| *is_there) {
                let says =
                    "a read that takes the rows of another names nothing else: take this out, or `read`";
                self.wrong(&at.word(word), says);
            }
            self.used.insert(other.clone());
            if !self.view.read.contains_key(other) {
                let known: Vec<&str> =
                    self.view.read.keys().map(String::as_str).filter(|one| *one != name).collect();
                return self.wrong(&at.word("read"), not_there("there is no read", other, "", &known));
            }
            let next = |name: &str| self.view.read.get(name)?.read.clone();
            if let Some(circle) = circle(name, self.view.read.len(), next) {
                self.wrong(&at.word("read"), format!("the reads go in a circle: {circle}"));
            }
            return;
        }
        if let Some(from) = read.from {
            if read.kind.is_some() {
                let says = format!(
                    "a read takes its rows from one thing: take out `from` or `kind`, because {} are no pages of a kind",
                    from.word()
                );
                return self.wrong(&at.word("from"), says);
            }
            if from == ReadFrom::Facts && read.below.is_none() {
                return self.wrong(at, "facts are read below a place: name it, such as `below = \"prices\"`");
            }
        } else if read.kind.is_none() && read.below.is_none() {
            let says = "it does not say where its rows come from: write `kind`, `below`, `from` or `read`";
            return self.wrong(at, says);
        }
        if let Some(word) = &read.kind
            && kind(word, self.world).is_none()
        {
            self.no_kind(word, &at.word("kind"));
        }
        if let Some(below) = &read.below
            && below != "/"
            && Key::parse(super::source::place(below)).is_err()
        {
            let says = format!(
                "{} is no place: write one such as `prices`, or `/` for the whole space",
                quoted(below)
            );
            self.wrong(&at.word("below"), says);
        }
    }

    /// Whether a number that is counted in days is one of those that can be.
    pub(super) fn days(&mut self, view: &ViewFile, name: &str, given: &Given, at: &Place) {
        let text = given.to_string();
        if text.contains('{') {
            return;
        }
        if counts_days(view, name) && !is_days(&text) {
            self.wrong(at, wrong_days(name));
        }
        if counts_points(view, name) && count_of_points(&text).is_none() {
            self.wrong(at, wrong_points(&text));
        }
    }

    fn ask(&mut self, ask: &ViewAsk, source: Option<&Source<'a>>, at: &Place, may_group: bool) {
        if !ask.any.is_empty() {
            if ask.property.is_some() || ask.test.is_some() || ask.value.is_some() {
                self.wrong(at, "beside `any` stands nothing else: give the other condition its own `{ }`");
            }
            if !may_group {
                return self
                    .wrong(&at.word("any"), "an `any` stands in no other `any`: write all of them in one");
            }
            for (number, one) in ask.any.iter().enumerate() {
                self.ask(one, source, &at.word("any").at(number), false);
            }
            return;
        }
        let (Some(word), Some(test)) = (&ask.property, ask.test) else {
            let says = "a condition needs `property` and `test`, such as `{ property = \"title\", test = \"filled\" }`";
            return self.wrong(at, says);
        };
        let Some(source) = source else { return };
        let Some(property) = self.find(source, word, &at.word("property")) else { return };
        let needs_value = !matches!(test, Test::Filled | Test::Empty | Test::Missing | Test::Unfit);
        match &ask.value {
            Some(value) if needs_value => self.compared(&property, test, value, &at.word("value")),
            Some(_) => self.wrong(&at.word("value"), "this test compares with nothing: take the value out"),
            None if needs_value => {
                let says =
                    format!("it does not say what {} is compared with: write a `value`", called(&property));
                self.wrong(at, says);
            }
            None => {}
        }
    }

    /// Whether this value can be asked of the property.
    pub(super) fn compared(&mut self, property: &Property, test: Test, given: &Given, at: &Place) {
        let name = called(property);
        let class = property.kind.map(Class::of);
        if matches!(test, Test::Over | Test::Under) && !matches!(class, Some(Class::Number | Class::Day)) {
            let says = match class {
                None => format!("nobody said what {name} is: say in its kind that it is a number or a day"),
                Some(_) => format!("{name} is no number and no day, so nothing is over or under it"),
            };
            return self.wrong(at, says);
        }
        let text = given.to_string();
        let parts = match pieces(&text) {
            Ok(parts) => parts,
            Err(says) => return self.wrong(at, says),
        };
        if !parts.iter().any(|part| matches!(part, Piece::Slot(..))) {
            if let Some(says) = literal(property, test, &text) {
                self.wrong(at, says);
            }
            return;
        }
        let Some(slot) = alone(&parts) else {
            return self.wrong(at, "what stands in braces is compared alone: take out the words beside it");
        };
        if let Slot::Name(name) = &slot
            && self.view.work.contains_key(name)
        {
            self.used.insert(name.clone());
            let says =
                format!("{} is worked out from rows, so no row can wait for it: use a setting", braced(name));
            return self.wrong(at, says);
        }
        let Some(meant) = self.slot(&slot, at) else { return };
        let class = if test == Test::Has { Some(Class::Words) } else { class };
        if let (Some(is), Some(asked)) = (class, meant.class)
            && is != asked
        {
            let says = format!("{name} is {}, and {} is {}", is.in_words(), quoted(&text), asked.in_words());
            return self.wrong(at, says);
        }
        if let (Some(is), Some(asked)) = (&property.unit, &meant.unit)
            && is != asked
        {
            let says = format!("{name} is in {}, and {} in {}", quoted(is), quoted(&text), quoted(asked));
            return self.wrong(at, says);
        }
        let own = Meant::by(property);
        if let (Some(to), Some(page)) = (&own.leads_to, &meant.leads_to)
            && to != page
        {
            let says = format!("{name} leads to a {}, and the open page is a {}", quoted(to), quoted(page));
            return self.wrong(at, says);
        }
        let is_other = |word: &&String| property.choice(word).is_none_or(|one| one.removed);
        if !own.choices.is_empty()
            && let Some(other) = meant.choices.iter().find(is_other)
        {
            let says = no_choice(property, other);
            self.wrong(at, says);
        }
    }

    /// What something in braces gives, and that it is used.
    pub(super) fn slot(&mut self, slot: &Slot, at: &Place) -> Option<Meant> {
        match slot {
            Slot::Me => Some(Meant::just(Class::Who)),
            Slot::Today(None | Some(Days::Fixed(_))) => Some(Meant::just(Class::Day)),
            Slot::Today(Some(Days::Setting { name, .. })) => {
                self.used.insert(name.clone());
                match self.view.can_set.get(name).map(|setting| setting.kind) {
                    Some(FieldKind::Number) => {}
                    Some(_) => self.wrong(at, format!("{} is no number of days", quoted(name))),
                    None => {
                        let known: Vec<&str> = self.view.can_set.keys().map(String::as_str).collect();
                        self.wrong(at, not_there("there is no setting", name, "", &known));
                    }
                }
                Some(Meant::just(Class::Day))
            }
            Slot::OfThis(_) if self.view.stands_on().is_none() => {
                let says = "nobody knows what this page has: say on which kind of page the view stands, such as \
                            `on = \"variety\"`, or `top_of` for each page of it";
                self.wrong(at, says);
                None
            }
            Slot::This => {
                Some(Meant { leads_to: self.this.map(|this| this.word.into()), ..Meant::just(Class::Page) })
            }
            Slot::OfThis(word) => {
                let this = Source::of_kind(self.this?, self.world);
                self.find(&this, word, at).map(|property| Meant::by(&property))
            }
            Slot::Name(name) => self.named(name, at),
        }
    }

    fn named(&mut self, name: &str, at: &Place) -> Option<Meant> {
        let view = self.view;
        if let Some(setting) = view.can_set.get(name) {
            self.used.insert(name.into());
            return Some(Meant::by(&as_property(name, setting)));
        }
        if let Some(work) = view.work.get(name) {
            self.used.insert(name.into());
            if work.by.is_some() {
                let says =
                    format!("{} has one value for each group: show it with `rows = {name:?}`", braced(name));
                self.wrong(at, says);
                return None;
            }
            return Some(self.result(work));
        }
        if view.read.contains_key(name) {
            self.used.insert(name.into());
            let says = format!(
                "{} are rows and no value: show them with `rows`, or work something out of them",
                braced(name)
            );
            self.wrong(at, says);
            return None;
        }
        let known: Vec<&str> = view.can_set.keys().chain(view.work.keys()).map(String::as_str).collect();
        self.wrong(at, not_there("the view knows no", name, "{", &known));
        None
    }

    /// What a work gives, for one group or all.
    pub(super) fn result(&self, work: &ViewWork) -> Meant {
        match work.how {
            WorkHow::Count => Meant::just(Class::Number),
            WorkHow::Share => Meant { unit: Some("%".into()), ..Meant::just(Class::Number) },
            _ => {
                let source = self.sources.get(work.of.as_str());
                let found = work.field.as_deref().zip(source).and_then(|(word, from)| from.find(word).ok());
                // What cannot be worked out is told at the work, and not again wherever it is shown.
                found
                    .map(|found| Meant::by(&found.property))
                    .filter(|meant| can_work(work.how, meant.class))
                    .unwrap_or_default()
            }
        }
    }

    fn work(&mut self, work: &ViewWork, at: &Place) {
        self.used.insert(work.of.clone());
        if !self.view.read.contains_key(&work.of) {
            let known: Vec<&str> = self.view.read.keys().map(String::as_str).collect();
            self.wrong(&at.word("of"), not_there("there is no read", &work.of, "", &known));
        }
        let how = work.how.word();
        match (&work.field, work.how) {
            (Some(_), WorkHow::Count) => {
                self.wrong(&at.word("field"), "a count needs no field: take it out, or use `sum`");
            }
            (None, WorkHow::Count | WorkHow::Share) => {}
            (None, _) => self.wrong(at, format!("`{how}` needs a `field` with numbers")),
            (Some(word), _) => {
                let place = at.word("field");
                if let Some(property) = self.given_field(&work.of, word, &place) {
                    let class = property.kind.map(Class::of);
                    if !can_work(work.how, class) {
                        let is = class.map_or("nothing that somebody described", Class::in_words);
                        let says = format!(
                            "{} is {is}, so there is no `{how}` of it: `count` counts the rows, also `by` it",
                            called(&property)
                        );
                        self.wrong(&place, says);
                    }
                }
            }
        }
        if self.is_over(&work.of) && (work.by.as_deref() != Some(DAY) || work.how == WorkHow::Share) {
            let says = format!(
                "{} has each page once for each day, so they are worked out only day by day: write `by = \"{DAY}\"`, and no \
                 `share`",
                quoted(&work.of)
            );
            return self.wrong(at, says);
        }
        let Some(by) = &work.by else {
            if work.how == WorkHow::Share {
                self.wrong(
                    at,
                    "a share is how much of the whole each group is: say what makes the groups with `by`",
                );
            }
            if work.each.is_some() {
                self.wrong(&at.word("each"), "`each` says how long a group of days is, and there is no `by`");
            }
            return;
        };
        let Some(property) = self.given_field(&work.of, by, &at.word("by")) else { return };
        let (name, class) = (called(&property), property.kind.map(Class::of));
        match (class, work.each) {
            (_, None) if by == DAY => {}
            (_, Some(_)) if by == DAY => {
                let says = "`every` in `over` says already how far the days are apart: take `each` out";
                self.wrong(&at.word("each"), says);
            }
            (Some(Class::Day), None) => {
                let says = format!(
                    "{name} is a day: say with `each` if a group is a `day`, `week`, `month` or `year`"
                );
                self.wrong(at, says);
            }
            (Some(Class::Number), _) => {
                self.wrong(
                    &at.word("by"),
                    format!("{name} is a number, and each would be a group of its own"),
                );
            }
            (Some(Class::Day), Some(_)) | (_, None) => {}
            (_, Some(_)) => self.wrong(&at.word("each"), format!("{name} is no day: take `each` out")),
        }
    }

    /// The property that a read gives under this word, and that it is used. `None` if there is none.
    pub(super) fn given_field(&mut self, read: &str, word: &str, at: &Place) -> Option<Property> {
        let source = self.sources.get(read).cloned()?;
        let property = self.find(&source, word, at)?;
        self.fields.insert((read.into(), word.into()));
        if !self.view.read.get(read)?.fields.iter().any(|field| field == word) {
            let says = format!("{} is not read: write it into `fields` of {}", quoted(word), quoted(read));
            self.wrong(at, says);
            return None;
        }
        Some(property)
    }

    /// What a read gives under this word, without a message and without a use.
    pub(super) fn property(&self, read: &str, word: &str) -> Option<Property> {
        Some(self.sources.get(read)?.find(word).ok()?.property)
    }

    /// All that it gives.
    pub(super) fn gives(&self, read: &str) -> Vec<Property> {
        let source = self.sources.get(read);
        let fields = self.view.read.get(read).map(|read| read.fields.as_slice()).unwrap_or_default();
        source
            .map(|source| {
                fields.iter().filter_map(|word| source.find(word).ok().map(|found| found.property)).collect()
            })
            .unwrap_or_default()
    }

    /// Whether anybody knows where the rows of this read come from. If not, that is told already.
    pub(super) fn is_known(&self, read: &str) -> bool {
        self.sources.contains_key(read)
    }

    pub(super) fn use_all(&mut self, read: &str) {
        let fields = self.view.read.get(read).map(|read| read.fields.as_slice()).unwrap_or_default();
        self.fields.extend(fields.iter().map(|word| (read.to_owned(), word.clone())));
    }

    pub(super) fn is_used(&mut self, name: &str) {
        self.used.insert(name.to_owned());
    }

    pub(super) fn own_name(&self) -> &'a str {
        self.name
    }

    fn find(&mut self, source: &Source<'_>, word: &str, at: &Place) -> Option<Property> {
        match source.find(word) {
            Ok(found) => Some(found.property),
            Err(says) => {
                self.wrong(at, says);
                None
            }
        }
    }

    fn unused(&mut self) {
        let (view, top) = (self.view, Place::default());
        for name in view.can_set.keys().filter(|name| !self.used.contains(*name)).collect::<Vec<_>>() {
            let says = "turning it would change nothing: use it, or take it out";
            self.wrong(&top.word("can_set").word(name), says);
        }
        for (name, read) in &view.read {
            let at = top.word("read").word(name);
            if !self.used.contains(name) {
                self.wrong(&at, "nothing uses this read: show it, or take it out");
                continue;
            }
            // A read that only gives its rows to others needs no field but one, and shows none.
            for (number, word) in read.fields.iter().enumerate() {
                if word != TITLE && !self.fields.contains(&(name.clone(), word.clone())) {
                    let says = format!("{} is read and never used: show it, or take it out", quoted(word));
                    self.wrong(&at.word("fields").at(number), says);
                }
            }
        }
        for name in view.work.keys().filter(|name| !self.used.contains(*name)).collect::<Vec<_>>() {
            self.wrong(&top.word("work").word(name), "nothing shows this: show it, or take it out");
        }
    }
}

/// Whether this can be worked out of values that are this.
fn can_work(how: WorkHow, class: Option<Class>) -> bool {
    let may_be_day = matches!(how, WorkHow::Smallest | WorkHow::Largest);
    class == Some(Class::Number) || (may_be_day && class == Some(Class::Day))
}

/// The circle that begins and ends with this name, if each leads to the next. Of so many names there are no more steps.
fn circle(name: &str, most: usize, next: impl Fn(&str) -> Option<String>) -> Option<String> {
    let mut way = vec![name.to_owned()];
    for _ in 0..most {
        let after = next(way.last()?)?;
        let is_closed = after == name;
        way.push(after);
        if is_closed {
            return Some(way.iter().map(|one| quoted(one)).collect::<Vec<_>>().join(" → "));
        }
    }
    None
}

/// Why nobody can set this in the view, or nothing. It is asked for what stands on a page, and for what a person turns.
#[must_use]
pub fn setting_problem(view: &ViewFile, name: &str, words: &str) -> Option<String> {
    let Some(setting) = view.can_set.get(name) else {
        let known: Vec<&str> = view.can_set.keys().map(String::as_str).collect();
        return Some(not_there("nobody can set", name, "", &known));
    };
    let wrong = literal(&as_property(name, setting), Test::Is, words);
    let wrong = wrong.or_else(|| (counts_days(view, name) && !is_days(words)).then(|| wrong_days(name)));
    let is_wrong = || counts_points(view, name) && count_of_points(words).is_none();
    wrong.or_else(|| is_wrong().then(|| wrong_points(words)))
}

fn wrong_days(name: &str) -> String {
    format!("{} is a number of days from today, so it goes from 0 to {}", quoted(name), ViewFile::MOST_DAYS)
}

/// A setting as something that a value can be asked of.
pub(super) fn as_property(name: &str, setting: &ViewSetting) -> Property {
    let choice = |word: &String| factkeep_contract::Choice {
        id: word.clone(),
        word: word.clone(),
        ..factkeep_contract::Choice::default()
    };
    Property {
        id: name.into(),
        field: name.into(),
        kind: Some(setting.kind),
        unit: setting.unit.clone(),
        choices: setting.choices.iter().map(choice).collect(),
        ..Property::default()
    }
}

/// Why the property can never be like this, or nothing.
fn literal(property: &Property, test: Test, text: &str) -> Option<String> {
    let has_choices = property.choices.iter().any(|one| !one.removed);
    if text.trim().is_empty() {
        return Some(format!("{} is compared with nothing: use the test `empty`", called(property)));
    }
    if test == Test::Has {
        return None;
    }
    if has_choices {
        let is_there = property.choice(text).is_some_and(|one| !one.removed);
        return (!is_there).then(|| no_choice(property, text));
    }
    let class = property.kind.map(Class::of)?;
    let is_checked = matches!(class, Class::Number | Class::Day | Class::Check);
    let is_right = !is_checked || property.kind.is_none_or(|kind| fits_as(property, kind, text));
    (!is_right).then(|| {
        let such_as = match class {
            Class::Day => ", such as `2026-03-01` or `{today}`",
            Class::Check => ", such as `true`",
            _ => "",
        };
        format!("{} is {}, and {} is none{such_as}", called(property), class.in_words(), quoted(text))
    })
}

/// A day can be compared with a day that has a time, so both are right for both.
fn fits_as(property: &Property, kind: FieldKind, text: &str) -> bool {
    let is = |kind| fits(property, kind, &FieldValue::One(text.to_owned()));
    is(kind) || (Class::of(kind) == Class::Day && (is(FieldKind::Date) || is(FieldKind::DateTime)))
}

fn no_choice(property: &Property, word: &str) -> String {
    let known: Vec<&str> =
        property.choices.iter().filter(|one| !one.removed).map(|one| one.word.as_str()).collect();
    not_there(&format!("{} is never", called(property)), word, "", &known)
}

pub(super) fn called(property: &Property) -> String {
    short(property.called())
}

pub(super) fn braced(name: &str) -> String {
    quoted(&format!("{{{name}}}"))
}
