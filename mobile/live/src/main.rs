//! `factkeep-live` — a headless driver for the live transport slice.
//!
//! It talks to a real Factkeep server with a key from a file (never an argument),
//! and prints state or a JSON smoke report. Exit codes: 0 ok, 1 failed, 2 usage,
//! 3 nothing waits (the lab seeds something that waits first).

use std::process::ExitCode;

use factkeep_mobile_core::app::Event;
use factkeep_mobile_live::{LiveCore, LiveError};
use serde_json::{Value, json};

const USAGE: &str = "factkeep-live — live transport slice for the Factkeep native app\n\nUsage:\n  factkeep-live --address URL --key-file PATH [--offset MINUTES] [--pretty] <command>\n\nCommands:\n  state                 load the workspace and print the state JSON\n  open ID               open one waiting item\n  page KEY              open a page by its key (for example from a news line)\n  approve ID            open and approve one waiting item\n  refuse ID             open and refuse one waiting item\n  later ID              put one waiting item aside\n  capture TITLE [BODY]  save a note as a page and open it\n  thread KEY comment TEXT\n                        start a thread on a page (the page is opened first)\n  thread KEY reply THREAD TEXT\n                        reply to a thread on the page\n  thread KEY resolve THREAD\n                        resolve a thread on the page\n  thread KEY reopen THREAD\n                        open a resolved thread on the page again\n  search WORDS          open search, run find and print the state\n  search WORDS --open-result [--back]\n                        open the first result (and give Back to the search results)\n  journal [--open-first [--back]]\n                        open the journal; optionally open the first entry with a page key and give Back\n  graph [--open-first [--back]]\n                        open the graph; optionally open the first page thing and give Back\n  members               open the members list and print the state\n  trust                 open the trust page and print the state\n  tasks                 open the task board and print the state\n  task KEY              open one task from the board and print the state\n  edit KEY              open a page and its editor and print the state\n  save-edit KEY TITLE BODY\n                        open the page and editor, save title + body and print the state;\n                        BODY is read as a file when it names one, else it is the text\n  keys                  open Settings and the Devices list, and print the state\n  end-key ID            open Devices, end one key and print the state\n  smoke [--act approve|refuse]\n                        end-to-end check against the server, with auth and\n                        offline probes; prints a JSON report\n\nOptions:\n  --address URL         server address (https; http is allowed on loopback only)\n  --key-file PATH       file holding one key, with no other text\n  --offset MINUTES      this computer's offset from UTC, for the day and the greeting (default 0)\n  --pretty              pretty-print JSON\n  --open-result         for search: open the first result before printing\n  --back                with --open-result/--open-first: give Back before printing\n  --open-first          for journal/graph: open the first entry/page thing before printing\n  --act approve|refuse  what smoke does to the first waiting item (default approve)\n\nThe key is never printed. State JSON has the shared AppState shape plus\na `connection` object; see mobile/live/README.md.\n";

struct Args {
    address: Option<String>,
    key_file: Option<String>,
    offset: i32,
    pretty: bool,
    open_result: bool,
    back: bool,
    open_first: bool,
    act: String,
    command: String,
    rest: Vec<String>,
}

fn parse() -> Args {
    let mut args = Args { address: None, key_file: None, offset: 0, pretty: false, open_result: false, back: false, open_first: false, act: "approve".into(), command: String::new(), rest: Vec::new() };
    let mut words = std::env::args().skip(1);
    while let Some(word) = words.next() {
        match word.as_str() {
            "--address" => args.address = words.next(),
            "--key-file" => args.key_file = words.next(),
            "--offset" => args.offset = words.next().and_then(|v| v.parse().ok()).unwrap_or_else(|| usage("--offset needs a number of minutes")),
            "--pretty" => args.pretty = true,
            "--open-result" => args.open_result = true,
            "--back" => args.back = true,
            "--open-first" => args.open_first = true,
            "--act" => args.act = words.next().unwrap_or_else(|| usage("--act needs approve or refuse")),
            "-h" | "--help" => {
                print!("{USAGE}");
                std::process::exit(0);
            }
            other if other.starts_with("--") => usage(&format!("unknown option {other}")),
            other if args.command.is_empty() => args.command = other.to_string(),
            other => args.rest.push(other.to_string()),
        }
    }
    if args.command.is_empty() { usage("a command is needed"); }
    args
}

fn usage(message: &str) -> ! {
    eprintln!("factkeep-live: {message}\n\n{USAGE}");
    std::process::exit(2);
}

fn print_json(value: &Value, pretty: bool) {
    let text = if pretty { serde_json::to_string_pretty(value) } else { serde_json::to_string(value) };
    println!("{}", text.unwrap_or_else(|_| "{}".into()));
}

fn state_value(core: &LiveCore) -> Value {
    serde_json::from_str(&core.state_json()).unwrap_or(Value::Null)
}

fn load_key(path: &str) -> Result<String, String> {
    let text = std::fs::read_to_string(path).map_err(|error| format!("cannot read the key file: {error}"))?;
    let key = text.trim();
    if key.is_empty() { return Err("the key file is empty".into()); }
    if key.chars().any(|c| !c.is_ascii_graphic()) { return Err("the key file holds more than one key, or text with spaces".into()); }
    Ok(key.to_string())
}

fn main() -> ExitCode {
    let args = parse();
    let Some(address) = args.address.clone() else { usage("--address is needed"); };
    let Some(key_file) = args.key_file.clone() else { usage("--key-file is needed"); };
    let key = match load_key(&key_file) {
        Ok(key) => key,
        Err(message) => {
            eprintln!("factkeep-live: {message}");
            return ExitCode::from(2);
        }
    };
    match args.command.as_str() {
        "smoke" => {
            if args.act != "approve" && args.act != "refuse" { usage("--act takes approve or refuse"); }
            let (report, code) = smoke(&address, &key, args.offset, &args.act);
            print_json(&report, args.pretty);
            ExitCode::from(code)
        }
        "state" => with_core(&address, &key, args.offset, args.pretty, |core| {
            core.refresh();
            print_json(&state_value(core), args.pretty);
            if core.connection().is_ready() { 0 } else { 1 }
        }),
        "page" => {
            let Some(page_key) = args.rest.first().cloned() else { usage("page needs a key"); };
            with_core(&address, &key, args.offset, args.pretty, |core| {
                core.refresh();
                if core.connection().is_ready() {
                    core.dispatch(&Event::OpenPage { id: page_key.clone() });
                }
                print_json(&state_value(core), args.pretty);
                if core.connection().is_ready() && core.state().screen == "page" { 0 } else { 1 }
            })
        }
        "open" | "approve" | "refuse" | "later" => {
            let Some(id) = args.rest.first().cloned() else { usage(&format!("{} needs an item id", args.command)); };
            with_core(&address, &key, args.offset, args.pretty, |core| {
                core.refresh();
                if core.connection().is_ready() {
                    match args.command.as_str() {
                        "open" => core.dispatch(&Event::OpenItem { id: id.clone() }),
                        "approve" => {
                            core.dispatch(&Event::OpenItem { id: id.clone() });
                            core.dispatch(&Event::Approve { id: id.clone() });
                        }
                        "refuse" => {
                            core.dispatch(&Event::OpenItem { id: id.clone() });
                            core.dispatch(&Event::Refuse { id: id.clone() });
                        }
                        _ => {
                            core.dispatch(&Event::OpenItem { id: id.clone() });
                            core.dispatch(&Event::Later { id: id.clone() });
                        }
                    }
                }
                print_json(&state_value(core), args.pretty);
                if core.connection().is_ready() { 0 } else { 1 }
            })
        }
        "capture" => {
            let Some(title) = args.rest.first().cloned() else { usage("capture needs a title"); };
            // Each argument is one paragraph, like each non-empty line in the app.
            let body = args.rest.iter().skip(1).cloned().collect::<Vec<_>>().join("\n");
            with_core(&address, &key, args.offset, args.pretty, |core| {
                core.refresh();
                if core.connection().is_ready() {
                    core.dispatch(&Event::SavePage { title, body });
                }
                print_json(&state_value(core), args.pretty);
                if core.connection().is_ready() { 0 } else { 1 }
            })
        }
        "thread" => {
            let Some(page_key) = args.rest.first().cloned() else { usage("thread needs a page key"); };
            let Some(action) = args.rest.get(1).cloned() else { usage("thread needs comment, reply, resolve or reopen"); };
            let event = match action.as_str() {
                "comment" => {
                    let Some(text) = args.rest.get(2).cloned() else { usage("thread comment needs a text"); };
                    json!({ "type": "pageComment", "text": text })
                }
                "reply" => {
                    let (Some(thread), Some(text)) = (args.rest.get(2).cloned(), args.rest.get(3).cloned()) else {
                        usage("thread reply needs a thread id and a text");
                    };
                    json!({ "type": "threadReply", "thread": thread, "text": text })
                }
                "resolve" => {
                    let Some(thread) = args.rest.get(2).cloned() else { usage("thread resolve needs a thread id"); };
                    json!({ "type": "threadResolve", "thread": thread })
                }
                "reopen" => {
                    let Some(thread) = args.rest.get(2).cloned() else { usage("thread reopen needs a thread id"); };
                    json!({ "type": "threadReopen", "thread": thread })
                }
                other => usage(&format!("unknown thread action {other}; use comment, reply, resolve or reopen")),
            };
            with_core(&address, &key, args.offset, args.pretty, |core| {
                core.refresh();
                if core.connection().is_ready() {
                    core.dispatch(&Event::OpenPage { id: page_key.clone() });
                    if core.state().page.is_some() {
                        core.dispatch_json(&event.to_string());
                    }
                }
                print_json(&state_value(core), args.pretty);
                if core.connection().is_ready() && core.state().screen == "page" { 0 } else { 1 }
            })
        }
        "search" => {
            let words = args.rest.join(" ");
            with_core(&address, &key, args.offset, args.pretty, |core| {
                core.refresh();
                if core.connection().is_ready() {
                    core.dispatch_json(r#"{"type":"openSearch"}"#);
                    core.dispatch_json(&json!({ "type": "find", "query": words }).to_string());
                    if args.open_result {
                        if let Some(key) = core.state().search.as_ref().and_then(|search| search.results.first()).map(|result| result.key.clone()) {
                            core.dispatch(&Event::OpenPage { id: key });
                            if args.back {
                                core.dispatch(&Event::Back);
                            }
                        }
                    }
                }
                print_json(&state_value(core), args.pretty);
                if core.connection().is_ready() { 0 } else { 1 }
            })
        }
        "journal" => {
            with_core(&address, &key, args.offset, args.pretty, |core| {
                core.refresh();
                if core.connection().is_ready() {
                    core.dispatch_json(r#"{"type":"openJournal"}"#);
                    if args.open_first {
                        if let Some(key) = core
                            .state()
                            .journal
                            .as_ref()
                            .and_then(|journal| journal.entries.iter().find(|entry| !entry.page_key.is_empty()).map(|entry| entry.page_key.clone()))
                        {
                            core.dispatch(&Event::OpenPage { id: key });
                            if args.back {
                                core.dispatch(&Event::Back);
                            }
                        }
                    }
                }
                print_json(&state_value(core), args.pretty);
                if core.connection().is_ready() { 0 } else { 1 }
            })
        }
        "graph" => {
            with_core(&address, &key, args.offset, args.pretty, |core| {
                core.refresh();
                if core.connection().is_ready() {
                    core.dispatch_json(r#"{"type":"openGraph"}"#);
                    if args.open_first {
                        if let Some(key) = core
                            .state()
                            .graph
                            .as_ref()
                            .and_then(|graph| graph.things.iter().find(|thing| !thing.page_key.is_empty()).map(|thing| thing.page_key.clone()))
                        {
                            core.dispatch(&Event::OpenPage { id: key });
                            if args.back {
                                core.dispatch(&Event::Back);
                            }
                        }
                    }
                }
                print_json(&state_value(core), args.pretty);
                if core.connection().is_ready() { 0 } else { 1 }
            })
        }
        "members" => with_core(&address, &key, args.offset, args.pretty, |core| {
            core.refresh();
            if core.connection().is_ready() {
                core.dispatch_json(r#"{"type":"openMembers"}"#);
            }
            print_json(&state_value(core), args.pretty);
            if core.connection().is_ready() { 0 } else { 1 }
        }),
        "trust" => with_core(&address, &key, args.offset, args.pretty, |core| {
            core.refresh();
            if core.connection().is_ready() {
                core.dispatch_json(r#"{"type":"openTrust"}"#);
            }
            print_json(&state_value(core), args.pretty);
            if core.connection().is_ready() { 0 } else { 1 }
        }),
        "tasks" => with_core(&address, &key, args.offset, args.pretty, |core| {
            core.refresh();
            if core.connection().is_ready() {
                core.dispatch_json(r#"{"type":"openTasks"}"#);
            }
            print_json(&state_value(core), args.pretty);
            if core.connection().is_ready() { 0 } else { 1 }
        }),
        "task" => {
            let Some(task_key) = args.rest.first().cloned() else { usage("task needs a key"); };
            with_core(&address, &key, args.offset, args.pretty, |core| {
                core.refresh();
                if core.connection().is_ready() {
                    core.dispatch_json(r#"{"type":"openTasks"}"#);
                    if core.state().screen == "tasks" {
                        // The event names the full task key; the CLI also accepts its
                        // short last segment when that names one line on the board.
                        let full = core
                            .state()
                            .task_board
                            .as_ref()
                            .and_then(|board| board.groups.iter().flat_map(|group| group.lines.iter()).find(|line| line.key == task_key || line.key.rsplit('/').next() == Some(task_key.as_str())).map(|line| line.key.clone()))
                            .unwrap_or_else(|| task_key.clone());
                        core.dispatch_json(&json!({ "type": "openTask", "task": full }).to_string());
                    }
                }
                print_json(&state_value(core), args.pretty);
                if core.connection().is_ready() && core.state().screen == "task" { 0 } else { 1 }
            })
        }
        "edit" => {
            let Some(page_key) = args.rest.first().cloned() else { usage("edit needs a key"); };
            with_core(&address, &key, args.offset, args.pretty, |core| {
                core.refresh();
                if core.connection().is_ready() {
                    core.dispatch(&Event::OpenPage { id: page_key.clone() });
                    if core.state().screen == "page" {
                        core.dispatch_json(r#"{"type":"editPage"}"#);
                    }
                }
                print_json(&state_value(core), args.pretty);
                if core.connection().is_ready() && core.state().screen == "edit" { 0 } else { 1 }
            })
        }
        "save-edit" => {
            let Some(page_key) = args.rest.first().cloned() else { usage("save-edit needs a key"); };
            let Some(title) = args.rest.get(1).cloned() else { usage("save-edit needs a title"); };
            let body = if args.rest.len() > 2 {
                let joined = args.rest[2..].join(" ");
                std::fs::read_to_string(&joined).unwrap_or(joined)
            } else {
                String::new()
            };
            with_core(&address, &key, args.offset, args.pretty, |core| {
                core.refresh();
                if core.connection().is_ready() {
                    core.dispatch(&Event::OpenPage { id: page_key.clone() });
                    if core.state().screen == "page" {
                        core.dispatch_json(r#"{"type":"editPage"}"#);
                        if core.state().screen == "edit" {
                            core.dispatch_json(&json!({ "type": "saveEdit", "title": title, "body": body }).to_string());
                        }
                    }
                }
                print_json(&state_value(core), args.pretty);
                let saved = core.connection().is_ready() && core.state().screen == "page" && core.state().toast.as_ref().is_some_and(|toast| toast.kind == "ok");
                if saved { 0 } else { 1 }
            })
        }
        "keys" => with_core(&address, &key, args.offset, args.pretty, |core| {
            core.refresh();
            if core.connection().is_ready() {
                core.dispatch(&Event::Tab { tab: "settings".into() });
                core.dispatch_json(r#"{"type":"openDevices"}"#);
            }
            print_json(&state_value(core), args.pretty);
            if core.connection().is_ready() && core.state().screen == "devices" { 0 } else { 1 }
        }),
        "end-key" => {
            let Some(key_id) = args.rest.first().cloned() else { usage("end-key needs a key id"); };
            with_core(&address, &key, args.offset, args.pretty, |core| {
                core.refresh();
                if core.connection().is_ready() {
                    core.dispatch(&Event::Tab { tab: "settings".into() });
                    core.dispatch_json(r#"{"type":"openDevices"}"#);
                    if core.state().screen == "devices" {
                        core.dispatch_json(&json!({ "type": "endKey", "id": key_id }).to_string());
                    }
                }
                print_json(&state_value(core), args.pretty);
                let ended = core.state().toast.as_ref().is_some_and(|toast| toast.kind == "ok");
                if ended { 0 } else { 1 }
            })
        }
        other => usage(&format!("unknown command {other}")),
    }
}

fn with_core(address: &str, key: &str, offset: i32, pretty: bool, work: impl FnOnce(&mut LiveCore) -> u8) -> ExitCode {
    match LiveCore::new(address, key, offset) {
        Ok(mut core) => ExitCode::from(work(&mut core)),
        Err(error) => {
            let value = json!({ "ok": false, "error": error, "mode": "live" });
            print_json(&value, pretty);
            ExitCode::from(2)
        }
    }
}

fn check(checks: &mut Vec<Value>, name: &str, ok: bool, detail: impl Into<String>) -> bool {
    checks.push(json!({ "name": name, "ok": ok, "detail": detail.into() }));
    ok
}

/// End-to-end: sign in, read what waits, open it, decide it, and check that the
/// server took it off the list; then prove a wrong key is signed out and a closed
/// port is an offline, retryable error. Nothing about the decision is faked.
fn smoke(address: &str, key: &str, offset: i32, act: &str) -> (Value, u8) {
    let mut checks: Vec<Value> = Vec::new();
    let mut report = json!({ "mode": "live-smoke", "address": address, "action": act, "ok": false, "checks": checks });
    let mut core = match LiveCore::new(address, key, offset) {
        Ok(core) => core,
        Err(error) => {
            report["error"] = json!(error);
            report["checks"] = json!(checks);
            return (report, 2);
        }
    };
    core.refresh();
    let before = state_value(&core);
    let signed_in = check(
        &mut checks,
        "signed_in",
        core.connection().is_ready() && core.connection().user.is_some() && core.connection().workspace.is_some(),
        format!("status={} user={:?} workspace={:?}", core.connection().status, core.connection().user, core.connection().workspace),
    );
    if !signed_in {
        report["before"] = before;
        report["checks"] = json!(checks);
        report["reason"] = json!("could not sign in");
        return (report, 1);
    }
    check(&mut checks, "key_not_in_state", !core.state_json().contains(key), "the state JSON does not hold the key");
    let waiting = core.waiting_ids();
    report["before"] = before;
    report["waitingIds"] = json!(waiting);
    let Some(id) = waiting.first().cloned() else {
        report["checks"] = json!(checks);
        report["reason"] = json!("nothing waits: the lab must seed an item that needs a yes");
        return (report, 3);
    };
    report["itemId"] = json!(id);
    core.dispatch(&Event::OpenItem { id: id.clone() });
    let opened = state_value(&core);
    report["opened"] = opened.clone();
    let item_ok = core.state().screen == "item"
        && core.state().item.as_ref().is_some_and(|item| !item.title.trim().is_empty() && !item.body.is_empty());
    check(
        &mut checks,
        "item_opened",
        item_ok,
        format!("screen={} title={:?} paragraphs={}", core.state().screen, core.state().item.as_ref().map(|i| i.title.clone()), core.state().item.as_ref().map(|i| i.body.len()).unwrap_or(0)),
    );
    match act {
        "approve" => core.dispatch(&Event::Approve { id: id.clone() }),
        // The server requires a no to say what is wrong; send a real reason.
        _ => core.refuse_with_reason(&id, "This needs a clearer line before it can count."),
    }
    let after = state_value(&core);
    let after_ids = core.waiting_ids();
    let gone = !after_ids.contains(&id);
    let counted = if act == "approve" {
        core.state().saved_story.approved == 1 && core.state().stats.approved == 1
    } else {
        core.state().saved_story.refused == 1 && core.state().stats.refused == 1
    };
    let toast_ok = core.state().toast.as_ref().is_some_and(|toast| toast.kind == if act == "approve" { "ok" } else { "warn" });
    check(
        &mut checks,
        "decided_and_gone",
        core.connection().is_ready() && gone && counted && toast_ok,
        format!("status={} gone={gone} counted={counted} toast={:?} waiting_after={after_ids:?}", core.connection().status, core.state().toast.as_ref().map(|t| t.text.clone())),
    );
    report["after"] = after;

    // A wrong key must be signed out, with no workspace data shown.
    let bad_key = format!("fk_{}", "0".repeat(64));
    let mut bad = match LiveCore::new(address, &bad_key, offset) {
        Ok(core) => core,
        Err(error) => {
            check(&mut checks, "wrong_key_signed_out", false, format!("core refused the probe: {}", error.message));
            report["checks"] = json!(checks);
            return (report, 1);
        }
    };
    bad.refresh();
    let bad_ok = bad.connection().is_signed_out()
        && bad.connection().error.as_ref().and_then(|error| error.code.as_deref()) == Some("no_key")
        && bad.state().waiting.is_empty()
        && bad.state().news.is_empty();
    check(
        &mut checks,
        "wrong_key_signed_out",
        bad_ok,
        format!("status={} code={:?} waiting={}", bad.connection().status, bad.connection().error.as_ref().and_then(|e| e.code.clone()), bad.state().waiting.len()),
    );

    // A closed port must be an offline error that says trying again can help.
    let mut off = match LiveCore::new("http://127.0.0.1:1", key, offset) {
        Ok(core) => core,
        Err(error) => {
            check(&mut checks, "closed_port_offline", false, format!("core refused the probe: {}", error.message));
            report["checks"] = json!(checks);
            return (report, 1);
        }
    };
    off.refresh();
    check(
        &mut checks,
        "closed_port_offline",
        off.connection().status == "offline" && off.connection().retryable,
        format!("status={} retryable={}", off.connection().status, off.connection().retryable),
    );

    let all_ok = checks.iter().all(|one| one.get("ok").and_then(Value::as_bool).unwrap_or(false));
    report["checks"] = json!(checks);
    report["ok"] = json!(all_ok);
    (report, if all_ok { 0 } else { 1 })
}

// Keeps the module's error type visible for the binary's docs and future use.
#[allow(dead_code)]
fn _error_kind(error: &LiveError) -> &str { &error.kind }
