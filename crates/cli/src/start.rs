//! What an agent is to do when a person begins. Each order is a part of this program, like its help, so nobody who can
//! write on a server can put one here.

use factkeep_app::{Error, visible};
use serde_json::json;

use crate::Said;
use crate::args::Order;
use crate::problem::Problem;
use crate::setup::steps;
use crate::team::Desktop;

const WORDS: &str = "{words}";
const SETUP: &str = "{setup}";

impl Order {
    fn name(&self) -> &'static str {
        match self {
            Self::Begin => "begin",
            Self::NewProject => "new-project",
            Self::ThisProject => "this-project",
            Self::Workflow => "workflow",
            Self::Task { .. } => "task",
            Self::Next => "next",
        }
    }

    fn text(&self) -> &'static str {
        match self {
            Self::Begin => include_str!("orders/begin.md"),
            Self::NewProject => include_str!("orders/new-project.md"),
            Self::ThisProject => include_str!("orders/this-project.md"),
            Self::Workflow => include_str!("orders/workflow.md"),
            Self::Task { .. } => include_str!("orders/task.md"),
            Self::Next => include_str!("orders/next.md"),
        }
    }
}

/// Prints an order. It changes nothing.
pub fn start(order: &Order, desktop: &Desktop) -> Result<Said, Problem> {
    let name = order.name();
    let text = match order {
        Order::Task { words } => order.text().replace(WORDS, &quoted(&words.join(" "))?),
        Order::Next => {
            let (ready, holds) = desktop.waiting()?;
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
            order.text().to_owned()
        }
        Order::Workflow => order.text().to_owned(),
        Order::Begin | Order::NewProject | Order::ThisProject => {
            order.text().replace(SETUP, steps(&desktop.here)?)
        }
    };
    let json = json!({"order": name, "text": text});
    Ok(Said::new(text, json))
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
