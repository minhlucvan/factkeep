//! What a person sees of one mandate, and how they ask for one in their own words.

use factkeep_contract::{
    Author, CheckInWords, Dependency, Key, Mandate, Record, Store, Task, Timestamp, Version, Word,
};
use factkeep_core::{check_told, reaches_outside, ruling_on, told};

use super::a_mandate;
use crate::Error;
use crate::mandates::{MandateFiles, Unread, title_in};
use crate::shapes::{
    AboutPlace, AskForMandate, AskedFor, AskedForMandate, Assign, Changing, MandateAsk, MandateInWords,
    MandateLine, MandateStory, Moved, NewTask, Role, Way, WayAsk, Who,
};
use crate::team::{Team, role};

/// What stands below the words of a person in the task for an agent. The words above it are theirs.
const HOW: &str = "\n\n---\n\n\
Make a mandate of these words of a person. Cover nothing that they did not say, and take the closest checks. \
`factkeep mandate suggest --help` says how one is written. Write its folder in `scratch/`, and try it with \
`factkeep mandate try FOLDER`. If it does what they said, hand it in here, in the folder of this task, with `factkeep mandate suggest FOLDER`. So it is the \
result of this task, and shows these words. Then finish the task with `factkeep push --done`. If there is none that fits, say \
why with `factkeep push --done --note WHY`. Only a person says yes to a mandate.";
/// The same for one that is there already, before its key and after it.
const CHANGE: [&str; 2] = [
    "\n\n---\n\nA person wants the mandate `",
    "` different, as these words say. Change only that. Write its folder in `scratch/`, try it with `factkeep mandate try FOLDER`, \
hand in its next version here, in the folder of this task, with `factkeep mandate suggest FOLDER --saw VERSION`, and finish the task with \
`factkeep push --done`. Only a person says yes to a mandate.",
];
/// How both ended before a mandate was the result of its task. Tasks from then are still read.
const OLD_HOW: &str = "\n\n---\n\n\
Make a mandate of these words of a person. Cover nothing that they did not say, and take the closest checks. \
`factkeep mandate suggest --help` says how one is written. Try it with `factkeep mandate try FOLDER`. \
If it does what they said, hand it in with `factkeep mandate suggest FOLDER`, and then finish this task. Only a person says yes to it.";
const OLD_CHANGE: &str = "` different, as these words say. Change only that. Try it with `factkeep mandate try FOLDER`, hand in its next version \
with `factkeep mandate suggest FOLDER`, and then finish this task. Only a person says yes to it.";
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
    if let Some(words) = goal.strip_suffix(HOW).or_else(|| goal.strip_suffix(OLD_HOW)) {
        return Some((words, None));
    }
    let asked = goal.strip_suffix(CHANGE[1]).or_else(|| goal.strip_suffix(OLD_CHANGE))?;
    let (words, key) = asked.rsplit_once(CHANGE[0])?;
    Some((words, Some(Key::parse(key).ok()?)))
}

fn in_words(
    version: Version,
    title: String,
    by: &Author,
    read: Result<MandateFiles, Unread>,
) -> MandateInWords {
    let (says, checks, text, problem) = match read {
        Ok(MandateFiles { mandate, checks, words }) => (Some(mandate), checks, words, None),
        Err(Unread { why, checks, words, .. }) => (None, checks, words, Some(why)),
    };
    let words = says.as_ref().map_or_else(
        || vec![Word::Text("Nobody can read this mandate here, so it accepts nothing.".into())],
        told,
    );
    let checks: Vec<CheckInWords> = checks.iter().map(check_told).collect();
    let about = (!text.trim().is_empty()).then(|| AboutPlace { text, by: by.clone() });
    MandateInWords { version, title, says, words, checks, problem, about }
}

/// Says at each mandate which ones stand around it, what another one keeps it from, and who decides without it.
pub(super) fn nest(lines: &mut [MandateLine]) {
    let text = |text: &str| Word::Text(text.into());
    let told: Vec<(Vec<Key>, Vec<Word>)> = lines
        .iter()
        .map(|line| {
            let given = |key: &Key| lines.iter().find(|one| one.approved.is_some() && one.mandate == *key);
            let around: Vec<&MandateLine> =
                Mandate::around(&line.mandate).filter_map(|key| given(&key)).collect();
            let mut held = Vec::new();
            for outer in &around {
                let is_outside = || {
                    let (inner, outer) = (line.says.as_ref()?, outer.says.as_ref()?);
                    Some(reaches_outside(inner, outer))
                };
                let why = if outer.problem.is_some() {
                    " around it cannot be read, so this one accepts nothing."
                } else if outer.without_giver.is_some() {
                    " around it stopped, because who gave it may no longer approve or could not for a time. So this one accepts nothing."
                } else if outer.over {
                    " around it is over, so this one accepts nothing."
                } else if outer.paused.is_some() {
                    " around it is paused, so this one accepts nothing."
                } else if is_outside() == Some(true) {
                    " around it does not cover all of this. What it does not cover waits for a person."
                } else {
                    continue;
                };
                held.extend([Word::Place(outer.mandate.clone()), text(why)]);
            }
            let is_unread = |one: &&MandateLine| {
                one.approved.is_some()
                    && one.problem.is_some()
                    && Mandate::around(&one.mandate).any(|above| above == line.mandate)
            };
            if let Some(inner) = lines.iter().find(is_unread) {
                let why = " inside it cannot be read, so this one accepts nothing.";
                held.extend([Word::Place(inner.mandate.clone()), text(why)]);
            }
            (around.iter().map(|outer| outer.mandate.clone()).collect(), held)
        })
        .collect();
    for (line, (around, held)) in lines.iter_mut().zip(told) {
        (line.around, line.held) = (around, held);
    }
    let told: Vec<Vec<Word>> = lines.iter().map(|line| without(line, lines)).collect();
    for (line, without) in lines.iter_mut().zip(told) {
        line.without = without;
    }
}

/// Who decides if this approved one goes: those around it, or else those directly inside it. Two of these are then trees
/// of their own, so one yes is enough where both cover a change, and before both had to say it.
fn without(line: &MandateLine, lines: &[MandateLine]) -> Vec<Word> {
    if line.approved.is_none() {
        return Vec::new();
    }
    let inside =
        || lines.iter().filter(|one| one.approved.is_some() && one.around.first() == Some(&line.mandate));
    let (all, about): (Vec<&Key>, _) = if line.around.is_empty() {
        (inside().map(|one| &one.mandate).collect(), "about what it covers")
    } else {
        (line.around.iter().collect(), "about what this one covers")
    };
    let end = match all.len() {
        1 => format!(" decides alone {about}."),
        _ if !line.around.is_empty() => format!(" decide alone {about}."),
        _ => " decide, each about what it covers. Where more than one covers a change, the yes of one is then enough."
            .into(),
    };
    let mut words = Vec::new();
    for (place, key) in all.iter().enumerate() {
        let before = match place {
            0 => "Without this one, ",
            place if place + 1 == all.len() => " and ",
            _ => ", ",
        };
        words.extend([Word::Text(before.into()), Word::Place((*key).clone())]);
    }
    if !words.is_empty() {
        words.push(Word::Text(end));
    }
    words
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
            let title = title_in(key, &record.fact.value);
            Some(in_words(record.version, title, &record.by, self.mandate_in(key, &record.fact.value)?))
        };
        // The approved version can wait too, if its yes ended. Then it is told once.
        let newer = line.waits.filter(|waits| Some(*waits) != line.approved);
        let (now, mut next) = (told_at(line.approved), told_at(newer));
        // The words that wait are for who decides. Nobody works by words that no person approved.
        if role(who) < Role::Approve
            && let Some(next) = &mut next
        {
            next.about = None;
        }
        let written_at = versions.last().map(|newest| newest.recorded_at);
        let (sample, looked) = {
            let start = Timestamp::from_millis(0).map_err(|_| Error::Busy)?;
            let mut all = self.index().sample(start);
            all.retain(|(one, _, around)| one.mandate == *key || around.contains(key));
            (all.len(), all.iter().filter(|(_, is_seen, _)| *is_seen).count())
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

    /// The words of a person from which this version was made. If it is the result of a task, they are those of that task.
    /// Else it goes by what its agent worked on. If two new ones can be meant, there are none: the wrong words are worse than no words.
    pub(crate) async fn words_for(&self, record: &Record) -> Result<Option<AskedFor>, Error> {
        let maker = self.index().maker(&record.key, record.version).cloned();
        if let Some(task) = maker {
            let asked = self.asked_in(&task).await?;
            let is_meant =
                |(_, change): &(AskedFor, Option<Key>)| change.as_ref().is_none_or(|key| *key == record.key);
            return Ok(asked.filter(is_meant).map(|(asked, _)| asked));
        }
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
            page: None,
            until: None,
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
            around: ruling.around,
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
    use std::collections::BTreeMap;

    use factkeep_contract::{Author, FileRef, Key, Version, Word};

    use crate::mandates::read_mandate;

    /// No program of today takes such a mandate. One that a newer server keeps can hold it.
    ///
    /// Scenario: trust-page: A check that the page does not know
    #[test]
    fn a_check_of_tomorrow_is_not_left_out() {
        let toml = r#"
            until = 2026-06-30
            covers = { from = ["agents"] }
            [[check]]
            rule = "moves-at-most"
            percent = 20
            [[check]]
            rule = "smells-good"
            of = "tea"
        "#;
        let file = FileRef { sha256: "a".into(), size: 1 };
        let files = BTreeMap::from([("mandate.toml".to_owned(), file)]);
        let read = read_mandate(&Key::parse("mandates/tea").unwrap(), &files, |_| Ok(toml.into()));
        let told = super::in_words(Version(1), "Tea".into(), &Author::default(), read);
        assert_eq!((told.says.is_none(), told.checks.len()), (true, 2));
        assert_eq!(
            (told.checks[0].name.as_deref(), &told.checks[1].name),
            (Some("Changes only a little"), &None)
        );
        let Word::Text(says) = &told.checks[1].says[0] else { panic!("{told:?}") };
        assert!(says.contains("smells-good"), "{says}");
        assert!(told.problem.unwrap().contains("smells-good"));
    }
}
