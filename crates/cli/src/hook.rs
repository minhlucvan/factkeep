//! What the plugin for Claude Code calls. It holds no rule of its own: whatever it does, an agent can also do with the
//! other commands. In a window that is no agent it says nothing, also if something fails.

use std::collections::BTreeMap;
use std::io::Read;
use std::time::{Duration, Instant};

use factkeep_app::{Address, Error, visible};
use factkeep_contract::{Author, Clock, Key, Leave, Message};
use serde::Deserialize;
use serde_json::json;

use crate::Said;
use crate::args::HookEvent;
use crate::locate;
use crate::problem::Problem;
use crate::settings::{self, Agents, Mark, Waiter};
use crate::start;
use crate::team::{ADMIN, Desktop};
use crate::window;

/// So many characters may a hook say. Claude Code puts more than 10,000 into a file, and shows only its beginning.
const MOST_SAID: usize = 9_000;
/// How many tasks a hook brings to one agent on one day.
const MOST: u32 = 50;

/// So long may the other hook need after `/clear`.
const A_START: Duration = Duration::from_secs(5);

/// What Claude Code tells a hook, as far as it matters here.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Told {
    session_id: String,
    /// Why a session begins.
    source: String,
    /// Why it ends.
    reason: String,
    tool_name: String,
}

pub fn hook(event: HookEvent, desktop: Desktop) -> Said {
    let mut told = String::new();
    // Whatever is wrong here, the person did not ask for it, and it must not be in their way.
    let read = std::io::stdin().lock().take(16 * 1024 * 1024).read_to_string(&mut told).is_ok();
    let told: Told = serde_json::from_str(&told).ok().filter(|_| read).unwrap_or_default();
    let said = match event {
        HookEvent::SessionStart => begins(&told, desktop),
        HookEvent::Stop => waits(&told, desktop),
        HookEvent::PreToolUse => may_use(&told, &desktop),
        HookEvent::SessionEnd => ends(&told, &desktop.clock),
    };
    Said::new(said.ok().flatten().unwrap_or_default(), serde_json::Value::Null)
}

type Says = Result<Option<String>, Problem>;

fn as_hook(event: &str, mut says: serde_json::Value) -> Says {
    says["hookEventName"] = event.into();
    Ok(Some(json!({"hookSpecificOutput": says}).to_string()))
}

/// Gives an agent its handbook, at each start and after its conversation was shortened.
fn begins(told: &Told, desktop: Desktop) -> Says {
    let session = &told.session_id;
    // `/clear` gives the window a new session, and it stays the same agent.
    if told.source == "clear"
        && let Some((address, agent, instance)) = settings::take_cleared(&desktop.clock)?
    {
        // This comes first: if the settings are damaged, the window is still an agent.
        Mark { address: address.clone(), agent: agent.clone(), no: Vec::new(), instance: Some(instance) }
            .save(session)?;
        Agents::change(&address, |place| {
            Mark::keep(session, &address, &agent, place)?;
            place.remember(session, agent);
            Ok(())
        })?;
    }
    let Some((address, agent)) = Agents::of_session(session)? else { return Ok(None) };
    let desktop = Desktop {
        typed: Some(address),
        author: Author { session: Some(session.clone()), ..Author::default() },
        ..desktop
    };
    let short = agent.as_str().trim_start_matches("agents/");
    let order = start::again(&agent, &desktop).ok().filter(|order| order.encode_utf16().count() <= MOST_SAID);
    let order = order.unwrap_or_else(|| {
        format!(
            "You are `{agent}` on Factkeep in this window. Run `factkeep start agent {short}` now, and do what it \
             prints. If it fails, tell the person."
        )
    });
    let text = format!(
        "{order}\n\n---\n\nThis conversation began again or was shortened, so here is your order once more. Run \
         `factkeep inbox` first. If you hold a task, go on with it in its folder.\n"
    );
    as_hook("SessionStart", json!({"additionalContext": text}))
}

/// Waits beside an idle window, and wakes it when there is new work. Its words are only ours.
fn waits(told: &Told, desktop: Desktop) -> Says {
    let session = &told.session_id;
    let mut found = Agents::of_session(session)?;
    let start = Instant::now();
    // After `/clear`, the hook that says who this window is runs at the same time.
    while found.is_none() && told.source == "clear" && start.elapsed() < A_START {
        std::thread::sleep(Duration::from_millis(100));
        found = Agents::of_session(session)?;
    }
    let Some((address, agent)) = found else { return Ok(None) };
    let Some(mut waiter) = Waiter::only(session)? else { return Ok(None) };
    window::end_with(&desktop.here, || 0);
    let desktop = Desktop {
        typed: Some(address.clone()),
        author: Author { session: Some(session.clone()), ..Author::default() },
        ..desktop
    };
    let is_still =
        || matches!(Agents::of_session(session), Ok(Some(now)) if now == (address.clone(), agent.clone()));
    let told = waiter.told();
    let Some(all) = desktop.wait_for_news(MOST, &told, is_still)? else { return Ok(None) };
    waiter.tell(&all)?;
    let new = all.iter().filter(|one| !told.contains(one));
    let (messages, tasks): (Vec<_>, Vec<_>) = new.partition(|one| one.starts_with(Message::SCOPE));
    if !messages.is_empty() {
        eprintln!("Somebody wrote to `{agent}` on Factkeep. Run `factkeep agent hear`, and answer.");
    }
    if !tasks.is_empty() {
        eprintln!(
            "There is work for `{agent}` on Factkeep. Run `factkeep start next`, and do what it prints."
        );
    }
    // Only this code wakes the window. Nothing is open that would have to be closed.
    std::process::exit(2);
}

type Tools = BTreeMap<String, Leave>;

/// What a window that is an agent knows about itself.
struct Held {
    /// Who it is, if that can be read.
    agent: Option<Key>,
    /// What its approved folder says about tools, or why that cannot be read.
    tools: Result<Tools, String>,
    /// What the window itself remembers as "no".
    no: Vec<String>,
}

/// The tools of an agent on this server, or what is wrong with the settings.
fn tools_of(agent: &Key, server: &str) -> Result<Tools, String> {
    let mut place = Agents::at(server).map_err(|error| error.to_string())?;
    place.tools.remove(agent).ok_or_else(|| "your settings do not have it, or are gone".to_owned())
}

/// `None` if this window is no agent, as far as this computer knows.
fn held(session: &str, desktop: &Desktop) -> Option<Held> {
    // A mark that cannot be read still says that the window is an agent.
    let mark = Mark::of(session).transpose();
    let no_of = |agent: &Key| match &mark {
        Some(Ok(mark)) if mark.agent == *agent => mark.no.clone(),
        _ => Vec::new(),
    };
    let known = Agents::of_session(session);
    if let Ok(Some((address, agent))) = known {
        return Some(Held { tools: tools_of(&agent, &address), no: no_of(&agent), agent: Some(agent) });
    }
    let lost = || match &known {
        Err(error) => error.to_string(),
        Ok(_) => "your settings do not have this window, or are gone".to_owned(),
    };
    match mark {
        Some(Ok(Mark { agent, no, .. })) => return Some(Held { agent: Some(agent), tools: Err(lost()), no }),
        Some(Err(error)) => {
            return Some(Held { agent: None, tools: Err(error.to_string()), no: Vec::new() });
        }
        None => {}
    }
    // Whoever cannot log in by themselves names the agent for the whole window.
    let agent = locate::named_agent().transpose()?;
    let tools = match locate::locate(desktop.typed.as_deref(), &desktop.here).map(|found| found.address) {
        Ok(Address::Remote(server)) => match &agent {
            Ok(agent) => tools_of(agent, &server),
            Err(error) => Err(error.to_string()),
        },
        // On a store of one's own nobody approves tools, and no agent can be started there.
        Ok(_) => return None,
        Err(problem) => Err(problem.message),
    };
    Some(Held { agent: agent.ok(), tools, no: Vec::new() })
}

/// Holds an agent to what its approved folder says about a tool. If that cannot be known, a "no" that the window
/// remembers still holds, and a person is asked about everything else. It never says that something is allowed.
fn may_use(told: &Told, desktop: &Desktop) -> Says {
    let Some(Held { agent, tools, no }) = held(&told.session_id, desktop) else { return Ok(None) };
    let who = agent.as_ref().map_or_else(|| "this agent".to_owned(), |agent| format!("`{agent}`"));
    let used = told.tool_name.to_lowercase();
    let is_this = |name: &str| {
        let name = name.to_lowercase();
        used == name || used.split("__").any(|part| part == name)
    };
    let (says, why) = match tools {
        Ok(tools) => {
            let mut found: Vec<_> = tools.iter().filter(|(name, _)| is_this(name)).collect();
            found.sort_by_key(|(_, leave)| match leave {
                Leave::No => 0,
                Leave::Asks => 1,
                Leave::Alone => 2,
            });
            let (says, why) = match found.first() {
                Some((name, Leave::No)) => ("deny", format!("sets the tool `{}` to no", visible(name))),
                Some((name, Leave::Asks)) => {
                    ("ask", format!("says to ask before the tool `{}` is used", visible(name)))
                }
                _ => return Ok(None),
            };
            (says, format!("The approved handbook of {who} {why}"))
        }
        Err(lost) => {
            let start = match agent.as_ref().map(Key::as_str) {
                Some(ADMIN) => "admin".to_owned(),
                Some(name) => format!("agent {}", name.trim_start_matches("agents/")),
                None => "agent NAME".to_owned(),
            };
            let (says, rule) = match no.iter().find(|name| is_this(name)) {
                Some(name) => {
                    ("deny", format!("The tool `{}` was set to no at its last start", visible(name)))
                }
                None => ("ask", "So a person decides about this tool".to_owned()),
            };
            let why = format!(
                "What {who} may do cannot be read on this computer: {}. {rule}. To mend it, a person puts right \
                 what is named here, and then this window runs `factkeep start {start}` again",
                visible(&lost)
            );
            (says, why)
        }
    };
    as_hook("PreToolUse", json!({"permissionDecision": says, "permissionDecisionReason": why}))
}

/// Remembers who this window is, if it only begins a new conversation.
fn ends(told: &Told, clock: &Clock) -> Says {
    let session = &told.session_id;
    let known = || Agents::of_session(session).ok().flatten();
    let marked = || Mark::of(session).ok().flatten().map(|mark| (mark.address, mark.agent));
    if told.reason == "clear"
        && let Some((address, agent)) = known().or_else(marked)
    {
        settings::keep_cleared(&address, &agent, locate::window_of(session), clock)?;
        Mark::remove(session);
        // What waits for the old conversation ends with this.
        Agents::change(&address, |place| {
            place.forget(session);
            Ok(())
        })?;
    }
    Waiter::remove(session);
    Ok(None)
}

const FILES: [(&str, &str); 4] = [
    (".claude-plugin/marketplace.json", include_str!("plugin/marketplace.json")),
    ("agents/.claude-plugin/plugin.json", include_str!("plugin/plugin.json")),
    ("agents/hooks/hooks.json", include_str!("plugin/hooks.json")),
    ("agents/README.md", include_str!("plugin/README.md")),
];

/// Lays the plugin out in the person's own folder, and says how Claude Code takes it from there.
pub fn lay_out(dry_run: bool) -> Result<Said, Problem> {
    let folder = settings::folder()?.join("claude-code");
    let program =
        std::env::current_exe().ok().and_then(|path| path.to_str().map(str::to_owned)).ok_or_else(|| {
            Error::Invalid("the path of this program cannot be written as text: move it".into())
        })?;
    let place = folder
        .to_str()
        .ok_or_else(|| Error::Invalid("the path of your settings cannot be written as text".into()))?;
    if !dry_run {
        for (path, text) in FILES {
            // The path of this program goes in as JSON, with its quotes.
            let text = text.replace("\"FACTKEEP\"", &json!(program).to_string());
            settings::write_private(&folder.join(path), text.as_bytes()).map_err(|error| {
                Problem::new("storage", format!("{path} cannot be written in {place}: {error}"))
            })?;
        }
    }
    let commands = [
        format!("claude plugin marketplace add '{place}' --scope local"),
        "claude plugin install factkeep-agents@factkeep-here --scope local".to_owned(),
    ];
    let done = if dry_run { "would write" } else { "wrote" };
    let text = format!(
        "{done} the plugin into {}\nClaude Code does not use it yet. Run these two in your project. They hold for \
         you and this project alone:\n  {}\n  {}\nThen type /reload-plugins in a window that is open, or open a \
         new one.\nTo take it back: claude plugin uninstall factkeep-agents@factkeep-here --scope local\n",
        visible(place),
        visible(&commands[0]),
        commands[1],
    );
    Ok(Said::new(text, json!({"folder": place, "commands": commands, "dry_run": dry_run})))
}
