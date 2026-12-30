//! Whether each look can draw what it is given, and which ones could.

use factkeep_contract::{FieldKind, Given, Look, Property, Show, Test, ViewFile};

use super::Place;
use super::check::{Check, Class, Meant, as_property, braced, called};
use super::limits::looks as all_looks;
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
        Look::Html => (&["file"], &[]),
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
        ("file", show.file.is_some()),
        ("view", show.view.is_some()),
        ("set", !show.set.is_empty()),
        ("in", !show.inner.is_empty()),
    ];
    all.into_iter().filter(|(_, is_there)| *is_there).map(|(word, _)| word).collect()
}

/// What a view has with all views that stand in it.
#[derive(Default)]
struct Sums {
    looks: usize,
    reads: usize,
    over: usize,
}

impl Sums {
    fn is_too_much(&self) -> bool {
        self.looks > ViewFile::MOST_LOOKS
            || self.reads > ViewFile::MOST_READS_IN_ALL
            || self.over > ViewFile::MOST_OVER
    }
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
        if let Some(says) = self.too_much() {
            return self.wrong(at, says);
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
        if show.look == Look::Html
            && let Some(file) = &show.file
            && !is_html_file(file)
        {
            let says = "an `html` look needs a file inside the view, such as `index.html`";
            self.wrong(&at.word("file"), says);
        }
        if show.most == Some(0) {
            self.wrong(&at.word("most"), "at least 1 row is shown, or the look can go");
        }
        match show.look {
            Look::Text => {}
            Look::Html => {
                let reads: Vec<String> = self.view.read.keys().cloned().collect();
                for read in reads {
                    self.is_used(&read);
                    self.use_all(&read);
                }
            }
            Look::Number => drop(self.value(show, &[Class::Number, Class::Day], at)),
            Look::Progress => {
                let part = self.value(show, &[Class::Number], at);
                let whole = self.number(show.of.as_ref(), &at.word("of"));
                self.in_one_unit(part, whole, &at.word("of"));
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
                let mark = self.number(show.mark.as_ref(), &at.word("mark"));
                let drawn = self.rows(show, at);
                self.in_one_unit(drawn, mark, &at.word("mark"));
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

    /// Two numbers in one picture have one unit, or 500 g of 2 kg would be a lot. A number that stands in the file has the
    /// unit of the other one.
    fn in_one_unit(&mut self, one: Option<Meant>, other: Option<Meant>, at: &Place) {
        let (Some(one), Some(other)) = (one, other) else { return };
        if one.class.is_some() && other.class.is_some() && one.unit != other.unit {
            let unit = |unit: Option<String>| unit.map_or_else(|| "no unit".into(), |unit| quoted(&unit));
            let says =
                format!("one is in {}, and this in {}: both need one unit", unit(one.unit), unit(other.unit));
            self.wrong(at, says);
        }
    }

    fn value(&mut self, show: &Show, wanted: &[Class], at: &Place) -> Option<Meant> {
        let (text, at) = (show.value.as_deref().unwrap_or_default(), at.word("value"));
        let slot = match pieces(text) {
            Err(says) => {
                self.wrong(&at, says);
                return None;
            }
            Ok(pieces) => alone(&pieces),
        };
        let Some(slot) = slot else {
            let work = self.view.work.iter().find(|(_, work)| work.by.is_none());
            let such_as = work.map_or_else(|| "`{this.Stock}`".into(), |(name, _)| braced(name));
            let says = format!(
                "a value comes from what the view knows, such as {such_as}, and nothing stands beside it"
            );
            self.wrong(&at, says);
            return None;
        };
        self.is_one_of(&slot, text, wanted, show.look, &at)
    }

    /// A number that the view knows, or one that somebody wrote, which gives nothing here.
    fn number(&mut self, given: Option<&Given>, at: &Place) -> Option<Meant> {
        let given = given?;
        let text = given.to_string();
        match pieces(&text).map(|pieces| alone(&pieces)) {
            Err(says) => self.wrong(at, says),
            Ok(Some(slot)) => return self.is_one_of(&slot, &text, &[Class::Number], Look::Number, at),
            Ok(None) if matches!(given, Given::Number(_)) => {}
            Ok(None) => self.wrong(at, format!("{} is no number", quoted(&text))),
        }
        None
    }

    fn is_one_of(
        &mut self,
        slot: &Slot,
        text: &str,
        wanted: &[Class],
        look: Look,
        at: &Place,
    ) -> Option<Meant> {
        let meant = self.slot(slot, at)?;
        if meant.class.is_some_and(|class| !wanted.contains(&class)) {
            let day = if wanted.contains(&Class::Day) { " or day" } else { "" };
            let says = format!(
                "{} is no number{day}, so `{}` cannot draw it: use `text`",
                quoted(text),
                look.word()
            );
            self.wrong(at, says);
            return None;
        }
        Some(meant)
    }

    /// What is drawn of the rows, if that is one number for each.
    fn rows(&mut self, show: &Show, at: &Place) -> Option<Meant> {
        let name = show.rows.as_deref().unwrap_or_default();
        let place = at.word("rows");
        self.is_used(name);
        if self.view.work.contains_key(name) {
            return self.groups(show, name, at);
        }
        if !self.view.read.contains_key(name) {
            let known: Vec<&str> =
                self.view.read.keys().chain(self.view.work.keys()).map(String::as_str).collect();
            self.wrong(&place, not_there("there is no read", name, "", &known));
            return None;
        }
        if !self.is_known(name) {
            return None;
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
                        self.wrong(at, says);
                        return None;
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
                    ([_], [Some(field)]) => return Some(Meant::by(field)),
                    ([_], _) => {}
                    _ => {
                        let says = format!("`{look}` draw one number of each row: name it in `fields`");
                        self.wrong(at, says);
                    }
                }
            }
            _ => {}
        }
        None
    }

    fn is_day(&mut self, by: Option<(&str, Option<Property>)>, fits: &str, at: &Place) {
        if let Some((_, Some(by))) = by
            && class(&by) != Some(Class::Day)
        {
            self.wrong(&at.word("by"), format!("{} is no day. These fit: {fits}", called(&by)));
        }
    }

    /// What was worked out for each group has two parts: the group and its number.
    fn groups(&mut self, show: &Show, name: &str, at: &Place) -> Option<Meant> {
        let work = self.view.work.get(name)?;
        let Some(by) = &work.by else {
            let says = format!(
                "{} is one number and no rows: use the look `number`, or give it a `by`",
                quoted(name)
            );
            self.wrong(&at.word("rows"), says);
            return None;
        };
        for word in ["fields", "by"].into_iter().filter(|word| written(show).contains(word)) {
            let says = format!("each row of {} is a group and its number: take this out", quoted(name));
            self.wrong(&at.word(word), says);
        }
        let by = self.property(&work.of, by);
        let result = self.result(work);
        let is_day = by.as_ref().and_then(class) == Some(Class::Day);
        // Without a class something is wrong with the work, and that is told there.
        let has_number = result.class.is_none_or(|class| class == Class::Number);
        let is_right = match show.look {
            Look::Table | Look::List => true,
            Look::Bars => has_number,
            Look::Line => has_number && (is_day || by.is_none()),
            _ => false,
        };
        if !is_right {
            let what = if has_number { "number" } else { "day" };
            let bars = if has_number { "`bars`, " } else { "" };
            let line = if has_number && is_day { "`line`, " } else { "" };
            let says = format!(
                "`{}` cannot draw one {what} for each {}. These fit: {bars}{line}`table`, `list`",
                show.look.word(),
                by.map_or_else(|| "group".into(), |by| called(&by))
            );
            self.wrong(at, says);
            return None;
        }
        Some(result)
    }

    /// Why the view with all that stand in it is too much, or nothing. It ends as soon as that is sure.
    fn too_much(&self) -> Option<String> {
        let mut sums = Sums::default();
        self.add_up(self.view, 1, &mut sums);
        let most = |what: &str, most: usize| {
            format!("with all views in it, the view has more than {most} {what}: take some out")
        };
        if sums.looks > ViewFile::MOST_LOOKS {
            return Some(most("looks", ViewFile::MOST_LOOKS));
        }
        if sums.over > ViewFile::MOST_OVER {
            return Some(most("reads with `over`", ViewFile::MOST_OVER));
        }
        (sums.reads > ViewFile::MOST_READS_IN_ALL).then(|| most("reads", ViewFile::MOST_READS_IN_ALL))
    }

    fn add_up(&self, view: &ViewFile, deep: usize, sums: &mut Sums) {
        sums.looks += all_looks(&view.show);
        sums.reads += view.read.len();
        sums.over += view.read.values().filter(|read| read.over.is_some()).count();
        let mut inner = Vec::new();
        views_in(&view.show, &mut inner);
        for name in inner {
            if deep == ViewFile::MOST_DEEP || sums.is_too_much() {
                return;
            }
            if let Some(other) = self.other(name) {
                self.add_up(&other, deep + 1, sums);
            }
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
        let Some(other) = self.other(name) else {
            return self
                .wrong(&place, format!("there is no view {}: look at the list of views", quoted(name)));
        };
        if let Some(kind) = other.stands_on().filter(|_| other.stands_on() != self.view.stands_on()) {
            let says = format!(
                "{} stands on pages of one kind, so this view needs `on = {kind:?}` too",
                quoted(name)
            );
            self.wrong(&place, says);
        }
        for (word, given) in &show.set {
            let at = at.word("set").word(word);
            match other.can_set.get(word) {
                Some(setting) => {
                    self.compared(&as_property(word, setting), Test::Is, given, &at);
                    self.days(&other, word, given, &at);
                }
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
        if let Some(says) = nesting_problem(way, name) {
            return Some(says);
        }
        let other = self.other(name)?;
        let mut inner = Vec::new();
        views_in(&other.show, &mut inner);
        inner.sort_unstable();
        inner.dedup();
        way.push(name.to_owned());
        let found = inner.iter().find_map(|inner| self.too_deep(inner, way));
        way.pop();
        found
    }
}

/// Why the view with this name cannot be drawn below those on the way to it, or nothing.
///
/// Whoever draws asks this too. A view is checked when it is written, and another one that stands in it can change later,
/// or be one that the writer could not see.
#[must_use]
pub fn nesting_problem(way: &[String], name: &str) -> Option<String> {
    let line = |way: &[String]| {
        way.iter().map(String::as_str).chain([name]).map(quoted).collect::<Vec<_>>().join(" → ")
    };
    if let Some(start) = way.iter().position(|one| one == name) {
        return Some(format!("a view cannot show itself. This is a circle: {}", line(&way[start..])));
    }
    (way.len() >= ViewFile::MOST_DEEP).then(|| {
        format!(
            "views stand at most {} deep in each other, and here is one more: {}",
            ViewFile::MOST_DEEP,
            line(way)
        )
    })
}

/// The names of the views that stand in these looks, each as often as it does.
fn views_in<'a>(shows: &'a [Show], found: &mut Vec<&'a str>) {
    for show in shows {
        found.extend(show.view.as_deref().filter(|_| show.look == Look::View));
        views_in(&show.inner, found);
    }
}

/// Whether a view may show this file in its `html` look: a relative path to an HTML file, with no way out.
fn is_html_file(file: &str) -> bool {
    let ending = |suffix: &str| file.len() > suffix.len() && file.to_ascii_lowercase().ends_with(suffix);
    !file.is_empty()
        && !file.starts_with('/')
        && !file.contains('\\')
        && !file.chars().any(char::is_control)
        && file.split('/').all(|part| !part.is_empty() && part != "." && part != "..")
        && (ending(".html") || ending(".htm"))
}
