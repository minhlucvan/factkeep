//! Who reads a page. It is worked out from the tree and the facts about access alone, so it reads no page and asks no
//! store. Nothing else decides this.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use factkeep_contract::tree::Tree;
use factkeep_contract::{Access, CommitId, FactId, Key, WrongAccess};

/// The page of a person or an agent has its desk below this name.
const DESK: &str = "desk";

/// What stands around a page. There is one wall at most.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Wall {
    /// None. Everybody in the workspace reads it.
    Open,
    /// The space that this page at the top makes. Its members read it.
    Space(FactId),
    /// The desk of this person or agent.
    Desk(Key),
}

/// Who reads a page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Readers {
    /// Everybody in the workspace, also who comes tomorrow.
    All,
    /// These people and agents.
    Only(BTreeSet<Key>),
}

/// Every fact about access, with its commit, and who looks after each agent.
#[derive(Clone, Debug, Default)]
pub struct Rights {
    /// The oldest first. `None` is one that nobody can read.
    facts: HashMap<FactId, Vec<(CommitId, Option<Access>)>>,
    keepers: BTreeMap<Key, Key>,
}

/// The walls of a workspace as they are now.
#[derive(Clone, Copy, Debug)]
pub struct Walls<'a> {
    tree: &'a Tree,
    rights: &'a Rights,
}

/// What one name sees now. It borrows the tree, so nobody can keep one while a page moves or somebody is taken out.
#[derive(Clone, Debug)]
pub struct Sight<'a> {
    walls: Walls<'a>,
    /// Without it nothing is seen at all.
    in_team: bool,
    spaces: HashSet<FactId>,
    shared: HashSet<FactId>,
    desks: HashSet<Key>,
}

/// What a move changes for the readers of a page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moved {
    /// The wall that it leaves.
    pub from: Wall,
    /// The wall behind which it stands then.
    pub to: Wall,
    /// Who reads it now.
    pub before: Readers,
    /// Who reads it then.
    pub after: Readers,
}

impl Readers {
    /// Whether this one reads it.
    pub fn has(&self, name: &Key) -> bool {
        match self {
            Self::All => true,
            Self::Only(names) => names.contains(name),
        }
    }

    /// Whether all of these read it too. No list holds everybody, for somebody can come tomorrow.
    pub fn hold(&self, others: &Self) -> bool {
        match (self, others) {
            (Self::All, _) => true,
            (Self::Only(_), Self::All) => false,
            (Self::Only(names), Self::Only(others)) => others.is_subset(names),
        }
    }
}

impl Rights {
    /// Adds what a commit said about one page, the oldest commit first. If nobody can read it, nobody sees the page.
    pub fn add(&mut self, commit: CommitId, item: FactId, said: Result<Access, WrongAccess>) {
        self.facts.entry(item).or_default().push((commit, said.ok()));
    }

    /// Says which person looks after an agent, and so sees its desk.
    pub fn keep(&mut self, agent: Key, person: Key) {
        self.keepers.insert(agent, person);
    }

    fn at(&self, item: &FactId, commit: CommitId) -> Option<&(CommitId, Option<Access>)> {
        let facts = self.facts.get(item)?;
        facts[..facts.partition_point(|(at, _)| *at <= commit)].last()
    }

    fn next_change(&self, item: &FactId, after: CommitId) -> Option<CommitId> {
        let facts = self.facts.get(item)?;
        facts.get(facts.partition_point(|(at, _)| *at <= after)).map(|(at, _)| *at)
    }
}

impl Moved {
    /// Whether it goes to other readers by going behind another wall, or out of one.
    pub fn is_over_an_edge(&self) -> bool {
        self.from != self.to
    }
}

const NOW: CommitId = CommitId(u64::MAX);

impl<'a> Walls<'a> {
    /// The walls that these facts make in this tree. Both must be as of the same commit.
    pub fn new(tree: &'a Tree, rights: &'a Rights) -> Self {
        Self { tree, rights }
    }

    /// The wall around an item now. Around one that is not there is none, and nobody reads it.
    pub fn around(&self, item: &FactId) -> Wall {
        self.around_at(item, NOW)
    }

    /// The nearest page above it that has members, or is a desk.
    fn around_at(&self, item: &FactId, at: CommitId) -> Wall {
        let (mut names, mut space) = (Vec::new(), None);
        for (above, spot) in self.tree.at(at).line(item) {
            names.push(&spot.name);
            if space.is_none() && self.closes(above, at) {
                space = Some(above);
            }
        }
        names.reverse();
        desk(&names).or_else(|| space.cloned().map(Wall::Space)).unwrap_or(Wall::Open)
    }

    fn closes(&self, item: &FactId, at: CommitId) -> bool {
        self.rights
            .at(item, at)
            .is_some_and(|(_, access)| access.as_ref().is_none_or(|access| !access.members.is_empty()))
    }

    /// The wall behind which something at this address stands, or would stand if it was made now.
    pub fn at(&self, key: &Key) -> Wall {
        let parts: Vec<Key> = key.as_str().split('/').filter_map(|part| Key::parse(part).ok()).collect();
        let above = || self.above(key).map_or(Wall::Open, |item| self.around(&item));
        desk(&parts.iter().collect::<Vec<_>>()).unwrap_or_else(above)
    }

    /// What stands at this address, or else the nearest above it.
    fn above(&self, key: &Key) -> Option<FactId> {
        let whole = key.as_str();
        let ends = std::iter::once(whole.len()).chain(whole.rmatch_indices('/').map(|(end, _)| end));
        ends.filter_map(|end| Key::parse(&whole[..end]).ok()).find_map(|key| self.tree.now().standing(&key))
    }

    /// What stands at this address, if it is behind this wall. An address behind another one and one where nothing stands
    /// are both `None`, so whoever asks can do the same for both.
    pub fn behind(&self, wall: &Wall, key: &Key) -> Option<FactId> {
        self.tree.now().standing(key).filter(|item| self.around(item) == *wall)
    }

    /// Whether this wall and no other stood around an item at every moment since a commit, that one included. For an item
    /// that was made later, since it was made.
    pub fn only(&self, wall: &Wall, item: &FactId, since: CommitId) -> bool {
        let Some(begun) = self.tree.next_change(item, CommitId(0)) else { return false };
        let mut at = since.max(begun);
        loop {
            if self.around_at(item, at) != *wall {
                return false;
            }
            // Until something above it moves, or somebody says something about one of those, nothing can differ.
            let next = self.tree.at(at).line(item).flat_map(|(above, _)| {
                [self.tree.next_change(above, at), self.rights.next_change(above, at)]
            });
            let Some(next) = next.flatten().min() else { return true };
            at = next;
        }
    }

    /// Who reads an item. Nobody reads one that is not there.
    pub fn readers(&self, item: &FactId) -> Readers {
        if !self.tree.has(item) {
            return Readers::Only(BTreeSet::new());
        }
        self.readers_of(&self.around(item), self.tree.now().line(item).map(|(above, _)| above))
    }

    /// The readers of a wall, and those with whom one of these pages behind it is shared.
    fn readers_of<'b>(&self, wall: &Wall, line: impl Iterator<Item = &'b FactId>) -> Readers {
        match wall {
            Wall::Open => Readers::All,
            Wall::Desk(owner) => {
                Readers::Only(std::iter::once(owner).chain(self.rights.keepers.get(owner)).cloned().collect())
            }
            Wall::Space(space) => {
                let spaces = line.flat_map(|item| self.shared(item, wall)).chain([space]);
                Readers::Only(spaces.flat_map(|space| self.members(space)).cloned().collect())
            }
        }
    }

    fn members(&self, space: &FactId) -> impl Iterator<Item = &'a Key> + use<'a> {
        let access = self.rights.at(space, NOW).and_then(|(_, access)| access.as_ref());
        access.into_iter().flat_map(|access| access.members.keys())
    }

    /// The spaces with which a page behind this wall is shared. That ends for good when it leaves the wall.
    fn shared(&self, item: &FactId, wall: &Wall) -> &'a [FactId] {
        match self.rights.at(item, NOW) {
            Some((since, Some(access))) if !access.shared.is_empty() && self.only(wall, item, *since) => {
                &access.shared
            }
            _ => &[],
        }
    }

    /// What one person or agent sees now.
    pub fn sight(&self, who: &Key) -> Sight<'a> {
        let mut sight = Sight { in_team: true, ..self.nothing() };
        sight.desks.insert(who.clone());
        let kept = self.rights.keepers.iter().filter(|(_, keeper)| *keeper == who);
        sight.desks.extend(kept.map(|(agent, _)| agent.clone()));
        for item in self.rights.facts.keys() {
            if self.members(item).any(|member| member == who) {
                sight.spaces.insert(item.clone());
            } else if self.is_shared(item) && self.readers(item).has(who) {
                sight.shared.insert(item.clone());
            }
        }
        sight
    }

    fn is_shared(&self, item: &FactId) -> bool {
        !self.shared(item, &self.around(item)).is_empty()
    }

    /// What somebody sees whom no person has let in, or who is out of the team.
    pub fn nothing(&self) -> Sight<'a> {
        Sight {
            walls: *self,
            in_team: false,
            spaces: HashSet::new(),
            shared: HashSet::new(),
            desks: HashSet::new(),
        }
    }

    /// What changes for the readers of an item if it goes to this address. What is below it goes along, and what is shared
    /// there by itself is shared no more if the wall is another one.
    pub fn moved(&self, item: &FactId, to: &Key) -> Moved {
        let from = self.around(item);
        let mut wall = self.at(to);
        if !matches!(wall, Wall::Desk(_)) && self.closes(item, NOW) {
            // Its own wall comes along.
            wall = Wall::Space(item.clone());
        }
        let above = self.above(to).filter(|_| wall != Wall::Space(item.clone()));
        let line = above.iter().flat_map(|above| self.tree.now().line(above).map(|(above, _)| above));
        let after = self.readers_of(&wall, std::iter::once(item).chain(line));
        Moved { before: self.readers(item), after, from, to: wall }
    }
}

/// The desk that these names lead to, or into.
fn desk(names: &[&Key]) -> Option<Wall> {
    match names {
        [of, name, desk, ..] if desk.as_str() == DESK && matches!(of.as_str(), "people" | "agents") => {
            Key::parse(&format!("{of}/{name}")).ok().map(Wall::Desk)
        }
        _ => None,
    }
}

impl Sight<'_> {
    /// Whether this item is there for them.
    pub fn sees(&self, item: &FactId) -> bool {
        self.in_team
            && self.walls.tree.has(item)
            && match self.walls.around(item) {
                Wall::Open => true,
                Wall::Desk(owner) => self.desks.contains(&owner),
                Wall::Space(space) => {
                    // A page that is shared above the wall shares nothing behind it.
                    let mut inside = self
                        .walls
                        .tree
                        .now()
                        .line(item)
                        .map(|(above, _)| above)
                        .take_while(|above| **above != space);
                    self.spaces.contains(&space) || inside.any(|above| self.shared.contains(above))
                }
            }
    }

    /// The same for work whose result these will read: only what all of them can read too. It never gives anything.
    pub fn only_for(mut self, home: &Readers) -> Self {
        let walls = self.walls;
        // If nobody reads the result now, nobody knows who will.
        let held = |readers: Readers| *home != Readers::Only(BTreeSet::new()) && readers.hold(home);
        self.spaces.retain(|space| held(walls.readers_of(&Wall::Space(space.clone()), std::iter::empty())));
        self.shared.retain(|item| held(walls.readers(item)));
        self.desks.retain(|owner| held(walls.readers_of(&Wall::Desk(owner.clone()), std::iter::empty())));
        self
    }
}
