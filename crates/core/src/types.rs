//! Which type a page has, what its properties are then, and what a move changes about that. All of it is worked out from
//! what comes in: the word of the page, what the folders above it give, and what an address means now or meant then.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    Choice, CommitId, FactId, FieldKind, GivenType, Key, Pointer, Property, is_beside, is_type, type_at,
};

use crate::fields::{FieldValue, is_empty};
use crate::has_power;

/// A type, as a store knows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Type {
    /// Where it stands now, or stood last.
    pub at: Key,
    /// What it is, wherever it stands, if the store knows.
    pub id: Option<FactId>,
}

impl Type {
    /// Whether this is the same type, also under another name.
    pub(crate) fn is(&self, other: &Self) -> bool {
        match (&self.id, &other.id) {
            (Some(one), Some(two)) => one == two,
            _ => self.at == other.at,
        }
    }
}

/// What the address of a type means: who stands there, or else who stood there last, wherever that is now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Means {
    /// No type ever stood there.
    Nobody,
    /// This one.
    Type(Type),
    /// This one, and it is in the trash.
    Trashed(Type),
}

impl Means {
    /// The type that a reference means. What it is counts, wherever that stands now. A page that was copied from another
    /// space names something that is not here, and then its address counts.
    #[must_use]
    pub fn of(to: &Pointer, by_id: &dyn Fn(&FactId) -> Self, at: &dyn Fn(&Key) -> Self) -> Self {
        let known = to.id.as_ref().map(by_id).filter(|known| *known != Self::Nobody);
        known.unwrap_or_else(|| at(&to.key))
    }
}

/// What a folder gives the pages below it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Gives {
    /// This type.
    Type(Type),
    /// This type, and it is in the trash.
    Trashed(Type),
    /// No type, whatever a folder above it gives.
    Nothing,
}

impl Gives {
    /// What a folder gives by its collection. `means` says what a reference to a type means.
    ///
    /// If that type is not here, the pages have none. The folder above does not step in, as with a type in the trash.
    #[must_use]
    pub fn read(given: &GivenType, means: impl Fn(&Pointer) -> Means) -> Self {
        match given {
            GivenType::Nothing => Self::Nothing,
            GivenType::Type(to) => match means(to) {
                Means::Type(one) => Self::Type(one),
                Means::Trashed(one) => Self::Trashed(one),
                Means::Nobody => Self::Nothing,
            },
        }
    }
}

/// What a space looks like at one moment, as far as types and gates go.
pub struct Ground<'a> {
    /// What each folder gives that says so. `None` is the whole space.
    pub folders: Cow<'a, BTreeMap<Option<Key>, Gives>>,
    /// The places with an approved rule that asks for properties before a yes: folders and types.
    pub gates: BTreeSet<Option<Key>>,
    /// What the address of a type means.
    pub means: &'a dyn Fn(&Key) -> Means,
}

/// Who says which type a page has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaidBy {
    /// The page itself.
    Page,
    /// This folder, or the whole space.
    Folder(Option<Key>),
}

/// The type of a page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypeOf {
    /// It has this one.
    Is(Type, SaidBy),
    /// It would have this one, which is in the trash. No other one steps in.
    InTrash(Type, SaidBy),
    /// Its word is empty, so it has none on purpose.
    OnPurpose,
    /// Nobody says anything.
    Nothing,
}

impl TypeOf {
    /// The type, if it has one.
    #[must_use]
    pub fn is(&self) -> Option<&Type> {
        match self {
            Self::Is(one, _) => Some(one),
            _ => None,
        }
    }
}

/// The places above this one, the nearest first and the whole space last.
fn above(key: &Key) -> impl Iterator<Item = Option<Key>> {
    let name = key.as_str();
    name.rmatch_indices('/').filter_map(|(at, _)| Key::parse(&name[..at]).ok()).map(Some).chain([None])
}

/// Which type the page at `key` has, if `word` is what its field `type` holds. What is no page has none: do not ask.
///
/// 1. An empty word means none. 2. A word that names a type means that one. 3. If that is in the trash, the page has
///    none, and its folder does not step in. 4. Else the nearest folder above counts that says anything.
#[must_use]
pub fn type_of(key: &Key, word: Option<&FieldValue>, ground: &Ground<'_>) -> TypeOf {
    if is_type(key) || is_beside(key) {
        return TypeOf::Nothing;
    }
    match word {
        Some(held) if is_empty(held) => return TypeOf::OnPurpose,
        Some(FieldValue::One(word)) => match type_at(word).map(|at| (ground.means)(&at)) {
            Some(Means::Type(one)) => return TypeOf::Is(one, SaidBy::Page),
            Some(Means::Trashed(one)) => return TypeOf::InTrash(one, SaidBy::Page),
            Some(Means::Nobody) | None => {}
        },
        _ => {}
    }
    // What agents work by is a page of its own kind, wherever it stands.
    if has_power(key) {
        return TypeOf::Nothing;
    }
    let said = above(key).find_map(|place| ground.folders.get_key_value(&place));
    match said {
        Some((place, Gives::Type(one))) => TypeOf::Is(one.clone(), SaidBy::Folder(place.clone())),
        Some((place, Gives::Trashed(one))) => TypeOf::InTrash(one.clone(), SaidBy::Folder(place.clone())),
        Some((_, Gives::Nothing)) | None => TypeOf::Nothing,
    }
}

/// The type that a word meant when a page was written, if another one took the address since. `others` are those that
/// stood there before, the oldest first, each with the commit that took it away.
#[must_use]
pub fn meant_then(written: CommitId, others: &[(CommitId, Type)]) -> Option<&Type> {
    others.iter().find(|(gone, _)| written < *gone).map(|(_, one)| one)
}

/// The places whose rule asks something of this page before a yes: its folders and its type.
#[must_use]
pub fn gates_of(key: &Key, of: &TypeOf, ground: &Ground<'_>) -> Vec<Option<Key>> {
    let own = of.is().map(|one| Some(one.at.clone()));
    above(key).chain(own).filter(|place| ground.gates.contains(place)).collect()
}

/// What becomes different for the types and gates of pages.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Changes {
    /// How many pages go from this type to that one. `None` is no type.
    pub types: BTreeMap<(Option<Key>, Option<Key>), usize>,
    /// The pages that come before a gate which did not ask anything of them, by the place of the rule. They have the
    /// addresses of before.
    pub gates: BTreeMap<Option<Key>, Vec<Key>>,
}

/// What changes for these pages, each with its word `type`, if it has one. `to` says where a page or a place goes, and
/// gives everything else back as it is. Nothing is written, and only the addresses of pages without a word are needed.
#[must_use]
pub fn changes<'a>(
    pages: impl IntoIterator<Item = (&'a Key, Option<&'a FieldValue>)>,
    to: &dyn Fn(&Key) -> Key,
    before: &Ground<'_>,
    after: &Ground<'_>,
) -> Changes {
    let mut found = Changes::default();
    for (key, word) in pages {
        let there = to(key);
        let (was, now) = (type_of(key, word, before), type_of(&there, word, after));
        let is_same = match (was.is(), now.is()) {
            (Some(was), Some(now)) => {
                was.is(now) || (was.id.is_none() || now.id.is_none()) && to(&was.at) == now.at
            }
            (was, now) => was.is_none() && now.is_none(),
        };
        if !is_same {
            let name = |of: &TypeOf| of.is().map(|one| one.at.clone());
            *found.types.entry((name(&was), name(&now))).or_default() += 1;
        }
        // A gate that goes along is the same gate, also if its type has another name now.
        let mut known: BTreeSet<Option<Key>> =
            gates_of(key, &was, before).iter().map(|place| place.as_ref().map(to)).collect();
        if is_same && known.contains(&was.is().map(|one| to(&one.at))) {
            known.extend(now.is().map(|one| Some(one.at.clone())));
        }
        for place in gates_of(&there, &now, after) {
            if !known.contains(&place) {
                found.gates.entry(place).or_default().push(key.clone());
            }
        }
    }
    found
}

fn words(property: &Property) -> impl Iterator<Item = &String> {
    std::iter::once(&property.field).chain(&property.was)
}

/// The property of the type that a property of the folder is: the one with its word, or else with an older one.
fn same<'a>(folder: &Property, of_type: &'a [Property]) -> Option<&'a Property> {
    words(folder).find_map(|word| of_type.iter().find(|one| !one.removed && one.has(word)))
}

/// The words of this property of the folder that the type leaves to it.
fn left_over(folder: &Property, of_type: &[Property]) -> Vec<String> {
    let is_free = |word: &&String| !of_type.iter().any(|one| !one.removed && one.has(word));
    words(folder).filter(is_free).cloned().collect()
}

/// What the fields of a page mean. For each word that both know, the type counts and not the folder.
#[must_use]
pub fn properties_of_page(of_type: &[Property], folder: &[Property]) -> Vec<Property> {
    let mut all = of_type.to_vec();
    for property in folder {
        match same(property, of_type).filter(|_| !property.removed) {
            // An older word of the folder still means the same as its word of now.
            Some(one) => {
                let place = all.iter_mut().find(|other| other.id == one.id && other.field == one.field);
                if let Some(one) = place {
                    let more = left_over(property, of_type);
                    let more: Vec<String> = more.into_iter().filter(|word| !one.was.contains(word)).collect();
                    one.was.extend(more);
                }
            }
            None => all.push(property.clone()),
        }
    }
    all
}

/// The columns of a folder that gives a type. A property that both know keeps the id of the folder, and its choices keep
/// theirs, so that the views of the folder go on. All else about it comes from the type.
#[must_use]
pub fn properties_of_folder(of_type: &[Property], folder: &[Property]) -> Vec<Property> {
    let mut taken: Vec<&Property> = Vec::new();
    let mut all: Vec<Property> = Vec::new();
    for property in folder {
        let Some(one) = same(property, of_type).filter(|_| !property.removed) else {
            all.push(property.clone());
            continue;
        };
        let mut merged = Property { id: property.id.clone(), ..one.clone() };
        merged.was.extend(left_over(property, of_type));
        merged.choices = choices(&one.choices, &property.choices);
        taken.push(one);
        all.push(merged);
    }
    all.extend(of_type.iter().filter(|one| !taken.contains(one)).cloned());
    all
}

/// The choices of the type with the ids of the folder. One that only the folder has stays, for the views that ask for it.
fn choices(of_type: &[Choice], folder: &[Choice]) -> Vec<Choice> {
    let words = |choice: &Choice| -> Vec<String> {
        std::iter::once(&choice.word).chain(&choice.was).cloned().collect()
    };
    let is_one = |of_type: &Choice, folder: &Choice| {
        let known = words(of_type);
        !of_type.removed && !folder.removed && words(folder).iter().any(|word| known.contains(word))
    };
    let mut all = Vec::new();
    for choice in of_type {
        let mut ids = folder.iter().filter(|other| is_one(choice, other)).map(|other| &other.id).peekable();
        if ids.peek().is_none() {
            all.push(choice.clone());
        }
        // Two choices of the folder can be one of the type. Both ids lead to it.
        all.extend(ids.map(|id| Choice { id: id.clone(), ..choice.clone() }));
    }
    all.extend(folder.iter().filter(|other| !of_type.iter().any(|one| is_one(one, other))).cloned());
    all
}

/// A property that a type and a folder describe in different ways.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Apart {
    /// What the folder calls it.
    pub folder: String,
    /// What the type calls it. This counts for the pages.
    pub of_type: String,
    /// The kind that each of them says.
    pub kinds: (Option<FieldKind>, Option<FieldKind>),
}

/// Whether these two lead to different types.
fn leads_apart(one: Option<&Pointer>, other: Option<&Pointer>) -> bool {
    match (one, other) {
        (Some(Pointer { id: Some(one), .. }), Some(Pointer { id: Some(other), .. })) => one != other,
        (one, other) => one.map(|to| &to.key) != other.map(|to| &to.key),
    }
}

/// The properties whose name, kind, unit, choices or end are not the same in both.
#[must_use]
pub fn apart(of_type: &[Property], folder: &[Property]) -> Vec<Apart> {
    let words = |property: &Property| -> BTreeSet<String> {
        property.choices.iter().filter(|one| !one.removed).map(|one| one.word.clone()).collect()
    };
    let both = folder.iter().filter(|one| !one.removed).filter_map(|one| Some((one, same(one, of_type)?)));
    let differs = |(folder, of_type): &(&Property, &Property)| {
        folder.called() != of_type.called()
            || folder.kind != of_type.kind
            || folder.unit != of_type.unit
            || leads_apart(folder.to.as_ref(), of_type.to.as_ref())
            || words(folder) != words(of_type)
    };
    both.filter(differs)
        .map(|(folder, of_type)| Apart {
            folder: folder.called().into(),
            of_type: of_type.called().into(),
            kinds: (folder.kind, of_type.kind),
        })
        .collect()
}

#[cfg(test)]
mod tests;
