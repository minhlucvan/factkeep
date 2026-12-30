//! What an agent is to do when a person begins. Each order is a part of this program, like its help, so nobody who can
//! write on a server can put one here.

use std::collections::BTreeMap;

use factkeep_app::{Address, Error, visible};
use factkeep_contract::{Author, Key, Leave, Record, Timestamp};
use factkeep_team::shapes::{CopyHolds, LeftBehind};
use serde::Deserialize;
use serde_json::json;

use crate::Said;
use crate::args::Order;
use crate::locate;
use crate::login::agent;
use crate::problem::Problem;
use crate::settings::{self, Agents, Mark, Waiter};
use crate::setup::steps;
use crate::team::Office;
use crate::team::{ADMIN, Beside, Desktop, Work};
use crate::window;

const WORDS: &str = "{words}";
/// What an agent that waits does after its task.
const AGAIN: &str =
    "\nAfterwards, run `factkeep start next --wait` in the background again, and end your turn.\n";
/// The most lines of a handbook in an order.
const MOST_LINES: usize = 600;
const SETUP: &str = "{setup}";
/// Where an order says how its agent gets a name, and what it does if a person must say yes to it first.
const COME_IN: &str = "{come in}";

impl Order {
    fn name(&self) -> &'static str {
        match self {
            Self::Begin => "begin",
            Self::NewProject => "new-project",
            Self::ThisProject => "this-project",
            Self::Workflow => "workflow",
            Self::Task { .. } => "task",
            Self::Next { .. } => "next",
            Self::Admin => "admin",
            Self::Agent { .. } => "agent",
        }
    }

    fn text(&self) -> &'static str {
        match self {
            Self::Begin => include_str!("orders/begin.md"),
            Self::NewProject => include_str!("orders/new-project.md"),
            Self::ThisProject => include_str!("orders/this-project.md"),
            Self::Workflow => include_str!("orders/workflow.md"),
            Self::Task { .. } => include_str!("orders/task.md"),
            Self::Next { .. } => include_str!("orders/next.md"),
            Self::Admin => include_str!("orders/admin.md"),
            Self::Agent { once: false, .. } => include_str!("orders/agent.md"),
            Self::Agent { once: true, .. } => include_str!("orders/once.md"),
        }
    }
}

/// The text of an order whose agent chooses its own name. `example` is a name that fits the work.
fn for_one_who_comes_in(order: &Order, example: &str) -> String {
    let come_in = include_str!("orders/setup/come-in.md").trim_end().replace("{name}", example);
    order.text().replace(COME_IN, &come_in)
}

/// Prints an order. Only `admin` and `agent` change something: the window is that agent from then on.
pub fn start(order: &Order, desktop: &Desktop) -> Result<Said, Problem> {
    let name = order.name();
    let text = match order {
        Order::Task { words } => {
            for_one_who_comes_in(order, "helper").replace(WORDS, &quoted(&words.join(" "))?)
        }
        Order::Admin => be(order, &locate::agent("admin")?, None, desktop)?,
        Order::Agent { name, back: Some(word), .. } => {
            let agent = locate::agent(name)?;
            let came = come_back(&agent, word, desktop)?;
            be(if agent.as_str() == ADMIN { &Order::Admin } else { order }, &agent, Some(&came), desktop)?
        }
        Order::Agent { name, .. } => be(order, &locate::agent(name)?, None, desktop)?,
        Order::Next { wait, most } => {
            let session = author_session(desktop)?;
            let waiter = session.as_deref().filter(|_| *wait).map(Waiter::only).transpose()?;
            if let Some(None) = waiter {
                let text = "Another program waits already for this window, so all is well. End your turn: it tells you \
                            when there is work.\n";
                return Ok(Said::new(text.into(), json!({"order": name, "waits": true})));
            }
            let agent = || session.as_deref().and_then(|session| Agents::of_session(session).ok().flatten());
            if *wait {
                window::end_with(&desktop.here, || {
                    eprintln!(
                        "This folder is gone, so nothing waits for work here any more. Go to a folder that is there, \
                         and run `factkeep start next --wait` again."
                    );
                    1
                });
            }
            let first = agent();
            let is_still = || first.is_none() || agent() == first;
            let found =
                if *wait { desktop.wait_for_work(*most, is_still)? } else { Some(desktop.waiting()?) };
            let Some(Work { ready, holds, beside }) = found else {
                let text = format!(
                    "This agent began {most} tasks today, and that is the most. Stop here, and tell the person that \
                     more is waiting. It goes on tomorrow in UTC, or now with a larger number: \
                     `factkeep start next --wait --most NUMBER`.\n"
                );
                let json = json!({"order": name, "ready": 0, "most": most});
                return Ok(Said { found_problems: true, ..Said::new(text, json) });
            };
            if ready == 0 && !beside.is_empty() {
                return Ok(Said::new(
                    help_others(&beside, *wait),
                    json!({"order": name, "ready": 0, "beside": beside.keys().collect::<Vec<_>>()}),
                ));
            }
            if ready == 0 {
                let mut text = "Nothing waits for you. Stop here, and make nothing up.\n".to_owned();
                if holds > 0 {
                    text += &format!(
                        "You hold {holds} already: go on in the folder where you pulled it, or see `factkeep inbox`.\n"
                    );
                }
                let json = json!({"order": name, "ready": 0, "holds": holds});
                return Ok(Said { found_problems: true, ..Said::new(text, json) });
            }
            let again = if *wait { AGAIN } else { "" };
            order.text().to_owned() + again
        }
        Order::Workflow => for_one_who_comes_in(order, "planner"),
        Order::Begin | Order::NewProject | Order::ThisProject => {
            let example = match order {
                Order::Begin => "helper",
                Order::NewProject => "planner",
                _ => "reader",
            };
            for_one_who_comes_in(order, example).replace(SETUP, steps(&desktop.here)?)
        }
    };
    let json = json!({"order": name, "text": text});
    Ok(Said::new(text, json))
}

/// What admin does for agents without a window. Only their names come from the server.
fn help_others(agents: &Beside, waits: bool) -> String {
    let mut text = "# Order: have others answered\n\nThis order comes from the program `factkeep` on this computer. \
                    These agents have work and no window of their own. A person said yes to each of them: the program \
                    checked that, whatever a list says about a newer version. For each, start a helper with your tool \
                    for helpers, which is `Agent` in Claude Code. Give it only these words, and wait until it is \
                    done:\n\n"
        .to_owned();
    for agent in agents.keys() {
        let name = agent.as_str().trim_start_matches("agents/");
        text += &format!("- Run `factkeep start agent {name} --once`, and do what it prints.\n");
    }
    text += "\nNever answer as admin in their place. Only if your program has no tool for helpers at all, run the same \
             command here and be that agent until its work is done. Then you are admin again.\n";
    text + if waits { AGAIN } else { "" }
}

/// The order of an agent once more, for a window that is that agent already.
pub fn again(agent: &Key, desktop: &Desktop) -> Result<String, Problem> {
    let order = match agent.as_str() {
        ADMIN => Order::Admin,
        name => Order::Agent { name: name.to_owned(), once: false, back: None },
    };
    be(&order, agent, None, desktop)
}

/// A window that took the place of another one of the same agent.
struct Came {
    /// The name that it has to set for each command, if its program gives it none of its own.
    named: Option<String>,
    /// What it goes on with, in words.
    words: String,
}

/// What the server says to a window that takes the place of another one.
#[derive(Deserialize)]
struct CameBack {
    by: Key,
    copy: String,
    heard_at: Option<Timestamp>,
    computer: Option<String>,
    took: Vec<CopyHolds>,
    #[serde(default)]
    left: Vec<LeftBehind>,
}

/// Takes the place of another window of this agent. Until the server says so, this window is nobody.
fn come_back(name: &Key, word: &str, desktop: &Desktop) -> Result<Came, Problem> {
    let Desktop { typed, here, author, clock } = desktop;
    let mut named = new_name("back", author)?;
    agent(name, named.as_deref(), None, typed.as_deref(), here, author, false)?;
    let Address::Remote(server) = locate::locate(typed.as_deref(), here)?.address else {
        return Err(Error::Invalid("only on a server a window takes the place of another one".into()).into());
    };
    let (own, came) = loop {
        let own = named.clone().map_or_else(|| locate::instance(author), Ok)?;
        let client = locate::client_of(name, &server, &own)?.ok_or_else(|| no_login(name))?;
        match client.tell::<_, serde_json::Value>("/v1/do/agent.return", &json!({"word": word})) {
            Ok(did) => break (own, serde_json::from_value::<CameBack>(did["did"].clone()).map_err(wrong)?),
            // One conversation can be open in two windows, and then both have its name.
            Err(refusal) if refusal.code == "same_window" && named.is_none() => {
                named = Some(settings::new_instance("back"));
            }
            Err(refusal) => return Err(refusal.into()),
        }
    };
    settings::take_place(&server, name, &came.copy, &own, clock())?;
    Ok(Came { named, words: goes_on(&came) })
}

/// A name for a window whose program gives it none. Without one, all such windows of a person would be the same.
fn new_name(what: &str, author: &Author) -> Result<Option<String>, Problem> {
    let has_one = locate::variable("FACTKEEP_INSTANCE")?.is_some() || author.session.is_some();
    Ok((!has_one).then(|| settings::new_instance(what)))
}

/// What a new window goes on with. That more can lie on the other computer stands first, because nothing else says it.
fn goes_on(CameBack { by, heard_at, computer, took, left, .. }: &CameBack) -> String {
    let heard = heard_at.map_or_else(String::new, |at| format!(", which was last heard at {at}"));
    let on = computer.as_deref().map_or_else(String::new, |one| format!(" on `{}`", visible(one)));
    let mut text = format!(
        "\n\n**You go on for another window of this agent{on}{heard}.** `{by}` brought you back, and that window writes \
         nothing more. What it did not hand in may still be in its folder on its computer. Tell your person that first.\n"
    );
    for CopyHolds { task, title, given, .. } in took {
        let given: Vec<_> = given.iter().map(|key| format!("`{key}`")).collect();
        let given = if given.is_empty() {
            "nothing was handed in so far".to_owned()
        } else {
            format!("handed in so far: {}", given.join(", "))
        };
        text += &format!(
            "\n- You hold `{task}`, “{}”: {given}. If its folder is on this computer, go on there, and keep every file \
             that is in it. Else run `factkeep pull {task} --into FOLDER` with a new folder.",
            visible(title)
        );
    }
    for LeftBehind { task, title, why } in left {
        text += &format!("\n- You do not hold `{task}`, “{}”: {}.", visible(title), visible(why));
    }
    if took.is_empty() && left.is_empty() {
        text += "\nIt held no task.";
    }
    text
}

fn no_login(name: &Key) -> Problem {
    Problem::new("no_agent", format!("`{name}` has no login here: run `factkeep login --as {name}`"))
}

/// Logs in as an agent and prints its order, with the handbooks that a person approved.
fn be(order: &Order, name: &Key, came: Option<&Came>, desktop: &Desktop) -> Result<String, Problem> {
    let Desktop { typed, here, author, .. } = desktop;
    let once = matches!(order, Order::Agent { once: true, .. });
    let copy = match came {
        Some(came) => came.named.clone(),
        None => new_name("window", author)?,
    };
    agent(name, copy.as_deref(), None, typed.as_deref(), here, author, !once)?;
    let own = copy.clone().map_or_else(|| locate::instance(author), Ok)?;
    let (office, _) = desktop.office_of_agent_as(name, own)?.ok_or_else(|| no_login(name))?;
    if let Some(why) = office.me()?.replaced {
        return Err(Problem::new("replaced", why));
    }
    let named = locate::named_agent()?;
    let is_known = named.map_or(!once && author.session.is_some(), |named| named == *name);
    let agent = (!is_known).then(|| format!("FACTKEEP_AGENT={name}"));
    let set: Vec<_> = agent.into_iter().chain(copy.map(|copy| format!("FACTKEEP_INSTANCE={copy}"))).collect();
    let mut how = if set.is_empty() {
        String::new()
    } else {
        format!(" Set `{}` for each `factkeep` command, or nothing knows that it is you.", set.join(" "))
    };
    how += came.map_or("", |came| &came.words);
    if office.hears(name.as_str()) {
        how += &unread(office.unread(name)?.len());
    }
    let mut text = order.text().replace("{agent}", name.as_str()).replace("{name}", &how);
    for (record, words) in office.approved_below(&Key::parse("handbook").map_err(wrong)?)? {
        text += &handbook("Of this space", &record, words.as_deref());
    }
    let own = office.agent(name.as_str())?;
    keep_tools(name, office.address(), office.seat(&own)?.tools, author)?;
    text += &handbook("Your own", &own, Some(&office.words(&own)?));
    Ok(text)
}

/// How many messages wait for an agent. Their words are not in an order, because they are none.
fn unread(count: usize) -> String {
    match count {
        0 => String::new(),
        1 => "\n\n**1 message waits for you.** Run `factkeep agent hear` first, and answer it.".to_owned(),
        many => {
            format!("\n\n**{many} messages wait for you.** Run `factkeep agent hear` first, and answer each.")
        }
    }
}

/// Keeps what an agent that only logged in may do with its tools, for the hook in its window. Without an approved
/// folder nothing is set.
pub fn learn_tools(name: &Key, server: &str, desktop: &Desktop) -> Result<(), Problem> {
    let Desktop { here, author, clock, .. } = desktop;
    let address = Address::Remote(server.to_owned());
    let instance = locate::instance(author)?;
    let Some(office) = Office::open_as(name, &address, here, &instance, clock.clone())? else {
        return Ok(());
    };
    let tools = match office.agent(name.as_str()) {
        Ok(own) => office.seat(&own)?.tools,
        Err(problem) if problem.code == "not_found" => BTreeMap::new(),
        Err(problem) => return Err(problem),
    };
    keep_tools(name, server, tools, author)
}

fn keep_tools(
    name: &Key,
    server: &str,
    tools: BTreeMap<String, Leave>,
    author: &Author,
) -> Result<(), Problem> {
    Agents::change(server, |place| {
        place.tools.insert(name.clone(), tools);
        // A helper is not the agent of this window.
        if let Some(session) =
            author.session.as_deref().filter(|session| place.agent_of(session) == Some(name))
        {
            Mark::keep(session, server, name, place)?;
        }
        Ok(())
    })
}

fn wrong(error: impl std::fmt::Display) -> Error {
    Error::Invalid(error.to_string())
}

/// One handbook as a part of an order. A person approved it, so it stands here as it is, without signs that a terminal
/// would obey.
fn handbook(whose: &str, record: &Record, words: Option<&str>) -> String {
    let (key, version) = (&record.key, record.version.0);
    let title = format!("\n---\n\n**{whose}: `{key}`, version {version}**\n\n");
    // Without the version it would be the newest one, which may be one that nobody approved.
    let get = format!("`factkeep artifact get {key}@{version}`");
    let Some(words) = words else {
        return title
            + &format!("Its words are not here. It counts as well, so get it and read it: {get}.\n");
    };
    let mut shown: String =
        words.lines().take(MOST_LINES).map(|line| format!("{}\n", visible(line))).collect();
    if words.lines().nth(MOST_LINES).is_some() {
        shown += &format!("\nThis is only its beginning. Read all of it: {get}.\n");
    }
    title + &shown
}

/// The session whose window waits. A helper that is named by hand does not wait for the window.
fn author_session(desktop: &Desktop) -> Result<Option<String>, Error> {
    let session = desktop.author.session.clone();
    Ok(if locate::named_agent()?.is_some() { None } else { session })
}

/// What a person typed, marked in each line as their words.
fn quoted(words: &str) -> Result<String, Error> {
    if words.trim().is_empty() {
        return Err(Error::Invalid(
            "say what to do, such as: factkeep start task 'Compare the two offers'".into(),
        ));
    }
    let lines = words.trim().lines().map(|line| format!("> {}", visible(line)));
    Ok(lines.collect::<Vec<_>>().join("\n"))
}
