//! The ways to begin that the page "Start" offers, each with the text that a person pastes into their agent.
//!
//! A pasted text holds no key, no code and no name of a person. The order itself is in the program: `factkeep start`.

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

/// The way of the first agent of a space. The page that makes a space shows it.
const ADMIN: Way = Way {
    name: "admin",
    title: "admin",
    about: "It brings a folder in, prepares other agents, and answers for those without a window.",
    first: "Be admin of our space on Factkeep.",
    run: "factkeep start admin",
};

/// The way of any other agent whose handbook a person approved.
const AGENT_OF_A_SPACE: Way = Way {
    name: "agent",
    title: "An agent",
    about: "It reads its handbook, and takes the work that is for it.",
    first: "Be the agent {agent} of our space on Factkeep.",
    run: "factkeep start agent {agent}",
};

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

/// What a person pastes to start an agent of the space at this address, by its name without `agents/`.
pub(crate) fn agent(address: &str, name: &str) -> String {
    if name == ADMIN.name {
        return admin(address);
    }
    AGENT_OF_A_SPACE.text().replace(AGENT, name).replace(SERVER, address)
}

/// What a person pastes to start the first agent of the space at this address.
pub(crate) fn admin(address: &str) -> String {
    ADMIN.text().replace(SERVER, address)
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
