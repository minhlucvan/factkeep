//! Which kind each page has, read from the store, and the refusal of a value that a kind does not take.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    Artifact, At, Collection, Fact, FactId, GivenType, Key, KindCheck, Mark, Page as Keys, Pointer, Property,
    Record, Store, StoreError, TYPE_WORD, Version, Write, is_type, place_of_views, type_at, views_of,
};
use factkeep_core::{
    Field, FieldValue, Gives, Ground, KindOf, Led, Means, Settled, Type, Unfitting, checks_that_count,
    fields, is_standard, kind_by_place, settled_anew, standard, type_of, unfit_changes, unfit_checks,
    with_standard,
};

use crate::{Error, UnfitValue, yeses_of_kind};

/// Where kinds stand.
const TYPES: &str = "types";
/// So many keys are listed at once.
const PART: usize = 1_000;

/// What does not fit in one page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageUnfit {
    /// The page.
    pub key: Key,
    /// Each value of it.
    pub values: Vec<Unfitting>,
}

impl PageUnfit {
    pub(crate) fn told(&self) -> impl Iterator<Item = UnfitValue> {
        self.values.iter().map(|one| UnfitValue {
            key: self.key.clone(),
            name: one.name.clone(),
            fits: one.fits.clone(),
        })
    }
}

/// Refuses if one of these writes brings a page a value that its kind does not take or that breaks a check of it, or if one
/// gives a kind something that cannot be worked out. `place` says where a page should
/// stand that is written somewhere else first, such as a draft.
///
/// Everything that writes asks this, with a team or without. What stands there already is no reason to refuse.
pub async fn fits_their_kinds<S: Store>(
    store: &S,
    writes: &[Write],
    place: impl Fn(&Key) -> Key,
) -> Result<(), Error> {
    let mut kinds = Kinds::new(store, writes);
    kinds.are_settled(writes).await?;
    let after: Vec<(&Write, Vec<Field>)> =
        writes.iter().filter_map(|write| Some((write, fields(text_of(&write.fact)?)))).collect();
    if after.is_empty() {
        return Ok(());
    }
    let stood = |write: &Write| write.from.clone().unwrap_or_else(|| write.key.clone());
    let before = after.iter().flat_map(|(write, _)| [stood(write), place(&write.key)]);
    kinds.read(before.collect()).await?;
    let mut pages = Vec::new();
    for (write, after) in after {
        let place = place(&write.key);
        let stored = kinds.stored(&stood(write)).or_else(|| kinds.stored(&place));
        // A page that comes out of the trash brings nothing that it did not have.
        let before = stored.and_then(|record| words_of(&record.fact)).map(fields).unwrap_or_default();
        if before != after {
            pages.push(Page { key: write.key.clone(), place, before, after });
        }
    }
    let of = kinds.of(pages.iter().map(|page| (page.place.clone(), word(&page.after))).collect()).await?;
    let of: Vec<(Page, Type)> =
        pages.into_iter().zip(of).filter_map(|(page, of)| Some((page, of?))).collect();
    kinds.read(of.iter().map(|(_, of)| views_of(Some(&of.at))).collect()).await?;
    let checks = kinds.checks(of.iter().map(|(_, of)| of.at.clone()).collect()).await?;
    let checks: Vec<Vec<KindCheck>> =
        of.iter().map(|(_, of)| checks.get(&of.at).cloned().unwrap_or_default()).collect();
    let of: Vec<(Page, Vec<Property>)> =
        of.into_iter().map(|(page, of)| (page, kinds.properties(&of.at))).collect();
    let ends = kinds.ends(&of).await?;
    let mut unfit = Vec::new();
    for ((page, properties), checks) in of.into_iter().zip(checks) {
        let apart = |property: &Property, word: &str| {
            let wanted = ends.wanted.get(&property.to.as_ref()?.key)?.as_ref()?;
            let is = ends.pages.get(&led_to(word)?)?.as_ref();
            let led = Led {
                field: String::new(),
                page: page.key.clone(),
                is: is.cloned(),
                wanted: Some(wanted.0.clone()),
            };
            led.is_apart().then(|| wanted.1.clone())
        };
        let mut values = unfit_changes(&page.before, &page.after, &properties, &apart);
        values.extend(unfit_checks(&page.before, &page.after, &properties, &checks));
        if !values.is_empty() {
            unfit.push(PageUnfit { key: page.place, values });
        }
    }
    if unfit.is_empty() { Ok(()) } else { Err(Error::DoesNotFit(unfit)) }
}

/// The kind that each of these pages has, by the place where the kind stands, given what stands in the pages.
pub async fn kinds_of_pages<S: Store>(
    store: &S,
    pages: Vec<(Key, Vec<Field>)>,
) -> Result<Vec<Option<Key>>, Error> {
    let mut kinds = Kinds::new(store, &[]);
    let said = pages.into_iter().map(|(key, fields)| (key, word(&fields))).collect();
    Ok(kinds.of(said).await?.into_iter().map(|of| of.map(|of| of.at)).collect())
}

/// What each page of a kind has, given what is stored beside the kind. Some of it comes with Factkeep.
#[must_use]
pub fn has_of_kind(kind: &Key, stored: Vec<Property>) -> Vec<Property> {
    match standard().iter().find(|one| one.key == *kind) {
        Some(standard) => with_standard(standard, &stored),
        None => stored,
    }
}

/// A page that gets other fields.
struct Page {
    key: Key,
    place: Key,
    before: Vec<Field>,
    after: Vec<Field>,
}

/// The text of a page. What is in the trash is nobody's page.
#[must_use]
pub fn text_of(fact: &Fact) -> Option<&str> {
    words_of(fact).filter(|_| !Artifact::is_trashed(fact))
}

/// The same, also of a page in the trash.
#[must_use]
pub fn words_of(fact: &Fact) -> Option<&str> {
    // Most facts are no pages, and reading one whole costs more than this.
    fact.value.get("_artifact")?.get("body")?.get("markdown")?.as_str()
}

/// What a page says itself about its kind.
fn word(fields: &[Field]) -> Option<FieldValue> {
    fields.iter().find(|field| field.name == TYPE_WORD).map(|field| field.held.clone())
}

/// The page that a value leads to, if it names one by its address.
fn led_to(word: &str) -> Option<Key> {
    let inside = word.strip_prefix("[[")?.strip_suffix("]]")?;
    let to = inside.split(['|', '#']).next().unwrap_or(inside).trim().trim_start_matches('/');
    Key::parse(to.strip_suffix(".md").unwrap_or(to)).ok()
}

/// What is known of the pages at the ends of links.
struct Ends {
    /// The kind that a property leads to, with its name, by the address that the property says.
    wanted: BTreeMap<Key, Option<(Type, String)>>,
    /// The kind of each page.
    pages: BTreeMap<Key, Option<Type>>,
}

/// What a kind has and asks, with the addresses of today.
struct Says {
    key: Key,
    called: String,
    properties: Vec<Property>,
    checks: Vec<KindCheck>,
}

impl Says {
    fn kind(&self) -> KindOf<'_> {
        KindOf { key: &self.key, called: &self.called, properties: &self.properties, checks: &self.checks }
    }

    /// How it must be written, if that is not how it is. Nobody rewrites here what someone else brings.
    fn unlike(&self, settled: &Settled) -> Option<String> {
        let mut properties = self.properties.iter().zip(&settled.properties);
        let property = properties.find(|(is, wanted)| is != wanted).map(|(_, wanted)| wanted);
        let property = property.map(|one| {
            let kind = one.kind.map(|kind| format!("`\"type\": \"{}\"`", kind.word()));
            let unit = one.unit.as_ref().map(|unit| format!("`\"unit\": \"{unit}\"`"));
            let formula = one.formula.as_ref().map(|formula| format!("`\"formula\": \"{formula}\"`"));
            let all: Vec<String> = [kind, unit, formula].into_iter().flatten().collect();
            format!("{} is worked out, so write it with {}", one.called(), all.join(", "))
        });
        property.or_else(|| {
            let mut checks = self.checks.iter().zip(&settled.checks);
            let (_, check) = checks.find(|(is, wanted)| is != wanted)?;
            Some(format!(
                "write the check `{}` with the ids of the properties: `\"holds\": \"{}\"`",
                check.id, check.holds
            ))
        })
    }
}

/// What a store says about kinds, with what the same commit is about to change.
struct Kinds<'a, S> {
    store: &'a S,
    writes: BTreeMap<&'a Key, &'a Fact>,
    /// What this commit brings to an address where something else stood: from where, or nothing if it is new.
    comes: BTreeMap<&'a Key, Option<&'a Key>>,
    known: BTreeMap<Key, Option<Record>>,
}

impl<'a, S: Store> Kinds<'a, S> {
    fn new(store: &'a S, writes: &'a [Write]) -> Self {
        let comes = writes.iter().filter(|write| write.anew || write.from.is_some());
        let comes = comes.map(|write| (&write.key, write.from.as_ref())).collect();
        let writes = writes.iter().map(|write| (&write.key, &write.fact)).collect();
        Self { store, writes, comes, known: BTreeMap::new() }
    }

    /// Reads these at once. What nobody can read is as if it were not there, so it keeps nobody from writing.
    async fn read(&mut self, keys: BTreeSet<Key>) -> Result<(), Error> {
        let mut keys: Vec<Key> = keys.into_iter().filter(|key| !self.known.contains_key(key)).collect();
        while !keys.is_empty() {
            match self.store.get_many(&keys, At::Latest).await {
                Err(StoreError::Unreadable(bad)) if bad.iter().any(|one| keys.contains(&one.key)) => {
                    keys.retain(|key| {
                        let is_bad = bad.iter().any(|one| one.key == *key);
                        if is_bad {
                            self.known.insert(key.clone(), None);
                        }
                        !is_bad
                    });
                }
                found => {
                    self.known.extend(keys.drain(..).zip(found?));
                }
            }
        }
        Ok(())
    }

    /// What stands at this address in the store. One that left it is not there.
    fn stored(&self, key: &Key) -> Option<&Record> {
        self.known.get(key)?.as_ref().filter(|record| record.key == *key)
    }

    /// The same after this commit.
    fn fact(&self, key: &Key) -> Option<&Fact> {
        self.writes.get(key).copied().or_else(|| self.stored(key).map(|record| &record.fact))
    }

    fn collection(&self, place: Option<&Key>) -> Option<Collection> {
        Collection::read(self.fact(&views_of(place))?)?.ok()
    }

    /// What the address of a kind means. A store leads on from an address that a page left.
    fn means(&self, key: &Key) -> Means {
        let found = self.known.get(key).and_then(Option::as_ref);
        let at = if self.writes.contains_key(key) { key } else { found.map_or(key, |record| &record.key) };
        let of =
            Type { at: at.clone(), id: found.filter(|one| one.key == *at).and_then(|one| one.id.clone()) };
        if is_standard(key) {
            return Means::Type(of);
        }
        let Some(fact) = self.writes.get(at).copied().or_else(|| found.map(|record| &record.fact)) else {
            return Means::Nobody;
        };
        match Artifact::read(fact) {
            Some(Ok(_)) if !is_type(at) => Means::Nobody,
            Some(Ok(Artifact { trashed: true, .. })) => Means::Trashed(of),
            Some(Ok(_)) => Means::Type(of),
            _ => Means::Nobody,
        }
    }

    /// What people call a page of this kind.
    fn name(&self, kind: &Key) -> String {
        let stored = self.fact(kind).and_then(Artifact::read).and_then(Result::ok).map(|page| page.title);
        let standard = || standard().into_iter().find(|one| one.key == *kind).map(|one| one.name.to_owned());
        stored.or_else(standard).unwrap_or_else(|| kind.to_string())
    }

    /// What each page of this kind has. Read its views first.
    fn properties(&self, kind: &Key) -> Vec<Property> {
        let stored = self.collection(Some(kind)).map(|one| one.properties).unwrap_or_default();
        has_of_kind(kind, stored)
    }

    /// The checks of these kinds that a person approved as they are now.
    ///
    /// Such a check stays when that person may no longer approve. It gives nobody more than they had, unlike a rule or a
    /// mandate, which act with the right of that person.
    async fn checks(&mut self, kinds: BTreeSet<Key>) -> Result<BTreeMap<Key, Vec<KindCheck>>, Error> {
        let has_some =
            |kind: &Key| self.collection(Some(kind)).is_some_and(|one| !one.kind.checks.is_empty());
        let kinds: Vec<Key> = kinds.into_iter().filter(has_some).collect();
        let mut all = BTreeMap::new();
        for kind in kinds {
            let Some(mut now) = self.collection(Some(&kind)) else { continue };
            now.properties = has_of_kind(&kind, now.properties);
            // Until this commit is there, the kind stands where it comes from. A new one never had a yes.
            let stood = match self.comes.get(&views_of(Some(&kind))) {
                None => Some(kind.clone()),
                Some(from) => from.and_then(place_of_views),
            };
            let Some(stood) = stood else { continue };
            let marks = match yeses_of_kind(self.store, &stood).await {
                // As in `read`: what nobody can read keeps nobody from writing.
                Err(StoreError::Unreadable(_)) => continue,
                yeses => yeses?.marks,
            };
            if marks.0.is_empty() {
                continue;
            }
            let versions = match self.store.history(&[views_of(Some(&stood))], At::Latest).await {
                Err(StoreError::Unreadable(_)) => continue,
                versions => versions?.pop().unwrap_or_default(),
            };
            let at = |version: Version| {
                let record = versions.iter().find(|record| record.version == version)?;
                let mut then = Collection::read(&record.fact)?.ok()?;
                then.properties = has_of_kind(&kind, then.properties);
                Some(then)
            };
            let counts = |check: &&KindCheck| {
                let mark = marks.0.get(&Mark::of_check(&check.id)).filter(|mark| mark.yes.is_some());
                let then = mark.and_then(|mark| at(mark.approval));
                checks_that_count(&now, then.as_ref()).iter().any(|one| one.id == check.id)
            };
            let counted: Vec<KindCheck> = now.kind.checks.iter().filter(counts).cloned().collect();
            all.insert(kind, counted);
        }
        Ok(all)
    }

    /// Refuses if one of these writes gives a kind a formula, a sum or a check that cannot be, or takes away what another
    /// kind adds up. Two such writes at the same moment do not see each other, so whoever works values out must still end
    /// if there is a circle.
    async fn are_settled(&mut self, writes: &[Write]) -> Result<(), Error> {
        // The kind, and where what stands beside it stood before.
        let changed: BTreeMap<Key, Key> = writes
            .iter()
            .filter_map(|write| {
                let kind = place_of_views(&write.key).filter(is_type)?;
                Some((kind, write.from.clone().unwrap_or_else(|| write.key.clone())))
            })
            .collect();
        if changed.is_empty() {
            return Ok(());
        }
        let went: BTreeMap<&Key, &Key> =
            writes.iter().filter_map(|write| Some((write.from.as_ref()?, &write.key))).collect();
        let mut kinds: BTreeSet<Key> = standard().into_iter().map(|one| one.key).collect();
        kinds.extend(changed.keys().cloned());
        let types = Key::parse(TYPES).ok();
        let mut after = None;
        loop {
            let keys = self.store.scan(types.as_ref(), Keys::next(after, PART), At::Latest).await?;
            let Some(last) = keys.last().cloned() else { break };
            let stays = keys.into_iter().filter(|key| !went.contains_key(key));
            kinds.extend(stays.filter_map(|key| {
                if is_type(&key) { Some(key) } else { place_of_views(&key).filter(is_type) }
            }));
            after = Some(last);
        }
        let beside = kinds.iter().flat_map(|kind| [kind.clone(), views_of(Some(kind))]);
        self.read(beside.chain(changed.values().cloned()).collect()).await?;
        let has: Vec<Property> = kinds.iter().flat_map(|kind| self.now(kind).properties).collect();
        let led = has.into_iter().flat_map(|one| {
            let [to, from] = [one.to, one.from.map(|from| from.kind)];
            to.into_iter().chain(from).map(|to| to.key)
        });
        self.read(led.collect()).await?;

        let kinds: Vec<&Key> = kinds
            .iter()
            .filter(|kind| changed.contains_key(*kind) || matches!(self.means(kind), Means::Type(_)))
            .collect();
        let all: Vec<Says> = kinds.into_iter().map(|kind| self.says(kind, self.now(kind), &went)).collect();
        for (kind, stood) in &changed {
            let (before, now) = (self.before(stood), self.now(kind));
            // One that is in the trash has no pages whose values anybody works out.
            if before == now || matches!(self.means(kind), Means::Trashed(_)) {
                continue;
            }
            let wrong = |why: String| Error::Invalid(format!("`{}`: {why}", views_of(Some(kind))));
            if now.needs() == Collection::WORKED {
                if let Some(problem) = now.clash().or_else(|| now.kind.problem()) {
                    return Err(wrong(problem));
                }
                if now.format < Collection::WORKED {
                    let format = Collection::WORKED;
                    return Err(wrong(format!(
                        "it has a value that is worked out, or a check, so write `\"format\": {format}`: a program of \
                         before would let people write such a value by hand"
                    )));
                }
            }
            let before = self.says(kind, before, &went);
            let now = self.says(kind, now, &went);
            let others: Vec<KindOf<'_>> =
                all.iter().filter(|other| other.key != *kind).map(Says::kind).collect();
            let settled = settled_anew(before.kind(), now.kind(), &others).map_err(wrong)?;
            if let Some(how) = settled.and_then(|settled| now.unlike(&settled)) {
                return Err(wrong(how));
            }
        }
        Ok(())
    }

    /// What stands beside a kind after this commit. What nobody can read says nothing.
    fn now(&self, kind: &Key) -> Collection {
        self.collection(Some(kind)).unwrap_or_default()
    }

    /// What stood at this address before it.
    fn before(&self, views: &Key) -> Collection {
        let record = self.stored(views);
        record.and_then(|record| Collection::read(&record.fact)?.ok()).unwrap_or_default()
    }

    /// Whatever leads to a kind that got another address leads to where it stands now.
    fn says(&self, kind: &Key, all: Collection, went: &BTreeMap<&Key, &Key>) -> Says {
        let lead = |to: &mut Pointer| {
            let now = went.get(&to.key).map(|key| (*key).clone()).or_else(|| match self.means(&to.key) {
                Means::Type(of) | Means::Trashed(of) => Some(of.at),
                Means::Nobody => None,
            });
            if let Some(now) = now {
                to.key = now;
            }
        };
        let mut properties = has_of_kind(kind, all.properties);
        for property in &mut properties {
            property.to.iter_mut().for_each(&lead);
            property.from.iter_mut().for_each(|from| lead(&mut from.kind));
        }
        Says { key: kind.clone(), called: self.name(kind), properties, checks: all.kind.checks }
    }

    /// The kind of each of these pages, given what each says itself.
    async fn of(&mut self, pages: Vec<(Key, Option<FieldValue>)>) -> Result<Vec<Option<Type>>, Error> {
        let places: BTreeSet<Option<Key>> = pages.iter().flat_map(|(key, _)| above(key)).collect();
        self.read(places.iter().map(|place| views_of(place.as_ref())).collect()).await?;
        let gives: Vec<(Option<Key>, GivenType)> = places
            .into_iter()
            .filter_map(|place| Some((place.clone(), self.collection(place.as_ref())?.gives?)))
            .collect();
        let given = gives.iter().filter_map(|(_, given)| match given {
            GivenType::Type(Pointer { key, .. }) => Some(key.clone()),
            GivenType::Nothing => None,
        });
        let said = pages.iter().filter_map(|(_, word)| match word {
            Some(FieldValue::One(word)) => type_at(word),
            _ => None,
        });
        let by_place = pages.iter().filter_map(|(key, _)| kind_by_place(key));
        self.read(given.chain(said).chain(by_place).collect()).await?;
        let nobody = |_: &FactId| Means::Nobody;
        let at = |key: &Key| self.means(key);
        let read = |given: &GivenType| Gives::read(given, |to| Means::of(to, &nobody, &at));
        let folders = gives.iter().map(|(place, given)| (place.clone(), read(given))).collect();
        let ground = Ground { folders: Cow::Owned(folders), gates: BTreeSet::new(), means: &at };
        let one = |(key, word): &(Key, Option<FieldValue>)| match kind_by_place(key) {
            Some(kind) => Some(Type { at: kind, id: None }),
            None => type_of(key, word.as_ref(), &ground).is().cloned(),
        };
        Ok(pages.iter().map(one).collect())
    }

    /// What is known of the pages that these ones lead to, by a property that says which kind they should have.
    async fn ends(&mut self, pages: &[(Page, Vec<Property>)]) -> Result<Ends, Error> {
        let (mut kinds, mut led) = (BTreeSet::new(), BTreeSet::new());
        for (page, properties) in pages {
            for property in properties.iter().filter(|one| !one.removed) {
                let Some(to) = &property.to else { continue };
                kinds.insert(to.key.clone());
                for field in page.after.iter().filter(|field| property.has(&field.name)) {
                    match &field.held {
                        FieldValue::One(word) => led.extend(led_to(word)),
                        FieldValue::Many(words) => led.extend(words.iter().filter_map(|word| led_to(word))),
                        FieldValue::Nothing | FieldValue::AsIs(_) => {}
                    }
                }
            }
        }
        if led.is_empty() {
            return Ok(Ends { wanted: BTreeMap::new(), pages: BTreeMap::new() });
        }
        self.read(led.iter().chain(&kinds).cloned().collect()).await?;
        // A page that left its address is still the page that is meant.
        let now = |key: &Key| {
            let there = self.known.get(key).and_then(Option::as_ref).map(|record| &record.key);
            if self.writes.contains_key(key) { key } else { there.unwrap_or(key) }.clone()
        };
        let led: Vec<(Key, Key)> = led.into_iter().map(|key| (now(&key), key)).collect();
        self.read(led.iter().map(|(now, _)| now.clone()).collect()).await?;
        let there = led.into_iter().filter_map(|(now, key)| {
            let word = word(&fields(text_of(self.fact(&now)?)?));
            Some((key, (now, word)))
        });
        let (names, asked): (Vec<Key>, Vec<_>) = there.unzip();
        let pages = names.into_iter().zip(self.of(asked).await?).collect();
        let mut wanted = BTreeMap::new();
        for key in kinds {
            let kind = match self.means(&key) {
                Means::Type(kind) => {
                    self.read([kind.at.clone()].into()).await?;
                    Some((kind.clone(), self.name(&kind.at)))
                }
                Means::Trashed(_) | Means::Nobody => None,
            };
            wanted.insert(key, kind);
        }
        Ok(Ends { wanted, pages })
    }
}

/// The places above this one, and the whole space.
fn above(key: &Key) -> Vec<Option<Key>> {
    let name = key.as_str();
    let places = name.rmatch_indices('/').filter_map(|(at, _)| Key::parse(&name[..at]).ok());
    places.map(Some).chain([None]).collect()
}
