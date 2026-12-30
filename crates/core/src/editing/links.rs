//! Where the links of a page lead. The text is only read here and never changed.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use factkeep_contract::{FromFile, Key};

use pulldown_cmark::{Event, LinkType, Tag, TagEnd};

use super::{Kind, Line, Part, Says, parts};
use crate::artifact::parser;
use crate::folder::fold;

/// What a page can be called by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Names {
    key: Name,
    title: Name,
    /// The rule of the folder that has its file, and the path there.
    file: Option<(Key, Name)>,
}

/// A name or a path without the ending of a page, as two people may write it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Name {
    /// In small letters.
    exact: String,
    /// Also without accents and signs.
    folded: String,
}

/// A link to another page, as it is meant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    /// The heading there.
    pub heading: Option<String>,
    /// Whether it can only mean a page. A path such as `../run.py` can also mean a file that is no page.
    pub is_page: bool,
    path: String,
    /// Whether the path begins at the folder of the page, and not anywhere.
    is_beside: bool,
}

/// Where a link leads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Leads<'a> {
    /// To a place on the same page.
    Here,
    /// To this page.
    To(&'a Key),
    /// So many pages can be meant.
    Unclear(usize),
    /// To one of these, and nobody can tell to which, because one left the address that another one has.
    OneOf(Vec<&'a Key>),
    /// No page has the name.
    Nowhere,
}

/// The links of a page to others, each by how it is written there: `[[Name]]` with its brackets, or the address of a
/// Markdown link.
pub fn links(text: &str) -> BTreeMap<String, Link> {
    // A person who writes `\[\[Name]]` wants no link. The words of a part do not show that any more.
    let written: BTreeSet<String> = in_brackets(text).map(|inner| inner.replace("\\|", "|")).collect();
    let mut found = BTreeMap::new();
    each_line(&parts(text), &mut |line| {
        for word in &line.words {
            match (&word.says, &word.look.link) {
                (_, Some((to, _))) if !found.contains_key(to) => {
                    found.extend(beside(to).map(|link| (to.clone(), link)));
                }
                (Says::Text(text), None) => {
                    let inner = in_brackets(text).filter(|inner| written.contains(*inner));
                    found.extend(inner.filter_map(|inner| Some((format!("[[{inner}]]"), named(inner)?))));
                }
                _ => {}
            }
        }
    });
    found
}

/// A link from how it is written, as [`links`] names it.
pub fn link_as_written(written: &str) -> Option<Link> {
    match written.strip_prefix("[[").and_then(|rest| rest.strip_suffix("]]")) {
        Some(inner) => named(inner),
        None => beside(written),
    }
}

/// Whether the address of a Markdown link is a path to another page and holds nothing else. Else words can stand in it
/// that lead nowhere, such as those after `?`, a heading, or a folder that the next `..` leaves again.
pub fn is_only_a_path(written: &str) -> bool {
    let path = decoded(written);
    let down = path.split('/').skip_while(|name| matches!(*name, "" | "." | ".."));
    beside(written).is_some_and(|link| link.is_page && !link.path.is_empty())
        && !written.contains(['?', '#'])
        && down.clone().all(|name| !matches!(name, "" | "." | ".."))
}

/// A link to a place, such as `[1.50](#price)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Here {
    /// The address of another page as it is written, with the place, as [`links`] has it. Empty for the page itself.
    pub to: String,
    /// The place, without the sign before it.
    pub place: String,
    /// The words of the link.
    pub words: String,
    /// Where exactly these words stand in the text. `None` if they are written in another way there, such as `1\.50`.
    pub at: Option<Range<usize>>,
}

/// The links of a page to places on itself.
pub(crate) fn links_here(text: &str) -> Vec<Here> {
    let mut found = links_to_places(text);
    found.retain(|link| link.to.is_empty());
    found
}

/// The place that an address leads to, and the address if it is on another page.
fn place_of(to: &str) -> Option<(String, String)> {
    match to.strip_prefix('#') {
        Some(place) => (!place.is_empty()).then(|| (String::new(), decoded(place))),
        None => beside(to)?.heading.map(|place| (to.to_owned(), place)),
    }
}

/// The links of a page to places on itself and on others, in their order, from all that we understand: never from code, and not from what is only
/// shown as it is written. A link whose words hold more than words, such as code or a picture, is left out.
pub(crate) fn links_to_places(text: &str) -> Vec<Here> {
    // Most pages have none, and need not be read a second time.
    if !text.contains("](") || !text.contains('#') {
        return Vec::new();
    }
    let all = parts(text);
    let mut from = 0;
    let mut unknown: Vec<Range<usize>> = Vec::new();
    for part in &all {
        match &part.kind {
            Kind::Front(_) => from = part.at.end,
            Kind::AsIs(_) => unknown.push(part.at.clone()),
            _ => {}
        }
    }
    let mut found = Vec::new();
    // The link that is open so far, and whether it holds only words.
    let mut open: Option<(Here, bool)> = None;
    for (event, at) in parser(&text[from..]).into_offset_iter() {
        let at = at.start + from..at.end + from;
        match event {
            Event::Start(Tag::Link { link_type: LinkType::Inline, dest_url, .. }) => {
                // The parts stand in their order.
                let next = unknown.partition_point(|part| part.end <= at.start);
                let is_known = unknown.get(next).is_none_or(|part| part.start >= at.end);
                let place = place_of(&dest_url).filter(|_| is_known);
                open = place.map(|(to, place)| (Here { to, place, words: String::new(), at: None }, true));
            }
            Event::End(TagEnd::Link) => {
                if let Some((mut link, true)) = open.take()
                    && !link.words.is_empty()
                {
                    link.at = link.at.filter(|at| text[at.clone()] == link.words);
                    found.push(link);
                }
            }
            Event::Text(more) => {
                if let Some((link, _)) = &mut open {
                    link.words.push_str(&more);
                    link.at = Some(link.at.as_ref().map_or(at.start, |first| first.start)..at.end);
                }
            }
            Event::Start(Tag::Strong | Tag::Emphasis | Tag::Strikethrough)
            | Event::End(TagEnd::Strong | TagEnd::Emphasis | TagEnd::Strikethrough) => {}
            _ => {
                if let Some((_, is_plain)) = &mut open {
                    *is_plain = false;
                }
            }
        }
    }
    found
}

fn each_line(parts: &[Part], look: &mut dyn FnMut(&Line)) {
    for part in parts {
        match &part.kind {
            Kind::Paragraph(line) | Kind::Heading(_, line) => look(line),
            Kind::List(_, items) => items.iter().for_each(|item| each_line(&item.parts, look)),
            Kind::Quote(parts) => each_line(parts, look),
            Kind::Table(_, rows) => rows.iter().flat_map(|row| &row.cells).for_each(&mut *look),
            Kind::Front(_) | Kind::Code(..) | Kind::Rule | Kind::AsIs(_) => {}
        }
    }
}

/// What stands between `[[` and `]]` in one line, without brackets of its own. `![[…]]` puts something into the page and
/// is no link. The page in the browser looks for the same.
pub(crate) fn in_brackets(text: &str) -> impl Iterator<Item = &str> {
    text.match_indices('[').filter_map(|(at, _)| {
        let rest = text[at..].strip_prefix("[[")?;
        let end = rest.find(['[', ']', '\n'])?;
        let is_link = end > 0 && rest[end..].starts_with("]]") && !text[..at].ends_with('!');
        is_link.then(|| &rest[..end])
    })
}

/// `Name`, `Name|words` or `Name#Heading`.
fn named(inner: &str) -> Option<Link> {
    let whole = inner.split('|').next().unwrap_or(inner);
    let (path, heading) = apart(whole);
    let path = path.trim();
    let is_beside = path.starts_with("./") || path.starts_with("../");
    let link = Link { heading, is_page: true, path: path.trim_start_matches('/').to_owned(), is_beside };
    (!link.path.is_empty() || link.heading.is_some()).then_some(link)
}

/// The address of a Markdown link, if it leads to something beside the page.
fn beside(to: &str) -> Option<Link> {
    let names_a_scheme = to.split_once(':').is_some_and(|(scheme, _)| !scheme.contains(['/', '#', '?']));
    if names_a_scheme || to.starts_with("//") {
        return None;
    }
    let (path, heading) = apart(to);
    let path = decoded(path.split('?').next().unwrap_or(path));
    let heading = heading.map(|heading| decoded(&heading));
    let is_page = path.is_empty() || stem(&path).len() < path.len();
    (!path.is_empty() || heading.is_some()).then_some(Link { heading, is_page, path, is_beside: true })
}

/// The path and the last heading. `#^b1` names a block, and we do not know those.
fn apart(whole: &str) -> (&str, Option<String>) {
    let (path, heading) = whole.split_once('#').map_or((whole, None), |(path, rest)| (path, Some(rest)));
    let heading = heading.and_then(|rest| rest.rsplit('#').next()).map(str::trim);
    (path, heading.filter(|heading| !heading.is_empty() && !heading.starts_with('^')).map(str::to_owned))
}

fn decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut made = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let hex = |at: usize| bytes.get(at).and_then(|byte| (*byte as char).to_digit(16));
        if let (b'%', Some(high), Some(low)) = (bytes[at], hex(at + 1), hex(at + 2)) {
            made.push((high * 16 + low) as u8);
            at += 3;
        } else {
            made.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8(made).unwrap_or_else(|_| text.to_owned())
}

fn stem(path: &str) -> &str {
    let is_markdown =
        |ending: &str| ending.eq_ignore_ascii_case("md") || ending.eq_ignore_ascii_case("markdown");
    path.rsplit_once('.').filter(|(_, ending)| is_markdown(ending)).map_or(path, |(stem, _)| stem)
}

fn folder(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

fn last(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

fn last_two(path: &str) -> &str {
    path.rmatch_indices('/').nth(1).map_or(path, |(at, _)| &path[at + 1..])
}

/// Whether a path is this one, or ends with it.
fn ends(path: &str, with: &str) -> bool {
    path.strip_suffix(with).is_some_and(|before| before.is_empty() || before.ends_with('/'))
}

/// The text with other addresses in its Markdown links, for each that `to` knows a better one. All else stays as it is
/// written, also what looks like a link in code.
pub fn led_on(text: &str, to: impl Fn(&str) -> Option<String>) -> String {
    let from =
        parts(text).into_iter().filter(|part| matches!(part.kind, Kind::Front(_))).map(|part| part.at.end);
    let from = from.max().unwrap_or_default();
    let (mut made, mut end) = (String::new(), 0);
    for (event, at) in parser(&text[from..]).into_offset_iter() {
        let Event::Start(Tag::Link { link_type: LinkType::Inline, dest_url, .. }) = event else { continue };
        let Some(new) = to(&dest_url) else { continue };
        // The words of a link can hold the same signs, so the last ones begin the address.
        let at = at.start + from..at.end + from;
        let Some(open) = text[at.clone()].rfind("](") else { continue };
        let start = at.start + open + 2;
        let start = start + usize::from(text[start..].starts_with('<'));
        // An address that is written with signs of its own is not looked for.
        if text[start..].starts_with(&*dest_url) {
            made += &text[end..start];
            made += &new;
            end = start + dest_url.len();
        }
    }
    made + &text[end..]
}

/// A path from the folder of a page, from the top. `None` if it leads outside.
pub fn path_beside(from: &str, path: &str) -> Option<String> {
    let start = if path.starts_with('/') { "" } else { folder(from) };
    let mut names: Vec<&str> = start.split('/').filter(|name| !name.is_empty()).collect();
    for name in path.split('/') {
        match name {
            "" | "." => {}
            ".." => drop(names.pop()?),
            name => names.push(name),
        }
    }
    Some(names.join("/"))
}

impl Name {
    fn new(path: &str) -> Self {
        let path = stem(path.trim());
        Self { exact: path.to_lowercase(), folded: fold(path) }
    }

    /// 0 if they are the same, and 1 if they are but for accents and signs.
    fn same(&self, other: &Self) -> Option<usize> {
        [self.exact == other.exact, self.folded == other.folded].iter().position(|is| *is)
    }

    /// As [`Self::same`], for a path that is this one or ends with it.
    fn ends(&self, path: &Self) -> Option<usize> {
        [ends(&path.exact, &self.exact), ends(&path.folded, &self.folded)].iter().position(|is| *is)
    }
}

impl Names {
    /// The names of a page.
    pub fn new(key: &Key, title: &str, file: Option<&FromFile>) -> Self {
        let file = file.map(|file| (file.folder.clone(), Name::new(&file.path)));
        Self { key: Name::new(key.as_str()), title: Name::new(title), file }
    }

    /// Under which words this page is looked for.
    pub fn index(&self) -> BTreeSet<String> {
        let paths = std::iter::once(&self.key).chain(self.file.as_ref().map(|(_, name)| name));
        let ends = paths.flat_map(|name| [last(&name.folded), last_two(&name.folded)]);
        let mut words: BTreeSet<String> = ends.map(str::to_owned).collect();
        words.insert(self.title.folded.clone());
        words
    }

    /// How many folders lie between two pages.
    fn far(&self, other: &Self) -> usize {
        let [one, two] = [self, other].map(|names| folder(&names.key.exact).split('/'));
        let same = one.clone().zip(two.clone()).take_while(|(one, two)| one == two).count();
        one.count() + two.count() - 2 * same
    }
}

impl Link {
    /// The name alone, to search for.
    pub fn name(&self) -> &str {
        last(stem(&self.path))
    }

    /// What stays the same for two links to one page, whatever their words and headings are.
    pub fn place(&self) -> (bool, &str) {
        (self.is_beside, &self.path)
    }

    /// Under which words the page is looked for from this page. See [`Names::index`]. Many pages can have one name, so a
    /// path is looked for with its folder.
    pub fn wanted(&self, from: &Names) -> BTreeSet<String> {
        if self.is_beside {
            let pages = std::iter::once(&from.key).chain(from.file.as_ref().map(|(_, file)| file));
            let paths = pages.filter_map(|page| path_beside(&page.exact, &self.path));
            return paths.map(|path| last_two(&Name::new(&path).folded).to_owned()).collect();
        }
        let name = Name::new(&self.path);
        BTreeSet::from([last_two(&name.folded).to_owned(), name.folded])
    }

    /// Where it leads from this page, if these are the pages that are found under its words. A page that moved is in it
    /// once for each address, always with the key of now, and with the names that it has or had there.
    pub fn leads<'a>(&self, from: &Names, found: &[(&'a Key, &Names)]) -> Leads<'a> {
        if self.path.is_empty() {
            return Leads::Here;
        }
        let ranks: Vec<Option<usize>> = if self.is_beside {
            // Two files of one folder say where they lie. Of others only the place in the space is known.
            let place = path_beside(&from.key.exact, &self.path).map(|path| Name::new(&path));
            let file = from.file.as_ref().map(|(rule, file)| {
                (rule, path_beside(&file.exact, &self.path).map(|path| Name::new(&path)))
            });
            let rank = |names: &Names| match (&file, &names.file) {
                (Some((rule, path)), Some((other, file))) if *rule == other => path.as_ref()?.same(file),
                _ => place.as_ref()?.same(&names.key),
            };
            found.iter().map(|(_, names)| rank(names)).collect()
        } else {
            let name = Name::new(&self.path);
            // The name of a file or a page comes before a title.
            let rank = |names: &Names| {
                let file = names.file.as_ref().and_then(|(_, file)| name.ends(file));
                let path = [file, name.ends(&names.key)].into_iter().flatten().min();
                path.or_else(|| Some(name.same(&names.title)? + 2))
            };
            found.iter().map(|(_, names)| rank(names)).collect()
        };
        let Some(best) = ranks.iter().flatten().min() else { return Leads::Nowhere };
        let named = found.iter().zip(&ranks).filter(|(_, rank)| rank.as_ref() == Some(best));
        let named: Vec<(usize, &Key, &Names)> =
            named.map(|((key, names), _)| (from.far(names), *key, *names)).collect();
        let near = named.iter().map(|(far, ..)| far).min();
        let nearest: Vec<_> = named.iter().filter(|(far, ..)| Some(far) == near).collect();
        // Whoever has or had the address of one of them is meant as well, however well its other names fit.
        let at = |names: &Names| nearest.iter().any(|(.., one)| one.key == names.key);
        let meant = found.iter().zip(&ranks).filter(|((_, names), rank)| rank.is_some() && at(names));
        let meant: Vec<_> = meant.map(|(one, _)| one).collect();
        let keys: BTreeSet<&Key> = meant.iter().map(|(key, _)| *key).collect();
        let is_left = |(key, names): &&(&Key, &Names)| names.key != Name::new(key.as_str());
        match keys.first() {
            Some(key) if keys.len() == 1 => Leads::To(key),
            _ if meant.iter().any(is_left) => Leads::OneOf(keys.into_iter().collect()),
            _ => Leads::Unclear(named.iter().map(|(_, key, _)| key).collect::<BTreeSet<_>>().len()),
        }
    }
}
