//! What can be typed.

use std::io::Read;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use clap::builder::{PossibleValuesParser, TypedValueParser};
use clap::{Args, Parser, Subcommand, ValueEnum};
use factkeep_app::{Error, Fields, Place, Source, first_moment, moment};
use factkeep_contract::{Author, Evidence, InvalidKey, Key, Kind, Period, Status, Timestamp, Version};
use factkeep_server::Role;
use serde_json::Value;

use crate::folder::FolderCommand;
use crate::space::SpaceCommand;
use crate::team::TeamCommand;

/// Facts with evidence, history and freshness, for people and agents.
#[derive(Debug, Parser)]
#[command(name = "factkeep", version, max_term_width = 100)]
#[command(override_help = include_str!("help.txt"))]
pub struct Cli {
    /// vault://FOLDER, sqlite://FILE or https://SERVER. Else FACTKEEP_STORE, else the nearest .factkeep.toml, else the
    /// server of your last login
    #[arg(long, global = true, help_heading = "For every command", value_name = "ADDRESS")]
    pub store: Option<String>,
    /// Print one JSON document. Errors are JSON on standard error
    #[arg(long, global = true, help_heading = "For every command")]
    pub json: bool,
    /// Show what the store held on a date. Refuses every change
    #[arg(long, global = true, help_heading = "For every command", value_name = "DATE")]
    pub as_of: Option<String>,
    /// Show what anyone could have known by a date. Refuses every change
    #[arg(long, global = true, help_heading = "For every command", value_name = "DATE")]
    pub public_by: Option<String>,
    #[command(subcommand)]
    pub command: Command,
}

/// What can be done with a server. Each works on its folder, also while the server runs.
#[derive(Debug, Subcommand)]
pub enum ServerCommand {
    /// Make the folder of a new server
    #[command(after_help = "Example: factkeep server init ./team")]
    Init {
        /// A new folder
        folder: PathBuf,
    },
    /// Make a server and run it. It prints a link with which you make your first space in a browser
    #[command(after_help = "Example: factkeep server new ./team")]
    New(Serve),
    /// Run the server until Ctrl-C or a signal to stop. It logs to standard error
    #[command(after_help = "Example: factkeep server run ./team")]
    Run(Serve),
    /// Copy everything to a new folder that a server can run on, also while the server runs
    #[command(after_help = "Example: factkeep server backup ./team ./team-2026-12-26")]
    Backup {
        /// The folder of the server
        folder: PathBuf,
        /// A new folder
        to: PathBuf,
    },
    /// Print a code that signs a window on this computer in, once and within a minute. The desktop app asks for it
    #[command(after_help = "Example: factkeep server window ./team")]
    Window {
        /// The folder of the server
        folder: PathBuf,
    },
    /// Make a workspace: the facts, files and tasks of one team
    Workspace {
        #[command(subcommand)]
        command: WorkspaceCommand,
    },
    /// Make, list and end keys
    Key {
        #[command(subcommand)]
        command: KeyCommand,
    },
}

/// Which server to run, and how.
#[derive(Debug, clap::Args)]
pub struct Serve {
    /// The folder of the server
    pub folder: PathBuf,
    /// The address and port to listen on
    #[arg(long, default_value = "127.0.0.1:4600", value_name = "ADDRESS")]
    pub listen: SocketAddr,
    /// A proxy with TLS is in front, so listen also for other computers and mark the cookie as secure
    #[arg(long)]
    pub behind_tls_proxy: bool,
    /// The largest file to take, in MB
    #[arg(long, default_value_t = 100, value_name = "MB", value_parser = clap::value_parser!(u64).range(1..=10_000))]
    pub max_file: u64,
    /// Switch scripts of HTML pages and views off everywhere on this server
    #[arg(long)]
    pub no_scripts: bool,
    /// Switch scripts off in one space, which may be said more than once
    #[arg(long = "no-scripts-in", value_name = "SPACE")]
    pub no_scripts_in: Vec<String>,
}

/// What can be done with workspaces.
#[derive(Debug, Subcommand)]
pub enum WorkspaceCommand {
    /// Make an empty workspace
    #[command(after_help = "Example: factkeep server workspace add acme --dir ./team")]
    Add {
        /// Its name, from a-z, 0-9 and -
        name: String,
        #[command(flatten)]
        dir: Dir,
    },
}

/// What can be done with keys.
#[derive(Debug, Subcommand)]
pub enum KeyCommand {
    /// Make a key and print it. This is the only time that anyone sees it
    #[command(
        after_help = "Example: factkeep server key add --workspace acme --name agents/researcher --role work"
    )]
    Add {
        /// The one workspace that it opens
        #[arg(long)]
        workspace: String,
        /// Who gets it: agents/researcher or people/ana
        #[arg(long, value_parser = Key::parse)]
        name: Key,
        /// read, work (write proposals and do tasks), approve or manage. An agent has at most work
        #[arg(long, value_parser = one_of::<Role>(ROLES))]
        role: Role,
        /// How many days it lasts. Without this, until you end it
        #[arg(long)]
        days: Option<u32>,
        #[command(flatten)]
        dir: Dir,
    },
    /// List every key by its id, with its name, role and end. The keys themselves are nowhere
    List {
        #[command(flatten)]
        dir: Dir,
    },
    /// End a key at once, also in a server that runs
    #[command(
        after_help = "Examples:\n  factkeep server key end 3fa9c1d2 --dir ./team\n  factkeep server key end --workspace acme --name agents/researcher --dir ./team"
    )]
    End {
        /// The id that `key list` shows. Without it, name whose keys to end
        #[arg(required_unless_present = "name", conflicts_with = "name")]
        id: Option<String>,
        /// The workspace of the name
        #[arg(long, requires = "name")]
        workspace: Option<String>,
        /// End every key with this name
        #[arg(long, value_parser = Key::parse, requires = "workspace")]
        name: Option<Key>,
        #[command(flatten)]
        dir: Dir,
    },
}

/// Which server.
#[derive(Debug, Args)]
pub struct Dir {
    /// The folder of the server
    #[arg(long, default_value = ".", value_name = "FOLDER")]
    pub dir: PathBuf,
}

/// What `get` shows.
#[derive(Clone, Debug)]
pub enum Wanted {
    Facts(Place),
    /// The address of a page of a server.
    Page(String),
}

impl FromStr for Wanted {
    type Err = InvalidKey;

    fn from_str(text: &str) -> Result<Self, InvalidKey> {
        // No key has such a sign.
        if text.contains("://") { Ok(Self::Page(text.to_owned())) } else { text.parse().map(Self::Facts) }
    }
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Start a project here: make the store and a .factkeep.toml that names it
    #[command(after_help = "Example: factkeep init --store vault://./knowledge")]
    Init {
        /// Also write the skills for Claude Code and Codex. Nothing that exists is replaced. Without --store, it takes
        /// the server of your last login
        #[arg(long)]
        skills: bool,
        /// Let Claude Code run the commands for the work here without asking. Only after a person said yes
        #[arg(long, requires = "skills")]
        allow_commands: bool,
        /// Write the plugin that keeps an agent at work in its window of Claude Code, and say how to install it. Nothing
        /// else is made
        #[arg(long, conflicts_with_all = ["skills", "allow_commands"])]
        plugin: bool,
        #[command(flatten)]
        dry: Dry,
    },
    /// What the plugin for Claude Code calls, with JSON on standard input. In a window that is no agent it says nothing
    #[command(after_help = "Example: factkeep hook stop < event.json")]
    Hook {
        /// The moment in the window
        event: HookEvent,
    },
    /// List what the keys of the app do, who may use each, and the address of the server that does the same
    #[command(after_help = "Example: factkeep keys --json")]
    Keys,
    /// Show facts, with why any of them needs attention
    #[command(
        after_help = "Examples:\n  factkeep get team/spend outside/\n  factkeep get https://facts.example.com/pages/reports/may"
    )]
    Get {
        /// A key, or with a slash at the end everything below it. Without a key, every fact. Or one address of a page
        /// that a person has open in the browser, which gives its text
        #[arg(value_name = "KEY")]
        keys: Vec<Wanted>,
    },
    /// Find facts that hold every word in their key, value, text or evidence
    #[command(after_help = "Example: factkeep find march budget --scope team --status supported")]
    Find {
        /// Case and accents do not matter. Without words, every fact fits
        words: Vec<String>,
        /// Only this key and everything below it
        #[arg(long, value_name = "KEY", value_parser = scope)]
        scope: Option<Key>,
        /// Only this status. `stale` also finds facts whose sources moved
        #[arg(long, value_parser = one_of::<Status>(STATUSES))]
        status: Option<Status>,
        /// Only facts last written by an agent, model, session or person with this in its name
        #[arg(long, value_name = "NAME")]
        by: Option<String>,
        /// Only this kind
        #[arg(long, value_parser = one_of::<Kind>(KINDS))]
        kind: Option<Kind>,
        /// Show at most this many
        #[arg(long, default_value_t = 50)]
        limit: usize,
        /// Go on after this key
        #[arg(long, value_name = "KEY", value_parser = Key::parse)]
        after: Option<Key>,
    },
    /// Show what a fact was built from, what moved since, and what rests on it
    #[command(after_help = "Example: factkeep explain team/pace")]
    Explain {
        /// The name of the fact, such as team/spend
        #[arg(value_parser = Key::parse)]
        key: Key,
    },
    /// Show every version of a fact, oldest first
    #[command(after_help = "Example: factkeep history team/spend")]
    History {
        /// The name of the fact, such as team/spend
        #[arg(value_parser = Key::parse)]
        key: Key,
    },
    /// Add a new fact. It is proposed unless you say otherwise
    #[command(after_help = "\
Example: factkeep add team/pace --value 42 --kind derived --rests-on team/spend@3 --source 'spend per day'
A date is a day such as 2026-12-25, which counts until its end, or a moment such as 2026-12-25T09:30:00Z.
A change names its author from FACTKEEP_AGENT, FACTKEEP_MODEL, FACTKEEP_SESSION and FACTKEEP_PERSON.")]
    Add {
        /// The name of the fact, such as team/spend
        #[arg(value_parser = Key::parse)]
        key: Key,
        /// Take a key that another fact left. Links to that one stay with it
        #[arg(long)]
        anew: bool,
        #[command(flatten)]
        fields: FieldArgs,
        #[command(flatten)]
        dry: Dry,
    },
    /// Change the given fields of a fact. The rest stays as it was
    #[command(after_help = "Example: factkeep set team/spend --saw 3 --value 1250")]
    Set {
        /// The name of the fact, such as team/spend
        #[arg(value_parser = Key::parse)]
        key: Key,
        /// The version you read. If the fact has moved since, nothing is written
        #[arg(long, value_name = "VERSION", value_parser = version)]
        saw: Version,
        #[command(flatten)]
        fields: FieldArgs,
        /// Empty this field
        #[arg(long, value_name = "FIELD")]
        clear: Vec<Clear>,
        #[command(flatten)]
        dry: Dry,
    },
    /// Make a fact rest on a source too, at the version the source has now
    #[command(after_help = "Example: factkeep link team/pace team/working-days")]
    Link {
        /// The name of the fact, such as team/spend
        #[arg(value_parser = Key::parse)]
        key: Key,
        /// A key, or a key and a version such as team/spend@3
        source: Source,
        #[command(flatten)]
        dry: Dry,
    },
    /// Move a fact to a new key, with its comments and decisions. Links to it stay right
    #[command(after_help = "\
Example: factkeep mv spend team/spend
Agents work by what stands in the handbook and a few other places. A fact that comes there needs a new yes.")]
    Mv {
        #[arg(value_parser = Key::parse)]
        from: Key,
        #[arg(value_parser = Key::parse)]
        to: Key,
        /// Move all that is below the key too, in the same commit
        #[arg(long)]
        all: bool,
        #[command(flatten)]
        dry: Dry,
    },
    /// Write a batch of changes from JSON as one commit
    #[command(after_help = "\
Without `saw` a change adds a fact. Example of a batch:
  [{\"key\": \"team/spend\", \"saw\": 3, \"set\": {\"value\": 1250, \"source\": \"may.md\", \"quote\": \"1,250\"}},
   {\"key\": \"team/pace\", \"set\": {\"value\": 42, \"kind\": \"derived\", \"rests_on\": [\"team/spend\"]}}]
The names are those of the options of `add`, with _ for -.
Example: factkeep apply changes.json")]
    Apply {
        /// The file, or - for standard input
        file: PathBuf,
        #[command(flatten)]
        dry: Dry,
    },
    /// List facts whose date to look again has come
    #[command(after_help = "Example: factkeep due team --within 14")]
    Due {
        /// Only this key and everything below it
        #[arg(value_parser = scope)]
        scope: Option<Key>,
        /// Also those that come within this many days
        #[arg(long, value_name = "DAYS", default_value_t = 0)]
        within: u32,
    },
    /// List everything that needs attention. Ends with 1 if there is anything
    #[command(after_help = "Example: factkeep check team")]
    Check {
        /// Only facts below this key. The notes of a vault are always all checked
        #[arg(value_parser = scope)]
        scope: Option<Key>,
    },
    /// Offer the facts to an agent as tools. With a past date it offers only that view, to read
    #[command(after_help = "\
Example, to add it to Claude Code: claude mcp add factkeep -- factkeep serve --mcp
Example of a past view: factkeep serve --mcp --as-of 2026-03-31")]
    Serve {
        /// Speak the Model Context Protocol over standard input and output
        #[arg(long, required = true)]
        mcp: bool,
    },
    /// Run one server for teams of agents and people, who need only a key
    #[command(after_help = "The guide is docs/server.md.")]
    Server {
        #[command(subcommand)]
        command: ServerCommand,
    },
    /// Log this computer in to a server, or with --as an agent. Every command then works in any folder
    #[command(after_help = "\
Examples:
  factkeep login https://facts.example.com --computer 'red laptop'
  factkeep login https://facts.example.com < key.txt
  factkeep login --as agents/researcher
Without a key, it shows a code and waits until a person types it on the page /start of the server. A key comes from
FACTKEEP_KEY or standard input, and the key of a person is not kept. Either way the computer gets a login of its own
that decides nothing. An agent needs neither, because the person who is logged in here vouches for it.")]
    Login(Login),
    /// Print an order for an agent. Without a name, it gets this project going from wherever it stands
    #[command(after_help = "Example: factkeep start")]
    Start {
        #[command(subcommand)]
        order: Option<Order>,
    },
    /// Open Claude Code or Codex with an agent's access, in this terminal
    #[command(after_help = "\
Example:
  factkeep launch researcher -- claude
  factkeep launch --show researcher -- claude
  factkeep --json launch --show researcher -- claude
It runs `claude` or `codex` with the agent's model through Factkeep's router and the agent's environment. The
command carries no secret: the server resolves the agent with this computer's login. The program runs outside
Factkeep's wall and can read its environment. Only for a person, and only with a server.")]
    Launch {
        /// The agent's name, such as researcher
        agent: String,
        /// Show the environment names and the command, and start nothing
        #[arg(long)]
        show: bool,
        /// The program and its words, after `--`: claude or codex
        #[arg(last = true, required = true, value_name = "PROGRAM")]
        program: Vec<String>,
    },
    /// Copy a scope of a server into Git or SQLite, with its whole history. Run it again for what is new
    #[command(after_help = "\
Example: factkeep edge --from https://facts.example.com --scope shop --to vault://shop-facts --push
Only this command writes there, and a folder in Git has a branch of its own. The guide is docs/edges.md.")]
    Edge(EdgeAsk),
    /// Keep a folder of a person and the pages of a space in step, in both directions
    #[command(after_help = "\
Example: factkeep folder look ~/company
First look, then suggest what may come in. A person approves that, and then sync keeps both sides in step.")]
    Folder {
        #[command(subcommand)]
        command: FolderCommand,
    },
    /// Write how a space is built into a folder, and say what the folder would change
    #[command(after_help = "\
Example: factkeep space get nursery
Each kind is a folder with what its pages have, its rules and its texts. Change them there, then ask with `space check`.")]
    Space {
        #[command(subcommand)]
        command: SpaceCommand,
    },
    #[command(flatten)]
    Team(TeamCommand),
    /// Bring the files made from facts up to date, and the generated lists inside the notes of a vault
    #[command(after_help = "Example: factkeep build --dry-run")]
    Build {
        #[command(flatten)]
        dry: Dry,
    },
    /// Open what agents made in your browser, to comment, approve or refuse. Only for a person at a terminal
    #[command(after_help = "Example: factkeep review --by Mai")]
    Review {
        /// Your name, which each comment and decision carries. Else FACTKEEP_PERSON
        #[arg(long, value_name = "NAME", value_parser = person)]
        by: Option<String>,
        /// The folder of files that are too large for the store, each named by its SHA-256
        #[arg(long, value_name = "FOLDER")]
        files: Option<PathBuf>,
    },
}

/// What to begin.
#[derive(Debug, Subcommand)]
pub enum Order {
    /// Find out where this project stands, set it up, make the first tasks and begin. This is the one without a name
    Begin,
    /// Ask the person for the goal, and write it down with the rules and the first tasks
    NewProject,
    /// Read this folder, and propose what is true here
    ThisProject,
    /// Make steps of work that comes again, and try them once
    Workflow,
    /// Make one task from these words, and do it
    #[command(after_help = "Example: factkeep start task 'Compare the two offers'")]
    Task {
        /// What the person wants done
        #[arg(required = true, value_name = "WORDS")]
        words: Vec<String>,
    },
    /// Do the task that waits longest. If nothing waits, it says so and ends with 1
    Next {
        /// Wait until there is one. It uses no model meanwhile
        #[arg(long)]
        wait: bool,
        /// With --wait: how many tasks this agent begins on one day
        #[arg(long, value_name = "NUMBER", default_value_t = 50, requires = "wait")]
        most: u32,
    },
    /// Become admin, the first agent of a space: it brings others in, and approves nothing
    Admin,
    /// Become an agent whose handbook a person approved, in this window
    #[command(after_help = "Example: factkeep start agent writer")]
    Agent {
        /// Its name, such as writer
        name: String,
        /// Do the work that waits, and stop: for a helper beside another agent
        #[arg(long, conflicts_with = "back")]
        once: bool,
        /// Take the place of another window of this agent, with the word that the page of the agent shows
        #[arg(long, value_name = "WORD")]
        back: Option<String>,
    },
}

/// What to copy, and where to.
#[derive(Debug, clap::Args)]
pub struct EdgeAsk {
    /// The server. A key that may only read is enough
    #[arg(long, value_name = "ADDRESS")]
    pub from: String,
    /// This key and everything below it, with the reviews of it
    #[arg(long, value_name = "KEY", value_parser = scope)]
    pub scope: Key,
    /// vault:// and a folder that is there, with a Git branch for this copy alone. Or sqlite:// and a file
    #[arg(long, value_name = "ADDRESS")]
    pub to: String,
    /// Push that branch too, with your own Git login. It only adds commits there. Not for SQLite
    #[arg(long)]
    pub push: bool,
    /// Go on, and copy what is new every few seconds, until Ctrl-C
    #[arg(long)]
    pub watch: bool,
    /// Yes to the first copy: whoever can open the place reads everything in it
    #[arg(long)]
    pub yes: bool,
}

/// The moments in a window of Claude Code at which the plugin calls.
#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum HookEvent {
    SessionStart,
    Stop,
    PreToolUse,
    SessionEnd,
}

/// Who logs in, and where.
#[derive(Debug, clap::Args)]
pub struct Login {
    /// The address that you got with the key. With --as, the server that this folder or the last login means
    #[arg(value_name = "ADDRESS", required_unless_present = "name")]
    pub address: Option<String>,
    /// The agent that you are, such as agents/researcher
    #[arg(long = "as", value_name = "AGENT")]
    pub name: Option<String>,
    /// A name for this computer, which only you and those who manage the server see
    #[arg(long, value_name = "NAME", conflicts_with = "name")]
    pub computer: Option<String>,
    // A key that is typed here is refused with the reason, and never repeated.
    #[arg(hide = true)]
    pub extra: Option<String>,
    #[arg(long, hide = true)]
    pub key: Option<String>,
}

fn person(name: &str) -> Result<String, String> {
    let fits = Author::fits(name).then(|| name.to_owned());
    fits.ok_or_else(|| factkeep_review::StartError::Name(name.into()).to_string())
}

#[derive(Debug, Args)]
pub struct Dry {
    /// Make every check and show the result, but write nothing
    #[arg(long = "dry-run")]
    pub run: bool,
}

#[derive(Debug, Args)]
pub struct FieldArgs {
    /// The value: JSON if it reads as JSON, else text
    #[arg(long, allow_hyphen_values = true, conflicts_with = "value_text")]
    value: Option<String>,
    /// The value, always as text
    #[arg(long, value_name = "TEXT", allow_hyphen_values = true)]
    value_text: Option<String>,
    /// Words that explain it, in Markdown, or - for standard input
    #[arg(long, allow_hyphen_values = true, conflicts_with = "text_file")]
    text: Option<String>,
    /// Read those words from a file
    #[arg(long, value_name = "FILE")]
    text_file: Option<PathBuf>,
    /// How it came to be known. A new fact needs it
    #[arg(long, value_parser = one_of::<Kind>(KINDS))]
    kind: Option<Kind>,
    /// Whether it can be relied on
    #[arg(long, value_parser = one_of::<Status>(STATUSES))]
    status: Option<Status>,
    /// Where it comes from: a link, a file or a query. Repeat for more. Replaces the evidence there was
    #[arg(long)]
    source: Vec<String>,
    /// The exact words in the source. For several sources with quotes, use `apply`
    #[arg(long, allow_hyphen_values = true)]
    quote: Option<String>,
    /// A fact it was built on, such as team/spend or team/spend@3. Repeat for more. Replaces those there were
    #[arg(long, value_name = "KEY[@VERSION]")]
    rests_on: Vec<Source>,
    /// When anyone could have known it
    #[arg(long, value_name = "DATE")]
    public: Option<String>,
    /// When it began to be true. A day counts from its start
    #[arg(long, value_name = "DATE")]
    valid_from: Option<String>,
    /// When it stopped being true
    #[arg(long, value_name = "DATE")]
    valid_until: Option<String>,
    /// When someone must look at it again
    #[arg(long, value_name = "DATE")]
    due: Option<String>,
}

/// A field that can be emptied.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Clear {
    Text,
    Source,
    RestsOn,
    Valid,
    Public,
    Due,
}

const ROLES: &[&str] = &["read", "work", "approve", "manage"];
const KINDS: &[&str] = &["observed", "extracted", "derived", "asserted"];
const STATUSES: &[&str] = &["proposed", "supported", "stale", "disputed", "superseded", "wrong"];

/// Reads a word the way the contract writes it in JSON, so the two never differ.
trait Word: Clone + Send + Sync + 'static {
    fn read(word: String) -> serde_json::Result<Self>;
}

impl Word for Kind {
    fn read(word: String) -> serde_json::Result<Self> {
        serde_json::from_value(Value::String(word))
    }
}

impl Word for Status {
    fn read(word: String) -> serde_json::Result<Self> {
        serde_json::from_value(Value::String(word))
    }
}

impl Word for Role {
    fn read(word: String) -> serde_json::Result<Self> {
        serde_json::from_value(word.into())
    }
}

fn one_of<T: Word>(words: &'static [&'static str]) -> impl TypedValueParser<Value = T> {
    PossibleValuesParser::new(words).try_map(T::read)
}

impl FieldArgs {
    /// Turns what was typed into what to write. Reads files and standard input.
    pub fn fields(self, clear: &[Clear], utc_offset: i32) -> Result<Fields, Error> {
        let date = |text: Option<String>, read: fn(&str, i32) -> Result<Timestamp, Error>| {
            text.map(|text| read(&text, utc_offset)).transpose()
        };
        let text = match (self.text, self.text_file) {
            (Some(dash), _) if dash == "-" => Some(input(Path::new("-"))?),
            (_, Some(file)) => Some(input(&file)?),
            (text, None) => text,
        };
        if self.quote.is_some() && self.source.len() != 1 {
            return Err(Error::Invalid("a quote needs exactly one --source: name it, or use `apply`".into()));
        }
        let mut quote = self.quote;
        let evidence = self.source.into_iter().map(|source| Evidence { source, quote: quote.take() });
        let evidence: Vec<Evidence> = evidence.collect();
        let valid =
            Period { from: date(self.valid_from, first_moment)?, until: date(self.valid_until, moment)? };
        let mut fields = Fields {
            value: self.value.map(value).or(self.value_text.map(Value::String)),
            text,
            kind: self.kind,
            status: self.status,
            rests_on: Some(self.rests_on).filter(|all| !all.is_empty()),
            evidence: Some(evidence).filter(|all| !all.is_empty()),
            valid: (valid.from.is_some() || valid.until.is_some()).then_some(Some(valid)),
            public_at: date(self.public, moment)?.map(Some),
            due: date(self.due, moment)?.map(Some),
        };
        for field in clear {
            let was_free = match field {
                Clear::Text => fields.text.replace(String::new()).is_none(),
                Clear::Source => fields.evidence.replace(Vec::new()).is_none(),
                Clear::RestsOn => fields.rests_on.replace(Vec::new()).is_none(),
                Clear::Valid => fields.valid.replace(None).is_none(),
                Clear::Public => fields.public_at.replace(None).is_none(),
                Clear::Due => fields.due.replace(None).is_none(),
            };
            if !was_free {
                return Err(Error::Invalid(
                    "a field is both cleared and set, or cleared twice: do one".into(),
                ));
            }
        }
        Ok(fields)
    }
}

/// JSON if it reads as JSON, else text. A whole number too long for JSON stays text, or it would lose digits.
fn value(text: String) -> Value {
    match serde_json::from_str(&text) {
        Ok(Value::Number(number)) if number.is_f64() && !text.contains(['.', 'e', 'E']) => {
            Value::String(text)
        }
        Ok(value) => value,
        Err(_) => Value::String(text),
    }
}

/// Reads a file, or standard input for `-`.
pub fn input(file: &Path) -> Result<String, Error> {
    let read = if file.as_os_str() == "-" {
        let mut text = String::new();
        std::io::stdin().read_to_string(&mut text).map(|_| text)
    } else {
        std::fs::read_to_string(file)
    };
    read.map_err(|error| Error::Invalid(format!("{} cannot be read: {error}", file.display())))
}

/// A scope means the same with a slash at the end and without it.
fn scope(text: &str) -> Result<Key, InvalidKey> {
    text.parse().map(Place::into_key)
}

pub fn version(text: &str) -> Result<Version, std::num::ParseIntError> {
    text.parse().map(Version)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arguments_fit_together() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }

    /// The page is written by hand, so a new command or option must be put there.
    #[test]
    fn the_first_page_forgets_nothing() {
        use clap::CommandFactory;
        let mut program = Cli::command();
        let help = program.render_long_help().to_string();
        let shown = help.split_once("Commands").unwrap().1.split("\n\n").next().unwrap().to_owned();
        for command in program.get_subcommands().filter(|command| command.get_name() != "help") {
            let line = format!("\n  {} ", command.get_name());
            assert!(shown.contains(&line), "the help has no command `{}`", command.get_name());
        }
        for name in program.get_arguments().filter_map(|option| option.get_long()) {
            assert!(help.contains(&format!("--{name}")), "the help has no option `--{name}`");
        }
    }

    #[test]
    fn a_value_is_json_or_text_and_keeps_its_digits() {
        assert_eq!(value("42".into()), 42);
        assert_eq!(value("-1.50".into()), -1.5);
        assert_eq!(value("[1, null]".into()), serde_json::json!([1, null]));
        for text in ["2026-12-25", "007", "two words", "123456789012345678901234567890"] {
            assert_eq!(value(text.into()), text);
        }
    }
}
