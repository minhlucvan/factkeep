//! Copies one scope of a ledger into another store, version by version, over the calls that every store has.
//!
//! It goes one way only. It writes nothing at the ledger, and nothing over what someone else wrote at the edge.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, PoisonError, RwLock};

use factkeep_contract::{
    At, Clock, CommitId, Dependency, Edge, Expected, Fact, Key, Kind, Meant, Page, Record, Status, Store,
    StoreError, Timestamp, Version, Write,
};

use crate::Error;
use crate::error::named;
use crate::replay::{Plan, Step, is_inside, plan};

const PAGE: usize = 1_000;
/// How much later a store may date a commit than the ledger did. Git keeps whole seconds.
const LATER: i64 = 1_000;

/// What an edge is a copy of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Origin {
    /// The address of the server.
    pub ledger: String,
    /// The workspace there.
    pub workspace: String,
    /// This key and everything below it, with the reviews of it.
    pub scope: Key,
}

/// The clock of an edge. It shows the date of the commit that is being copied, so open the edge with it.
#[derive(Clone)]
pub struct Hand(Arc<RwLock<Timestamp>>);

impl Hand {
    /// It stands at this date until it is moved.
    pub fn new(date: Timestamp) -> Self {
        Self(Arc::new(RwLock::new(date)))
    }

    /// The clock to open the store with.
    pub fn clock(&self) -> Clock {
        let hand = Arc::clone(&self.0);
        Arc::new(move || *hand.read().unwrap_or_else(PoisonError::into_inner))
    }

    /// Moves it to this date.
    pub fn set(&self, date: Timestamp) {
        *self.0.write().unwrap_or_else(PoisonError::into_inner) = date;
    }
}

/// What a ledger has and an edge does not have yet.
pub struct Ahead {
    origin: Origin,
    /// How far the edge is. `None` before the first copy.
    pub reached: Option<Edge>,
    /// The last commit of the ledger that was looked at. It may be about something else than the scope.
    pub upto: CommitId,
    /// How many facts will get a version, without the reviews.
    pub facts: usize,
    /// How many of them left the scope since.
    pub left: usize,
    /// The number of commits at the edge.
    made: u64,
    steps: Vec<Step>,
}

impl Ahead {
    /// How many commits will be made.
    pub fn commits(&self) -> usize {
        self.steps.len()
    }
}

/// What a copy did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Copied {
    /// How many commits it made.
    pub commits: usize,
    /// How far the edge is now.
    pub edge: Option<Edge>,
}

/// Looks what an edge misses, and changes nothing. It refuses an edge that is not wholly a copy of this origin.
pub async fn look<L: Store, E: Store>(ledger: &L, edge: &E, origin: &Origin) -> Result<Ahead, Error> {
    let scope = &origin.scope;
    if scope.as_str().split('/').next() == Some("sys") {
        let problem =
            "`sys` is for Factkeep itself: name a scope of your own, and the reviews of it come along";
        return Err(Error::Edge(problem.into()));
    }
    let (made, reached) = match progress(edge).await? {
        Some((made, reached)) => {
            is_same(&reached, origin)?;
            is_only_ours(ledger, edge, made, &reached).await?;
            (made.0, Some(reached))
        }
        None => {
            is_empty(edge).await?;
            (0, None)
        }
    };
    // A copy that stopped within a commit of the ledger brings the rest of it first.
    let rest = reached.as_ref().filter(|reached| reached.left > 0);
    let after = reached.as_ref().map_or(CommitId(0), |reached| reached.commit);
    let after = if rest.is_some() { CommitId(after.0 - 1) } else { after };
    let (upto, pages) = missing(ledger, scope, after).await?;
    let is_empty = !pages.iter().any(|all| all.last().is_some_and(|newest| newest.now().is_within(scope)));
    if reached.is_none() && is_empty {
        let problem = format!("there is no fact in `{scope}` at {}: check the scope", origin.ledger);
        return Err(Error::Edge(problem));
    }
    let Plan { mut steps, facts, left } = plan(scope, pages, after)?;
    if let Some(rest) = rest {
        steps.retain(|step| step.commit > rest.commit || step.left < rest.left);
    }
    // A fact from before there was a rule. Stopping in the middle of a copy would be too late.
    for write in steps.iter().flat_map(|step| &step.writes) {
        if let Err(problem) = write.check() {
            return Err(Error::Edge(format!(
                "`{}` was written before there was a rule against it, and no store takes it now, so nothing was \
                 copied: {problem}. Its old versions keep this name, also if you move it. Copy a smaller scope \
                 without it",
                write.key
            )));
        }
    }
    Ok(Ahead { origin: origin.clone(), facts, left, reached, upto, made, steps })
}

/// Writes what is missing: each commit of the ledger as one commit, and more for a page that comes in, the oldest first, with how far the copy is. So
/// it can stop at any moment. `hand` is the clock that the edge was opened with. `step` hears of each commit.
pub async fn copy<E: Store>(
    edge: &E,
    hand: &Hand,
    ahead: Ahead,
    step: &mut (dyn FnMut(&Edge) + Send),
) -> Result<Copied, Error> {
    let Ahead { origin: Origin { ledger, workspace, scope }, mut reached, mut made, steps, .. } = ahead;
    let count = steps.len();
    for Step { commit, recorded_at, left, by, mut writes, mut expected, mut versions } in steps {
        let progress = Edge {
            ledger: ledger.clone(),
            workspace: workspace.clone(),
            scope: scope.clone(),
            commit,
            recorded_at,
            left,
        };
        writes.push(Write::new(Edge::key(), about(&progress)));
        expected.push(Expected { key: Edge::key(), version: (made > 0).then_some(Version(made)) });
        versions.push(Version(made + 1));
        hand.set(recorded_at);
        let stopped = |problem: String| {
            Error::Edge(format!(
                "commit {} of the server was not copied, and all before it is here: {problem}",
                commit.0
            ))
        };
        let done = edge.commit(writes, expected, by).await.map_err(|error| stopped(error.to_string()))?;
        made += 1;
        if done.commit != CommitId(made) {
            return Err(is_foreign(edge, CommitId(made)).await?);
        }
        let later = done.recorded_at.as_millis() - recorded_at.as_millis();
        if done.versions != versions || !(0..LATER).contains(&later) {
            return Err(Error::Edge(format!(
                "commit {} of the server has another number or date at this edge, so this store cannot hold a copy: \
                 begin a new edge in an empty place, and tell us which store this is",
                commit.0
            )));
        }
        step(&progress);
        reached = Some(progress);
    }
    Ok(Copied { commits: count, edge: reached })
}

/// The fact that says how far a copy is. A person who opens the note sees what it is for.
fn about(progress: &Edge) -> Fact {
    let mut fact = Fact::new(progress.to_value(), Kind::Asserted, Status::Supported);
    fact.text =
        "This is a copy, and only `factkeep edge` writes it. Change the facts on the server.\n".into();
    fact
}

/// The number of the last commit of the copy, and how far it went. `None` if this store is no edge.
async fn progress<E: Store>(edge: &E) -> Result<Option<(CommitId, Edge)>, Error> {
    let all = match edge.history(&[Edge::key()], At::Latest).await {
        Err(StoreError::Unreadable(_)) => {
            return Err(Error::Edge(format!(
                "someone changed `{}` at this edge, and it cannot be read now. Undo that change if it is not \
                 committed. Else begin a new edge in an empty place",
                Edge::key()
            )));
        }
        all => all?.pop().unwrap_or_default(),
    };
    // Each commit of a copy writes one version of it, from the first commit on.
    for (record, number) in all.iter().zip(1..) {
        if record.commit != CommitId(number) {
            return Err(is_foreign(edge, CommitId(number)).await?);
        }
    }
    let Some(last) = all.last() else { return Ok(None) };
    match Edge::read(&last.fact) {
        Some(Ok(reached))
            if (0..LATER).contains(&(last.recorded_at.as_millis() - reached.recorded_at.as_millis())) =>
        {
            Ok(Some((last.commit, reached)))
        }
        // The copy never writes this.
        _ => Err(is_foreign(edge, last.commit).await?),
    }
}

fn is_same(reached: &Edge, origin: &Origin) -> Result<(), Error> {
    let Edge { ledger, workspace, scope, .. } = reached;
    if (ledger, workspace, scope) == (&origin.ledger, &origin.workspace, &origin.scope) {
        return Ok(());
    }
    Err(Error::Edge(format!(
        "this edge is a copy of `{scope}` in the workspace {workspace} at {ledger}, and stays one. You asked for \
         `{}` in {} at {}: give that another place",
        origin.scope, origin.workspace, origin.ledger
    )))
}

/// Refuses a store that holds anything. Even a commit without a fact would give every copied fact a later date.
async fn is_empty<E: Store>(edge: &E) -> Result<(), Error> {
    let first = || Page { after: None, limit: 1 };
    if let Some(key) = edge.scan(None, first(), At::Latest).await?.first() {
        return Err(Error::Edge(format!(
            "this place holds facts of its own, such as `{key}`, and is no copy: name an empty place"
        )));
    }
    if has(edge, CommitId(1)).await? {
        return Err(Error::Edge(
            "this place already has commits, and no fact can have an earlier date than they have: name an empty \
             place. For Git that is a branch without a commit"
                .into(),
        ));
    }
    Ok(())
}

async fn has<S: Store>(store: &S, commit: CommitId) -> Result<bool, StoreError> {
    match store.scan(None, Page { after: None, limit: 1 }, At::Commit(commit)).await {
        Ok(_) => Ok(true),
        Err(StoreError::UnknownCommit(_)) => Ok(false),
        Err(error) => Err(error),
    }
}

/// Checks that nobody else wrote at the edge, and that its last commit is still what the ledger has.
async fn is_only_ours<L: Store, E: Store>(
    ledger: &L,
    edge: &E,
    made: CommitId,
    reached: &Edge,
) -> Result<(), Error> {
    let next = CommitId(made.0 + 1);
    if has(edge, next).await? {
        return Err(is_foreign(edge, next).await?);
    }
    let new = edge.changed(CommitId(made.0 - 1), usize::MAX).await?;
    let later = new.records.iter().filter(|record| record.commit > made).map(|record| &record.key);
    let mut edited: Vec<Key> = later.chain(new.unreadable.iter().map(|bad| &bad.key)).cloned().collect();
    edited.extend(gone_since(edge, made).await?);
    if let Some(facts) = named(&edited) {
        return Err(Error::Edge(format!(
            "someone changed {facts} at this edge, and that is not committed. Nothing was copied. Undo the change, or \
             keep it on another branch, and copy again"
        )));
    }
    let ours: Vec<&Record> = new.records.iter().filter(|record| record.key != Edge::key()).collect();
    if ours.is_empty() {
        // The copy never makes a commit without a fact.
        return Err(is_foreign(edge, made).await?);
    }
    if are_there(ledger, &ours, reached).await? {
        return Ok(());
    }
    Err(Error::Edge(format!(
        "commit {} of {} is not what it was when it was copied. Was the server set up again from a backup? Nothing was \
         copied. Begin a new edge in an empty place",
        reached.commit.0, reached.ledger
    )))
}

/// Whether the ledger has each of these versions, of a page that changed or moved in the commit that was copied last.
async fn are_there<L: Store>(ledger: &L, ours: &[&Record], reached: &Edge) -> Result<bool, Error> {
    let at = At::Commit(reached.commit);
    let history = async |names: Vec<Key>| match ledger.history(&names, at).await {
        Err(StoreError::UnknownCommit(_)) => Ok(names.iter().map(|_| Vec::new()).collect()),
        there => there.map_err(away),
    };
    // One that left the scope stands under its id here.
    let name = |record: &&Record| {
        Edge::id_outside(&reached.scope, &record.key).map_or_else(|| record.key.clone(), |id| id.address())
    };
    let names: Vec<Key> = ours.iter().map(name).collect();
    let mut there: Vec<Vec<Record>> = history(names.clone()).await?;
    // While a page comes in, it stands at an old address, and another page can stand there at the ledger.
    let mut others = Vec::new();
    for (place, (ours, name)) in ours.iter().zip(names).enumerate() {
        let link = Dependency { key: name, version: ours.version };
        if let Some(Meant::Other(id)) =
            there.get(place).and_then(|all| all.last()).map(|now| now.meant_by(&link))
        {
            others.push((place, id.address()));
        }
    }
    if !others.is_empty() {
        let (places, names): (Vec<usize>, Vec<Key>) = others.into_iter().unzip();
        for (place, all) in places.into_iter().zip(history(names).await?) {
            there[place] = all;
        }
    }
    let same = |(here, there): (&&Record, &Vec<Record>)| {
        let moment = (reached.commit, reached.recorded_at);
        let has_it = there
            .iter()
            .any(|there| (there.version, &there.fact, &there.by) == (here.version, &here.fact, &here.by));
        let moves = there.iter().flat_map(|there| &there.addresses).map(|left| (left.commit, left.moved_at));
        has_it
            && there
                .iter()
                .map(|there| (there.commit, there.recorded_at))
                .chain(moves)
                .any(|one| one == moment)
    };
    Ok(there.len() == ours.len() && ours.iter().zip(&there).all(same))
}

/// Says that this commit, and what came after it, is not of the copy.
async fn is_foreign<E: Store>(edge: &E, commit: CommitId) -> Result<Error, Error> {
    let before = CommitId(commit.0 - 1);
    let new = edge.changed(before, usize::MAX).await?;
    let mut facts: BTreeSet<Key> = new.records.into_iter().map(|record| record.key).collect();
    facts.extend(new.unreadable.into_iter().map(|bad| bad.key));
    facts.extend(gone_since(edge, before).await?);
    facts.remove(&Edge::key());
    Ok(Error::Foreign { commit, name: None, facts: facts.into_iter().collect() })
}

/// The facts that are no longer there. A store does not name them among those that changed.
async fn gone_since<E: Store>(edge: &E, commit: CommitId) -> Result<Vec<Key>, StoreError> {
    let now: BTreeSet<Key> = keys(edge, At::Latest).await?.into_iter().collect();
    let mut before = keys(edge, At::Commit(commit)).await?;
    before.retain(|key| !now.contains(key));
    Ok(before)
}

async fn keys<S: Store>(store: &S, at: At) -> Result<Vec<Key>, StoreError> {
    let mut all: Vec<Key> = Vec::new();
    loop {
        let page = Page { after: all.last().cloned(), limit: PAGE };
        let found = store.scan(None, page, at).await?;
        if found.is_empty() {
            return Ok(all);
        }
        all.extend(found);
    }
}

/// Every version of each page that changed or moved after this commit and is or was in the scope, up to one moment of the
/// ledger. The reviews are among them.
async fn missing<L: Store>(
    ledger: &L,
    scope: &Key,
    after: CommitId,
) -> Result<(CommitId, Vec<Vec<Record>>), Error> {
    let inside = |key: &Key| is_inside(scope, key);
    let mut keys = BTreeSet::new();
    let mut upto = after;
    // Each part names a fact at its newest commit only. One that changes meanwhile moves to a later part, so the
    // moment is that of the last part, when nothing is left to name.
    loop {
        let part = ledger.changed(upto, PAGE).await.map_err(away)?;
        let bad: Vec<_> = part.unreadable.into_iter().filter(|bad| inside(&bad.key)).collect();
        if !bad.is_empty() {
            return Err(StoreError::Unreadable(bad).into());
        }
        let is_ours = |record: &Record| {
            inside(&record.key) || record.addresses.iter().any(|left| inside(&left.key) || inside(&left.to))
        };
        keys.extend(part.records.into_iter().filter(is_ours).map(|record| {
            // By its id it stays the same page, whatever happens at its address meanwhile.
            record.id.filter(|_| !record.addresses.is_empty()).map_or(record.key, |id| id.address())
        }));
        upto = part.upto;
        if part.upto >= part.last {
            break;
        }
    }
    let keys: Vec<Key> = keys.into_iter().collect();
    if keys.is_empty() {
        return Ok((upto, Vec::new()));
    }
    // A page that moved between two parts was named twice.
    let mut pages: BTreeMap<Key, Vec<Record>> = BTreeMap::new();
    for all in ledger.history(&keys, At::Commit(upto)).await.map_err(away)? {
        if let Some(newest) = all.last() {
            pages.insert(newest.now().clone(), all);
        }
    }
    Ok((upto, pages.into_values().collect()))
}

fn away(error: StoreError) -> Error {
    match error {
        StoreError::Backend(problem) => Error::Away(problem),
        error => error.into(),
    }
}
