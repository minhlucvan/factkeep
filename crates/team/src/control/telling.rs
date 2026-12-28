//! What a person sees of one mandate, and how they ask for one in their own words.

use factkeep_contract::{
    CheckInWords, Dependency, Fact, Key, Mandate, Record, Store, Task, Timestamp, Version, Word,
};
use factkeep_core::{check_told, ruling_on, told};

use super::a_mandate;
use crate::Error;
use crate::shapes::{
    AskForMandate, AskedFor, AskedForMandate, Assign, Changing, MandateAsk, MandateInWords, MandateStory,
    Moved, NewTask, Role, Way, WayAsk, Who,
};
use crate::team::Team;

/// What stands below the words of a person in the task for an agent. The words above it are theirs.
const HOW: &str = "\n\n---\n\n\
Make a mandate of these words of a person. Cover nothing that they did not say, and take the closest checks. \
`factkeep mandate suggest --help` says how one is written. Try it with `factkeep mandate try FILE`. \
If it does what they said, hand it in with `factkeep mandate suggest FILE`, and then finish this task. Only a person says yes to it.";
/// The same for one that is there already, before its key and after it. The key stands in the words because what is below
/// `sys/` can be no scope and no input of a task.
const CHANGE: [&str; 2] = [
    "\n\n---\n\nA person wants the mandate `",
    "` different, as these words say. Change only that. Try it with `factkeep mandate try FILE`, hand in its next version \
with `factkeep mandate suggest FILE`, and then finish this task. Only a person says yes to it.",
];
/// The name that such a task gets.
const WISH: &str = "mandate";
/// The longest title of a task that is made here, in letters.
const TITLE: usize = 120;

fn goal(words: &str, change: Option<&Key>) -> String {
    match change {
        Some(key) => format!("{words}{}{key}{}", CHANGE[0], CHANGE[1]),
        None => format!("{words}{HOW}"),
    }
}

/// What a person said, and the mandate that should be different, if this is such a task.
fn words_in(goal: &str) -> Option<(&str, Option<Key>)> {
    if let Some(words) = goal.strip_suffix(HOW) {
        return Some((words, None));
    }
    let (words, key) = goal.strip_suffix(CHANGE[1])?.rsplit_once(CHANGE[0])?;
    Some((words, Some(Key::parse(key).ok()?)))
}

fn in_words(version: Version, fact: &Fact) -> MandateInWords {
    let says = Mandate::read(fact).and_then(Result::ok);
    let words = says.as_ref().map_or_else(
        || vec![Word::Text("Nobody can read this mandate here, so it accepts nothing.".into())],
        told,
    );
    let checks: Vec<CheckInWords> = Mandate::checks_as_written(fact).iter().map(check_told).collect();
    MandateInWords { version, says, words, checks }
}

impl<S: Store> Team<S> {
    /// One mandate, with all that a person decides about it by. Needs `read`.
    pub async fn mandate(&self, who: &Who, ask: &MandateAsk) -> Result<MandateStory, Error> {
        let key = &ask.mandate;
        a_mandate(key)?;
        let line = self.mandates(who).await?.mandates.into_iter().find(|line| line.mandate == *key);
        let line = line.ok_or_else(|| Error::NotFound(key.clone()))?;
        let versions = self.history(std::slice::from_ref(key)).await?.pop().unwrap_or_default();
        let told_at = |version: Option<Version>| {
            let record: &Record = versions.iter().find(|record| Some(record.version) == version)?;
            Some(in_words(record.version, &record.fact))
        };
        let (now, next) = (told_at(line.approved), told_at(line.waits));
        let written_at = versions.last().map(|newest| newest.recorded_at);
        let (sample, looked) = {
            let start = Timestamp::from_millis(0).map_err(|_| Error::Busy)?;
            let mut all = self.index().sample(start);
            all.retain(|(one, _)| one.mandate == *key);
            (all.len(), all.iter().filter(|(_, is_seen)| *is_seen).count())
        };
        let mut changing = None;
        let open = self.index().named(WISH);
        for (task, asked_at, agent) in open {
            if Some(asked_at) > written_at
                && let Some((asked, Some(change))) = self.asked_in(&task).await?
                && change == *key
            {
                changing = Some(Changing { asked, agent });
            }
        }
        Ok(MandateStory { line, now, next, sample, looked, changing })
    }

    /// The words of a person from which this version was made. A mandate is not handed in with a task, so it goes by what
    /// its agent worked on. If two new ones can be meant, there are none: the wrong words are worse than no words.
    pub(crate) async fn words_for(&self, record: &Record) -> Result<Option<AskedFor>, Error> {
        let makers: Vec<Key> = self.index().makers(record).into_iter().cloned().collect();
        let (mut new, mut changes) = (Vec::new(), Vec::new());
        for task in makers {
            let Some((asked, change)) = self.asked_in(&task).await? else { continue };
            match change {
                None if record.version.0 == 1 => new.push(asked),
                Some(key) if key == record.key => changes.push(asked),
                _ => {}
            }
        }
        Ok(changes.pop().or_else(|| new.pop().filter(|_| new.is_empty())))
    }

    /// What a person said in this task, and the mandate that should be different.
    async fn asked_in(&self, task: &Key) -> Result<Option<(AskedFor, Option<Key>)>, Error> {
        let (records, _) = self.readable([task.clone()].into()).await?;
        let read = records.get(task).and_then(|record| Task::read(&record.fact));
        Ok(read.and_then(|read| {
            let (words, change) = words_in(&read.goal)?;
            let by = read.asked_by.to_string();
            Some((AskedFor { task: task.clone(), words: words.to_owned(), by }, change))
        }))
    }

    /// Makes a task from the words of a person. Needs `work`.
    pub async fn ask_for_mandate(&self, who: &Who, ask: &AskForMandate) -> Result<AskedForMandate, Error> {
        self.may(who, Role::Work, "asking for a mandate")?;
        let words = ask.words.trim();
        if words.is_empty() {
            return Err(Error::Invalid("the words are empty: say what may happen without a person".into()));
        }
        if let Some(key) = &ask.change {
            self.mandate(who, &MandateAsk { mandate: key.clone() }).await?;
        }
        let line = words.split_whitespace().collect::<Vec<_>>().join(" ");
        let title = if line.chars().count() <= TITLE {
            line
        } else {
            line.chars().take(TITLE - 1).chain(['…']).collect()
        };
        let task = NewTask {
            name: WISH.into(),
            title,
            goal: goal(words, ask.change.as_ref()),
            agent: ask.agent.clone(),
            after: Vec::new(),
            inputs: Vec::new(),
            scope: None,
            locks: Vec::new(),
            needs_tip: false,
            needs_yes: false,
            gives: Vec::new(),
            reason: None,
        };
        let made = self.assign(who, &Assign { tasks: vec![task], from: None }).await?;
        let task = made.tasks.into_iter().next().ok_or(Error::Busy)?;
        Ok(AskedForMandate { task, agent: ask.agent.clone() })
    }

    /// How one accepted version came: its source, who wrote it, the checks, the mandate and who gave that. Needs `read`.
    pub async fn way(&self, who: &Who, ask: &WayAsk) -> Result<Way, Error> {
        self.may(who, Role::Read, "looking at how a fact came")?;
        self.refresh().await?;
        let what = self.index().names.link(&Dependency::new(ask.key.clone(), ask.version));
        let story = self.stories(std::slice::from_ref(&what.key)).await?.pop().unwrap_or_default();
        let version = story.versions.iter().find(|one| one.version == what.version);
        let said =
            ruling_on(what.version, &story.versions, &story.rulings).filter(|(_, ruling)| ruling.accepted);
        let (Some(record), Some((_, ruling))) = (version, said) else {
            return Err(Error::NotFound(what.key));
        };
        let given = self.mandates_given().await?;
        let is_same = |one: &&std::sync::Arc<crate::mandates::Given>| one.link() == ruling.mandate;
        Ok(Way {
            sources: record.fact.evidence.clone(),
            by: record.by.clone(),
            at: record.recorded_at,
            checks: ruling.checks,
            given_at: given.iter().find(is_same).map(|one| one.since),
            mandate: ruling.mandate,
            given_by: ruling.given_by,
            what,
        })
    }

    /// The values before and after these versions, for what is no page.
    pub(crate) async fn moved(&self, all: &[Dependency]) -> Result<Vec<Option<Moved>>, Error> {
        let keys: Vec<Key> = all.iter().map(|one| one.key.clone()).collect();
        let stories = self.stories(&keys).await?;
        let moved = stories.iter().zip(all).map(|(story, one)| {
            let now = &story.versions.iter().find(|record| record.version == one.version)?.fact.value;
            let is_plain = !now.is_object() && !now.is_array();
            let was = story.past().before(one.version).counts().map(|before| before.fact.value.clone());
            is_plain.then(|| Moved { was, now: now.clone() })
        });
        Ok(moved.collect())
    }
}

#[cfg(test)]
mod tests {
    use factkeep_contract::{Fact, Kind, Status, Version, Word};
    use serde_json::json;

    /// No store of today takes such a mandate. One that a newer server keeps can hold it.
    ///
    /// Scenario: trust-page: A check that the page does not know
    #[test]
    fn a_check_of_tomorrow_is_not_left_out() {
        let checks = json!([{"rule": "moves-at-most", "percent": 20}, {"rule": "smells-good", "of": "tea"}]);
        let terms = json!({"covers": {"from": ["agents"]}, "until": "2026-06-30", "check": checks});
        let fact = Fact::new(json!({"_mandate": terms}), Kind::Asserted, Status::Proposed);
        let told = super::in_words(Version(1), &fact);
        assert_eq!((told.says.is_none(), told.checks.len()), (true, 2));
        assert_eq!((told.checks[0].name.as_deref(), &told.checks[1].name), (Some("Moves little"), &None));
        let Word::Text(says) = &told.checks[1].says[0] else { panic!("{told:?}") };
        assert!(says.contains("smells-good"), "{says}");
    }
}
