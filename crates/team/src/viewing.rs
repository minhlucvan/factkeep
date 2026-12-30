//! Views as the team keeps them: a draft, the yes, and the switch. What a reader sees is in [`answering`].
//!
//! A view is the folder `views/NAME` with a `view.toml`. Its file stays as it was written, byte by byte. What its words
//! meant is kept beside it, in the commit that stores it, whichever way it came in.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_app::{ViewGround, from_toml};
use factkeep_contract::{
    Act, Artifact, At, Body, Dependency, Expected, Fact, FactId, FileRef, KeptView, Key, Kind, Record,
    Review, Show, State, Status, Store, StoreError, Task, Version, ViewFile, ViewNames, ViewSwitch, Write,
    desk_view_name, desk_view_of, desk_views_scope, is_today, own_desk, view_at, view_name,
};
use factkeep_core::{OnlyPeople, Standing, standing};

use crate::asking::{is_agent, too_long};
use crate::files::Hash;
use crate::index::by_a_person;
use crate::querying::folder_of;
use crate::shapes::{ApproveView, Judge, Role, SaveView, SavedView, SwitchView, Who};
use crate::team::{ROUNDS, Team, role};
use crate::{Error, Moved, approved_version, own_today};

mod answering;
mod drawing;
mod guide;
mod trusting;

/// What the view says.
const FILE: &str = "view.toml";
/// What it is for, in words.
const WORDS: &str = "README.md";
/// How many tasks above one are asked who wanted it.
const MOST_ABOVE: usize = 10;

/// A view with all its versions, for somebody who may read it.
pub(crate) struct Kept {
    pub key: Key,
    pub id: FactId,
    versions: Vec<Record>,
    /// The version that a person said yes to.
    approved: Option<Record>,
    /// The newest one, if it waits for a yes.
    waits: Option<Record>,
    is_off: bool,
}

/// One version of a view, read.
pub(crate) struct Loaded {
    text: String,
    view: ViewFile,
    names: ViewNames,
}

/// A view that somebody keeps only for themselves, on their own desk. It names the version of the view for all that it
/// came from, so a change of that is told and never followed by itself.
pub(crate) struct Only {
    /// The page on the desk.
    pub(crate) page: Record,
    /// The file as it is now.
    pub(crate) view: ViewFile,
    pub(crate) names: ViewNames,
    pub(crate) text: String,
    /// The version of the view for all that it came from, if there was one.
    pub(crate) base: Option<Version>,
}

impl<S: Store> Team<S> {
    /// Stores a view, or a new version of one. It waits for a yes, whoever wrote it. Needs `work`.
    pub async fn save_view(&self, who: &Who, ask: &SaveView) -> Result<SavedView, Error> {
        self.may_work(who, "storing a view").await?;
        let key = &ask.view;
        if view_name(key).is_none() {
            return Err(Error::Invalid(format!(
                "a view stands right below `views/`, and `{key}` does not: use a key such as `views/what-to-order`"
            )));
        }
        if ask.only_for_me {
            return self.save_only_view(who, ask).await;
        }
        // Whoever asked is taken from the task and never from the request, or an agent could put drafts before anybody.
        let asked = match &ask.held {
            Some(held) => self.asked_for(&self.held(who, held).await?.task).await?,
            None => BTreeSet::new(),
        };
        self.refresh().await?;
        let versions = self.history(std::slice::from_ref(key)).await?.pop().unwrap_or_default();
        let newest = versions.last();
        // That something moved, or which version it has, would tell that it is there.
        if newest.is_some_and(|record| !self.opens(who, key, record)) {
            return Err(Error::NotFound(key.clone()));
        }
        let now = newest.map(|record| record.version);
        if now != ask.saw {
            return Err(Error::Conflict(vec![Moved { key: key.clone(), saw: ask.saw, now }]));
        }
        let mut files = newest.and_then(|record| folder_of(&record.fact.value)).unwrap_or_default();
        if let Some(record) = newest
            && self.is_the_same_view(who, record, &files, ask).await?
        {
            self.also_asked(who, record, &asked).await?;
            return Ok(SavedView { view: key.clone(), version: record.version });
        }

        // The commit checks all of it. This only finds what people call the view.
        let view: ViewFile = from_toml(&ask.file).map_err(Error::Invalid)?;
        files.insert(FILE.into(), self.keep_text(&ask.file)?);
        if ask.words.is_some() || !files.contains_key(WORDS) {
            let words = ask.words.clone().unwrap_or_else(|| format!("# {}\n", view.title));
            files.insert(WORDS.into(), self.keep_text(&words)?);
        }
        let before = newest.and_then(|record| Artifact::read(&record.fact)).and_then(Result::ok);
        let value = match before {
            Some(before) => Artifact {
                title: view.title,
                body: Body::Folder(files),
                trashed: false,
                asks: None,
                ..before
            },
            None => Artifact {
                title: view.title,
                body: Body::Folder(files),
                cites: Vec::new(),
                from_file: None,
                trashed: false,
                asks: None,
            },
        };
        let mut fact = Fact::new(value.to_value(), Kind::Asserted, Status::Proposed);
        fact.rests_on = newest.map(|record| record.fact.rests_on.clone()).unwrap_or_default();
        let was_another = versions.is_empty() && self.index().went(key).is_some();
        let write = Write { anew: was_another, ..Write::new(key.clone(), fact) };
        let expected = vec![Expected { key: key.clone(), version: now }];
        let done = self.write_asked(who, vec![write], expected, &asked).await?;
        let version = done.versions.first().copied().ok_or(Error::Busy)?;
        Ok(SavedView { view: key.clone(), version })
    }

    /// Says yes to exactly one version of a view. Needs `approve`, and a person.
    ///
    /// It is the yes that every page has, so one from Today counts the same.
    pub async fn approve_view(&self, who: &Who, ask: &ApproveView) -> Result<SavedView, Error> {
        self.may_as_a_person(who, OnlyPeople::Decide)?;
        // Another view can stand there since, and the yes must not go to the one that left.
        self.refresh().await?;
        let kept = self.view_kept(who, &ask.view).await?.ok_or_else(|| Error::NotFound(ask.view.clone()))?;
        let judge = Judge {
            key: kept.key.clone(),
            saw: ask.version,
            act: Act::Approve,
            text: String::new(),
            at: None,
            unmoved: Vec::new(),
            place: None,
            leave: false,
        };
        self.review(who, &judge).await?;
        Ok(SavedView { view: kept.key, version: ask.version })
    }

    /// Keeps a change of a view only for whoever makes it, on their own desk. It needs no yes, and only they see it.
    ///
    /// A person alone keeps one, and `saw` is the version of their own copy. It names the version of the view for all
    /// that it came from, so that a later change of that is told and never followed by itself.
    async fn save_only_view(&self, who: &Who, ask: &SaveView) -> Result<SavedView, Error> {
        if is_agent(who) {
            return Err(Error::OnlyPeople {
                agent: who.name.clone(),
                what: "keeping a view only for yourself",
            });
        }
        self.may_work(who, "storing a view only for yourself").await?;
        let key = &ask.view;
        let Some(desk_key) = desk_view_of(&who.name, key) else {
            return Err(Error::Invalid(format!(
                "a view only for you stands right below `views/`, and `{key}` does not: use a key such as \
                 `views/what-to-order`"
            )));
        };
        self.refresh().await?;
        let versions = self.history(std::slice::from_ref(&desk_key)).await?.pop().unwrap_or_default();
        let newest = versions.last();
        let now = newest.map(|record| record.version);
        if now != ask.saw {
            return Err(Error::Conflict(vec![Moved { key: key.clone(), saw: ask.saw, now }]));
        }
        // The version of the view for all from which this one comes. A change of that is never followed by itself.
        let for_all = self.view_kept(who, key).await?;
        let base = for_all.as_ref().and_then(|kept| kept.versions.last()).map(|record| record.version);
        let view: ViewFile = from_toml(&ask.file).map_err(Error::Invalid)?;
        let mut files = newest.and_then(|record| folder_of(&record.fact.value)).unwrap_or_default();
        files.insert(FILE.into(), self.keep_text(&ask.file)?);
        if ask.words.is_some() || !files.contains_key(WORDS) {
            let words = ask.words.clone().unwrap_or_else(|| format!("# {}\n", view.title));
            files.insert(WORDS.into(), self.keep_text(&words)?);
        }
        let before = newest.and_then(|record| Artifact::read(&record.fact)).and_then(Result::ok);
        let value = match before {
            Some(before) => Artifact {
                title: view.title,
                body: Body::Folder(files),
                trashed: false,
                asks: None,
                ..before
            },
            None => Artifact {
                title: view.title,
                body: Body::Folder(files),
                cites: Vec::new(),
                from_file: None,
                trashed: false,
                asks: None,
            },
        };
        let mut fact = Fact::new(value.to_value(), Kind::Asserted, Status::Supported);
        fact.rests_on = base.map(|version| Dependency::new(key.clone(), version)).into_iter().collect();
        // Saving the same file again still names the newer view for all as its base, so "Keep mine" ends the notice.
        let write = Write { anew: false, ..Write::new(desk_key.clone(), fact) };
        let expected = vec![Expected { key: desk_key, version: now }];
        let done = self.commit(who, vec![write], expected).await?.ok_or(Error::Busy)?;
        let version = done.versions.first().copied().ok_or(Error::Busy)?;
        Ok(SavedView { view: key.clone(), version })
    }

    /// Switches a view off everywhere at once, or on again. Needs `approve`, and a person. It gives how it is now.
    pub async fn switch_view(&self, who: &Who, ask: &SwitchView) -> Result<SwitchView, Error> {
        self.may_as_a_person(who, OnlyPeople::Decide)?;
        too_long(&ask.why, "the reason")?;
        self.refresh().await?;
        let kept = self.view_kept(who, &ask.view).await?.ok_or_else(|| Error::NotFound(ask.view.clone()))?;
        let key = ViewSwitch::key(&kept.id);
        let now = SwitchView { view: kept.key, on: ask.on, why: ask.why.trim().to_owned() };
        for _ in 0..ROUNDS {
            let known = self.newest([key.clone()].into()).await?.remove(&key);
            if known.as_ref().and_then(|record| ViewSwitch::read(&record.fact)).is_none_or(|one| one.on)
                == ask.on
            {
                return Ok(now);
            }
            let switch = ViewSwitch { on: ask.on, by: who.name.clone(), why: now.why.clone() };
            let expected = Expected { key: key.clone(), version: known.map(|record| record.version) };
            if self.commit(who, vec![Write::new(key.clone(), switch.fact())], vec![expected]).await?.is_some()
            {
                return Ok(now);
            }
        }
        Err(Error::Busy)
    }

    /// What must go into the same commit with the views among these writes, and what must stand still for it.
    ///
    /// Every way to a commit asks this. So a file that cannot be is refused at each of them, no yes closes a circle, and
    /// what the words of a view meant is never missing.
    pub(crate) async fn along_with_views(
        &self,
        who: &Who,
        writes: &[Write],
        asked: &BTreeSet<Key>,
    ) -> Result<(Vec<Write>, Vec<Expected>), Error> {
        let (mut along, mut still) = (Vec::new(), Vec::new());
        let is_yes = |write: &Write| {
            write.from.is_none()
                && Review::read(&write.fact).and_then(Result::ok).is_some_and(|said| said.act == Act::Approve)
        };
        let yeses: Vec<(Key, &Write)> = writes
            .iter()
            .filter_map(|write| Some((Review::decides(&write.key)?, write)))
            .filter(|(of, write)| view_name(of).is_some() && is_yes(write))
            .collect();
        let views: Vec<(&Write, String)> = writes
            .iter()
            .filter(|write| {
                (view_name(&write.key).is_some() || desk_view_name(&write.key).is_some())
                    && !Artifact::is_trashed(&write.fact)
            })
            .filter_map(|write| Some((write, file_of(&write.fact)?)))
            .collect();
        if yeses.is_empty() && views.is_empty() {
            return Ok((along, still));
        }
        let mut ground = None;
        for (write, sha256) in views {
            let from = write.from.as_ref().unwrap_or(&write.key);
            let before = self.newest([from.clone()].into()).await?.remove(from);
            let is_same = before.is_some_and(|record| file_of(&record.fact).as_deref() == Some(&*sha256));
            // Its words were read when it came in, and a move or other words beside it change nothing about them.
            if is_same && asked.is_empty() {
                continue;
            }
            let ground = self.once(who, &mut ground).await?;
            let text = self.text_in(&sha256)?;
            let others = match from_toml::<ViewFile>(&text) {
                Ok(view) => self.others(who, &view, true).await?,
                Err(_) => BTreeMap::new(),
            };
            let name = view_name(&write.key).or_else(|| desk_view_name(&write.key)).unwrap_or_default();
            let view = ground.view(name, &text, &|name| others.get(name).cloned()).map_err(|faults| {
                Error::Store(StoreError::Invalid(format!("`{}`: {}", write.key, faults.join("; "))))
            })?;
            let names = ground.names(&view);
            let (write, expected) = self.keep_names(&write.key, &sha256, names, asked).await?;
            along.extend(write);
            still.push(expected);
        }
        for (key, yes) in yeses {
            // A draft goes to its place with this yes, and the file was read just now.
            if writes.iter().any(|write| write.key == key) {
                continue;
            }
            let Some(kept) = self.view_here(who, key.clone()).await? else { continue };
            let Some(newest) = kept.versions.last() else { continue };
            let saw = yes.fact.rests_on.first().map(|link| link.version);
            if saw != Some(newest.version) {
                return Err(Error::Conflict(vec![Moved { key, saw, now: Some(newest.version) }]));
            }
            let ground = self.once(who, &mut ground).await?;
            let loaded = self.loaded(&kept, newest).await?;
            // Two changes that are right alone can make a circle together, because each waits for its own yes.
            let others = self.others(who, &loaded.view, false).await?;
            let name = view_name(&key).unwrap_or_default();
            ground.view_again(name, &loaded.view, &loaded.names, &|name| others.get(name).cloned()).map_err(
                |faults| {
                    Error::Store(StoreError::Invalid(format!(
                        "`{key}` cannot get a yes as it is: {}",
                        faults.join("; ")
                    )))
                },
            )?;
            still.push(Expected { version: Some(newest.version), key });
        }
        Ok((along, still))
    }

    /// The ground of this reader, read once for all views of one commit.
    async fn once<'a>(&self, who: &Who, ground: &'a mut Option<ViewGround>) -> Result<&'a ViewGround, Error> {
        if ground.is_none() {
            *ground = Some(self.facts().view_ground(|record| self.opens(who, &record.key, record), 0).await?);
        }
        ground.as_ref().ok_or(Error::Busy)
    }

    /// Whether this reader may open this version of the page at this address. The history of a page and a view ask the
    /// same.
    pub(crate) fn opens(&self, who: &Who, key: &Key, record: &Record) -> bool {
        (!is_today(key) || own_today(who, key))
            && (!factkeep_contract::is_desk(key) || own_desk(&who.name, key))
            && record.id.as_ref().is_some_and(|page| self.reads_page(who, page))
    }

    /// The view at this address, or the one that left it. `None` if there is none that this person may read, and it says no
    /// more than that: a closed one does not stand before one that they may read.
    pub(crate) async fn view_kept(&self, who: &Who, key: &Key) -> Result<Option<Kept>, Error> {
        let key = self.index().place_among(key, |page| self.reads_page(who, page));
        self.view_here(who, key).await
    }

    /// The view that stands at exactly this address now, if this person may read it.
    pub(crate) async fn view_here(&self, who: &Who, key: Key) -> Result<Option<Kept>, Error> {
        if view_name(&key).is_none() {
            return Ok(None);
        }
        let mut both = self.history(&[key.clone(), Review::decision_key(&key)]).await?;
        let (decisions, versions) = (both.pop().unwrap_or_default(), both.pop().unwrap_or_default());
        let Some(newest) = versions.last().filter(|record| self.opens(who, &key, record)) else {
            return Ok(None);
        };
        let Some(id) = newest.id.clone() else { return Ok(None) };
        if newest.trashed || Artifact::is_trashed(&newest.fact) || file_of(&newest.fact).is_none() {
            return Ok(None);
        }
        let approved = approved_version(&versions, &decisions);
        let approved = versions.iter().find(|record| Some(record.version) == approved).cloned();
        let approved = approved.filter(|record| file_of(&record.fact).is_some());
        let stands = standing(newest, &versions, &decisions, by_a_person).standing;
        let waits = (!matches!(stands, Standing::Approved | Standing::Refused)).then(|| newest.clone());
        let switch = ViewSwitch::key(&id);
        let switch = self.newest([switch.clone()].into()).await?.remove(&switch);
        let switch = switch.and_then(|record| ViewSwitch::read(&record.fact));
        Ok(Some(Kept { is_off: switch.is_some_and(|switch| !switch.on), key, id, versions, approved, waits }))
    }

    /// Whether this person sees the version that waits: who may say yes, who wrote it, and who asked for it. For everybody
    /// else nothing waits.
    pub(crate) async fn sees_draft(&self, who: &Who, kept: &Kept) -> Result<bool, Error> {
        if kept.waits.is_none() {
            return Ok(false);
        }
        if role(who) >= Role::Approve && !is_agent(who) {
            return Ok(true);
        }
        let since = kept.approved.as_ref().map(|record| record.version);
        for record in kept.versions.iter().rev().take_while(|record| Some(record.version) != since) {
            let by = record.by.agent.as_deref().or(record.by.person.as_deref());
            if by == Some(who.name.as_str()) {
                return Ok(true);
            }
            let Some(sha256) = file_of(&record.fact) else { continue };
            let words = self.kept_words(&kept.addresses(), &sha256).await?;
            if words.is_some_and(|words| words.asked_by.contains(&who.name)) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The view that this reader keeps only for themselves, if they do. Only its owner reads its desk.
    pub(crate) async fn only_loaded(&self, who: &Who, view: &Key) -> Result<Option<Only>, Error> {
        let Some(key) = desk_view_of(&who.name, view) else { return Ok(None) };
        self.only_here(who, view, &key).await
    }

    /// Every view that this reader keeps only for themselves, by the view's address for all.
    pub(crate) async fn all_only(&self, who: &Who) -> Result<BTreeMap<Key, Only>, Error> {
        let Some(scope) = desk_views_scope(&who.name) else { return Ok(BTreeMap::new()) };
        let mut all = BTreeMap::new();
        for key in self.all_below(scope.as_str()).await? {
            let Some(name) = desk_view_name(&key) else { continue };
            let Some(view) = view_at(name) else { continue };
            if let Some(only) = self.only_here(who, &view, &key).await? {
                all.insert(view, only);
            }
        }
        Ok(all)
    }

    /// The view only for this person at this page of their desk.
    async fn only_here(&self, who: &Who, view: &Key, key: &Key) -> Result<Option<Only>, Error> {
        if !own_desk(&who.name, key) {
            return Ok(None);
        }
        let versions = self.history(std::slice::from_ref(key)).await?.pop().unwrap_or_default();
        let Some(page) = versions.last() else { return Ok(None) };
        if page.trashed || Artifact::is_trashed(&page.fact) {
            return Ok(None);
        }
        let Some(sha256) = file_of(&page.fact) else { return Ok(None) };
        let text = self.text_in(&sha256)?;
        let Ok(view_file) = from_toml::<ViewFile>(&text) else { return Ok(None) };
        let words = self.kept_words(std::slice::from_ref(key), &sha256).await?;
        let base = page.fact.came_from(view);
        Ok(Some(Only {
            page: page.clone(),
            view: view_file,
            names: words.unwrap_or_default().names,
            text,
            base,
        }))
    }

    /// The file of one version, with what its words meant when it was stored.
    pub(crate) async fn loaded(&self, kept: &Kept, record: &Record) -> Result<Loaded, Error> {
        let sha256 = file_of(&record.fact).ok_or_else(|| Error::NotFound(kept.key.clone()))?;
        let text = self.text_in(&sha256)?;
        let view = from_toml(&text)
            .map_err(|wrong| Error::Invalid(format!("the file of `{}` cannot be read: {wrong}", kept.key)))?;
        let words = self.kept_words(&kept.addresses(), &sha256).await?;
        Ok(Loaded { text, view, names: words.unwrap_or_default().names })
    }

    /// What is kept of this file, for a view that stood at these addresses.
    async fn kept_words(&self, addresses: &[Key], sha256: &str) -> Result<Option<KeptView>, Error> {
        let keys: Vec<Key> = addresses.iter().map(|address| KeptView::key(address, sha256)).collect();
        let found = self.store().get_many(&keys, At::Latest).await?;
        Ok(found.into_iter().flatten().find_map(|record| KeptView::read(&record.fact)))
    }

    /// Keeps what the words of a file mean, and who asked for it. Nothing is written if that is known.
    async fn keep_names(
        &self,
        view: &Key,
        sha256: &str,
        names: ViewNames,
        asked: &BTreeSet<Key>,
    ) -> Result<(Option<Write>, Expected), Error> {
        let key = KeptView::key(view, sha256);
        let record = self.newest([key.clone()].into()).await?.remove(&key);
        let known = record.as_ref().and_then(|record| KeptView::read(&record.fact));
        if known.as_ref().is_some_and(|known| known.names != names) {
            return Err(Error::Invalid(format!(
                "exactly this file was stored at `{view}` before, and some of its words meant other properties then: \
                 change a remark in it, and store it again"
            )));
        }
        let mut now = known.clone().unwrap_or(KeptView { names, asked_by: BTreeSet::new() });
        now.asked_by.extend(asked.iter().cloned());
        let write = (known.as_ref() != Some(&now)).then(|| Write::new(key.clone(), now.fact()));
        Ok((write, Expected { key, version: record.map(|record| record.version) }))
    }

    /// The views that stand in this one, by their names, with those that stand in them. A `draft` is taken where there is no
    /// approved one, if this person may see it.
    async fn others(
        &self,
        who: &Who,
        view: &ViewFile,
        drafts: bool,
    ) -> Result<BTreeMap<String, ViewFile>, Error> {
        let (mut all, mut open) = (BTreeMap::new(), names_in(&view.show));
        while let Some(name) = open.pop() {
            // More than this is refused for its looks alone.
            if all.contains_key(&name) || all.len() > ViewFile::MOST_LOOKS {
                continue;
            }
            let Some(key) = view_at(&name) else { continue };
            let Some(kept) = self.view_kept(who, &key).await? else { continue };
            let draft = drafts && kept.approved.is_none() && self.sees_draft(who, &kept).await?;
            let record = kept.approved.as_ref().or(kept.waits.as_ref().filter(|_| draft));
            let Some(record) = record else { continue };
            let loaded = self.loaded(&kept, record).await?;
            open.extend(names_in(&loaded.view.show));
            all.insert(name, loaded.view);
        }
        Ok(all)
    }

    /// Whether whoever hands this in changed nothing. The file can have the names that properties got since.
    async fn is_the_same_view(
        &self,
        who: &Who,
        record: &Record,
        files: &BTreeMap<String, FileRef>,
        ask: &SaveView,
    ) -> Result<bool, Error> {
        let Some(sha256) = file_of(&record.fact).filter(|_| !Artifact::is_trashed(&record.fact)) else {
            return Ok(false);
        };
        let is = |words: &String| {
            files.get(WORDS).is_some_and(|file| file.sha256 == Hash::of(words.as_bytes()).to_string())
        };
        if !ask.words.as_ref().is_none_or(is) {
            return Ok(false);
        }
        if Hash::of(ask.file.as_bytes()).to_string() == sha256 {
            return Ok(true);
        }
        let Some(kept) = self.view_kept(who, &ask.view).await? else { return Ok(false) };
        let loaded = self.loaded(&kept, record).await?;
        let ground = self.facts().view_ground(|record| self.opens(who, &record.key, record), 0).await?;
        Ok(ground.text_of(&loaded.text, &loaded.view, &loaded.names) == ask.file)
    }

    /// Notes that these people asked for a version that was there already.
    async fn also_asked(&self, who: &Who, record: &Record, asked: &BTreeSet<Key>) -> Result<(), Error> {
        let Some(sha256) = file_of(&record.fact).filter(|_| !asked.is_empty()) else { return Ok(()) };
        for _ in 0..ROUNDS {
            let Some(kept) = self.view_here(who, record.key.clone()).await? else { return Ok(()) };
            // Without names there is nothing beside which the askers could stand.
            let Some(known) = self.kept_words(&kept.addresses(), &sha256).await? else { return Ok(()) };
            let (write, expected) = self.keep_names(&kept.key, &sha256, known.names, asked).await?;
            let Some(write) = write else { return Ok(()) };
            if self.commit(who, vec![write], vec![expected]).await?.is_some() {
                return Ok(());
            }
        }
        Err(Error::Busy)
    }

    /// Who asked for a task, and for those above it: an agent can have asked another one.
    async fn asked_for(&self, task: &Task) -> Result<BTreeSet<Key>, Error> {
        let mut all: BTreeSet<Key> = Key::parse(&task.asked_by).ok().into_iter().collect();
        let mut above = task.parent.clone();
        for _ in 0..MOST_ABOVE {
            let Some(key) = above else { break };
            let Ok((_, task)) = self.read_task(&key).await else { break };
            all.extend(Key::parse(&task.asked_by).ok().filter(|_| !matches!(task.state, State::Dropped(_))));
            above = task.parent;
        }
        Ok(all)
    }

    fn text_in(&self, sha256: &str) -> Result<String, Error> {
        let bytes = self.small_file(sha256).map_err(Error::Invalid)?;
        String::from_utf8(bytes)
            .map_err(|_| Error::Invalid(format!("`{FILE}` is no text: write it in UTF-8")))
    }

    fn keep_text(&self, text: &str) -> Result<FileRef, Error> {
        self.keep_file(text.as_bytes()).map_err(Error::Invalid)?;
        Ok(FileRef { sha256: Hash::of(text.as_bytes()).to_string(), size: text.len() as u64 })
    }
}

impl Kept {
    /// Where it stands, and then where it stood.
    fn addresses(&self) -> Vec<Key> {
        let left = self.versions.last().into_iter().flat_map(|newest| newest.addresses.iter().rev());
        std::iter::once(self.key.clone()).chain(left.map(|address| address.key.clone())).collect()
    }
}

/// The SHA-256 of the file of a view, if this is one.
fn file_of(fact: &Fact) -> Option<String> {
    Some(folder_of(&fact.value)?.remove(FILE)?.sha256)
}

/// The names of the views that stand in these looks, in their order.
fn names_in(show: &[Show]) -> Vec<String> {
    show.iter().flat_map(|one| one.view.iter().cloned().chain(names_in(&one.inner))).collect()
}
