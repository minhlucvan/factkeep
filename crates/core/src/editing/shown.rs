//! A part of a page that shows other pages, and a heading that is a tab. In the file a part is a link whose title says
//! what it shows, and a tab has a comment behind its words. So every other program shows a link and a heading.

use std::collections::BTreeMap;

use super::{Kind, Line, Look, Says, Word};

/// What a part shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shows {
    /// Pages in a view with columns.
    Table,
    /// Tasks.
    Tasks,
    /// The pages below a place, by name.
    Pages,
    /// One view: `make-views`. The link leads to it.
    View,
}

impl Shows {
    /// All that there are.
    pub const ALL: [Self; 4] = [Self::Table, Self::Tasks, Self::Pages, Self::View];

    /// Its word in the file.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Table => "table",
            Self::Tasks => "tasks",
            Self::Pages => "pages",
            Self::View => "view",
        }
    }
}

/// A part of a page that shows other pages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PagePart {
    /// What it shows.
    pub shows: Shows,
    /// The place, as the link says it. `#` is the page itself.
    pub to: String,
    /// What stands above it.
    pub title: String,
    /// Only pages of this kind. Only a table has one.
    pub kind: Option<String>,
    /// The view that is open first.
    pub view: Option<String>,
    /// Whether the page is the page of this part.
    pub whole: bool,
    /// What is set for this page alone, such as `below: 600`. Only a view has something to set, and it knows which names
    /// there are.
    pub set: BTreeMap<String, String>,
}

impl PagePart {
    /// The part that this paragraph is, if it is one. A title that is not read in full makes a plain link.
    #[must_use]
    pub fn of(kind: &Kind) -> Option<Self> {
        let Kind::Paragraph(Line { words, .. }) = kind else { return None };
        let [Word { says: Says::Text(name), look: Look { link: Some((to, said)), .. } }] = &words[..] else {
            return None;
        };
        let is_plain = words[0].look == Look { link: Some((to.clone(), said.clone())), ..Look::default() };
        if !is_plain || to.trim().is_empty() {
            return None;
        }
        let mut said = said.split(';').map(str::trim);
        let shows = said.next()?.strip_prefix("part:")?.trim();
        let shows = Shows::ALL.into_iter().find(|one| one.word() == shows)?;
        // A page is no view of itself.
        if shows == Shows::View && to == "#" {
            return None;
        }
        let mut part = Self {
            shows,
            to: to.clone(),
            title: name.clone(),
            kind: None,
            view: None,
            whole: false,
            set: BTreeMap::new(),
        };
        let read = |value: &str| {
            let value = Some(value.trim()).filter(|value| !value.is_empty())?;
            Some(value.replace("%3B", ";").replace("%25", "%"))
        };
        for one in said {
            if one == "whole" && !part.whole && shows != Shows::View {
                part.whole = true;
                continue;
            }
            let (word, value) = one.split_once(':')?;
            if shows == Shows::View {
                // `kind` and `view` can be names of settings, so nothing else is looked for here.
                if part.set.insert(read(word)?, read(value)?).is_some() {
                    return None;
                }
                continue;
            }
            let place = match word.trim_end() {
                "kind" if shows == Shows::Table => &mut part.kind,
                "view" => &mut part.view,
                _ => return None,
            };
            if place.replace(read(value)?).is_some() {
                return None;
            }
        }
        Some(part)
    }

    /// The paragraph that it is in the page.
    ///
    /// # Errors
    ///
    /// What is missing, in words for a person.
    pub fn kind(&self) -> Result<Kind, &'static str> {
        let one_line = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        // A `;` ends a word of the title, so one in a name is written as in an address.
        let kept = |name: &str| name.replace("%25", "%2525").replace("%3B", "%253B").replace(';', "%3B");
        let named = |name: &Option<String>| {
            name.as_deref().map(one_line).filter(|name| !name.is_empty()).map(|name| kept(&name))
        };
        let (title, to) = (one_line(&self.title), self.to.trim());
        if to.is_empty() {
            return Err("a part needs the place whose pages it shows: choose one, and save again");
        }
        if title.is_empty() {
            return Err("a part needs a name: write what it shows, and save again");
        }
        let is_view = self.shows == Shows::View;
        if is_view && to == "#" {
            return Err(
                "a view needs its own address, such as `/views/what-to-order`: choose one, and save again",
            );
        }
        if is_view && (self.kind.is_some() || self.view.is_some() || self.whole) {
            return Err(
                "a view says itself what it shows: take `kind`, `view` and `whole` away, and save again",
            );
        }
        if !is_view && !self.set.is_empty() {
            return Err("only a view has something to set: take that away, and save again");
        }
        let mut set = String::new();
        for (name, value) in &self.set {
            let (name, value) = (one_line(name), one_line(value));
            if name.is_empty() || name.contains(':') || value.is_empty() {
                return Err(
                    "what is set on a view needs a name without `:` and a value: write both, and save again",
                );
            }
            set += &format!("; {}: {}", kept(&name), kept(&value));
        }
        let kind = named(&self.kind);
        if kind.is_some() && self.shows != Shows::Table {
            return Err("only a table shows pages of one kind: take the kind away, and save again");
        }
        let kind = kind.map(|kind| format!("; kind: {kind}")).unwrap_or_default();
        let view = named(&self.view).map(|view| format!("; view: {view}")).unwrap_or_default();
        let whole = if self.whole { "; whole" } else { "" };
        let said = format!("part: {}{kind}{view}{whole}{set}", self.shows.word());
        let look = Look { link: Some((to.to_owned(), said)), ..Look::default() };
        Ok(Kind::Paragraph(Line { at: 0..0, words: vec![Word { says: Says::Text(title), look }] }))
    }
}

/// Whether this is the mark behind the words of a tab.
fn is_mark(word: &Word) -> bool {
    let Says::AsIs(text) = &word.says else { return false };
    let inside = text.strip_prefix("<!--").and_then(|text| text.strip_suffix("-->"));
    inside.is_some_and(|inside| inside.trim() == "tab")
}

/// The words of a heading that is a tab, without the mark behind them. `None` if it is no tab.
#[must_use]
pub fn tab_of(line: &Line) -> Option<Line> {
    let (_, words) = line.words.split_last().filter(|(last, _)| is_mark(last))?;
    let mut words = words.to_vec();
    if let Some(Word { says: Says::Text(text), .. }) = words.last_mut() {
        text.truncate(text.trim_end().len());
    }
    words.retain(|word| !matches!(&word.says, Says::Text(text) if text.is_empty()));
    Some(Line { at: line.at.clone(), words })
}

/// The words of a heading as those of a tab.
#[must_use]
pub fn as_tab(line: Line) -> Line {
    let plain = |says| Word { says, look: Look::default() };
    let space = (!line.words.is_empty()).then(|| plain(Says::Text(" ".into())));
    let mark = plain(Says::AsIs("<!-- tab -->".into()));
    let words = line.words.into_iter().chain(space).chain([mark]).collect();
    Line { at: line.at, words: super::read::tidy(words) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Left, parts, saved};

    fn read(text: &str) -> Option<PagePart> {
        PagePart::of(&parts(text)[0].kind)
    }

    fn varieties() -> PagePart {
        PagePart {
            shows: Shows::Table,
            to: "/varieties".into(),
            title: "All varieties".into(),
            kind: Some("variety".into()),
            view: Some("Board".into()),
            whole: false,
            set: BTreeMap::new(),
        }
    }

    /// Scenario: page-parts: A table between two paragraphs
    #[test]
    fn a_link_with_such_a_title_is_a_part() {
        let page =
            "Before.\n\n[All varieties](/varieties \"part: table; kind: variety; view: Board\")\n\nAfter.\n";
        assert_eq!(PagePart::of(&parts(page)[1].kind), Some(varieties()));
        let tasks = read("[Tasks](# 'part:tasks ;whole')").unwrap();
        assert_eq!((tasks.shows, tasks.to.as_str(), tasks.whole), (Shows::Tasks, "#", true));
        assert_eq!(read("[P](/a \"part: pages\")").unwrap().shows, Shows::Pages);
    }

    /// Scenario: page-parts: A title that nobody here knows
    #[test]
    fn what_is_not_read_in_full_is_a_plain_link() {
        for page in [
            "[a](/a \"part: chart\")",
            "[a](/a \"part:\")",
            "[a](/a \"part: table; colour: red\")",
            "[a](/a \"part: table; view: A; view: B\")",
            "[a](/a \"part: table; whole; whole\")",
            "[a](/a \"part: table; whole: yes\")",
            "[a](/a \"part: table; view:\")",
            "[a](/a \"part: table; view\")",
            "[a](/a \"part: table;\")",
            "[a](/a \"part: tasks; kind: variety\")",
            "[a](/a \"view: Board; part: table\")",
            "[a](/a \"a part: table\")",
            "[a](/a) \"part: table\"",
            "See [a](/a \"part: table\")",
            "[a](/a \"part: table\")[a](/b \"part: table\")",
            "[a *b*](/a \"part: table\")",
            "[a]( \"part: table\")",
            "# [a](/a \"part: table\")",
        ] {
            assert_eq!(read(page), None, "{page}");
        }
    }

    /// Scenario: page-parts: A new part is read again
    #[test]
    fn a_new_part_is_read_as_what_it_was() {
        let page = "Before.\n\nAfter.\n";
        for name in
            ["Board", "a \"b\" 'c'", "[x](y) ]", "50%; 100%3B %25", "a\\b \\; c", "&amp; <b> `c`", "ä 茶"]
        {
            for (shows, whole) in [(Shows::Table, false), (Shows::Tasks, true), (Shows::Pages, false)] {
                let kind = (shows == Shows::Table).then(|| name.to_owned());
                let one = PagePart {
                    shows,
                    kind,
                    view: Some(name.into()),
                    title: name.into(),
                    whole,
                    ..varieties()
                };
                let left = [Left::Same(0), Left::New(None, one.kind().unwrap()), Left::Same(1)];
                let new = saved(page, &left).unwrap();
                assert!(new.starts_with("Before.\n\n[") && new.ends_with(")\n\nAfter.\n"), "{new}");
                assert_eq!(PagePart::of(&parts(&new)[1].kind), Some(one), "{new}");
            }
        }
        let written = saved("", &[Left::New(None, varieties().kind().unwrap())]).unwrap();
        assert_eq!(written, "[All varieties](/varieties \"part: table; kind: variety; view: Board\")\n");
    }

    /// Scenario: page-parts: Another part of the page is changed
    #[test]
    fn whoever_wrote_it_it_is_found() {
        let is_ours = |text: &&str| match &parts(text)[0].kind {
            Kind::Heading(_, line) => tab_of(line).is_some(),
            kind => PagePart::of(kind).is_some(),
        };
        assert_eq!(crate::editing::written::PARTS.iter().filter(|text| is_ours(text)).count(), 4);
    }

    fn to_order(set: &[(&str, &str)]) -> PagePart {
        let set = set.iter().map(|(name, value)| ((*name).to_owned(), (*value).to_owned())).collect();
        let (to, title) = ("/views/what-to-order".into(), "What to order".into());
        PagePart { shows: Shows::View, to, title, kind: None, view: None, whole: false, set }
    }

    /// Scenario: views: Two pages, two limits
    #[test]
    fn a_view_has_what_is_set_for_this_page() {
        let page =
            "[What to order](/views/what-to-order \"part: view; below: 600; only from: Oakrow: west\")\n";
        let one = to_order(&[("below", "600"), ("only from", "Oakrow: west")]);
        assert_eq!(read(page), Some(one.clone()));
        assert_eq!(saved("", &[Left::New(None, one.kind().unwrap())]).unwrap(), page);
        assert_eq!(read("[What to order](/views/what-to-order \"part: view\")"), Some(to_order(&[])));
        for value in ["50%; 100%3B %25", "a \"b\" 'c'", "ä 茶"] {
            // Words that mean something in a table are names like others here.
            let one = to_order(&[("kind", value), ("view", value), ("whole", value)]);
            let new = saved("", &[Left::New(None, one.kind().unwrap())]).unwrap();
            assert_eq!(read(&new), Some(one), "{new}");
        }
    }

    /// Scenario: views: Another program opens the page
    #[test]
    fn what_is_no_view_is_a_plain_link_and_is_not_written() {
        for page in [
            "[a](# \"part: view\")",
            "[a](/a \"part: view; whole\")",
            "[a](/a \"part: view; below\")",
            "[a](/a \"part: view; below:\")",
            "[a](/a \"part: view; : 600\")",
            "[a](/a \"part: view; below: 1; below: 2\")",
            "[a](/a \"part: table; below: 600\")",
        ] {
            assert_eq!(read(page), None, "{page}");
        }
        let refused = |one: PagePart| one.kind().unwrap_err();
        assert!(refused(PagePart { to: "#".into(), ..to_order(&[]) }).contains("address"));
        assert!(refused(PagePart { whole: true, ..to_order(&[]) }).contains("whole"));
        assert!(refused(to_order(&[("a:b", "1")])).contains("name"));
        assert!(refused(to_order(&[("below", " ")])).contains("value"));
        assert!(
            refused(PagePart { set: to_order(&[("below", "1")]).set, ..varieties() }).contains("only a view")
        );
    }

    /// Scenario: page-parts: A new part is read again
    #[test]
    fn a_part_without_a_place_or_a_name_is_refused() {
        assert!(PagePart { to: " ".into(), ..varieties() }.kind().unwrap_err().contains("place"));
        assert!(PagePart { title: "\n".into(), ..varieties() }.kind().unwrap_err().contains("name"));
        assert!(PagePart { shows: Shows::Tasks, ..varieties() }.kind().unwrap_err().contains("kind"));
        // An empty kind or view is none, and a line that breaks goes on.
        let one = PagePart { title: "All\nof it".into(), kind: Some(" ".into()), view: None, ..varieties() };
        let read = PagePart::of(&one.kind().unwrap()).unwrap();
        assert_eq!((read.title.as_str(), read.kind), ("All of it", None));
    }

    /// Scenario: page-parts: A page with two tabs
    #[test]
    fn a_heading_with_the_mark_is_a_tab() {
        let line = |text: &str| match &parts(text)[0].kind {
            Kind::Heading(_, line) => line.clone(),
            other => panic!("{other:?}"),
        };
        let words = |line: &Line| line.words.clone();
        for text in [
            "## Selling *now* <!-- tab -->",
            "## Selling *now*  <!--tab-->  ##",
            "Selling *now* <!-- tab -->\n---",
        ] {
            assert_eq!(words(&tab_of(&line(text)).unwrap()), words(&line("## Selling *now*")), "{text}");
        }
        assert_eq!(words(&tab_of(&line("# <!-- tab -->")).unwrap()), []);
        for text in
            ["## Selling", "## <!-- tab --> Selling", "## Selling <!-- tabs -->", "## Selling `<!-- tab -->`"]
        {
            assert_eq!(tab_of(&line(text)), None, "{text}");
        }
        let new = as_tab(line("# Selling *now*"));
        let new = saved("Tea.\n", &[Left::Same(0), Left::New(None, Kind::Heading(2, new))]).unwrap();
        assert_eq!(new, "Tea.\n\n## Selling *now* <!-- tab -->\n");
    }
}
