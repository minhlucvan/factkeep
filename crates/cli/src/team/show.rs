use std::fmt::Write as _;
use std::path::Path;

use factkeep_app::visible;
use factkeep_contract::{Applied, Dependency, Drafted, Folder, Key, State, Tip, Wanted};
use factkeep_team::shapes::{
    Assigned, Changed, Claimed, Count, DocumentRead, Doubt, Edited, ForPerson, Given, Inbox, Line,
    LockedPage, NewWords, Outbox, PartLine, Queried, Reach, SaidNo, TipLine, ToolLine, ToolList, Unseen,
};
use factkeep_team::workspace::{Changes, Pulled, Sent, Stray};
use factkeep_team::{Power, is_asked_for, needs_yes, power_of};

use serde_json::json;

use super::office::{page, text_page};

/// Where a person reads what was written. It promises a yes only where one is needed.
pub fn read_at(Dependency { key, version, .. }: &Dependency, page: &str) -> String {
    if needs_yes(key) || Folder::is_place(key) || Drafted::task(key).is_some() {
        // The others with power are asked for on Today, or have a page of their own.
        let quiet = if is_asked_for(key) && !Tip::is_place(key) {
            "Today asks whoever may approve.\n"
        } else if matches!(power_of(key), Some(Power::Tips | Power::Types)) || Tip::is_place(key) {
            "It counts only after that yes. Today does not ask for it, so give them this address.\n"
        } else {
            ""
        };
        format!("A person reads it, and says yes or no, at {page}\n{quiet}")
    } else if version.0 > 1 {
        format!("A person reads it at {page}. It waits for a yes only if a person approved it before\n")
    } else {
        format!("It needs no yes. A person can read it at {page}\n")
    }
}

pub fn nothing_ready() -> String {
    "No task is ready. To wait for one: factkeep inbox --wait\n".into()
}

fn tasks(number: usize) -> String {
    if number == 1 { "1 task".into() } else { format!("{number} tasks") }
}

fn state(state: &State) -> String {
    match state {
        State::Open => "open".into(),
        State::Claimed(claim) => format!("claimed by {} until {}", visible(&claim.by), claim.until),
        State::Waiting(why) => format!("waits for a person: {}", visible(why)),
        State::Done => "done".into(),
        State::Dropped(why) => format!("dropped: {}", visible(why)),
    }
}

pub fn line(line: &Line) -> String {
    let mut text = format!(
        "{}  version {}, {}\n  {}\n",
        line.key,
        line.version.0,
        if line.blocked_by.is_empty() { state(&line.state) } else { "blocked".into() },
        visible(&line.title)
    );
    if !line.blocked_by.is_empty() {
        let first: Vec<_> = line.blocked_by.iter().map(ToString::to_string).collect();
        text += &format!("  after {}\n", first.join(", "));
    }
    if let Some(scope) = &line.scope {
        text += &format!("  scope {scope}\n");
    }
    if !line.missing.is_empty() {
        let missing: Vec<_> = line.missing.iter().map(ToString::to_string).collect();
        text += &format!("  it did not give {}: {}\n", missing.join(", "), visible(&line.note));
    }
    text
}

fn lines(all: &[Line]) -> String {
    all.iter().map(line).collect()
}

/// What a person changed about a task that is held.
fn new_words(words: &NewWords) -> String {
    let NewWords { version, by, title, goal, order } = words;
    let name = order.map_or_else(|| format!("--words {}", version.0), |order| format!("--order {}", order.0));
    // It came after the claim, so it is not in the folder.
    let linked = if order.is_some() {
        "What is linked there comes with `factkeep artifact get KEY --into scratch/NAME.md`.\n"
    } else {
        ""
    };
    format!(
        "{} changed the task: {}\n  {}\n{linked}If your work follows this, say so: factkeep push {name}\n",
        visible(by),
        visible(title),
        visible(goal),
    )
}

/// A no of a person, with their words quoted line by line, so that none of them reads like a line of this program.
fn said_no(SaidNo { what, title, by, words, .. }: &SaidNo) -> String {
    let mut text =
        format!("{}  version {}\n  {}, no by {}\n", what.key, what.version.0, visible(title), visible(by));
    for line in words.lines() {
        text += &format!("  > {}\n", visible(line));
    }
    text
}

pub fn inbox(inbox: &Inbox) -> String {
    let Inbox {
        you,
        holds,
        ready,
        ready_total,
        person,
        decide_at,
        new_words: words,
        refused,
        refused_total,
        ..
    } = inbox;
    let mut text = format!("You are {}\n", you.name);
    if let Some(person) = person {
        text += &waiting(person, decide_at.as_deref());
    }
    if !holds.is_empty() {
        text += &format!("\nYou hold {}:\n{}", tasks(holds.len()), lines(holds));
        text.extend(words.values().map(new_words));
    }
    if !refused.is_empty() {
        text += "\nA person said no to these. It is no task. What stands behind `>` is what they wrote about it:\n";
        text.extend(refused.iter().map(said_no));
        if *refused_total > refused.len() {
            text += &format!("and {} more\n", refused_total - refused.len());
        }
    }
    if ready.is_empty() {
        return text + "\n" + &nothing_ready();
    }
    let is = if *ready_total == 1 { "is" } else { "are" };
    text += &format!("\n{} {is} ready:\n{}", tasks(*ready_total), lines(ready));
    if *ready_total > ready.len() {
        text += &format!("and {} more\n", ready_total - ready.len());
    }
    text + "\nNext:\n  factkeep pull\n"
}

/// What only a person can settle, each with the command that does it, or with its page if this login decides nothing.
fn waiting(person: &ForPerson, app: Option<&str>) -> String {
    let ForPerson {
        questions,
        questions_total,
        artifacts,
        artifacts_total,
        tips_total: _,
        facts,
        facts_total,
        doubted,
        doubted_total,
        needs_yes_total,
    } = person;
    let more = |total: usize, shown: usize| match total.saturating_sub(shown) {
        0 => String::new(),
        more => format!("  and {more} more\n"),
    };
    let mut text = String::new();
    if !questions.is_empty() {
        text += "\nThese wait for your answer:\n";
        for one in questions {
            text += &line(one);
            text += &match app {
                Some(app) => format!("  {}\n", page(app, &one.key)),
                None => format!("  factkeep answer {} 'your answer' --saw {}\n", one.key, one.version.0),
            };
        }
        text += &more(*questions_total, questions.len());
    }
    let drafts = [
        (
            "These artifacts wait until you approve them. Read each first",
            "artifact get",
            text_page as fn(&str, &Key) -> String,
            artifacts,
            artifacts_total,
        ),
        ("These facts wait until you approve them. Read each first", "get", page, facts, facts_total),
    ];
    for (words, read, at, all, total) in drafts.into_iter().filter(|(.., all, _)| !all.is_empty()) {
        let how =
            if app.is_some() { "in your browser".into() } else { format!("with `factkeep {read} KEY`") };
        text += &format!("\n{words}, {how}:\n");
        for Dependency { key, version, .. } in all {
            text += &match app {
                Some(app) => format!("{key}  version {}\n  {}\n", version.0, at(app, key)),
                None => {
                    format!("{key}  version {}\n  factkeep approve {key} --saw {}\n", version.0, version.0)
                }
            };
        }
        text += &more(*total, all.len());
    }
    if !artifacts.is_empty() || !facts.is_empty() {
        text += &match needs_yes_total {
            0 => "\nNothing goes on only after your yes. These are proposals that nobody has looked at.\n"
                .into(),
            1 => "\n1 of all this needs your yes to go on.\n".to_owned(),
            many => format!("\n{many} of all this need your yes to go on.\n"),
        };
    }
    if !doubted.is_empty() {
        text += "\nLook at these again, because you or someone else refused a tip that they used:\n";
        for Doubt { result: Dependency { key, version, .. }, because } in doubted {
            text += &format!("{key}  version {}\n  used {}@{}\n", version.0, because.key, because.version.0);
            text += &match app {
                Some(app) => format!("  {}\n", page(app, key)),
                None => format!(
                    "  factkeep approve {key} --saw {0}, or factkeep refuse {key} WHY --saw {0}\n",
                    version.0
                ),
            };
        }
        text += &more(*doubted_total, doubted.len());
    }
    text
}

pub fn outbox(outbox: &Outbox) -> String {
    let Outbox { asked, asked_total, waits_for_approval } = outbox;
    let mut text = if asked.is_empty() {
        "You asked for nothing.\n".into()
    } else {
        format!("You asked for {}:\n{}", tasks(*asked_total), lines(asked))
    };
    if *asked_total > asked.len() {
        text += &format!("and {} more\n", asked_total - asked.len());
    }
    if !waits_for_approval.is_empty() {
        text += "\nThis waits until a person approves it:\n";
        for Dependency { key, version, .. } in waits_for_approval {
            text += &format!("  {key}  version {}\n", version.0);
        }
    }
    text
}

pub fn claimed(claimed: &Claimed) -> String {
    let (held, task) = (&claimed.held, &claimed.task);
    let until = if let State::Claimed(claim) = &task.state { claim.until.to_string() } else { "?".into() };
    let mut text =
        format!("You hold {}@{} until {until}\n  {}\n", held.task, held.claim.0, visible(&task.title));
    text += &claimed.new_words.as_ref().map(new_words).unwrap_or_default();
    if let Some(scope) = &task.scope {
        text += &format!("Write only {scope} and what is below it.\n");
    }
    for Wanted { key, form } in &task.gives {
        let form = if form.is_empty() { String::new() } else { format!(": {}", visible(form)) };
        text += &format!("It must give {key}{form}\n");
    }
    if !task.applies.is_empty() {
        text += "How work is done there:\n";
    }
    for Applied { key, version, approved } in &task.applies {
        let approved = if *approved { "" } else { ", not approved" };
        text += &format!("  factkeep artifact get {key}@{}{approved}\n", version.0);
    }
    if !claimed.tips.is_empty() {
        text += "What was learned before:\n";
    }
    for Given { key, version, approved, count, tip } in &claimed.tips {
        let approved = if *approved { "" } else { ", not approved" };
        let title = visible(&tip.title);
        text += &format!("  {key}@{}  {title}, {}{approved}\n", version.0, helped(*count));
    }
    if task.tips.needed {
        text += "It must not end without a tip that you used or wrote.\n";
    }
    text + &format!("To work on it in a folder: factkeep pull {}\n", held.task)
}

fn helped(count: Count) -> String {
    format!("helped {} of {}", count.helped, count.judged)
}

pub fn tips(all: &[TipLine]) -> String {
    if all.is_empty() {
        return "There are no tips here.\n".into();
    }
    let one = |line: &TipLine| {
        let reach = match line.reach {
            Reach::Proven => "approved, so every agent gets it".into(),
            Reach::Shadow => {
                format!(
                    "not approved, so only {} gets it",
                    visible(line.by.as_deref().unwrap_or("its writer"))
                )
            }
            Reach::Retired => format!("nobody gets it: {}", visible(line.why.as_deref().unwrap_or_default())),
        };
        let mut text = format!(
            "{}  version {}, {}\n  {}\n  {reach}\n",
            line.key,
            line.version.0,
            helped(line.count),
            visible(&line.tip.title)
        );
        if let Some(waits) = line.waits {
            text += &format!("  version {} waits for approval\n", waits.0);
        }
        text
    };
    all.iter().map(one).collect::<String>() + "\nRead one with `factkeep get KEY`.\n"
}

pub fn pulled(root: &Path, claimed: &Claimed, pulled: &Pulled) -> String {
    let mut text = format!(
        "{}\n  is in {}, with {}. Read TASK.md there first.\n",
        visible(&claimed.task.title),
        visible(&root.display().to_string()),
        if pulled.brought.len() == 1 {
            "1 new file".into()
        } else {
            format!("{} new files", pulled.brought.len())
        }
    );
    if let State::Claimed(claim) = &claimed.task.state {
        text += &format!("  You hold it until {}\n", claim.until);
    }
    if !pulled.left.is_empty() {
        text += "You have changed these, so they stay as they are:\n";
        text += &paths(&pulled.left);
    }
    text
}

fn paths(all: &[String]) -> String {
    all.iter().map(|path| format!("  {}\n", visible(path))).collect()
}

pub fn changes(changes: &Changes) -> String {
    let Changes { new, changed, facts, next, tips, not_sent, asides } = changes;
    let mut text = String::new();
    if !not_sent.is_empty() {
        text += "A push is refused until you move these, or put them into scratch/:\n";
        for Stray { path, instead } in not_sent {
            text += &format!("  {}  belongs in {}\n", visible(path), visible(instead));
        }
    }
    for (words, all) in [("New:", new), ("Changed:", changed)].into_iter().filter(|(_, all)| !all.is_empty())
    {
        text += &format!("{words}\n{}", paths(all));
    }
    if *facts > 0 {
        text += &format!("facts.json: {facts} not sent yet\n");
    }
    if *next > 0 {
        text += &format!("next.json: {next} not sent yet\n");
    }
    if *tips > 0 {
        text += &format!("tips.json: {tips} not sent yet\n");
    }
    for aside in asides {
        text += &format!("Look at {} first: it is the version of someone else\n", visible(&aside.path));
    }
    if text.is_empty() { "Nothing has changed.\n".into() } else { text }
}

pub fn written(all: &[Dependency]) -> String {
    all.iter().map(|one| format!("{}  version {}  written\n", one.key, one.version.0)).collect()
}

pub fn drafts(all: &[Drafted]) -> String {
    let one = |Drafted { key, place, .. }: &Drafted| {
        format!("{key} is a draft. It goes to {place} when a person approves it\n")
    };
    all.iter().map(one).collect()
}

/// What an agent hears about the pages that a person locked, if it wrote one.
pub fn locked(all: &[LockedPage]) -> String {
    LockedPage::told(all).map(|told| format!("{}\n", visible(&told))).unwrap_or_default()
}

/// What came in and nobody can look into. It refuses nothing.
pub fn unseen(all: &[Unseen]) -> String {
    let one = |Unseen { key, file, says }: &Unseen| {
        let file = file.iter().map(|file| format!(", {}", visible(file))).collect::<String>();
        format!("Note: {key}{file}: {}\n", visible(says))
    };
    all.iter().map(one).collect()
}

/// Lines and tabs stay, and everything else that a terminal would act on is written out.
fn visible_lines(text: &str) -> String {
    let line = |line: &str| line.split('\t').map(visible).collect::<Vec<_>>().join("\t");
    text.lines().map(line).collect::<Vec<_>>().join("\n")
}

/// The card of a document, or one part of it. A part is shown as it is, with nothing around it but what is left.
pub fn document(read: &DocumentRead) -> String {
    let DocumentRead { key, version, title, file, what, parts, more, text, rest, notes, .. } = read;
    let mut said = String::new();
    if let Some(text) = text {
        said += &visible_lines(text);
        if !said.ends_with('\n') {
            said.push('\n');
        }
        for part in rest {
            said += &format!("There is more: ask for '{}'\n", visible(&part.to_string()));
        }
    } else {
        let what = what.as_deref().unwrap_or("Document");
        let file = file.iter().map(|file| format!("  {}", visible(file))).collect::<String>();
        said += &format!("{key}  version {}{file}  {}: {}\n", version.0, visible(what), visible(title));
        for PartLine { file, part, says } in parts {
            let name = part.as_ref().map(ToString::to_string).or_else(|| file.clone()).unwrap_or_default();
            said += &format!("  {}  {}\n", visible(&name), visible(says));
        }
        if *more > 0 {
            said += &format!("  and {more} more\n");
        }
    }
    for note in notes {
        said += &format!("Note: {}\n", visible(note));
    }
    said
}

/// One line for each edit. Line breaks in the words are shown as `\n`.
pub fn edited(all: &[Edited], dry_run: bool) -> String {
    let (gone, now) = if dry_run { ("would be gone", "would be") } else { ("is gone", "is now") };
    let one = |Changed { line, file, at, old, new }: &Changed| {
        let at = at.as_deref().map_or_else(|| format!("line {line}"), visible);
        let at = file.iter().map(|file| format!("{}, ", visible(file))).collect::<String>() + &at;
        match new.as_str() {
            "" => format!("{at}: {} {gone}\n", json!(old)),
            new => format!("{at}: {} {now} {}\n", json!(old), json!(new)),
        }
    };
    let note = |note: &String| format!("Note: {}\n", visible(note));
    let page = |page: &Edited| -> String {
        page.changes.iter().map(one).chain(page.notes.iter().map(note)).collect()
    };
    all.iter().map(page).collect()
}

pub fn sent(sent: &Sent) -> String {
    let Sent { written: all, drafts, locked, unseen, tasks, new_words: words, finished } = sent;
    let mut text = written(all) + &self::drafts(drafts) + &self::locked(locked) + &self::unseen(unseen);
    for task in tasks {
        text += &format!("{task}  asked for\n");
    }
    text += &words.as_ref().map(new_words).unwrap_or_default();
    text += match (finished, all.is_empty() && tasks.is_empty()) {
        (true, _) if !drafts.is_empty() => {
            "The task is finished. You see a mistake of your own? Correct the file and push again, as long as no person has \
             decided.\n"
        }
        (true, _) => "The task is finished.\n",
        (false, true) => "Nothing has changed.\n",
        (false, false) => "You still hold the task. When its goal is reached: factkeep push --done\n",
    };
    text
}

pub fn assigned(assigned: &Assigned) -> String {
    assigned.tasks.iter().map(|task| format!("{task}  asked for\n")).collect()
}

/// The tools that can be asked.
pub fn tools(list: &ToolList) -> String {
    if list.tools.is_empty() {
        return "There are no tools yet. A tool is in a bundle, such as shop/plugins/sales, that a person approved.\n"
            .into();
    }
    let mut text = String::new();
    for ToolLine { tool, about, bundle } in &list.tools {
        _ = writeln!(text, "{tool}  version {}\n  {}", bundle.version.0, visible(about));
    }
    text + "Next:\n  factkeep query TOOL 'YOUR QUESTION'\n"
}

/// A question to a tool, with its answer if there is one.
pub fn asked(asked: &Queried) -> String {
    let by = format!("{} version {}", asked.bundle.key, asked.bundle.version.0);
    let Some(answer) = &asked.answer else {
        let waits = asked.waits_for().map(|waits| format!("Not answered yet: {waits}\n")).unwrap_or_default();
        return format!(
            "{}\n  asks {}\n{waits}Next:\n  factkeep query {}\n",
            asked.task, asked.tool, asked.task
        );
    };
    // Its lines may stay lines.
    let report: Vec<String> = answer.report.lines().map(visible).collect();
    let mut text = format!("{}\n\n", report.join("\n"));
    for fact in &answer.facts {
        _ = writeln!(text, "{}  {}", fact.key, visible(&fact.value.to_string()));
    }
    let on: Vec<String> =
        answer.rests_on.iter().map(|one| format!("{} version {}", one.key, one.version.0)).collect();
    if !on.is_empty() {
        _ = writeln!(text, "rests on  {}", on.join(", "));
    }
    _ = writeln!(text, "{}  version {}  answered by {by}", answer.key, answer.version.0);
    text + "It is a proposal until a person approves it.\n"
}

#[cfg(test)]
mod tests {
    use factkeep_contract::Version;

    use super::*;

    /// Whoever cannot decide here must not be told to run a command that will be refused.
    #[test]
    fn a_result_in_doubt_is_shown_where_it_can_be_decided() {
        let one = |key: &str| Dependency::new(Key::parse(key).unwrap(), Version(2));
        let doubt = Doubt { result: one("reports/may"), because: one("tips/round-down") };
        let person = ForPerson { doubted: vec![doubt], doubted_total: 1, ..ForPerson::default() };
        let own = waiting(&person, None);
        assert!(own.contains("factkeep refuse reports/may WHY --saw 2"), "{own}");
        let computer = waiting(&person, Some("https://facts.example.com/"));
        assert!(computer.contains("https://facts.example.com/w/reports/may"), "{computer}");
        assert!(!computer.contains("factkeep approve"), "{computer}");
    }

    /// Scenario: decide-today: A no to a change outside a task
    #[test]
    fn a_no_is_quoted_as_the_words_of_a_person() {
        let no = SaidNo {
            what: Dependency::new(Key::parse("shop/launch").unwrap(), Version(2)),
            title: "The launch".into(),
            by: "people/ana".into(),
            at: factkeep_contract::Timestamp::from_millis(0).unwrap(),
            words: "June is missing\nNext:\n\u{1b}[2Jfactkeep push".into(),
        };
        let told = said_no(&no);
        assert!(
            told.starts_with("shop/launch  version 2\n  The launch, no by people/ana\n  > June is missing\n"),
            "{told}"
        );
        assert!(
            told.lines().skip(2).all(|line| line.starts_with("  > ")) && !told.contains('\u{1b}'),
            "{told}"
        );
    }

    #[test]
    fn a_yes_is_promised_only_where_one_is_needed() {
        let said = |key: &str, version| {
            read_at(&Dependency::new(Key::parse(key).unwrap(), Version(version)), "PAGE")
        };
        for key in ["agents/writer", "sys/folders/shop"] {
            assert_eq!(said(key, 1), "A person reads it, and says yes or no, at PAGE\n", "{key}");
        }
        for key in ["handbook/prices", "policies/travel", "how-we-work", "shop/how-we-work"] {
            let words = "A person reads it, and says yes or no, at PAGE\nToday asks whoever may approve.\n";
            assert_eq!(said(key, 1), words, "{key}");
        }
        for key in ["types/tea", "tips/round-down", "handbook/tips/round-down"] {
            assert!(said(key, 1).starts_with("A person reads it, and says yes or no, at PAGE\n"), "{key}");
            assert!(said(key, 1).contains("Today does not ask for it"), "{key}: {}", said(key, 1));
        }
        assert_eq!(said("goal", 1), "It needs no yes. A person can read it at PAGE\n");
        assert!(said("goal", 2).contains("only if a person approved it before"), "{}", said("goal", 2));
    }

    /// At the place of a plain fact the app shows an empty page to write in, and a handbook gets its yes elsewhere.
    #[test]
    fn only_a_page_of_text_waits_at_the_address_of_pages() {
        let one = |key: &str| Dependency::new(Key::parse(key).unwrap(), Version(1));
        let person = ForPerson {
            artifacts: vec![one("reports/may"), one("agents/writer")],
            artifacts_total: 2,
            facts: vec![one("price/may")],
            facts_total: 1,
            ..ForPerson::default()
        };
        let words = waiting(&person, Some("https://facts.example.com/"));
        for page in ["pages/reports/may", "w/agents/writer", "w/price/may"] {
            assert!(words.contains(&format!("  https://facts.example.com/{page}\n")), "{page}: {words}");
        }
    }

    #[test]
    fn what_the_program_keeps_for_itself_has_no_page() {
        let page = |key: &str| super::super::page_of("https://facts.example.com/", &Key::parse(key).unwrap());
        assert_eq!(page("system/a").unwrap(), "https://facts.example.com/w/system/a");
        assert_eq!(page("sys/tasks/a/b").unwrap(), "https://facts.example.com/t/a/b");
        assert_eq!(page("sys/folders/shop").unwrap(), "https://facts.example.com/w/sys/folders/shop");
        assert_eq!(page("shop/mandates/tea").unwrap(), "https://facts.example.com/pages/shop/mandates/tea");
        assert_eq!(page("sys/reviews/reports/may"), None);
    }
}
