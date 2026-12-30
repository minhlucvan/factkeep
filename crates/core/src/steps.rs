//! The steps of a kind of work, read from the words of the page where people wrote it.
//!
//! The rule is fixed: the same page, linked pages and members give the same steps. It fills nothing in. What it did not
//! understand it says, and no work follows a step before a person has approved it.

mod language;
mod plan;
mod roles;
mod sentences;
mod standing;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::{FactId, Key, PageStep};

use crate::links;
use crate::plain::as_people_say;
use language::{goes_there, is_article, says_yes};
use roles::{Named, Role, begins_with_role, named, role};
use sentences::{Sentence, Words};

pub use plan::{
    OldStep, PlanDoubt, PlanRead, PlannedQuestion, PlannedStep, read_plan, same_plan_words, same_steps,
};
pub use standing::{
    Signs, WorkStage, counted_at, is_left_out, opened_again, same_words, signed_at, step_is_over, work_stage,
};

/// The most steps that a page may have, as a playbook in a file.
const MOST: usize = 20;
/// The longest sentence of a step, in characters. An agent reads it each time.
const LONGEST: usize = 2_000;
/// The longest title of a step, in characters.
const TITLE: usize = 48;

/// Someone in the space who can do a step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Someone {
    /// Such as `agents/checker` or `people/ana`.
    pub key: Key,
    /// What people call them.
    pub called: String,
}

/// A page to which a page links.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkedPage {
    /// Which one.
    pub page: FactId,
    /// Its text, in Markdown.
    pub text: String,
    /// The member whose page it is. A link to it names them, and is no page to work with.
    pub of: Option<Key>,
}

/// What was read from a page.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StepsRead {
    /// Who leads the work, if the words name someone.
    pub lead: Option<Key>,
    /// What is done, in the order of the text. At least one.
    pub steps: Vec<PageStep>,
    /// The other pages that these steps rest on: each that filled a role or that a step uses.
    pub from: BTreeSet<FactId>,
    /// What was not understood.
    pub unsure: Vec<Unsure>,
}

/// Something in the words that a person should look at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unsure {
    /// The step that it is about, counted from 0.
    pub step: usize,
    /// What it is.
    pub why: String,
}

/// What to say of steps without a yes, both when they are read and when a person is asked for a yes to them. A page in a
/// language that the rule does not know would lose its signature in silence otherwise.
pub fn nobody_signs(steps: &[PageStep]) -> Option<&'static str> {
    let nobody = !steps.iter().any(|step| step.is_yes);
    nobody.then_some("Nobody signs in these steps. Results go to their place without a yes.")
}

/// Reads the steps of a page, or says what to change in its text so that it has some.
///
/// `linked` has each page that this one links to, by how the link is written there, as [`links`](crate::links) gives it.
pub fn read_steps(
    text: &str,
    members: &[Someone],
    linked: &BTreeMap<String, LinkedPage>,
) -> Result<StepsRead, String> {
    let words = Words::of(text);
    let roles = roles_of(&words, members, linked, text);
    let sentences = sentences(words, members, &roles, linked);
    if sentences.is_empty() {
        return Err("there is no step in this text yet: write what is done first, and what then".into());
    }
    if sentences.len() > MOST {
        return Err(format!(
            "the text has {} steps, and work can have at most {MOST}: put some together, or on a page of their own",
            sentences.len()
        ));
    }
    if let Some(place) = sentences.iter().position(|one| one.says.chars().count() > LONGEST) {
        return Err(format!(
            "step {} has more than {LONGEST} characters: say it shorter, and put the rest on a page that it links to",
            place + 1
        ));
    }
    // An address of the web is no page of ours, and nobody has to be told that we do not know it.
    let ours: BTreeSet<String> = links(text).into_keys().collect();
    let lead = roles.iter().find(|role| role.name.to_lowercase() == "lead");
    let mut read = StepsRead::default();
    if let Some(Role { who, from, .. }) = lead
        && let [who] = who.as_slice()
    {
        read.lead = Some(who.clone());
        read.from.extend(from.clone());
    }
    for (place, sentence) in sentences.iter().enumerate() {
        let named = named(sentence, members, &roles, linked);
        let mut unsure = Vec::new();
        let mut step = PageStep {
            says: sentence.says.clone(),
            title: title(&sentence.says, named.as_ref()),
            role: None,
            who: None,
            uses: None,
            to: None,
            is_yes: false,
        };
        who_does(&mut step, sentence, named, !roles.is_empty(), &mut read.from, &mut unsure);
        what_it_links(&mut step, sentence, linked, &ours, &mut unsure);
        if sentence.lacks {
            unsure.push(
                "code, a table or a picture in it is left out: put that on a page, and link to it".to_owned(),
            );
        }
        read.from.extend(step.uses.clone());
        read.steps.push(step);
        read.unsure.extend(unsure.into_iter().map(|why| Unsure { step: place, why }));
    }
    Ok(read)
}

/// Who has which role: first by the page itself, then by the pages that it links to, in the order of their links.
fn roles_of(
    words: &Words,
    members: &[Someone],
    linked: &BTreeMap<String, LinkedPage>,
    text: &str,
) -> Vec<Role> {
    let mut roles: Vec<Role> = Vec::new();
    let mut take = |words: &Words, from: Option<&FactId>| {
        for found in words.others.iter().chain(&words.numbered).filter_map(|one| role(one, members, from)) {
            if !roles.iter().any(|known| known.name.to_lowercase() == found.name.to_lowercase()) {
                roles.push(found);
            }
        }
    };
    take(words, None);
    let mut others: Vec<(Option<usize>, &LinkedPage)> = linked
        .iter()
        .filter(|(_, page)| page.of.is_none())
        .map(|(to, page)| (text.find(to.as_str()), page))
        .collect();
    others.sort_by(|(one, a), (other, b)| (one, &a.page).cmp(&(other, &b.page)));
    for (_, page) in others {
        take(&Words::of(&page.text), Some(&page.page));
    }
    roles
}

/// The sentences that are steps: the items of the numbered lists. Without such a list those that name someone, and
/// without those each one.
fn sentences(
    words: Words,
    members: &[Someone],
    roles: &[Role],
    linked: &BTreeMap<String, LinkedPage>,
) -> Vec<Sentence> {
    let is_step = |one: &Sentence| role(one, members, None).is_none();
    let numbered: Vec<Sentence> = words.numbered.into_iter().filter(is_step).collect();
    if !numbered.is_empty() {
        return numbered;
    }
    let all: Vec<Sentence> =
        words.others.iter().filter(|one| is_step(one)).flat_map(Sentence::split).collect();
    let (some, others): (Vec<_>, Vec<_>) =
        all.into_iter().partition(|one| named(one, members, roles, linked).is_some());
    if some.is_empty() { others } else { some }
}

/// What people call this agent or person.
fn name_in(who: &Key) -> &str {
    who.as_str().rsplit('/').next().unwrap_or_default()
}

/// Who does it, and whether it is a yes.
fn who_does(
    step: &mut PageStep,
    sentence: &Sentence,
    named: Option<Named<'_>>,
    has_roles: bool,
    from: &mut BTreeSet<FactId>,
    unsure: &mut Vec<String>,
) {
    let says_yes = says_yes(&sentence.outside());
    let Some(Named { at, role, who }) = named else {
        step.is_yes = says_yes;
        step.role = begins_with_role(&step.says).filter(|_| has_roles).map(str::to_owned);
        unsure.push(match &step.role {
            Some(role) => {
                format!(
                    "the text does not say who is {}: add a line such as {}",
                    as_people_say(role),
                    as_people_say(&format!("{role}: writer"))
                )
            }
            None => {
                "it names nobody of this space: write who does it, or choose someone when it is due".into()
            }
        });
        return;
    };
    if let Some(role) = role {
        step.role = Some(role.name.clone());
        from.extend(role.from.clone());
    }
    if let [who] = who.as_slice() {
        let is_agent = who.as_str().starts_with("agents/");
        step.is_yes = says_yes && !is_agent;
        step.who = Some(who.clone());
        if says_yes && is_agent {
            unsure.push(format!(
                "{} is an agent, and only a person gives a yes: so this is a step like any other",
                name_in(who)
            ));
        }
    } else {
        step.is_yes = says_yes;
        let kind = |who: &Key| if who.as_str().starts_with("agents/") { "agent" } else { "person" };
        let who: Vec<_> = who.iter().map(|who| format!("the {} {}", kind(who), name_in(who))).collect();
        unsure.push(format!(
            "{} can be {}: give one of them another name, or choose someone when it is due",
            as_people_say(&step.says[at]),
            who.join(" or ")
        ));
    }
}

/// The page to work with, and the place of the result.
fn what_it_links(
    step: &mut PageStep,
    sentence: &Sentence,
    linked: &BTreeMap<String, LinkedPage>,
    ours: &BTreeSet<String>,
    unsure: &mut Vec<String>,
) {
    let outside = sentence.outside();
    for (at, to) in &sentence.links {
        let words = as_people_say(&sentence.says[at.clone()]);
        match linked.get(to) {
            Some(LinkedPage { of: Some(_), .. }) => {}
            Some(LinkedPage { page, .. }) => {
                let place = if goes_there(&outside[..at.start]) { &mut step.to } else { &mut step.uses };
                if place.as_ref().is_some_and(|known| known != page) {
                    unsure.push(format!(
                        "it names more than one page for the same, and {words} does not count"
                    ));
                } else {
                    *place = Some(page.clone());
                }
            }
            // `#price` is a place on this page.
            None if ours.contains(to) && !to.starts_with('#') && !to.starts_with("[[#") => {
                unsure.push(format!("the link {words} leads to no page: correct it in the text"));
            }
            None => {}
        }
    }
}

/// A few words of a sentence for a map: without the name at its beginning, and up to its first comma.
fn title(says: &str, named: Option<&Named<'_>>) -> String {
    let mut rest = says;
    let end = named.filter(|one| {
        let before = says[..one.at.start].trim();
        before.is_empty() || is_article(before)
    });
    let end = end.map(|one| one.at.end).or_else(|| begins_with_role(says).map(str::len));
    if let Some(end) = end {
        rest = says[end..].trim_start_matches(':').trim_start();
    }
    let ends = [", ", ". ", "! ", "? "].iter().filter_map(|end| rest.find(end)).min();
    rest = rest[..ends.unwrap_or(rest.len())].trim_end_matches(['.', '!', '?', ',']);
    if rest.trim().is_empty() {
        rest = says;
    }
    let mut letters = rest.chars();
    let mut title: String = letters.next().into_iter().flat_map(char::to_uppercase).chain(letters).collect();
    if title.chars().count() > TITLE {
        title = title.chars().take(TITLE - 2).collect();
        title.truncate(title.rfind(' ').unwrap_or(title.len()));
        title.push('…');
    }
    title
}
