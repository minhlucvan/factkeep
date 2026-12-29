//! `factkeep folder`: keeps a folder of a person and the pages of a space in step.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::{Duration, Instant};

use clap::{Args, Subcommand};
use factkeep_app::{Address, AnyStore, Error, visible};
use factkeep_contract::{Author, Key, LeftOut, Version};
use factkeep_store_remote::{Client, RemoteStore};
use factkeep_sync::{How, Place, Round, look, root_of, round, rule_key, state_of, suggest};
use factkeep_team::files::{Files, Hash};
use factkeep_team::shapes::FolderRound;
use pollster::block_on;
use serde_json::{Value, json};

use crate::args::Dry;
use crate::locate::{self, Located, locate};
use crate::problem::Problem;
use crate::team::{Desktop, files_of, page_of};
use crate::window::{Window, is_removed};
use crate::{Said, settings, show};

/// How long `--watch` waits after each round, and at least so many times as long as the round took. So a large folder
/// never keeps the computer busy.
const PAUSE: Duration = Duration::from_secs(5);
const REST: u32 = 10;
/// How often a server hears of a folder in which nothing happens, so that its pages do not say that nobody looks.
const OFTEN: Duration = Duration::from_secs(5 * 60);
/// So many pages that are not in step can be named to a server.
const NAMED: usize = 1_000;
/// How many names of one kind are shown to a person. `--json` has all of them.
const SHOWN: usize = 20;
const LARGEST: u64 = 20 * 1024 * 1024;

#[derive(Debug, Subcommand)]
pub enum FolderCommand {
    /// Count what could come in from a folder, and say what never does. It sends nothing
    #[command(after_help = "Example: factkeep folder look ~/company")]
    Look {
        /// The folder of a person or a company
        folder: PathBuf,
    },
    /// Hand in what may come in. Nothing is sent before a person approved it
    #[command(after_help = "\
Example: factkeep folder suggest shop ~/company --part 'Notes=notes' --part 'Reports=reports' --out 'Notes/raw=raw data'
A program cannot know what is private. Leave out what is about private people, or ask the person.")]
    Suggest {
        /// A short name for the folder, from a-z, 0-9 and -
        name: String,
        /// The folder on this computer
        folder: PathBuf,
        /// A folder or file in it, and the key that its pages go below. Repeat for more. `.` is all of it
        #[arg(long, required = true, value_name = "PATH=KEY", value_parser = part)]
        part: Vec<(String, Key)>,
        /// What stays out inside a part, and why. Repeat for more
        #[arg(long, value_name = "PATH=WHY", value_parser = out)]
        out: Vec<LeftOut>,
        /// Excel, Word and PowerPoint files come in too. Update the program on the server and on each computer first
        #[arg(long)]
        office: bool,
    },
    /// Do one round: send what changed in the folder, and write what changed in the space
    #[command(after_help = "Example: factkeep folder sync shop --watch")]
    Sync(Sync),
    /// Say what is not in step. It changes nothing
    #[command(after_help = "Example: factkeep folder status shop")]
    Status {
        #[command(flatten)]
        which: Which,
    },
}

#[derive(Debug, Args)]
pub struct Which {
    /// The name of the folder
    name: String,
    /// Where it is on this computer. Only the first time
    folder: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct Sync {
    #[command(flatten)]
    which: Which,
    /// Go on, and look again every few seconds, until Ctrl-C
    #[arg(long, conflicts_with_all = ["gone", "changed", "anew", "run"])]
    watch: bool,
    /// So many are gone at once, and a person said that this is right. They go to the trash
    #[arg(long, value_name = "NUMBER")]
    gone: Option<usize>,
    /// So many files get another text from the space, and a person said that this is right
    #[arg(long, value_name = "NUMBER")]
    changed: Option<usize>,
    /// The server went back to a backup, and a person said that this folder may begin anew. Else it does nothing
    #[arg(long)]
    anew: bool,
    #[command(flatten)]
    dry: Dry,
}

/// Cuts at the last `=`, because a path can have one and a key cannot.
fn part(text: &str) -> Result<(String, Key), String> {
    let (path, key) = text.rsplit_once('=').ok_or("write the path, `=` and a key, such as Notes=notes")?;
    Ok((plain(path)?, Key::parse(key.trim_end_matches('/')).map_err(|error| error.to_string())?))
}

fn out(text: &str) -> Result<LeftOut, String> {
    let (path, why) =
        text.split_once('=').ok_or("write the path, `=` and the reason, such as raw=raw data")?;
    Ok(LeftOut { path: plain(path)?, why: why.into() })
}

/// The path as a rule has it. A shell adds `./` or a slash at the end.
fn plain(path: &str) -> Result<String, String> {
    let path = path.strip_prefix("./").unwrap_or(path).trim_end_matches('/');
    if path.is_empty() {
        Err("the path is empty: write `.` for the whole folder".into())
    } else {
        Ok(path.into())
    }
}

/// Tells the server after each round which pages are not the same as their file, so that every page can say it.
struct Teller {
    client: Client,
    folder: Key,
    /// What it heard last, and when.
    told: RefCell<Option<(FolderRound, Instant)>>,
    /// The version of the rule by which it wants to hear nothing. A server from before does not know the way at all.
    deaf: Cell<Option<Version>>,
    /// Whether the person knows already that it does not get through.
    is_said: Cell<bool>,
}

impl Teller {
    fn new(client: Client, folder: Key) -> Self {
        Self { client, folder, told: RefCell::default(), deaf: Cell::default(), is_said: Cell::default() }
    }

    /// Whatever goes wrong here, the round was good.
    fn tell(&self, round: &Round) {
        let Some(rule) = round.rule.filter(|rule| self.deaf.get() != Some(*rule)) else { return };
        let cut = round.apart.len() + round.kept_back.len() + round.not_approved.len() > NAMED;
        let named = |keys: Vec<&Key>| if cut { Vec::new() } else { keys.into_iter().cloned().collect() };
        let new = FolderRound {
            folder: self.folder.clone(),
            rule,
            upto: round.upto,
            apart: named(round.apart.iter().collect()),
            kept_back: named(round.kept_back.values().collect()),
            not_approved: named(round.not_approved.values().collect()),
            cut,
        };
        let is_known =
            self.told.borrow().as_ref().is_some_and(|(told, at)| *told == new && at.elapsed() < OFTEN);
        if is_known {
            return;
        }
        match self.client.tell::<_, Value>("/v1/do/folder.round", &new) {
            Ok(_) => {
                self.told.replace(Some((new, Instant::now())));
                self.is_said.set(false);
            }
            Err(refusal) if ["not_found", "unknown_name"].contains(&&*refusal.code) => {
                self.deaf.set(Some(rule))
            }
            Err(refusal) => {
                if !self.is_said.replace(true) {
                    eprintln!(
                        "factkeep: the round is good all the same, but the pages cannot say so: {}",
                        visible(&refusal.message)
                    );
                }
            }
        }
    }
}

/// The space on the other side.
struct Space {
    store: AnyStore,
    /// Nobody is there to be told if the store is on this computer.
    teller: Option<Teller>,
    shelf: Shelf,
    /// A text that no other space has.
    space: String,
    /// The address of the app, if this is on a server. It ends with a slash.
    app: Option<String>,
    /// Who writes there. On a server the login says it.
    by: Author,
}

/// Where files are that are too large for a store.
enum Shelf {
    There(Client),
    Here(PathBuf),
}

/// Takes bytes in, up to a limit. A server can send more than it said.
struct Up {
    bytes: Vec<u8>,
    most: u64,
}

impl Write for Up {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if (self.bytes.len() + bytes.len()) as u64 > self.most {
            return Err(std::io::Error::other("it is larger than it may be"));
        }
        self.bytes.extend(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl factkeep_sync::Files for Shelf {
    fn put(&self, sha256: &str, mut bytes: &[u8]) -> Result<(), String> {
        match self {
            Self::There(client) => {
                if client.has_file(sha256).map_err(|refusal| refusal.message)? {
                    return Ok(());
                }
                let size = bytes.len() as u64;
                client.send_file(sha256, size, &mut bytes).map_err(|refusal| refusal.message)
            }
            Self::Here(folder) => {
                let hash: Hash = sha256.parse().map_err(|error| format!("{error}"))?;
                let files = Files::open(folder).map_err(|error| error.to_string())?;
                files.put(&mut bytes, Some(&hash), LARGEST).map(drop).map_err(|error| error.to_string())
            }
        }
    }

    fn get(&self, sha256: &str, most: u64) -> Result<Vec<u8>, String> {
        let hash: Hash = sha256.parse().map_err(|error| format!("{error}"))?;
        match self {
            Self::There(client) => {
                let mut up = Up { bytes: Vec::new(), most };
                client.fetch_file(sha256, &mut up).map_err(|refusal| refusal.message)?;
                Ok(up.bytes)
            }
            Self::Here(folder) => {
                let found = Files::seen(folder).get(&hash).map_err(|error| error.to_string())?;
                let (file, _) = found.ok_or("it is not there")?;
                let mut bytes = Vec::new();
                file.take(most).read_to_end(&mut bytes).map_err(|error| error.to_string())?;
                Ok(bytes)
            }
        }
    }
}

fn space(name: &str, desktop: &Desktop) -> Result<Space, Problem> {
    // Before a wrong name goes anywhere.
    let rule = rule_key(name).map_err(problem)?;
    let Desktop { here, typed, author, clock } = desktop;
    let Located { address, .. } = locate(typed.as_deref(), here)?;
    let Address::Remote(server) = &address else {
        let shelf = files_of(&address).ok_or_else(|| {
            Error::Address("`memory://` forgets every page when the command ends: use another store".into())
        })?;
        let store = AnyStore::open(&address, clock.clone())?;
        return Ok(Space {
            store,
            teller: None,
            shelf: Shelf::Here(shelf),
            space: address.to_string(),
            app: None,
            by: author.clone(),
        });
    };
    // A copy of its own, so that a task that the agent works on elsewhere does not hold the folder to its scope.
    let client = || locate::client(server, typed.as_deref(), here, author, &format!("folder-{name}"));
    let (client, shelf, teller) = (client()?.0, client()?.0, client()?.0);
    let me: Value = client.get("/v1/me")?;
    let word = |name: &str| me[name].as_str().unwrap_or_default().to_owned();
    let login = word("name");
    if !login.starts_with("agents/") {
        return Err(Problem::new(
            "no_agent",
            format!(
                "a version from a folder never names a person as its writer, and this is the login of {login}: \
                 run `factkeep login --as agents/folder`, and then this again with FACTKEEP_AGENT=agents/folder"
            ),
        ));
    }
    // The same space also answers without its name in the address, if the key opens it.
    let workspace = word("workspace");
    let at = server.strip_suffix(&format!("/s/{workspace}")).unwrap_or(server);
    Ok(Space {
        store: AnyStore::Remote(RemoteStore::new(client)),
        teller: Some(Teller::new(teller, rule)),
        shelf: Shelf::There(shelf),
        space: format!("{at} {workspace}"),
        app: Some(format!("{server}/")),
        by: Author { agent: Some(login), person: None, ..author.clone() },
    })
}

fn problem(error: factkeep_sync::Error) -> Problem {
    use factkeep_sync::Error as E;
    match error {
        E::Store(error) => Error::Store(error).into(),
        E::NotApproved(message) => Problem::new("not_approved", message),
        E::NotKeeper(message) => Problem::new("no_agent", message),
        E::Disk { .. } => Problem::new("disk", error.to_string()),
        E::Files(_) | E::Wrong(_) => Problem::new("folder", error.to_string()),
    }
}

pub fn folder(command: &FolderCommand, desktop: &Desktop, json: bool) -> Result<Said, Problem> {
    match command {
        FolderCommand::Look { folder } => look_at(&desktop.here.join(folder)),
        FolderCommand::Suggest { name, folder, part, out, office } => {
            hand_in(name, &desktop.here.join(folder), part, out, *office, desktop)
        }
        FolderCommand::Sync(asked) => {
            let job = Job::new(&asked.which, desktop)?;
            if asked.watch {
                return job.watch(json);
            }
            let Sync { gone, changed, anew, dry: Dry { run: dry, .. }, .. } = *asked;
            job.round(dry, gone, changed, anew).map(|round| job.said(&round, dry))
        }
        FolderCommand::Status { which } => {
            let job = Job::new(which, desktop)?;
            job.round(true, None, None, false).map(|round| job.said(&round, true))
        }
    }
}

fn look_at(folder: &Path) -> Result<Said, Problem> {
    let state = tempfile::tempdir().map_err(|error| Problem::new("disk", error.to_string()))?;
    let seen = look(folder, state.path()).map_err(problem)?;
    let parts = seen.parts().map_err(problem)?;
    let mut text = format!("{} could come in:\n", files(seen.files.len()));
    for part in &parts {
        text += &format!("  {} to {}: {}\n", quoted(&part.path), part.to, files(part.files as usize));
    }
    if seen.has_folders_side_by_side() {
        text += "A page moves only inside its part. If notes shall move between two of these folders, such as from an inbox \
                 to a project, name one part that holds both: `--part '.=wiki'` is the whole folder, and `--out \
                 'PATH=WHY'` leaves something out\n";
    }
    let only_in = seen.only_in.iter().map(|path| visible(path));
    text += &list(
        "These are never written from a page, because they give orders to agents, run or set something",
        only_in,
    );
    let held = seen.held.iter().map(|(path, why)| format!("{}: {}", visible(path), visible(why)));
    text += &list("These stay here", held);
    text += "A program cannot know what is private: leave out what is about private people, or ask the person.\nThen \
             hand in what may come in with `factkeep folder suggest`. A person must approve it.\n";
    let json = json!({"files": seen.files, "parts": parts, "only_in": seen.only_in, "held": seen.held});
    Ok(Said::new(text, json))
}

fn hand_in(
    name: &str,
    folder: &Path,
    parts: &[(String, Key)],
    out: &[LeftOut],
    office: bool,
    desktop: &Desktop,
) -> Result<Said, Problem> {
    let side = space(name, desktop)?;
    let state = state_of(&settings::folder()?, &side.space, name).map_err(problem)?;
    let place = Place { name, root: folder, state: &state, space: &side.space };
    let suggested = suggest(&side.store, &place, parts.to_vec(), out.to_vec(), office, side.by.clone());
    let (version, rule, look) = block_on(suggested).map_err(problem)?;
    let key = rule_key(name).map_err(problem)?;
    let mut text = format!("{key} version {} names {}:\n", version.0, files(look.files.len()));
    for part in &rule.parts {
        text += &format!("  {} to {}: {}\n", quoted(&part.path), part.to, files(part.files as usize));
    }
    for out in &rule.out {
        text += &format!("  {} stays here: {}\n", quoted(&out.path), visible(&out.why));
    }
    if rule.office {
        text += "  Excel, Word and PowerPoint files come in too. They go one way: a change in the space never reaches the \
                 file\n";
    }
    text += &format!("  {} keeps it in step, and nobody else may\n", rule.kept_by);
    let held = look.held.iter().map(|(path, why)| format!("{}: {}", visible(path), visible(why)));
    text += &list("These stay here too", held);
    let page = side.app.as_deref().and_then(|app| page_of(app, &key));
    text += &match &page {
        Some(page) => format!("Nothing was sent. A person reads it, and says yes or no, at {page}\n"),
        None => format!(
            "Nothing was sent. Ask a person to approve it with `factkeep approve {key} --saw {}`\n",
            version.0
        ),
    };
    text += &format!("After the yes: factkeep folder sync {name}\n");
    let mut json =
        json!({"key": key, "version": version, "rule": rule, "held": look.held, "only_in": look.only_in});
    if let Some(page) = page {
        json["page"] = page.into();
    }
    Ok(Said::new(text, json))
}

struct Job<'a> {
    name: &'a str,
    desktop: &'a Desktop,
    side: Space,
    root: PathBuf,
    state: PathBuf,
}

impl<'a> Job<'a> {
    fn new(which: &'a Which, desktop: &'a Desktop) -> Result<Self, Problem> {
        let name = &*which.name;
        let side = space(name, desktop)?;
        let state = state_of(&settings::folder()?, &side.space, name).map_err(problem)?;
        let root = match &which.folder {
            Some(folder) => desktop.here.join(folder),
            None => root_of(&state).map_err(problem)?.ok_or_else(|| {
                Problem::new(
                    "folder",
                    format!("this computer does not know where `{name}` is: write its folder after the name"),
                )
            })?,
        };
        Ok(Self { name, desktop, side, root, state })
    }

    fn round(
        &self,
        dry: bool,
        gone: Option<usize>,
        changed: Option<usize>,
        anew: bool,
    ) -> Result<Round, Problem> {
        let place = Place { name: self.name, root: &self.root, state: &self.state, space: &self.side.space };
        let how = How { now: (self.desktop.clock)(), dry, gone, changed, anew };
        let done = round(&self.side.store, &self.side.shelf, &place, &self.side.by, how);
        let round = block_on(done).map_err(problem)?;
        if let Some(teller) = self.side.teller.as_ref().filter(|_| !dry) {
            teller.tell(&round);
        }
        Ok(round)
    }

    /// Goes on until it is stopped. Whatever is wrong is said once, and the next round tries again.
    fn watch(&self, json: bool) -> Result<Said, Problem> {
        // Only one that an agent started for its window ends with it. A person may close the terminal.
        let window = Window::around();
        let mut begun = Instant::now();
        let mut last = self.round(false, None, None, false)?;
        let mut trouble: Option<String> = None;
        let is_open = Cell::new(true);
        let show = |round: &Round| {
            let said = self.said(round, false);
            let text = if json { show::json(&said.json) } else { said.text };
            let mut out = std::io::stdout().lock();
            is_open.set(out.write_all(text.as_bytes()).and_then(|()| out.flush()).is_ok());
        };
        show(&last);
        while is_open.get() {
            sleep(PAUSE.max(begun.elapsed() * REST));
            if window.as_ref().is_some_and(|window| window.is_gone() || is_removed(&self.desktop.here)) {
                break;
            }
            begun = Instant::now();
            match self.round(false, None, None, false) {
                Ok(round) => {
                    let is_other =
                        (&round.waits, &round.suggested, &round.held, round.rule, round.rule_waiting)
                            != (&last.waits, &last.suggested, &last.held, last.rule, last.rule_waiting);
                    let is_well_again = trouble.take().is_some();
                    let is_other = is_other || round.went_back != last.went_back;
                    if round.is_news() || is_other || is_well_again {
                        show(&round);
                    }
                    last = round;
                }
                Err(problem) => {
                    if trouble.as_ref() != Some(&problem.message) {
                        eprintln!("factkeep: {}", visible(&problem.message));
                    }
                    trouble = Some(problem.message);
                }
            }
        }
        // Nobody listens any more.
        Ok(Said::new(String::new(), Value::Null))
    }

    fn said(&self, round: &Round, asked_dry: bool) -> Said {
        let mut text = String::new();
        if round.went_back {
            text += "The space is not where this folder left it: the server went back to a backup, or was set up again. \
                     Nothing was changed, here or there. A first round would do this:\n";
        }
        let dry = asked_dry || round.went_back;
        for (paths, done, would) in [
            (&round.sent, "Sent", "Would send"),
            (&round.written, "Wrote", "Would write"),
            (&round.joined, "Joined the changes of both sides in", "Would join the changes of both sides in"),
            (&round.pages_away, "Moved to the trash of the space", "Would move to the trash of the space"),
            (
                &round.files_away,
                "Moved to the trash of this computer",
                "Would move to the trash of this computer",
            ),
        ] {
            let title = format!("{} {}", if dry { would } else { done }, files(paths.len()));
            text += &list(&title, paths.iter().map(|path| visible(path)));
        }
        let title = format!(
            "{} {} along with",
            if dry { "Would move" } else { "Moved" },
            files(round.files_moved.len())
        );
        let moved = round.files_moved.iter().map(|(from, to)| format!("{} → {}", visible(from), visible(to)));
        text += &list(&format!("{title} their pages"), moved);
        text += &if round.went_back {
            format!("{} the same as the page\n", files(round.in_step))
        } else {
            format!("{} in step\n", files(round.in_step))
        };
        let trash = visible(&self.state.join("trash").display().to_string());
        if !round.files_away.is_empty() && !dry {
            text += &format!("The trash of this computer is {trash}. Nothing in it is ever deleted\n");
        }
        if !round.saved.is_empty() {
            text += &format!("A round was stopped before. A text that it had in its hands is in {trash}\n");
        }
        let waits = round.waits.iter().map(|one| match &one.key {
            Some(key) if key.as_str() != one.path => {
                format!("{} (page {key}): {}", visible(&one.path), visible(&one.why))
            }
            _ => format!("{}: {}", visible(&one.path), visible(&one.why)),
        });
        text += &list("Look at these", waits);
        let suggested =
            round.suggested.iter().map(|(path, key)| format!("{}: factkeep get {key}", visible(path)));
        text += &list(
            "The page changed, and this file is never written. Copy the text if it is right",
            suggested,
        );
        let stands = |(path, key): (&String, &Key)| format!("{} (page {key})", visible(path));
        text += &list(
            "These files have the approved text, and a newer one waits for a yes or got a no",
            round.kept_back.iter().map(stands),
        );
        text += &list("These files have a text that nobody approved", round.not_approved.iter().map(stands));
        let held = round.held.iter().map(|(path, why)| format!("{}: {}", visible(path), visible(why)));
        text += &list("These stay here", held);
        text += &list(
            "These changed meanwhile. The next round looks again",
            round.again.iter().map(|path| visible(path)),
        );
        if let Some(version) = round.rule_waiting {
            text += &format!(
                "A newer rule waits for a person: version {} of sys/folders/{}. Until then the old one counts\n",
                version.0, self.name
            );
        }
        if round.went_back {
            text += &format!(
                "If a person says that this is right: `factkeep folder sync {} --anew`. Where a file and its page \
                 differ, both stay as they are\n",
                self.name
            );
        }
        let waits = round.waits.iter().map(|one| json!({"path": one.path, "key": one.key, "why": one.why}));
        let suggested = round.suggested.iter().map(|(path, key)| json!({"path": path, "key": key}));
        let stand = |pages: &BTreeMap<String, Key>| -> Vec<Value> {
            pages.iter().map(|(path, key)| json!({"path": path, "key": key})).collect()
        };
        let json = json!({
            "folder": self.root, "dry_run": asked_dry, "went_back": round.went_back, "rule": round.rule, "rule_waiting": round.rule_waiting,
            "sent": round.sent, "written": round.written, "joined": round.joined,
            "pages_away": round.pages_away, "files_away": round.files_away,
            "files_moved": round.files_moved, "saved": round.saved,
            "in_step": round.in_step, "waits": waits.collect::<Vec<_>>(), "many_gone": round.many_gone,
            "many_changed": round.many_changed,
            "suggested": suggested.collect::<Vec<_>>(), "held": round.held,
            "kept_back": stand(&round.kept_back), "not_approved": stand(&round.not_approved), "again": round.again,
        });
        Said { found_problems: round.went_back || !round.waits.is_empty(), ..Said::new(text, json) }
    }
}

fn files(count: usize) -> String {
    if count == 1 { "1 file".into() } else { format!("{count} files") }
}

fn quoted(path: &str) -> String {
    if path == "." { "all of it".into() } else { format!("`{}`", visible(path)) }
}

/// A title and the first names below it. Nothing if there are none.
fn list(title: &str, lines: impl ExactSizeIterator<Item = String>) -> String {
    let count = lines.len();
    if count == 0 {
        return String::new();
    }
    let mut text = format!("{title}:\n");
    for line in lines.take(SHOWN) {
        text += &format!("  {line}\n");
    }
    if count > SHOWN {
        text += &format!("  and {} more: --json has all of them\n", count - SHOWN);
    }
    text
}
