//! What always needs a person. The program holds these rules, and nobody can change them in a space.
//!
//! The code that applies a rule names its entry here, so whoever is refused reads the same words as whoever looks at the
//! list. A new entry without words does not compile.

use crate::power::Power;

/// Makes the list of all entries together with the entries, so that none can be left out of it.
macro_rules! listed {
    ($(#[$about:meta])* $name:ident { $($(#[$one_about:meta])* $one:ident,)+ }) => {
        $(#[$about])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $($(#[$one_about])* $one,)+ }

        impl $name {
            /// All of them, in the order of a list for people.
            pub const ALL: &[Self] = &[$(Self::$one,)+];
        }
    };
}
pub(crate) use listed;

/// Which kind of rule it is, for a list in parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum About {
    /// The rules that people and agents work by.
    Rules,
    /// What an agent is and may do.
    Agents,
    /// What gives rights.
    Rights,
    /// What a person decided.
    Decided,
    /// Work that waits for a person.
    Waits,
}

/// Which person it needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Person {
    /// One who may write.
    Writes,
    /// One who may approve.
    Approves,
    /// One who looks after the space, with their own key.
    Manages,
    /// Anyone with their own key, for themselves.
    OwnKey,
}

impl Person {
    /// Who it is, in words that go on a sentence.
    #[must_use]
    pub fn words(self) -> &'static str {
        match self {
            Self::Writes => "a person who may write",
            Self::Approves => "a person who may approve",
            Self::Manages => "a person who looks after the space, with their own key",
            Self::OwnKey => "a person with their own key, for themselves",
        }
    }
}

listed! {
    /// What only a person does, apart from moving things in the places that agents work by: see [`Power`].
    OnlyPeople {
        /// The first yes to the handbook of an agent, before it can log in.
        LetAgentIn,
        /// Taking an agent into the team, on trial, or out.
        PlaceAgent,
        /// Bringing back an agent that came in through the login of somebody else. For their own, a person who may write
        /// can do it.
        ReplaceWindow,
        /// What an agent on trial gives counts only after a yes.
        PassTrial,
        /// Letting in a computer.
        LetComputerIn,
        /// Making and ending the keys of others, and saying what a person may do.
        GiveKeys,
        /// Making one more space.
        MakeSpace,
        /// Renaming the space.
        RenameSpace,
        /// Approving or refusing a version.
        Decide,
        /// Writing anything that counts without a yes.
        WriteDecided,
        /// Moving what ever got a yes.
        MoveApproved,
        /// Settling a comment.
        Settle,
        /// Saying yes, longer or no to other words that an agent tries, or taking a yes back.
        DecideTry,
        /// Answering for a task that waits for a person.
        Answer,
        /// Moving a task by hand, or changing what it asks for.
        MoveTask,
        /// Resolving a thread, or opening it again.
        ResolveThread,
        /// Giving a brief, and choosing which of its pages an agent writes.
        GiveBrief,
        /// Giving a job in a message, and saying what should be different in its plan.
        GiveJob,
        /// The yes to a plan, which makes its tasks, and an answer to one of its questions.
        StartPlan,
        /// Skipping a step of a run.
        SkipStep,
        /// Stopping a run.
        StopRun,
        /// Saying who does a step that names nobody, or someone else.
        ChooseWho,
        /// Handing in a step that an agent or a person did outside.
        HandIn,
        /// Sending work back at a step that nobody holds.
        SendBack,
        /// Saying where a result goes, if the words of the page do not.
        PlaceResult,
        /// The yes that a step of work is. It approves each result.
        Sign,
        /// The yes to a mandate, after which changes count without one.
        GiveMandate,
        /// Taking a mandate away. One around it, or one inside it, can allow more without it.
        TrashMandate,
        /// Stopping a mandate.
        PauseMandate,
        /// Letting a mandate go on after it was stopped.
        ResumeMandate,
        /// Taking back what a mandate accepted.
        UndoMandate,
    }
}

impl OnlyPeople {
    /// What it is, in words that go on a sentence, such as "approving or refusing a version".
    #[must_use]
    pub fn words(self) -> &'static str {
        match self {
            Self::LetAgentIn => "letting an agent in for the first time, by a yes to its handbook",
            Self::PlaceAgent => "deciding who is in the team",
            Self::ReplaceWindow => {
                "bringing back an agent in a new window, in the place of one that somebody else let in"
            }
            Self::PassTrial => "a yes to what an agent on trial hands in",
            Self::LetComputerIn => "letting a computer in",
            Self::GiveKeys => "making a key for someone, or saying what a person may do",
            Self::MakeSpace => "making another space",
            Self::RenameSpace => "renaming the space",
            Self::Decide => "approving or refusing a version",
            Self::WriteDecided => "writing anything that is not proposed",
            Self::MoveApproved => "moving what a person approved",
            Self::Settle => "settling a comment",
            Self::DecideTry => "deciding what an agent tries",
            Self::Answer => "answering for a task",
            Self::MoveTask => {
                "moving or changing a task by hand, where an agent must claim it and hand it in"
            }
            Self::ResolveThread => "resolving a thread, or opening it again",
            Self::GiveBrief => "giving a brief, or choosing which of its pages are written",
            Self::GiveJob => "giving a job, or asking for another plan",
            Self::StartPlan => "starting a plan, or answering a question in it",
            Self::SkipStep => "skipping a step",
            Self::StopRun => "stopping a run",
            Self::ChooseWho => "saying who does a step",
            Self::HandIn => "saying that a step is done",
            Self::SendBack => "sending work back without holding its step",
            Self::PlaceResult => "choosing the place of a result",
            Self::Sign => "signing the results of work",
            Self::GiveMandate => "letting changes count ahead of time, by a yes to a mandate",
            Self::TrashMandate => "putting a mandate into the trash",
            Self::PauseMandate => "pausing a mandate",
            Self::ResumeMandate => "going on with a mandate",
            Self::UndoMandate => "taking back what a mandate accepted",
        }
    }

    /// Which kind of rule it is.
    #[must_use]
    pub fn about(self) -> About {
        match self {
            Self::LetAgentIn | Self::PlaceAgent | Self::ReplaceWindow | Self::PassTrial => About::Agents,
            Self::LetComputerIn
            | Self::GiveKeys
            | Self::MakeSpace
            | Self::RenameSpace
            | Self::GiveMandate
            | Self::TrashMandate
            | Self::PauseMandate
            | Self::ResumeMandate => About::Rights,
            Self::Decide
            | Self::WriteDecided
            | Self::MoveApproved
            | Self::Settle
            | Self::DecideTry
            | Self::UndoMandate => About::Decided,
            Self::Answer
            | Self::MoveTask
            | Self::ResolveThread
            | Self::GiveBrief
            | Self::GiveJob
            | Self::StartPlan
            | Self::SkipStep
            | Self::StopRun
            | Self::ChooseWho
            | Self::HandIn
            | Self::SendBack
            | Self::PlaceResult
            | Self::Sign => About::Waits,
        }
    }

    /// Which person it needs.
    #[must_use]
    pub fn needs(self) -> Person {
        match self {
            Self::LetComputerIn => Person::OwnKey,
            Self::GiveKeys | Self::MakeSpace | Self::RenameSpace => Person::Manages,
            Self::LetAgentIn
            | Self::PlaceAgent
            | Self::ReplaceWindow
            | Self::PassTrial
            | Self::Decide
            | Self::WriteDecided
            | Self::MoveApproved
            | Self::Settle
            | Self::DecideTry
            | Self::Answer
            | Self::StartPlan
            | Self::SkipStep
            | Self::Sign
            | Self::GiveMandate
            | Self::TrashMandate
            | Self::PauseMandate
            | Self::ResumeMandate
            | Self::UndoMandate => Person::Approves,
            Self::MoveTask
            | Self::ResolveThread
            | Self::GiveBrief
            | Self::GiveJob
            | Self::StopRun
            | Self::ChooseWho
            | Self::HandIn
            | Self::SendBack
            | Self::PlaceResult => Person::Writes,
        }
    }
}

/// One line of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FixedRule {
    /// Which kind it is.
    pub about: About,
    /// What only a person does. It goes on a sentence.
    pub words: &'static str,
    /// Which person.
    pub needs: Person,
}

/// All that always needs a person, by kind. In a space where an agent logs in without a yes, `agents_need_a_yes` is not
/// so, and the list does not claim it.
#[must_use]
pub fn fixed_rules(agents_need_a_yes: bool) -> Vec<FixedRule> {
    let places = Power::ALL.iter().map(|place| FixedRule {
        about: place.about(),
        words: place.words(),
        needs: Person::Approves,
    });
    let acts = OnlyPeople::ALL.iter().filter(|act| agents_need_a_yes || **act != OnlyPeople::LetAgentIn);
    let acts = acts.map(|act| FixedRule { about: act.about(), words: act.words(), needs: act.needs() });
    let mut all: Vec<_> = places.chain(acts).collect();
    all.sort_by_key(|rule| rule.about);
    all
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    /// Scenario: trust-page: A place gets power
    /// Scenario: trust-page: A rule that is no place
    #[test]
    fn each_rule_has_words_of_its_own() {
        let places = Power::ALL.iter().map(|one| (format!("{one:?}"), one.words()));
        let acts = OnlyPeople::ALL.iter().map(|one| (format!("{one:?}"), one.words()));
        let mut seen = BTreeSet::new();
        for (name, words) in places.chain(acts) {
            assert!(!words.is_empty(), "{name} has no words");
            assert!(seen.insert(words), "{name} has the words of another rule: {words}");
            // They stand inside a sentence in a refusal, and begin a line in the list.
            assert!(words.starts_with(char::is_lowercase) && !words.ends_with('.'), "{name}: {words}");
        }
    }

    #[test]
    fn the_list_has_all_of_them_by_kind() {
        let all = fixed_rules(true);
        assert_eq!(all.len(), Power::ALL.len() + OnlyPeople::ALL.len());
        assert!(all.is_sorted_by_key(|rule| rule.about), "{all:?}");
        for about in [About::Rules, About::Agents, About::Rights, About::Decided, About::Waits] {
            assert!(all.iter().any(|rule| rule.about == about), "{about:?} has no rule");
        }
        assert!(all.iter().all(|rule| !rule.needs.words().is_empty()));
    }

    #[test]
    fn a_space_without_that_yes_does_not_claim_it() {
        let without = fixed_rules(false);
        assert_eq!(without.len() + 1, fixed_rules(true).len());
        assert!(without.iter().all(|rule| rule.words != OnlyPeople::LetAgentIn.words()));
    }

    /// Whoever lets in a computer gives it their own rights and nothing more, so no right to manage is needed.
    #[test]
    fn it_says_which_person() {
        assert_eq!(OnlyPeople::LetComputerIn.needs(), Person::OwnKey);
        assert_eq!(OnlyPeople::GiveKeys.needs(), Person::Manages);
        assert_eq!(OnlyPeople::Decide.needs(), Person::Approves);
        assert_eq!(OnlyPeople::Sign.needs(), Person::Approves);
        assert_eq!(OnlyPeople::StopRun.needs(), Person::Writes);
    }
}
