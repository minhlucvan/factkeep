//! What one commit does to the tree. Every store asks this under its lock, before it stores anything.

use std::collections::{HashMap, HashSet};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{Change, DEEPEST, Entry, Found, Spot, Still, Then, Tree, last, parts};
use crate::reserved::is_ours;
use crate::{Author, CommitId, FactId, Key, MAX_KEY, MAX_PART, Timestamp};

/// What the author of a commit asks for.
#[derive(Clone, Copy, Debug)]
pub struct Asked<'a> {
    /// Changes of places.
    pub changes: &'a [Change],
    /// The keys of its writes, and for each whether a new item is meant at an address that another one left.
    pub writes: &'a [(Key, bool)],
    /// What must not have moved.
    pub still: &'a [Still],
}

/// What a store adds for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Planned {
    /// The entries, for [`Tree::take`] once they are stored.
    pub entries: Vec<Entry>,
    /// The item of each write, in the order given. `None` for a key of our own below `sys/`, which stands in no tree.
    pub items: Vec<Option<FactId>>,
}

/// Why a commit cannot be done. Nothing of it is.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error, JsonSchema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Refused {
    /// Nothing stands at an address that something should stand at, and nothing ever did.
    #[error("there is no page at `{0}`: look where it stands now")]
    Nobody(Key),
    /// What stood there has another address now.
    #[error(
        "the page at `{from}` moved to `{to}`: read it there, and write to it there. If you want a new page at `{from}`, \
         say so with `anew`"
    )]
    Left {
        /// The address that was named.
        from: Key,
        /// What it would be now.
        to: Key,
    },
    /// What stood there is in the trash, or the place where something should go is.
    #[error(
        "`{0}` is in the trash: bring it back first, or name another place. If you want a new page there, say so with \
         `anew`"
    )]
    InTrash(Key),
    /// Another item stands there.
    #[error("another page stands at `{0}`: move that one first, or choose another address")]
    Taken(Key),
    /// An address would get too long. It can be one below the item that moves.
    #[error(
        "the address `{start}…` would have {length} characters, and at most {MAX_KEY} are allowed, with at most \
         {MAX_PART} between two slashes: use a shorter name"
    )]
    Long {
        /// How it starts.
        start: String,
        /// How many characters it would have.
        length: usize,
    },
    /// Something moved after its author looked.
    #[error("`{key}`, or something above it, moved after commit {}: look again where it stands and who may write there", since.0)]
    MovedSince {
        /// The address.
        key: Key,
        /// The commit that the author saw.
        since: CommitId,
    },
    /// Something else is wrong with it.
    #[error("`{key}`: {problem}")]
    Wrong {
        /// The address.
        key: Key,
        /// What is wrong, and what to do.
        problem: String,
    },
}

fn wrong(key: &Key, problem: &str) -> Refused {
    Refused::Wrong { key: key.clone(), problem: problem.into() }
}

impl Tree {
    /// The entries for one commit, or why it cannot be done.
    ///
    /// What exists is named as it stood before the commit, and what is new as it stands after it. So one commit can move
    /// `teas` to `drinks` and write a new `teas/list`, and two items can trade places.
    pub fn plan(
        &self,
        asked: &Asked<'_>,
        commit: CommitId,
        recorded_at: Timestamp,
        by: &Author,
    ) -> Result<Planned, Refused> {
        let before = self.now();
        for still in asked.still {
            self.check_still(still)?;
        }
        let mut draft = Draft {
            before,
            commit,
            recorded_at,
            now: HashMap::new(),
            placed: HashMap::new(),
            new: HashMap::new(),
            implied: HashSet::new(),
            back: Vec::new(),
        };
        let mut goals = Vec::new();
        for change in asked.changes {
            goals.extend(draft.lift(change)?);
        }
        let mut items = vec![None; asked.writes.len()];
        for (index, (key, anew)) in asked.writes.iter().enumerate().filter(|(_, (key, _))| !is_ours(key)) {
            match before.standing(key) {
                // It leaves in this commit, and a new one is meant.
                Some(item) if *anew && draft.now.contains_key(&item) => {
                    goals.push((key, Goal::Write { index, anew: true }))
                }
                Some(item) if self.shortcut(&item).is_some() => {
                    return Err(wrong(key, "a shortcut has no words: write to the page that it leads to"));
                }
                item @ Some(_) => items[index] = item,
                None => goals.push((key, Goal::Write { index, anew: *anew })),
            }
        }
        // What stands above another one comes first, so each finds its place. What moves comes before what is new.
        goals.sort_by_key(|(key, goal)| (key.as_str().len(), goal.rank()));
        for (key, goal) in goals {
            draft.reach(key, goal, &mut items)?;
        }
        let shortcuts = draft.settle()?;
        let mut seen = HashSet::new();
        for (item, (key, _)) in items.iter().zip(asked.writes) {
            if item.as_ref().is_some_and(|item| !seen.insert(item)) {
                return Err(wrong(key, "one page is written twice in one commit: keep one write for each"));
            }
        }
        let entry = |(item, now): (FactId, Option<Spot>)| {
            let shortcut = shortcuts.get(&item).or_else(|| self.shortcut(&item)).cloned();
            Some(Entry {
                shortcut,
                was: before.spot(&item).cloned(),
                item,
                now: now?,
                commit,
                recorded_at,
                by: by.clone(),
            })
        };
        let mut entries: Vec<Entry> = draft.now.into_iter().filter_map(entry).collect();
        entries.sort_by(|one, other| one.item.cmp(&other.item));
        Ok(Planned { entries, items })
    }

    /// Whether the address means the same item as then, and neither it nor anything above it had an entry since.
    fn check_still(&self, Still { key, since }: &Still) -> Result<(), Refused> {
        let (now, then) = (self.now(), self.at(*since));
        let is_old = |item: &FactId| now.since(item).iter().all(|commit| commit <= since);
        let holds = if let Some(item) = FactId::at(key) {
            is_old(&item)
        } else {
            is_ours(key) || {
                let mut ends =
                    key.as_str().match_indices('/').map(|(end, _)| end).chain([key.as_str().len()]);
                ends.all(|end| {
                    let part = Key::known(key.as_str()[..end].into());
                    let item = now.standing(&part);
                    item == then.standing(&part) && item.is_none_or(|item| is_old(&item))
                })
            }
        };
        if holds { Ok(()) } else { Err(Refused::MovedSince { key: key.clone(), since: *since }) }
    }
}

/// Something that needs an address after the commit.
enum Goal<'a> {
    Move(FactId),
    Make { anew: bool },
    Shortcut { to: &'a Key, anew: bool },
    Write { index: usize, anew: bool },
}

impl Goal<'_> {
    fn rank(&self) -> u8 {
        match self {
            Self::Move(_) => 0,
            Self::Make { .. } => 1,
            Self::Shortcut { .. } => 2,
            Self::Write { .. } => 3,
        }
    }

    fn is_anew(&self) -> bool {
        match self {
            Self::Move(_) => false,
            Self::Make { anew } | Self::Shortcut { anew, .. } | Self::Write { anew, .. } => *anew,
        }
    }
}

struct Draft<'a> {
    before: Then<'a>,
    commit: CommitId,
    recorded_at: Timestamp,
    /// Where each item stands that gets an entry. `None` while it has left and is not there yet.
    now: HashMap<FactId, Option<Spot>>,
    /// The same by the item above and the name, without the trash.
    placed: HashMap<(Option<FactId>, Key), FactId>,
    /// The new ones, and the address that a shortcut leads to.
    new: HashMap<FactId, Option<&'a Key>>,
    /// Those of the new ones that nobody named. They are there because something stands below them.
    implied: HashSet<FactId>,
    /// Those that go back to where they stood when they were thrown away.
    back: Vec<FactId>,
}

impl<'a> Draft<'a> {
    /// Takes an item away from where it stands, and says where it goes.
    fn lift(&mut self, change: &'a Change) -> Result<Option<(&'a Key, Goal<'a>)>, Refused> {
        let (key, goal) = match change {
            Change::Move { from, to } => {
                let item = self.existing(from)?;
                if self.before.address(&item).as_ref() == Some(to) {
                    return Err(wrong(to, "it stands there already: name another address"));
                }
                self.leave(&item, from, None)?;
                (to, Goal::Move(item))
            }
            Change::Trash { at } => {
                let item = self.existing(at)?;
                let spot = self.before.spot(&item).map(|spot| Spot { trashed: true, ..spot.clone() });
                self.leave(&item, at, spot)?;
                return Ok(None);
            }
            Change::BringBack { item, to } => {
                let key = item.address();
                let spot = self.before.spot(item).ok_or_else(|| Refused::Nobody(key.clone()))?;
                if !spot.trashed {
                    return Err(wrong(
                        &key,
                        "it was not put into the trash by itself: bring back the page above it",
                    ));
                }
                let Some(to) = to else {
                    self.leave(item, &key, Some(Spot { trashed: false, ..spot.clone() }))?;
                    self.back.push(item.clone());
                    return Ok(None);
                };
                self.leave(item, &key, None)?;
                (to, Goal::Move(item.clone()))
            }
            Change::Make { at, anew } => (at, Goal::Make { anew: *anew }),
            Change::Shortcut { at, to, anew } => (at, Goal::Shortcut { to, anew: *anew }),
        };
        if is_ours(key) {
            return Err(wrong(
                key,
                "`sys` is reserved for Factkeep, so nothing goes there: choose another place",
            ));
        }
        Ok(Some((key, goal)))
    }

    fn leave(&mut self, item: &FactId, key: &Key, spot: Option<Spot>) -> Result<(), Refused> {
        if self.now.insert(item.clone(), spot).is_some() {
            return Err(wrong(
                key,
                "one page is moved or thrown away twice in one commit: keep one change for each",
            ));
        }
        Ok(())
    }

    /// The item that an address or an id names before the commit.
    fn existing(&self, key: &Key) -> Result<FactId, Refused> {
        let found = match FactId::at(key) {
            Some(item) if self.before.spot(&item).is_none() => Found::Nobody,
            Some(item) if self.before.trashed(&item) => Found::Trashed(item),
            Some(item) => Found::Here(item),
            None => self.before.find(key),
        };
        match found {
            Found::Here(item) => Ok(item),
            found => Err(self.gone(key, key, found).unwrap_or_else(|| Refused::Nobody(key.clone()))),
        }
    }

    /// Says where that went which `part` meant, the start of `key`. `None` if nobody ever stood there.
    fn gone(&self, key: &Key, part: &Key, found: Found) -> Option<Refused> {
        match found {
            Found::Moved(item) => {
                let to = format!("{}{}", self.before.address(&item)?, &key.as_str()[part.as_str().len()..]);
                Some(Refused::Left { from: key.clone(), to: Key::known(to) })
            }
            Found::Trashed(_) => Some(Refused::InTrash(part.clone())),
            Found::Unclear => {
                Some(wrong(part, "too many pages stood there to say which one is meant: name it by its id"))
            }
            Found::Here(_) | Found::Nobody => None,
        }
    }

    fn child(&self, parent: &Option<FactId>, name: &Key) -> Option<FactId> {
        let placed = self.placed.get(&(parent.clone(), name.clone())).cloned();
        placed
            .or_else(|| self.before.child(parent, name).filter(|item| !self.now.contains_key(*item)).cloned())
    }

    fn is_shortcut(&self, item: &FactId) -> bool {
        self.new.get(item).map_or_else(|| self.before.tree.shortcut(item).is_some(), Option::is_some)
    }

    fn place(&mut self, item: &FactId, parent: Option<FactId>, name: Key) {
        self.placed.insert((parent.clone(), name.clone()), item.clone());
        self.now.insert(item.clone(), Some(Spot { parent, name, trashed: false }));
    }

    fn add(
        &mut self,
        key: &Key,
        parent: Option<FactId>,
        name: Key,
        to: Option<&'a Key>,
    ) -> Result<FactId, Refused> {
        let item = FactId::begun(self.commit, self.recorded_at, key);
        if self.new.insert(item.clone(), to).is_some() {
            return Err(wrong(
                key,
                "it would get the same id as another new page of this commit: send it once more",
            ));
        }
        self.place(&item, parent, name);
        Ok(item)
    }

    /// The item above `key` after the commit. What is missing there begins as a page without words.
    fn above(&mut self, key: &'a Key, goal: &Goal<'_>) -> Result<Option<FactId>, Refused> {
        let mut parent = None;
        for (end, _) in key.as_str().match_indices('/') {
            let part = Key::known(key.as_str()[..end].into());
            let name = last(&part);
            parent = Some(match self.child(&parent, &name) {
                Some(item) if self.is_shortcut(&item) => {
                    return Err(wrong(
                        key,
                        "nothing stands below a shortcut: use the address of the page it leads to",
                    ));
                }
                Some(item) => item,
                None => {
                    if self.before.standing(&part).is_none() {
                        self.may_begin(key, &part, goal.is_anew())?;
                    } else if matches!(goal, Goal::Move(_)) {
                        // Else it would go below itself, or below a page that leaves.
                        return Err(wrong(
                            key,
                            "the page above it leaves in the same commit: choose another place",
                        ));
                    }
                    let item = self.add(&part, parent, name, None)?;
                    self.implied.insert(item.clone());
                    item
                }
            });
        }
        Ok(parent)
    }

    /// Whether something new may begin at `part`, where nothing stands.
    fn may_begin(&self, key: &Key, part: &Key, is_anew: bool) -> Result<(), Refused> {
        if is_anew {
            return Ok(());
        }
        self.gone(key, part, self.before.find(part)).map_or(Ok(()), Err)
    }

    fn reach(&mut self, key: &'a Key, goal: Goal<'a>, items: &mut [Option<FactId>]) -> Result<(), Refused> {
        let length = key.as_str().len();
        if length > MAX_KEY || key.as_str().split('/').any(|part| part.len() > MAX_PART) {
            return Err(long(key.as_str()));
        }
        let parent = self.above(key, &goal)?;
        let name = last(key);
        if let Some(other) = self.child(&parent, &name) {
            // One commit may make a page and write its first words.
            return match goal {
                Goal::Write { index, .. } if self.new.get(&other) == Some(&None) => {
                    items[index] = Some(other);
                    Ok(())
                }
                _ => Err(Refused::Taken(key.clone())),
            };
        }
        if let Goal::Move(item) = goal {
            self.place(&item, parent, name);
            return Ok(());
        }
        // Who leaves an address in this commit knows of it, so a shortcut may stay behind there.
        if self.before.standing(key).is_none() {
            self.may_begin(key, key, goal.is_anew())?;
        }
        let to = if let Goal::Shortcut { to, .. } = goal { Some(to) } else { None };
        let item = self.add(key, parent, name, to)?;
        if let Goal::Write { index, .. } = goal {
            items[index] = Some(item);
        }
        Ok(())
    }

    /// What can only be said once everything stands. Gives the new shortcuts with what they point to.
    fn settle(&mut self) -> Result<HashMap<FactId, FactId>, Refused> {
        for item in std::mem::take(&mut self.back) {
            let Some(Some(Spot { parent, name, .. })) = self.now.get(&item).cloned() else { continue };
            let key = self.before.address(&item).unwrap_or_else(|| item.address());
            if !parent.as_ref().is_none_or(|parent| self.is_there(parent)) {
                return Err(Refused::InTrash(key));
            }
            if self.child(&parent, &name).is_some() {
                return Err(Refused::Taken(key));
            }
            self.place(&item, parent, name);
        }
        let mut shortcuts = HashMap::new();
        for (item, to) in self.new.iter().filter_map(|(item, to)| Some((item, (*to)?))) {
            let leads = match self.existing(to) {
                Err(Refused::Nobody(_)) => {
                    // Else a shortcut to nothing would make what it leads to.
                    let named = self.standing(to).filter(|item| !self.implied.contains(item));
                    named.ok_or_else(|| Refused::Nobody(to.clone()))?
                }
                found => found?,
            };
            if self.is_shortcut(&leads) {
                return Err(wrong(to, "it is a shortcut itself: name the page that it leads to"));
            }
            shortcuts.insert(item.clone(), leads);
        }
        for item in self.now.keys().filter(|item| !self.new.contains_key(*item)) {
            self.check_length(item)?;
        }
        Ok(shortcuts)
    }

    fn standing(&self, key: &Key) -> Option<FactId> {
        parts(key).try_fold(None, |above, name| self.child(&above, &name).map(Some)).flatten()
    }

    fn spot(&self, item: &FactId) -> Option<&Spot> {
        self.now.get(item).map_or_else(|| self.before.spot(item), Option::as_ref)
    }

    fn line<'b>(&'b self, item: &'b FactId) -> impl Iterator<Item = &'b Spot> {
        std::iter::successors(self.spot(item), |spot| self.spot(spot.parent.as_ref()?)).take(DEEPEST)
    }

    /// Whether an item is in the tree and not in the trash. One goes below another only from the top down, so there is
    /// no circle to run in.
    fn is_there(&self, item: &FactId) -> bool {
        self.line(item).all(|spot| !spot.trashed)
    }

    /// Whether everything below an item that moved still has an address that can be written.
    fn check_length(&self, item: &FactId) -> Result<(), Refused> {
        let mut names: Vec<&str> = self.line(item).map(|spot| spot.name.as_str()).collect();
        names.reverse();
        let address = names.join("/");
        let was = self.before.address(item).map_or(0, |was| was.as_str().len());
        if address.len() <= was {
            return Ok(());
        }
        let mut longest = address.clone();
        let mut open = vec![(item.clone(), address)];
        while let Some((above, address)) = open.pop() {
            for (name, items) in self.before.tree.ever.get(&Some(above.clone())).into_iter().flatten() {
                let stays = |item: &&FactId| {
                    let spot = self.before.spot(item);
                    let is_here =
                        spot.is_some_and(|spot| spot.parent.as_ref() == Some(&above) && spot.name == *name);
                    // One that has an entry of its own is looked at by itself, but not one that is thrown away.
                    is_here && self.now.get(*item).is_none_or(|now| now.as_ref() == spot)
                };
                for item in items.iter().filter(stays) {
                    let address = format!("{address}/{name}");
                    if address.len() > longest.len() {
                        longest.clone_from(&address);
                    }
                    open.push((item.clone(), address));
                }
            }
        }
        if longest.len() > MAX_KEY { Err(long(&longest)) } else { Ok(()) }
    }
}

fn long(address: &str) -> Refused {
    Refused::Long { start: address.chars().take(60).collect(), length: address.len() }
}
