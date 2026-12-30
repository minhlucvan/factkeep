//! What the shell hears from the server: what waits for a yes while the window is closed, and who is at work.

use std::collections::BTreeSet;
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

use crate::line::Line;
use crate::{Done, Shell, mac, window};

/// So many notices come one by one. More become one.
const MOST: usize = 3;
const WAIT: u64 = 30;
const REST: Duration = Duration::from_secs(3);

/// One thing that waits for a yes: its space, its key, its version, and who asks.
type Waits = (String, String, u64, Option<String>);

pub fn listen(app: &AppHandle) {
    let shell = app.state::<Shell>();
    let mut known: Option<BTreeSet<Waits>> = None;
    let mut mark: Option<String> = None;
    loop {
        let round = round(&shell, &mut mark);
        let Ok(now) = round else {
            // Not yet a space, or the server begins again.
            mark = None;
            thread::sleep(REST);
            continue;
        };
        let Some(now) = now else { continue };
        if let Some(known) = &known
            && !window::is_open(app)
        {
            tell(&now.difference(known).cloned().collect::<Vec<_>>());
        }
        known = Some(now);
    }
}

/// Waits for news, and gives all that waits if something changed.
fn round(shell: &Shell, mark: &mut Option<String>) -> Done<Option<BTreeSet<Waits>>> {
    let port = shell.port().ok_or("there is no server")?;
    let ask = |start: &str, body: &str, wait| shell.line.ask(port, start, body, wait, || shell.code());
    let is_first = mark.is_none();
    let body = match &mark {
        Some(mark) => json!({"from": mark, "wait": WAIT}),
        None => json!({}),
    };
    let told = ask("POST /v1/ask/news", &body.to_string(), WAIT)?;
    *mark = told["mark"].as_str().map(str::to_owned);
    if !is_first && told["events"].as_array().is_none_or(Vec::is_empty) {
        return Ok(None);
    }
    let mut waits = BTreeSet::new();
    let spaces = ask("GET /v1/spaces", "", 0)?;
    for space in spaces["spaces"].as_array().into_iter().flatten() {
        let Some(address) = space["address"].as_str() else { continue };
        if ["approve", "manage"].contains(&space["role"].as_str().unwrap_or_default()) {
            waits.extend(waiting(address, &ask(&format!("GET /s/{address}/v1/today"), "", 0)?));
        }
    }
    Ok(Some(waits))
}

fn waiting(space: &str, today: &Value) -> Vec<Waits> {
    let few = ["yes", "stopped"].into_iter().filter_map(|list| today[list]["list"].as_array()).flatten();
    few.filter_map(|one| {
        let by = one["by"].as_str().map(str::to_owned);
        Some((space.to_owned(), one["key"].as_str()?.to_owned(), one["version"].as_u64()?, by))
    })
    .collect()
}

/// The words of the notices. They name who asks, and never a page or its text.
fn words(new: &[Waits]) -> Vec<(String, String)> {
    if new.len() > MOST {
        return vec![("many".into(), format!("{} things wait for your yes", new.len()))];
    }
    new.iter()
        .map(|(space, key, _, by)| {
            let says = match by.as_deref().and_then(name) {
                Some(who) => format!("{who} asks for your yes"),
                None => "Something waits for your yes".into(),
            };
            (format!("{space}/{key}"), says)
        })
        .collect()
}

fn name(who: &str) -> Option<&str> {
    who.rsplit('/').next().filter(|name| !name.is_empty())
}

fn tell(new: &[Waits]) {
    for (name, says) in words(new) {
        mac::notice(&name, &says, "Open Factkeep to look at it");
    }
}

/// Says which agents hold a task, or nothing if none does.
pub fn at_work(line: &Line, port: u16, code: impl Fn() -> Done<String>) -> Option<String> {
    let ask = |start: &str| line.ask(port, start, "", 0, &code);
    // The login may be from before the newest space.
    line.forget();
    let spaces = ask("GET /v1/spaces").ok()?;
    let mut who = BTreeSet::new();
    for space in spaces["spaces"].as_array()? {
        let Some(address) = space["address"].as_str() else { continue };
        let Ok(tasks) = ask(&format!("GET /s/{address}/v1/tasks?stage=claimed")) else { continue };
        for task in tasks["lines"].as_array().into_iter().flatten() {
            who.extend(task["state"]["claimed"]["by"].as_str().and_then(name).map(str::to_owned));
        }
    }
    holds(&who.into_iter().collect::<Vec<_>>())
}

fn holds(who: &[String]) -> Option<String> {
    match who {
        [] => None,
        [one] => Some(format!("{one} is at work")),
        [first @ .., last] => Some(format!("{} and {last} are at work", first.join(", "))),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{holds, waiting, words};

    #[test]
    fn a_notice_names_who_asks_and_never_the_page() {
        let one = |key: &str, by: Option<&str>| json!({"key": key, "version": 2, "title": "Secret price", "by": by});
        let today = json!({"yes": {"list": [one("shop/peas", Some("agents/reporter")), one("shop/beans", None)]}, "own": {"list": [one("mine", None)]}});
        let waits = waiting("a1", &today);
        let said: Vec<String> = words(&waits).into_iter().map(|(_, says)| says).collect();
        assert_eq!(said, ["reporter asks for your yes", "Something waits for your yes"]);
        let many: Vec<_> = (0..5).map(|n| ("a1".into(), format!("k{n}"), 1, None)).collect();
        assert_eq!(words(&many), [("many".to_owned(), "5 things wait for your yes".to_owned())]);
    }

    #[test]
    fn all_who_are_at_work_are_named() {
        let who = |names: &[&str]| holds(&names.iter().map(|name| (*name).to_owned()).collect::<Vec<_>>());
        assert_eq!(who(&[]), None);
        assert_eq!(who(&["reporter"]).unwrap(), "reporter is at work");
        assert_eq!(who(&["a", "b", "c"]).unwrap(), "a, b and c are at work");
    }
}
