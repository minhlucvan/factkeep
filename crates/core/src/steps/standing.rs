//! How work that follows a page stands: whether its steps are older than the text, what a return opens again, and what the
//! list of the work says.

use std::ops::RangeInclusive;

use factkeep_contract::{Key, PageStep};

use crate::editing::{Kind, Line, Part, Says, parts};
use crate::{RunStage, StepStage};

/// What the list says of a run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkStage {
    /// An agent has its turn.
    Running,
    /// Only a person can go on.
    WaitsForAPerson,
    /// Every step was done or skipped.
    Done,
    /// A person stopped it.
    Stopped,
}

/// Whether two texts of a page say the same, so that steps read from the one hold for the other. The fields above the
/// text do not count, and neither does how words look. Where a link leads does.
pub fn same_words(then: &str, now: &str) -> bool {
    then == now || all_words(then) == all_words(now)
}

fn all_words(text: &str) -> String {
    let mut words = String::new();
    add(&mut words, &parts(text));
    words
}

/// Each part gets a line of its own, and an item says whether its list has numbers, because that makes it a step.
fn add(words: &mut String, parts: &[Part]) {
    for part in parts.iter().filter(|part| !matches!(part.kind, Kind::Front(_))) {
        words.push('\n');
        match &part.kind {
            Kind::Front(_) => {}
            Kind::Paragraph(line) | Kind::Heading(_, line) => add_line(words, line),
            Kind::List(first, items) => {
                for item in items {
                    words.push_str(if first.is_some() { "\n1. " } else { "\n- " });
                    add(words, &item.parts);
                }
            }
            Kind::Quote(parts) => {
                words.push_str("> ");
                add(words, parts);
            }
            Kind::Code(_, text) | Kind::AsIs(text) => {
                words.push_str("``` ");
                words.push_str(text);
            }
            Kind::Table(_, rows) => {
                for cell in rows.iter().flat_map(|row| &row.cells) {
                    words.push_str("| ");
                    add_line(words, cell);
                }
            }
            Kind::Rule => words.push_str("---"),
        }
    }
}

fn add_line(words: &mut String, line: &Line) {
    let mut open: Option<&str> = None;
    for word in &line.words {
        let to = word.look.link.as_ref().map(|(to, _)| to.as_str());
        if to != open {
            // Where a link leads is a part of what the text says.
            words.push_str(&format!("[{}]", to.unwrap_or_default()));
            open = to;
        }
        match &word.says {
            Says::Text(text) | Says::Code(text) | Says::AsIs(text) => words.push_str(text),
            Says::Wrap | Says::Break => words.push(' '),
        }
    }
}

/// The steps that are open again when a run at the step `at` is sent back to the step `to`, both counted from 0. `None` if
/// that is no earlier step.
pub fn opened_again(at: usize, to: usize) -> Option<RangeInclusive<usize>> {
    (to < at).then_some(to..=at)
}

/// Works out what the list says of a run. `now` is the first step that is not over, and who has it: that need not be the
/// one whom the text names.
pub fn work_stage(run: RunStage, now: Option<(StepStage, Option<&Key>)>) -> WorkStage {
    match (run, now) {
        (RunStage::Stopped, _) => WorkStage::Stopped,
        (RunStage::Kept | RunStage::Skipped, _) => WorkStage::Done,
        (RunStage::Going, Some((StepStage::Waiting | StepStage::Undecided, _))) => WorkStage::WaitsForAPerson,
        (RunStage::Going, Some((_, Some(who)))) if who.as_str().starts_with("agents/") => WorkStage::Running,
        (RunStage::Going, Some(_)) => WorkStage::WaitsForAPerson,
        // Between two looks at the store, the last step can be over and the run not yet.
        (RunStage::Going, None) => WorkStage::Running,
    }
}

/// At which of the steps that are approved now a run stands that is at `step`, which can be of an older version. `None` if
/// none has the same sentence. `place` is where the step stands in its own version, from 0.
pub fn counted_at(place: usize, step: &PageStep, approved: &[PageStep]) -> Option<usize> {
    let is_same = |other: &PageStep| other.says == step.says;
    if approved.get(place).is_some_and(is_same) {
        return Some(place);
    }
    approved.iter().position(is_same)
}
