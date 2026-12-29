//! Whether each look can draw what it is given, and which ones could.

use factkeep_contract::{FieldKind, Given, Look, Property, Show, Test, ViewFile};

use super::Place;
use super::check::{Check, Class, as_property, braced, called};
use super::slots::{Piece, Slot, alone, pieces};
use super::source::not_there;
use crate::plain::quoted;

/// What a look needs, and what else it may have. `label` stands beside each.
fn words_of(look: Look) -> (&'static [&'static str], &'static [&'static str]) {
    match look {
        Look::Number => (&["value"], &[]),
        Look::Progress => (&["value", "of"], &[]),
        Look::Text => (&["text"], &[]),
        Look::Table | Look::Cards | Look::List => (&["rows"], &["fields", "most"]),
        Look::Board => (&["rows", "by"], &["fields", "most"]),
        Look::Calendar => (&["rows", "by"], &["fields"]),
        Look::Bars => (&["rows"], &["fields", "most", "mark"]),
        Look::Line => (&["rows"], &["by", "fields", "mark"]),
        Look::Columns | Look::Stack => (&["in"], &[]),
        Look::View => (&["view"], &["set"]),
    }
}

/// The words that somebody wrote for this one.
fn written(show: &Show) -> Vec<&'static str> {
    let all = [
        ("value", show.value.is_some()),
        ("of", show.of.is_some()),
        ("rows", show.rows.is_some()),
        ("fields", !show.fields.is_empty()),
        ("by", show.by.is_some()),
        ("most", show.most.is_some()),
        ("mark", show.mark.is_some()),
        ("text", show.text.is_some()),
        ("view", show.view.is_some()),
        ("set", !show.set.is_empty()),
        ("in", !show.inner.is_empty()),
    ];
    all.into_iter().filter(|(_, is_there)| *is_there).map(|(word, _)| word).collect()
}

fn is_group(kind: Option<FieldKind>) -> bool {
    matches!(
        kind,
        Some(
            FieldKind::Choice
                | FieldKind::Status
                | FieldKind::Many
                | FieldKind::Who
                | FieldKind::Page
                | FieldKind::Check
        )
    )
}

fn class(property: &Property) -> Option<Class> {
    property.kind.map(Class::of)
}

fn count(shows: &[Show]) -> usize {
    shows.iter().map(|show| 1 + count(&show.inner)).sum()
}

/// The looks that can draw rows with these properties.
fn fitting(properties: &[Property]) -> String {
    let has = |wanted: Class| properties.iter().any(|one| class(one) == Some(wanted));
    let has_group = properties.iter().any(|one| is_group(one.kind));
    let all = [
        (Look::Bars, has(Class::Number)),
        (Look::Line, has(Class::Number) && has(Class::Day)),
        (Look::Calendar, has(Class::Day)),
        (Look::Board, has_group),
        (Look::Table, true),
        (Look::Cards, true),
        (Look::List, true),
    ];
    let fitting = all.into_iter().filter(|(_, fits)| *fits).map(|(look, _)| format!("`{}`", look.word()));
    fitting.collect::<Vec<_>>().join(", ")
}

impl Check<'_> {
    pub(super) fn looks(&mut self, shows: &[Show], at: &Place) {
        let all = count(shows);
        if all > ViewFile::MOST_LOOKS {
            let says = format!(
                "the view has {all} looks, and at most {} are possible: put some into a view of their own",
                ViewFile::MOST_LOOKS
            );
            self.wrong(at, says);
        }
        for (number, show) in shows.iter().enumerate() {
            self.look(show, &at.at(number), 1);
        }
    }

    fn look(&mut self, show: &Show, at: &Place, level: usize) {
        let (needs, may) = words_of(show.look);
        let word = show.look.word();
        let written = written(show);
        for other in written.iter().filter(|one| !needs.contains(one) && !may.contains(one)) {
            self.wrong(&at.word(other), format!("the look `{word}` has no `{other}`: take it out"));
        }
        let missing: Vec<String> =
            needs.iter().filter(|one| !written.contains(one)).map(|one| format!("`{one}`")).collect();
        if !missing.is_empty() {
            self.wrong(at, format!("the look `{word}` needs {}", missing.join(" and ")));
            return;
        }
        for (text, place) in [(&show.label, "label"), (&show.text, "text")] {
            if let Some(text) = text {
                self.words(text, &at.word(place));
            }
        }
        if show.most == Some(0) {
            self.wrong(&at.word("most"), "at least 1 row is shown, or the look can go");
        }
        match show.look {
            Look::Text => {}
            Look::Number => self.value(show, &[Class::Number, Class::Day], at),
            Look::Progress => {
                self.value(show, &[Class::Number], at);
                self.number(show.of.as_ref(), &at.word("of"));
            }
            Look::Columns | Look::Stack if level >= ViewFile::MOST_LEVELS => {
                let says = format!(
                    "looks stand at most {} deep in each other: put these into a view of their own",
                    ViewFile::MOST_LEVELS
                );
                self.wrong(&at.word("in"), says);
            }
            Look::Columns | Look::Stack => {
                for (number, inner) in show.inner.iter().enumerate() {
                    self.look(inner, &at.word("in").at(number), level + 1);
                }
            }
            Look::View => self.nested(show, at),
            _ => {
                self.number(show.mark.as_ref(), &at.word("mark"));
                self.rows(show, at);
            }
        }
    }

    /// Words may hold anything that is one value.
    fn words(&mut self, text: &str, at: &Place) {
        match pieces(text) {
            Err(says) => self.wrong(at, says),
            Ok(pieces) => {
                for piece in pieces {
                    if let Piece::Slot(slot, _) = piece {
                        self.slot(&slot, at);
                    }
                }
            }
        }
    }

    fn value(&mut self, show: &Show, wanted: &[Class], at: &Place) {
        let (text, at) = (show.value.as_deref().unwrap_or_default(), at.word("value"));
        let slot = match pieces(text) {
            Err(says) => return self.wrong(&at, says),
            Ok(pieces) => alone(&pieces),
        };
        let Some(slot) = slot else {
            let work = self.view.work.iter().find(|(_, work)| work.by.is_none());
            let such_as = work.map_or_else(|| "`{this.Stock}`".into(), |(name, _)| braced(name));
            let says = format!(
                "a value comes from what the view knows, such as {such_as}, and nothing stands beside it"
            );
            return self.wrong(&at, says);
        };
        self.is_one_of(&slot, text, wanted, show.look, &at);
    }

    /// A number that somebody wrote, or that the view knows.
    fn number(&mut self, given: Option<&Given>, at: &Place) {
        let Some(given) = given else { return };
        let text = given.to_string();
        match pieces(&text).map(|pieces| alone(&pieces)) {
            Err(says) => self.wrong(at, says),
            Ok(Some(slot)) => self.is_one_of(&slot, &text, &[Class::Number], Look::Number, at),
            Ok(None) if matches!(given, Given::Number(_)) => {}
            Ok(None) => self.wrong(at, format!("{} is no number", quoted(&text))),
        }
    }

    fn is_one_of(&mut self, slot: &Slot, text: &str, wanted: &[Class], look: Look, at: &Place) {
        let Some(meant) = self.slot(slot, at) else { return };
        if meant.class.is_some_and(|class| !wanted.contains(&class)) {
            let day = if wanted.contains(&Class::Day) { " or day" } else { "" };
            let says = format!(
                "{} is no number{day}, so `{}` cannot draw it: use `text`",
                quoted(text),
                look.word()
            );
            self.wrong(at, says);
        }
    }

    fn rows(&mut self, show: &Show, at: &Place) {
        let name = show.rows.as_deref().unwrap_or_default();
        let place = at.word("rows");
        self.is_used(name);
        if self.view.work.contains_key(name) {
            return self.groups(show, name, at);
        }
        if !self.view.read.contains_key(name) {
            let known: Vec<&str> =
                self.view.read.keys().chain(self.view.work.keys()).map(String::as_str).collect();
            return self.wrong(&place, not_there("there is no read", name, "", &known));
        }
        if !self.is_known(name) {
            return;
        }
        let mut shown = Vec::new();
        for (number, word) in show.fields.iter().enumerate() {
            shown.push(self.given_field(name, word, &at.word("fields").at(number)));
        }
        let by = show.by.as_deref().map(|word| (word, self.given_field(name, word, &at.word("by"))));
        if show.fields.is_empty() {
            self.use_all(name);
        }
        let gives = self.gives(name);
        let fits = || fitting(&gives);
        match show.look {
            Look::Board => {
                if let Some((_, Some(by))) = by
                    && !is_group(by.kind)
                {
                    let says = format!(
                        "{} has no few values to make columns of. These fit: {}",
                        called(&by),
                        fits()
                    );
                    self.wrong(&at.word("by"), says);
                }
            }
            Look::Calendar => self.is_day(by, &fits(), at),
            Look::Bars | Look::Line => {
                let look = show.look.word();
                if show.look == Look::Line {
                    if by.is_none() {
                        let says = format!(
                            "a line goes through days: name with `by` which day of {}. These fit without one: {}",
                            quoted(name),
                            fits()
                        );
                        return self.wrong(at, says);
                    }
                    self.is_day(by, &fits(), at);
                }
                match (&show.fields[..], &shown[..]) {
                    ([_], [Some(field)]) if class(field) != Some(Class::Number) => {
                        let says = format!(
                            "{} is no number, so `{look}` cannot draw it. These fit: {}",
                            called(field),
                            fits()
                        );
                        self.wrong(&at.word("fields").at(0), says);
                    }
                    ([_], _) => {}
                    _ => {
                        let says = format!("`{look}` draw one number of each row: name it in `fields`");
                        self.wrong(at, says);
                    }
                }
            }
            _ => {}
        }
    }

    fn is_day(&mut self, by: Option<(&str, Option<Property>)>, fits: &str, at: &Place) {
        if let Some((_, Some(by))) = by
            && class(&by) != Some(Class::Day)
        {
            self.wrong(&at.word("by"), format!("{} is no day. These fit: {fits}", called(&by)));
        }
    }

    /// What was worked out for each group has two parts: the group and its number.
    fn groups(&mut self, show: &Show, name: &str, at: &Place) {
        let Some(work) = self.view.work.get(name) else { return };
        let Some(by) = &work.by else {
            let says = format!(
                "{} is one number and no rows: use the look `number`, or give it a `by`",
                quoted(name)
            );
            return self.wrong(&at.word("rows"), says);
        };
        for word in ["fields", "by"].into_iter().filter(|word| written(show).contains(word)) {
            self.wrong(
                &at.word(word),
                format!("each row of {} is a group and its number: take this out", quoted(name)),
            );
        }
        let by = self.gives(&work.of).into_iter().find(|one| one.called() == by || one.field == *by);
        let is_day = by.as_ref().and_then(class) == Some(Class::Day);
        let is_right = match show.look {
            Look::Bars | Look::Table | Look::List => true,
            Look::Line => is_day || by.is_none(),
            _ => false,
        };
        if !is_right {
            let line = if is_day { ", `line`" } else { "" };
            let says = format!(
                "`{}` cannot draw one number for each {}. These fit: `bars`{line}, `table`, `list`",
                show.look.word(),
                by.map_or_else(|| "group".into(), |by| called(&by))
            );
            self.wrong(at, says);
        }
    }

    /// Another view stands here. What is wrong inside it is told where it is written.
    fn nested(&mut self, show: &Show, at: &Place) {
        let name = show.view.as_deref().unwrap_or_default();
        let place = at.word("view");
        let own = self.own_name();
        if let Some(says) = self.too_deep(name, &mut vec![own.to_owned()]) {
            return self.wrong(&place, says);
        }
        let Some(other) = (self.world.view)(name) else {
            return self
                .wrong(&place, format!("there is no view {}: look at the list of views", quoted(name)));
        };
        if other.top_of.is_some() && other.top_of != self.view.top_of {
            let kind = other.top_of.as_deref().unwrap_or_default();
            let says = format!(
                "{} stands on top of a kind, so this view needs `top_of = {kind:?}` too",
                quoted(name)
            );
            self.wrong(&place, says);
        }
        for (word, given) in &show.set {
            let at = at.word("set").word(word);
            match other.can_set.get(word) {
                Some(setting) => self.compared(&as_property(word, setting), Test::Is, given, &at),
                None => {
                    let known: Vec<&str> = other.can_set.keys().map(String::as_str).collect();
                    self.wrong(
                        &at,
                        not_there(&format!("in {} nobody can set", quoted(name)), word, "", &known),
                    );
                }
            }
        }
    }

    /// Why this view cannot stand below those on the way to it, or nothing. The way never gets longer than the limit, so
    /// this ends.
    fn too_deep(&self, name: &str, way: &mut Vec<String>) -> Option<String> {
        let line = |way: &[String]| {
            way.iter().map(String::as_str).chain([name]).map(quoted).collect::<Vec<_>>().join(" → ")
        };
        if let Some(start) = way.iter().position(|one| one == name) {
            return Some(format!("a view cannot show itself. This is a circle: {}", line(&way[start..])));
        }
        if way.len() == ViewFile::MOST_DEEP {
            return Some(format!(
                "views stand at most {} deep in each other, and here is one more: {}",
                ViewFile::MOST_DEEP,
                line(way)
            ));
        }
        let other = (self.world.view)(name)?;
        let mut inner = Vec::new();
        names_in(&other.show, &mut inner);
        way.push(name.to_owned());
        let found = inner.iter().find_map(|inner| self.too_deep(inner, way));
        way.pop();
        found
    }
}

/// The views that stand in these looks, each once.
fn names_in(shows: &[Show], found: &mut Vec<String>) {
    for show in shows {
        if let Some(name) = show.view.as_ref().filter(|name| show.look == Look::View && !found.contains(name))
        {
            found.push(name.clone());
        }
        names_in(&show.inner, found);
    }
}
