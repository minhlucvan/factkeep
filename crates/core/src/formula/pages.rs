//! The worked-out values of the pages of a kind: formulas on each page, and sums over the pages that lead to it.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use factkeep_contract::{AddUp, Condition, FieldKind, FromPages, Key, Property};

use super::{Formula, Got, KindOf, Lack, LeftOut, Worked, added, written};
use crate::collections::{PageRow, Seen, is_in, words};
use crate::fields::{Field, FieldValue, Said, said_of};

/// A page of a kind.
#[derive(Clone, Copy, Debug)]
pub struct KindPage<'a> {
    /// Where it stands.
    pub key: &'a Key,
    /// Where its kind stands.
    pub kind: &'a Key,
    /// What stands in it.
    pub fields: &'a [Field],
}

/// Where a value of this page leads: to a page that the reader may read, or to nothing.
pub type LeadsTo<'a> = &'a dyn Fn(&Key, &str) -> Option<Key>;

/// The worked-out values of each page of this kind, by the ids of its properties.
///
/// **Give only kinds and pages that the reader may read, and never give the answer to another reader.** This function
/// knows nothing of rights. A page that is not given changes nothing in the answer: no value, no count, no reason. That
/// holds for each step of a sum of sums, because all of them are worked out here, from the same pages.
///
/// Give the kinds with the addresses of now, and with what comes with Factkeep.
#[must_use]
pub fn worked_values(
    kind: &Key,
    kinds: &[KindOf<'_>],
    pages: &[KindPage<'_>],
    leads: LeadsTo<'_>,
) -> BTreeMap<Key, BTreeMap<String, Worked>> {
    let mut of_kind: BTreeMap<&Key, Vec<KindPage<'_>>> = BTreeMap::new();
    for page in pages {
        of_kind.entry(page.kind).or_default().push(*page);
    }
    let kinds: BTreeMap<&Key, &[Property]> = kinds.iter().map(|one| (one.key, one.properties)).collect();
    let mut all = Reckoning { kinds, pages: of_kind, leads, done: BTreeMap::new(), open: BTreeSet::new() };
    let there = all.pages(kind);
    let mut found: BTreeMap<Key, BTreeMap<String, Worked>> =
        there.iter().map(|page| (page.key.clone(), BTreeMap::new())).collect();
    for property in all.properties(kind).iter().filter(|one| !one.removed && one.is_worked_out()) {
        let values = all.values(kind, property);
        for (page, value) in there.iter().zip(values.iter()) {
            found.entry(page.key.clone()).or_default().insert(property.id.clone(), value.clone());
        }
    }
    found
}

/// All that the reader may read, and what is worked out so far: one value for each page of a kind, in their order.
struct Reckoning<'a> {
    kinds: BTreeMap<&'a Key, &'a [Property]>,
    pages: BTreeMap<&'a Key, Vec<KindPage<'a>>>,
    leads: LeadsTo<'a>,
    done: BTreeMap<(Key, String), Rc<Vec<Worked>>>,
    open: BTreeSet<(Key, String)>,
}

impl<'a> Reckoning<'a> {
    fn pages(&self, kind: &Key) -> Vec<KindPage<'a>> {
        self.pages.get(kind).cloned().unwrap_or_default()
    }

    fn properties(&self, kind: &Key) -> &'a [Property] {
        self.kinds.get(kind).copied().unwrap_or_default()
    }

    /// The values of one property, written by hand or worked out.
    fn values(&mut self, kind: &Key, property: &Property) -> Rc<Vec<Worked>> {
        let at = (kind.clone(), property.id.clone());
        if let Some(done) = self.done.get(&at) {
            return done.clone();
        }
        let pages = self.pages(kind);
        if !self.open.insert(at.clone()) {
            // Two people can each change one kind at the same moment, and no write shows such a circle.
            let circle = Worked::lacks(Lack::Circle(property.called().to_owned()));
            return Rc::new(vec![circle; pages.len()]);
        }
        let values = match (&property.formula, &property.from) {
            _ if property.removed => pages.iter().map(|page| written(property, page.fields)).collect(),
            (Some(formula), _) => self.by_formula(kind, property, formula, &pages),
            (None, Some(from)) => self.from_others(property, from, &pages),
            (None, None) => pages.iter().map(|page| written(property, page.fields)).collect(),
        };
        self.open.remove(&at);
        let values = Rc::new(values);
        self.done.insert(at, values.clone());
        values
    }

    fn by_formula(
        &mut self,
        kind: &Key,
        property: &Property,
        formula: &str,
        pages: &[KindPage<'_>],
    ) -> Vec<Worked> {
        let properties = self.properties(kind);
        let Ok(formula) = Formula::read(formula, properties) else { return unread(property, pages.len()) };
        let worked = formula.uses().into_iter().filter_map(|id| {
            let used = properties.iter().find(|one| one.id == *id && !one.removed && one.is_worked_out())?;
            Some((used.id.clone(), self.values(kind, used)))
        });
        let worked: Vec<(String, Rc<Vec<Worked>>)> = worked.collect();
        let of_page = |(at, page): (usize, &KindPage<'_>)| {
            let worked = worked.iter().map(|(id, all)| (id.clone(), all[at].clone())).collect();
            formula.work_out(properties, page.fields, &worked)
        };
        pages.iter().enumerate().map(of_page).collect()
    }

    fn from_others(&mut self, property: &Property, from: &FromPages, pages: &[KindPage<'_>]) -> Vec<Worked> {
        let of = &from.kind.key;
        let has = self.properties(of);
        let find = |id: &str| has.iter().find(|one| one.id == id && !one.removed);
        let field = from.field.as_deref().and_then(find);
        // A kind that is hidden and one that is gone are the same to this reader.
        let Some(through) = find(&from.through).filter(|_| field.is_some() || from.how == AddUp::Count)
        else {
            return unread(property, pages.len());
        };
        let values = field.map(|field| self.values(of, field));
        let judged = self.judged(of, has, from.only.as_ref());
        let mut rows: BTreeMap<Key, Vec<Worked>> = BTreeMap::new();
        let mut unclear: BTreeMap<Key, BTreeMap<String, usize>> = BTreeMap::new();
        for (at, (page, is_in)) in self.pages(of).iter().zip(judged).enumerate() {
            let to: BTreeSet<Key> = match said_of(through, page.fields) {
                Said::Held(held) => {
                    words(held).iter().filter_map(|word| (self.leads)(page.key, word)).collect()
                }
                Said::Missing | Said::Empty | Said::Both(_) => continue,
            };
            for to in to {
                match &is_in {
                    Ok(false) => {}
                    Ok(true) => {
                        let one = || Worked::new(Ok(Got::YesNo(true)));
                        let value = values.as_ref().map_or_else(one, |values| values[at].clone());
                        rows.entry(to).or_default().push(value);
                    }
                    Err(name) => {
                        *unclear.entry(to).or_default().entry(name.clone()).or_default() += 1;
                    }
                }
            }
        }
        let (name, unit) = field.map_or(("", None), |one| (one.called(), one.unit.as_deref()));
        let of_page = |page: &KindPage<'_>| {
            let rows = rows.remove(page.key).unwrap_or_default().into_iter().map(|one| (one, unit));
            let mut worked = added(from.how, name, rows).worked;
            // Nobody knows whether these pages belong to it, so whoever shows the value says so.
            for (name, pages) in unclear.remove(page.key).unwrap_or_default() {
                let known: &mut LeftOut = worked.partly.entry(name).or_default();
                known.unread += pages;
            }
            worked
        };
        pages.iter().map(of_page).collect()
    }

    /// Whether each page of a kind is as wanted, or the property that keeps anybody from knowing it.
    fn judged(
        &mut self,
        kind: &Key,
        has: &[Property],
        only: Option<&Condition>,
    ) -> Vec<Result<bool, String>> {
        let pages = self.pages(kind);
        let Some(only) = only else { return vec![Ok(true); pages.len()] };
        let ids: BTreeSet<&str> = only.asks().into_iter().map(|ask| ask.property.as_str()).collect();
        let asked: Vec<&Property> = has.iter().filter(|one| ids.contains(&*one.id) && !one.removed).collect();
        let worked: Vec<Option<Rc<Vec<Worked>>>> =
            asked.iter().map(|one| one.is_worked_out().then(|| self.values(kind, one))).collect();
        // What is worked out is asked as if somebody had written it.
        let seen: Vec<Seen> = asked
            .iter()
            .map(|one| Seen {
                kind: one.kind.unwrap_or(FieldKind::Words),
                values: Vec::new(),
                unfit: 0,
                property: Property { formula: None, from: None, ..(*one).clone() },
            })
            .collect();
        let judge = |(at, page): (usize, &KindPage<'_>)| {
            let is_worked = |field: &Field| {
                asked.iter().zip(&worked).any(|(one, worked)| worked.is_some() && one.has(&field.name))
            };
            let mut fields: Vec<Field> =
                page.fields.iter().filter(|field| !is_worked(field)).cloned().collect();
            for (one, values) in asked.iter().zip(&worked) {
                match values.as_ref().and_then(|values| values[at].as_written()) {
                    Some(FieldValue::AsIs(_)) => return Err(one.called().to_owned()),
                    Some(held) => fields.push(Field { name: one.field.clone(), held }),
                    None => {}
                }
            }
            let find = |id: &str| seen.iter().find(|one| one.property.id == id);
            let row = PageRow { key: page.key, title: "", fields: &fields };
            is_in(&row, only, &find).ok_or_else(|| {
                let is_twice = |one: &&&Property| matches!(said_of(one, &fields), Said::Both(_));
                asked.iter().find(is_twice).map(|one| one.called().to_owned()).unwrap_or_default()
            })
        };
        pages.iter().enumerate().map(judge).collect()
    }
}

/// What nobody can work out here, for so many pages.
fn unread(property: &Property, pages: usize) -> Vec<Worked> {
    vec![Worked::lacks(Lack::Unreadable(property.called().to_owned())); pages]
}

#[cfg(test)]
#[path = "pages_tests.rs"]
mod tests;
