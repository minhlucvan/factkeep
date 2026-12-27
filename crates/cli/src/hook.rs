//! What the plugin for Claude Code calls. It holds no rule of its own: whatever it does, an agent can also do with the
//! other commands. In a window that is no agent it says nothing, also if something fails.

use std::io::Read;
use std::time::{Duration, Instant};

use factkeep_app::{Error, visible};
use factkeep_contract::{Author, Clock, Leave};
use serde::Deserialize;
use serde_json::json;

use crate::Said;
use crate::args::HookEvent;
use crate::problem::Problem;
use crate::settings::{self, Agents, Waiter};
use crate::start;
use crate::team::Desktop;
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
        HookEvent::PreToolUse => may_use(&told),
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
        && let Some((address, agent)) = settings::take_cleared(&desktop.clock)?
    {
        Agents::change(&address, |place| {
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
    let Some(new) = desktop.wait_for_news(MOST, &waiter.told(), is_still)? else { return Ok(None) };
    waiter.tell(&new)?;
    eprintln!("There is work for `{agent}` on Factkeep. Run `factkeep start next`, and do what it prints.");
    // Only this code wakes the window. Nothing is open that would have to be closed.
    std::process::exit(2);
}

/// Holds an agent to what its approved folder says about a tool.
fn may_use(told: &Told) -> Says {
    let Some((address, agent)) = Agents::of_session(&told.session_id)? else { return Ok(None) };
    let place = Agents::at(&address)?;
    let Some(tools) = place.tools.get(&agent) else { return Ok(None) };
    let used = told.tool_name.to_lowercase();
    let is_this = |name: &str| used == name || used.split("__").any(|part| part == name);
    let mut found: Vec<_> = tools.iter().filter(|(name, _)| is_this(&name.to_lowercase())).collect();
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
    let why = format!("The approved handbook of `{agent}` {why}");
    as_hook("PreToolUse", json!({"permissionDecision": says, "permissionDecisionReason": why}))
}

/// Remembers who this window is, if it only begins a new conversation.
fn ends(told: &Told, clock: &Clock) -> Says {
    let session = &told.session_id;
    if told.reason == "clear"
        && let Some((address, agent)) = Agents::of_session(session)?
    {
        settings::keep_cleared(&address, &agent, clock)?;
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
