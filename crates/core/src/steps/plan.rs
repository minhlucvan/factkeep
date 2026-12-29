//! The plan of a job, read from the words of its page.
//!
//! It is read as the steps of a kind of work are, with lines below a step that say where it writes and what comes first. The
//! rule is fixed and fills nothing in. What points nowhere stops the plan, so that nobody starts what they did not see.

use std::collections::{BTreeMap, BTreeSet};

use factkeep_contract::Key;

use super::sentences::Sentence;
use super::{LONGEST, MOST, Someone, named, title};
use crate::editing::{Item, Kind, Line, Part, parts};
use crate::plain::as_people_say;
use crate::tasks::circle;

/// The longest title that is written as one, in characters.
const LONGEST_TITLE: usize = 120;

/// What was read from a plan.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlanRead {
    /// The steps, in the order of the text. At least one.
    pub steps: Vec<PlannedStep>,
    /// What its writer needs to know.
    pub questions: Vec<PlannedQuestion>,
    /// The agents that it adds.
    pub agents: Vec<Key>,
    /// When the job is done, if the plan says so.
    pub done_when: Vec<String>,
    /// What a person should look at. It stops nothing.
    pub unsure: Vec<PlanDoubt>,
    /// What must be clear before anybody starts it.
    pub stops: Vec<PlanDoubt>,
}

/// One step of a plan. All places in lists count from 0.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlannedStep {
    /// Its title.
    pub title: String,
    /// All its words, without the lines that say where it writes and what comes first.
    pub says: String,
    /// The person who does it, if one of its sentences begins with them.
    pub who: Option<Key>,
    /// Where it may write.
    pub writes: Vec<Key>,
    /// The steps that come first.
    pub after: Vec<usize>,
    /// The questions without whose answer it does not begin.
    pub needs: Vec<usize>,
    /// The steps whose doers must not do it. They come first too, because who did them is known only then.
    pub not_by: Vec<usize>,
}

/// A question of a plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlannedQuestion {
    /// The words.
    pub text: String,
    /// What to choose from.
    pub choices: Vec<String>,
}

/// Something in a plan that a person should look at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanDoubt {
    /// The step that it is about, counted from 0. None if it is the plan as a whole.
    pub step: Option<usize>,
    /// What it is.
    pub why: String,
}

/// What the lines below a heading are.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Under {
    Steps,
    Done,
    Questions,
}

impl Under {
    fn heading(says: &str) -> Self {
        let says = plain_words(says);
        if says == "done when" {
            Self::Done
        } else if says.ends_with("need to know") || says.ends_with("needs to know") {
            Self::Questions
        } else {
            Self::Steps
        }
    }
}

/// What a line below a step says.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Says {
    Writes,
    After,
    Needs,
    NotBy,
}

const LINES: [(&str, Says); 4] =
    [("Writes", Says::Writes), ("After", Says::After), ("Needs", Says::Needs), ("Not by", Says::NotBy)];

/// A line such as `Writes: [Holidays](/people/holidays)`, and the words behind its colon.
fn line_of(sentence: &Sentence) -> Option<(Says, Sentence)> {
    let (name, _) = sentence.says.split_once(':')?;
    let (_, says) = LINES.iter().find(|(known, _)| known.eq_ignore_ascii_case(name.trim()))?;
    Some((*says, sentence.part(name.len() + 1..sentence.says.len())))
}

/// A step as it is written, before its lines are led to other steps.
struct Written {
    number: u64,
    sentence: Sentence,
    title: String,
    lines: Vec<(Says, Sentence)>,
}

impl Written {
    fn of(number: u64, item: &Item) -> Self {
        let (mut own, mut lines) = (Vec::new(), Vec::new());
        for part in &item.parts {
            let Kind::List(first, items) = &part.kind else {
                own.push(part.clone());
                continue;
            };
            let mut left = Vec::new();
            for item in items {
                match line_of(&Sentence::of_item(item)) {
                    Some(line) => lines.push(line),
                    None => left.push(item.clone()),
                }
            }
            if !left.is_empty() {
                own.push(Part { at: part.at.clone(), kind: Kind::List(*first, left) });
            }
        }
        let bold = match own.first() {
            Some(Part { kind: Kind::Paragraph(line), .. }) => bold_words(line),
            _ => String::new(),
        };
        let sentence = Sentence::of_item(&Item { at: item.at.clone(), done: item.done, parts: own });
        let is_title = !bold.is_empty() && bold.chars().count() <= LONGEST_TITLE;
        let title = if is_title { bold } else { title(&sentence.says, None) };
        Self { number, sentence, title, lines }
    }
}

/// The bold words with which a line begins.
fn bold_words(line: &Line) -> String {
    let words = line.words.iter().take_while(|word| word.look.strong).cloned().collect();
    let bold = Sentence::of(&Line { at: line.at.clone(), words }).says;
    bold.trim_end_matches(['.', ':', ',']).trim_end().to_owned()
}

/// Reads a plan, or says what to change in its text so that it has steps.
///
/// `people` are those who can do a step, and `links` says where a link leads that does not begin with `/`.
pub fn read_plan(text: &str, people: &[Someone], links: &BTreeMap<String, Key>) -> Result<PlanRead, String> {
    let mut read = PlanRead::default();
    let (mut written, mut asked) = (Vec::new(), Vec::new());
    let mut under = Under::Steps;
    for part in parts(text) {
        match (&part.kind, under) {
            (Kind::Heading(_, line), _) => under = Under::heading(&Sentence::of(line).says),
            (Kind::Paragraph(line), _) => new_agents(&Sentence::of(line), links, &mut read),
            (Kind::List(_, items), Under::Done) => {
                read.done_when.extend(items.iter().map(|item| Sentence::of_item(item).says));
            }
            (Kind::List(first, items), Under::Questions) => {
                asked.extend((first.unwrap_or(1)..).zip(items.iter().map(question)));
            }
            (Kind::List(Some(first), items), Under::Steps) => {
                written.extend((*first..).zip(items).map(|(number, item)| Written::of(number, item)));
            }
            (Kind::List(None, items), Under::Steps) => {
                items.iter().for_each(|item| new_agents(&Sentence::of_item(item), links, &mut read));
            }
            _ => {}
        }
    }
    read.done_when.retain(|line| !line.is_empty());
    asked.retain(|(_, one)| !one.text.is_empty());
    written.retain(|step| !step.sentence.says.is_empty() || !step.lines.is_empty());
    if written.is_empty() {
        return Err("there is no step in this plan yet: write them as a list with numbers".into());
    }
    if written.len() > MOST || asked.len() > MOST {
        return Err(format!(
            "the plan has {} steps and {} questions, and at most {MOST} of each are allowed: put some together",
            written.len(),
            asked.len()
        ));
    }
    if let Some(place) = written.iter().position(|one| one.sentence.says.chars().count() > LONGEST) {
        return Err(format!("step {} has more than {LONGEST} characters: say it shorter", place + 1));
    }
    let titles: Vec<(u64, String)> =
        written.iter().map(|one| (one.number, plain_words(&one.title))).collect();
    let questions: Vec<(u64, String)> =
        asked.iter().map(|(number, one)| (*number, plain_words(&one.text))).collect();
    read.questions = asked.into_iter().map(|(_, one)| one).collect();
    for (place, one) in written.into_iter().enumerate() {
        let (mut unsure, mut stops) = (Vec::new(), Vec::new());
        let step = one.read(place, people, links, (&titles, &questions), &mut unsure, &mut stops);
        read.steps.push(step);
        let about = |why| PlanDoubt { step: Some(place), why };
        read.unsure.extend(unsure.into_iter().map(about));
        read.stops.extend(stops.into_iter().map(about));
    }
    no_circle(&mut read);
    Ok(read)
}

impl Written {
    fn read(
        self,
        place: usize,
        people: &[Someone],
        links: &BTreeMap<String, Key>,
        (titles, questions): (&[(u64, String)], &[(u64, String)]),
        unsure: &mut Vec<String>,
        stops: &mut Vec<String>,
    ) -> PlannedStep {
        let Self { sentence, title, lines, .. } = self;
        let mut step = PlannedStep { title, says: sentence.says.clone(), ..PlannedStep::default() };
        if step.says.is_empty() {
            stops.push("it has no words: say what is done".into());
        }
        // Else a limit that a person reads there would be none.
        for (name, _) in LINES.iter().filter(|(name, _)| step.says.contains(&format!("{name}:"))) {
            stops.push(format!(
                "`{name}:` stands within its words: put it on a line of its own below, with a dash"
            ));
        }
        if sentence.lacks {
            unsure.push("code, a table or a picture in it is left out: say it in words".into());
        }
        match does(&sentence, people, links).as_slice() {
            [] => {}
            [who] => step.who = Some(who.clone()),
            some => {
                let names: Vec<_> = some.iter().map(|who| format!("`{who}`")).collect();
                stops.push(format!("it can be for {}: write the whole name", names.join(" or ")));
            }
        }
        for (says, line) in &lines {
            match says {
                Says::Writes => {
                    let (found, wrong) = addresses(line, links);
                    step.writes.extend(found);
                    stops.extend(wrong);
                }
                Says::After | Says::NotBy => match points_to(&line.says, titles, "step") {
                    Ok(found) if found.contains(&place) => {
                        stops.push("it comes after itself: name another step".into());
                    }
                    Ok(found) => {
                        if *says == Says::NotBy {
                            step.not_by.extend(&found);
                        }
                        step.after.extend(found);
                    }
                    Err(why) => stops.push(why),
                },
                Says::Needs => match points_to(&line.says, questions, "question") {
                    Ok(found) => step.needs.extend(found),
                    Err(why) => stops.push(why),
                },
            }
        }
        step.writes.sort();
        step.writes.dedup();
        for list in [&mut step.after, &mut step.needs, &mut step.not_by] {
            list.sort_unstable();
            list.dedup();
        }
        step
    }
}

fn question(item: &Item) -> PlannedQuestion {
    let (mut own, mut choices) = (Vec::new(), Vec::new());
    for part in &item.parts {
        match &part.kind {
            Kind::List(_, items) => choices.extend(items.iter().map(|item| Sentence::of_item(item).says)),
            _ => own.push(part.clone()),
        }
    }
    choices.retain(|choice| !choice.is_empty());
    let text = Sentence::of_item(&Item { at: item.at.clone(), done: item.done, parts: own }).says;
    PlannedQuestion { text, choices }
}

/// The people with whose name one of the sentences begins. Whoever is named further on is only spoken of.
fn does(says: &Sentence, people: &[Someone], links: &BTreeMap<String, Key>) -> Vec<Key> {
    let begins = |one: &Sentence| {
        if let Some((at, to)) = one.links.first().filter(|(at, _)| at.start == 0 && !at.is_empty()) {
            let who = address(to, links).filter(|who| people.iter().any(|one| one.key == *who));
            if who.is_some() || at.end == one.says.len() {
                return who.map(|who| vec![who]);
            }
        }
        named(one, people, &[], &BTreeMap::new()).filter(|one| one.at.start == 0).map(|one| one.who)
    };
    says.split().iter().find_map(begins).unwrap_or_default()
}

/// Notes the agents of a line such as `New agent: [archivist](/agents/archivist)`.
fn new_agents(line: &Sentence, links: &BTreeMap<String, Key>, read: &mut PlanRead) {
    let Some((name, _)) = line.says.split_once(':') else { return };
    if !["new agent", "new agents"].contains(&name.trim().to_lowercase().as_str()) {
        return;
    }
    let (found, wrong) = addresses(&line.part(name.len() + 1..line.says.len()), links);
    let mut stops = wrong;
    for key in found {
        let is_agent = key.as_str().strip_prefix("agents/").is_some_and(|name| !name.contains('/'));
        if !is_agent {
            stops.push(format!("`{key}` is no agent: link to its page, such as `/agents/archivist`"));
        } else if !read.agents.contains(&key) {
            read.agents.push(key);
        }
    }
    read.stops.extend(stops.into_iter().map(|why| PlanDoubt { step: None, why }));
}

/// The addresses in a line: those of its links, or else words that begin with `/`. And what is none.
fn addresses(line: &Sentence, links: &BTreeMap<String, Key>) -> (Vec<Key>, Vec<String>) {
    let (mut found, mut wrong) = (Vec::new(), Vec::new());
    let rest = line.outside();
    let plain = rest.split([',', ' ']).filter(|word| word.starts_with('/'));
    for to in line.links.iter().map(|(_, to)| to.as_str()).chain(plain) {
        match address(to, links) {
            Some(key) if key.as_str() == "sys" || key.as_str().starts_with("sys/") => {
                wrong.push(format!("`{key}` belongs to Factkeep: name another place"));
            }
            Some(key) => found.push(key),
            None => wrong.push(format!(
                "{} is no address: write it from the top, such as `/people/holidays`",
                as_people_say(to)
            )),
        }
    }
    if found.is_empty() && wrong.is_empty() {
        wrong.push("a line names no address: link to a page, such as `/people/holidays`".into());
    }
    (found, wrong)
}

fn address(to: &str, links: &BTreeMap<String, Key>) -> Option<Key> {
    if let Some(key) = links.get(to) {
        return Some(key.clone());
    }
    let plain = to.strip_prefix('/')?.trim_end_matches('/');
    Key::parse(plain.strip_suffix(".md").unwrap_or(plain)).ok()
}

/// Which of these a line means, by their words or by their numbers. All that it names must be there exactly once.
fn points_to(says: &str, all: &[(u64, String)], what: &str) -> Result<Vec<usize>, String> {
    let one = |said: &str| -> Result<usize, String> {
        let (words, number) = (plain_words(said), said.trim().trim_end_matches('.').parse::<u64>().ok());
        let is_it = |(its, text): &(u64, String)| match number {
            Some(number) => *its == number,
            None => !words.is_empty() && *text == words,
        };
        let mut found = all.iter().enumerate().filter(|(_, one)| is_it(one)).map(|(place, _)| place);
        match (found.next(), found.next()) {
            (Some(place), None) => Ok(place),
            (Some(_), Some(_)) => {
                Err(format!("{} means more than one {what}: give them other words", as_people_say(said)))
            }
            (None, _) => Err(format!("it names {}, and there is no such {what}", as_people_say(said))),
        }
    };
    // The words can have a comma in them, so they are tried as a whole first.
    let whole = one(says);
    if whole.is_ok() || !says.contains([',', ';']) && !says.contains(" and ") {
        return whole.map(|place| vec![place]);
    }
    let some = says.split([',', ';']).flat_map(|some| some.split(" and "));
    let some: Result<Vec<usize>, String> =
        some.map(str::trim).filter(|one| !one.is_empty()).map(one).collect();
    some.map_err(|_| whole.err().unwrap_or_default())
}

/// The words alone, so that a full stop or a large letter makes no other title.
fn plain_words(text: &str) -> String {
    let lower = text.to_lowercase();
    let words = lower.split(|letter: char| !letter.is_alphanumeric()).filter(|word| !word.is_empty());
    words.collect::<Vec<_>>().join(" ")
}

/// Whether two titles or questions have the same words.
pub fn same_plan_words(one: &str, other: &str) -> bool {
    plain_words(one) == plain_words(other)
}

fn no_circle(read: &mut PlanRead) {
    let names: Vec<String> = (0..read.steps.len()).map(|place| place.to_string()).collect();
    let after = |step: &PlannedStep| step.after.iter().map(|place| names[*place].as_str()).collect();
    let all: BTreeMap<&str, Vec<&str>> =
        names.iter().map(String::as_str).zip(read.steps.iter().map(after)).collect();
    let Some(found) = circle(&all) else { return };
    let places: Vec<usize> = found.iter().filter_map(|name| name.parse().ok()).collect();
    let titles: Vec<_> = places.iter().map(|place| as_people_say(&read.steps[*place].title)).collect();
    let why = format!("these steps wait for each other: {}", titles.join(", "));
    read.stops.push(PlanDoubt { step: places.first().copied(), why });
}

/// A step that has a task already.
#[derive(Clone, Copy, Debug)]
pub struct OldStep<'a> {
    /// What it is called.
    pub title: &'a str,
    /// Where it may write.
    pub writes: &'a [Key],
}

/// Which old step each new one is. It is the one with its title. If no title fits, it is the one with the same places, if
/// there is exactly one on each side.
pub fn same_steps(new: &[PlannedStep], old: &[OldStep<'_>]) -> Vec<Option<usize>> {
    let mut same: Vec<Option<usize>> = vec![None; new.len()];
    let mut left: BTreeSet<usize> = (0..old.len()).collect();
    for (step, found) in new.iter().zip(&mut same) {
        *found = left.iter().copied().find(|at| same_plan_words(old[*at].title, &step.title));
        found.iter().for_each(|at| drop(left.remove(at)));
    }
    let places = |writes: &[Key]| writes.iter().cloned().collect::<BTreeSet<Key>>();
    let others: Vec<usize> = (0..new.len()).filter(|at| same[*at].is_none()).collect();
    for &at in &others {
        let own = places(&new[at].writes);
        let is_alone = others.iter().filter(|at| places(&new[**at].writes) == own).count() == 1;
        let mut fits = left.iter().copied().filter(|at| places(old[*at].writes) == own);
        if let (true, Some(one), None) = (is_alone && !own.is_empty(), fits.next(), fits.next()) {
            same[at] = Some(one);
        }
    }
    same
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::key;

    fn read(text: &str) -> PlanRead {
        let ana = |name: &str| Someone { key: key(&format!("people/{name}")), called: name.into() };
        read_plan(text, &[ana("ana"), ana("tom")], &BTreeMap::new()).unwrap()
    }

    fn whys(all: &[PlanDoubt]) -> Vec<(Option<usize>, &str)> {
        all.iter().map(|one| (one.step, one.why.as_str())).collect()
    }

    #[test]
    fn a_whole_plan() {
        let plan = read(
            "Some words.\n\n1. **Write it.** One page from the files.\n   - Writes: [Holidays](/people/holidays)\n   \
             - Needs: How many days, in all?\n2. **Compare it.** Name what is wrong.\n   - look twice\n   - Writes: \
             /people/wrong, /people/more\n   - Not by: Write it\n3. **Say who answers.** Ana chooses.\n   - After: 1 \
             and 2\n\nNew agent: [archivist](/agents/archivist)\n\n## Done when\n\n- It is found\n\n## What we need to \
             know\n\n1. How many days, in all?\n   - 25\n   - 28\n",
        );
        assert_eq!((plan.stops.len(), plan.unsure.len()), (0, 0), "{plan:?}");
        let titles: Vec<_> = plan.steps.iter().map(|step| step.title.as_str()).collect();
        assert_eq!(titles, ["Write it", "Compare it", "Say who answers"]);
        assert_eq!(plan.steps[0].says, "Write it. One page from the files.");
        assert_eq!((&plan.steps[0].writes, &plan.steps[0].needs), (&vec![key("people/holidays")], &vec![0]));
        assert_eq!(plan.steps[1].says, "Compare it. Name what is wrong. look twice");
        assert_eq!(plan.steps[1].writes, [key("people/more"), key("people/wrong")]);
        assert_eq!((&plan.steps[1].after, &plan.steps[1].not_by), (&vec![0], &vec![0]));
        assert_eq!((&plan.steps[2].who, &plan.steps[2].after), (&Some(key("people/ana")), &vec![0, 1]));
        assert_eq!(plan.agents, [key("agents/archivist")]);
        assert_eq!(plan.done_when, ["It is found"]);
        assert_eq!(plan.questions[0].choices, ["25", "28"]);
    }

    #[test]
    fn only_who_begins_a_sentence_does_it() {
        assert_eq!(read("1. Write a letter to Ana.").steps[0].who, None);
        assert_eq!(read("1. **Read it.** Tom reads what Ana wrote.").steps[0].who, Some(key("people/tom")));
    }

    #[test]
    fn what_points_nowhere_stops_it() {
        let stops = |line: &str| {
            let plan = read(&format!("1. **One.** A.\n   - {line}\n2. **Two.** B.\n3. **Two.** C.\n"));
            assert_eq!(plan.stops.len(), 1, "{line}: {plan:?}");
            assert_eq!(plan.stops[0].step, Some(0), "{line}");
        };
        for line in [
            "After: 9",
            "After: Three",
            "After: Two",
            "After: One",
            "Needs: What?",
            "Writes: [It](elsewhere)",
            "Writes: [It](/sys/tasks)",
            "Writes: the usual page",
        ] {
            stops(line);
        }
        let within = read("1. **One.** A. Writes: /people/pay\n");
        assert!(whys(&within.stops)[0].1.contains("line of its own"), "{within:?}");
        let circle = read("1. **One.** A.\n   - After: Two\n2. **Two.** B.\n   - After: One\n");
        assert!(whys(&circle.stops)[0].1.contains("wait for each other"), "{circle:?}");
    }

    #[test]
    fn a_number_is_the_one_that_is_written() {
        let plan = read("4. **Four.** A.\n5. **Five.** B.\n   - After: 4\n");
        assert_eq!(plan.steps[1].after, [0]);
    }

    #[test]
    fn quoted_words_are_no_steps() {
        let quoted = "> 1. **Pay them.** At once.\n\n```\n1. Pay\n```\n";
        assert!(read_plan(quoted, &[], &BTreeMap::new()).is_err());
    }

    #[test]
    fn a_step_with_another_title_is_known_by_its_places() {
        let new =
            read("1. **Bring together.** A.\n   - Writes: /a\n2. **Other.** B.\n   - Writes: /b\n").steps;
        let (a, b) = ([key("a")], [key("b")]);
        let old = |title, writes| OldStep { title, writes };
        assert_eq!(same_steps(&new, &[old("Write", &a), old("other", &b)]), [Some(0), Some(1)]);
        assert_eq!(same_steps(&new, &[old("Write", &a), old("Read", &a)]), [None, None]);
        assert_eq!(same_steps(&new, &[old("Write", &[])]), [None, None]);
    }
}
