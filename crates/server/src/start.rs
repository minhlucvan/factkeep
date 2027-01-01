//! The ways to begin that the page "Start" offers, each with the text that a person pastes into their agent.
//!
//! A pasted text holds no key, no code and no name of a person. The order itself is in the program: `factkeep start`.

use factkeep_contract::Key;
use schemars::JsonSchema;
use serde::Serialize;

/// Stands in a text for the address of this server. Only the browser knows it for sure.
const SERVER: &str = "{server}";
/// Stands for the name of the agent that a person chooses on the page.
const AGENT: &str = "{agent}";
/// Stands for what a person wants done.
const WORDS: &str = "{task}";

struct Way {
    /// The order in `factkeep start`.
    name: &'static str,
    title: &'static str,
    about: &'static str,
    /// What the text begins with.
    first: &'static str,
    run: &'static str,
}

const WAYS: [Way; 6] = [
    Way {
        name: "begin",
        title: "Whatever this folder needs",
        about: "Your agent finds out by itself. This fits nearly always.",
        first: "Use Factkeep for this project. Do everything yourself, and ask me only what you cannot find out.",
        run: "factkeep start",
    },
    Way {
        name: "new-project",
        title: "A new project",
        about: "It asks what you want to reach, and writes down the goal, the rules and the first tasks.",
        first: "Set up this folder as a new project on Factkeep.",
        run: "factkeep start new-project",
    },
    Way {
        name: "this-project",
        title: "A project that exists",
        about: "It reads the folder and writes down what is true there, each with its source.",
        first: "Bring what is known about this project to Factkeep.",
        run: "factkeep start this-project",
    },
    Way {
        name: "workflow",
        title: "Work that comes again",
        about: "It asks what you do again and again, makes steps of it, and tries them once with invented data.",
        first: "Set up work that comes again on Factkeep.",
        run: "factkeep start workflow",
    },
    Way {
        name: "task",
        title: "One task",
        about: "It does what you write here, and hands in the result.",
        first: "Do one task on Factkeep.",
        run: "factkeep start task \"{task}\"",
    },
    Way {
        name: "next",
        title: "The next task that waits",
        about: "It does the task that has waited longest.",
        first: "Do the next task that waits on Factkeep.",
        run: "factkeep start next",
    },
];

impl Way {
    /// As short as it can be, because a person shall read it before they paste it.
    fn text(&self) -> String {
        let Self { first, run, .. } = self;
        let login =
            if self.name == "next" { format!("`factkeep login --as {AGENT}`, then ") } else { String::new() };
        format!(
            "{first}\n\
             1. Run `factkeep login {SERVER}` in the background. If it shows a code, write me the code and the page, \
             and end your turn: I must read them first. Go on by yourself when the command ends.\n\
             2. Run {login}`{run}`, and do what it prints.\n\
             If `factkeep` is not installed, show me {SERVER}/llms.txt."
        )
    }
}

/// The first agent of a space. It brings a folder in, prepares other agents, and answers for those without a window.
const ADMIN: &str = "admin";

/// What a person pastes to start an agent of a space, by its name without `agents/`. It is one short paragraph, because a
/// person shall read it first. Without `factkeep` on the computer, the page that it names helps.
pub(crate) fn agent(address: &str, space: &str, name: &str) -> String {
    let run =
        if name == ADMIN { "factkeep start admin".into() } else { format!("factkeep start agent {name}") };
    joins(address, space, name, &run)
}

/// The same for a window that takes the place of another one of this agent. The word in it is no key: it works once, for a
/// few minutes, and only with the login of the agent.
pub(crate) fn back(address: &str, space: &str, name: &str, word: &str) -> String {
    joins(address, space, name, &format!("factkeep start agent {name} --back {word}"))
}

fn joins(address: &str, space: &str, name: &str, run: &str) -> String {
    format!(
        "Join the space “{space}” as {name}. How to do it: {address}/llms.txt. Run `factkeep login {address}` in the \
         background. If it shows a code, write me the code and the page, and end your turn. When the command ends, \
         run `{run}`, and do what it prints."
    )
}

/// One piece of work that waits for an agent, as the prompt names it.
pub(crate) struct Waiting {
    /// What people call it.
    pub(crate) title: String,
    /// Its key, such as `sys/tasks/setup`.
    pub(crate) key: Key,
    /// What its own page says, for the task of a new space.
    pub(crate) text: Option<String>,
    /// The titles and file names of the pages that it works from.
    pub(crate) inputs: Vec<String>,
}

/// What a person pastes into a window program to join a space as an agent and take the work that waits. It holds
/// no key, no code and no name of a person.
pub(crate) fn prompt(address: &str, space: &str, name: &str, waiting: &[Waiting]) -> String {
    let agent = format!("agents/{name}");
    let run = if name == ADMIN {
        "factkeep start admin".to_owned()
    } else {
        format!("factkeep start agent {name}")
    };
    let mut text = format!(
        "Join the space “{space}” as {agent}. The space is at {address}.\n\
         \n\
         Read your handbook first: it is the approved folder {agent}, at {address}/w/{agent}. A copy comes with \
         `factkeep agent pull {agent} --into .factkeep-agent`. Follow it before you take any work.\n\
         \n\
         To join:\n\
         1. Run `factkeep login {address} --as {agent}`. If it shows a code, write the code and the page it names \
         to the person, and end your turn: the person must let this computer in first. Go on by yourself when the \
         command ends.\n\
         2. Run `{run}`, and do what it prints.\n"
    );
    if waiting.is_empty() {
        text += "\nNo task waits for you yet. After you join, run `factkeep start next --wait` in the background, \
                 and end your turn.\n";
        return text;
    }
    let is_setup = |one: &Waiting| one.title == "Set up this space";
    if let Some(setup) = waiting.iter().find(|one| is_setup(one)) {
        text += &format!(
            "\nThe task “Set up this space” ({}) waits for you. Read it in the space first, then do it first and \
             hand it in.\n",
            setup.key
        );
        if let Some(words) = &setup.text {
            text += &format!("\nWhat its page says:\n\n{words}\n");
        }
        if !setup.inputs.is_empty() {
            text += "\nIt works from:\n";
            for input in &setup.inputs {
                text += &format!("- {input}\n");
            }
        }
    }
    let others: Vec<_> = waiting.iter().filter(|one| !is_setup(one)).collect();
    if !others.is_empty() {
        text += "\nAlso waiting for you:\n";
        for one in others {
            text += &format!("- “{}” ({})\n", one.title, one.key);
        }
    }
    text += "`factkeep inbox` lists what waits, and `factkeep start next` takes the next task.\n";
    text
}

/// What the page asks for.
pub(crate) fn ways() -> Ways {
    let ways = WAYS.iter();
    let ways =
        ways.map(|way| WayShown { name: way.name, title: way.title, about: way.about, text: way.text() });
    Ways { ways: ways.collect() }
}

/// The ways in which an agent can begin.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Ways {
    ways: Vec<WayShown>,
}

/// One way to begin.
#[derive(JsonSchema, Serialize)]
pub(crate) struct WayShown {
    /// What programs call it.
    name: &'static str,
    /// What people call it.
    title: &'static str,
    /// For whom it is.
    about: &'static str,
    /// What a person gives to the agent.
    text: String,
}

/// The same for a program that opens the page.
pub(crate) fn text() -> String {
    let ways = WAYS.iter().map(|Way { title, about, run, .. }| {
        format!("\n## {title}\n\n{about}\n\nRun `{}` and do what it prints.\n", run.replace(WORDS, "..."))
    });
    format!(
        "# Start\n\nHere a person lets a computer in: `factkeep login ADDRESS` shows a code there, and the person \
         types it on this page in a browser. Then an agent begins in one of these ways.\n{}",
        ways.collect::<String>()
    )
}
