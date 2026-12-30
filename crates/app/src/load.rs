//! Reads everything an answer needs, all from one moment.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{
    Act, At, CommitId, Dependency, Drafted, Edge, Fact, FactId, Key, Kind, Meant, Page, Recipe, Record,
    Review, Ruling, Status, Store, StoreError, Unreadable, Value, Version, is_kept,
};
use factkeep_core::{Sources, Standing, about, accepts_at, review, standing, versions_public_among};

use crate::{Decision, Error, Facts, Finding, Reason, Seen, UnderMandate, View};

const PAGE: usize = 1_000;
const READINGS: usize = 10;
/// How many histories are read at once, where somebody counts how many versions they are.
const HISTORIES: usize = 300;

/// Which facts to start from. Everything they rest on is loaded too.
#[derive(Clone, Copy)]
pub(crate) enum Wanted<'a> {
    Keys(&'a [Key]),
    Scope(Option<&'a Key>),
    /// Every fact but those that Factkeep keeps for itself.
    Theirs,
    /// These facts as a list shows them, as of a commit. Nobody asked for one by its key.
    Rows(&'a [Key], CommitId),
}

impl<'a> Wanted<'a> {
    /// What an answer about a scope is about. Factkeep's own facts are in it only if the scope names them.
    pub fn about(scope: Option<&'a Key>) -> Self {
        scope.map_or(Self::Theirs, |scope| Self::Scope(Some(scope)))
    }
}

/// The versions that were read of each fact, oldest first, by the address where it stands.
type Versions = BTreeMap<Key, Vec<Record>>;

/// One reading of the store.
#[derive(PartialEq)]
struct Read {
    versions: Versions,
    unreadable: BTreeMap<Key, String>,
    /// What people decided about them, and what they said with it.
    decisions: Versions,
    /// If this store is a copy, the scope that it has. It is looked up only if a source is missing.
    copied: Option<Key>,
}

/// What was read, and what each name led to: the address of now, or `None` if nothing is there.
#[derive(Default)]
struct Found {
    versions: Versions,
    unreadable: BTreeMap<Key, String>,
    names: BTreeMap<Key, Option<Key>>,
}

pub(crate) struct Loaded {
    /// Every fact the view shows, among those asked for, those below them, and the decisions about them.
    pub facts: BTreeMap<Key, Seen>,
    /// Every version that was read and that the view shows. Without `history`, a view that needs no older ones reads only
    /// the newest.
    pub versions: Versions,
    /// The facts that cannot be read, and why. None of them was asked for by its key.
    pub unreadable: BTreeMap<Key, String>,
    /// In a view of what was public, the facts that the reader may not read, with what was decided about them. None of them
    /// is in `facts`.
    pub closed: BTreeSet<FactId>,
    /// The addresses that these facts left, and where each of them leads.
    left: BTreeMap<Key, Key>,
    copied: Option<Key>,
    /// The sources that a copy does not have, as far as it knows them.
    outside: Vec<Record>,
}

/// Whether a copy of this scope never has this key.
fn outside(copied: Option<&Key>, key: &Key) -> bool {
    copied.is_some_and(|scope| !key.is_within(scope) && !is_kept(key))
}

impl Loaded {
    /// The fact that a name leads to: its address, one that it left, or its id.
    pub fn find(&self, name: &Key) -> Option<&Seen> {
        if let Some(id) = FactId::at(name) {
            return self.facts.values().find(|seen| seen.record.id.as_ref() == Some(&id));
        }
        self.facts.get(name).or_else(|| self.facts.get(self.left.get(name)?))
    }

    /// Whether this store is a copy of one scope, and the source lies outside it or left it.
    pub fn is_outside(&self, link: &Dependency) -> bool {
        outside(self.copied.as_ref(), &link.key)
            || Sources::new(self.outside.iter().collect()).nearest(link).is_some()
    }

    /// The facts in a scope that cannot be read, as findings.
    pub fn unreadable(&self, scope: Option<&Key>) -> Vec<Finding> {
        let inside = self.unreadable.iter().filter(|(key, _)| scope.is_none_or(|scope| key.is_within(scope)));
        let finding = |(key, problem): (&Key, &String)| Finding {
            key: key.clone(),
            reasons: vec![Reason::Unreadable { problem: problem.clone() }],
        };
        inside.map(finding).collect()
    }
}

impl<S: Store> Facts<S> {
    /// Loads facts with their reasons, judged `within_days` from now.
    ///
    /// The store may change between two reads. Versions only grow, so if two readings in a row are equal, all of
    /// it was in the store together at the moment between them.
    pub(crate) async fn load(
        &self,
        wanted: Wanted<'_>,
        history: bool,
        within_days: u32,
    ) -> Result<Loaded, Error> {
        let read = self.settled(wanted, history).await?;
        self.judge(read, within_days, |_| true)
    }

    /// Loads every fact but those that Factkeep keeps for itself, for one reader. In a view of what was public, a fact that
    /// they may not read takes no address from one that they may.
    ///
    /// **Facts that they may not read can still be among these.** Whoever asks leaves them out.
    pub(crate) async fn load_for(&self, may_read: impl Fn(&Record) -> bool) -> Result<Loaded, Error> {
        let read = self.settled(Wanted::Theirs, false).await?;
        self.judge(read, 0, may_read)
    }

    async fn settled(&self, wanted: Wanted<'_>, history: bool) -> Result<Read, Error> {
        let mut before = self.read(wanted, history).await?;
        if let Wanted::Rows(..) = wanted {
            // What was there by a commit never changes, so it is of one moment.
            return Ok(before);
        }
        for _ in 1..READINGS {
            let now = self.read(wanted, history).await?;
            if now == before {
                return Ok(now);
            }
            before = now;
        }
        Err(Error::Busy)
    }

    async fn read(&self, wanted: Wanted<'_>, history: bool) -> Result<Read, Error> {
        let (at, history) = match self.view {
            View::Latest => (At::Latest, history),
            View::AsOf(date) => (At::Time(date), history),
            // The rule must see every version, whenever it was recorded.
            View::PublicBy(_) => (At::Latest, true),
        };
        let at = if let Wanted::Rows(_, upto) = wanted { At::Commit(upto) } else { at };
        let next: BTreeSet<Key> = match wanted {
            Wanted::Keys(keys) | Wanted::Rows(keys, _) => keys.iter().cloned().collect(),
            Wanted::Scope(Some(scope)) if matches!(self.view, View::PublicBy(_)) => {
                self.were_in(scope, at).await?
            }
            Wanted::Scope(scope) => self.scan(scope, at).await?.into_iter().collect(),
            Wanted::Theirs => self.scan(None, at).await?.into_iter().filter(|key| !is_kept(key)).collect(),
        };
        let asked = if let Wanted::Keys(keys) = wanted { keys } else { &[] };
        let Found { versions, unreadable, names } = self.with_sources(next, asked, at, history).await?;
        let named: BTreeSet<&Key> = asked.iter().filter_map(|key| names.get(key)?.as_ref()).collect();
        let decisions = self.decisions(&versions, &named, at, history).await?;
        let may_be_copy = names.values().any(Option::is_none) || versions.keys().any(Edge::may_be_outside);
        let copied = if may_be_copy { self.edge().await?.map(|edge| edge.scope) } else { None };
        Ok(Read { versions, unreadable, decisions, copied })
    }

    /// Every version of these facts that the view may ask for, and in a view of what was public also of all that they rest
    /// on. With how many of these facts it counted. `None` if they are more than `most`: then it stopped, and nobody gets a
    /// part.
    ///
    /// **Only what the view shows counts.** A version from after its day would tell what came later.
    ///
    /// **What they rest on is never counted,** because it can be hidden from whoever looks, and a limit would tell of it.
    ///
    /// A fact that cannot be read is not there. Whoever asks looks for those that they need. `closed` are those that whoever
    /// looks may not read.
    pub(crate) async fn histories(
        &self,
        facts: &BTreeSet<Key>,
        most: usize,
        closed: &BTreeSet<FactId>,
    ) -> Result<Option<(Versions, usize)>, Error> {
        let at = if let View::AsOf(date) = self.view { At::Time(date) } else { At::Latest };
        let keys: Vec<Key> = facts.iter().cloned().collect();
        let mut all = Versions::new();
        let mut counted = 0;
        for some in keys.chunks(HISTORIES) {
            if let View::PublicBy(date) = self.view {
                let found = self.with_sources(some.iter().cloned().collect(), &[], at, true).await?;
                let asked = some.iter().filter_map(|name| found.names.get(name)?.as_ref());
                let asked: BTreeSet<&Key> = asked.collect();
                // A fact that nobody recorded yet has no id, and never moved either.
                let of =
                    |record: &Record| (record.id.clone(), record.id.is_none().then(|| record.key.clone()));
                let asked = asked.iter().filter_map(|now| found.versions.get(*now)?.last());
                let asked: BTreeSet<_> = asked.map(of).collect();
                let records: Vec<Record> = found.versions.values().flatten().cloned().collect();
                let shown = versions_public_among(&records, date, closed);
                counted += shown.iter().filter(|record| asked.contains(&of(record))).count();
                all.extend(found.versions);
            } else {
                let found = self.readable(some.to_vec(), at, true).await?;
                counted += found.values().map(Vec::len).sum::<usize>();
                all.extend(found);
            }
            if counted > most {
                return Ok(None);
            }
        }
        Ok(Some((all, counted)))
    }

    /// Reads these facts and all below them. A link can name an address that its fact left, and another fact can stand there
    /// now, so each link is followed to the fact that it means.
    async fn with_sources(
        &self,
        mut next: BTreeSet<Key>,
        asked: &[Key],
        at: At,
        history: bool,
    ) -> Result<Found, Error> {
        let is_public = matches!(self.view, View::PublicBy(_));
        let mut found = Found::default();
        while !next.is_empty() {
            let keys: Vec<Key> = std::mem::take(&mut next).into_iter().collect();
            match self.versions(&keys, at, history).await {
                Ok(all) => {
                    for (name, versions) in keys.into_iter().zip(all) {
                        let now = versions.last().map(|newest| newest.now().clone());
                        found.names.insert(name, now.clone());
                        if let Some(now) = now {
                            found.versions.insert(now, versions);
                        }
                    }
                }
                // The date of a bad fact is unknown, so naming it could show it too early.
                Err(StoreError::Unreadable(_)) if is_public => {
                    let problem = "a fact cannot be read, so nobody can tell what was public: \
                                   run `factkeep check` without a past date to see which";
                    return Err(Error::Invalid(problem.into()));
                }
                Err(StoreError::Unreadable(bad)) if !bad.is_empty() => {
                    let names = self.leading_to(&bad, &keys, at).await?;
                    if names.iter().any(|name| asked.contains(name)) {
                        return Err(StoreError::Unreadable(bad).into());
                    }
                    found.unreadable.extend(bad.into_iter().map(|bad| (bad.key, bad.problem)));
                    next = keys.into_iter().filter(|key| !names.contains(key)).collect();
                    continue;
                }
                Err(error) => return Err(error.into()),
            }
            let unseen = |name: &Key| !found.names.contains_key(name) && !found.unreadable.contains_key(name);
            // Such a view names in a recipe only what it shows, so it must know of that too.
            let recipes = || {
                found.versions.values().flatten().filter_map(|one| one.made.as_ref()).filter(|_| is_public)
            };
            let runs = recipes()
                .filter_map(|made| if let Recipe::Step { run, .. } = made { Some(run) } else { None });
            next.extend(runs.filter(|run| unseen(run)).cloned());
            let links = found.versions.values().flatten().flat_map(|record| &record.fact.rests_on);
            for link in links.chain(recipes().filter_map(Recipe::names)) {
                let there = found.names.get(&link.key).and_then(Option::as_ref);
                let newest = there.and_then(|now| found.versions.get(now)?.last());
                let name = match newest.map(|newest| newest.meant_by(link)) {
                    Some(Meant::Other(id)) => id.address(),
                    _ => link.key.clone(),
                };
                if unseen(&name) {
                    next.insert(name);
                }
            }
            if is_public {
                // By that date, another fact may have stood where one of these stands now.
                let newest = found.versions.values().filter_map(|all| all.last());
                let before = newest.flat_map(|newest| &newest.before).map(|before| before.id.address());
                next.extend(before.filter(unseen));
            }
        }
        Ok(found)
    }

    /// Those of these names that lead to a fact that cannot be read. A store names it by its address of now.
    async fn leading_to(&self, bad: &[Unreadable], names: &[Key], at: At) -> Result<Vec<Key>, StoreError> {
        let is_bad = |name: &&Key| bad.iter().any(|one| one.key == **name);
        let found: Vec<Key> = names.iter().filter(is_bad).cloned().collect();
        if !found.is_empty() {
            return Ok(found);
        }
        let mut found = Vec::new();
        for name in names {
            match self.store.get_many(std::slice::from_ref(name), at).await {
                Err(StoreError::Unreadable(_)) => found.push(name.clone()),
                read => drop(read?),
            }
        }
        if found.is_empty() { Err(StoreError::Unreadable(bad.to_vec())) } else { Ok(found) }
    }

    /// Everything that stands in this scope or left it. A list has only the addresses of now, and by an earlier date a fact
    /// may have stood here that is elsewhere today.
    ///
    /// One elsewhere that cannot be read is passed over, because nobody can tell where it stood.
    async fn were_in(&self, scope: &Key, at: At) -> Result<BTreeSet<Key>, Error> {
        let inside: BTreeSet<Key> = self.scan(Some(scope), at).await?.into_iter().collect();
        let elsewhere = self.scan(None, at).await?.into_iter().filter(|key| !inside.contains(key)).collect();
        let elsewhere = self.readable(elsewhere, at, false).await?.into_iter();
        let was_here = |all: &Vec<Record>| {
            all.iter().flat_map(|one| &one.addresses).any(|left| left.key.is_within(scope))
        };
        let left = elsewhere.filter(|(_, all)| was_here(all)).map(|(key, _)| key);
        Ok(left.chain(inside.iter().cloned()).collect())
    }

    /// What this store is a copy of, as far as the view shows it. `None` for a store that is no copy.
    pub(crate) async fn edge(&self) -> Result<Option<Edge>, Error> {
        let at = if let View::AsOf(date) = self.view { At::Time(date) } else { At::Latest };
        let found = match self.store.get_many(&[Edge::key()], at).await {
            // Someone wrote over it. The next copy says so, and the facts can still be read.
            Err(StoreError::Unreadable(_)) => None,
            found => found?.pop().flatten(),
        };
        Ok(found.and_then(|record| Edge::read(&record.fact)?.ok()))
    }

    /// The decisions about these facts, and what mandates said. One that cannot be read decides nothing. The words of a
    /// refusal come with it. Those of an approval come only for the facts that were `named`, because a list may hold thousands that are
    /// approved, and each would be one more look into the store.
    async fn decisions(
        &self,
        about: &Versions,
        named: &BTreeSet<&Key>,
        at: At,
        history: bool,
    ) -> Result<Versions, Error> {
        // Most stores have none, and then no fact needs a second look.
        let first = Page::first(1);
        if self.store.scan(Some(&Review::place()), first, at).await?.is_empty() {
            return Ok(Versions::new());
        }
        let theirs = about.keys().filter(|key| can_be_decided(key));
        let mut keys: Vec<Key> = theirs
            .flat_map(|key| [Review::decision_key(key), Ruling::key(key)])
            .filter(|key| !about.contains_key(key))
            .collect();
        let mut decisions = self.readable(std::mem::take(&mut keys), at, history).await?;
        if !history {
            let hidden = hidden_decisions(about, &decisions);
            decisions.extend(self.readable(hidden, at, true).await?);
        }
        if matches!(self.view, View::PublicBy(_)) {
            // What a mandate said rests on it and on what it compared, and has a public date only with those.
            let said = decisions.values().flatten().filter(|record| Ruling::about(&record.key).is_some());
            let links = said.flat_map(|record| &record.fact.rests_on).map(|link| link.key.clone());
            let below =
                links.filter(|key| !about.contains_key(key) && !decisions.contains_key(key)).collect();
            let below = self.with_sources(below, &[], at, history).await?.versions;
            decisions.extend(below.into_iter().filter(|(key, _)| !about.contains_key(key)));
        }
        let has_words = |page: &&Key| {
            let said = decisions.get(&Review::decision_key(page)).into_iter().flatten();
            said.filter_map(act).any(|act| match act {
                Act::Refuse => true,
                Act::Approve | Act::LetOn => named.contains(*page),
                Act::Comment | Act::TakeBack => false,
            })
        };
        let with_words: Vec<&Key> =
            about.keys().filter(|key| can_be_decided(key)).filter(has_words).collect();
        for key in with_words {
            let scope = Review::scope(key);
            // Those of the facts below this one lie there too, and nobody asked for their words.
            let is_own =
                |key: &Key| key.as_str().rsplit_once('/').is_some_and(|(of, _)| of == scope.as_str());
            keys.extend(self.scan(Some(&scope), at).await?.into_iter().filter(is_own));
        }
        keys.retain(|key| !decisions.contains_key(key));
        decisions.extend(self.readable(keys, at, history).await?);
        Ok(decisions)
    }

    /// Those of these facts that can be read, each by its address of now.
    async fn readable(&self, mut keys: Vec<Key>, at: At, history: bool) -> Result<Versions, Error> {
        while !keys.is_empty() {
            match self.versions(&keys, at, history).await {
                Ok(found) => {
                    let now = |all: Vec<Record>| Some((all.last()?.now().clone(), all));
                    return Ok(found.into_iter().filter_map(now).collect());
                }
                Err(StoreError::Unreadable(bad)) if bad.iter().any(|bad| keys.contains(&bad.key)) => {
                    keys.retain(|key| !bad.iter().any(|bad| bad.key == *key));
                }
                Err(error) => return Err(error.into()),
            }
        }
        Ok(Versions::new())
    }

    /// Every version of each fact, or only the newest.
    async fn versions(&self, keys: &[Key], at: At, history: bool) -> Result<Vec<Vec<Record>>, StoreError> {
        if history {
            return self.store.history(keys, at).await;
        }
        let found = self.store.get_many(keys, at).await?;
        Ok(found.into_iter().map(|one| one.into_iter().collect()).collect())
    }

    async fn scan(&self, scope: Option<&Key>, at: At) -> Result<Vec<Key>, StoreError> {
        let mut keys: Vec<Key> = Vec::new();
        loop {
            let page = Page::next(keys.last().cloned(), PAGE);
            let found = self.store.scan(scope, page, at).await?;
            if found.is_empty() {
                return Ok(keys);
            }
            keys.extend(found);
        }
    }

    fn judge(
        &self,
        read: Read,
        within_days: u32,
        may_read: impl Fn(&Record) -> bool,
    ) -> Result<Loaded, Error> {
        let Read { versions, unreadable, decisions, copied } = read;
        let others = || decisions.iter().filter(|(key, _)| !versions.contains_key(*key)).map(|(_, all)| all);
        let all = || versions.values().chain(others());
        let mut closed = BTreeSet::new();
        let public = if let View::PublicBy(date) = self.view {
            closed = closed_to(&versions, &decisions, may_read);
            let every: Vec<Record> = all().flatten().cloned().collect();
            let mut public = Versions::new();
            for record in versions_public_among(&every, date, &closed) {
                public.entry(record.key.clone()).or_default().push(record);
            }
            Some(public)
        } else {
            None
        };
        // In a history, each version has the key where it was written.
        let newest =
            |all: &Vec<Record>| all.last().map(|last| Record { key: last.now().clone(), ..last.clone() });
        let shown: Vec<Record> = match &public {
            Some(public) => public.values().filter_map(newest).collect(),
            None => all().filter_map(newest).collect(),
        };
        // A copy keeps what it has of a page that left the scope, and shows it only as of before.
        let has_left =
            |one: &Record| copied.as_ref().is_some_and(|scope| Edge::id_outside(scope, &one.key).is_some());
        let (gone, shown): (Vec<Record>, Vec<Record>) = shown.into_iter().partition(has_left);
        let said = |key: &Key| match &public {
            Some(public) => public.get(key),
            None => decisions.get(key).or_else(|| versions.get(key)),
        };
        let mut decided = decided(&shown, said);
        let mut ruled = ruled(&shown, said);
        let outside = sources_outside(&shown, gone, copied.as_ref());
        let known = [&shown[..], &outside].concat();
        let all_known = Sources::new(known.iter().collect());
        let mut reasons: BTreeMap<Key, Vec<Reason>> = review(&known, self.horizon(within_days)?)
            .into_iter()
            .map(|finding| (finding.key, finding.reasons.into_iter().map(Reason::from).collect()))
            .collect();
        let here = shown.len();
        let seen = |record: Record| {
            let mut reasons = reasons.remove(&record.key).unwrap_or_default();
            let decision = decided.remove(&record.key);
            // Whatever a mandate said, a person has the last word.
            let ruling = ruled.remove(&record.key);
            let is_refused = decision.as_ref().is_some_and(|decision| decision.act == Act::Refuse);
            let (accepted, held) = match ruling {
                Some(ruling) if ruling.accepted => ((!is_refused).then_some(ruling), None),
                held => (None, held.filter(|_| decision.is_none())),
            };
            // Someone still has to sign what a person only let on.
            if decision.as_ref().is_some_and(|said| said.act != Act::LetOn) || accepted.is_some() {
                reasons.retain(|reason| *reason != Reason::Proposed);
            }
            let retired = matches!(record.fact.status, Status::Wrong | Status::Superseded);
            if let Some(Decision { act: Act::Refuse, by, why }) = decision.as_ref().filter(|_| !retired) {
                reasons.push(Reason::Refused { by: by.clone(), why: why.clone() });
            }
            let sources = record.fact.rests_on.iter();
            let is_outside = |link: &&Dependency| all_known.nearest(link).is_some_and(|place| place >= here);
            let not_here = sources.filter(is_outside).cloned().collect();
            let (accepted, held) = (accepted.map(UnderMandate::from), held.map(UnderMandate::from));
            (record.key.clone(), Seen { record, reasons, not_here, decision, accepted, held })
        };
        let left = left(&shown);
        let facts = shown.into_iter().map(seen).collect();
        Ok(Loaded { facts, versions: public.unwrap_or(versions), unreadable, closed, left, copied, outside })
    }

    fn horizon(&self, days: u32) -> Result<factkeep_contract::Timestamp, Error> {
        let millis = self.now().as_millis().saturating_add(i64::from(days) * 86_400_000);
        factkeep_contract::Timestamp::from_millis(millis)
            .map_err(|_| Error::Invalid(format!("{days} days from now is too far: ask for fewer")))
    }
}

/// The facts that a reader may not read, and what was decided and said about them: that stood where they stood.
fn closed_to(
    versions: &Versions,
    decisions: &Versions,
    may_read: impl Fn(&Record) -> bool,
) -> BTreeSet<FactId> {
    let id = |all: &Vec<Record>| all.last().and_then(|newest| newest.id.clone());
    let is_closed = |(key, all): &(&Key, &Vec<Record>)| {
        all.last().is_some_and(|newest| !may_read(&Record { key: (*key).clone(), ..newest.clone() }))
    };
    let closed: BTreeMap<&Key, &Vec<Record>> = versions.iter().filter(is_closed).collect();
    let is_about = |(key, _): &(&Key, &Vec<Record>)| {
        let of =
            Ruling::about(key).or_else(|| Review::decides(key)).or_else(|| Some(Review::comments_on(key)?.0));
        of.is_some_and(|of| closed.contains_key(&of))
    };
    let about = decisions.iter().filter(is_about).filter_map(|(_, all)| id(all));
    closed.values().filter_map(|all| id(all)).chain(about).collect()
}

/// The addresses that these facts left, and where each leads: to the one that left it last.
fn left(shown: &[Record]) -> BTreeMap<Key, Key> {
    let mut last: BTreeMap<&Key, (CommitId, &Key)> = BTreeMap::new();
    for record in shown {
        for address in &record.addresses {
            let one = (address.commit, &record.key);
            last.entry(&address.key).and_modify(|known| *known = one.max(*known)).or_insert(one);
        }
    }
    last.into_iter().map(|(left, (_, now))| (left.clone(), now.clone())).collect()
}

/// The sources that a copy cannot have, at the newest version that a fact here rests on. That one was there, so only
/// who rests on an older one is known to be behind.
fn sources_outside(shown: &[Record], gone: Vec<Record>, copied: Option<&Key>) -> Vec<Record> {
    if copied.is_none() {
        return Vec::new();
    }
    let here = Sources::new(shown.iter().chain(&gone).collect());
    let mut newest: BTreeMap<&Key, (Version, &Record)> = BTreeMap::new();
    for record in shown {
        for link in &record.fact.rests_on {
            if outside(copied, &link.key) && here.nearest(link).is_none() {
                let one = (link.version, record);
                let known = newest.entry(&link.key).or_insert(one);
                if known.0 < link.version {
                    *known = one;
                }
            }
        }
    }
    let stand_in = |(key, (version, record)): (&Key, (Version, &Record))| Record {
        id: None,
        key: key.clone(),
        version,
        addresses: Vec::new(),
        before: Vec::new(),
        fact: Fact::new(Value::Null, Kind::Asserted, Status::Supported),
        ..record.clone()
    };
    let blank = || Fact::new(Value::Null, Kind::Asserted, Status::Supported);
    let mut all: Vec<Record> = newest.into_iter().map(stand_in).collect();
    all.extend(gone.into_iter().map(|one| Record { fact: blank(), ..one }));
    all
}

fn act(record: &Record) -> Option<Act> {
    Review::read(&record.fact).and_then(Result::ok).map(|review| review.act)
}

/// Whether people decide about it. Of all that Factkeep keeps for itself, that is only a draft.
fn can_be_decided(key: &Key) -> bool {
    !is_kept(key) || Drafted::task(key).is_some()
}

/// The keys of decisions whose newest record says nothing about the newest version of their fact, though an earlier one
/// may. A decision is never older than its version, so most facts that changed after a decision need no second look.
fn hidden_decisions(about: &Versions, decisions: &Versions) -> Vec<Key> {
    let hidden = |(key, versions): (&Key, &Vec<Record>)| {
        let decision_key = Review::decision_key(key);
        let record = versions.last()?;
        let newest = decisions.get(&decision_key).or_else(|| about.get(&decision_key))?.last()?;
        let decides = matches!(act(newest), Some(Act::Approve | Act::LetOn | Act::Refuse))
            && newest.fact.rests_on.iter().any(|link| is_this(record, link));
        (!decides && newest.version > Version(1) && newest.commit >= record.commit).then_some(decision_key)
    };
    about.iter().filter(|(key, _)| can_be_decided(key)).filter_map(hidden).collect()
}

/// Whether a link means this version of this fact.
fn is_this(record: &Record, link: &Dependency) -> bool {
    link.version == record.version && record.meant_by(link) == Meant::This
}

/// What was decided about the shown version of each fact, by its key, given the versions of a decision that the view
/// may show.
fn decided<'a>(
    shown: &[Record],
    decisions: impl Fn(&Key) -> Option<&'a Vec<Record>>,
) -> BTreeMap<Key, Decision> {
    let mut said: BTreeMap<&Dependency, Vec<&Record>> = BTreeMap::new();
    for review in shown.iter().filter(|record| Review::is_review_key(&record.key)) {
        // A reply goes on with a thread, and is no reason by itself.
        let begins = Review::read(&review.fact).and_then(Result::ok).is_some_and(|said| said.to.is_none());
        if let (Some(Act::Comment), Some(about), true) = (act(review), review.fact.rests_on.first(), begins) {
            said.entry(about).or_default().push(review);
        }
    }
    let decided = |record: &Record| {
        // This shows what the writer said, whoever it was, so every decision is taken. Nothing is allowed by it.
        let stand = standing(record, &[], decisions(&Review::decision_key(&record.key))?, |_| true);
        let act = match stand.standing {
            Standing::Approved => Act::Approve,
            Standing::LetOn => Act::LetOn,
            Standing::Refused => Act::Refuse,
            Standing::Waiting(_) => return None,
        };
        let review = stand.decision?;
        // The words of an approval are written together with it. A refusal rests on every open comment of that person:
        // who refuses again adds only words, because the decision stays the same.
        let with = |comment: &&&Record| match act {
            Act::Refuse => {
                comment.fact.status == Status::Proposed
                    && (&comment.by.person, &comment.by.agent) == (&review.by.person, &review.by.agent)
            }
            _ => comment.commit == review.commit,
        };
        // What was said before a move names the address of that day.
        let names = record.addresses.iter().map(|left| &left.key).chain([&record.key]);
        let names: BTreeSet<&Key> = names.collect();
        let links = names.into_iter().map(|key| Dependency::new(key.clone(), record.version));
        let links: Vec<Dependency> = links.filter(|link| is_this(record, link)).collect();
        let words = links.iter().filter_map(|link| said.get(link)).flatten().filter(with);
        let words = words.max_by_key(|comment| comment.commit);
        let why = words.map(|comment| comment.fact.text.clone());
        let by = review.by.agent.clone().or_else(|| review.by.person.clone());
        Some((record.key.clone(), Decision { act, by, why }))
    };
    shown.iter().filter_map(decided).collect()
}

/// What a mandate said about the shown version of each fact. Only the ledger writes that, always with the version itself,
/// so the newest one tells.
fn ruled<'a>(shown: &[Record], rulings: impl Fn(&Key) -> Option<&'a Vec<Record>>) -> BTreeMap<Key, Ruling> {
    let ruled = |record: &Record| {
        let ruling = rulings(&Ruling::key(&record.key))?.last()?;
        let is_about = about(ruling, record) == Some(record.version);
        let ruling = Ruling::read(&ruling.fact).filter(|_| is_about)?;
        (!ruling.accepted || accepts_at(&ruling, record.now())).then(|| (record.key.clone(), ruling))
    };
    shown.iter().filter(|record| !is_kept(&record.key)).filter_map(ruled).collect()
}
