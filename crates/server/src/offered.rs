//! The agents that come with the program, how a person takes one, and the one yes with which it begins.

use std::collections::BTreeMap;

use axum::http::StatusCode;
use factkeep_app::{from_toml, with_settings, without_setting};
use factkeep_contract::{Act, Artifact, At, Body, FileRef, Key, Record, Review, Seat, Sees, Version};
use factkeep_review::OnlyPeople;
use factkeep_team::files::Hash;
use factkeep_team::shapes::{BoardAsk, Judge, Made, Push, Query, Stage, Uses};
use factkeep_team::{approved_version, folder_of};
use pollster::block_on;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::Server;
use crate::app::may_review;
use crate::caller::Caller;
use crate::desktop::{Shown, StartState};
use crate::refused::Refused;
use crate::routes::may_write;
use crate::seed;

/// The files of a folder, by their names in it.
pub type Texts = &'static [(&'static str, &'static str)];

const HANDBOOK: &str = "AGENTS.md";
const ADMIN: &str = "agents/admin";
/// What admin does at once after the first yes. Its round comes each morning, and nobody waits for the next one.
const FIRST: (&str, &str, &str) = ("plugins/care/round", "What needs care in this space?", "first-round");

/// A bundle that comes with the program: its key and its files.
pub type Brought = (&'static str, Texts);

/// What runs an agent whose settings name nothing else.
pub const DSH: Brought = (
    "plugins/dsh",
    &[
        ("package-lock.json", include_str!("../../../kits/dsh/dsh/package-lock.json")),
        ("package.json", include_str!("../../../kits/dsh/dsh/package.json")),
        ("plugin.toml", include_str!("../../../kits/dsh/dsh/plugin.toml")),
    ],
);
/// All that can run an agent and comes with the program.
const HARNESSES: [Brought; 1] = [DSH];
/// The round of admin.
pub const CARE: Brought = (
    "plugins/care",
    &[
        ("plugin.toml", include_str!("../../../kits/space-admin/care/plugin.toml")),
        ("round.md", include_str!("../../../kits/space-admin/care/round.md")),
    ],
);

/// An agent that comes with the program.
#[derive(Debug, Serialize)]
pub struct Offer {
    /// What it is called, unless a person gives it another name.
    pub name: &'static str,
    /// What it does, in one line.
    pub about: &'static str,
    /// The files of its folder.
    #[serde(skip)]
    pub files: Texts,
}

/// All of them, with the one that each space begins with first.
pub const OFFERS: [Offer; 4] = [
    Offer {
        name: "admin",
        about: "Looks through the space each morning, says what needs care, and suggests small repairs",
        files: &[
            (HANDBOOK, include_str!("../../../kits/space-admin/admin/AGENTS.md")),
            (Seat::FILE, include_str!("../../../kits/space-admin/admin/agent.toml")),
            ("skills/learn/SKILL.md", include_str!("../../../kits/space-admin/admin/skills/learn/SKILL.md")),
            ("skills/look/SKILL.md", include_str!("../../../kits/space-admin/admin/skills/look/SKILL.md")),
            ("skills/look/look.mjs", include_str!("../../../kits/space-admin/admin/skills/look/look.mjs")),
            ("skills/mend/SKILL.md", include_str!("../../../kits/space-admin/admin/skills/mend/SKILL.md")),
        ],
    },
    Offer {
        name: "researcher",
        about: "Finds answers in the space, and names the pages that they rest on. It changes nothing",
        files: &[
            (HANDBOOK, include_str!("offered/researcher/AGENTS.md")),
            (Seat::FILE, include_str!("offered/researcher/agent.toml")),
        ],
    },
    Offer {
        name: "writer",
        about: "Writes and corrects pages and reports from what is known here",
        files: &[
            (HANDBOOK, include_str!("offered/writer/AGENTS.md")),
            (Seat::FILE, include_str!("offered/writer/agent.toml")),
        ],
    },
    Offer {
        name: "builder",
        about: "Works on code and files in its own folder, and hands in what it made",
        files: &[
            (HANDBOOK, include_str!("offered/builder/AGENTS.md")),
            (Seat::FILE, include_str!("offered/builder/agent.toml")),
        ],
    },
];

/// The one with this name, or which ones there are.
pub fn offer(name: &str) -> Result<&'static Offer, String> {
    OFFERS.iter().find(|offer| offer.name == name).ok_or_else(|| {
        let all: Vec<_> = OFFERS.iter().map(|offer| offer.name).collect();
        format!("no agent `{name}` comes with this program: take one of {}", all.join(", "))
    })
}

impl Offer {
    fn text(&self, file: &str) -> Option<&'static str> {
        self.files.iter().find(|(name, _)| *name == file).map(|(_, text)| *text)
    }

    /// Its files for an agent with this name, which stands at the top of its handbook.
    pub fn named(&self, name: &str) -> BTreeMap<&'static str, String> {
        let own = |(file, text): &(&'static str, &'static str)| {
            let text = match text.split_once('\n') {
                Some((_, rest)) if *file == HANDBOOK => format!("# {name}\n{rest}"),
                _ => (*text).to_owned(),
            };
            (*file, text)
        };
        self.files.iter().map(own).collect()
    }
}

/// `agent.toml` with another way to run it. All else in it stays, also the remarks.
fn that_runs(text: &str, runs: Option<&str>) -> Result<String, String> {
    let mut changes = BTreeMap::from([("window", json!(runs.is_none()))]);
    if let Some(bundle) = runs {
        changes.insert("runs", json!(bundle));
    }
    let text = with_settings(text, &changes)?;
    if runs.is_some() { Ok(text) } else { without_setting(&text, "runs") }
}

/// What these settings name to run the agent, if they name something. They are read as the team reads them.
fn named_in(text: &str) -> Result<Option<String>, String> {
    let seat: Seat = from_toml(text).map_err(|why| format!("`{}` cannot be read: {why}", Seat::FILE))?;
    Ok(seat.runs.map(|bundle| bundle.to_string()))
}

/// What runs an agent: what a person chose or its settings name, or else what its offer names, or else [`DSH`]. One that did not come with
/// the program is refused, because then somebody has to read it first.
pub fn harness_of(agent: &str, named: Option<&str>) -> Result<Brought, String> {
    let of_offer = || {
        let offer = offer(agent.strip_prefix("agents/")?).ok()?;
        named_in(offer.text(Seat::FILE)?).ok()?
    };
    let wanted = named.map(str::to_owned).or_else(of_offer).unwrap_or_else(|| DSH.0.to_owned());
    HARNESSES.into_iter().find(|(key, _)| *key == wanted).ok_or_else(|| {
        format!(
            "`{wanted}` runs `{agent}` and did not come with this program: set it up as its own guide says"
        )
    })
}

/// What is stored under a key, and the version of it that a person said yes to.
struct Stored {
    versions: Vec<Record>,
    approved: Option<Version>,
}

impl Stored {
    fn read(caller: &Caller, key: &Key) -> Result<Self, Refused> {
        let both = [key.clone(), Review::decision_key(key)];
        let mut found = caller.store().read_history(&both, At::Latest)?;
        let decisions = found.pop().unwrap_or_default();
        let versions = found.pop().unwrap_or_default();
        Ok(Self { approved: approved_version(&versions, &decisions), versions })
    }

    fn newest(&self) -> Option<Version> {
        self.versions.last().map(|record| record.version)
    }

    fn files(&self) -> BTreeMap<String, FileRef> {
        self.versions.last().and_then(|record| folder_of(&record.fact.value)).unwrap_or_default()
    }

    /// The files that a person said yes to.
    fn approved_files(&self) -> BTreeMap<String, FileRef> {
        let approved = self.versions.iter().find(|record| Some(record.version) == self.approved);
        approved.and_then(|record| folder_of(&record.fact.value)).unwrap_or_default()
    }
}

fn keep(caller: &Caller, text: &str) -> Result<FileRef, Refused> {
    let hash = Hash::of(text.as_bytes());
    let kept = caller.workspace.files.put(&mut text.as_bytes(), Some(&hash), text.len() as u64)?;
    Ok(FileRef { sha256: kept.sha256.to_string(), size: kept.size })
}

fn text_of(caller: &Caller, file: &FileRef) -> Result<String, Refused> {
    let bytes = caller.workspace.files.small(&file.sha256).map_err(Refused::invalid)?;
    String::from_utf8(bytes).map_err(|_| Refused::invalid("a file of this agent is no text"))
}

/// Writes a folder on top of the version that was read.
fn write(
    caller: &Caller,
    key: &Key,
    saw: Option<Version>,
    files: BTreeMap<String, FileRef>,
) -> Result<Version, Refused> {
    let title = key.as_str().rsplit('/').next().unwrap_or_default().to_owned();
    let artifact = Artifact {
        title,
        body: Body::Folder(files),
        cites: Vec::new(),
        from_file: None,
        trashed: false,
        asks: None,
    };
    let push = Push {
        held: None,
        used: Vec::new(),
        artifacts: vec![Made { key: key.clone(), saw, artifact: artifact.to_value() }],
        edits: Vec::new(),
        rests_on: std::collections::BTreeMap::new(),
        facts: Vec::new(),
        done: false,
        note: String::new(),
        stays: BTreeMap::new(),
        next: Vec::new(),
        words: None,
        order: None,
        seen: Vec::new(),
        dry_run: false,
    };
    let made = block_on(caller.workspace.team.push(&caller.who, &push))?;
    let page = made.written.into_iter().next();
    page.map(|page| page.version).ok_or_else(|| Refused::invalid("nothing was written: try again"))
}

fn approve(caller: &Caller, key: &Key, saw: Version) -> Result<(), Refused> {
    let judge = Judge {
        key: key.clone(),
        saw,
        act: Act::Approve,
        text: String::new(),
        at: None,
        unmoved: Vec::new(),
        place: None,
        leave: false,
    };
    block_on(caller.workspace.team.review(&caller.who, &judge))?;
    Ok(())
}

/// Writes it if it is new, and says yes to it if nobody did.
fn settle(
    caller: &Caller,
    key: &Key,
    stored: &Stored,
    files: BTreeMap<String, FileRef>,
) -> Result<(), Refused> {
    let version = if stored.newest().is_some() && stored.files() == files {
        stored.newest()
    } else {
        Some(write(caller, key, stored.newest(), files)?)
    };
    match version {
        Some(version) if stored.approved != Some(version) => approve(caller, key, version),
        _ => Ok(()),
    }
}

/// The bundle as the program brings it. One that a person approved here before stays as it is.
fn settle_bundle(caller: &Caller, (key, texts): Brought) -> Result<(), Refused> {
    let key = own_key(key)?;
    let stored = Stored::read(caller, &key)?;
    if stored.approved.is_some() {
        return Ok(());
    }
    let files = texts.iter().map(|(name, text)| Ok(((*name).to_owned(), keep(caller, text)?)));
    let files = files.collect::<Result<_, Refused>>()?;
    settle(caller, &key, &stored, files)
}

fn own_key(key: &str) -> Result<Key, Refused> {
    Key::parse(key).map_err(|error| Refused::invalid(error.to_string()))
}

/// A plugin that comes with the program and that a person can take by itself.
struct PluginOffer {
    brought: Brought,
    title: &'static str,
    about: &'static str,
}

const PLUGINS: [PluginOffer; 2] = [
    PluginOffer {
        brought: DSH,
        title: "DeepSeek Harness",
        about: "Runs agents that work by themselves, behind a wall on a Mac of yours",
    },
    PluginOffer {
        brought: CARE,
        title: "Morning round",
        about: "Asks admin each morning what needs care in this space",
    },
];

/// The agents and the plugins that come with the program.
#[derive(JsonSchema, Serialize)]
pub(crate) struct OfferList {
    offers: Vec<OfferShown>,
    plugins: Vec<PluginShown>,
}

/// A plugin that a person can take.
#[derive(JsonSchema, Serialize)]
pub(crate) struct PluginShown {
    /// Where it stands once it was taken, such as `plugins/care`.
    key: &'static str,
    /// What people call it.
    title: &'static str,
    /// What it does, in one line.
    about: &'static str,
    /// The names of its files.
    files: Vec<&'static str>,
}

/// An agent that a person can take.
#[derive(JsonSchema, Serialize)]
pub(crate) struct OfferShown {
    name: &'static str,
    /// What it does, in one line.
    about: &'static str,
    handbook: &'static str,
    /// Whether it may write. Without it, it only reads and answers.
    writes: bool,
}

/// What comes with the program, each with its handbook.
pub(crate) fn look() -> OfferList {
    let all = OFFERS.iter().map(|offer| {
        let handbook = offer.text(HANDBOOK).unwrap_or_default();
        let seat = offer.text(Seat::FILE).and_then(|text| from_toml::<Seat>(text).ok()).unwrap_or_default();
        OfferShown { name: offer.name, about: offer.about, handbook, writes: seat.place == Sees::Writes }
    });
    let plugins = PLUGINS.iter().map(|one| PluginShown {
        key: one.brought.0,
        title: one.title,
        about: one.about,
        files: one.brought.1.iter().map(|(name, _)| *name).collect(),
    });
    OfferList { offers: all.collect(), plugins: plugins.collect() }
}

/// Which one to take, and what it is called here.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct TakeOffer {
    /// Its name in the list of offers, or the key of a plugin there.
    offer: String,
    /// Such as `scout`, which means `agents/scout`. Without it, the name of the offer. A plugin keeps its key.
    #[serde(default)]
    name: Option<String>,
}

/// The new agent or plugin, which waits for a yes.
#[derive(JsonSchema, Serialize)]
pub(crate) struct TookOffer {
    key: Key,
    version: Version,
}

/// Writes the handbook of a new agent. It waits for a yes like any other.
pub(crate) fn take(
    caller: &Caller,
    TakeOffer { offer: wanted, name }: &TakeOffer,
) -> Result<TookOffer, Refused> {
    may_write(&caller.who)?;
    if let Some(plugin) = PLUGINS.iter().find(|one| one.brought.0 == wanted) {
        return take_plugin(caller, plugin.brought, name.as_deref());
    }
    let offer = offer(wanted).map_err(Refused::invalid)?;
    let name = name.as_deref().unwrap_or(offer.name).trim().trim_start_matches("agents/");
    let key = own_key(&format!("agents/{name}"))?;
    caller.must_see(&key)?;
    if !Stored::read(caller, &key)?.versions.is_empty() {
        let help = format!(
            "there is an agent `{key}` already, and its handbook stays as it is: choose another name"
        );
        return Err(Refused::new(StatusCode::CONFLICT, "exists", help));
    }
    let files = offer.named(name).into_iter().map(|(file, text)| Ok((file.to_owned(), keep(caller, &text)?)));
    let version = write(caller, &key, None, files.collect::<Result<_, Refused>>()?)?;
    Ok(TookOffer { key, version })
}

/// Writes the files of a plugin. Nobody said yes to them by that.
fn take_plugin(caller: &Caller, (key, texts): Brought, name: Option<&str>) -> Result<TookOffer, Refused> {
    if name.is_some() {
        return Err(Refused::invalid(format!("`{key}` keeps its key, so leave `name` out")));
    }
    let key = own_key(key)?;
    caller.must_see(&key)?;
    if !Stored::read(caller, &key)?.versions.is_empty() {
        let help =
            format!("`{key}` is in this space already, and stays as it is: open it to see its versions");
        return Err(Refused::new(StatusCode::CONFLICT, "exists", help));
    }
    let files = texts.iter().map(|(file, text)| Ok(((*file).to_owned(), keep(caller, text)?)));
    let version = write(caller, &key, None, files.collect::<Result<_, Refused>>()?)?;
    Ok(TookOffer { key, version })
}

/// An agent, and the version of its folder that the person read.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct BeginAgent {
    agent: Key,
    /// The version of its folder that you read.
    saw: Version,
    /// The bundle that shall run it, such as `plugins/dsh`. Without it, what its settings or its offer name.
    #[serde(default)]
    with: Option<String>,
}

/// The same, for an agent that goes into a window.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct OpenAgent {
    agent: Key,
    /// The version of its folder that you read.
    saw: Version,
}

/// The agent that this was about.
#[derive(JsonSchema, Serialize)]
pub(crate) struct ThisAgent {
    agent: Key,
}

/// Whose setup to look at.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct SetupAsk {
    /// The agent.
    agent: Key,
}

/// How far the setup of an agent is.
#[derive(JsonSchema, Serialize)]
pub(crate) struct AgentSetup {
    agent: Key,
    /// The newest version of its folder.
    version: Option<Version>,
    /// The version that a person said yes to.
    approved: Option<Version>,
    /// Whether it works by itself, and not in a window.
    runs: bool,
    /// Whether it is or will be Built-in: run by the DeepSeek Harness. Admin is Built-in before its first yes, and
    /// a folder without a harness that a person put into a window is not.
    builtin: bool,
    /// Its handbook as it is after a yes.
    handbook: Option<String>,
    /// The other files that a yes covers and that nobody approved yet, if they did not come with the program. What runs the
    /// agent is not among them, because the yes itself says that.
    beside: Vec<String>,
    /// The computer that is ready for it.
    computer: Option<String>,
    /// What it may use there. Nothing until that computer tells it.
    uses: Option<Uses>,
    /// Whether a desktop app of this server is here to start a built-in agent.
    desktop: bool,
    /// The last fixed request for this agent that the desktop app carries out, or what became of it.
    start: Option<StartState>,
}

/// How far the setup of an agent is, for the page that follows it: what its computer told, and what a yes would be to.
pub(crate) fn setup(
    server: &Server,
    caller: &Caller,
    SetupAsk { agent }: &SetupAsk,
) -> Result<AgentSetup, Refused> {
    caller.must_see(agent)?;
    let stored = Stored::read(caller, agent)?;
    let files = stored.files();
    let seat = files.get(Seat::FILE).map(|file| text_of(caller, file)).transpose()?.unwrap_or_default();
    let named = named_in(&seat).map_err(Refused::invalid)?;
    let runs = named.is_some();
    // Before the first yes a seed folder of admin has no harness, but admin becomes the built-in agent at that yes.
    // An admin whose settings a person changed to work in a window is no longer that seed, and stays in its window.
    let builtin = match named.as_deref() {
        Some(key) => key == DSH.0,
        None => agent.as_str() == ADMIN && is_from_us(&files, Seat::FILE),
    };
    let workspace = &caller.key.workspace;
    let now = server.clock()();
    let work = server.works.of(workspace, agent, now);
    Ok(AgentSetup {
        agent: agent.clone(),
        version: stored.newest(),
        approved: stored.approved,
        runs,
        builtin,
        handbook: handbook(caller, agent, &files)?,
        beside: beside(caller, agent, &stored, &files)?,
        computer: work.computer,
        uses: work.uses,
        desktop: server.desks.present(workspace, now),
        start: server.desks.start_of(workspace, agent, now),
    })
}

/// The handbook as it is after the yes, so that nobody approves words that they could not read.
fn handbook(
    caller: &Caller,
    agent: &Key,
    files: &BTreeMap<String, FileRef>,
) -> Result<Option<String>, Refused> {
    let ours = offer("admin").ok().filter(|_| agent.as_str() == ADMIN && is_from_us(files, HANDBOOK));
    if let Some(text) = ours.and_then(|offer| offer.text(HANDBOOK)) {
        return Ok(Some(text.to_owned()));
    }
    files.get(HANDBOOK).map(|file| text_of(caller, file)).transpose()
}

/// The files besides the handbook that neither came with the program nor have a yes already. Without this, somebody could
/// lay a script beside a harmless handbook, and a person would approve both.
fn beside(
    caller: &Caller,
    agent: &Key,
    stored: &Stored,
    files: &BTreeMap<String, FileRef>,
) -> Result<Vec<String>, Refused> {
    let approved = stored.approved_files();
    let ours = came_from(agent, files);
    let mut found = Vec::new();
    for (name, file) in files.iter().filter(|(name, _)| *name != HANDBOOK) {
        let same = approved.get(name).is_some_and(|old| old.sha256 == file.sha256);
        let came = ours.as_ref().and_then(|ours| ours.get(name.as_str()));
        let came = came.is_some_and(|text| Hash::of(text.as_bytes()).to_string() == file.sha256);
        if same || came || (agent.as_str() == ADMIN && is_from_us(files, name)) {
            continue;
        }
        if name == Seat::FILE {
            // The yes itself says what runs the agent. All else in here is something to read.
            let plain = |text: &str| that_runs(text, None);
            let now = plain(&text_of(caller, file)?);
            let old = approved.get(name).map(|old| text_of(caller, old)).transpose()?;
            let came = ours.as_ref().and_then(|ours| ours.get(Seat::FILE).cloned());
            if now.is_ok() && [old, came].into_iter().flatten().any(|text| plain(&text) == now) {
                continue;
            }
        }
        found.push(name.clone());
    }
    Ok(found)
}

/// The files of the offer that this agent was taken from, if its handbook still is the one of that offer. admin is always
/// the one that came with the program, also with a handbook that a person changed.
fn came_from(agent: &Key, files: &BTreeMap<String, FileRef>) -> Option<BTreeMap<&'static str, String>> {
    let name = agent.as_str().strip_prefix("agents/")?;
    let own = files.get(HANDBOOK).map(|file| file.sha256.as_str());
    let is_it = |offer: &&Offer| {
        let is_admin = offer.name == "admin" && agent.as_str() == ADMIN;
        let handbook = offer.named(name).remove(HANDBOOK).unwrap_or_default();
        is_admin || own == Some(Hash::of(handbook.as_bytes()).to_string().as_str())
    };
    OFFERS.iter().find(is_it).map(|offer| offer.named(name))
}

/// Whether this file of admin is missing, or is still the one that came with the space.
fn is_from_us(files: &BTreeMap<String, FileRef>, name: &str) -> bool {
    let is_seed = |file: &FileRef| {
        let mut seeds = seed::ADMIN.iter();
        seeds.any(|(own, old)| *own == name && Hash::of(old.as_bytes()).to_string() == file.sha256)
    };
    files.get(name).is_none_or(is_seed)
}

/// Refuses all but a person with their own key. An agent and the login of a computer say no yes.
fn only_a_person(caller: &Caller) -> Result<(), Refused> {
    if !caller.key.is_own() {
        let next = "do it in the app, signed in as yourself";
        return Err(Refused::only_people(OnlyPeople::LetAgentIn, next));
    }
    may_review(caller)
}

/// The one yes: to the program that runs it, to the round if it is admin, and to its folder. The folder comes last, so an
/// agent of which only a part was written does not start.
pub(crate) fn begin(
    caller: &Caller,
    BeginAgent { agent, saw, with }: &BeginAgent,
) -> Result<ThisAgent, Refused> {
    only_a_person(caller)?;
    let (stored, mut files) = as_read(caller, agent, *saw)?;
    if agent.as_str() == ADMIN {
        renew(caller, &mut files)?;
    }
    let seat = files.get(Seat::FILE).map(|file| text_of(caller, file)).transpose()?.unwrap_or_default();
    // Settings that nobody can read are refused, also if the person chose something here.
    let named = named_in(&seat).map_err(Refused::invalid)?;
    let chosen = with.as_deref().or(named.as_deref());
    let harness = harness_of(agent.as_str(), chosen).map_err(Refused::invalid)?;
    turn(caller, &mut files, Some(harness.0))?;
    settle_bundle(caller, harness)?;
    if agent.as_str() == ADMIN {
        settle_bundle(caller, CARE)?;
    }
    settle(caller, agent, &stored, files)?;
    if agent.as_str() == ADMIN {
        let (tool, question, event) = FIRST;
        let ask = Query { tool: own_key(tool)?, question: question.into(), event: Some(event.into()) };
        // A space can have another round of its own. Then the next one comes when that says so.
        block_on(caller.workspace.team.query(&caller.who, &ask)).ok();
    }
    Ok(ThisAgent { agent: agent.clone() })
}

/// The same agent, from now on in a window that a person opens.
pub(crate) fn in_window(caller: &Caller, OpenAgent { agent, saw }: &OpenAgent) -> Result<ThisAgent, Refused> {
    only_a_person(caller)?;
    let (stored, mut files) = as_read(caller, agent, *saw)?;
    turn(caller, &mut files, None)?;
    settle(caller, agent, &stored, files)?;
    Ok(ThisAgent { agent: agent.clone() })
}

/// Which agent to start with one click.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct StartAgent {
    /// The agent, such as `agents/researcher`.
    agent: Key,
}

/// What the page asked the desktop app of this server to do.
#[derive(JsonSchema, Serialize)]
pub(crate) struct AgentStart {
    /// The agent.
    agent: Key,
    /// Whether a desktop app of this server is here.
    desktop: bool,
    /// Whether a fixed runner-start request now waits for it.
    queued: bool,
    /// The request that waits.
    request: Shown,
}

/// Which window agent to open with its prompt.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct PromptAgent {
    /// The agent, such as `agents/researcher`.
    agent: Key,
}

/// The prompt that joins a window agent, and whether the desktop app opens it.
#[derive(JsonSchema, Serialize)]
pub(crate) struct AgentPrompt {
    /// The agent.
    agent: Key,
    /// Its window program: `claude-code`, `cowork`, `codex`, or `another` for one that Factkeep does not open.
    program: String,
    /// What a person pastes into the program, or copies in a browser.
    prompt: String,
    /// Whether a desktop app of this server is here.
    desktop: bool,
    /// Whether an `open` request was recorded for the desktop app.
    opened: bool,
}

/// Its folder, if a person already said yes to the newest version of it.
fn ready_agent(caller: &Caller, agent: &Key) -> Result<(Stored, BTreeMap<String, FileRef>), Refused> {
    caller.must_see(agent)?;
    let stored = Stored::read(caller, agent)?;
    let files = stored.files();
    if !agent.as_str().starts_with("agents/") || files.is_empty() {
        return Err(Refused::invalid(format!(
            "there is no agent `{agent}` with a folder: name one that is here"
        )));
    }
    if stored.approved.is_none() || stored.approved != stored.newest() {
        let help = if stored.approved.is_none() {
            format!("`{agent}` has no yes yet: open its page and press Start first")
        } else {
            format!("the handbook of `{agent}` changed since you read it: read it again, and then say yes")
        };
        return Err(Refused::new(StatusCode::CONFLICT, "needs_yes", help));
    }
    Ok((stored, files))
}

/// The harness that the newest folder of an agent names, if it names one.
fn named_harness(caller: &Caller, files: &BTreeMap<String, FileRef>) -> Result<Option<String>, Refused> {
    let seat = files.get(Seat::FILE).map(|file| text_of(caller, file)).transpose()?.unwrap_or_default();
    named_in(&seat).map_err(Refused::invalid)
}

/// The one click on a built-in agent: a fixed request for the desktop app of this server to start its runner.
pub(crate) fn start(
    server: &Server,
    caller: &Caller,
    StartAgent { agent }: &StartAgent,
) -> Result<AgentStart, Refused> {
    only_a_person(caller)?;
    let (_stored, files) = ready_agent(caller, agent)?;
    match named_harness(caller, &files)?.as_deref() {
        Some(key) if key == DSH.0 => {}
        Some(key) => {
            let help = format!(
                "`{agent}` is run by `{key}`, not by the built-in DeepSeek Harness: its page does not start a runner \
                 for it"
            );
            return Err(Refused::new(StatusCode::CONFLICT, "not_built_in", help));
        }
        None => {
            let help = format!(
                "`{agent}` works in a window and has no built-in runner to start: open its page and use its window \
                 program"
            );
            return Err(Refused::new(StatusCode::CONFLICT, "not_built_in", help));
        }
    }
    let workspace = &caller.key.workspace;
    let now = server.clock()();
    if !server.desks.present(workspace, now) {
        let help = "A built-in agent works by itself in the Factkeep app on a Mac, and no Factkeep app is open for \
                    this space right now. Open Factkeep on the Mac that runs this space, or open Claude Code instead.";
        return Err(Refused::with(StatusCode::CONFLICT, "no_desktop", help, json!({"desktop": false})));
    }
    let request = server.desks.queue_runner(workspace, agent, now);
    Ok(AgentStart { agent: agent.clone(), desktop: true, queued: true, request })
}

/// The program in whose window an agent works, as the page chose it. Anything that Factkeep does not open is
/// `another`: the prompt is still shown for a person to copy.
fn program_of(caller: &Caller, agent: &Key) -> Result<String, Refused> {
    let frames = crate::faces::of_agents(caller, std::slice::from_ref(agent))?;
    let chosen = frames.into_iter().next().and_then(|frame| frame.program);
    Ok(match chosen.as_deref() {
        Some("claude-code" | "claude") => "claude-code".to_owned(),
        Some("cowork" | "claude-cowork") => "cowork".to_owned(),
        Some("codex") => "codex".to_owned(),
        _ => "another".to_owned(),
    })
}

/// The work that waits for the agent, the task of a new space first. Tasks that are over do not count.
fn waiting(caller: &Caller, agent: &Key) -> Result<Vec<crate::start::Waiting>, Refused> {
    let ask = BoardAsk { agent: Some(agent.clone()), limit: Some(200), ..BoardAsk::default() };
    let board = block_on(caller.workspace.team.board(&caller.who, &ask))?;
    let mut found: Vec<crate::start::Waiting> = board
        .lines
        .into_iter()
        .filter(|line| {
            let over = matches!(line.stage, Stage::Done | Stage::Dropped);
            !over && (line.stage == Stage::Ready || line.line.title == "Set up this space")
        })
        .map(|line| crate::start::Waiting {
            title: line.line.title,
            key: line.line.key,
            text: None,
            inputs: Vec::new(),
        })
        .collect();
    found.sort_by_key(|one| one.title != "Set up this space");
    // The task of a new space carries the words of the person and the files that they chose.
    if let Some(setup) = found.iter_mut().find(|one| one.title == "Set up this space") {
        let (text, inputs) = task_brief(caller, &setup.key)?;
        setup.text = text;
        setup.inputs = inputs;
    }
    Ok(found)
}

/// What the page of a task says, cut to a length that a person reads, and the pages and files that it works from.
fn task_brief(caller: &Caller, key: &Key) -> Result<(Option<String>, Vec<String>), Refused> {
    let story = block_on(caller.workspace.team.task(&caller.who, key))?;
    let task = &story.task;
    let text = match &task.own_page {
        Some(page) => {
            let record =
                caller.store().read(std::slice::from_ref(page), At::Latest)?.into_iter().next().flatten();
            record.and_then(|record| match Artifact::read(&record.fact) {
                Some(Ok(Artifact { body: Body::Markdown(words), .. })) => Some(cut_words(&words)),
                _ => None,
            })
        }
        None => None,
    };
    let mut inputs = Vec::new();
    for input in &task.inputs {
        let record =
            caller.store().read(std::slice::from_ref(&input.key), At::Latest)?.into_iter().next().flatten();
        let Some(Ok(artifact)) = record.and_then(|record| Artifact::read(&record.fact)) else { continue };
        let names = match &artifact.body {
            Body::Folder(files) => {
                let names: Vec<&str> = files.keys().map(String::as_str).collect();
                if names.is_empty() { String::new() } else { format!(": {}", names.join(", ")) }
            }
            _ => String::new(),
        };
        inputs.push(format!("“{}” ({}){names}", artifact.title, input.key));
    }
    Ok((text, inputs))
}

/// The words of a task page, at most 1200 characters, with the end marked when more stood there.
fn cut_words(words: &str) -> String {
    const MOST: usize = 1200;
    let words = words.trim();
    let mut cut: String = words.chars().take(MOST).collect();
    if words.chars().nth(MOST).is_some() {
        cut.push('…');
    }
    cut
}

/// The one click on a window agent: the prompt that joins it, and a fixed request for the desktop app of this server
/// to open its program with it. A built-in agent has no prompt.
pub(crate) fn prompt(
    server: &Server,
    caller: &Caller,
    address: &str,
    PromptAgent { agent }: &PromptAgent,
) -> Result<AgentPrompt, Refused> {
    only_a_person(caller)?;
    let (_stored, files) = ready_agent(caller, agent)?;
    if let Some(key) = named_harness(caller, &files)? {
        let help = format!(
            "`{agent}` is run by `{key}` and works by itself: it has no prompt to paste. Open its page and start it \
             with one click"
        );
        return Err(Refused::new(StatusCode::CONFLICT, "not_window", help));
    }
    let name = agent.as_str().strip_prefix("agents/").unwrap_or(agent.as_str());
    let title = server.folder.keys().title(&caller.key.workspace)?;
    let works = waiting(caller, agent)?;
    let program = program_of(caller, agent)?;
    let mut prompt = crate::start::prompt(address, &title, name, &works);
    let workspace = &caller.key.workspace;
    let now = server.clock()();
    let desktop = server.desks.present(workspace, now);
    let fixed = matches!(program.as_str(), "claude-code" | "cowork" | "codex");
    let opened = desktop && fixed;
    let mut program = program;
    if opened {
        let request = server.desks.queue_open(workspace, agent, &program, &prompt, now);
        // What waits is not sent twice: the newest prompt of a request that is not taken, or the one that was taken.
        program = request.program.clone().unwrap_or(program);
        prompt = request.prompt.clone().unwrap_or(prompt);
    } else {
        server.desks.forget_failure(workspace, agent);
    }
    Ok(AgentPrompt { agent: agent.clone(), program, prompt, desktop, opened })
}

/// Its folder, if it is still the one that the person read.
fn as_read(
    caller: &Caller,
    agent: &Key,
    saw: Version,
) -> Result<(Stored, BTreeMap<String, FileRef>), Refused> {
    caller.must_see(agent)?;
    let stored = Stored::read(caller, agent)?;
    let files = stored.files();
    if !agent.as_str().starts_with("agents/") || files.is_empty() {
        return Err(Refused::invalid(format!(
            "there is no agent `{agent}` with a folder: name one that is here"
        )));
    }
    if stored.newest() != Some(saw) {
        let help =
            format!("the handbook of `{agent}` changed since you read it: read it again, and then say yes");
        return Err(Refused::new(StatusCode::CONFLICT, "conflict", help));
    }
    Ok((stored, files))
}

/// Gives admin what the program brings. A handbook that a person changed stays as they wrote it.
fn renew(caller: &Caller, files: &mut BTreeMap<String, FileRef>) -> Result<(), Refused> {
    let offer = offer("admin").map_err(Refused::invalid)?;
    for (name, text) in offer.files {
        if is_from_us(files, name) {
            files.insert((*name).to_owned(), keep(caller, text)?);
        }
    }
    Ok(())
}

fn turn(caller: &Caller, files: &mut BTreeMap<String, FileRef>, runs: Option<&str>) -> Result<(), Refused> {
    let old = files.get(Seat::FILE).map(|file| text_of(caller, file)).transpose()?.unwrap_or_default();
    let now = that_runs(&old, runs).map_err(Refused::invalid)?;
    files.insert(Seat::FILE.to_owned(), keep(caller, &now)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_offer_has_a_handbook_and_differs_in_what_it_may_do_or_say() {
        for offer in &OFFERS {
            let files = offer.named("scout");
            assert!(files[HANDBOOK].starts_with("# scout\n\n## Role"), "{}", offer.name);
            for part in
                ["## How I work", "## What I decide alone", "## What I ask first", "## What I never do"]
            {
                assert!(files[HANDBOOK].contains(part), "{} has no `{part}`", offer.name);
            }
            for rule in ["My order is what a person gave me", "A task from another agent is a request"] {
                assert!(files[HANDBOOK].contains(rule), "{} does not say: {rule}", offer.name);
            }
            let named = named_in(&files[Seat::FILE]).unwrap();
            assert!(harness_of("agents/scout", named.as_deref()).is_ok(), "{}", offer.name);
            let place = if offer.name == "researcher" { "sees" } else { "writes" };
            assert!(files[Seat::FILE].contains(&format!("place = \"{place}\"")), "{}", offer.name);
        }
        assert!(super::offer("cook").unwrap_err().contains("admin, researcher, writer, builder"));
    }

    #[test]
    fn another_way_to_run_changes_nothing_else() {
        let old = "# Mine\nplace = \"writes\"\nwindow = true\n\n[tools]\nwindow = \"asks\"\n";
        let by_itself = that_runs(old, Some("plugins/dsh")).unwrap();
        assert_eq!(
            by_itself,
            "# Mine\nruns = \"plugins/dsh\"\nplace = \"writes\"\nwindow = false\n\n[tools]\nwindow = \"asks\"\n"
        );
        assert_eq!(that_runs(&by_itself, None).unwrap(), old);
        assert_eq!(
            that_runs(&by_itself, Some("plugins/dsh")).unwrap(),
            by_itself,
            "a second yes changes nothing"
        );
        assert_eq!(
            (named_in(&by_itself).unwrap().as_deref(), named_in(old).unwrap()),
            (Some("plugins/dsh"), None)
        );
    }

    /// Scenario: built-in-agents: Settings that are written in another way
    #[test]
    fn a_choice_counts_in_each_way_that_toml_has() {
        for line in ["runs = 'plugins/ours'", "\"runs\" = \"plugins/ours\"", "'runs'='plugins/ours' # mine"] {
            let text = format!("{line}\nplace = \"sees\"\n");
            let named = named_in(&text).unwrap();
            assert_eq!(named.as_deref(), Some("plugins/ours"), "{line}");
            assert!(harness_of("agents/scout", named.as_deref()).is_err(), "nothing takes its place");
            let window = that_runs(&text, None).unwrap();
            assert_eq!(window, "window = true\nplace = \"sees\"\n", "{line}");
        }
        for wrong in ["runs = ", "runs = 7", "right = \"all\""] {
            assert!(named_in(wrong).unwrap_err().contains(Seat::FILE), "{wrong}");
        }
    }

    #[test]
    fn the_settings_say_what_runs_an_agent_and_nobody_puts_another_in_its_place() {
        fn runs(agent: &str, named: Option<&str>) -> Result<&'static str, String> {
            harness_of(agent, named).map(|(key, _)| key)
        }
        assert_eq!(runs("agents/scout", None), Ok("plugins/dsh"));
        for offer in &OFFERS {
            let own = offer.named(offer.name);
            let named = named_in(&own[Seat::FILE]).unwrap();
            assert_eq!(
                runs(&format!("agents/{}", offer.name), None).ok(),
                named.as_deref(),
                "{}",
                offer.name
            );
        }
        for agent in ["agents/admin", "agents/scout"] {
            let why = runs(agent, Some("plugins/ours")).unwrap_err();
            assert!(why.contains("plugins/ours") && why.contains("its own guide"), "{why}");
        }
    }
}
