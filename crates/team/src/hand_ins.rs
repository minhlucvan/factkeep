//! A space that somebody handed in as files: many changes of how it is built, with one yes for all of them.
//!
//! What is stored below `sys/hand-ins/` is in the words of whoever handed it in, who can see more than a later reader. So
//! only what is here reads it, and each reader hears of it only as far as their own rights go.

use factkeep_app::{
    Difference, HandedProblem, HandedShown, KindDiffers, Search, SpaceNow, SpaceProblem, ToWrite, names_in,
    taken_address,
};
use factkeep_contract::{
    Act, Artifact, At, Body, Collection, Dependency, Expected, Fact, HandIn, HandInEnd, HandInEnded,
    HandedNow, HandedPart, Key, Kind, Mandate, Record, Review, Status, Store, StoreError, TYPE_WORD,
    Unreadable, Version, Write, beginning_of, place_of_views, type_name, view_name, views_of,
};
use std::collections::BTreeSet;

use factkeep_core::{
    Approval, CLOSED, FieldValue, OnlyPeople, approval, artifacts, fields, looks_like_a_key,
};
use serde_json::json;

use crate::Error;
use crate::asking::too_long;
use crate::files::Hash;
use crate::index::{below, by_a_person, cannot_be_read, is_below};
use crate::shapes::{
    BackHandIn, DecideHandIn, HandInShown, HandInSpace, HandIns, HandedBack, HandedIn, PageUsing, Role, Who,
    WillBe, WillDiffer, WillSay, WithdrawHandIn,
};
use crate::team::{ROUNDS, Team};

/// How many letters of a random word are in an address and in the ids of what is new.
const LETTERS: usize = 16;

/// A hand-in as it is stored.
struct Found {
    /// Its first version, which says who handed it in.
    first: Record,
    newest: Record,
    one: HandIn,
}

impl Found {
    fn by(&self) -> Option<Key> {
        let by = &self.first.by;
        by.agent.as_ref().or(by.person.as_ref()).and_then(|name| Key::parse(name).ok())
    }

    /// The write that ends it, and what must not have moved.
    fn ends(&self, ended: HandInEnded) -> (Write, Expected) {
        let one = HandIn { ended: Some(ended), ..self.one.clone() };
        let key = &self.newest.key;
        let expected = Expected { key: key.clone(), version: Some(self.newest.version) };
        (Write::new(key.clone(), one.fact()), expected)
    }
}

impl<S: Store> Team<S> {
    /// Keeps the files of a space as one change that waits for a person. Nothing of it counts before the yes. `may_see`
    /// says what this caller may read here, besides the walls of the team.
    pub async fn hand_in(
        &self,
        who: &Who,
        ask: &HandInSpace,
        may_see: impl Fn(&Key) -> bool,
    ) -> Result<HandedIn, Error> {
        self.may_work(who, "handing in a space").await?;
        if looks_like_a_key(&ask.title) {
            let help = "the title has something that looks like a key or a password: take it out";
            return Err(Error::Invalid(help.into()));
        }
        for _ in 0..ROUNDS {
            self.refresh().await?;
            let space = SpaceNow::read_with_files(
                self.store(),
                |sha256| self.small_file(sha256),
                |key| !self.knows_of(who, key, &may_see),
            )
            .await?;
            // Before all else, so that no other answer says how the address is taken.
            let new = space.new_kinds(&ask.got, &ask.here);
            let beside = |kind: Key| [views_of(Some(&kind)), kind].into_iter();
            let begins: Vec<Key> = new.iter().filter_map(beginning_of).collect();
            self.are_free(new.into_iter().flat_map(beside).chain(begins)).await?;
            let word =
                json!([who.name, who.instance, self.now().as_millis(), self.next_request(), ask.title]);
            let word = Hash::of(word.to_string().as_bytes()).to_string()[..LETTERS].to_owned();
            let mut last = 0;
            let new_id = || {
                last += 1;
                format!("{word}-{last}")
            };
            let parts = space.handed(&ask.got, &ask.here, new_id).map_err(|all| wrong_files(&all))?;
            if parts.is_empty() {
                return Ok(HandedIn { hand_in: None });
            }
            let one = HandIn { title: ask.title.trim().to_owned(), parts, ended: None };
            if let Some(problem) = one.problem() {
                return Err(Error::Invalid(problem));
            }
            self.are_free(new_in(&one.parts)).await?;
            let key = below(HandIn::SCOPE, &word);
            let expected = vec![Expected { key: key.clone(), version: None }];
            if let Some(done) = self.commit(who, vec![Write::new(key.clone(), one.fact())], expected).await? {
                return Ok(HandedIn { hand_in: Some(Dependency::new(key, done.versions[0])) });
            }
        }
        Err(Error::Busy)
    }

    /// The hand-ins that wait, as far as this reader may read them. Needs `read`.
    pub async fn hand_ins(&self, who: &Who, may_see: impl Fn(&Key) -> bool) -> Result<HandIns, Error> {
        self.may(who, Role::Read, "looking at what was handed in")?;
        self.refresh().await?;
        let keys = self.all_below(HandIn::SCOPE).await?;
        let mut all = HandIns::default();
        let mut waits = Vec::new();
        for key in keys {
            match self.find_hand_in(&key).await {
                Ok(found) if found.one.ended.is_none() => waits.push(found),
                Ok(_) | Err(Error::NotFound(_)) => {}
                // What is wrong with it can hold words of it, so only its address is named.
                Err(Error::Invalid(_) | Error::Store(StoreError::Unreadable(_))) => {
                    all.unreadable.push(Unreadable::new(key, BROKEN.into()));
                }
                Err(error) => return Err(error),
            }
        }
        if waits.is_empty() {
            return Ok(all);
        }
        waits.sort_by_key(|found| found.first.commit);
        let space =
            SpaceNow::read_with_files(self.store(), |sha256| self.small_file(sha256), |_| false).await?;
        all.hand_ins = waits.iter().map(|found| self.as_read(who, &space, found, &may_see)).collect();
        Ok(all)
    }

    /// One hand-in, with all that this reader may read of it. Needs `read`.
    pub async fn one_hand_in(
        &self,
        who: &Who,
        key: &Key,
        may_see: impl Fn(&Key) -> bool,
    ) -> Result<HandInShown, Error> {
        self.may(who, Role::Read, "looking at what was handed in")?;
        self.refresh().await?;
        let found = self.find_hand_in(key).await?;
        let space =
            SpaceNow::read_with_files(self.store(), |sha256| self.small_file(sha256), |_| false).await?;
        Ok(self.as_read(who, &space, &found, &may_see))
    }

    /// Takes back a hand-in that waits. Only whoever handed it in may.
    pub async fn withdraw_hand_in(&self, who: &Who, ask: &WithdrawHandIn) -> Result<Dependency, Error> {
        self.may_work(who, "taking back what was handed in").await?;
        for _ in 0..ROUNDS {
            let found = self.find_waiting(&ask.hand_in).await?;
            if found.by().as_ref() != Some(&who.name) {
                let help =
                    "somebody else handed this in, and only they take it back: a person can say no to it";
                return Err(StoreError::NotAllowed(help.into()).into());
            }
            let (write, expected) = found.ends(self.end_by(who, HandInEnd::Withdrawn, String::new()));
            if let Some(done) = self.commit(who, vec![write], vec![expected]).await? {
                return Ok(Dependency::new(ask.hand_in.clone(), done.versions[0]));
            }
        }
        Err(Error::Busy)
    }

    /// Says yes or no to exactly what was read. A yes writes all of it in one commit, with the yeses of the rules and the
    /// checks that are new or other ones. Needs `approve`, and no agent has that.
    pub async fn decide_hand_in(
        &self,
        who: &Who,
        ask: &DecideHandIn,
        may_see: impl Fn(&Key) -> bool,
    ) -> Result<Dependency, Error> {
        self.may(who, Role::Approve, OnlyPeople::Decide.words())?;
        too_long(&ask.text, "the text")?;
        let text = ask.text.trim().to_owned();
        if !ask.yes && text.is_empty() {
            let help = "say in a sentence what should be different, so that whoever handed it in can go on";
            return Err(Error::Invalid(help.into()));
        }
        if ask.yes && ask.shown.is_none() {
            let help = "a yes says what was read: send `shown` of the hand-in with it";
            return Err(Error::Invalid(help.into()));
        }
        for _ in 0..ROUNDS {
            self.refresh().await?;
            let found = self.find_waiting(&ask.hand_in).await?;
            if found.newest.version != ask.saw {
                return Err(Error::OutOfDate(CHANGED.into()));
            }
            let after = Dependency::new(ask.hand_in.clone(), next(ask.saw));
            if !ask.yes {
                let (write, expected) = found.ends(self.end_by(who, HandInEnd::No, text.clone()));
                if self.commit(who, vec![write], vec![expected]).await?.is_some() {
                    return Ok(after);
                }
                continue;
            }
            let space =
                SpaceNow::read_with_files(self.store(), |sha256| self.small_file(sha256), |_| false).await?;
            let all = space
                .to_write(&found.one.parts, |key| self.knows_of(who, key, &may_see))
                .map_err(|problem| not_now(&problem))?;
            if ask.shown != Some(self.as_read(who, &space, &found, &may_see).shown()) {
                return Err(Error::OutOfDate(CHANGED.into()));
            }
            self.are_free(new_in(&found.one.parts)).await?;
            let deps: BTreeSet<Key> = space
                .depended_on(&found.one.parts)
                .into_iter()
                .filter(|key| self.knows_of(who, key, &may_see))
                .collect();
            let known = self.newest(deps.clone()).await?;
            let extra: Vec<Expected> = deps
                .into_iter()
                .map(|key| Expected { version: known.get(&key).map(|record| record.version), key })
                .collect();
            let beside = vec![found.ends(self.end_by(who, HandInEnd::Yes, text.clone()))];
            if self.write_kinds(who, &found, all, beside, extra).await? {
                return Ok(after);
            }
        }
        Err(Error::Busy)
    }

    /// Writes what a yes writes, all of it or nothing. `false` means that something moved.
    async fn write_kinds(
        &self,
        who: &Who,
        found: &Found,
        all: Vec<ToWrite>,
        mut beside: Vec<(Write, Expected)>,
        extra: Vec<Expected>,
    ) -> Result<bool, Error> {
        // What stands there already is no news to a rule that begins now.
        let (_, upto) = self.news(found.first.commit, |_| false).await?;
        let (mut writes, mut expected) = (Vec::new(), Vec::new());
        for ToWrite { key, saw, page, files } in all {
            for text in files.values() {
                self.keep_file(text.as_bytes()).map_err(Error::Invalid)?;
            }
            let version = saw.map_or(Version(1), next);
            let fact = Fact::new(page.to_value(), Kind::Derived, Status::Proposed);
            if let Some(kind) = place_of_views(&key) {
                let now = Collection::read(&fact).and_then(Result::ok);
                let now = now.ok_or_else(|| Error::Invalid(BROKEN.into()))?;
                beside.extend(self.yes_to_kind(who, &kind, &now, version, upto).await?);
            } else if view_name(&key).is_some() {
                if let Some((yes, unmoved)) = self.yes_to_view(who, &key, version).await? {
                    writes.push(yes);
                    expected.push(unmoved);
                }
            } else if Mandate::is_place(&key) {
                // A mandate is never given by the one yes: it waits for its own.
            } else if let Some((yes, unmoved)) = self.yes_to_text(who, &key, &page, version).await? {
                writes.push(yes);
                expected.push(unmoved);
            }
            expected.push(Expected { key: key.clone(), version: saw });
            writes.push(Write::new(key, fact));
        }
        for one in extra {
            let known = |key: &Key| {
                expected.iter().any(|own| own.key == *key)
                    || beside.iter().any(|(write, _)| write.key == *key)
            };
            if !known(&one.key) {
                expected.push(one);
            }
        }
        Ok(self.write_with(who, writes, expected, beside).await?.is_some())
    }

    /// Takes back an approved hand-in as one whole change. A person who may approve does this.
    ///
    /// Without `yes` it only says what would go and which pages use it. With `yes` it writes the content of before as
    /// new versions, and leaves every page as it is.
    pub async fn take_back_hand_in(&self, who: &Who, ask: &BackHandIn) -> Result<HandedBack, Error> {
        self.may_as_a_person(who, OnlyPeople::Decide)?;
        for _ in 0..ROUNDS {
            self.refresh().await?;
            let found = self.find_hand_in(&ask.hand_in).await?;
            match found.one.ended.as_ref().map(|ended| ended.how) {
                Some(HandInEnd::Yes) => {}
                Some(HandInEnd::No) => {
                    return Err(Error::Invalid(
                        "a person said no to it: nothing was approved to take back".into(),
                    ));
                }
                Some(HandInEnd::Withdrawn) => {
                    return Err(Error::Invalid(
                        "whoever handed it in took it back: nothing was approved to take back".into(),
                    ));
                }
                Some(HandInEnd::Back) => {
                    return Err(Error::Invalid("it was taken back already".into()));
                }
                None => {
                    return Err(Error::Invalid(
                        "it waits for a person, and nothing was approved yet: say no or withdraw it".into(),
                    ));
                }
            }
            let (mut writes, mut expected) = (Vec::new(), Vec::new());
            let (mut gone, mut added): (Vec<String>, Vec<(Key, Vec<factkeep_contract::Property>)>) =
                (Vec::new(), Vec::new());
            for part in &found.one.parts {
                let versions = self.history(std::slice::from_ref(&part.key)).await?.pop().unwrap_or_default();
                let current = versions.last().ok_or_else(|| Error::NotFound(part.key.clone()))?;
                if current.commit != found.newest.commit {
                    return Err(Error::Invalid(format!(
                        "`{}` changed after the yes, so it stays as it is: take back what is there again",
                        part.key
                    )));
                }
                let next = match part.saw {
                    Some(saw) => versions
                        .iter()
                        .find(|one| one.version == saw)
                        .map(|one| one.fact.clone())
                        .ok_or_else(|| {
                        Error::Invalid(format!(
                            "the version before the yes of `{}` is not here, so it cannot be taken back",
                            part.key
                        ))
                    })?,
                    None => {
                        let mut next = current.fact.clone();
                        if let Some(artifact) = Artifact::read(&current.fact).and_then(Result::ok) {
                            next.value = Artifact { trashed: true, asks: None, ..artifact }.to_value();
                            next.status = Status::Proposed;
                        }
                        next
                    }
                };
                expected.push(Expected { key: part.key.clone(), version: Some(current.version) });
                writes.push(Write::new(part.key.clone(), next));
                if let HandedNow::Kind(handed) = &part.now
                    && let Some(kind) = place_of_views(&part.key)
                    && let Some(saw) = part.saw
                {
                    let before = versions
                        .iter()
                        .find(|one| one.version == saw)
                        .and_then(|one| Collection::read(&one.fact).and_then(Result::ok))
                        .unwrap_or_default();
                    let props: Vec<_> = handed
                        .properties
                        .iter()
                        .filter(|one| !one.removed)
                        .filter(|one| !before.properties.iter().any(|old| old.id == one.id && !old.removed))
                        .cloned()
                        .collect();
                    for one in &props {
                        let called = type_name(&kind).unwrap_or("the kind");
                        gone.push(format!("{}: {}", called, one.called()));
                    }
                    if !props.is_empty() {
                        added.push((kind, props));
                    }
                }
            }
            let mut pages = Vec::new();
            if !added.is_empty() {
                let all = self.facts().find(&Search::default(), usize::MAX).await?;
                let index = self.index();
                for seen in &all.facts {
                    let record = &seen.record;
                    if record.trashed || !self.sees_place(who, &index, &record.key) {
                        continue;
                    }
                    let Some(Ok(artifact)) = Artifact::read(&record.fact) else { continue };
                    let Body::Markdown(text) = &artifact.body else { continue };
                    let has = fields(text);
                    let Some(word) =
                        has.iter().find(|one| one.name == TYPE_WORD).and_then(|one| match &one.held {
                            FieldValue::One(word) => Some(word.as_str()),
                            _ => None,
                        })
                    else {
                        continue;
                    };
                    for (kind, props) in &added {
                        if type_name(kind) != Some(word) {
                            continue;
                        }
                        for property in props {
                            let Some(field) =
                                has.iter().find(|one| one.name == property.field || one.name == property.id)
                            else {
                                continue;
                            };
                            let value = match &field.held {
                                FieldValue::One(one) if !one.trim().is_empty() => one.clone(),
                                FieldValue::Many(all) if !all.is_empty() => all.join(", "),
                                FieldValue::AsIs(one) if !one.trim().is_empty() => one.clone(),
                                _ => continue,
                            };
                            let called = property.called().to_owned();
                            if !pages
                                .iter()
                                .any(|one: &PageUsing| one.page == record.key && one.property == called)
                            {
                                pages.push(PageUsing {
                                    page: record.key.clone(),
                                    title: artifact.title.clone(),
                                    property: called,
                                    value,
                                });
                            }
                        }
                    }
                }
            }
            if !ask.yes {
                return Ok(HandedBack {
                    hand_in: ask.hand_in.clone(),
                    title: found.one.title.clone(),
                    gone,
                    pages,
                    done: false,
                });
            }
            let (end, end_expected) = found.ends(self.end_by(who, HandInEnd::Back, String::new()));
            writes.push(end);
            expected.push(end_expected);
            if self.commit(who, writes, expected).await?.is_some() {
                return Ok(HandedBack {
                    hand_in: ask.hand_in.clone(),
                    title: found.one.title.clone(),
                    gone,
                    pages,
                    done: true,
                });
            }
        }
        Err(Error::Busy)
    }

    /// The yes to a text, if the version before has one. A text that waited for its own yes goes on waiting, because the
    /// person was not asked about it.
    async fn yes_to_text(
        &self,
        who: &Who,
        key: &Key,
        page: &Artifact,
        version: Version,
    ) -> Result<Option<(Write, Expected)>, Error> {
        let decision = Review::decision_key(key);
        let mut both = self.history(&[key.clone(), decision.clone()]).await?.into_iter();
        let (versions, decisions) = (both.next().unwrap_or_default(), both.next().unwrap_or_default());
        let Some((newest, last)) = versions.last().zip(decisions.last()) else { return Ok(None) };
        let is_approved =
            approval(&artifacts(&versions), &decisions, by_a_person) == Approval::Version(newest.version);
        if !is_approved || page.trashed {
            return Ok(None);
        }
        let mut yes = Fact::new(
            Review::new(Act::Approve, who.name.to_string()).to_value(),
            Kind::Asserted,
            Status::Supported,
        );
        yes.rests_on = vec![Dependency::new(key.clone(), version)];
        let expected = Expected { key: decision.clone(), version: Some(last.version) };
        let write = Write { anew: !newest.before.is_empty(), ..Write::new(decision, yes) };
        Ok(Some((write, expected)))
    }

    /// The yes to a view that is part of a hand-in. The view counts with the one yes, and waits for nothing more.
    async fn yes_to_view(
        &self,
        who: &Who,
        key: &Key,
        version: Version,
    ) -> Result<Option<(Write, Expected)>, Error> {
        let decision = Review::decision_key(key);
        let history = self.history(std::slice::from_ref(&decision)).await?.pop().unwrap_or_default();
        let last = history.last();
        let mut yes = Fact::new(
            Review::new(Act::Approve, who.name.to_string()).to_value(),
            Kind::Asserted,
            Status::Supported,
        );
        yes.rests_on = vec![Dependency::new(key.clone(), version)];
        let expected = Expected { key: decision.clone(), version: last.map(|one| one.version) };
        let write =
            Write { anew: last.is_some_and(|one| !one.before.is_empty()), ..Write::new(decision, yes) };
        Ok(Some((write, expected)))
    }

    /// Refuses if something stands, or stood, where this makes something new. An old link would lead to the wrong one, and
    /// what is in the trash comes back only by a person. It never says which of these it is.
    async fn are_free(&self, new: impl Iterator<Item = Key>) -> Result<(), Error> {
        let new: Vec<Key> = new.collect();
        let there = self.store().get_many(&new, At::Latest).await?;
        let Some((key, _)) = new.iter().zip(&there).find(|(_, record)| record.is_some()) else {
            return Ok(());
        };
        Err(wrong_files(&[taken_address(key)]))
    }

    /// Whether this caller may know what stands at an address.
    fn knows_of(&self, who: &Who, key: &Key, may_see: &impl Fn(&Key) -> bool) -> bool {
        may_see(key) && self.sees_place(who, &self.index(), key)
    }

    fn end_by(&self, who: &Who, how: HandInEnd, text: String) -> HandInEnded {
        HandInEnded { how, by: who.name.clone(), at: self.now(), text }
    }

    async fn find_hand_in(&self, key: &Key) -> Result<Found, Error> {
        let missing = || Error::NotFound(key.clone());
        if !is_below(key, HandIn::SCOPE) {
            return Err(missing());
        }
        let broken = || Error::Invalid(cannot_be_read(key, BROKEN));
        let versions = match self.history(std::slice::from_ref(key)).await {
            // What is wrong with it is said in its own words, and who asks may not read those.
            Err(StoreError::Unreadable(_)) => return Err(broken()),
            versions => versions?.pop().unwrap_or_default(),
        };
        let (first, newest) = versions.first().zip(versions.last()).ok_or_else(missing)?;
        let one = HandIn::read(&newest.fact).and_then(Result::ok);
        let one = one.ok_or_else(broken)?;
        Ok(Found { first: first.clone(), newest: newest.clone(), one })
    }

    async fn find_waiting(&self, key: &Key) -> Result<Found, Error> {
        let found = self.find_hand_in(key).await?;
        let problem = match found.one.ended.as_ref().map(|ended| ended.how) {
            None => return Ok(found),
            Some(HandInEnd::Yes) => "a person said yes to it already, and all of it counts",
            Some(HandInEnd::No) => "a person said no to it already: hand in the space again",
            Some(HandInEnd::Withdrawn) => "whoever handed it in took it back: hand in the space again",
            Some(HandInEnd::Back) => "it was taken back after its yes: hand in the space again",
        };
        Err(Error::Invalid(problem.into()))
    }

    /// What this reader learns of a hand-in.
    fn as_read(
        &self,
        who: &Who,
        space: &SpaceNow,
        found: &Found,
        may_see: &impl Fn(&Key) -> bool,
    ) -> HandInShown {
        let sees = |key: &Key| self.knows_of(who, key, may_see);
        // Its title and what people said about it are free words of somebody who may see more.
        let is_open = names_in(&found.one.parts).iter().all(&sees);
        let mut shown = HandInShown {
            what: Dependency::new(found.newest.key.clone(), found.newest.version),
            title: is_open.then(|| factkeep_core::visible(&found.one.title)),
            by: found.by().filter(sees),
            at: found.first.recorded_at,
            differs: Vec::new(),
            texts: Vec::new(),
            closed: None,
            stuck: None,
            ended: found.one.ended.clone(),
            basis: String::new(),
        };
        if let Some(ended) = &mut shown.ended {
            if !is_open {
                ended.text.clear();
            }
            return shown;
        }
        match space.shown(&found.one.parts, sees) {
            Ok(HandedShown { differs, texts, closed, basis, .. }) => {
                shown.basis = basis;
                shown.differs = differs.into_iter().map(will_differ).collect();
                let say = |one: factkeep_app::HandedText| WillSay {
                    what: one.what,
                    before: one.before,
                    now: one.now,
                };
                shown.texts = texts.into_iter().map(say).collect();
                shown.closed = closed.then(|| CLOSED.to_owned());
                if !closed {
                    let problem = space.to_write(&found.one.parts, sees).err();
                    shown.stuck = problem.map(|problem| problem.to_string());
                }
            }
            Err(problem) => shown.stuck = Some(problem.to_string()),
        }
        shown
    }
}

const CHANGED: &str =
    "it is not as it was read, so nothing was written: look at the hand-in again, and then decide";
/// What went wrong with one can quote it, so nobody hears more.
const BROKEN: &str = "it cannot be read: hand in the space again";

fn next(version: Version) -> Version {
    Version(version.0 + 1)
}

/// Where these parts make something new.
fn new_in(parts: &[HandedPart]) -> impl Iterator<Item = Key> {
    parts.iter().filter(|part| part.saw.is_none()).map(|part| part.key.clone())
}

fn will_differ(one: Difference) -> WillDiffer {
    let Difference { how, key, says, more, look } = one;
    let how = match how {
        KindDiffers::New => WillBe::New,
        KindDiffers::Changed => WillBe::Changed,
        KindDiffers::Gone => WillBe::Gone,
    };
    WillDiffer { how, key, says, more, look }
}

fn not_now(problem: &HandedProblem) -> Error {
    match problem {
        HandedProblem::OutOfDate(_) => Error::OutOfDate(problem.to_string()),
        HandedProblem::Closed => StoreError::NotAllowed(problem.to_string()).into(),
        HandedProblem::DoesNotFit(_) => Error::Invalid(problem.to_string()),
    }
}

fn wrong_files(all: &[SpaceProblem]) -> Error {
    let line = |one: &SpaceProblem| {
        let at = one.line.map(|line| format!(", line {line}")).unwrap_or_default();
        format!("{}{at}: {}", one.file, one.why)
    };
    Error::Invalid(all.iter().map(line).collect::<Vec<_>>().join("\n"))
}
