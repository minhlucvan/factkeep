use std::collections::BTreeMap;
use std::sync::Arc;

use factkeep_contract::{Dependency, Fact, FactId, Key, Kind, Meant, Record, Status, Version};

/// Finds the fact that a link means among these, wherever it stands now.
///
/// It takes the newest version of each fact, and answers with the place in that list. The rule itself is
/// [`Record::meant_by`]. This only finds the records to ask.
pub struct Sources<'a> {
    newest: Vec<&'a Record>,
    by_key: BTreeMap<&'a Key, Vec<usize>>,
    by_id: BTreeMap<&'a FactId, usize>,
}

impl<'a> Sources<'a> {
    /// Takes the newest version of each fact.
    pub fn new(newest: Vec<&'a Record>) -> Self {
        let mut by_key: BTreeMap<&Key, Vec<usize>> = BTreeMap::new();
        for (place, record) in newest.iter().enumerate() {
            let left = record.addresses.iter().map(|address| &address.key);
            for key in left.chain([record.now()]) {
                by_key.entry(key).or_default().push(place);
            }
        }
        let ids = newest.iter().enumerate();
        let by_id = ids.filter_map(|(place, record)| Some((record.id.as_ref()?, place))).collect();
        Self { newest, by_key, by_id }
    }

    /// The fact that has this version, or had it. `None` if it is not here, or nobody wrote it.
    pub fn meant(&self, link: &Dependency) -> Option<usize> {
        let is_meant = |place: &usize| self.newest[*place].meant_by(link) == Meant::This;
        match FactId::at(&link.key) {
            Some(id) => self.by_id.get(&id).copied().filter(is_meant),
            None => self.at(link).find(is_meant),
        }
    }

    /// The same, or else the fact that stands at the key of the link, if the link names a version that nobody wrote
    /// there. That version is wrong, and a reader wants to hear about which fact.
    pub fn nearest(&self, link: &Dependency) -> Option<usize> {
        let is_there = |place: &usize| {
            let record = self.newest[*place];
            *record.now() == link.key && record.meant_by(link) == Meant::Missing
        };
        self.meant(link).or_else(|| self.at(link).find(is_there))
    }

    fn at(&self, link: &Dependency) -> impl Iterator<Item = usize> {
        self.by_key.get(&link.key).into_iter().flatten().copied()
    }
}

/// The newest version of everything, for who hears of one fact after the other and asks often. It has no words.
#[derive(Debug, Default)]
pub struct Newest {
    stands: BTreeMap<Key, (Option<FactId>, Version)>,
    /// The ones that left an address, each by every address that it left.
    left: BTreeMap<Key, BTreeMap<FactId, Arc<Record>>>,
}

impl Newest {
    /// Takes in the newest version of a fact. It no longer stands at the addresses that it left, and whatever stands there
    /// now stays, whichever of the two was heard of first.
    pub fn take(&mut self, record: &Record) {
        self.stands.insert(record.key.clone(), (record.id.clone(), record.version));
        let Some(id) = record.id.as_ref().filter(|_| !record.addresses.is_empty()) else { return };
        let nothing = Fact::new(false, Kind::Asserted, Status::Supported);
        let light = Arc::new(Record { fact: nothing, made: None, ..record.clone() });
        for left in record.addresses.iter().filter(|left| left.key != record.key) {
            self.left.entry(left.key.clone()).or_default().insert(id.clone(), Arc::clone(&light));
            if self.stands.get(&left.key).is_some_and(|(there, _)| there.as_ref() == Some(id)) {
                self.stands.remove(&left.key);
            }
        }
    }

    /// Whether a link names the newest version of its fact, wherever that stands now.
    pub fn has(&self, link: &Dependency) -> bool {
        // A new fact at a left address goes on above the last version there, so a version is one of the two at most.
        let stands = self.stands.get(&link.key).is_some_and(|(_, version)| *version == link.version);
        let mut left = self.left.get(&link.key).into_iter().flat_map(BTreeMap::values);
        stands || left.any(|one| one.version == link.version && one.meant_by(link) == Meant::This)
    }
}
