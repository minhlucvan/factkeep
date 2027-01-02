use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use factkeep_app::{Address, AnyStore, Error, from_toml, worker};
use factkeep_contract::wire::Refusal;
use factkeep_contract::{
    Artifact, At, Author, Body, Clock, CommitId, Dependency, Drafted, Folder, Heard, Key, Mandate, Page,
    Question, Record, Review, Saying, Seat, Store, TryState, Version,
};
use factkeep_store_remote::{Client, RemoteStore};
use factkeep_team::files::{Files, Hash};
use factkeep_team::shapes::{
    AcceptedAsk, AcceptedList, Answer, AnswerPlan, Ask, AskBrief, Assign, Assigned, BeginJob, BeginThread,
    BeginTry, Board, BoardAsk, BoardLine, BriefAsk, BriefShown, CanvasProposalDone, CanvasShown, ChangeBrief,
    ChangePlan, Changes, ClaimAsk, Claimed, DecideHandIn, DecideTry, Decided, DocumentRead, DropBrief,
    GivePlan, GiveTask, GiveUp, HandInShown, HandInSpace, HandIns, HandOver, HandedIn, HearMessage, Held,
    Inbox, JobShown, Judge, Line, MandateList, Messages, MessagesAsk, NameResult, Outbox, PauseMandate,
    PlaybookLine, PlaybookList, PlaybooksAsk, ProposeCanvas, Push, Pushed, Queried, Query, ReadCanvas,
    ReadDocument, Reply, ReplyInThread, ResumeMandate, Role, RunList, RunStory, RunsAsk, SaidInThread, Skip,
    Stage, Start, StartPlan, Started, Stop, SuggestPages, TakeBack, TellWork, Thread, Threads, ThreadsAsk,
    TipList, TipsAsk, TookBack, ToolList, Tried, Tries, TriesAsk, TriggerAsk, Triggered, TryMandate,
    TryShown, TurnThread, UndoMandate, Undone, Who, WithdrawHandIn, WithdrawTry, Work, WriteBrief,
    WriteMessage,
};
use factkeep_team::workspace::{Desk, LARGEST};
use factkeep_team::{Team, approved_version, folder_of};
use pollster::block_on;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::locate;
use crate::problem::Problem;

/// Agents, each with the tasks that wait for it.
pub type Beside = BTreeMap<Key, Vec<String>>;

/// The longest that a server is asked to wait at once.
const WAIT: u64 = 50;
/// How many pages of a handbook stand in an order with their words. The others are named.
const MOST_PAGES: usize = 50;
/// How many suggestions are read at once.
const PART: usize = 100;
/// So often is a store without a server looked at while something is awaited.
const HERE: Duration = Duration::from_millis(500);

fn needs_a_server() -> factkeep_team::Error {
    factkeep_team::Error::Invalid(
        "a job and its plan need a server, which knows the people and the links of the space: start one with `factkeep \
         serve`, and log in to it"
            .into(),
    )
}

/// Who works in which place.
pub struct Me {
    pub name: String,
    /// The address of the store or the server.
    pub store: String,
    /// The workspace on that server.
    pub workspace: Option<String>,
    /// Why this running copy writes nothing more, if a person put another window in its place.
    pub replaced: Option<String>,
}

/// A question that can be taken now.
pub struct Waits {
    pub task: Key,
    pub question: Question,
    /// The agent that it is for, if no script answers it.
    pub agent: Option<Key>,
}

/// Where the tasks are. Here and on a server the same is asked and answered.
pub struct Office {
    store: Arc<AnyStore>,
    side: Side,
    /// Which agent works here, if it logged in on this computer.
    pub agent: Option<Key>,
}

enum Side {
    Here { team: Box<Team<AnyStore>>, files: PathBuf, who: Who, named: String },
    There(Client),
}

pub type Answered<T> = Result<T, Box<Refusal>>;

pub(crate) fn refused(error: &factkeep_team::Error) -> Box<Refusal> {
    let report = error.report();
    Box::new(Refusal { taken: report.taken, ..*refusal(report.code, report.message) })
}

pub fn refusal(code: &str, message: String) -> Box<Refusal> {
    Box::new(Refusal { code: code.into(), message, current: None, store: None, taken: None })
}

/// The folder of the files that are too large for a store on this computer. It may not be there yet.
pub fn files_of(address: &Address) -> Option<PathBuf> {
    match address {
        Address::Memory | Address::Remote(_) => None,
        Address::Sqlite(file) => {
            let mut name = file.file_name()?.to_owned();
            name.push(".files");
            Some(file.with_file_name(name))
        }
        // The dot keeps it out of the notes.
        Address::Vault(folder) => Some(folder.join(".factkeep").join("files")),
    }
}

/// The page where a person decides about a key. The address of the app ends with a slash.
pub fn page(app: &str, key: &Key) -> String {
    match key.as_str().strip_prefix("sys/tasks/") {
        Some(task) => format!("{app}t/{task}"),
        // The app leads on from there to all that a mandate says. A text that lies among them opens there too.
        None if Mandate::is_place(key) => format!("{app}pages/{key}"),
        None => format!("{app}w/{key}"),
    }
}

/// The page of a text, where a person reads and writes it. Only a page of text stands there: at the place of a plain
/// fact the app shows an empty page, and a handbook gets its yes where its tools and its rights stand too.
pub fn text_page(app: &str, key: &Key) -> String {
    match key.as_str() {
        name if name.starts_with("sys/") || name.starts_with("agents/") => page(app, key),
        name => format!("{app}pages/{name}"),
    }
}

/// The page of any key. Of what the program keeps for itself, only tasks, their drafts and the rules of folders have one.
pub fn page_of(app: &str, key: &Key) -> Option<String> {
    let has_page = !key.as_str().starts_with("sys/")
        || key.as_str().starts_with("sys/tasks/")
        || Drafted::task(key).is_some()
        || Folder::is_place(key);
    has_page.then(|| page(app, key))
}

/// A server does not know under which address it was reached, so it names its pages without one.
pub fn whole_pages(address: &str, words: &str) -> String {
    words.replace("`/w/", &format!("`{address}/w/"))
}

fn on_the_page(page: &str) -> Problem {
    let message = format!(
        "the login of this computer decides nothing: open {page} in your browser and decide there. In the terminal, \
         only your own key in FACTKEEP_KEY decides"
    );
    Problem::new("forbidden", message)
}

/// Who works on a store without a server. It is what the caller says, as with the author of a fact.
fn who(author: &Author, instance: &str) -> Result<Who, Problem> {
    let (name, role) = match (&author.agent, &author.person) {
        (Some(agent), _) => (agent, Role::Work),
        (None, Some(person)) => (person, Role::Approve),
        (None, None) => {
            return Err(Error::Invalid(
                "a store without a server does not know who you are: set FACTKEEP_AGENT to the name of an agent, \
                 such as researcher, or FACTKEEP_PERSON to your own name"
                    .into(),
            )
            .into());
        }
    };
    let name = worker(author).ok_or_else(|| {
        Error::Invalid(format!(
            "`{name}` cannot be the name of a worker: use letters from a to z, digits and `-`"
        ))
    })?;
    Ok(Who { name, role, instance: instance.to_owned(), chosen: true, model: author.model.clone() })
}

impl Office {
    fn there(client: Client, agent: Option<Key>) -> Self {
        let store = Arc::new(AnyStore::Remote(RemoteStore::new(client.clone())));
        Self { store, side: Side::There(client), agent }
    }

    /// Opens the place for an agent that logged in on this computer, or gives `None` if it did not. A store without a
    /// server knows no logins.
    pub fn open_as(
        agent: &Key,
        address: &Address,
        here: &Path,
        instance: &str,
        clock: Clock,
    ) -> Result<Option<Self>, Problem> {
        if let Address::Remote(server) = address {
            let client = locate::client_of(agent, server, instance)?;
            return Ok(client.map(|client| Self::there(client, Some(agent.clone()))));
        }
        let author = Author { agent: Some(agent.to_string()), ..Author::default() };
        Self::open(address, None, here, &author, instance, clock).map(Some)
    }

    /// Opens the place at an address, as this running copy.
    pub fn open(
        address: &Address,
        typed: Option<&str>,
        here: &Path,
        author: &Author,
        instance: &str,
        clock: Clock,
    ) -> Result<Self, Problem> {
        if let Address::Remote(server) = address {
            let (client, agent) = locate::client(server, typed, here, author, instance)?;
            return Ok(Self::there(client, agent));
        }
        let Some(files) = files_of(address) else {
            let problem = "`memory://` forgets every task when the command ends: use a server, `vault://` or `sqlite://`";
            return Err(Error::Address(problem.into()).into());
        };
        let who = who(author, instance)?;
        let store = Arc::new(AnyStore::open(address, clock.clone())?);
        let seen = Files::seen(&files);
        let small = Files::seen(&files);
        let whole = Files::seen(&files);
        let made = files.clone();
        let team = Team::new(Arc::clone(&store), clock)
            .with_files(move |_, value| seen.check(value))
            .with_reader(move |sha256| small.small(sha256))
            .with_opener(move |sha256| whole.whole(sha256))
            .with_keeper(move |mut bytes| {
                let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
                let kept = Files::open(&made).and_then(|files| files.put(&mut bytes, None, size));
                kept.map(|_| ()).map_err(|error| error.to_string())
            });
        let team = Box::new(team);
        Ok(Self { store, side: Side::Here { team, files, who, named: address.to_string() }, agent: None })
    }

    fn ask_there<Q: Serialize, A: DeserializeOwned>(client: &Client, what: &str, ask: &Q) -> Answered<A> {
        let answer = client.tell(&format!("/v1/team/{what}"), ask);
        answer.map_err(|refusal| {
            Box::new(Refusal { message: whole_pages(client.address(), &refusal.message), ..*refusal })
        })
    }

    /// What a person does so that this version is approved, to come after "a person".
    pub fn how_to_approve(&self, key: &Key, version: Version) -> String {
        match &self.side {
            Side::Here { .. } => format!("runs `factkeep approve {key} --saw {}`", version.0),
            Side::There(client) => format!("approves it at {}", page(&format!("{}/", client.address()), key)),
        }
    }

    /// Looks into the inbox, and waits for a task that is ready if it shall: for ever, or this many seconds.
    pub fn inbox(&self, wait: Option<Option<u64>>) -> Answered<Inbox> {
        let start = Instant::now();
        loop {
            let left = match wait {
                None => 0,
                Some(None) => WAIT,
                Some(Some(most)) => most.saturating_sub(start.elapsed().as_secs()).min(WAIT),
            };
            let mut inbox: Inbox = match &self.side {
                Side::Here { team, who, .. } => block_on(team.inbox(who)).map_err(|error| refused(&error))?,
                Side::There(client) => client.ask("/v1/team/inbox", &json!({"wait": left}))?,
            };
            if left == 0 || !inbox.ready.is_empty() {
                if let (Side::There(client), Some(place)) = (&self.side, &mut inbox.decide_at) {
                    *place = format!("{}{place}", client.address());
                }
                return Ok(inbox);
            }
            if matches!(self.side, Side::Here { .. }) {
                std::thread::sleep(Duration::from_secs(1));
            }
        }
    }

    pub fn outbox(&self) -> Answered<Outbox> {
        match &self.side {
            Side::Here { team, who, .. } => block_on(team.outbox(who)).map_err(|error| refused(&error)),
            Side::There(client) => client.ask("/v1/team/outbox", &json!({})),
        }
    }

    pub fn read_document(&self, ask: &ReadDocument) -> Answered<DocumentRead> {
        match &self.side {
            Side::Here { team, who, .. } => {
                block_on(team.read_document(who, ask)).map_err(|error| refused(&error))
            }
            Side::There(client) => client.ask("/v1/ask/document", ask),
        }
    }

    pub fn tips(&self, ask: &TipsAsk) -> Answered<TipList> {
        match &self.side {
            Side::Here { team, who, .. } => block_on(team.tips(who, ask)).map_err(|error| refused(&error)),
            Side::There(client) => client.ask("/v1/team/tips", &json!(ask)),
        }
    }

    /// Asks the same here or on a server.
    fn either<Q: Serialize, A: DeserializeOwned>(
        &self,
        what: &str,
        ask: &Q,
        here: impl FnOnce(&Team<AnyStore>, &Who) -> Result<A, factkeep_team::Error>,
    ) -> Answered<A> {
        match &self.side {
            Side::Here { team, who, .. } => here(team, who).map_err(|error| refused(&error)),
            Side::There(client) => Self::ask_there(client, what, ask),
        }
    }

    pub fn mandates(&self) -> Answered<MandateList> {
        match &self.side {
            Side::Here { team, who, .. } => block_on(team.mandates(who)).map_err(|error| refused(&error)),
            Side::There(client) => client.get("/v1/mandates"),
        }
    }

    /// The facts that a mandate accepted and that still stand.
    pub fn accepted(&self, ask: &AcceptedAsk) -> Answered<AcceptedList> {
        match &self.side {
            Side::Here { team, who, .. } => {
                block_on(team.accepted(who, ask)).map_err(|error| refused(&error))
            }
            Side::There(client) => client.get(&format!("/v1/accepted?mandate={}", ask.mandate)),
        }
    }

    pub fn try_mandate(&self, ask: &TryMandate) -> Answered<Tried> {
        match &self.side {
            Side::Here { team, who, .. } => {
                block_on(team.try_mandate(who, ask)).map_err(|error| refused(&error))
            }
            Side::There(client) => client.tell("/v1/ask/mandate", ask),
        }
    }

    pub fn pause_mandates(&self, ask: &PauseMandate) -> Answered<MandateList> {
        match &self.side {
            Side::Here { team, who, .. } => {
                block_on(team.pause_mandates(who, ask)).map_err(|error| refused(&error))
            }
            Side::There(client) => client.tell("/v1/do/mandate.pause", ask),
        }
    }

    pub fn resume_mandate(&self, ask: &ResumeMandate) -> Answered<MandateList> {
        match &self.side {
            Side::Here { team, who, .. } => {
                block_on(team.resume_mandate(who, ask)).map_err(|error| refused(&error))
            }
            Side::There(client) => client.tell("/v1/do/mandate.resume", ask),
        }
    }

    pub fn undo_mandate(&self, ask: &UndoMandate) -> Answered<Undone> {
        match &self.side {
            Side::Here { team, who, .. } => block_on(team.undo(who, ask)).map_err(|error| refused(&error)),
            Side::There(client) => client.tell("/v1/do/mandate.undo", ask),
        }
    }

    pub fn playbooks(&self, ask: &PlaybooksAsk) -> Answered<PlaybookList> {
        self.either("playbooks", ask, |team, who| block_on(team.playbooks(who, ask)))
    }

    pub fn playbook(&self, key: &Key) -> Answered<PlaybookLine> {
        self.either("playbook", &json!({"key": key}), |team, who| block_on(team.playbook(who, key)))
    }

    pub fn runs(&self, ask: &RunsAsk) -> Answered<RunList> {
        self.either("runs", ask, |team, who| block_on(team.runs(who, ask)))
    }

    pub fn run(&self, run: &Key) -> Answered<RunStory> {
        self.either("run", &json!({"run": run}), |team, who| block_on(team.run(who, run)))
    }

    /// Makes a run of a playbook, with a task for each step.
    pub fn start(&self, ask: &Start) -> Answered<Started> {
        self.either("start", ask, |team, who| block_on(team.start(who, ask)))
    }

    pub fn skip(&self, ask: &Skip) -> Answered<RunStory> {
        self.either("skip", ask, |team, who| block_on(team.skip(who, ask)))
    }

    pub fn stop(&self, ask: &Stop) -> Answered<RunStory> {
        self.either("stop", ask, |team, who| block_on(team.stop(who, ask)))
    }

    /// Does one of the actions that a server has below `/v1/do/`.
    fn does<Q: Serialize, A: DeserializeOwned>(
        &self,
        what: &str,
        ask: &Q,
        here: impl FnOnce(&Team<AnyStore>, &Who) -> Result<A, factkeep_team::Error>,
    ) -> Answered<A> {
        match &self.side {
            Side::Here { team, who, .. } => here(team, who).map_err(|error| refused(&error)),
            Side::There(client) => client.tell(&format!("/v1/do/{what}"), ask),
        }
    }

    pub fn ask_brief(&self, ask: &AskBrief) -> Answered<BriefShown> {
        self.does("brief.ask", ask, |team, who| block_on(team.ask_brief(who, ask)))
    }

    pub fn suggest_pages(&self, ask: &SuggestPages) -> Answered<BriefShown> {
        self.does("brief.suggest", ask, |team, who| block_on(team.suggest_pages(who, ask)))
    }

    pub fn change_brief(&self, ask: &ChangeBrief) -> Answered<BriefShown> {
        self.does("brief.change", ask, |team, who| block_on(team.change_brief(who, ask)))
    }

    pub fn write_brief(&self, ask: &WriteBrief) -> Answered<BriefShown> {
        self.does("brief.write", ask, |team, who| block_on(team.write_brief(who, ask)))
    }

    pub fn drop_brief(&self, ask: &DropBrief) -> Answered<BriefShown> {
        self.does("brief.drop", ask, |team, who| block_on(team.drop_brief(who, ask)))
    }

    pub fn brief(&self, brief: &Key) -> Answered<BriefShown> {
        match &self.side {
            Side::Here { team, who, .. } => {
                block_on(team.brief(who, &BriefAsk { brief: brief.clone() })).map_err(|error| refused(&error))
            }
            Side::There(client) => client.get(&format!("/v1/brief?brief={brief}")),
        }
    }

    pub fn hand_over(&self, ask: &HandOver) -> Answered<Line> {
        self.does("task.hand_over", ask, |team, who| block_on(team.hand_over(who, ask)))
    }

    /// Hands over a page of work. Only a server knows where the links on it lead.
    pub fn give_task(&self, ask: &GiveTask) -> Answered<Line> {
        self.does("task.give", ask, |_, _| Err(needs_a_server()))
    }

    /// Does something with a job. A server knows who the people of a plan are and where its links lead, and a store alone
    /// does not. Without that, an agent could get the step of a person.
    fn of_a_job<Q: Serialize>(&self, what: &str, ask: &Q) -> Answered<JobShown> {
        self.does(what, ask, |_, _| Err(needs_a_server()))
    }

    pub fn begin_job(&self, ask: &BeginJob) -> Answered<JobShown> {
        self.of_a_job("job.begin", ask)
    }

    pub fn give_plan(&self, ask: &GivePlan) -> Answered<JobShown> {
        self.of_a_job("plan.give", ask)
    }

    pub fn change_plan(&self, ask: &ChangePlan) -> Answered<JobShown> {
        self.of_a_job("plan.change", ask)
    }

    pub fn answer_plan(&self, ask: &AnswerPlan) -> Answered<JobShown> {
        self.of_a_job("plan.answer", ask)
    }

    pub fn start_plan(&self, ask: &StartPlan) -> Answered<JobShown> {
        self.of_a_job("plan.start", ask)
    }

    pub fn job(&self, task: &Key) -> Answered<JobShown> {
        match &self.side {
            Side::Here { .. } => Err(refused(&needs_a_server())),
            Side::There(client) => client.get(&format!("/v1/job?task={task}")),
        }
    }

    pub fn threads(&self, ask: &ThreadsAsk) -> Answered<Threads> {
        match &self.side {
            Side::Here { team, who, .. } => block_on(team.threads(who, ask)).map_err(|error| refused(&error)),
            Side::There(client) => {
                client.get(&format!("/v1/page/threads?page={}&resolved={}", ask.page, ask.resolved))
            }
        }
    }

    pub fn begin_thread(&self, ask: &BeginThread) -> Answered<SaidInThread> {
        self.does("thread.begin", ask, |team, who| block_on(team.begin_thread(who, ask)))
    }

    pub fn read_canvas(&self, ask: &ReadCanvas) -> Answered<CanvasShown> {
        match &self.side {
            Side::Here { team, who, .. } => {
                block_on(team.read_canvas(who, ask)).map_err(|error| refused(&error))
            }
            Side::There(client) => {
                let mut path = format!("/v1/canvas?key={}", ask.key);
                if let Some(version) = ask.version {
                    path.push_str(&format!("&version={}", version.0));
                }
                if let Some(after) = &ask.after {
                    path.push_str(&format!("&after={after}"));
                }
                if let Some(limit) = ask.limit {
                    path.push_str(&format!("&limit={limit}"));
                }
                client.get(&path)
            }
        }
    }

    pub fn propose_canvas(&self, ask: &ProposeCanvas) -> Answered<CanvasProposalDone> {
        self.does("canvas.propose", ask, |team, who| block_on(team.propose_canvas(who, ask)))
    }

    pub fn reply_in_thread(&self, ask: &ReplyInThread) -> Answered<SaidInThread> {
        self.does("thread.reply", ask, |team, who| block_on(team.reply_in_thread(who, ask)))
    }

    pub fn resolve_thread(&self, ask: &TurnThread) -> Answered<Thread> {
        self.does("thread.resolve", ask, |team, who| block_on(team.resolve_thread(who, ask)))
    }

    pub fn open_thread_again(&self, ask: &TurnThread) -> Answered<Thread> {
        self.does("thread.open_again", ask, |team, who| block_on(team.open_thread_again(who, ask)))
    }

    pub fn take_back(&self, ask: &TakeBack) -> Answered<TookBack> {
        self.does("page.take_back", ask, |team, who| block_on(team.take_back(who, ask)))
    }

    /// Hands in the files of a space. On a store without a server everybody may read all of it.
    pub fn hand_in(&self, ask: &HandInSpace) -> Answered<HandedIn> {
        self.does("hand_in.begin", ask, |team, who| block_on(team.hand_in(who, ask, |_| true)))
    }

    pub fn withdraw_hand_in(&self, ask: &WithdrawHandIn) -> Answered<Dependency> {
        self.does("hand_in.withdraw", ask, |team, who| block_on(team.withdraw_hand_in(who, ask)))
    }

    pub fn decide_hand_in(&self, ask: &DecideHandIn) -> Answered<Dependency> {
        self.does("hand_in.decide", ask, |team, who| block_on(team.decide_hand_in(who, ask, |_| true)))
    }

    pub fn take_back_hand_in(
        &self,
        ask: &factkeep_team::shapes::BackHandIn,
    ) -> Answered<factkeep_team::shapes::HandedBack> {
        self.does("hand_in.back", ask, |team, who| block_on(team.take_back_hand_in(who, ask)))
    }

    /// What was handed in and waits.
    pub fn hand_ins(&self) -> Answered<HandIns> {
        match &self.side {
            Side::Here { team, who, .. } => {
                block_on(team.hand_ins(who, |_| true)).map_err(|error| refused(&error))
            }
            Side::There(client) => client.get("/v1/hand-ins"),
        }
    }

    pub fn one_hand_in(&self, key: &Key) -> Answered<HandInShown> {
        match &self.side {
            Side::Here { team, who, .. } => {
                block_on(team.one_hand_in(who, key, |_| true)).map_err(|error| refused(&error))
            }
            // A key has only signs that an address can hold.
            Side::There(client) => client.get(&format!("/v1/hand-in?key={key}")),
        }
    }

    /// Does something with what an agent tries, here or on a server.
    fn try_words<Q: Serialize>(
        &self,
        what: &str,
        ask: &Q,
        here: impl FnOnce(&Team<AnyStore>, &Who) -> Result<Dependency, factkeep_team::Error>,
    ) -> Answered<Dependency> {
        match &self.side {
            Side::Here { team, who, .. } => here(team, who).map_err(|error| refused(&error)),
            Side::There(client) => client.tell(&format!("/v1/do/suggestion.{what}"), ask),
        }
    }

    pub fn begin_try(&self, ask: &BeginTry) -> Answered<Dependency> {
        self.try_words("begin", ask, |team, who| block_on(team.begin_try(who, ask)))
    }

    pub fn name_result(&self, ask: &NameResult) -> Answered<Dependency> {
        self.try_words("tried", ask, |team, who| block_on(team.name_result(who, ask)))
    }

    pub fn withdraw_try(&self, ask: &WithdrawTry) -> Answered<Dependency> {
        self.try_words("withdraw", ask, |team, who| block_on(team.withdraw_try(who, ask)))
    }

    pub fn decide_try(&self, ask: &DecideTry) -> Answered<Dependency> {
        self.try_words("decide", ask, |team, who| block_on(team.decide_try(who, ask)))
    }

    /// One suggestion, with all that a person needs to decide.
    pub fn one_try(&self, key: &Key) -> Answered<TryShown> {
        match &self.side {
            Side::Here { team, who, .. } => block_on(team.one_try(who, key)).map_err(|error| refused(&error)),
            // A key has only signs that an address can hold.
            Side::There(client) => client.get(&format!("/v1/suggestion?key={key}")),
        }
    }

    /// All suggestions that fit, however many parts they come in.
    pub fn tries(&self, page: Option<&Key>, by: Option<&Key>, state: Option<TryState>) -> Answered<Tries> {
        let mut all = Tries::default();
        let mut cursor: Option<String> = None;
        loop {
            let part = match &self.side {
                Side::Here { team, who, .. } => {
                    let after = all.next.take();
                    let ask =
                        TriesAsk { page: page.cloned(), by: by.cloned(), state, after, limit: Some(PART) };
                    block_on(team.tries(who, &ask)).map_err(|error| refused(&error))?
                }
                Side::There(client) => {
                    let state = state.map(|state| json!(state).as_str().unwrap_or_default().to_owned());
                    let words = [
                        ("page", page.map(Key::to_string)),
                        ("by", by.map(Key::to_string)),
                        ("state", state),
                        ("cursor", cursor.take()),
                    ];
                    let words =
                        words.into_iter().filter_map(|(name, word)| Some(format!("&{name}={}", word?)));
                    let mut part: Value =
                        client.get(&format!("/v1/suggestions?limit={PART}{}", words.collect::<String>()))?;
                    // On a server the word to go on with is its own, and no key.
                    cursor = part["next"].take().as_str().map(str::to_owned);
                    serde_json::from_value(part).map_err(|error| {
                        refusal("network", format!("the suggestions cannot be read: {error}"))
                    })?
                }
            };
            all.suggestions.extend(part.suggestions);
            (all.total, all.unreadable, all.next) = (part.total, part.unreadable, part.next);
            if all.next.is_none() && cursor.is_none() {
                return Ok(all);
            }
        }
    }

    pub fn me(&self) -> Answered<Me> {
        match &self.side {
            Side::Here { who, named, .. } => {
                Ok(Me { name: who.name.to_string(), store: named.clone(), workspace: None, replaced: None })
            }
            Side::There(client) => {
                let me: Value = client.get("/v1/me")?;
                let word = |name: &str| me[name].as_str().map(str::to_owned);
                Ok(Me {
                    name: word("name").unwrap_or_default(),
                    store: client.address().to_owned(),
                    workspace: word("workspace"),
                    replaced: word("replaced"),
                })
            }
        }
    }

    pub fn tools(&self) -> Answered<ToolList> {
        match &self.side {
            Side::Here { team, who, .. } => block_on(team.tools(who)).map_err(|error| refused(&error)),
            Side::There(client) => client.ask("/v1/team/tools", &json!({})),
        }
    }

    pub fn query(&self, ask: &Query) -> Answered<Queried> {
        match &self.side {
            Side::Here { team, who, .. } => block_on(team.query(who, ask)).map_err(|error| refused(&error)),
            Side::There(client) => Self::ask_there(client, "query", ask),
        }
    }

    /// Asks what the triggers of these bundles ask.
    pub fn trigger(&self, ask: &TriggerAsk) -> Answered<Triggered> {
        match &self.side {
            Side::Here { team, who, .. } => block_on(team.trigger(who, ask)).map_err(|error| refused(&error)),
            Side::There(client) => {
                let mut done: Triggered = Self::ask_there(client, "trigger", ask)?;
                done.quiet.values_mut().for_each(|why| *why = whole_pages(client.address(), why));
                Ok(done)
            }
        }
    }

    /// How far a question is, and its answer, after at most so many seconds.
    pub fn queried(&self, task: &Key, wait: u64) -> Answered<Queried> {
        let start = Instant::now();
        loop {
            let left = wait.saturating_sub(start.elapsed().as_secs()).min(WAIT);
            let asked: Queried = match &self.side {
                Side::Here { team, who, .. } => {
                    block_on(team.queried(who, task)).map_err(|error| refused(&error))?
                }
                Side::There(client) => {
                    client.ask("/v1/team/queried", &json!({"task": task, "wait": left}))?
                }
            };
            if asked.is_over() || start.elapsed().as_secs() >= wait {
                return Ok(asked);
            }
            if matches!(self.side, Side::Here { .. }) {
                std::thread::sleep(HERE);
            }
        }
    }

    /// The questions that a runner can take, the oldest first, and up to which commit that is known.
    pub fn waiting(&self) -> Answered<(Vec<Waits>, CommitId)> {
        let mut ask =
            BoardAsk { questions: true, stage: Some(Stage::Ready), limit: Some(200), ..BoardAsk::default() };
        let (mut found, mut upto) = (Vec::new(), None);
        loop {
            let board: Board = match &self.side {
                Side::Here { team, who, .. } => {
                    block_on(team.board(who, &ask)).map_err(|error| refused(&error))?
                }
                Side::There(client) => client.ask("/v1/team/board", &ask)?,
            };
            // What comes while the pages are read is then seen as new.
            let upto = *upto.get_or_insert(board.upto);
            let one = |BoardLine { line, .. }: BoardLine| {
                Some(Waits { task: line.key, question: line.question?, agent: line.agent })
            };
            found.extend(board.lines.into_iter().filter_map(one));
            ask.after = board.next;
            if ask.after.is_none() {
                found.reverse();
                return Ok((found, upto));
            }
        }
    }

    /// The tasks that are ready for one of these agents and ask no tool, the oldest first.
    pub fn tasks_for(&self, agents: &BTreeSet<Key>) -> Answered<Vec<(Key, Key)>> {
        let mut found = Vec::new();
        if agents.is_empty() {
            return Ok(found);
        }
        let mut ask = BoardAsk { stage: Some(Stage::Ready), limit: Some(200), ..BoardAsk::default() };
        loop {
            let board: Board = match &self.side {
                Side::Here { team, who, .. } => {
                    block_on(team.board(who, &ask)).map_err(|error| refused(&error))?
                }
                Side::There(client) => client.ask("/v1/team/board", &ask)?,
            };
            found.extend(board.lines.into_iter().filter_map(|BoardLine { line, .. }| {
                let agent = line.agent.filter(|agent| agents.contains(agent) && line.question.is_none())?;
                // One that did another step of the same run may not do this one.
                (!line.not_for.iter().any(|name| name == agent.as_str())).then_some((line.key, agent))
            }));
            ask.after = board.next;
            if ask.after.is_none() {
                found.reverse();
                return Ok(found);
            }
        }
    }

    /// Says something to an agent that a harness runs.
    pub fn write_message(&self, ask: &WriteMessage) -> Answered<Dependency> {
        match &self.side {
            Side::Here { team, who, .. } => {
                block_on(team.write_message(who, ask)).map_err(|error| refused(&error))
            }
            Side::There(client) => client.tell("/v1/do/message.write", ask),
        }
    }

    pub fn hear_message(&self, ask: &HearMessage) -> Answered<Dependency> {
        match &self.side {
            Side::Here { team, who, .. } => {
                block_on(team.hear_message(who, ask)).map_err(|error| refused(&error))
            }
            Side::There(client) => client.tell("/v1/do/message.hear", ask),
        }
    }

    pub fn messages(&self, agent: &Key, open: bool) -> Answered<Messages> {
        match &self.side {
            Side::Here { team, who, .. } => {
                let ask = MessagesAsk { agent: agent.clone(), open };
                block_on(team.messages(who, &ask)).map_err(|error| refused(&error))
            }
            Side::There(client) => client.get(&format!("/v1/messages?agent={agent}&open={open}")),
        }
    }

    /// Tells what this agent does right now. Without a server nobody could look.
    pub fn tell_work(&self, told: &TellWork) -> Answered<()> {
        match &self.side {
            Side::Here { .. } => Ok(()),
            Side::There(client) => client.tell::<_, Value>("/v1/do/work.tell", told).map(drop),
        }
    }

    pub fn work(&self, agent: &Key) -> Answered<Work> {
        match &self.side {
            Side::Here { .. } => Err(refusal(
                "invalid",
                "only a server knows what an agent does right now, and this is a store on a disk".into(),
            )),
            Side::There(client) => client.get(&format!("/v1/work?agent={agent}")),
        }
    }

    /// The tasks that anyone could claim, the newest first, and up to which commit that is known.
    pub fn ready(&self, limit: usize) -> Answered<Board> {
        let ask = BoardAsk { stage: Some(Stage::Ready), limit: Some(limit), ..BoardAsk::default() };
        match &self.side {
            Side::Here { team, who, .. } => block_on(team.board(who, &ask)).map_err(|error| refused(&error)),
            Side::There(client) => client.ask("/v1/team/board", &ask),
        }
    }

    /// The agents without a window of their own that have work which they may take now, each with its tasks at their
    /// versions, and up to which commit that is known. Only a version of their folder that a person approved says so.
    pub fn beside(&self) -> Answered<(Beside, CommitId)> {
        let board = self.ready(200)?;
        let mut found = Beside::new();
        for line in board.lines.into_iter().map(|asked| asked.line) {
            // One that did another step of the same run may not do this one.
            let agent = line.agent.filter(|agent| !line.not_for.iter().any(|name| name == agent.as_str()));
            if let Some(agent) = agent {
                found.entry(agent).or_default().push(format!("{}@{}", line.key, line.version.0));
            }
        }
        found.retain(|agent, _| self.has_no_window(agent));
        Ok((found, board.upto))
    }

    /// Whether this agent reads its messages in a window of its own. One that a runner starts gets them from that.
    pub fn hears(&self, agent: &str) -> bool {
        let seat = self.agent(agent).and_then(|record| self.seat(&record));
        seat.is_ok_and(|seat| seat.window && seat.runs.is_none())
    }

    /// The messages to this agent that nobody read yet, each with its version.
    pub fn unread(&self, agent: &Key) -> Answered<Vec<String>> {
        let open = self.messages(agent, true)?.messages.into_iter();
        let unread = open.filter(|one| {
            matches!((&one.message.says, &one.message.state), (Saying::Words { .. }, Heard::Waits {}))
        });
        Ok(unread.map(|one| format!("{}@{}", one.key, one.version.0)).collect())
    }

    fn has_no_window(&self, agent: &Key) -> bool {
        self.agent(agent.as_str()).and_then(|record| self.seat(&record)).is_ok_and(|seat| !seat.window)
    }

    /// What this version of the folder of an agent says beside its handbook. Without such a file it says nothing, and
    /// one that cannot be read is an error: a tool that it sets to "no" would be free otherwise.
    pub fn seat(&self, record: &Record) -> Result<Seat, Problem> {
        if folder_of(&record.fact.value).is_none_or(|files| !files.contains_key(Seat::FILE)) {
            return Ok(Seat::default());
        }
        let wrong = |why: &str| {
            format!(
                "what the `{}` of `{}` says about tools cannot be read, so it does not start: {why}. Try again, or \
                 ask a person to approve a better version of its folder",
                Seat::FILE,
                record.key
            )
        };
        let words = self.file(record, Seat::FILE).map_err(|mut problem| {
            problem.message = wrong(&problem.message);
            problem
        })?;
        from_toml(&words).map_err(|why| Problem::new("invalid", wrong(&why)))
    }

    /// Where this store is, as it was named.
    pub fn address(&self) -> &str {
        match &self.side {
            Side::Here { named, .. } => named,
            Side::There(client) => client.address(),
        }
    }

    /// Ends when something was written after this commit, or when it is time to look again: a claim can end alone.
    pub fn changed(&self, since: CommitId) -> Answered<()> {
        match &self.side {
            Side::Here { .. } => std::thread::sleep(HERE),
            Side::There(client) => {
                let ask = json!({"since": since, "limit": 1, "wait": WAIT});
                client.ask::<_, Changes>("/v1/team/changed", &ask)?;
            }
        }
        Ok(())
    }

    /// Every version of an artifact, and every decision about it, the oldest first.
    pub fn history(&self, key: &Key) -> Result<(Vec<Record>, Vec<Record>), Problem> {
        let both = [key.clone(), Review::decision_key(key)];
        let mut histories = block_on(self.store.history(&both, At::Latest)).map_err(Error::from)?;
        let decisions = histories.pop().unwrap_or_default();
        Ok((histories.pop().unwrap_or_default(), decisions))
    }

    pub fn claim(&self, ask: &ClaimAsk) -> Answered<Option<Claimed>> {
        match &self.side {
            Side::Here { team, who, .. } => block_on(team.claim(who, ask)).map_err(|error| refused(&error)),
            Side::There(client) => Self::ask_there(client, "claim", ask),
        }
    }

    pub fn renew(&self, held: &Held, minutes: Option<u32>) -> Answered<Claimed> {
        match &self.side {
            Side::Here { team, who, .. } => {
                block_on(team.renew(who, held, minutes)).map_err(|error| refused(&error))
            }
            Side::There(client) => {
                Self::ask_there(client, "renew", &json!({"held": held, "minutes": minutes}))
            }
        }
    }

    pub fn assign(&self, ask: &Assign) -> Answered<Assigned> {
        match &self.side {
            Side::Here { team, who, .. } => block_on(team.assign(who, ask)).map_err(|error| refused(&error)),
            Side::There(client) => Self::ask_there(client, "assign", ask),
        }
    }

    pub fn ask(&self, ask: &Ask) -> Answered<Line> {
        match &self.side {
            Side::Here { team, who, .. } => block_on(team.ask(who, ask)).map_err(|error| refused(&error)),
            Side::There(client) => Self::ask_there(client, "ask", ask),
        }
    }

    pub fn reply(&self, ask: &Reply) -> Answered<Line> {
        match &self.side {
            Side::Here { team, who, .. } => block_on(team.reply(who, ask)).map_err(|error| refused(&error)),
            Side::There(client) => Self::ask_there(client, "reply", ask),
        }
    }

    pub fn answer(&self, ask: &Answer) -> Answered<Line> {
        match &self.side {
            Side::Here { team, who, .. } => block_on(team.answer(who, ask)).map_err(|error| refused(&error)),
            Side::There(client) => Self::ask_there(client, "answer", ask),
        }
    }

    pub fn give_up(&self, ask: &GiveUp) -> Answered<Line> {
        match &self.side {
            Side::Here { team, who, .. } => block_on(team.give_up(who, ask)).map_err(|error| refused(&error)),
            Side::There(client) => Self::ask_there(client, "give_up", ask),
        }
    }

    /// One version of a fact or artifact, or the newest.
    pub fn record(&self, key: &Key, version: Option<Version>) -> Result<Record, Problem> {
        let found = self.records(&[(key.clone(), version)])?.pop().flatten();
        let which = version.map(|version| format!("version {} of ", version.0)).unwrap_or_default();
        found.ok_or_else(|| {
            Problem::new("not_found", format!("there is no {which}`{key}`: search with `factkeep find`"))
        })
    }

    /// The page of an artifact, if this is on a server.
    pub fn page(&self, key: &Key, is_text: bool) -> Option<String> {
        let Side::There(client) = &self.side else { return None };
        let app = format!("{}/", client.address());
        if is_text { Some(text_page(&app, key)) } else { page_of(&app, key) }
    }

    /// Refuses who may not approve, before anything is sent or written.
    pub fn may_approve(&self, key: &Key) -> Result<(), Problem> {
        let Inbox { you: Who { role: has, .. }, decide_at, .. } = self.inbox(None)?;
        if let Some(place) = decide_at {
            let mut problem = on_the_page(&page(&place, key));
            problem.message += ". Nothing was written: leave --approve out to write it first";
            return Err(problem);
        }
        if has < Role::Approve {
            let what = "approving a version";
            return Err(refused(&factkeep_team::Error::Forbidden { what, needs: Role::Approve, has }).into());
        }
        Ok(())
    }

    /// Refuses a person who has only the login of their computer, and says where they decide.
    pub fn may_decide_here(&self, key: &Key) -> Result<(), Problem> {
        match self.inbox(None)?.decide_at {
            Some(place) => Err(on_the_page(&page(&place, key))),
            None => Ok(()),
        }
    }

    /// The same, after a server refused the decision.
    pub fn not_decided(&self, refusal: Box<Refusal>, key: &Key) -> Problem {
        let sent_on = if refusal.code == "forbidden" { self.may_decide_here(key).err() } else { None };
        sent_on.filter(|problem| problem.code == "forbidden").unwrap_or_else(|| refusal.into())
    }

    /// Approves or refuses one version.
    pub fn review(&self, judge: &Judge) -> Answered<Decided> {
        match &self.side {
            Side::Here { team, who, .. } => {
                block_on(team.review(who, judge)).map_err(|error| refused(&error))
            }
            Side::There(client) => Self::ask_there(client, "review", judge),
        }
    }

    /// What a person approved below this scope, by key: the version, and its words if it has any and is among the first
    /// [`MOST_PAGES`]. Whatever nobody approved is left out, and takes no room from the others.
    pub fn approved_below(&self, scope: &Key) -> Result<Vec<(Record, Option<String>)>, Problem> {
        let mut found = Vec::new();
        let mut after = None;
        loop {
            let page = Page::next(after, MOST_PAGES);
            let keys = block_on(self.store.scan(Some(scope), page, At::Latest)).map_err(Error::from)?;
            let decided = keys.iter().map(Review::decision_key);
            let both: Vec<Key> = keys.iter().cloned().chain(decided).collect();
            let mut versions = block_on(self.store.history(&both, At::Latest)).map_err(Error::from)?;
            let decisions = versions.split_off(keys.len());
            for (versions, decisions) in versions.into_iter().zip(decisions) {
                let approved = approved_version(&versions, &decisions);
                let Some(record) = versions.into_iter().find(|record| Some(record.version) == approved)
                else {
                    continue;
                };
                let words = if found.len() < MOST_PAGES { self.words_if_any(&record)? } else { None };
                found.push((record, words));
            }
            if keys.len() < MOST_PAGES {
                return Ok(found);
            }
            after = keys.into_iter().next_back();
        }
    }

    /// `None` if this version has no words, or its file is gone. A server that does not answer is still an error.
    fn words_if_any(&self, record: &Record) -> Result<Option<String>, Problem> {
        match self.words(record) {
            Ok(words) => Ok(Some(words)),
            Err(problem) if matches!(&*problem.code, "invalid" | "not_found") => Ok(None),
            Err(problem) => Err(problem),
        }
    }

    /// The words of a document, or of `AGENTS.md` if it is a folder.
    pub fn words(&self, record: &Record) -> Result<String, Problem> {
        self.file(record, "AGENTS.md")
    }

    /// The words of a document, or of this file if it is a folder.
    fn file(&self, record: &Record, name: &str) -> Result<String, Problem> {
        let nothing = || {
            let help = format!("`{}` has no words to read: it needs a file {name}", record.key);
            Problem::new("invalid", help)
        };
        let artifact = Artifact::read(&record.fact).and_then(Result::ok).ok_or_else(nothing)?;
        let file = match artifact.body {
            Body::Markdown(text) => return Ok(text),
            Body::Folder(mut files) => files.remove(name).ok_or_else(nothing)?,
            _ => return Err(nothing()),
        };
        let mut bytes = Vec::new();
        self.fetch(&file.sha256.parse().map_err(|_| nothing())?, &mut bytes)?;
        String::from_utf8(bytes).map_err(|_| nothing())
    }

    /// The newest version of an agent that a person approved.
    pub fn agent(&self, name: &str) -> Result<Record, Problem> {
        let name = name.strip_prefix("agents/").unwrap_or(name);
        let key = Key::parse(&format!("agents/{name}")).map_err(|error| Error::Invalid(error.to_string()))?;
        let (versions, decisions) = self.history(&key)?;
        let approved = approved_version(&versions, &decisions);
        let newest = versions.last().map(|record| record.version.0);
        versions.into_iter().find(|record| Some(record.version) == approved).ok_or_else(|| {
            let why = match newest {
                Some(newest) => format!(
                    "no version of `{key}` is approved: read it with `factkeep artifact get {key}`, and ask a \
                     person to run `factkeep approve {key} --saw {newest}`"
                ),
                None => format!("there is no agent `{key}`: search with `factkeep find --scope agents`"),
            };
            Problem::new("not_found", why)
        })
    }
}

/// The files of this store, to add one.
fn open(files: &Path) -> Answered<Files> {
    Files::open(files).map_err(|error| refusal("disk", error.to_string()))
}

impl Desk for Office {
    fn records(&self, wanted: &[(Key, Option<Version>)]) -> Answered<Vec<Option<Record>>> {
        let failed = |error| {
            let report = Error::Store(error).report();
            refusal(report.code, report.message)
        };
        let keys: Vec<Key> = wanted.iter().map(|(key, _)| key.clone()).collect();
        let mut found = block_on(self.store.get_many(&keys, At::Latest)).map_err(failed)?;
        // Most inputs are at their newest version, so the whole history is seldom needed.
        let is_other = |record: &Option<Record>, version: Option<Version>| {
            version.is_some_and(|version| record.as_ref().is_some_and(|record| record.version != version))
        };
        let older: Vec<usize> =
            (0..wanted.len()).filter(|&index| is_other(&found[index], wanted[index].1)).collect();
        if older.is_empty() {
            return Ok(found);
        }
        let keys: Vec<Key> = older.iter().map(|&index| wanted[index].0.clone()).collect();
        let histories = block_on(self.store.history(&keys, At::Latest)).map_err(failed)?;
        for (index, history) in older.into_iter().zip(histories) {
            found[index] = history.into_iter().find(|record| Some(record.version) == wanted[index].1);
        }
        Ok(found)
    }

    fn has(&self, file: &Hash) -> Answered<bool> {
        match &self.side {
            Side::Here { files, .. } => Ok(Files::seen(files).has(file)),
            Side::There(client) => client.has_file(&file.to_string()),
        }
    }

    fn send(&self, file: &Hash, size: u64, from: &mut dyn Read) -> Answered<()> {
        match &self.side {
            Side::Here { files, .. } => {
                let kept = open(files)?.put(from, Some(file), LARGEST);
                kept.map(|_| ()).map_err(|error| refusal("disk", error.to_string()))
            }
            Side::There(client) => client.send_file(&file.to_string(), size, from),
        }
    }

    fn fetch(&self, file: &Hash, into: &mut dyn Write) -> Answered<()> {
        match &self.side {
            Side::Here { files, .. } => {
                let bad = |error: String| refusal("disk", error);
                let found = Files::seen(files).get(file).map_err(|error| bad(error.to_string()))?;
                let (mut open, _) = found.ok_or_else(|| {
                    refusal(
                        "not_found",
                        format!("the file {file} is not in {}: copy it there", files.display()),
                    )
                })?;
                std::io::copy(&mut open, into).map(|_| ()).map_err(|error| bad(error.to_string()))
            }
            Side::There(client) => client.fetch_file(&file.to_string(), into),
        }
    }

    fn push(&self, push: &Push) -> Answered<Pushed> {
        match &self.side {
            Side::Here { team, who, .. } => {
                block_on(team.push_told(who, push)).map_err(|error| refused(&error))
            }
            Side::There(client) => Self::ask_there(client, "push", push),
        }
    }
}
