//! Sets up a Mac for an agent that works by itself: one command, and a few questions in the terminal of a person.
//!
//! Nothing is downloaded or written before a yes, except for the login that a person let in. The key goes into the
//! settings of this computer and nowhere else. No agent starts through this: that needs the yes in the app.

use std::collections::BTreeMap;
use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use factkeep_app::{Error, visible};
use factkeep_contract::{FileRef, Key, Version};
use factkeep_server::offered::{Brought, CARE, DSH, Texts, harness_of};
use factkeep_team::files::Hash;
use factkeep_team::shapes::TellWork;
use factkeep_team::{approved_version, bundle_from, fingerprint, folder_of};
use serde_json::json;

use super::access;
use super::agent::counted_as;
use super::harness::{Harnessed, box_of, uses};
use super::rules::{self, Rules, SetUp, key_here};
use super::wall;
use crate::problem::Problem;
use crate::team::{ADMIN, Desktop, Me, Office};
use crate::{Said, locate, login, settings};

const KEY: &str = "DEEPSEEK_KEY";
const MODEL: &str = "deepseek-flash";
const MODEL_AT: &str = "https://api.deepseek.com/anthropic";
const FROM: &str = "registry.npmjs.org";
/// What it takes up on the disk.
const SIZE: &str = "740 MB";
const LOCK: &str = "package-lock.json";
/// The oldest Node.js that the harness runs on.
const NODE: u32 = 24;
const A_DAY: u64 = 5_000_000;
const MILLION: u64 = 1_000_000;
/// The dearest token of the model costs this, in cents for a million, on that day.
const CENTS: u64 = 120;
const PRICES_OF: &str = "29 December 2026";
/// Under this name macOS starts the runner.
const LABEL: &str = "dev.factkeep.runner";

fn failed(what: impl Into<String>) -> Problem {
    Problem::new("setup", what)
}

/// Sets up a Mac for an agent. `click` is the app's one click: the click is the yes to the handbook, the privacy
/// sentence and the download, the key comes from the agent's model in Vault, the limit is the default, and no question
/// is asked. Without it the terminal asks its questions, as it always has.
pub fn run(
    desktop: &Desktop,
    file: &Path,
    agent: &Key,
    address: Option<&str>,
    computer: Option<&str>,
    with: Option<&Key>,
    click: bool,
) -> Result<Said, Problem> {
    let author = &desktop.author;
    if author.agent.is_some() || author.session.is_some() || locate::named_agent()?.is_some() {
        return Err(Problem::new(
            "forbidden",
            format!(
                "only a person sets up a computer: ask yours to run `factkeep runner setup {agent}` in their own terminal"
            ),
        ));
    }
    let name = agent.as_str().strip_prefix("agents/").ok_or_else(|| {
        Error::Invalid(format!("`{agent}` is no agent: name one, such as `factkeep runner setup {ADMIN}`"))
    })?;
    if let Some(why) = elsewhere(std::env::consts::OS, name) {
        return Err(Problem::new("other_system", why));
    }
    if let Some(why) = wall::problem() {
        return Err(failed(why));
    }
    if !click && !std::io::stdin().is_terminal() {
        return Err(Problem::new("usage", "this asks you a few questions: run it in your own terminal"));
    }
    let programs = Programs::find()?;

    let address = match address {
        Some(address) => address.trim_end_matches('/').to_owned(),
        None => locate::locate(desktop.typed.as_deref(), &desktop.here)?.address.to_string(),
    };
    if click {
        // The app gives this computer a login of its own, or this computer has one already: no code is shown.
        login::computer(&address, author)?;
    } else {
        login::person(&address, computer, author, &|_, code| {
            format!("\nThis Mac asks to come in. Type this code in the app:\n\n    {code}\n\n")
        })?;
    }
    let desktop = &Desktop {
        here: desktop.here.clone(),
        typed: Some(address.clone()),
        author: author.clone(),
        clock: desktop.clock.clone(),
    };
    let office = desktop.office_here()?;
    let me = office.me()?;
    let brought = brought(&office, agent, with)?;
    // What stands in the way is said before the questions, so nobody answers them for nothing.
    let old = Rules::read(file, &me)?;
    let bundles = bundles(&office, agent, brought)?;
    say(&format!("{} is in.\n", computer.map_or_else(|| "This Mac".into(), visible)));

    // An agent with a model route asks no key. Without one, and on a server that has no such route, the older path stays.
    let resolved = access::resolve(&me.store, agent, &settings::new_instance("setup"));
    let agent_run = match resolved {
        Ok(run) if run.model.door.eq_ignore_ascii_case("anthropic") => Some(run),
        Ok(run) if click => {
            return Err(failed(format!(
                "the model `{}` of this agent does not speak the way the runner does (its door is `{}`), so it \
                 cannot work by itself here: choose a DeepSeek model for it in its Settings > Model & access. None \
                 of the runner was set up on this Mac",
                run.model.model, run.model.door
            )));
        }
        Ok(_) => None,
        Err(problem) if click => {
            // The app asked for a key before the click; without one in Vault there is nothing to run with.
            return Err(Problem::new(
                &problem.code,
                format!(
                    "{}. None of the runner was set up on this Mac",
                    problem.message.trim_end_matches('.')
                ),
            ));
        }
        Err(_) => None,
    };
    if click && agent_run.is_none() {
        return Err(failed(
            "this agent has no model that the runner can use, so it cannot work by itself here: choose a model for it \
             in its Settings > Model & access. None of the runner was set up on this Mac",
        ));
    }
    let window = format!("{name} can work in a window of your own: the app shows how.\n");
    let privacy = match &agent_run {
        Some(run) => format!(
            "The pages that {name} reads are sent to the models of the route `{}` (first `{}`) and worked on there.",
            run.route, run.model.model
        ),
        None => format!("The pages that {name} reads are sent to DeepSeek and worked on there."),
    };
    if click {
        // The click in the app is the yes to this sentence and to the download below. It is said, and asked nothing.
        say(&format!("\n{privacy}\n"));
    } else {
        say(&format!("\n{privacy}\nIs that all right for this space? "));
        if !is_yes()? {
            return Ok(ended(
                "refused",
                format!("\nNothing was downloaded or set up on this Mac.\n{window}"),
            ));
        }
    }

    let harness = home()?.join("Library/Application Support/Factkeep");
    let harness =
        harness.join(format!("dsh-{}", &Hash::of(text_of(DSH.1, LOCK).as_bytes()).to_string()[..12]));
    if !is_here(&harness) {
        if click {
            say(&format!(
                "\n{name} runs with the DeepSeek Harness. Downloading {SIZE} from {FROM}, in exactly the versions that \
                 Factkeep names. This can take some minutes.\n"
            ));
            programs.install(&harness)?;
        } else {
            say(&format!(
                "\n{name} runs with the DeepSeek Harness. It is not on this Mac yet:\n{SIZE} from {FROM}, in exactly \
                 the versions that Factkeep names.\nDownload it? "
            ));
            if !is_yes()? {
                return Ok(ended(
                    "refused",
                    format!("\nNothing was downloaded or set up on this Mac.\n{window}"),
                ));
            }
            say("Downloading. This can take some minutes.\n");
            programs.install(&harness)?;
        }
    }
    say("The harness is here.\n");

    let key = match &agent_run {
        Some(_) => None,
        None => Some(match key_here(old.as_ref(), &bundles[0].0, KEY) {
            Some(key) => {
                say("\nYour key of DeepSeek is here already.\n");
                key
            }
            None => {
                say("\nYour key of DeepSeek. It stays on this Mac, and nobody sees it here: ");
                let key = hidden()?;
                if key.is_empty() {
                    say("nothing typed\n");
                    return Ok(ended(
                        "no_key",
                        format!(
                            "\nWithout a key {name} cannot work by itself. Nothing was sent to DeepSeek.\nWhen you have one, \
                             run this again. It goes on from here.\nUntil then {window}"
                        ),
                    ));
                }
                if key.chars().any(|letter| letter.is_whitespace() || letter.is_control()) {
                    return Err(failed(
                        "that is no key, because it has a space in it: copy it again, and run this again",
                    ));
                }
                say("it is there\n");
                key
            }
        }),
    };
    // The one click never asks the limit: it is the default, and the runner's Mac changes it later.
    let limit = if click { A_DAY } else { limit(name, agent_run.is_none())? };

    // An agent gets its login only after a person said yes to its handbook. The server sees to that.
    login::agent(agent, None, Some(&address), None, &desktop.here, author, false)?;
    let folders = [harness, programs.node.clone()];
    let key = key.as_deref();
    let rules = rules::set_up(
        file,
        &me,
        &SetUp {
            agent,
            bundles: &bundles,
            key: key.map(|key| (KEY, key)),
            programs: &folders,
            model: key.map(|_| MODEL),
            model_at: key.map(|_| MODEL_AT),
            tokens_per_day: limit,
        },
    )?;
    say(&format!("\nTrying the walls around {name}. No model is asked.\n"));
    hold(desktop, &rules, &me, agent, file, brought)?;
    say("All walls hold.\n");
    let runner = runs_as(rules.agents.keys(), agent);
    let started = start(&programs.launchctl, &address, &runner, file)?;
    let used = match &agent_run {
        Some(run) => {
            format!("\n{name} works with the agent `{}` and the route `{}`.\n", run.agent, run.route)
        }
        None => String::new(),
    };
    let ready = if click {
        format!("This Mac is ready. {name} starts by itself.")
    } else {
        format!("This Mac is ready. Say yes to {name} in the app.")
    };
    let text = format!("\n{ready}\nIt works as long as this Mac is on.\n{used}\n{started}\n");
    let mut answer = json!({"agent": agent, "ready": true, "tokens_per_day": limit});
    if let Some(run) = &agent_run {
        answer["agent"] = json!(run.agent);
        answer["route"] = json!(run.route);
    }
    Ok(Said::new(text, answer))
}

fn ended(why: &str, text: String) -> Said {
    Said::new(text, json!({"ready": false, "why": why}))
}

/// What someone reads whose computer is no Mac.
fn elsewhere(system: &str, name: &str) -> Option<String> {
    (system != "macos").then(|| {
        format!(
            "{name} works by itself only on a Mac for now, because the wall around it is one of macOS. Nothing was \
             changed on this computer. Run this on a Mac that stays on, or let {name} work in a window of your own: the \
             app shows how"
        )
    })
}

// ---- what is asked

/// Beside the answer, because that can be JSON.
fn say(text: &str) {
    let mut out = std::io::stderr().lock();
    let _ = out.write_all(text.as_bytes()).and_then(|()| out.flush());
}

/// One line that a person typed, or nothing if they ended the input.
fn line() -> Result<Option<String>, Problem> {
    let mut line = String::new();
    let count = std::io::stdin()
        .read_line(&mut line)
        .map_err(|error| failed(format!("nothing can be read: {error}")))?;
    Ok((count > 0).then(|| line.trim().to_owned()))
}

/// The end of the input is a no.
fn is_yes() -> Result<bool, Problem> {
    loop {
        say("yes or no: ");
        match line()?.map(|word| word.to_lowercase()).as_deref() {
            Some("yes" | "y") => return Ok(true),
            Some("no" | "n") | None => return Ok(false),
            Some(_) => {}
        }
    }
}

/// A line that the terminal does not show.
#[cfg(unix)]
fn hidden() -> Result<String, Problem> {
    use rustix::termios::{LocalModes, OptionalActions, Termios, tcgetattr, tcsetattr};

    /// Shows again what is typed, whatever happens.
    struct Shown(Termios);
    impl Drop for Shown {
        fn drop(&mut self) {
            tcsetattr(std::io::stdin(), OptionalActions::Now, &self.0).ok();
        }
    }
    let cannot = |_| failed("this terminal would show your key, so it is not asked for: use another one");
    let before = tcgetattr(std::io::stdin()).map_err(cannot)?;
    let mut quiet = before.clone();
    quiet.local_modes.remove(LocalModes::ECHO);
    let _shown = Shown(before);
    // What was typed before it was asked for is no key.
    tcsetattr(std::io::stdin(), OptionalActions::Flush, &quiet).map_err(cannot)?;
    Ok(line()?.unwrap_or_default())
}

#[cfg(not(unix))]
fn hidden() -> Result<String, Problem> {
    Err(failed("a key is asked for only on a Mac"))
}

fn limit(name: &str, with_cost: bool) -> Result<u64, Problem> {
    if with_cost {
        say(&format!(
            "\nHow many tokens may {name} use in a day?\n{} cost at most {} at the prices of {PRICES_OF}. In our trial, \
             one round\nthrough 226 pages used 1 million, for about 2 cents.\nPress Enter for {}, or type another number: ",
            in_words(A_DAY),
            cost(A_DAY),
            in_words(A_DAY)
        ));
    } else {
        // Prices belong to the pricing table, which this pass has not built, and a route may have several providers.
        say(&format!(
            "\nHow many tokens may {name} use in a day?\nIn our trial, one round\nthrough 226 pages used 1 million tokens.\n\
             Press Enter for {}, or type another number: ",
            in_words(A_DAY)
        ));
    }
    loop {
        let typed = line()?.unwrap_or_default();
        if typed.is_empty() {
            say(&format!("{}\n", in_words(A_DAY)));
            return Ok(A_DAY);
        }
        if let Some(limit) = number(&typed) {
            if with_cost {
                say(&format!("{} cost at most {}.\n", in_words(limit), cost(limit)));
            } else {
                say(&format!("{}\n", in_words(limit)));
            }
            return Ok(limit);
        }
        say("Type a number, such as 2 million or 800000: ");
    }
}

/// `2 million`, `2,000,000` and `2000000` are the same.
fn number(typed: &str) -> Option<u64> {
    let typed = typed.to_lowercase();
    let (digits, times) = match typed.strip_suffix("million") {
        Some(digits) => (digits, MILLION),
        None => (typed.as_str(), 1),
    };
    let digits: String = digits.trim().chars().filter(|letter| !matches!(letter, ',' | '_' | ' ')).collect();
    if digits.is_empty() || !digits.chars().all(|letter| letter.is_ascii_digit()) {
        return None;
    }
    digits.parse::<u64>().ok()?.checked_mul(times).filter(|limit| (1..=1000 * MILLION).contains(limit))
}

fn in_words(tokens: u64) -> String {
    if tokens.is_multiple_of(MILLION) { format!("{} million", tokens / MILLION) } else { tokens.to_string() }
}

/// Rounded up, so that nobody pays more than it says.
fn cost(tokens: u64) -> String {
    let cents = tokens.saturating_mul(CENTS).div_ceil(MILLION);
    if cents.is_multiple_of(100) {
        format!("{} USD", cents / 100)
    } else {
        format!("{}.{:02} USD", cents / 100, cents % 100)
    }
}

// ---- what may run

/// The files of a bundle that comes with this program, as the server names them.
fn files_of(texts: Texts) -> BTreeMap<String, FileRef> {
    let file = |(name, text): &(&str, &str)| {
        let sha256 = Hash::of(text.as_bytes()).to_string();
        ((*name).to_owned(), FileRef { sha256, size: text.len() as u64 })
    };
    texts.iter().map(file).collect()
}

fn text_of(texts: Texts, name: &str) -> &'static str {
    texts.iter().find(|(own, _)| *own == name).map(|(_, text)| *text).unwrap_or_default()
}

/// What runs this agent: what the person chose, or else what its newest settings name. Only the way of the DeepSeek Harness onto a Mac is known here.
fn brought(office: &Office, agent: &Key, with: Option<&Key>) -> Result<Brought, Problem> {
    let (versions, _) = office.history(agent)?;
    let newest = versions.last().ok_or_else(|| Error::NotFound(agent.clone()))?;
    let seat = office.seat(newest)?;
    let harness = harness_of(agent.as_str(), with.or(seat.runs.as_ref()).map(Key::as_str));
    match harness.map_err(|why| failed(format!("{why}. Nothing was changed")))? {
        harness if harness.0 == DSH.0 => Ok(harness),
        (key, _) => {
            Err(failed(format!("this command does not know how `{key}` comes onto a Mac: see its guide")))
        }
    }
}

/// The bundles that this agent needs, with the harness first. One that a person approved in another version stays as it
/// is, and then this program must not say that its own may run in its place.
fn bundles(office: &Office, agent: &Key, harness: Brought) -> Result<Vec<(Key, Hash)>, Problem> {
    let care = (agent.as_str() == ADMIN).then_some(CARE);
    let mut found = Vec::new();
    for (name, texts) in [Some(harness), care].into_iter().flatten() {
        let key = Key::parse(name).map_err(|error| Error::Invalid(error.to_string()))?;
        let own = fingerprint(&files_of(texts));
        let (versions, decisions) = office.history(&key)?;
        let approved = approved_version(&versions, &decisions);
        let there = versions.iter().find(|record| Some(record.version) == approved);
        let is_other = there.is_some_and(|record| {
            folder_of(&record.fact.value).is_none_or(|files| fingerprint(&files) != own)
        });
        if !is_other {
            found.push((key, own));
        } else if name == harness.0 {
            return Err(failed(format!(
                "this space uses another version of `{key}` than this program brings: update this program and the \
                 server to the same version, and run this again. Nothing was changed"
            )));
        } else {
            say(&format!(
                "This space has a round of its own. It may run here after you read it: factkeep runner allow {key}\n"
            ));
        }
    }
    Ok(found)
}

/// Tries the walls as they will stand around the agent, with the files that the yes in the app is for.
fn hold(
    desktop: &Desktop,
    rules: &Rules,
    me: &Me,
    agent: &Key,
    file: &Path,
    (bundle, texts): Brought,
) -> Result<(), Problem> {
    let missing = || failed(format!("`{agent}` has no login on this computer: run this again"));
    let (office, from) = desktop.office_of_agent(agent)?.ok_or_else(missing)?;
    let counted = counted_as(me, agent);
    let key = Key::parse(bundle).map_err(|error| Error::Invalid(error.to_string()))?;
    let bundle = bundle_from(&key, text_of(texts, "plugin.toml")).map_err(failed)?;
    let harness = bundle.harness.ok_or_else(|| failed("this program brings no harness"))?;
    let files = files_of(texts);
    let boxed =
        Harnessed::of(rules, file, agent, &counted, &from, (&files, Version(1), harness))?.map_err(failed)?;
    let walls = boxed.check().map_err(failed)?;
    let open: Vec<String> = walls
        .iter()
        .filter(|wall| !wall.held)
        .map(|one| format!("  {}: {}", visible(&one.wall), visible(&one.seen)))
        .collect();
    if !open.is_empty() || walls.is_empty() {
        return Err(failed(format!(
            "this Mac does not hold an agent behind its wall, so none starts here:\n{}",
            open.join("\n")
        )));
    }
    // The page in the app follows by this. If it is lost, the runner tells it again.
    let (_, folder) = box_of(agent, &counted)?;
    if let Some(uses) = rules.agents.get(agent).and_then(|start| uses(start, &folder)) {
        office.tell_work(&TellWork { runs: false, at: None, steps: Vec::new(), uses: Some(uses) }).ok();
    }
    Ok(())
}

// ---- the programs of this Mac

fn home() -> Result<PathBuf, Problem> {
    std::env::home_dir().ok_or_else(|| failed("this person has no home folder: set HOME"))
}

/// Whether the harness lies there whole, in the version of this program. `install` moves it there only when it is done.
fn is_here(folder: &Path) -> bool {
    std::fs::read_to_string(folder.join(LOCK)).is_ok_and(|lock| lock == text_of(DSH.1, LOCK))
        && folder.join("node_modules/.bin/dsh").exists()
}

struct Programs {
    npm: PathBuf,
    /// The folder with all of Node.js.
    node: PathBuf,
    launchctl: PathBuf,
}

impl Programs {
    fn find() -> Result<Self, Problem> {
        let path = std::env::var_os("PATH").unwrap_or_default();
        let find = |name: &str| {
            std::env::split_paths(&path).map(|folder| folder.join(name)).find(|file| file.is_file())
        };
        let missing = || {
            failed(format!(
                "the harness runs on Node.js {NODE} or newer, and this Mac has none: get it from https://nodejs.org, and run \
                 this again. Nothing was changed"
            ))
        };
        let (node, npm) = find("node").zip(find("npm")).ok_or_else(missing)?;
        let told =
            Command::new(&node).arg("--version").stdin(Stdio::null()).output().map_err(|_| missing())?;
        let version = String::from_utf8_lossy(&told.stdout);
        let major = version
            .trim()
            .trim_start_matches('v')
            .split('.')
            .next()
            .and_then(|word| word.parse::<u32>().ok());
        if major.is_none_or(|major| major < NODE) {
            return Err(missing());
        }
        let real = node.canonicalize().map_err(|_| missing())?;
        let node = real.parent().and_then(Path::parent).ok_or_else(missing)?.to_owned();
        let launchctl = find("launchctl").unwrap_or_else(|| "/bin/launchctl".into());
        Ok(Self { npm, node, launchctl })
    }

    /// Downloads exactly what the lock file names, in a folder of its own. No script of a package runs, and `npm` sees no
    /// settings and no login of the person.
    fn install(&self, to: &Path) -> Result<(), Problem> {
        let lost = |error: std::io::Error| failed(format!("{} cannot be made: {error}", to.display()));
        let above = to.parent().ok_or_else(|| failed("there is no place for the harness"))?;
        std::fs::create_dir_all(above).map_err(lost)?;
        // It is gone with all that is in it, unless it becomes the real one.
        let place = tempfile::Builder::new().prefix("new-").tempdir_in(above).map_err(lost)?;
        let (new, beside) = (place.path().join("dsh"), place.path().join("npm"));
        std::fs::create_dir_all(&new).map_err(lost)?;
        std::fs::create_dir_all(&beside).map_err(lost)?;
        for file in ["package.json", LOCK] {
            std::fs::write(new.join(file), text_of(DSH.1, file)).map_err(lost)?;
        }
        let mut npm = Command::new(&self.npm);
        npm.args([
            "ci",
            "--ignore-scripts",
            "--no-audit",
            "--no-fund",
            "--no-update-notifier",
            "--loglevel=error",
        ])
        .arg(format!("--registry=https://{FROM}/"))
        .arg(format!("--cache={}", beside.join("cache").display()))
        .arg(format!("--userconfig={}", beside.join("user").display()))
        .arg(format!("--globalconfig={}", beside.join("global").display()))
        .current_dir(&new)
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", &beside)
        .stdin(Stdio::null())
        .stdout(Stdio::null());
        let done = npm.status().map_err(|error| failed(format!("`npm` cannot be started: {error}")))?;
        if !done.success() {
            return Err(failed("the download failed, and nothing of it was kept: run this again"));
        }
        if !is_here(&new) {
            return Err(failed(
                "what came is not the version that Factkeep names, so nothing of it was kept and no agent starts: run this \
                 again, and if it happens again, tell the people who make Factkeep",
            ));
        }
        std::fs::remove_dir_all(to)
            .or_else(|error| if error.kind() == std::io::ErrorKind::NotFound { Ok(()) } else { Err(error) })
            .map_err(lost)?;
        std::fs::rename(&new, to).map_err(lost)
    }
}

/// With whose login the one runner of this Mac works, for all agents that were set up here. An agent that only sees asks
/// for no round, so admin keeps this when another one comes.
fn runs_as<'a>(mut all: impl Iterator<Item = &'a Key>, new: &Key) -> Key {
    all.find(|agent| agent.as_str() == ADMIN).unwrap_or(new).clone()
}

/// Lets macOS start the runner now and at each login, and says how to end that.
#[cfg(unix)]
fn start(launchctl: &Path, address: &str, agent: &Key, settings_file: &Path) -> Result<String, Problem> {
    let file = home()?.join(format!("Library/LaunchAgents/{LABEL}.plist"));
    let lost = |error: std::io::Error| failed(format!("{} cannot be written: {error}", file.display()));
    let own = std::env::current_exe().map_err(lost)?;
    let log = settings::folder()?.join("runner.log");
    let mut env = vec![("FACTKEEP_AGENT".to_owned(), agent.to_string())];
    env.extend(locate::variable("XDG_CONFIG_HOME")?.map(|folder| ("XDG_CONFIG_HOME".to_owned(), folder)));
    let words = ["--store", address, "runner", "--settings"].map(str::to_owned);
    let words: Vec<String> = [own.display().to_string()]
        .into_iter()
        .chain(words)
        .chain([settings_file.display().to_string()])
        .collect();
    settings::write_private(&file, plist(&words, &env, &log.display().to_string()).as_bytes())
        .map_err(lost)?;
    let person = format!("gui/{}", rustix::process::getuid().as_raw());
    let ask = |words: &[&str]| {
        let mut command = Command::new(launchctl);
        command.args(words).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        command.status().is_ok_and(|status| status.success())
    };
    let name = format!("{person}/{LABEL}");
    let shown = file.display().to_string();
    // One from an earlier setup ends first. There may be none.
    ask(&["bootout", &name]);
    let has_started = (0..5).any(|turn| {
        // macOS needs a moment to end the old one.
        std::thread::sleep(std::time::Duration::from_millis(400 * turn));
        ask(&["bootstrap", &person, &shown])
    });
    if !has_started {
        return Err(failed(format!(
            "macOS did not start the runner. Start it by hand, and leave that window open:\n  FACTKEEP_AGENT={agent} \
             factkeep --store {address} runner"
        )));
    }
    Ok(format!(
        "Its runner starts by itself when you log in on this Mac. The file for that is\n  {shown}\nTo end that:\n  \
         launchctl bootout {name}; rm '{shown}'"
    ))
}

#[cfg(not(unix))]
fn start(_: &Path, _: &str, _: &Key, _: &Path) -> Result<String, Problem> {
    Err(failed("only a Mac starts a runner by itself"))
}

/// What `launchd` reads. There is no key in it.
fn plist(words: &[String], env: &[(String, String)], log: &str) -> String {
    let safe = |text: &str| text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let words: String = words.iter().map(|word| format!("    <string>{}</string>\n", safe(word))).collect();
    let env: String = env
        .iter()
        .map(|(name, value)| format!("    <key>{name}</key>\n    <string>{}</string>\n", safe(value)))
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\">\n<dict>\n  <key>Label</key>\n  <string>{LABEL}</string>\n  \
         <key>ProgramArguments</key>\n  <array>\n{words}  </array>\n  <key>EnvironmentVariables</key>\n  <dict>\n{env}  \
         </dict>\n  <key>RunAtLoad</key>\n  <true/>\n  <key>KeepAlive</key>\n  <true/>\n  <key>ThrottleInterval</key>\n  \
         <integer>60</integer>\n  <key>StandardErrorPath</key>\n  <string>{}</string>\n</dict>\n</plist>\n",
        safe(log)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Scenario: built-in-agents: Another system
    #[test]
    fn another_system_hears_what_works_there() {
        assert_eq!(elsewhere("macos", "admin"), None);
        for system in ["linux", "windows"] {
            let why = elsewhere(system, "admin").unwrap();
            for part in ["only on a Mac", "Nothing was changed", "window of your own"] {
                assert!(why.contains(part), "{why}");
            }
        }
    }

    #[test]
    fn a_limit_is_typed_as_people_write_numbers() {
        for typed in ["2 million", "2,000,000", "2000000", "2_000_000", "2 000 000", "2Million"] {
            assert_eq!(number(typed), Some(2 * MILLION), "{typed}");
        }
        for typed in ["", "0", "many", "-5", "1.5 million", "9999999999999999999999", "2000 million"] {
            assert_eq!(number(typed), None, "{typed}");
        }
        assert_eq!((in_words(A_DAY), cost(A_DAY)), ("5 million".into(), "6 USD".into()));
        assert_eq!((in_words(800_000), cost(800_000)), ("800000".into(), "0.96 USD".into()));
        assert_eq!(cost(1), "0.01 USD");
    }

    #[test]
    fn the_harness_comes_from_one_host_only() {
        let lock: serde_json::Value = serde_json::from_str(text_of(DSH.1, LOCK)).unwrap();
        let packages = lock["packages"].as_object().unwrap();
        assert!(packages.len() > 1);
        for (name, package) in packages.iter().filter(|(name, _)| !name.is_empty()) {
            let from = package["resolved"].as_str().unwrap_or_default();
            assert!(from.starts_with(&format!("https://{FROM}/")), "{name}: {from}");
            assert!(package["integrity"].is_string(), "{name}");
        }
    }

    /// Scenario: built-in-agents: A second agent on the same Mac
    #[test]
    fn admin_keeps_the_runner_when_another_agent_comes() {
        let [admin, scout] = [ADMIN, "agents/scout"].map(|name| Key::parse(name).unwrap());
        assert_eq!(runs_as([&admin, &scout].into_iter(), &scout), admin);
        assert_eq!(runs_as([&scout].into_iter(), &scout), scout);
    }

    #[test]
    fn a_name_with_signs_stays_whole_in_the_file_of_macos() {
        let words = ["/a & b/factkeep".to_owned(), "runner".to_owned()];
        let file = plist(&words, &[("FACTKEEP_AGENT".into(), "agents/admin".into())], "/log");
        assert!(file.contains("<string>/a &amp; b/factkeep</string>\n    <string>runner</string>"), "{file}");
        assert!(file.contains("<key>FACTKEEP_AGENT</key>\n    <string>agents/admin</string>"), "{file}");
    }
}
