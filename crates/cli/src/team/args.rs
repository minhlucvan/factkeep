use std::num::NonZeroU32;
use std::path::PathBuf;

use clap::Subcommand;
use factkeep_app::{Place, Source};
use factkeep_contract::{CellAt, DocumentPart, Key, Version};

use crate::args::{Dry, version};

/// What an agent does with its tasks. `push`, `renew`, `ask` and `give-up` work in the folder that `pull` made, or in
/// one below it.
#[derive(Debug, Subcommand)]
pub enum TeamCommand {
    /// Show what you hold and which tasks you can claim
    #[command(after_help = "\
Example: factkeep inbox --wait
On a server your key says who you are. On a store without a server, FACTKEEP_AGENT or FACTKEEP_PERSON does.")]
    Inbox {
        /// Wait until a task is ready, or at most this many seconds
        #[arg(long, value_name = "SECONDS", num_args = 0..=1, require_equals = true)]
        wait: Option<Option<u64>>,
    },
    /// Take a task, so that nobody else works on it. `pull` does this too
    #[command(after_help = "Example: factkeep claim --minutes 60")]
    Claim {
        /// This task. Without it, the oldest that is ready
        #[arg(value_parser = Key::parse)]
        task: Option<Key>,
        /// For how long, 1 to 240. Without it, 30
        #[arg(long)]
        minutes: Option<u32>,
    },
    /// Claim a task and make a folder with all it needs. In such a folder, bring what is missing
    #[command(after_help = "\
Example: factkeep pull --into work
TASK.md in the folder says what to do. If no task is ready, no folder is made.")]
    Pull {
        /// This task. Without it, the oldest that is ready
        #[arg(value_parser = Key::parse)]
        task: Option<Key>,
        /// The folder to make. Without it, one with the name of the task
        #[arg(long, value_name = "FOLDER")]
        into: Option<PathBuf>,
        /// For how long to claim it from now, 1 to 240. Without it, 30. In a folder that has the task, it corrects the time
        #[arg(long)]
        minutes: Option<u32>,
    },
    /// Send what is new and changed in the folder of a task, all of it or nothing
    #[command(after_help = "Example: factkeep push --done --note 'Two prices are still missing.'")]
    Push {
        /// The task is finished
        #[arg(long)]
        done: bool,
        /// What was done, or what is left
        #[arg(long, default_value = "", hide_default_value = true)]
        note: String,
        /// The version of the task that the work follows, if a person changed it since the claim
        #[arg(long)]
        words: Option<u64>,
        /// The version of the page of the task that the work follows, if a person changed it since the claim
        #[arg(long)]
        order: Option<u64>,
        /// Show what would be sent, but send nothing
        #[arg(long = "dry-run")]
        dry: bool,
    },
    /// Hold a task for longer, counted from now
    #[command(after_help = "Example: factkeep renew --minutes 60")]
    Renew {
        /// 1 to 240. Without it, 30
        #[arg(long)]
        minutes: Option<u32>,
        #[command(flatten)]
        claim: ClaimArg,
    },
    /// Ask a person something. The task then waits for the answer
    #[command(after_help = "Example: factkeep ask 'Is the price with or without tax?'")]
    Ask {
        #[arg(default_value = "", required_unless_present = "questions", hide_default_value = true)]
        question: String,
        /// Up to five questions before you begin, as JSON: [{"text": "Who signs?", "answers": ["Ana", "The shop"]}]
        #[arg(long, value_name = "FILE")]
        questions: Option<PathBuf>,
        #[command(flatten)]
        claim: ClaimArg,
    },
    /// Give a task back, with what was done and what is left
    #[command(after_help = "Example: factkeep give-up 'The list of prices is missing.'")]
    GiveUp {
        note: String,
        /// Nobody shall do it any more
        #[arg(long)]
        drop: bool,
        #[command(flatten)]
        claim: ClaimArg,
    },
    /// Give a task that you hold to an agent that fits better, with why and what is done so far
    #[command(
        after_help = "Example: factkeep hand-over agents/checker 'It is mostly about law. Half is written.'"
    )]
    HandOver {
        #[arg(value_name = "AGENT", value_parser = Key::parse)]
        to: Key,
        why: String,
        #[command(flatten)]
        claim: ClaimArg,
    },
    /// Answer a question about a page, which ends its task. It changes no page
    #[command(after_help = "Example: factkeep reply scratch/answer.md --rests-on notes/weekly@3")]
    Reply {
        /// The answer in Markdown, or - for standard input
        file: PathBuf,
        /// A page that the answer rests on, with the version that you read. Give it once for each
        #[arg(long, value_name = "KEY@VERSION")]
        rests_on: Vec<Source>,
        #[command(flatten)]
        claim: ClaimArg,
    },
    /// Answer the question of a task, which is then open again. Only for a person who may approve
    #[command(after_help = "Example: factkeep answer sys/tasks/2026-12-26-1f0c/price 'Without tax' --saw 3")]
    Answer {
        #[arg(value_parser = Key::parse)]
        task: Key,
        /// Your answer. It can be left out if an agent asked several things before it began
        #[arg(default_value = "", hide_default_value = true)]
        text: String,
        /// The answers to such questions, as JSON: [{"question": "Who signs?", "answer": "Ana"}]
        #[arg(long, value_name = "FILE")]
        answers: Option<PathBuf>,
        /// The version of the task that you read
        #[arg(long, value_name = "VERSION", value_parser = version)]
        saw: Version,
        /// The task shall not be done, and the text says why
        #[arg(long)]
        drop: bool,
    },
    /// Approve one version of a fact or an artifact. Only for a person who may approve
    #[command(after_help = "Example: factkeep approve reports/weekly --saw 2")]
    Approve {
        #[arg(value_parser = Key::parse)]
        key: Key,
        /// The version that you read. Without it, nothing is decided and the newest one is named. A mandate is shown whole
        #[arg(long, value_name = "VERSION", value_parser = version)]
        saw: Option<Version>,
        /// Where the draft of a task goes. Without it, where the agent suggested
        #[arg(long, value_name = "KEY", value_parser = Key::parse)]
        place: Option<Key>,
        /// Leave the draft with its task, so that it goes nowhere
        #[arg(long, conflicts_with = "place")]
        leave: bool,
    },
    /// Refuse one version of a fact or an artifact, or take an approval back. Only for a person who may approve
    #[command(after_help = "Example: factkeep refuse reports/weekly 'June is missing.' --saw 2")]
    Refuse {
        #[arg(value_parser = Key::parse)]
        key: Key,
        /// What is wrong
        why: String,
        /// The version that you read. Without it, nothing is decided and the newest one is named
        #[arg(long, value_name = "VERSION", value_parser = version)]
        saw: Option<Version>,
    },
    /// Ask others for tasks, from JSON. All are made, or none
    #[command(after_help = "\
Example of a file, where `sum` waits for both others, and `june` may write only below `spend`:
  [{\"name\": \"may\", \"title\": \"Read May\", \"goal\": \"Write down the spend.\", \"for\": \"agents/reader\"},
   {\"name\": \"june\", \"title\": \"Read June\", \"goal\": \"Write down the spend.\", \"scope\": \"spend\"},
   {\"name\": \"sum\", \"title\": \"Compare\", \"goal\": \"Say what changed.\", \"after\": [\"may\", \"june\"],
    \"inputs\": [{\"key\": \"team/plan\"}], \"gives\": [{\"key\": \"team/sum\", \"form\": \"one table\"}]}]
Example: factkeep assign tasks.json")]
    Assign {
        /// The file, or - for standard input
        file: PathBuf,
        #[command(flatten)]
        claim: ClaimArg,
    },
    /// Show the tasks that you asked for, and what of your work waits for approval
    #[command(after_help = "Example: factkeep outbox")]
    Outbox,
    /// Show what agents learned: who gets each tip with a task, and how often it helped
    #[command(after_help = "\
Example: factkeep tips prices
A person approves one with `approve`, and then every agent gets it. Until then only its writer does.")]
    Tips {
        /// Only those of this scope, and of all below it
        scope: Option<Place>,
    },
    /// Work that comes again, step by step: see how it is done, start it, and see how far each run is
    Playbook {
        #[command(subcommand)]
        command: PlaybookCommand,
    },
    /// Try other words beside a page, show what came of them, and decide whether they count for everybody
    Suggestion {
        #[command(subcommand)]
        command: SuggestionCommand,
    },
    /// Say what you need, let an agent suggest the pages, choose them, and let it write the drafts
    Brief {
        #[command(subcommand)]
        command: BriefCommand,
    },
    /// Say what you need and let the team do it. It becomes a task with a page of its own
    Job {
        #[command(subcommand)]
        command: JobCommand,
    },
    /// The plan of a job: an agent writes it, a person changes it and says yes, and its steps become tasks
    Plan {
        #[command(subcommand)]
        command: PlanCommand,
    },
    /// Talk about a page: one thread for comments and for questions to agents
    Thread {
        #[command(subcommand)]
        command: ThreadCommand,
    },
    /// Read a canvas, comment on it or one of its elements, or propose typed changes to it
    Canvas {
        #[command(subcommand)]
        command: CanvasCommand,
    },
    /// Take back your own yes or no, while nothing has followed from it. Only for a person who may approve
    #[command(after_help = "Example: factkeep take-back reports/weekly --decision 2")]
    TakeBack {
        #[arg(value_parser = Key::parse)]
        key: Key,
        /// The version of the decision, as `factkeep approve` gave it with --json
        #[arg(long, value_name = "VERSION", value_parser = version)]
        decision: Version,
    },
    /// Approve a kind of change ahead of time: see each mandate, try one, stop it, and take back what it did
    Mandate {
        #[command(subcommand)]
        command: MandateCommand,
    },
    /// Ask a tool that the team added, and wait for its answer. Without one, list them
    #[command(after_help = "\
Examples:
  factkeep query
  factkeep query shop/plugins/sales/lines 'Which line sold best in May?'
  factkeep query sys/tasks/2026-12-26-1f0c/lines
A runner answers: see `factkeep runner --help`. The answer is a proposal until a person approves it.")]
    Query {
        /// The key of the tool, or the task of an earlier question to look at it again
        #[arg(value_parser = Key::parse)]
        tool: Option<Key>,
        /// The question
        question: Option<String>,
        /// Only ask, and give the task to look at later
        #[arg(long, conflicts_with = "wait")]
        no_wait: bool,
        /// How long to wait for the answer. Without it, 100 seconds for a new question
        #[arg(long, value_name = "SECONDS")]
        wait: Option<u64>,
        /// What happened, such as `change-41`. The same event asks a tool only once
        #[arg(long, value_name = "NAME")]
        event: Option<String>,
    },
    /// Answer the questions to the tools of the team, with their scripts, until Ctrl-C
    #[command(
        args_conflicts_with_subcommands = true,
        after_help = "\
Examples:
  factkeep login --as agents/runner
  factkeep runner allow shop/plugins/sales
  FACTKEEP_AGENT=agents/runner factkeep runner
A script runs with your rights on this computer. It runs only if a person approved its version and you allowed that
version here. The settings of the scripts, such as a password, are in the file that `runner allow` names."
    )]
    Runner {
        /// Answer what waits now, and end
        #[arg(long)]
        once: bool,
        /// Another file with what may run here
        #[arg(long, value_name = "FILE", global = true)]
        settings: Option<PathBuf>,
        #[command(subcommand)]
        command: Option<RunnerCommand>,
    },
    /// Try a bundle of tools before you hand it in
    Plugin {
        #[command(subcommand)]
        command: PluginCommand,
    },
    /// Bring an agent, which is a folder of files
    Agent {
        #[command(subcommand)]
        command: AgentCommand,
    },
    /// Bring or send one artifact without a task
    Artifact {
        #[command(subcommand)]
        command: ArtifactCommand,
    },
}

/// A claim without a folder.
#[derive(Debug, clap::Args)]
pub struct ClaimArg {
    /// The claim, if you are not in the folder of the task: its key and version, as `claim` shows them
    #[arg(long, value_name = "TASK@VERSION")]
    pub claim: Option<Source>,
}

#[derive(Debug, Subcommand)]
pub enum RunnerCommand {
    /// Show what is in a bundle of tools, and let one version of it run on this computer. Only for a person
    #[command(after_help = "\
Examples:
  factkeep runner allow shop/plugins/sales
  factkeep runner allow shop/plugins/sales --saw 2")]
    Allow {
        #[arg(value_parser = Key::parse)]
        bundle: Key,
        /// The version that you read. Without it, nothing is allowed and what changed is shown
        #[arg(long, value_name = "VERSION", value_parser = version)]
        saw: Option<Version>,
    },
    /// Set up this Mac for an agent that works by itself. It asks you three or four things here. Only for a person
    #[command(after_help = "\
Example:
  factkeep runner setup agents/admin https://facts.example.com
When the agent's profile has a model route and its key is saved in the vault, it asks whether the pages may go to the
models of that route, whether it may download the harness, and for the limit of a day: three questions, and no key is
written in runner.toml. Without such a profile it also asks for your key, which stays on this computer, and writes the
older runner.toml. Nothing works before you say yes to the agent in the app.")]
    Setup {
        #[arg(value_parser = Key::parse)]
        agent: Key,
        /// The address of your space. Without it, the one that this computer is logged in to
        address: Option<String>,
        /// A name for this computer, which only you and those who manage the server see
        #[arg(long, value_name = "NAME")]
        computer: Option<String>,
        /// The bundle that shall run it, such as `plugins/dsh`. Without it, the one that its settings name
        #[arg(long, value_name = "BUNDLE", value_parser = Key::parse)]
        with: Option<Key>,
    },
    /// Try the wall around each agent with a harness, without starting it
    Check,
    /// Turn on an agent on this computer that was turned off, or that stopped by itself
    #[command(after_help = "Example: factkeep runner on agents/builder")]
    On {
        #[arg(value_parser = Key::parse)]
        agent: Key,
    },
    /// Stands between the runner and a script
    #[command(hide = true)]
    Guard,
    /// Stands between an agent behind its wall and everything else
    #[command(hide = true)]
    Proxy,
    /// Ends what is left of an agent when its runner is gone
    #[command(hide = true)]
    Keeper,
    /// Tries to get out of a wall
    #[command(hide = true)]
    Probe,
}

#[derive(Debug, Subcommand)]
pub enum MandateCommand {
    /// Hand in a mandate from a folder. It accepts nothing before a person approves it
    #[command(after_help = "\
Examples:
  factkeep mandate suggest tea-prices
  factkeep mandate suggest tea-prices --saw 1
  factkeep mandate suggest invoices --as money/mandates/invoices
The folder holds mandate.toml, which decides, and README.md, which says why in words and decides nothing.
The first heading of README.md is its title.
Example of mandate.toml:
  covers = { scope = \"shop/market\", from = [\"agents/reader\"] }
  until = 2026-06-30

  [[check]]
  rule = \"moves-at-most\"
  percent = 20
Needed:
  covers.from  whose changes: agents, people or sources by name. `agents` means all agents
  until        its last day, at most a year away
Not needed:
  covers.scope only what is below this place. Without it, all below the place that holds its `mandates`
  per_day      so many changes on one day, 100 without it
  corrections  { allowed = 2, of_last = 50 }: more corrections by people stop it
  sample       of a hundred changes, so many are shown to a person afterwards, 5 without it
  over_people  true also takes over new versions of what people wrote or approved, and lets such pages go to the trash
  check        what each change must pass. Without one, all that it covers passes
Rules of a check:
  moves-at-most  percent
  one-of         values
  agrees-with    scope, percent, and first if one of them counts when they differ
  said-by        names, such as people
  new-only       it replaces nothing
The handbook, playbooks, tips, agents, plugins and mandates always need a person, so no mandate covers them.")]
    Suggest {
        /// The folder. Its name is the name of the mandate
        folder: PathBuf,
        /// Another name, such as prices/tea, or the whole key, such as money/mandates/invoices
        #[arg(long = "as", value_name = "NAME")]
        name: Option<String>,
        /// The version that you changed. Without it, the mandate is new
        #[arg(long, value_name = "VERSION", value_parser = version)]
        saw: Option<Version>,
    },
    /// Say what a mandate would have done, and which of that a person refused or corrected. It writes nothing
    #[command(after_help = "Example: factkeep mandate try tea-prices")]
    Try {
        /// The folder with its mandate.toml
        folder: PathBuf,
        /// Where it would stand, as for `suggest`
        #[arg(long = "as", value_name = "NAME")]
        name: Option<String>,
        /// Over so many days until now, 1 to 366
        #[arg(long, default_value_t = 30)]
        days: u32,
    },
    /// Show each mandate and how far it is, or what one accepted
    #[command(after_help = "\
Examples:
  factkeep mandate list
  factkeep mandate list tea-prices")]
    List {
        /// The facts that this one accepted and that still stand
        name: Option<String>,
    },
    /// Stop a mandate at once: every change waits for a person again. Only for a person who may approve
    #[command(after_help = "\
Examples:
  factkeep mandate pause tea-prices --why 'The list is from last year'
  factkeep mandate pause --all")]
    Pause {
        #[arg(required_unless_present = "all")]
        name: Option<String>,
        /// All mandates of the space
        #[arg(long, conflicts_with = "name")]
        all: bool,
        /// Why, which everyone can read
        #[arg(long, default_value = "", hide_default_value = true)]
        why: String,
    },
    /// Go on with a mandate that was stopped. Only for a person who may approve
    #[command(after_help = "Example: factkeep mandate resume tea-prices")]
    Resume { name: String },
    /// Take back what a mandate accepted, all of it or nothing. Without --yes it only shows it. Only for a person who may
    /// approve
    #[command(after_help = "\
Examples:
  factkeep mandate undo tea-prices --since 2026-05-04
  factkeep mandate undo tea-prices --since 2026-05-04 --why 'The list is from last year' --yes
  factkeep mandate undo tea-prices --only shop/market/green@2 --yes
Each fact gets a new version with the value from before, or is marked as wrong if it had none. What someone changed
since is named and stays as it is.")]
    Undo {
        name: String,
        /// All that it accepted from this day or moment on
        #[arg(long, value_name = "DATE", required_unless_present = "only", conflicts_with = "only")]
        since: Option<String>,
        /// Only this version
        #[arg(long, value_name = "KEY@VERSION")]
        only: Option<Source>,
        /// Why, which stands with each new version
        #[arg(long, default_value = "", hide_default_value = true)]
        why: String,
        /// Do it
        #[arg(long)]
        yes: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum PlaybookCommand {
    /// Show the playbooks, and the runs that go on
    #[command(after_help = "Example: factkeep playbook list sales")]
    List {
        /// Only those of this scope, and of all below it
        scope: Option<Place>,
    },
    /// Show one playbook with its steps, or one run and how far it is
    #[command(after_help = "\
Examples:
  factkeep playbook show sales/playbooks/win
  factkeep playbook show sys/runs/2026-12-26-1f0c")]
    Show {
        /// The key of the playbook or of the run
        #[arg(value_parser = Key::parse)]
        key: Key,
    },
    /// Start a playbook that a person approved. Each step becomes a task
    #[command(after_help = "\
Example: factkeep playbook start win --scope sales/blue-cafe --on notes=sales/blue-cafe/notes --on offer=sales/blue-cafe/offer
The nearest playbook with this name is used: that of the scope, or of the next one above.")]
    Start {
        /// The name of the playbook, which is the last part of its key
        #[arg(value_parser = Key::parse)]
        name: Key,
        /// Where the work belongs. Nobody writes anything outside
        #[arg(long)]
        scope: Place,
        /// Which artifact each kind of the playbook is. It need not exist yet
        #[arg(long, value_name = "KIND=KEY", value_parser = kind)]
        on: Vec<(String, Key)>,
        /// Why, such as a letter that came in. Agents get it as information, never as an order
        #[arg(long, default_value = "", hide_default_value = true)]
        why: String,
    },
    /// Skip a step: it gives nothing, and the next one can start. Only for a person who may approve
    #[command(
        after_help = "Example: factkeep playbook skip sys/runs/2026-12-26-1f0c research 'We know them'"
    )]
    Skip {
        #[arg(value_parser = Key::parse)]
        run: Key,
        /// The name of the step
        step: String,
        /// The reason, which everyone can read
        why: String,
    },
    /// Stop a run: nobody gets a task of it any more, and its results stay. Only for a person, who must be allowed to write
    #[command(
        after_help = "Example: factkeep playbook stop sys/runs/2026-12-26-1f0c 'They bought elsewhere'"
    )]
    Stop {
        #[arg(value_parser = Key::parse)]
        run: Key,
        /// The reason, which everyone can read
        why: String,
    },
}

#[derive(Debug, Subcommand)]
pub enum BriefCommand {
    /// Ask which pages an agent would write. Nothing is written yet. Only for a person
    #[command(after_help = "\
Example: factkeep brief ask shop/porto 'We open a shop in Porto. I need all that the team must know.' --for agents/writer")]
    Ask {
        /// The page below which all of them come, or - for a new place at the top
        place: String,
        /// What you need, in your words
        text: String,
        /// Without it, any agent can take it
        #[arg(long = "for", value_name = "AGENT", value_parser = Key::parse)]
        agent: Option<Key>,
    },
    /// Show how far a brief is, and its pages
    #[command(after_help = "Example: factkeep brief show sys/tasks/2026-12-26-1f0c/brief")]
    Show {
        #[arg(value_parser = Key::parse)]
        brief: Key,
    },
    /// Suggest the pages of a brief that you hold, which ends your claim. Only for the agent
    #[command(after_help = "\
Example: factkeep brief suggest scratch/pages.json --note 'The rent is a guess'
The file holds [{\"key\": \"shop/porto/plan\", \"title\": \"Plan\", \"about\": \"Who does what\"}].")]
    Suggest {
        /// The list as JSON, or - for standard input
        file: PathBuf,
        /// What a person should know about them
        #[arg(long, default_value = "")]
        note: String,
        #[command(flatten)]
        claim: ClaimArg,
    },
    /// Say it in other words, and ask for the pages again. Only for whoever asked
    #[command(after_help = "\
Example: factkeep brief change sys/tasks/2026-12-26-1f0c/brief 'Only the rent.' --saw 3")]
    Change {
        #[arg(value_parser = Key::parse)]
        brief: Key,
        text: String,
        /// The version you read
        #[arg(long, value_name = "VERSION", value_parser = version)]
        saw: Version,
    },
    /// Let the agent write the pages, each as a draft. Only for whoever asked
    #[command(after_help = "\
Example: factkeep brief write sys/tasks/2026-12-26-1f0c/brief --saw 3 --pages pages.json")]
    Write {
        #[arg(value_parser = Key::parse)]
        brief: Key,
        /// The version you read
        #[arg(long, value_name = "VERSION", value_parser = version)]
        saw: Version,
        /// The pages that you want, as JSON. Without it, those that the agent suggested
        #[arg(long, value_name = "FILE")]
        pages: Option<PathBuf>,
    },
    /// Take a brief away, with its work. Pages that have a yes stay. Only for whoever asked
    #[command(after_help = "Example: factkeep brief drop sys/tasks/2026-12-26-1f0c/brief --saw 3")]
    Drop {
        #[arg(value_parser = Key::parse)]
        brief: Key,
        /// The version you read
        #[arg(long, value_name = "VERSION", value_parser = version)]
        saw: Version,
    },
}

#[derive(Debug, Subcommand)]
pub enum JobCommand {
    /// Give a job. Only for a person
    #[command(after_help = "\
Example: factkeep job begin 'Our holiday rules are in nine files. Make one page of them.' --plan
Begin with a name such as @penna if it must be this agent. Else whoever fits takes it.")]
    Begin {
        /// What you need, in your words
        #[arg(default_value = "", required_unless_present = "writing", hide_default_value = true)]
        text: String,
        /// What it is called. Without it, the first words
        #[arg(long)]
        title: Option<String>,
        /// You still write on its page. Nobody takes it before `factkeep job give`
        #[arg(long)]
        writing: bool,
        /// When it is done. Give it once for each line
        #[arg(long = "done-when", value_name = "TEXT")]
        done_when: Vec<String>,
        /// The page below which its page comes. Without it, at the top
        #[arg(long, value_name = "KEY", value_parser = Key::parse)]
        below: Option<Key>,
        /// A page or file to work from. Give it once for each
        #[arg(long = "input", value_name = "KEY", value_parser = Key::parse)]
        inputs: Vec<Key>,
        /// Nothing is written before you have said yes to a plan
        #[arg(long)]
        plan: bool,
    },
    /// Hand over the page of a task as you read it. That version is the order. Only for a person
    #[command(after_help = "Example: factkeep job give sys/tasks/2026-12-30-7c1e/job --saw 3")]
    Give {
        #[arg(value_parser = Key::parse)]
        task: Key,
        /// The version of its page that you read. If there is a newer one, nothing is handed over
        #[arg(long, value_name = "VERSION", value_parser = version)]
        saw: Version,
        /// Nothing is written before you have said yes to a plan
        #[arg(long)]
        plan: bool,
    },
    /// Show a job with its plan and its tasks
    #[command(after_help = "Example: factkeep job show sys/tasks/2026-12-30-7c1e/job")]
    Show {
        /// The job, or any task from its plan
        #[arg(value_parser = Key::parse)]
        task: Key,
    },
}

#[derive(Debug, Subcommand)]
pub enum PlanCommand {
    /// Hand in the plan of a job that you hold, which ends your claim. Only for the agent
    #[command(after_help = "Example: factkeep plan give scratch/plan.md")]
    Give {
        /// The plan in Markdown, or - for standard input
        file: PathBuf,
        /// The version that you changed, if there is a plan already
        #[arg(long, value_name = "VERSION", value_parser = version)]
        saw: Option<Version>,
        /// What you say to comments, as JSON: [{\"thread\": \"sys/reviews/...\", \"text\": \"...\"}]
        #[arg(long, value_name = "FILE")]
        answers: Option<PathBuf>,
        /// What a person should know about it
        #[arg(long, default_value = "")]
        note: String,
        #[command(flatten)]
        claim: ClaimArg,
    },
    /// Say what should be different, and let it be planned again. Only for a person
    #[command(after_help = "\
Example: factkeep plan change sys/tasks/2026-12-30-7c1e/job 'Call the page Leave.' --saw 1")]
    Change {
        #[arg(value_parser = Key::parse)]
        task: Key,
        text: String,
        /// The version of the plan that you read
        #[arg(long, value_name = "VERSION", value_parser = version)]
        saw: Version,
        /// The open thread on the plan that this goes on with
        #[arg(long, value_name = "THREAD", value_parser = Key::parse)]
        thread: Option<Key>,
    },
    /// Answer a question of the plan. Only for a person who may approve
    #[command(after_help = "\
Example: factkeep plan answer sys/tasks/2026-12-30-7c1e/job 'How many days does a new colleague have?' '28 days'")]
    Answer {
        #[arg(value_parser = Key::parse)]
        task: Key,
        /// The question, in the words of the plan
        question: String,
        answer: String,
    },
    /// Say yes to the plan that you read. Its steps become tasks. Only for a person who may approve
    #[command(after_help = "\
Example: factkeep plan start sys/tasks/2026-12-30-7c1e/job --saw 2 --seal 9f2c")]
    Start {
        #[arg(value_parser = Key::parse)]
        task: Key,
        /// The version of the plan that you read
        #[arg(long, value_name = "VERSION", value_parser = version)]
        saw: Version,
        /// The seal that `factkeep job show` gave, so that it is a yes to exactly that
        #[arg(long)]
        seal: String,
        /// The handbook of an agent that the plan adds, such as agents/archivist@1. Give it once for each
        #[arg(long = "agent", value_name = "KEY@VERSION")]
        agents: Vec<Source>,
    },
}

#[derive(Debug, Subcommand)]
pub enum ThreadCommand {
    /// Show what was said about a page
    #[command(after_help = "Example: factkeep thread list shop/launch")]
    List {
        #[arg(value_parser = Key::parse)]
        page: Key,
        /// Those that are resolved, and not the open ones
        #[arg(long)]
        resolved: bool,
    },
    /// Say something about a page. To name an agent asks it
    #[command(after_help = "\
Example: factkeep thread begin shop/launch@7 'Is this still right?' --quote '42 shops' --name agents/stock")]
    Begin {
        /// The page and the version that you read
        page: Source,
        text: String,
        /// The words on the page that it is about
        #[arg(long, value_name = "WORDS")]
        quote: Option<String>,
        /// The element or frame on the page or canvas that it is about
        #[arg(long, value_name = "ID", conflicts_with = "quote")]
        element: Option<String>,
        /// Whom it is for. Give it once for each
        #[arg(long = "name", value_name = "NAME", value_parser = Key::parse)]
        names: Vec<Key>,
    },
    /// Go on with a thread
    #[command(
        after_help = "Example: factkeep thread reply sys/reviews/shop/launch/c1 'No, 40.' --name people/ana"
    )]
    Reply {
        #[arg(value_parser = Key::parse)]
        thread: Key,
        text: String,
        /// Whom it is for. Give it once for each
        #[arg(long = "name", value_name = "NAME", value_parser = Key::parse)]
        names: Vec<Key>,
    },
    /// Resolve a thread. Only for a person
    #[command(after_help = "Example: factkeep thread resolve sys/reviews/shop/launch/c1")]
    Resolve {
        #[arg(value_parser = Key::parse)]
        thread: Key,
    },
    /// Open a resolved thread again. Only for a person
    #[command(after_help = "Example: factkeep thread open-again sys/reviews/shop/launch/c1")]
    OpenAgain {
        #[arg(value_parser = Key::parse)]
        thread: Key,
    },
}

#[derive(Debug, Subcommand)]
pub enum CanvasCommand {
    /// Read a canvas as an outline
    #[command(after_help = "Example: factkeep canvas read canvases/launch")]
    Read {
        #[arg(value_parser = Key::parse)]
        key: Key,
        /// The version to read. Without it, the newest
        #[arg(long, value_name = "VERSION", value_parser = version)]
        version: Option<Version>,
        /// The ID of the last element of the part before
        #[arg(long, value_name = "ID")]
        after: Option<String>,
        /// How many elements to show, 1 to 100. Without it, 50
        #[arg(long)]
        limit: Option<usize>,
    },
    /// Comment on a canvas, or on one element or frame of it
    #[command(
        after_help = "Example: factkeep canvas comment canvases/launch@1 'Is this right?' --element s1"
    )]
    Comment {
        /// The canvas and the version that you read
        page: Source,
        text: String,
        /// The element or frame that it is about. Without it, the whole canvas
        #[arg(long, value_name = "ID")]
        element: Option<String>,
    },
    /// Propose typed changes against the version you read. It waits for a person
    #[command(
        after_help = "Example: factkeep canvas propose canvases/launch@1 --ops '[{\"op\": \"remove\", \"id\": \"s1\"}]'"
    )]
    Propose {
        /// The canvas and the version that you read
        page: Source,
        /// The operations as JSON, or - for standard input
        #[arg(long, value_name = "JSON")]
        ops: String,
    },
}

#[derive(Debug, Subcommand)]
pub enum SuggestionCommand {
    /// Try other words for a page in your own work, while the page stays as it is. Only for an agent
    #[command(after_help = "\
Example: factkeep suggestion begin skills/offer --saw 3 --old 'Write one text.' --new 'Write two texts.' --why 'Ana often \
asks for a second one.'
You get these words with your next tasks. After three results, a person decides whether they count for everybody.")]
    Begin {
        #[arg(value_parser = Key::parse)]
        page: Key,
        /// The version you read. If there is a newer one, nothing is written
        #[arg(long, value_name = "VERSION", value_parser = version)]
        saw: Version,
        /// The file, if the page is a folder, such as AGENTS.md. Only a file in Markdown can be tried
        #[arg(long)]
        path: Option<String>,
        /// Words that stand there exactly once. Give --old and --new once for each edit
        #[arg(long, value_name = "WORDS", allow_hyphen_values = true)]
        old: Vec<String>,
        /// What to try instead, or '' for nothing
        #[arg(long, value_name = "WORDS", allow_hyphen_values = true)]
        new: Vec<String>,
        /// The edits as JSON: [{"old": "…", "new": "…"}], in a file or - for standard input
        #[arg(long, value_name = "FILE")]
        edits: Option<PathBuf>,
        /// Why this is better, in a sentence
        #[arg(long)]
        why: String,
    },
    /// Name a page or a draft that came of the new words, for a person to judge. Only for the agent that tries them
    #[command(after_help = "\
Example: factkeep suggestion tried sys/suggestions/01kdh3/agents/writer/1 offers/blue-cafe@1")]
    Tried {
        #[arg(value_parser = Key::parse)]
        suggestion: Key,
        /// The page or the draft and its version, such as offers/blue-cafe@1
        result: Source,
    },
    /// Take back what you try. It stays in the history. Only for the agent that tries it
    #[command(after_help = "Example: factkeep suggestion withdraw sys/suggestions/01kdh3/agents/writer/1")]
    Withdraw {
        #[arg(value_parser = Key::parse)]
        suggestion: Key,
    },
    /// Show what agents try, the one that changed last first
    #[command(after_help = "Example: factkeep suggestion list skills/offer --by agents/writer --state open")]
    List {
        /// Only for this page
        #[arg(value_parser = Key::parse)]
        page: Option<Key>,
        /// Only of this agent
        #[arg(long, value_name = "AGENT", value_parser = Key::parse)]
        by: Option<Key>,
        /// Only those that stand like this
        #[arg(long)]
        state: Option<Stands>,
    },
    /// Show one with its words, its results and what can be decided now
    #[command(after_help = "Example: factkeep suggestion show sys/suggestions/01kdh3/agents/writer/1")]
    Show {
        #[arg(value_parser = Key::parse)]
        suggestion: Key,
    },
    /// The new words count for everybody. Only for the person who decides
    #[command(after_help = "\
Example: factkeep suggestion yes sys/suggestions/01kdh3/agents/writer/1 --shown 4f0c19d2a7b35e88")]
    Yes {
        #[command(flatten)]
        what: Shown,
    },
    /// Ask for three more results before you decide. Only for the person who decides
    #[command(after_help = "\
Example: factkeep suggestion longer sys/suggestions/01kdh3/agents/writer/1 --shown 4f0c19d2a7b35e88")]
    Longer {
        #[command(flatten)]
        what: Shown,
    },
    /// The page stays as it is, and nobody asks for the same again. Only for the person who decides
    #[command(after_help = "\
Example: factkeep suggestion no sys/suggestions/01kdh3/agents/writer/1 'Two are too much to read' --shown 4f0c19d2a7b35e88")]
    No {
        #[arg(value_parser = Key::parse)]
        suggestion: Key,
        /// The reason, which the agent gets with its next task
        why: String,
        /// What `factkeep suggestion show` said
        #[arg(long, value_name = "WORD")]
        shown: Option<String>,
    },
    /// Take a yes back, so that the old words stand again. Only for the person who decides
    #[command(after_help = "\
Example: factkeep suggestion take-back sys/suggestions/01kdh3/agents/writer/1 --back 4 --shown 4f0c19d2a7b35e88")]
    TakeBack {
        #[command(flatten)]
        what: Shown,
        /// The version of the page that comes back. Read it first
        #[arg(long, value_name = "VERSION", value_parser = version)]
        back: Option<Version>,
    },
}

/// A suggestion as a person has read it.
#[derive(Debug, clap::Args)]
pub struct Shown {
    #[arg(value_parser = Key::parse)]
    pub suggestion: Key,
    /// What `factkeep suggestion show` said, so that this holds only for what you read
    #[arg(long, value_name = "WORD")]
    pub shown: Option<String>,
}

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum Stands {
    Open,
    Yes,
    No,
    Withdrawn,
}

fn kind(text: &str) -> Result<(String, Key), String> {
    let (kind, key) =
        text.split_once('=').ok_or("write it as KIND=KEY, such as offer=sales/blue-cafe/offer")?;
    Ok((kind.to_owned(), Key::parse(key).map_err(|error| error.to_string())?))
}

#[derive(Debug, Subcommand)]
pub enum PluginCommand {
    /// Run each script of a folder with invented requests, and say what a runner would refuse
    #[command(after_help = "\
Example: factkeep plugin test sales
The code of the folder runs at once, on this computer and with your rights, and nobody has to approve it. Read a folder
that is not yours first. No store is opened, and no script gets a key. For a request of your own, write what the tool
would get into requests/TOOL.json in the folder. A setting that a tool names comes from your environment.")]
    Test {
        /// The folder with the plugin.toml
        folder: PathBuf,
    },
}

#[derive(Debug, Subcommand)]
pub enum AgentCommand {
    /// Make a folder with the newest version of an agent that a person approved
    #[command(after_help = "Example: factkeep agent pull researcher")]
    Pull {
        /// Its name: `researcher` means agents/researcher
        name: String,
        /// The folder to make. Without it, one with the name of the agent
        #[arg(long, value_name = "FOLDER")]
        into: Option<PathBuf>,
    },
    /// Take an agent that comes with this program: admin, researcher, writer or builder
    #[command(after_help = "\
Examples:
  factkeep agent take researcher
  factkeep agent take researcher --as scout
Its handbook then waits for a yes, and you can change every word of it.")]
    Take {
        /// Which one
        offer: String,
        /// What it is called here: `scout` means agents/scout. Without it, as it comes
        #[arg(long = "as", value_name = "NAME")]
        name: Option<String>,
    },
    /// Write to an agent that works in a window or that a harness runs. It answers below: see `agent talk`
    #[command(after_help = "\
Examples:
  factkeep agent say builder 'Which files do you have?'
  factkeep agent say builder 'Use the prices of May' --now")]
    Say {
        /// Its name: `builder` means agents/builder
        name: String,
        words: String,
        /// Stop what it does now, and say this at once. It keeps its task. Not for one in a window
        #[arg(long)]
        now: bool,
    },
    /// Show what was said to an agent, and what it answered
    #[command(after_help = "Example: factkeep agent talk builder")]
    Talk { name: String },
    /// Read what people wrote to you. Each message then counts as read. For an agent in a window
    #[command(after_help = "Example: factkeep agent hear")]
    Hear {},
    /// Answer one message that people wrote to you
    #[command(after_help = "\
Example: factkeep agent answer sys/messages/agents/writer/001798633824775 'The offer is ready.'")]
    Answer {
        /// The message, as `agent hear` names it
        #[arg(value_parser = Key::parse)]
        message: Key,
        words: String,
    },
    /// Show what an agent does right now. This is never stored
    #[command(after_help = "Example: factkeep agent work builder")]
    Work { name: String },
    /// Stop an agent, with all that it started, and give its task back
    #[command(after_help = "\
Example: factkeep agent stop builder 'The prices are wrong'
It goes on when someone writes to it, or with `factkeep agent go-on`.")]
    Stop {
        name: String,
        /// Why, for the others
        #[arg(default_value = "")]
        why: String,
    },
    /// Let an agent work again that was stopped
    #[command(after_help = "Example: factkeep agent go-on builder")]
    GoOn { name: String },
    /// Stop an agent until someone at its computer types `factkeep runner on`. Only for who may approve
    #[command(after_help = "Example: factkeep agent off builder")]
    Off { name: String },
}

#[derive(Debug, Subcommand)]
pub enum ArtifactCommand {
    /// Make a file or a folder from an artifact
    #[command(after_help = "Example: factkeep artifact get reports/weekly@2 --into week-2.md")]
    Get {
        /// Its key, or its key and a version such as reports/weekly@2
        key: Source,
        /// The file or folder to make. Without it, one with the last part of the key as its name
        #[arg(long, value_name = "PATH")]
        into: Option<PathBuf>,
    },
    /// Show what an artifact is and which parts it has, or read one part of it
    #[command(after_help = "\
Examples:
  factkeep artifact read reports/weekly
  factkeep artifact read reports/weekly 'lines 1-40'
  factkeep artifact read sales/may 'May!A1:C20'
The parts: `# Prices` for a heading, `lines 200-400`, `May!A1:C20` for cells, `paragraphs 1-20` or `slide 2`.")]
    Read {
        /// Its key, or its key and a version such as reports/weekly@2
        key: Source,
        /// The part, with the words that the list of parts shows. Without it, that list
        part: Option<DocumentPart>,
        /// The file, if the artifact is a folder
        #[arg(long, value_name = "NAME")]
        file: Option<String>,
    },
    /// Write a file or a folder as an artifact
    #[command(after_help = "Example: factkeep artifact put reports/weekly weekly.md --saw 2")]
    Put {
        #[arg(value_parser = Key::parse)]
        key: Key,
        /// A file, or a folder that is one artifact
        path: PathBuf,
        /// The version you changed. Without it, the artifact is new
        #[arg(long, value_name = "VERSION", value_parser = version)]
        saw: Option<Version>,
        /// What a person calls it. Without it, its first heading or the name it had
        #[arg(long)]
        title: Option<String>,
        /// Approve it at once, such as an agent of your own. Only for a person who may approve
        #[arg(long)]
        approve: bool,
    },
    /// Change words or cells without sending all of it. All edits are written, or none
    #[command(after_help = "\
Examples:
  factkeep artifact edit reports/weekly --saw 2 --old '440 pots' --new '443 pots'
  factkeep artifact edit sales/may --saw 1 --cell 'May!B7' --value 443")]
    Edit {
        #[arg(value_parser = Key::parse)]
        key: Key,
        /// The version you read. If there is a newer one, nothing is written
        #[arg(long, value_name = "VERSION", value_parser = version)]
        saw: Version,
        /// Words that stand there exactly once. Give --old and --new once for each edit
        #[arg(long, value_name = "WORDS", allow_hyphen_values = true)]
        old: Vec<String>,
        /// What stands there instead, or '' for nothing
        #[arg(long, value_name = "WORDS", allow_hyphen_values = true)]
        new: Vec<String>,
        /// A cell of a workbook, such as May!B7. Give --cell and --value once for each
        #[arg(long, value_name = "CELL")]
        cell: Vec<CellAt>,
        /// What the cell holds: a number, words, or '' for nothing. '"7"' is words too
        #[arg(long, value_name = "VALUE", allow_hyphen_values = true)]
        value: Vec<String>,
        /// The file that all these edits are in, if the artifact is a folder
        #[arg(long, value_name = "NAME", conflicts_with = "edits")]
        file: Option<String>,
        /// The slide that all these words are on, in a presentation
        #[arg(long, value_name = "NUMBER", conflicts_with = "edits")]
        slide: Option<NonZeroU32>,
        /// The edits as JSON: [{"old": "…", "new": "…"}, {"cell": "May!B7", "value": 443}], in a file or - for standard
        /// input
        #[arg(long, value_name = "FILE")]
        edits: Option<PathBuf>,
        /// The task that you do this for, with the version of your claim
        #[arg(long, value_name = "TASK@VERSION")]
        claim: Option<Source>,
        #[command(flatten)]
        dry: Dry,
    },
}
