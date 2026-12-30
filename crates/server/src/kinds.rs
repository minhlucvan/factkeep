//! Which kind each page has, and what a kind has: worked out at each question from what the lists know and from what stands
//! beside each place. No page is read for it.

pub(crate) mod changing;

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use axum::http::StatusCode;
use factkeep_contract::{
    At, Author, Collection, Face, FactId, FieldKind, FromPages, GivenType, Key, KindCheck, KindRule, Mandate,
    Pointer, Property, Sentence, TYPE_WORD, Then, Version, beginning_of, is_type, place_of_views, type_at,
    type_name, views_of,
};
use factkeep_review::{
    ApprovedCheck, Field, FieldValue, Gives, Ground, KindOf, KindPage, Leads, Led, Link, Means, SaidBy,
    Standard, Type, TypeOf, Worked, added_in_words, face, formula_in_words, is_standard, kind_by_place,
    kind_rule_in_words, links, properties_of_folder, properties_of_page, ready_sets, settled_anew, standard,
    type_of, unfit, with_standard, worked_values,
};
use factkeep_team::name_in_words;
use factkeep_team::shapes::{
    CheckMeanwhile, CheckRests, DoesStand, KindCheckShown, KindDoes, KindFrom, KindList, KindOfPage,
    KindProperty, KindSet, KindShown, KindWorks, LeadingPage, LedHere, Role, Stage, UnderAsk, UnderPage,
};
use pollster::block_on;

use crate::api::unknown::unknown;
use crate::caller::Caller;
use crate::index::{Known, Line};
use crate::listing::{known, soon_known};
use crate::refused::Refused;

/// Where kinds stand.
const TYPES: &str = "types/";
/// How many pages one property lists that lead to a page. The rest is a number.
const MOST_LED: usize = 50;

/// What a kind says beside its page.
struct Beside {
    version: Version,
    /// Or why it cannot be read.
    says: Result<Collection, String>,
}

/// The kinds of a space, as far as some of its pages need them. It holds only what this reader may see.
pub(crate) struct Kinds {
    known: Arc<Known>,
    beside: BTreeMap<Key, Beside>,
    folders: BTreeMap<Option<Key>, Gives>,
    standard: Vec<Standard>,
}

/// What is known of the sentences of a kind.
#[derive(Default)]
struct Stand {
    /// Those whose rule has a yes, and the last task that each made.
    approved: BTreeMap<String, Option<Key>>,
    /// The questions under the kind that no agent has answered.
    asked: Vec<String>,
}

/// The kind of a page.
#[derive(Clone)]
pub(crate) struct Has {
    pub(crate) kind: Type,
    /// Whether the page says it itself.
    pub(crate) own: bool,
}

impl Kinds {
    /// All that is needed for all pages.
    pub(crate) fn all(caller: &Caller) -> Result<Self, Refused> {
        let known = known(caller)?;
        let pages: Vec<Key> = known.pages.keys().cloned().collect();
        Self::of(caller, known, pages.iter())
    }

    /// The same for these pages only.
    fn of<'a>(
        caller: &Caller,
        known: Arc<Known>,
        pages: impl IntoIterator<Item = &'a Key>,
    ) -> Result<Self, Refused> {
        let known = known.seen(|key| caller.may_see(key));
        let mut places: BTreeSet<Key> = BTreeSet::from([views_of(None)]);
        for page in pages {
            places.extend(above(page).iter().map(|place| views_of(place.as_ref())));
        }
        // Whatever a value or a place leads to can be a kind, and there are few of them.
        let standard = standard();
        places.extend(
            types(&known.pages).chain(standard.iter().map(|one| &one.key)).map(|key| views_of(Some(key))),
        );
        places.retain(|place| caller.may_see(place));
        let places: Vec<Key> = places.into_iter().collect();
        let found = caller.store().read(&places, At::Latest)?;
        let read = places.into_iter().zip(found).filter_map(|(place, record)| {
            let record = record?;
            let says = Collection::read(&record.fact)?.map_err(|problem| problem.to_string());
            Some((place, Beside { version: record.version, says }))
        });
        let mut kinds = Self { known, beside: read.collect(), folders: BTreeMap::new(), standard };
        let given: Vec<(Option<Key>, GivenType)> = kinds
            .beside
            .iter()
            .filter_map(|(place, one)| {
                let given = one.says.as_ref().ok()?.gives.clone()?;
                Some((place_of_views(place), given))
            })
            .collect();
        kinds.folders = given
            .into_iter()
            .map(|(place, given)| (place, Gives::read(&given, |to| kinds.meant(to))))
            .collect();
        Ok(kinds)
    }

    /// Those that count for a value of a page that a person sees in this place.
    pub(crate) fn for_change(caller: &Caller, page: &Key, place: Option<&Key>) -> Result<Self, Refused> {
        // What stands beside a place itself counts for a page below it.
        let below = place.and_then(|place| Key::parse(&format!("{place}/x")).ok());
        Self::of(caller, known(caller)?, [page].into_iter().chain(&below))
    }

    /// Those that count for one page, whether it is there or not. It also knows every kind and every page.
    pub(crate) fn above(caller: &Caller, page: &Key) -> Result<Self, Refused> {
        Self::of(caller, known(caller)?, [page])
    }

    fn meant(&self, to: &Pointer) -> Means {
        let by_id = |id: &FactId| {
            let find = |pages: &BTreeMap<Key, Line>| {
                types(pages)
                    .find(|key| pages[*key].id == *id)
                    .map(|key| Type { at: key.clone(), id: Some(id.clone()) })
            };
            let here = find(&self.known.pages).map(Means::Type);
            here.or_else(|| find(&self.known.trash).map(Means::Trashed)).unwrap_or(Means::Nobody)
        };
        Means::of(to, &by_id, &|key| self.means(key))
    }

    /// What the address of a kind means: the one there, or the one that left it.
    fn means(&self, key: &Key) -> Means {
        let there = |pages: &BTreeMap<Key, Line>| {
            let one = pages.get_key_value(key).filter(|_| is_type(key));
            one.map(|(key, line)| Type { at: key.clone(), id: Some(line.id.clone()) })
        };
        if is_standard(key) {
            let id = self.known.pages.get(key).map(|line| line.id.clone());
            return Means::Type(Type { at: key.clone(), id });
        }
        let here = there(&self.known.pages).map(Means::Type);
        let here = here.or_else(|| there(&self.known.trash).map(Means::Trashed));
        here.unwrap_or_else(|| {
            let left = |pages: &BTreeMap<Key, Line>| {
                let mut all = types(pages).map(|now| (now, &pages[now]));
                let found = all.find(|(_, line)| line.left.iter().any(|(left, _)| left == key));
                found.map(|(now, line)| Type { at: now.clone(), id: Some(line.id.clone()) })
            };
            let here = left(&self.known.pages).map(Means::Type);
            here.or_else(|| left(&self.known.trash).map(Means::Trashed)).unwrap_or(Means::Nobody)
        })
    }

    /// The kind of a page with these fields.
    pub(crate) fn kind(&self, page: &Key, own: &[Field]) -> Option<Has> {
        if let Some(at) = kind_by_place(page) {
            let id = self.known.pages.get(&at).map(|line| line.id.clone());
            return Some(Has { kind: Type { at, id }, own: false });
        }
        let word = own.iter().find(|field| field.name == TYPE_WORD).map(|field| &field.held);
        let means = |key: &Key| self.means(key);
        let ground = Ground { folders: Cow::Borrowed(&self.folders), gates: BTreeSet::new(), means: &means };
        match type_of(page, word, &ground) {
            TypeOf::Is(kind, by) => Some(Has { kind, own: by == SaidBy::Page }),
            _ => None,
        }
    }

    /// The kind that a page means by this word in its text, or the one at this address.
    pub(crate) fn named(&self, word: &str) -> Result<Key, Refused> {
        let is_whole = word.starts_with(TYPES);
        let at = type_at(word.strip_prefix(TYPES).unwrap_or(word));
        if let Some(Means::Type(kind)) = at.map(|at| self.means(&at)) {
            return Ok(kind.at);
        }
        let all = self.standard.iter().map(|one| &one.key).chain(types(&self.known.pages));
        let known = all.filter_map(|key| if is_whole { Some(key.as_str()) } else { type_name(key) });
        let help = "choose one of those on the page Kinds";
        Err(unknown(StatusCode::NOT_FOUND, "kind", word, known, help))
    }

    /// The pages of this kind that whoever asks may see, wherever they stand.
    pub(crate) fn pages(&self, kind: &Key) -> BTreeSet<Key> {
        self.each().filter(|(_, _, of)| of.at == *kind).map(|(key, _, _)| key.clone()).collect()
    }

    /// Each page that has a kind, with it.
    fn each(&self) -> impl Iterator<Item = (&Key, &Line, Type)> {
        // Thousands of pages name the same few kinds.
        let known: RefCell<BTreeMap<Key, Means>> = RefCell::default();
        let means = |key: &Key| {
            if let Some(means) = known.borrow().get(key) {
                return means.clone();
            }
            let means = self.means(key);
            known.borrow_mut().insert(key.clone(), means.clone());
            means
        };
        let seen = self.known.pages.iter().filter(|(_, line)| line.whole.is_none());
        let ground = Ground { folders: Cow::Borrowed(&self.folders), gates: BTreeSet::new(), means: &means };
        let of = seen.filter_map(|(key, line)| {
            if let Some(at) = kind_by_place(key) {
                return Some((key, line, Type { at, id: None }));
            }
            let word = line.fields.iter().find(|field| field.name == TYPE_WORD).map(|field| &field.held);
            Some((key, line, type_of(key, word, &ground).is()?.clone()))
        });
        of.collect::<Vec<_>>().into_iter()
    }

    /// What stands beside a place.
    pub(crate) fn collection(&self, place: Option<&Key>) -> Option<&Collection> {
        self.beside.get(&views_of(place))?.says.as_ref().ok()
    }

    /// What each page of a kind has.
    pub(crate) fn properties(&self, kind: &Key) -> Vec<Property> {
        let stored = self.collection(Some(kind)).map(|one| &one.properties[..]).unwrap_or_default();
        self.standard_at(kind).map_or_else(|| stored.to_vec(), |one| with_standard(one, stored))
    }

    fn standard_at(&self, kind: &Key) -> Option<&Standard> {
        self.standard.iter().find(|one| one.key == *kind)
    }

    /// Whether Factkeep itself needs this thing of a kind.
    pub(crate) fn is_locked(&self, kind: &Key, id: &str) -> bool {
        self.standard_at(kind).is_some_and(|one| one.locked.contains(&id))
    }

    /// The properties that count for a page: those of its kind, and those of the nearest place that describes some.
    pub(crate) fn of_page(&self, page: &Key, kind: Option<&Key>) -> Vec<Property> {
        let places = above(page);
        let mut folder = places.iter().filter_map(|place| Some(&self.collection(place.as_ref())?.properties));
        let folder = folder.find(|all| !all.is_empty()).map(|all| &all[..]).unwrap_or_default();
        kind.map_or_else(|| folder.to_vec(), |kind| properties_of_page(&self.properties(kind), folder))
    }

    /// The properties of a kind, given what is stored beside it. Of any other place, these are all.
    pub(crate) fn of_kind(&self, kind: Option<&Key>, stored: &[Property]) -> Vec<Property> {
        let standard = kind.and_then(|kind| self.standard_at(kind));
        standard.map_or_else(|| stored.to_vec(), |one| with_standard(one, stored))
    }

    /// The columns of a place: for a kind its own, and for a folder that gives one both.
    pub(crate) fn of_place(&self, place: Option<&Key>, stored: &[Property]) -> Vec<Property> {
        if let Some(kind) = place.filter(|place| is_type(place)) {
            return self.of_kind(Some(kind), stored);
        }
        match self.folders.get(&place.cloned()) {
            Some(Gives::Type(kind)) => properties_of_folder(&self.properties(&kind.at), stored),
            _ => stored.to_vec(),
        }
    }

    /// Gives each worked-out thing of a kind its type and its unit, and names in formulas and checks their ids. Else it says
    /// what cannot be. Whatever writes to the store asks the same again, so this is for a try, and to spare people the ids.
    pub(crate) fn settle(
        &self,
        kind: &Key,
        before: &Collection,
        now: &mut Collection,
    ) -> Result<(), Refused> {
        let there = types(&self.known.pages).chain(self.standard.iter().map(|one| &one.key));
        let others: BTreeSet<&Key> = there.filter(|key| *key != kind).collect();
        let checks =
            |kind: &Key| self.collection(Some(kind)).map(|one| &one.kind.checks[..]).unwrap_or_default();
        let others: Vec<(&Key, String, Vec<Property>)> =
            others.into_iter().map(|key| (key, self.name(key), self.at_now(self.properties(key)))).collect();
        let others: Vec<KindOf<'_>> = others
            .iter()
            .map(|(key, called, properties)| KindOf { key, called, properties, checks: checks(key) })
            .collect();
        let (was, is, name) =
            (self.at_now(before.properties.clone()), self.at_now(now.properties.clone()), self.name(kind));
        let was = KindOf { key: kind, called: &name, properties: &was, checks: &before.kind.checks };
        let is = KindOf { key: kind, called: &name, properties: &is, checks: &now.kind.checks };
        let Some(settled) = settled_anew(was, is, &others).map_err(Refused::invalid)? else { return Ok(()) };
        // The addresses of other kinds stay as they were written.
        for (property, one) in now.properties.iter_mut().zip(settled.properties) {
            (property.kind, property.unit, property.formula) = (one.kind, one.unit, one.formula);
        }
        now.kind.checks = settled.checks;
        Ok(())
    }

    /// These properties with the addresses of now, for the kinds that they name.
    fn at_now(&self, mut properties: Vec<Property>) -> Vec<Property> {
        for property in &mut properties {
            let from = property.from.as_mut().map(|from| &mut from.kind);
            for to in property.to.iter_mut().chain(from) {
                if let Means::Type(of) = self.meant(to) {
                    to.key = of.at;
                }
            }
        }
        properties
    }

    /// The worked-out values of each page of a kind, by the ids of its properties.
    ///
    /// **They are for this reader alone.** All that these kinds know is what the reader may see, so nothing else counts
    /// in a sum, also two sums below. Nothing of it is kept for the next question. Ask only [`Self::all`].
    pub(crate) fn worked(&self, kind: &Key) -> WorkedByPage {
        let there: BTreeSet<&Key> =
            types(&self.known.pages).chain(self.standard.iter().map(|one| &one.key)).collect();
        let kinds: Vec<(&Key, Vec<Property>)> =
            there.into_iter().map(|key| (key, self.at_now(self.properties(key)))).collect();
        let kinds: Vec<KindOf<'_>> = kinds
            .iter()
            .map(|(key, properties)| KindOf { key, called: "", properties, checks: &[] })
            .collect();
        let pages: Vec<(&Key, &Line, Type)> = self.each().collect();
        let pages: Vec<KindPage<'_>> = pages
            .iter()
            .map(|(key, line, of)| KindPage { key, kind: &of.at, fields: &line.fields })
            .collect();
        // To read a link costs more than to follow it, and many pages have the same.
        let read: RefCell<BTreeMap<String, Option<Link>>> = RefCell::default();
        let leads = |page: &Key, word: &str| {
            if !read.borrow().contains_key(word) {
                read.borrow_mut().insert(word.to_owned(), links(word).pop_first().map(|(_, link)| link));
            }
            Some(self.led(page, read.borrow().get(word)?.as_ref()?)?.0.clone())
        };
        worked_values(kind, &kinds, &pages, &leads)
    }

    /// What people call one page of a kind.
    pub(crate) fn name(&self, kind: &Key) -> String {
        let page = self.known.pages.get(kind).map(|line| line.title.clone());
        let page = page.or_else(|| self.standard_at(kind).map(|one| one.name.to_owned()));
        page.unwrap_or_else(|| last_word(kind).to_owned())
    }

    fn look(&self, kind: &Key) -> Face {
        let own = self.known.pages.get(kind).map(|line| face(&line.fields, &|_| false)).unwrap_or_default();
        match self.standard_at(kind) {
            Some(one) if own.icon.is_none() => {
                Face { icon: Some(one.icon.into()), color: Some(one.color), ..own }
            }
            _ => own,
        }
    }

    pub(crate) fn told(&self, has: &Has) -> KindOfPage {
        let key = has.kind.at.clone();
        KindOfPage { name: self.name(&key), icon: self.look(&key).icon, own: has.own, key }
    }

    /// Why a value does not fit, in a sentence.
    pub(crate) fn unfit(&self, page: &Key, property: &Property, held: &FieldValue) -> Option<String> {
        let apart = |property: &Property, word: &str| {
            let Means::Type(wanted) = self.meant(property.to.as_ref()?) else { return None };
            let (_, link) = links(word).pop_first()?;
            let (key, line) = self.led(page, &link)?;
            let led = Led {
                field: String::new(),
                page: key.clone(),
                is: self.kind(key, &line.fields).map(|has| has.kind),
                wanted: Some(wanted.clone()),
            };
            led.is_apart().then(|| self.name(&wanted.at))
        };
        unfit(property, held, &apart)
    }

    /// The page that a link on this page leads to.
    fn led(&self, from: &Key, link: &Link) -> Option<(&Key, &Line)> {
        let froms = self.known.pages.get(from).map(|line| line.froms()).unwrap_or_default();
        match self.known.leads(link, &froms) {
            Leads::To(to) => self.known.pages.get_key_value(to),
            _ => None,
        }
    }

    /// A thing of a kind, as people see it.
    fn thing(&self, one: &Property, all: &[Property], unfit: usize) -> KindProperty {
        KindProperty {
            id: one.id.clone(),
            name: one.called().to_owned(),
            field: one.field.clone(),
            kind: one.kind.unwrap_or(FieldKind::Words),
            choices: one.choices.iter().filter(|one| !one.removed).cloned().collect(),
            min: one.min.clone(),
            max: one.max.clone(),
            to: self.leads_to(one),
            unit: one.unit.clone(),
            formula: one.formula.clone(),
            from: one.from.as_ref().and_then(|from| self.added_from(from)),
            says: self.comes_from(one, all),
            needed: one.needed,
            locked: false,
            unfit,
        }
    }

    /// From which pages a value is added up, with the kind where it stands now. Nothing if the reader may not see it.
    fn added_from(&self, from: &FromPages) -> Option<FromPages> {
        let Means::Type(kind) = self.meant(&from.kind) else { return None };
        if self.line(&kind.at).is_none() && self.standard_at(&kind.at).is_none() {
            return None;
        }
        Some(FromPages { kind: Pointer { key: kind.at, ..from.kind.clone() }, ..from.clone() })
    }

    /// Where the values of a property come from, in words. `all` is what its kind has.
    fn comes_from(&self, one: &Property, all: &[Property]) -> Option<String> {
        if let Some(formula) = &one.formula {
            return Some(formula_in_words(formula, all));
        }
        let Some(from) = self.added_from(one.from.as_ref()?) else {
            return Some("added up from pages of a kind that you may not see, or that is gone".into());
        };
        Some(added_in_words(&from, &self.name(&from.kind.key), &self.properties(&from.kind.key)))
    }

    /// The same on a page. It can come from the kind or from a folder.
    pub(crate) fn thing_of_page(&self, kind: Option<&Key>, one: &Property) -> KindProperty {
        let locked = kind.is_some_and(|kind| self.is_locked(kind, &one.id));
        let all = kind.map(|kind| self.properties(kind)).unwrap_or_default();
        KindProperty { locked, ..self.thing(one, &all, 0) }
    }

    /// The kind that a property leads to, where it stands now.
    pub(crate) fn leads_to(&self, one: &Property) -> Option<Key> {
        match self.meant(one.to.as_ref()?) {
            Means::Type(kind) => Some(kind.at),
            Means::Trashed(_) | Means::Nobody => None,
        }
    }
}

/// The kinds among these pages.
fn types(pages: &BTreeMap<Key, Line>) -> impl Iterator<Item = &Key> {
    let from = pages.keys().skip_while(|key| key.as_str() < TYPES);
    from.take_while(|key| key.as_str().starts_with(TYPES)).filter(|key| is_type(key))
}

/// The places above this one, the nearest first, and the whole space.
fn above(page: &Key) -> Vec<Option<Key>> {
    let name = page.as_str();
    let places = name.rmatch_indices('/').filter_map(|(at, _)| Key::parse(&name[..at]).ok());
    places.map(Some).chain([None]).collect()
}

fn last_word(key: &Key) -> &str {
    key.as_str().rsplit('/').next().unwrap_or_default()
}

/// What a kind makes of one page: its kind, and who leads to it.
pub(crate) struct OfPage {
    pub(crate) kinds: Kinds,
    pub(crate) kind: Option<Has>,
    pub(crate) led_here: Vec<LedHere>,
    /// What is worked out for the page and for this reader, by the ids of its properties.
    pub(crate) worked: BTreeMap<String, Worked>,
}

/// The pages of one kind that lead somewhere by one property.
#[derive(Default)]
struct Leading {
    /// What people call the property.
    property: String,
    pages: Vec<LeadingPage>,
    total: usize,
}

/// The properties that count for one page with these fields. While the lists are being prepared, only those of its place.
pub(crate) fn that_count(caller: &Caller, page: &Key, own: &[Field]) -> Result<Vec<Property>, Refused> {
    let Some(known) = soon_known(caller) else { return crate::properties::above(caller, page) };
    let kinds = Kinds::of(caller, known, [page])?;
    let kind = kinds.kind(page, own).map(|has| has.kind.at);
    Ok(kinds.of_page(page, kind.as_ref()))
}

/// Nothing, as long as nobody can say it, because the lists are being prepared. The page opens all the same.
pub(crate) fn of_page(caller: &Caller, page: &Key, own: &[Field]) -> Result<Option<OfPage>, Refused> {
    let Some(known) = soon_known(caller) else { return Ok(None) };
    let known = known.seen(|key| caller.may_see(key));
    let leading = leading(&known, page);
    let kinds = Kinds::of(caller, known.clone(), leading.iter().map(|(key, _)| key).chain([page]))?;
    let kind = kinds.kind(page, own);
    let is_worked = |one: &Property| !one.removed && one.is_worked_out();
    let worked = match &kind {
        Some(has) if kinds.properties(&has.kind.at).iter().any(is_worked) => {
            let all = Kinds::of(caller, known.clone(), known.pages.keys())?;
            all.worked(&has.kind.at).remove(page).unwrap_or_default()
        }
        _ => BTreeMap::new(),
    };
    let mut all: BTreeMap<(String, Key, String), Leading> = BTreeMap::new();
    for (key, words) in leading {
        let Some((key, line)) = kinds.known.pages.get_key_value(&key) else { continue };
        let Some(of) = kinds.kind(key, &line.fields).map(|has| has.kind) else { continue };
        for one in kinds.properties(&of.at) {
            let is_apart = || match one.to.as_ref().map(|to| kinds.meant(to)) {
                Some(Means::Type(wanted)) => {
                    let is = kind.as_ref().map(|has| has.kind.clone());
                    Led { field: String::new(), page: page.clone(), is, wanted: Some(wanted) }.is_apart()
                }
                _ => false,
            };
            if one.removed || !words.iter().any(|word| one.has(word)) || is_apart() {
                continue;
            }
            let name = kinds.name(&of.at);
            let of = all.entry((name, of.at.clone(), one.id.clone())).or_default();
            one.called().clone_into(&mut of.property);
            of.total += 1;
            if of.pages.len() < MOST_LED {
                let icon = face(&line.fields, &|_| false).icon;
                of.pages.push(LeadingPage { key: key.clone(), title: line.title.clone(), icon });
            }
        }
    }
    let led_here = all.into_iter().map(|((name, kind, _), Leading { property, pages, total })| LedHere {
        kind,
        name: many(&name),
        property,
        pages,
        total,
    });
    let led_here = led_here.collect();
    Ok(Some(OfPage { kinds, kind, led_here, worked }))
}

/// The worked-out values of each page, by the ids of the properties.
type WorkedByPage = BTreeMap<Key, BTreeMap<String, Worked>>;

/// The fields of these pages with what is worked out for this reader in place of what they say of it themselves. Only pages
/// of a kind with such a property are there. Where nobody can work a value out, the reason stands there.
pub(crate) fn with_worked<'a>(
    caller: &Caller,
    known: &Arc<Known>,
    pages: impl Iterator<Item = &'a Key>,
) -> Result<BTreeMap<Key, Vec<Field>>, Refused> {
    let is_worked = |one: &&Property| !one.removed && one.is_worked_out();
    // Most spaces have none, and this looks only at the kinds.
    let kinds = Kinds::of(caller, known.clone(), [])?;
    if !types(&kinds.known.pages).any(|kind| kinds.properties(kind).iter().any(|one| is_worked(&one))) {
        return Ok(BTreeMap::new());
    }
    let kinds = Kinds::of(caller, known.clone(), known.pages.keys())?;
    let mut worked: BTreeMap<Key, (Vec<Property>, WorkedByPage)> = BTreeMap::new();
    let mut all = BTreeMap::new();
    for page in pages {
        let Some(line) = kinds.known.pages.get(page) else { continue };
        let Some(kind) = kinds.kind(page, &line.fields).map(|has| has.kind.at) else { continue };
        let (properties, values) = worked.entry(kind.clone()).or_insert_with(|| {
            let has: Vec<Property> =
                kinds.properties(&kind).into_iter().filter(|one| is_worked(&one)).collect();
            let values = if has.is_empty() { BTreeMap::new() } else { kinds.worked(&kind) };
            (has, values)
        });
        let Some(values) = values.get(page) else { continue };
        let is_own = |field: &&Field| !properties.iter().any(|one| one.has(&field.name));
        let mut fields: Vec<Field> = line.fields.iter().filter(is_own).cloned().collect();
        fields.extend(properties.iter().filter_map(|one| {
            Some(Field { name: one.field.clone(), held: values.get(&one.id)?.as_written()? })
        }));
        all.insert(page.clone(), fields);
    }
    Ok(all)
}

/// The pages that name this one in a field, and in which ones. `known` is what whoever asks may see.
pub(crate) fn leading(known: &Known, page: &Key) -> Vec<(Key, Vec<String>)> {
    let leads = |line: &Line, held: &FieldValue| {
        let words = match held {
            FieldValue::One(word) => std::slice::from_ref(word),
            FieldValue::Many(words) => words,
            FieldValue::Nothing | FieldValue::AsIs(_) => &[],
        };
        words
            .iter()
            .filter(|word| word.contains("[["))
            .any(|word| links(word).values().any(|link| known.leads(link, &line.froms()) == Leads::To(page)))
    };
    let mut found = Vec::new();
    for (key, line) in known.naming(page).into_iter().filter(|(key, _)| *key != page) {
        let words = line.fields.iter().filter(|field| leads(line, &field.held));
        let words: Vec<String> = words.map(|field| field.name.clone()).collect();
        if !words.is_empty() {
            found.push((key.clone(), words));
        }
    }
    found
}

/// A check with how it stands, given those that hold the pages of its kind.
fn shown_check(check: &KindCheck, has: &[Property], approved: &[ApprovedCheck]) -> KindCheckShown {
    let approved = approved.iter().find(|one| one.check().id == check.id);
    let mut shown = KindCheckShown {
        says: formula_in_words(&check.holds, has),
        stands: DoesStand::Waits,
        meanwhile: None,
        rests: None,
        check: check.clone(),
    };
    match approved {
        Some(ApprovedCheck::Holds(held)) if held.is_newest => shown.stands = DoesStand::Counts,
        Some(ApprovedCheck::Holds(held)) => {
            let says = formula_in_words(&held.check.holds, &held.properties);
            shown.meanwhile = Some(CheckMeanwhile { words: held.check.words.clone(), says });
        }
        Some(ApprovedCheck::Rests { check, misses }) => {
            shown.rests = Some(CheckRests { words: check.words.clone(), misses: misses.clone() });
        }
        None => {}
    }
    shown
}

/// What people call several pages of a kind. It knows English only, and leaves every other name as it is.
fn many(name: &str) -> String {
    let mut ends = name.chars().rev();
    let (last, before) = (ends.next().unwrap_or(' '), ends.next().unwrap_or(' '));
    if !name.is_ascii() || !last.is_ascii_lowercase() {
        return name.to_owned();
    }
    match (before, last) {
        (before, 'y') if !"aeiou".contains(before) => format!("{}ies", &name[..name.len() - 1]),
        (_, 's' | 'x') | ('c' | 's', 'h') => format!("{name}es"),
        _ => format!("{name}s"),
    }
}

/// All kinds of a space, for the map, the list and the page of each.
pub(crate) fn list(caller: &Caller) -> Result<KindList, Refused> {
    let kinds = Kinds::all(caller)?;
    let sets = ready_sets().into_iter().map(|set| KindSet {
        name: set.name.into(),
        icon: set.icon.into(),
        kinds: set.kinds.iter().map(|one| one.name.to_owned()).collect(),
    });
    Ok(KindList {
        kinds: kinds.shown(caller, None)?,
        sets: sets.collect(),
        writes: caller.who.role >= Role::Work,
    })
}

/// One kind, as the list has it.
pub(crate) fn one(caller: &Caller, kind: &Key) -> Result<KindShown, Refused> {
    let found = Kinds::all(caller)?.shown(caller, Some(kind))?.pop();
    found.ok_or_else(|| no_kind(kind))
}

pub(crate) fn no_kind(kind: &Key) -> Refused {
    Refused::not_found(format!("there is no kind `{kind}`: choose one of those on the page Kinds"))
}

impl Kinds {
    /// The kinds, or this one.
    fn shown(&self, caller: &Caller, only: Option<&Key>) -> Result<Vec<KindShown>, Refused> {
        let is_asked = |key: &&Key| only.is_none_or(|only| only == *key);
        let mut own: Vec<&Key> =
            types(&self.known.pages).filter(|key| self.standard_at(key).is_none()).filter(is_asked).collect();
        own.sort_by_key(|key| (self.name(key).to_lowercase(), (*key).clone()));
        let keys: Vec<&Key> = self.standard.iter().map(|one| &one.key).filter(is_asked).chain(own).collect();
        let mut pages: BTreeMap<Key, Vec<(&Key, &Line)>> = BTreeMap::new();
        for (key, line, of) in self.each() {
            pages.entry(of.at).or_default().push((key, line));
        }
        let made: Vec<Key> =
            keys.iter().filter(|key| self.standard_at(key).is_none()).copied().cloned().collect();
        let made: BTreeMap<Key, Author> = made
            .iter()
            .cloned()
            .zip(caller.store().read_history(&made, At::Latest)?)
            .filter_map(|(key, versions)| Some((key, versions.first()?.by.clone())))
            .collect();
        let ruled = |key: &&&Key| {
            let does = self.collection(Some(key)).map(|one| &one.kind.does[..]).unwrap_or_default();
            !does.is_empty()
        };
        let ruled: Vec<Key> = keys.iter().filter(ruled).copied().cloned().collect();
        let mut stands = self.stands(caller, &ruled)?;
        let has_checks =
            |key: &&&Key| self.collection(Some(key)).is_some_and(|one| !one.kind.checks.is_empty());
        let checked: Vec<Key> = keys.iter().filter(has_checks).copied().cloned().collect();
        let held = block_on(caller.workspace.team.checks_now(&checked))?;
        let shown = |key: &Key| {
            let pages = pages.get(key).map(|all| &all[..]).unwrap_or_default();
            let properties = self.properties(key);
            let has = properties.iter().filter(|one| !one.removed).map(|one| {
                let is_unfit = |(page, line): &&(&Key, &Line)| {
                    let mut fields = line.fields.iter().filter(|field| one.has(&field.name));
                    fields.any(|field| self.unfit(page, one, &field.held).is_some())
                };
                KindProperty {
                    locked: self.is_locked(key, &one.id),
                    ..self.thing(one, &properties, pages.iter().filter(is_unfit).count())
                }
            });
            let has: Vec<KindProperty> = has.collect();
            let beside = self.beside.get(&views_of(Some(key)));
            let said = self.collection(Some(key)).map(|one| one.kind.clone()).unwrap_or_default();
            let look = self.look(key);
            let places =
                self.folders.iter().filter(|(_, gives)| matches!(gives, Gives::Type(one) if one.at == *key));
            KindShown {
                version: self.known.pages.get(key).map(|line| line.version),
                saw: beside.map(|one| one.version),
                name: self.name(key),
                icon: look.icon,
                color: look.color,
                from: match (self.standard_at(key), &said.set) {
                    (Some(_), _) => KindFrom::Factkeep,
                    (None, Some(set)) => KindFrom::Set(set.clone()),
                    (None, None) => KindFrom::Made(made.get(key).cloned().unwrap_or_default()),
                },
                has,
                checks: said
                    .checks
                    .iter()
                    .map(|check| shown_check(check, &properties, held.get(key).map_or(&[], |all| &all[..])))
                    .collect(),
                does: self.does(key, &said.does, &stands.remove(key).unwrap_or_default()),
                works: said
                    .works
                    .iter()
                    .filter(|one| caller.may_see(one))
                    .map(|one| self.works(one))
                    .collect(),
                pages: pages.len(),
                places: places
                    .filter_map(|(place, _)| place.clone())
                    .filter(|place| caller.may_see(place))
                    .collect(),
                begins: beginning_of(key).unwrap_or_else(|| key.clone()),
                at: said.at,
                problem: beside.and_then(|one| one.says.as_ref().err().cloned()),
                key: key.clone(),
            }
        };
        Ok(keys.into_iter().map(shown).collect())
    }

    /// How the sentences of these kinds stand.
    fn stands(&self, caller: &Caller, kinds: &[Key]) -> Result<BTreeMap<Key, Stand>, Refused> {
        let team = &caller.workspace.team;
        let mut approved = block_on(team.approved_rules(kinds))?;
        let mut all = BTreeMap::new();
        for kind in kinds {
            // Nobody can ask under a page that is not written yet.
            let asked = match self.line(kind) {
                Some(_) => block_on(team.under(&caller.who, &UnderAsk { page: kind.clone() }))?.questions,
                None => Vec::new(),
            };
            let is_open = |one: &UnderPage| one.answer.is_none() && one.stage != Stage::Dropped;
            let asked = asked.into_iter().filter(is_open).map(|one| one.text).collect();
            let mut approved = approved.remove(kind).unwrap_or_default();
            approved.values_mut().for_each(|task| {
                task.take_if(|key| !caller.may_see(key));
            });
            all.insert(kind.clone(), Stand { approved, asked });
        }
        Ok(all)
    }

    fn does(&self, kind: &Key, own: &[Sentence], stand: &Stand) -> Vec<KindDoes> {
        let fixed =
            self.standard_at(kind).map(|one| &one.does[..]).unwrap_or_default().iter().map(|one| KindDoes {
                sentence: Sentence { id: one.id.into(), words: one.words.into(), on: true, rule: None },
                stands: DoesStand::Counts,
                rule_says: None,
                locked: true,
                makes_task: false,
                last_task: None,
            });
        let has = self.properties(kind);
        let called = |key: &Key| {
            let title = self.known.pages.get(key).map(|line| line.title.clone());
            title.unwrap_or_else(|| name_in_words(key))
        };
        let own = own.iter().map(|one| KindDoes {
            stands: match &one.rule {
                Some(_) if stand.approved.contains_key(&one.id) => DoesStand::Counts,
                Some(_) => DoesStand::Waits,
                None if stand.asked.iter().any(|text| text.contains(&one.words)) => DoesStand::Asked,
                None => DoesStand::Note,
            },
            makes_task: matches!(one.rule, Some(KindRule { then: Then::Task { .. }, .. })),
            sentence: one.clone(),
            rule_says: one.rule.as_ref().map(|rule| kind_rule_in_words(rule, &has, called)),
            locked: false,
            last_task: stand.approved.get(&one.id).cloned().flatten(),
        });
        fixed.chain(own).collect()
    }

    fn works(&self, key: &Key) -> KindWorks {
        let title = self.known.pages.get(key).map(|line| line.title.clone());
        let title = title.unwrap_or_else(|| last_word(key).to_owned());
        KindWorks { key: key.clone(), title, mandate: Mandate::is_place(key) }
    }

    /// Whether something stands or stood at this address, so that a new kind does not take it.
    pub(crate) fn is_taken(&self, key: &Key) -> bool {
        self.known.pages.contains_key(key)
            || self.known.trash.contains_key(key)
            || self.means(key) != Means::Nobody
    }

    pub(crate) fn line(&self, key: &Key) -> Option<&Line> {
        self.known.pages.get(key)
    }

    /// The kind that a place gives to its pages.
    pub(crate) fn given(&self, place: Option<&Key>) -> Option<&Key> {
        match self.folders.get(&place.cloned())? {
            Gives::Type(kind) => Some(&kind.at),
            Gives::Trashed(_) | Gives::Nothing => None,
        }
    }

    /// Whether a place gives this kind to its pages.
    pub(crate) fn gives(&self, kind: &Key) -> bool {
        self.folders.values().any(|gives| matches!(gives, Gives::Type(one) if one.at == *kind))
    }

    /// The version of what stands beside a place.
    pub(crate) fn beside(&self, place: &Key) -> Option<Version> {
        self.beside.get(&views_of(Some(place))).map(|one| one.version)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn several_pages_of_a_kind_have_a_name() {
        for (one, all) in [
            ("Variety", "Varieties"),
            ("Day", "Days"),
            ("Branch", "Branches"),
            ("Box", "Boxes"),
            ("Client", "Clients"),
            ("Nhà cung cấp", "Nhà cung cấp"),
            ("", ""),
        ] {
            assert_eq!(many(one), all);
        }
    }
}
