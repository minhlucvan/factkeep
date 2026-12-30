//! Briefs: a person says what they need, an agent suggests the pages, and the person says which of them it writes.
//!
//! A brief is a task that writes nothing. When its pages are chosen, a second one writes them, and a third one is for the
//! person, to read the drafts. Both of these come from the first.

use std::collections::BTreeSet;

use factkeep_contract::{
    Brief, BriefPage, Closed, Dependency, Expected, Key, State, Store, Task, Version, Wanted, Write, is_today,
};
use factkeep_core::{OnlyPeople, has_power, holds};

use crate::asking::{a_title, count, too_long};
use crate::claiming::{Holding, needed};
use crate::error::{Error, Moved};
use crate::following::{MOST_ALIKE, name_for};
use crate::index::is_below;
use crate::placing::is_draft;
use crate::planning::last_holder;
use crate::shapes::{
    AskBrief, BriefAsk, BriefIs, BriefShown, Briefs, ChangeBrief, DropBrief, NewTask, Push, Role,
    SuggestPages, Who, WriteBrief,
};
use crate::team::{ROUNDS, Team, is_ours};
use crate::under::in_a_line;

/// So many pages come out of one brief.
const MOST_PAGES: usize = 30;
/// So many words of a brief without a place make the address of its place.
const FIRST_WORDS: usize = 6;
/// So many briefs one list has.
const LISTED: usize = 20;

/// A brief with the tasks that came from it.
struct Whole {
    key: Key,
    version: Version,
    task: Task,
    brief: Brief,
    writes: Option<Holding>,
    reads: Option<Holding>,
}

impl<S: Store> Team<S> {
    /// Asks an agent which pages it would write. Needs `work`, and a person.
    pub async fn ask_brief(&self, who: &Who, ask: &AskBrief) -> Result<BriefShown, Error> {
        self.may_as_a_person(who, OnlyPeople::GiveBrief)?;
        self.may_work(who, "giving a brief").await?;
        let words = needed(&ask.text, "the brief")?;
        if let Some(other) = ask.agent.as_ref().filter(|agent| !is_below(agent, "agents")) {
            return Err(Error::Invalid(format!(
                "`{other}` is no agent: name the one that shall write, such as `agents/writer`, or name none"
            )));
        }
        self.can_do_tasks(ask.agent.iter()).await?;
        let place = match &ask.place {
            Some(place) => self.a_place_for(who, place)?,
            None => self.a_new_place(&words)?,
        };
        let new = NewTask {
            title: in_a_line(&words),
            goal: words,
            agent: ask.agent.clone(),
            scope: Some(place.clone()),
            ..named("brief")
        };
        for _ in 0..ROUNDS {
            let making = self.make(who, std::slice::from_ref(&new), None).await?;
            let brief = Brief { place: place.clone(), pages: Vec::new(), from: None };
            if let Some(brief) =
                self.write_made(who, making, |task| task.brief = Some(brief), Vec::new()).await?
            {
                return self.shown(who, &brief).await;
            }
        }
        Err(Error::Busy)
    }

    /// Shows a brief. Any of its tasks leads to it. Needs `read`.
    pub async fn brief(&self, who: &Who, ask: &BriefAsk) -> Result<BriefShown, Error> {
        self.may(who, Role::Read, "looking at a brief")?;
        self.shown(who, &ask.brief).await
    }

    /// The briefs of whoever asks whose pages are not chosen yet, the newest first. Needs `read`.
    pub async fn briefs(&self, who: &Who) -> Result<Briefs, Error> {
        self.may(who, Role::Read, "looking at briefs")?;
        self.refresh().await?;
        let own = self.index().briefs_of(who.name.as_str());
        let mut briefs = Vec::new();
        for key in own {
            match self.shown(who, &key).await {
                Ok(one) if matches!(one.is, BriefIs::Asked | BriefIs::Thinks | BriefIs::Suggested) => {
                    briefs.push(one);
                }
                // One at a place that closed since, or that ended just now.
                Ok(_) | Err(Error::NotFound(_)) => continue,
                Err(error) => return Err(error),
            }
            if briefs.len() == LISTED {
                break;
            }
        }
        Ok(Briefs { briefs })
    }

    /// Suggests the pages of a brief that the caller holds, and ends the claim. Needs `work`.
    pub async fn suggest_pages(&self, who: &Who, ask: &SuggestPages) -> Result<BriefShown, Error> {
        self.may_work(who, "suggesting pages").await?;
        too_long(&ask.note, "the note")?;
        for _ in 0..ROUNDS {
            let mut holding = self.held(who, &ask.held).await?;
            let Some(brief) = holding.task.brief.as_mut().filter(|brief| brief.from.is_none()) else {
                return Err(Error::Invalid(format!(
                    "`{}` is no brief that waits for pages: give its result with `push`",
                    holding.key
                )));
            };
            brief.pages = self.can_be_written(&brief.place, &ask.pages)?;
            ask.note.trim().clone_into(&mut holding.task.note);
            holding.task.state = State::Done;
            if self.write_held(who, &holding, None).await?.is_some() {
                return self.shown(who, &ask.held.task).await;
            }
        }
        Err(Error::Busy)
    }

    /// Says a brief in other words, and asks for the pages again. Whoever looks at it now has to claim it again. Needs
    /// `work`, and whoever asked.
    pub async fn change_brief(&self, who: &Who, ask: &ChangeBrief) -> Result<BriefShown, Error> {
        let words = needed(&ask.text, "the brief")?;
        for _ in 0..ROUNDS {
            let Whole { key, version, mut task, mut brief, .. } =
                self.own_brief(who, &ask.brief, ask.saw).await?;
            brief.pages.clear();
            task.brief = Some(brief);
            task.title = in_a_line(&words);
            task.goal.clone_from(&words);
            task.changed = Some(Closed { by: who.name.to_string(), at: self.now() });
            task.note.clear();
            (task.state, task.tries) = (State::Open, 0);
            let writes = vec![Write::new(key.clone(), task.fact())];
            let expected = vec![Expected { key: key.clone(), version: Some(version) }];
            if self.commit(who, writes, expected).await?.is_some() {
                return self.shown(who, &key).await;
            }
        }
        Err(Error::Busy)
    }

    /// Lets the agent write these pages, each as a draft. Needs `work`, and whoever asked.
    pub async fn write_brief(&self, who: &Who, ask: &WriteBrief) -> Result<BriefShown, Error> {
        for _ in 0..ROUNDS {
            let Whole { key, version, mut task, brief, .. } =
                self.own_brief(who, &ask.brief, ask.saw).await?;
            if task.state != State::Done {
                return Err(Error::Invalid(format!(
                    "the agent has not suggested the pages of `{key}` yet: wait for them, or drop it"
                )));
            }
            let pages = self.can_be_written(&brief.place, &ask.pages)?;
            let form = |page: &BriefPage| match page.about.as_str() {
                "" => format!("a page called “{}”", page.title),
                about => format!("a page called “{}”: {about}", page.title),
            };
            let gives = |page: &BriefPage| Wanted { key: page.key.clone(), form: form(page) };
            let writes = NewTask {
                title: task.title.clone(),
                goal: what_to_write(&task, &pages),
                agent: task.agent.clone(),
                scope: Some(brief.place.clone()),
                needs_yes: true,
                gives: pages.iter().map(gives).collect(),
                ..named("write")
            };
            let reads = NewTask {
                title: in_a_line(&format!("Read the drafts: {}", task.title)),
                goal: "Read what the agent wrote, and say yes or no to each page.".into(),
                agent: Some(who.name.clone()),
                scope: Some(brief.place.clone()),
                after: vec!["write".into()],
                ..named("read")
            };
            let making = self.make(who, &[writes, reads], Some((&key, &task))).await?;
            let (mut all, mut expected) = (making.writes, making.expected);
            let from = Dependency::new(key.clone(), version);
            let chosen = Brief { place: brief.place, pages, from: Some(from) };
            for write in &mut all {
                if let Some(mut task) = Task::read(&write.fact) {
                    task.brief = Some(chosen.clone());
                    write.fact = task.fact();
                }
            }
            // It gets a version too, so that nobody lets the same list be written twice.
            task.asked += count(all.len());
            all.push(Write::new(key.clone(), task.fact()));
            expected.push(Expected { key: key.clone(), version: Some(version) });
            if self.commit(who, all, expected).await?.is_some() {
                return self.shown(who, &key).await;
            }
        }
        Err(Error::Busy)
    }

    /// Takes a brief away with all that came from it. Pages that have a yes stay. Needs `work`, and whoever asked.
    pub async fn drop_brief(&self, who: &Who, ask: &DropBrief) -> Result<BriefShown, Error> {
        for _ in 0..ROUNDS {
            self.may_as_a_person(who, OnlyPeople::GiveBrief)?;
            let whole = self.whole_brief(who, &ask.brief).await?;
            let first = whole.of(who, ask.saw)?;
            let parts = [Some(first), whole.writes, whole.reads].into_iter().flatten();
            let (mut writes, mut expected) = (Vec::new(), Vec::new());
            for Holding { key, version, mut task, .. } in parts {
                if matches!(task.state, State::Dropped(_)) {
                    continue;
                }
                task.state = State::Dropped(format!("{} dropped the brief", who.name));
                writes.push(Write::new(key.clone(), task.fact()));
                expected.push(Expected { key, version: Some(version) });
            }
            if writes.is_empty() || self.commit(who, writes, expected).await?.is_some() {
                return self.shown(who, &whole.key).await;
            }
        }
        Err(Error::Busy)
    }

    /// Refuses what a task of a brief may not hand in. The first writes nothing, and the second only what was chosen, as
    /// drafts. `asked` is as the agent sent it, and `push` as it would be stored.
    pub(crate) fn keeps_to_brief(holding: &Holding, asked: &Push, push: &Push) -> Result<(), Error> {
        let Some(brief) = &holding.task.brief else { return Ok(()) };
        if brief.from.is_none() {
            return Err(only_suggests(&holding.key));
        }
        if !push.next.is_empty() {
            return Err(asks_for_nothing(&holding.key));
        }
        let drafts = &holding.task.drafts;
        let is_chosen = |key: &Key| brief.pages.iter().any(|page| page.key == *key);
        let stands =
            |key: &Key| drafts.iter().any(|one| one.stands.as_ref().is_some_and(|stands| stands.key == *key));
        let pages = asked.artifacts.iter().zip(&push.artifacts);
        let pages = pages.filter(|(_, made)| made.artifact.get("_tip").is_none());
        let wrong = pages
            .filter(|(asked, made)| {
                let is_own = drafts.iter().any(|draft| draft.key == asked.key) || stands(&asked.key);
                !(is_own || is_chosen(&asked.key)) || !(is_draft(&made.key) || stands(&made.key))
            })
            .map(|(asked, _)| asked.key.to_string());
        let facts = push.facts.iter().map(|fact| fact["key"].as_str().unwrap_or("a fact").to_owned());
        match wrong.chain(facts).next() {
            None => Ok(()),
            Some(key) => Err(Error::Invalid(format!(
                "`{key}` is not among the pages that the person chose, or something stands there: write only {}, and \
                 say in the note what else is needed",
                brief.pages.iter().map(|page| format!("`{}`", page.key)).collect::<Vec<_>>().join(", ")
            ))),
        }
    }

    /// Where pages can come: a page that this person may read, or an address with such pages below it. All else is told
    /// as if nothing were there.
    fn a_place_for(&self, who: &Who, place: &Key) -> Result<Key, Error> {
        let index = self.index();
        let now = index.place_now(place);
        let reads =
            |page: &Key| !index.is_trashed(page) && index.id(page).is_some_and(|id| self.reads_page(who, id));
        let is_there = !is_ours(&now)
            && !is_today(&now)
            && self.sees_place(who, &index, &now)
            && index.page_and_below(&now).iter().any(reads);
        if is_there { Ok(now) } else { Err(Error::NotFound(place.clone())) }
    }

    /// An address at the top where nothing stands or stood, nor below it, made of the first words. Whoever asks names none,
    /// so nobody can try closed ones this way.
    fn a_new_place(&self, words: &str) -> Result<Key, Error> {
        let first: Vec<&str> = words.split_whitespace().take(FIRST_WORDS).collect();
        let name = name_for(&first.join(" "));
        let index = self.index();
        for number in 1..=MOST_ALIKE {
            let name = if number == 1 { name.clone() } else { format!("{name}-{number}") };
            let key = Key::parse(&name).map_err(|error| Error::Invalid(error.to_string()))?;
            let is_free = index.newest(&key).is_none()
                && index.went(&key).is_none()
                && index.page_and_below(&key).is_empty();
            if is_free && !has_power(&key) && !is_ours(&key) {
                return Ok(key);
            }
        }
        Err(Error::Invalid(format!(
            "{MOST_ALIKE} places have a name like `{name}`: begin with other words, or choose a place"
        )))
    }

    /// The same pages, tidied, if each of them can be written there.
    fn can_be_written(&self, place: &Key, pages: &[BriefPage]) -> Result<Vec<BriefPage>, Error> {
        let wrong = |what: String| Err(Error::Invalid(what));
        if pages.is_empty() {
            return wrong("there is no page in the list: name at least one".into());
        }
        if pages.len() > MOST_PAGES {
            return wrong(format!(
                "a brief has at most {MOST_PAGES} pages, and this list has {}: name fewer",
                pages.len()
            ));
        }
        let index = self.index();
        let mut keys = BTreeSet::new();
        let mut tidy = Vec::new();
        for BriefPage { key, title, about } in pages {
            if !key.is_within(place) {
                return wrong(format!("`{key}` is not at `{place}` or below it: choose an address there"));
            }
            if index.newest(key).is_some() || index.went(key).is_some() {
                return wrong(format!(
                    "`{key}` is not free: something stands or stood there. Choose another address"
                ));
            }
            if !keys.insert(key) {
                return wrong(format!("`{key}` is in the list twice: keep one"));
            }
            let title = a_title(title)?;
            let about = about.split_whitespace().collect::<Vec<_>>().join(" ");
            too_long(&about, "what the page is about")?;
            tidy.push(BriefPage { key: key.clone(), title, about });
        }
        Ok(tidy)
    }

    /// The brief of this caller at the version that they read, while nothing is written yet.
    async fn own_brief(&self, who: &Who, key: &Key, saw: Version) -> Result<Whole, Error> {
        self.may_as_a_person(who, OnlyPeople::GiveBrief)?;
        let whole = self.whole_brief(who, key).await?;
        whole.of(who, saw)?;
        if let State::Dropped(why) = &whole.task.state {
            return Err(Error::Invalid(format!("`{key}` was dropped: {why}. Give a new brief")));
        }
        if whole.writes.is_some() {
            return Err(Error::Invalid(format!(
                "the agent writes already what `{key}` asked for: drop it, or give a new brief"
            )));
        }
        Ok(whole)
    }

    async fn shown(&self, who: &Who, key: &Key) -> Result<BriefShown, Error> {
        let whole = self.whole_brief(who, key).await?;
        let is = whole.is(|state| matches!(state, State::Claimed(claim) if holds(claim.until, self.now())));
        let Whole { key, version, task, brief, writes, reads } = whole;
        let why = |task: &Task| match &task.state {
            State::Dropped(why) | State::Waiting(why) => why.clone(),
            _ => task.note.clone(),
        };
        let second = writes.as_ref().map(|one| why(&one.task)).filter(|note| !note.is_empty());
        // If the person named nobody, it is whoever took it.
        let writer = writes.as_ref().and_then(|one| last_holder(&one.task));
        let chosen = writes.as_ref().and_then(|one| one.task.brief.as_ref()).map(|brief| brief.pages.clone());
        let agent = task.agent.clone().or(writer).or_else(|| last_holder(&task));
        Ok(BriefShown {
            brief: key,
            version,
            is,
            note: second.unwrap_or_else(|| why(&task)),
            text: task.goal,
            place: brief.place,
            agent,
            heard_at: None,
            quiet: false,
            pages: chosen.unwrap_or(brief.pages),
            writes: writes.map(|one| one.key),
            reads: reads.map(|one| one.key),
        })
    }

    /// A brief and what came from it. Whoever may not know of its place hears that it does not exist.
    async fn whole_brief(&self, who: &Who, key: &Key) -> Result<Whole, Error> {
        self.may(who, Role::Read, "looking at a brief")?;
        let seen = async |key: &Key| {
            let found = self.read_task(key).await?;
            let index = self.index();
            let entry = index.entry(key).filter(|entry| self.sees(who, &index, entry));
            entry.map(|_| found).ok_or_else(|| Error::NotFound(key.clone()))
        };
        let (mut key, (mut version, mut task)) = (key.clone(), seen(key).await?);
        if let Some(from) = task.brief.as_ref().and_then(|brief| brief.from.clone()) {
            key = from.key;
            (version, task) = seen(&key).await?;
        }
        let Some(brief) = task.brief.clone() else {
            return Err(Error::Invalid(format!("`{key}` is no brief: it is another task")));
        };
        let [writes, reads] = self.index().led_on_from(&key);
        let mut parts = [None, None];
        for (part, key) in parts.iter_mut().zip([writes, reads]) {
            if let Some(key) = key {
                let (version, task) = self.read_task(&key).await?;
                *part = Some(Holding { key, version, task, locks: Vec::new() });
            }
        }
        let [writes, reads] = parts;
        Ok(Whole { key, version, task, brief, writes, reads })
    }
}

impl Whole {
    /// The first task, if this person gave the brief and read it as it is now.
    fn of(&self, who: &Who, saw: Version) -> Result<Holding, Error> {
        if self.task.asked_by != who.name.as_str() {
            return Err(Error::Invalid(format!(
                "only whoever gave a brief decides about it: ask `{}`",
                self.task.asked_by
            )));
        }
        if self.version != saw {
            let moved = Moved { key: self.key.clone(), saw: Some(saw), now: Some(self.version) };
            return Err(Error::Conflict(vec![moved]));
        }
        let (key, task) = (self.key.clone(), self.task.clone());
        Ok(Holding { key, version: self.version, task, locks: Vec::new() })
    }

    fn is(&self, works: impl Fn(&State) -> bool) -> BriefIs {
        let writes = self.writes.as_ref().map(|one| &one.task.state);
        match (&self.task.state, writes) {
            (State::Dropped(_), _) | (_, Some(State::Dropped(_))) => BriefIs::Dropped,
            (_, Some(State::Done)) => BriefIs::Written,
            (_, Some(_)) => BriefIs::Writes,
            (State::Done, None) => BriefIs::Suggested,
            (state, None) if works(state) => BriefIs::Thinks,
            _ => BriefIs::Asked,
        }
    }
}

/// Said when the first task of a brief would write or ask for something.
pub(crate) fn only_suggests(key: &Key) -> Error {
    Error::Invalid(format!(
        "`{key}` is a brief, and nothing is written before a person has chosen: suggest the pages, each with its address, \
         a title and one line about it"
    ))
}

/// Said when the task of a brief that writes would ask for more work.
pub(crate) fn asks_for_nothing(key: &Key) -> Error {
    Error::Invalid(format!(
        "`{key}` writes the pages that a person chose, and asks for no other work: say in the note what else is needed"
    ))
}

/// What the agent hears that writes: the words of the person, and the pages that they chose.
fn what_to_write(brief: &Task, pages: &[BriefPage]) -> String {
    let mut text = format!("{}\n\nWrite these pages and no others:\n\n", brief.goal);
    for BriefPage { key, title, about } in pages {
        let about = if about.is_empty() { String::new() } else { format!(". {about}") };
        text += &format!("- `{key}`: {title}{about}\n");
    }
    text + &format!(
        "\nInvent nothing. What you do not know, ask in the draft: begin a thread on the words, and name `{}`.",
        brief.asked_by
    )
}

/// A new task that says nothing yet.
pub(crate) fn named(name: &str) -> NewTask {
    NewTask {
        name: name.into(),
        title: String::new(),
        goal: String::new(),
        agent: None,
        page: None,
        until: None,
        after: Vec::new(),
        inputs: Vec::new(),
        scope: None,
        locks: Vec::new(),
        needs_tip: false,
        needs_yes: false,
        gives: Vec::new(),
        reason: None,
    }
}
