//! The rules for a write that moves a page: who may move what, and what must go along.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    Act, Edge, Expected, FactId, Folder, Key, Mandate, Record, Review, Store, StoreError, Version, Write,
    belongs_to_tasks, check_move, place_of_views, views_of,
};
use factkeep_core::{OnlyPeople, power_of};

use crate::Error;
use crate::asking::is_agent;
use crate::index::is_below;
use crate::shapes::{Role, Who};
use crate::team::{Team, role};

/// What a commit moves.
#[derive(Default)]
pub(crate) struct Moves {
    /// Both addresses of each page: what a scope and a lock are about.
    pub places: Vec<Key>,
    /// The addresses, after the move, of all that says the same as before.
    pub same: BTreeSet<Key>,
    /// What must not have come meanwhile.
    pub unmoved: Vec<Expected>,
}

impl<S: Store> Team<S> {
    /// Refuses a move that this one may not make, or that leaves something of the page behind. The rights to write at
    /// the new address are checked as for every other write.
    pub(crate) async fn moves(&self, who: &Who, writes: &[Write]) -> Result<Moves, Error> {
        let moving: Vec<(&Key, &Write)> =
            writes.iter().filter_map(|write| Some((write.from.as_ref()?, write))).collect();
        if moving.is_empty() {
            return Ok(Moves::default());
        }
        for (from, write) in &moving {
            is_movable(from, &write.key)?;
        }
        let known = self.newest(moving.iter().map(|(from, _)| (*from).clone()).collect()).await?;
        let is_same = |from: &Key, write: &Write| known.get(from).is_some_and(|now| now.fact == write.fact);
        let is_along = |from: &Key| Review::is_review_key(from) || place_of_views(from).is_some();
        let (along, pages): (Vec<_>, Vec<_>) = moving.iter().partition(|(from, _)| is_along(from));
        let went: BTreeMap<&Key, &Key> = pages.iter().map(|(from, write)| (*from, &write.key)).collect();

        // A folder can have views and no page. Then nothing else moves with them.
        let places: BTreeSet<Key> = along.iter().filter_map(|(from, _)| place_of_views(from)).collect();
        let pages_there = self.newest(places).await?;
        let mut moves = Moves::default();
        for (from, write) in along {
            let of = page_of(from);
            if let (Some(place), Some(_)) = (place_of_views(from), place_of_views(&write.key))
                && !pages_there.contains_key(&place)
            {
                moves.places.extend([(*from).clone(), write.key.clone()]);
                moves.unmoved.push(Expected { key: place, version: None });
                continue;
            }
            let to = of.as_ref().and_then(|of| went.get(of)).and_then(|to| beside(from, to));
            if to.as_ref() != Some(&write.key) {
                return Err(Error::Invalid(format!(
                    "`{from}` belongs to a page, so it moves only together with that, to the place beside it: use \
                     `factkeep mv`"
                )));
            }
            if !is_same(from, write) {
                return Err(Error::Invalid(format!(
                    "`{from}` goes along with its page, so it must say what it said: move first, then change it"
                )));
            }
        }
        self.may_move(who, &went).await?;

        for (from, to) in &went {
            moves.places.extend([(*from).clone(), (*to).clone()]);
            let mut own = self.reviews(from).await?;
            // Those of the pages below this one lie there too.
            own.retain(|key| page_of(key).as_ref() == Some(*from));
            let free = (1..).map(|number| Review::comment_key(from, number)).find(|key| !own.contains(key));
            let views = views_of(Some(from));
            let absent = [Some(Review::decision_key(from)), free, Some(views.clone())];
            own.extend(self.newest([views].into()).await?.into_keys());
            if let Some(left) = own.iter().find(|key| !moving.iter().any(|(from, _)| from == key)) {
                return Err(Error::Invalid(format!(
                    "`{left}` belongs to `{from}`, and it would stay behind: move it in the same commit, as `factkeep \
                     mv` does"
                )));
            }
            // A comment or a decision that comes at the same moment would lose its page.
            let absent = absent.into_iter().flatten().filter(|key| !own.contains(key));
            moves.unmoved.extend(absent.map(|key| Expected { key, version: None::<Version> }));
        }
        let same = moving.iter().filter(|(from, write)| is_same(from, write));
        moves.same = same.map(|(_, write)| write.key.clone()).collect();
        Ok(moves)
    }

    /// Only who may approve moves what has a yes, and takes something out of a place that agents work by, or puts it
    /// there. Else anyone could take a rule away, or make one, and nobody would have said yes to it.
    async fn may_move(&self, who: &Who, went: &BTreeMap<&Key, &Key>) -> Result<(), Error> {
        if role(who) >= Role::Approve {
            return Ok(());
        }
        let refuse = |from: &Key, to: &Key, what: &'static str, why: String| {
            if !is_agent(who) {
                return self.may(who, Role::Approve, what);
            }
            Err(StoreError::NotAllowed(format!(
                "{what} needs a person who may approve: `{from}` {why}. Nothing moved. Say in words what should go \
                 where, and ask a person to run `factkeep mv {from} {to}`"
            ))
            .into())
        };
        for (from, to) in went {
            if let Some((place, power)) = [*from, *to].into_iter().find_map(|key| Some((key, power_of(key)?)))
            {
                let why = format!("would leave or enter `{place}`, a place that agents work by");
                return refuse(from, to, power.words(), why);
            }
        }
        // Also an older version that a person approved: it is the one that others still get.
        let decisions: Vec<Key> = went.keys().map(|from| Review::decision_key(from)).collect();
        let said = self.history(&decisions).await?;
        let is_yes = |record: &Record| {
            Review::read(&record.fact).and_then(Result::ok).is_some_and(|said| said.act == Act::Approve)
        };
        match went.iter().zip(said).find(|(_, said)| said.iter().any(is_yes)) {
            Some(((from, to), _)) => {
                refuse(from, to, OnlyPeople::MoveApproved.words(), "has the yes of a person".into())
            }
            None => Ok(()),
        }
    }
}

/// Refuses what no page is, whoever asks.
fn is_movable(from: &Key, to: &Key) -> Result<(), Error> {
    check_move(from, to)?;
    let is_fixed = |key: &Key| {
        belongs_to_tasks(key)
            || *key == Edge::key()
            || FactId::at(key).is_some()
            || key.as_str() == Folder::SCOPE
            || is_below(key, Folder::SCOPE)
            || key.as_str() == Mandate::SCOPE
            || is_below(key, Mandate::SCOPE)
    };
    match [from, to].into_iter().find(|key| is_fixed(key)) {
        Some(key) => Err(Error::Invalid(format!(
            "`{key}` belongs to Factkeep itself, so nothing moves from there or to it: name the address of a page"
        ))),
        // Reviews and views go with their page. All else below `sys` stays.
        None if kind(from) == kind(to) && kind(from) != 3 => Ok(()),
        None => Err(Error::Invalid(format!("`{from}` and `{to}` are no two addresses of a page: name two"))),
    }
}

/// 0 for a page, 1 for what people said about one, 2 for its views, and 3 for all that is ours and never moves.
fn kind(key: &Key) -> u8 {
    match key {
        key if Review::is_review_key(key) => 1,
        key if place_of_views(key).is_some() => 2,
        key if crate::team::is_ours(key) => 3,
        _ => 0,
    }
}

/// The page that a comment, a decision or views belong to.
fn page_of(key: &Key) -> Option<Key> {
    if let Some(page) = place_of_views(key) {
        return Some(page);
    }
    let own = key.as_str().strip_prefix(Review::place().as_str())?.strip_prefix('/')?;
    Key::parse(own.rsplit_once('/')?.0).ok()
}

/// Where this belongs once its page stands at `to`.
fn beside(key: &Key, to: &Key) -> Option<Key> {
    if place_of_views(key).is_some() {
        return Some(views_of(Some(to)));
    }
    Key::parse(&format!("{}/{}", Review::scope(to), key.as_str().rsplit_once('/')?.1)).ok()
}
