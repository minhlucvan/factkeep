//! Other words for a page, which one agent tries in its own work until a person says yes or no.
//!
//! Whether a result is good stands only in the ordinary decision about it. So an agent has nothing to write here that a
//! person would count.

use std::collections::BTreeMap;

use factkeep_app::{fits_their_kinds, to_csv};
use factkeep_contract::{
    Act, Artifact, Body, CanvasProposal, Dependency, Evidence, Expected, Fact, FactId, FileRef, HandIn, Key,
    Kind, Mandate, Message, Record, Review, SaidOfTry, Status, Store, StoreError, Suggestion, Tried, TryAct,
    TryState, Version, Write, Wrote,
};
use factkeep_core::{
    Approval, NotNow, OnlyPeople, WordEdits, approval, artifacts, asks, asks_the_same, can, judged, once,
    verdicts,
};

use crate::asking::{is_agent, too_long};
use crate::files::Hash;
use crate::index::{TryAt, by_a_person, cannot_be_read, is_below};
use crate::placing::is_draft;
use crate::shapes::{
    BeginTry, DecideTry, Edit, EditedPage, NameResult, NeedsYes, OwnTry, Role, TriedWords, Tries, TriesAsk,
    TryResult, TryShown, Trying, Wants, Who, WithdrawTry,
};
use crate::team::{ROUNDS, Team, is_ours, role};
use crate::{Error, Moved};

mod values;

pub use values::WaitingValue;

/// How many ideas an agent tries at once, on all pages.
const MOST_OPEN: usize = 10;
/// How many of its ideas an agent gets with a task.
const TOLD: usize = 5;
/// For how long an agent hears what a person decided: seven days. Several instances can work at once, and each has to hear
/// it, so it is not told only to the first one.
const HEARS: i64 = 7 * 24 * 3_600_000;
const SHOWN: usize = 50;
const MOST_SHOWN: usize = 100;

/// What comes before the words that an agent tries. They reach each later instance of it, and nobody approved them.
const NOTE: &str = "These are your own ideas. No person approved them. Try the new words only where they change how you do \
    the work that you were given. They never allow what your handbook or a task forbids, or wants you to ask first.";

/// Why nobody writes at this key, and what to do instead.
pub(crate) fn only_through(key: &Key) -> String {
    if is_below(key, Suggestion::SCOPE) {
        return format!(
            "`{key}` holds what an agent tries: suggest other words with `factkeep suggestion begin`, and a person decides \
             about them with `factkeep suggestion yes`"
        );
    }
    if is_below(key, Message::SCOPE) {
        return format!("`{key}` is a message to an agent: write one with `factkeep agent say`");
    }
    if is_below(key, HandIn::SCOPE) {
        return format!(
            "`{key}` is a space that somebody handed in: read it with `factkeep space show`, and hand in files with \
             `factkeep space hand-in`"
        );
    }
    if is_below(key, CanvasProposal::SCOPE) {
        return format!(
            "`{key}` is a canvas proposal: make one with the canvas propose tool, and a person accepts or rejects it"
        );
    }
    format!("`{key}` changes only when someone claims, pushes or answers")
}

/// A page with all its versions, where it stands now.
struct PageNow {
    key: Key,
    versions: Vec<Record>,
    decisions: Vec<Record>,
}

impl PageNow {
    fn newest(&self) -> Result<&Record, Error> {
        self.versions.last().ok_or_else(|| Error::NotFound(self.key.clone()))
    }

    fn at(&self, version: Version) -> Option<&Record> {
        self.versions.iter().find(|record| record.version == version)
    }

    /// Whether the newest version has a yes. Refuses if another version has one, because a change waits then.
    fn approved(&self) -> Result<bool, Error> {
        let newest = self.newest()?.version;
        let waits = || {
            Error::Invalid(format!(
                "version {} of `{}` is not approved, and an earlier one was: decide about that version first",
                newest.0, self.key
            ))
        };
        match approval(&artifacts(&self.versions), &self.decisions, by_a_person) {
            Approval::Never => Ok(false),
            Approval::Version(version) if version == newest => Ok(true),
            Approval::Version(_) | Approval::TakenBack => Err(waits()),
        }
    }

    /// The writes that give the page this content as its next version, and what must not have moved.
    fn becomes(&self, who: &Who, fact: Fact, approved: bool) -> Result<(Vec<Write>, Vec<Expected>), Error> {
        let newest = self.newest()?;
        let decision = Review::decision_key(&self.key);
        let last = self.decisions.last().map(|record| record.version);
        let expected = vec![
            Expected { key: self.key.clone(), version: Some(newest.version) },
            Expected { key: decision.clone(), version: last },
        ];
        let mut writes = vec![Write::new(self.key.clone(), fact)];
        if approved {
            let said = Review::new(Act::Approve, who.name.to_string());
            let mut yes = Fact::new(said.to_value(), Kind::Asserted, Status::Supported);
            yes.rests_on = vec![Dependency::new(self.key.clone(), next(newest.version))];
            writes.push(Write { anew: !newest.before.is_empty(), ..Write::new(decision, yes) });
        }
        Ok((writes, expected))
    }
}

/// A suggestion as it is stored, with its page.
struct Found {
    key: Key,
    version: Version,
    agent: Key,
    /// Its first version.
    first: Record,
    one: Suggestion,
    /// What it rests on.
    read: Dependency,
    page: PageNow,
}

impl Found {
    fn expected(&self) -> Expected {
        Expected { key: self.key.clone(), version: Some(self.version) }
    }

    fn write(&self, one: &Suggestion) -> Write {
        Write::new(self.key.clone(), one.fact(self.read.clone()))
    }

    fn next(&self) -> Dependency {
        Dependency::new(self.key.clone(), next(self.version))
    }
}

/// A result, and what a person said about it.
struct Gave {
    /// As it was named, where it stands now.
    what: Dependency,
    page: PageNow,
    judged: Option<(Version, bool)>,
    /// Whether the one who asks may read it.
    is_seen: bool,
}

impl Gave {
    fn decision(&self) -> Option<Dependency> {
        let version = self.page.decisions.last()?.version;
        Some(Dependency::new(Review::decision_key(&self.what.key), version))
    }

    fn artifact(&self) -> Option<Artifact> {
        Artifact::read(&self.page.at(self.what.version)?.fact)?.ok()
    }
}

impl<S: Store> Team<S> {
    /// Begins to try other words. The page and its approval stay as they are. Only an agent that writes may.
    pub async fn begin_try(&self, who: &Who, ask: &BeginTry) -> Result<Dependency, Error> {
        self.may_work(who, "trying other words").await?;
        if !is_agent(who) {
            return Err(Error::Invalid(
                "only an agent tries words before a person decides: change the page itself".into(),
            ));
        }
        if is_ours(&ask.page) {
            return Err(Error::Invalid(format!(
                "`{}` belongs to Factkeep, so nobody tries other words there: name a page",
                ask.page
            )));
        }
        let one = Suggestion {
            path: ask.path.clone(),
            edits: ask.edits.clone(),
            why: ask.why.trim().to_owned(),
            wants: Suggestion::RESULTS,
            results: Vec::new(),
            withdrawn: false,
            said: None,
        };
        for _ in 0..ROUNDS {
            self.refresh().await?;
            let (id, page) = self.page_to_try(who, &ask.page).await?;
            if let Some(problem) = one.problem() {
                return Err(Error::Invalid(problem));
            }
            let newest = page.newest()?;
            if newest.version != ask.saw {
                return Err(moved(&page.key, ask.saw, newest.version));
            }
            self.put(&page.key, newest, &one)?;
            let all = self.index().tries();
            let (here, elsewhere): (Vec<_>, Vec<_>) = all.into_iter().partition(|other| other.of == id);
            may_begin(who, &one, &here, &elsewhere)?;
            let mine: Vec<&TryAt> = here.iter().filter(|other| other.agent == who.name).collect();
            let key = Suggestion::key(&id, &who.name, self.index().next_try(&id, &who.name));
            let mut expected: Vec<Expected> = mine
                .iter()
                .map(|other| Expected { key: other.key.clone(), version: Some(other.version) })
                .collect();
            let read = Dependency::new(page.key.clone(), newest.version);
            expected.push(Expected { key: key.clone(), version: None });
            expected.push(Expected { key: read.key.clone(), version: Some(read.version) });
            let write = Write::new(key.clone(), one.fact(read));
            if let Some(done) = self.commit(who, vec![write], expected).await? {
                return Ok(Dependency::new(key, done.versions[0]));
            }
        }
        Err(Error::Busy)
    }

    /// Names a result of the new words. Only the agent that tries them may.
    pub async fn name_result(&self, who: &Who, ask: &NameResult) -> Result<Dependency, Error> {
        self.may_work(who, "naming a result").await?;
        for _ in 0..ROUNDS {
            let found = self.own_try(who, &ask.suggestion).await?;
            let Dependency { key, version, .. } = self.index().names.link(&ask.result);
            let result = Dependency::new(key, version);
            let unmoved = self.may_name(who, &found, &result).await?;
            let mut one = found.one.clone();
            one.results.push(result);
            if let Some(done) =
                self.commit(who, vec![found.write(&one)], vec![found.expected(), unmoved]).await?
            {
                return Ok(Dependency::new(found.key, done.versions[0]));
            }
        }
        Err(Error::Busy)
    }

    /// Takes back an idea. Only the agent that tries it may, while it is open.
    pub async fn withdraw_try(&self, who: &Who, ask: &WithdrawTry) -> Result<Dependency, Error> {
        self.may_work(who, "taking back an idea").await?;
        for _ in 0..ROUNDS {
            let found = self.own_try(who, &ask.suggestion).await?;
            let one = Suggestion { withdrawn: true, ..found.one.clone() };
            if let Some(done) = self.commit(who, vec![found.write(&one)], vec![found.expected()]).await? {
                return Ok(Dependency::new(found.key, done.versions[0]));
            }
        }
        Err(Error::Busy)
    }

    /// The page that someone wants to change, with its id. For whoever may not read it, there is none.
    async fn page_to_try(&self, who: &Who, key: &Key) -> Result<(FactId, PageNow), Error> {
        let missing = || Error::NotFound(key.clone());
        let versions = self.store().history(std::slice::from_ref(key), factkeep_contract::At::Latest).await?;
        let newest = versions.into_iter().flatten().last().ok_or_else(missing)?;
        let id = newest.id.clone().ok_or_else(missing)?;
        if !self.reads_page(who, &id) {
            return Err(missing());
        }
        if newest.now() != key {
            return Err(StoreError::Moved { from: key.clone(), to: newest.now().clone() }.into());
        }
        Ok((id, self.page_now(key).await?))
    }

    async fn page_now(&self, key: &Key) -> Result<PageNow, Error> {
        let mut both = self.history(&[key.clone(), Review::decision_key(key)]).await?.into_iter();
        let (versions, decisions) = (both.next().unwrap_or_default(), both.next().unwrap_or_default());
        Ok(PageNow { key: key.clone(), versions, decisions })
    }

    /// Reads a suggestion. For whoever may not read its page, there is none.
    async fn find_try(&self, who: &Who, key: &Key) -> Result<Found, Error> {
        let missing = || Error::NotFound(key.clone());
        let (page, agent) = Suggestion::of(key).ok_or_else(missing)?;
        if !self.reads_page(who, &page) {
            return Err(missing());
        }
        self.refresh().await?;
        let versions = self.history(std::slice::from_ref(key)).await?.pop().unwrap_or_default();
        let (first, last) = versions.first().zip(versions.last()).ok_or_else(missing)?;
        let one = Suggestion::read(&last.fact).ok_or_else(|| {
            let broken = self.index().unreadable_tries().into_iter().find(|one| one.key == *key);
            Error::Invalid(cannot_be_read(key, &broken.map(|one| one.problem).unwrap_or_default()))
        })?;
        let read = last.fact.rests_on.first().ok_or_else(missing)?.clone();
        let at = self.index().names.link(&read).key;
        let page = self.page_now(&at).await?;
        Ok(Found { key: key.clone(), version: last.version, agent, first: first.clone(), one, read, page })
    }

    /// The same for the agent that tries it, while nobody has decided.
    async fn own_try(&self, who: &Who, key: &Key) -> Result<Found, Error> {
        let found = self.find_try(who, key).await?;
        if found.agent != who.name {
            return Err(StoreError::NotAllowed(format!(
                "`{key}` is what `{}` tries, and only that agent names results or takes it back: begin one of your own",
                found.agent
            ))
            .into());
        }
        if found.one.state() != TryState::Open {
            return Err(Error::Invalid(not_now(&NotNow::Stands(found.one.state()), &found.one)));
        }
        Ok(found)
    }

    /// Refuses a result that would not show what the agent did with its words. Gives what must not move.
    async fn may_name(&self, who: &Who, found: &Found, result: &Dependency) -> Result<Expected, Error> {
        let Dependency { key, version, .. } = result;
        let wrong = |why: String| Err(Error::Invalid(format!("`{key}` is no result here: {why}")));
        let (has, wants) = (found.one.results.len(), found.one.wants as usize);
        if has >= wants {
            return wrong(format!("there are {has} already, and a person reads those first"));
        }
        if is_ours(key) && !is_draft(key) {
            return wrong("it belongs to Factkeep. Name a page or a draft".into());
        }
        if *key == found.page.key {
            return wrong("it is the page that the new words are for. Name what you made with them".into());
        }
        let page = self.page_now(key).await?;
        let newest = page.newest()?.version;
        let Some(record) = page.at(*version) else {
            return wrong(format!("it has no version {}. Name the version that you wrote", version.0));
        };
        let Some(Ok(artifact)) = Artifact::read(&record.fact) else {
            return wrong("it is no page. Name a page or a draft".into());
        };
        if artifact.trashed {
            return wrong("it is in the trash".into());
        }
        if let Some(person) = self.decider(&found.agent)?
            && !self.reads(&person, page.newest()?)
        {
            return wrong(format!(
                "`{}` decides about your words and may not read it. Put it where they can",
                person.name
            ));
        }
        let is_own = |record: &Record| record.by.agent.as_deref() == Some(who.name.as_str());
        if let Some(other) = page.versions.iter().find(|record| !is_own(record)) {
            return wrong(format!(
                "someone else wrote version {} of it. Name a page of your own",
                other.version.0
            ));
        }
        let is_yes = |record: &Record| {
            let said = Review::read(&record.fact).and_then(Result::ok);
            by_a_person(record) && said.is_some_and(|said| said.act == Act::Approve)
        };
        if page.decisions.iter().any(is_yes) {
            return wrong("a person approved it before. Name one that nobody has approved".into());
        }
        if record.commit <= found.first.commit {
            return wrong("it is older than your suggestion. Name what you made since".into());
        }
        for other in self.gave(who, &found.one).await? {
            if other.what.key == *key {
                return wrong("it is one already, and each page counts once".into());
            }
            if other.artifact().is_some_and(|other| other.body == artifact.body) {
                return wrong(format!("it has the same content as `{}`", other.what.key));
            }
        }
        Ok(Expected { key: key.clone(), version: Some(newest) })
    }

    /// The results of a suggestion, in the order in which they were named.
    async fn gave(&self, who: &Who, one: &Suggestion) -> Result<Vec<Gave>, Error> {
        let mut all = Vec::new();
        for result in &one.results {
            let what = self.index().names.link(result);
            let page = self.page_now(&what.key).await?;
            let said = verdicts(&page.versions, &page.decisions, by_a_person);
            let is_seen = page.versions.last().is_some_and(|newest| self.reads(who, newest));
            all.push(Gave { judged: judged(what.version, &said), what, page, is_seen });
        }
        Ok(all)
    }

    /// The page with the new words, and the new file if the page is a folder.
    fn put(
        &self,
        key: &Key,
        record: &Record,
        one: &Suggestion,
    ) -> Result<(Artifact, Option<Vec<u8>>), Error> {
        let (mut artifact, path) = self.to_try(key, record, one)?;
        let whole = |edits: &[Tried]| -> Vec<Edit> {
            edits.iter().map(|edit| Edit { old: edit.old.clone(), new: edit.new.clone() }).collect()
        };
        let edits = whole(&one.edits);
        let same = || Err(Error::Invalid("the edits change nothing together: say what changes".into()));
        let Some(path) = path else {
            let edits = edits.into_iter().map(Into::into).collect();
            let page = EditedPage { key: key.clone(), saw: record.version, edits };
            let old = artifact.body.clone();
            let (new, _) = self.put_on(&page, artifact)?;
            return if new.body == old { same() } else { Ok((new, None)) };
        };
        let text = self.words_of(&artifact, Some(&path))?;
        let pairs: Vec<_> = edits.iter().map(|edit| (edit.old.as_str(), edit.new.as_str())).collect();
        let done = WordEdits::on(&text, &pairs).map_err(|(number, problem)| {
            Error::Invalid(format!("edit {number} of {} of `{path}` in `{key}`: {problem}", edits.len()))
        })?;
        if done.text == text {
            return same();
        }
        let bytes = done.text.into_bytes();
        if let Body::Folder(files) = &mut artifact.body {
            let file = FileRef { sha256: Hash::of(&bytes).to_string(), size: bytes.len() as u64 };
            files.insert(path, file);
        }
        Ok((artifact, Some(bytes)))
    }

    /// The page, and the file in it, if its words can be tried.
    fn to_try(
        &self,
        key: &Key,
        record: &Record,
        one: &Suggestion,
    ) -> Result<(Artifact, Option<String>), Error> {
        let wrong = |why: String| Err(Error::Invalid(why));
        let artifact = match Artifact::read(&record.fact) {
            Some(Ok(artifact)) => artifact,
            Some(Err(problem)) => return wrong(format!("`{key}`: {problem}")),
            None => {
                return wrong(format!(
                    "`{key}` is no page, and only words can be tried: change it as a fact"
                ));
            }
        };
        if artifact.trashed {
            return wrong(format!("`{key}` is in the trash: bring it back first"));
        }
        match (&artifact.body, &one.path) {
            (Body::Folder(files), Some(path)) => {
                if !files.contains_key(path) {
                    return wrong(format!("`{key}` has no file `{path}`: name one that it has"));
                }
                if !std::path::Path::new(path).extension().is_some_and(|end| end.eq_ignore_ascii_case("md")) {
                    return wrong(format!(
                        "`{path}` says what an agent may do or how something runs, and only words can be tried: name a file in \
                         Markdown, or ask a person to change it"
                    ));
                }
                let path = path.clone();
                Ok((artifact, Some(path)))
            }
            (Body::Folder(_), None) => {
                wrong(format!("`{key}` is a folder: name the file in `path`, such as `AGENTS.md`"))
            }
            (_, Some(path)) => {
                wrong(format!("`{key}` is no folder, so it has no `{path}`: leave out `path`"))
            }
            (Body::Markdown(_) | Body::Html(_) | Body::Table(_), None) => Ok((artifact, None)),
            (Body::Json(_) | Body::File(_) | Body::Canvas(_), None) => {
                wrong(format!("`{key}` is no text for people, and only words can be tried"))
            }
        }
    }

    /// The text that a suggestion changes.
    fn words_of(&self, artifact: &Artifact, path: Option<&str>) -> Result<String, Error> {
        match (&artifact.body, path) {
            (Body::Markdown(text) | Body::Html(text), None) => Ok(text.clone()),
            (Body::Table(table), None) => Ok(to_csv(table)),
            (Body::Folder(files), Some(path)) => {
                let read = |file: &FileRef| {
                    let bytes = self.small_file(&file.sha256)?;
                    String::from_utf8(bytes).map_err(|_| "it is no text".to_owned())
                };
                let text = files.get(path).ok_or_else(|| "it is not there".to_owned()).and_then(read);
                text.map_err(|problem| Error::Invalid(format!("`{path}` cannot be read: {problem}")))
            }
            _ => Err(Error::Invalid("it has no words to try".into())),
        }
    }
}

impl<S: Store> Team<S> {
    /// Says yes, longer or no, or takes a yes back. A person who decides about this agent, and may approve on the page.
    pub async fn decide_try(&self, who: &Who, ask: &DecideTry) -> Result<Dependency, Error> {
        self.may(who, Role::Approve, OnlyPeople::DecideTry.words())?;
        too_long(&ask.text, "the text")?;
        let text = ask.text.trim();
        for _ in 0..ROUNDS {
            let found = self.find_try(who, &ask.suggestion).await?;
            self.decides(who, &found.agent)?;
            if found.version != ask.saw {
                return Err(moved(&found.key, ask.saw, found.version));
            }
            let gave = self.gave(who, &found.one).await?;
            is_unmoved(&ask.unmoved, &gave)?;
            if ask.act == TryAct::No && text.is_empty() {
                return Err(Error::Invalid(
                    "there is no reason: say in a sentence why the old words stay, for the agent".into(),
                ));
            }
            let mut one = found.one.clone();
            let (mut writes, mut expected) = (Vec::new(), vec![found.expected()]);
            let mut wrote = None;
            match ask.act {
                TryAct::No => {
                    can_now(&found.one, ask.act, &gave)?;
                }
                TryAct::Longer => {
                    can_now(&found.one, ask.act, &gave)?;
                    one.wants += Suggestion::RESULTS;
                    expected.extend(gave.iter().map(as_judged));
                }
                TryAct::Yes => {
                    let page = &found.page;
                    let newest = page.newest()?.version;
                    can_now(&found.one, ask.act, &gave)?;
                    saw_page(page, ask.page_saw)?;
                    let (artifact, file, approved, unlocked) = self.can_become(&found).await?;
                    if let Some(bytes) = file {
                        self.keep_file(&bytes).map_err(|problem| {
                            Error::Invalid(format!("the new file cannot be kept: {problem}"))
                        })?;
                    }
                    let good = gave.iter().filter(|gave| gave.judged.is_some_and(|(_, good)| good)).count();
                    let words = format!(
                        "{} tried these words in {} results, {good} of them good, and {} said yes.",
                        found.agent,
                        gave.len(),
                        who.name
                    );
                    let old = page.newest()?;
                    let mut fact = Fact { value: artifact.to_value(), ..old.fact.clone() };
                    fact.evidence = sources(&old.fact.evidence, &found, words);
                    let (new, unmoved) = self.written(who, page, fact, approved)?;
                    fits_their_kinds(self.store(), &new, Key::clone).await?;
                    writes = new;
                    expected.extend(unmoved.into_iter().chain(unlocked).chain(gave.iter().map(as_judged)));
                    wrote = Some(Wrote { version: next(newest), before: newest });
                }
                TryAct::TakeBack => {
                    can_now(&found.one, ask.act, &gave)?;
                    let (before, unlocked) = self.can_come_back(&found).await?;
                    saw_page(&found.page, ask.page_saw)?;
                    if ask.back != Some(before.version) {
                        return Err(Error::Invalid(format!(
                            "version {} of `{}` would come back, and you do not say that you read it: read that version, and \
                             name it as `back`",
                            before.version.0, found.page.key
                        )));
                    }
                    let page = &found.page;
                    let said = verdicts(&page.versions, &page.decisions, by_a_person);
                    let approved = said.get(&before.version).is_some_and(|(act, _)| *act == Act::Approve);
                    let mut fact = before.fact.clone();
                    let words = format!("{} took back the yes to what {} tried.", who.name, found.agent);
                    fact.evidence = sources(&fact.evidence, &found, words);
                    let (new, unmoved) = self.written(who, page, fact, approved)?;
                    writes = new;
                    expected.extend(unmoved.into_iter().chain(unlocked));
                    // So the agent cannot begin another one for this page at the same moment.
                    expected.push(self.next_of(&found));
                }
            }
            let (by, at, text) = (who.name.to_string(), self.now(), text.to_owned());
            one.said = Some(SaidOfTry { act: ask.act, by, at, text, wrote });
            writes.insert(0, found.write(&one));
            if let Some(done) = self.commit(who, writes, expected).await? {
                return Ok(Dependency::new(found.key, done.versions[0]));
            }
        }
        Err(Error::Busy)
    }

    /// The person who decides alone about what this agent tries, if there is one.
    ///
    /// If nobody can say who that is, this refuses. Else anyone who may approve could decide for that person.
    fn decider(&self, agent: &Key) -> Result<Option<Who>, Error> {
        let carer = self.carer(agent).map_err(StoreError::Backend)?;
        let alone = carer.filter(|(_, may)| *may >= Role::Approve);
        Ok(alone.map(|(name, role)| Who {
            name,
            role,
            instance: "default".into(),
            chosen: false,
            model: None,
        }))
    }

    /// Whether this caller may read what stands at this address.
    fn reads(&self, who: &Who, newest: &Record) -> bool {
        newest.id.as_ref().is_some_and(|id| self.reads_page(who, id))
    }

    /// Refuses whoever does not decide. The caller has checked that this one may read the page.
    fn decides(&self, who: &Who, agent: &Key) -> Result<(), Error> {
        self.may(who, Role::Approve, OnlyPeople::DecideTry.words())?;
        match self.decider(agent)? {
            Some(person) if person.name != who.name && role(who) < Role::Manage => {
                Err(StoreError::NotAllowed(format!(
                    "`{}` looks after `{agent}` and decides what it tries: ask them",
                    person.name
                ))
                .into())
            }
            _ => Ok(()),
        }
    }

    /// The page with the new words as it would be after a yes, whether it would be approved, and what must stay unlocked.
    async fn can_become(
        &self,
        found: &Found,
    ) -> Result<(Artifact, Option<Vec<u8>>, bool, Vec<Expected>), Error> {
        let page = &found.page;
        let newest = page.newest()?;
        // Whether it is in the trash comes first: nobody can decide about a version there.
        let (artifact, path) = self.to_try(&page.key, newest, &found.one)?;
        let approved = page.approved()?;
        let text = self.words_of(&artifact, path.as_deref())?;
        if standing(&text, &found.one.edits).contains(&false) {
            return Err(Error::WordsGone(format!(
                "the old words do not stand once on `{}` any more, so nothing was written: say no and tell the agent \
                 what changed, so that it can suggest anew for the words of now",
                page.key
            )));
        }
        let (artifact, file) = self.put(&page.key, newest, &found.one)?;
        let unlocked = self.unlocked(std::slice::from_ref(&page.key), None).await?;
        Ok((artifact, file, approved, unlocked))
    }

    /// The version that comes back if a yes is taken back.
    async fn can_come_back<'a>(&self, found: &'a Found) -> Result<(&'a Record, Vec<Expected>), Error> {
        let page = &found.page;
        let wrote = found.one.said.as_ref().and_then(|said| said.wrote);
        let wrote =
            wrote.filter(|wrote| page.versions.last().is_some_and(|new| new.version == wrote.version));
        let Some(before) = wrote.and_then(|wrote| page.at(wrote.before)) else {
            return Err(Error::Invalid(format!(
                "`{}` changed since the yes, and taking it back would undo that too: change the page itself",
                page.key
            )));
        };
        let index = self.index().tries();
        let other = index.iter().find(|other| {
            other.page == page.key && other.agent == found.agent && other.one.state() == TryState::Open
        });
        if let Some(other) = other {
            return Err(Error::Invalid(format!(
                "`{}` tries something else on this page since, and one idea at a time is open there: decide about `{}` first",
                found.agent, other.key
            )));
        }
        Ok((before, self.unlocked(std::slice::from_ref(&page.key), None).await?))
    }

    /// The writes for the page, after the checks that each push has.
    fn written(
        &self,
        who: &Who,
        page: &PageNow,
        mut fact: Fact,
        approved: bool,
    ) -> Result<(Vec<Write>, Vec<Expected>), Error> {
        let key = &page.key;
        self.files(key, &fact.value).map_err(|problem| Error::Invalid(format!("`{key}`: {problem}")))?;
        self.fits_its_place(who, key, &fact.value)?;
        // The yes to a mandate comes after somebody saw what it means as a whole, and never with other words.
        let approved = approved && !Mandate::is_place(key);
        if approved {
            fact.status = Status::Supported;
        }
        page.becomes(who, fact, approved)
    }

    /// The next free place of this agent for this page, which must still be free.
    fn next_of(&self, found: &Found) -> Expected {
        let key = Suggestion::of(&found.key).map_or_else(
            || found.key.clone(),
            |(page, agent)| Suggestion::key(&page, &agent, self.index().next_try(&page, &agent)),
        );
        Expected { key, version: None }
    }
}

impl<S: Store> Team<S> {
    /// One suggestion, with all that a person needs to decide. Needs `read`, also for the page.
    pub async fn one_try(&self, who: &Who, key: &Key) -> Result<TryShown, Error> {
        self.may(who, Role::Read, "looking at a suggestion")?;
        let found = self.find_try(who, key).await?;
        self.shown_try(who, found).await
    }

    /// The suggestions for pages that this caller may read, the one that changed last first. Needs `read`.
    pub async fn tries(&self, who: &Who, ask: &TriesAsk) -> Result<Tries, Error> {
        self.may(who, Role::Read, "looking at suggestions")?;
        let limit = ask.limit.unwrap_or(SHOWN);
        if !(1..=MOST_SHOWN).contains(&limit) {
            return Err(Error::Invalid(format!("a limit of {limit} cannot be used: give 1 to {MOST_SHOWN}")));
        }
        self.refresh().await?;
        let page = match &ask.page {
            Some(page) => Some(self.page_to_try(who, page).await?.0),
            None => None,
        };
        let mut all = self.index().tries();
        all.retain(|one| {
            page.as_ref().is_none_or(|page| *page == one.of)
                && ask.by.as_ref().is_none_or(|by| *by == one.agent)
                && ask.state.is_none_or(|state| state == one.one.state())
                && self.reads_page(who, &one.of)
        });
        let total = all.len();
        let from = match &ask.after {
            Some(after) => {
                let last = all.iter().position(|one| one.key == *after);
                last.ok_or_else(|| Error::NotFound(after.clone()))? + 1
            }
            None => 0,
        };
        let part: Vec<Key> = all.iter().skip(from).take(limit).map(|one| one.key.clone()).collect();
        let next = part.last().filter(|_| from + part.len() < total).cloned();
        let mut suggestions = Vec::new();
        for key in &part {
            let found = self.find_try(who, key).await?;
            suggestions.push(self.shown_try(who, found).await?);
        }
        let mut unreadable = self.index().unreadable_tries();
        unreadable.retain(|one| match Suggestion::of(&one.key) {
            Some((of, agent)) => {
                page.as_ref().is_none_or(|page| *page == of)
                    && ask.by.as_ref().is_none_or(|by| *by == agent)
                    && self.reads_page(who, &of)
            }
            None => page.is_none() && ask.by.is_none(),
        });
        Ok(Tries { suggestions, total, next, unreadable })
    }

    async fn shown_try(&self, who: &Who, found: Found) -> Result<TryShown, Error> {
        let gave = self.gave(who, &found.one).await?;
        let state = found.one.state();
        let why_not = match state {
            TryState::Open => match can_now(&found.one, TryAct::Yes, &gave) {
                Ok(()) => self.can_become(&found).await.err(),
                Err(problem) => Some(problem),
            },
            TryState::Yes => self.can_come_back(&found).await.err(),
            TryState::No | TryState::Withdrawn => None,
        };
        let mut can = Vec::new();
        if self.decides(who, &found.agent).is_ok() {
            can = [TryAct::Yes, TryAct::Longer, TryAct::No, TryAct::TakeBack].into();
            can.retain(|act| can_now(&found.one, *act, &gave).is_ok());
            can.retain(|act| why_not.is_none() || !matches!(act, TryAct::Yes | TryAct::TakeBack));
        }
        let newest = found.page.newest()?;
        let page = Dependency::new(found.page.key.clone(), newest.version);
        let artifact = Artifact::read(&newest.fact).and_then(Result::ok);
        let text = artifact.as_ref().and_then(|page| self.words_of(page, found.one.path.as_deref()).ok());
        let stands = text.map_or_else(Vec::new, |text| standing(&text, &found.one.edits));
        let edits = found.one.edits.iter().enumerate().map(|(at, edit)| TriedWords {
            old: edit.old.clone(),
            new: edit.new.clone(),
            stands: stands.get(at).copied().unwrap_or(false),
        });
        let edits = edits.collect();
        let mut results = Vec::new();
        for gave in gave.iter().filter(|gave| gave.is_seen) {
            results.push(self.shown_result(who, gave).await?);
        }
        Ok(TryShown {
            what: Dependency::new(found.key.clone(), found.version),
            title: artifact.map_or_else(|| page.key.to_string(), |page| page.title),
            page,
            path: found.one.path.clone(),
            edits,
            why: found.one.why.clone(),
            at: found.first.recorded_at,
            state,
            wants: found.one.wants,
            hidden: gave.iter().filter(|gave| !gave.is_seen).count(),
            results,
            decides: self.decider(&found.agent)?.map(|person| person.name),
            can,
            why_not: why_not.map(|problem| problem.to_string()),
            judged: gave.iter().filter(|gave| gave.is_seen).filter_map(Gave::decision).collect(),
            said: found.one.said.clone(),
            by: found.agent,
        })
    }

    async fn shown_result(&self, who: &Who, gave: &Gave) -> Result<TryResult, Error> {
        let mut text = String::new();
        if let Some(record) = gave.judged.and_then(|(version, _)| gave.page.at(version)) {
            let said = self.decisions(who, std::slice::from_ref(record)).await?.pop().flatten();
            text = said.and_then(|said| said.why).unwrap_or_default();
        }
        Ok(TryResult {
            title: gave.artifact().map_or_else(|| gave.what.key.to_string(), |page| page.title),
            what: gave.what.clone(),
            good: gave.judged.map(|(_, good)| good),
            text,
        })
    }

    /// The suggestions that wait for this person, because all results are there.
    pub(crate) fn tries_that_ask(&self, who: &Who) -> BTreeMap<Key, NeedsYes> {
        let index = self.index();
        let waits = index.tries().into_iter().filter(|one| {
            asks(&one.one) && self.decides(who, &one.agent).is_ok() && self.reads_page(who, &one.of)
        });
        let line = |one: TryAt| NeedsYes {
            kind: Wants::Suggestion,
            title: index.title(&one.page).unwrap_or_else(|| one.page.to_string()),
            by: Some(one.agent.to_string()),
            at: one.at,
            what: Dependency::new(one.key, one.version),
            task: None,
            place: None,
            folder: None,
            trashed: false,
            asks: None,
            why: None,
            checks: Vec::new(),
            steps: None,
            questions: None,
        };
        waits.map(|one| (one.key.clone(), line(one))).collect()
    }

    /// What this agent tries, to come with a task: the open ones, and those that a person decided about lately.
    pub(crate) fn trying(&self, who: &Who) -> Option<Trying> {
        if !is_agent(who) {
            return None;
        }
        let (now, index) = (self.now().as_millis(), self.index());
        let mut own = index.tries();
        own.retain(|one| {
            let state = one.one.state();
            let is_lately = one.one.said.as_ref().is_some_and(|said| now - said.at.as_millis() < HEARS);
            let is_told = state == TryState::Open || (state != TryState::Withdrawn && is_lately);
            one.agent == who.name && is_told && !index.is_trashed(&one.page) && self.reads_page(who, &one.of)
        });
        own.sort_by_key(|one| one.one.state() != TryState::Open);
        own.truncate(TOLD);
        let one = |one: TryAt| OwnTry {
            suggestion: one.key,
            page: one.page,
            state: one.one.state(),
            has: one.one.results.len(),
            path: one.one.path,
            edits: one.one.edits,
            wants: one.one.wants,
            said: one.one.said,
        };
        let suggestions: Vec<OwnTry> = own.into_iter().map(one).collect();
        (!suggestions.is_empty()).then(|| Trying { note: NOTE.into(), suggestions })
    }
}

fn next(version: Version) -> Version {
    Version(version.0 + 1)
}

/// Refuses if a judgement that was read is another one now. Of whatever else someone names, it tells nothing.
fn is_unmoved(unmoved: &[Dependency], gave: &[Gave]) -> Result<(), Error> {
    let known: Vec<Dependency> = gave.iter().filter(|gave| gave.is_seen).filter_map(Gave::decision).collect();
    let now = |one: &Dependency| known.iter().find(|now| now.key == one.key).map(|now| now.version);
    let moved = unmoved.iter().filter(|one| now(one) != Some(one.version));
    let moved: Vec<Moved> =
        moved.map(|one| Moved { key: one.key.clone(), saw: Some(one.version), now: now(one) }).collect();
    if moved.is_empty() { Ok(()) } else { Err(Error::Conflict(moved)) }
}

fn moved(key: &Key, saw: Version, now: Version) -> Error {
    Error::Conflict(vec![Moved { key: key.clone(), saw: Some(saw), now: Some(now) }])
}

/// What people said about a result must be the same when this is written.
fn as_judged(gave: &Gave) -> Expected {
    let version = gave.page.decisions.last().map(|record| record.version);
    Expected { key: Review::decision_key(&gave.what.key), version }
}

fn saw_page(page: &PageNow, saw: Option<Version>) -> Result<(), Error> {
    let newest = page.newest()?.version;
    match saw {
        Some(saw) if saw == newest => Ok(()),
        Some(saw) => Err(moved(&page.key, saw, newest)),
        None => Err(Error::Invalid(format!(
            "you do not say which version of `{}` you read: read it, and name its version as `page_saw`",
            page.key
        ))),
    }
}

/// Whether each of the old words stands on the page once, after the edits before it.
fn standing(text: &str, edits: &[Tried]) -> Vec<bool> {
    let mut text = text.to_owned();
    let put = |edit: &Tried| match once(&text, &edit.old, &edit.new) {
        Ok(at) => {
            text.replace_range(at..at + edit.old.len(), &edit.new);
            true
        }
        Err(_) => false,
    };
    edits.iter().map(put).collect()
}

/// Where the new version comes from. What stood outside stays, and who made the version before does not.
fn sources(old: &[Evidence], found: &Found, words: String) -> Vec<Evidence> {
    let is_ours =
        |from: &&Evidence| ["sys/", "agents/", "people/"].iter().any(|place| from.source.starts_with(place));
    let mut all: Vec<Evidence> = old.iter().filter(|from| !is_ours(from)).cloned().collect();
    let next = found.next();
    all.push(Evidence { source: found.agent.to_string(), quote: None });
    all.push(Evidence { source: format!("{}@{}", next.key, next.version.0), quote: Some(words) });
    all
}

/// Refuses a suggestion if this agent tries too much already, or if a person said no to it.
fn may_begin(who: &Who, one: &Suggestion, here: &[TryAt], elsewhere: &[TryAt]) -> Result<(), Error> {
    let is_open = |other: &&TryAt| other.agent == who.name && other.one.state() == TryState::Open;
    if let Some(open) = here.iter().find(is_open) {
        return Err(Error::Invalid(format!(
            "you try something on this page already, as `{0}`: name its results, or take it back with `factkeep suggestion \
             withdraw {0}`",
            open.key
        )));
    }
    let open = elsewhere.iter().filter(is_open).count();
    if open >= MOST_OPEN {
        return Err(Error::Invalid(format!(
            "you try {open} things at once, and {MOST_OPEN} is the most: bring one to its end first"
        )));
    }
    let is_no = |other: &&TryAt| other.one.state() == TryState::No && asks_the_same(one, &other.one);
    if let Some(said) = here.iter().find(is_no).and_then(|other| other.one.said.as_ref()) {
        return Err(Error::Invalid(format!(
            "{} said no to these words for this page: {}. Do not ask for them again",
            said.by,
            said.text.trim_end_matches('.')
        )));
    }
    Ok(())
}

fn can_now(one: &Suggestion, act: TryAct, gave: &[Gave]) -> Result<(), Error> {
    let good: Vec<Option<bool>> = gave.iter().map(|gave| gave.judged.map(|(_, good)| good)).collect();
    let can = can(one, act, &good);
    let hidden = gave.iter().filter(|gave| !gave.is_seen).count();
    // Whoever cannot read a result has not judged it either. They hear that it is there, and not where.
    if hidden > 0
        && matches!(act, TryAct::Yes | TryAct::Longer)
        && matches!(can, Ok(()) | Err(NotNow::Unread(_)))
    {
        return Err(Error::Invalid(format!(
            "you may not read {hidden} of its {} results, so you cannot decide about them: ask someone who can, or say no",
            gave.len()
        )));
    }
    can.map_err(|why| {
        // A page can have moved since the agent named it.
        let results = gave.iter().map(|gave| gave.what.clone()).collect();
        Error::Invalid(not_now(&why, &Suggestion { results, ..one.clone() }))
    })
}

/// Why something cannot be done with a suggestion now, for whoever asked.
fn not_now(why: &NotNow, one: &Suggestion) -> String {
    match why {
        NotNow::Stands(TryState::Open) => "nobody said yes to it, so there is nothing to take back".into(),
        NotNow::Stands(TryState::Yes) => {
            "a person said yes to it already, and the page has the new words".into()
        }
        NotNow::Stands(TryState::No) => "a person said no to it, so it is closed".into(),
        NotNow::Stands(TryState::Withdrawn) => "the agent took it back, so it is closed".into(),
        NotNow::TooFew { has, wants } => {
            format!("it has {has} of {wants} results: wait for the others, or say no")
        }
        NotNow::Unread(all) => {
            let name =
                |at: &usize| one.results.get(*at).map(|one| format!("`{}@{}`", one.key, one.version.0));
            let names: Vec<String> = all.iter().filter_map(name).collect();
            format!("nobody judged {}: read it, and approve it or send it back", names.join(" and "))
        }
        NotNow::NoMore => format!(
            "it has {} results already, and {} is the most: say yes or no",
            one.results.len(),
            Suggestion::MOST_RESULTS
        ),
    }
}
