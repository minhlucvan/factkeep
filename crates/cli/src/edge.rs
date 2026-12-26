//! `factkeep edge`: keeps a copy of one scope of a server in another store.

use std::io::Write;
use std::path::Path;
use std::thread::sleep;
use std::time::Duration;

use factkeep_app::{Address, Ahead, AnyStore, Copied, Error, Hand, Origin, Pushed, copy, look, visible};
use factkeep_contract::{Author, Clock, CommitId, Store};
use factkeep_store_remote::RemoteStore;
use pollster::block_on;
use serde_json::{Value, json};

use crate::args::EdgeAsk;
use crate::problem::Problem;
use crate::{Said, locate, show};

/// How often `--watch` asks the server whether there is something new.
const PAUSE: Duration = Duration::from_secs(5);
/// How many commits a long copy makes between two signs of life.
const SIGN: usize = 500;

/// One copy, and what is said about it.
struct Round {
    said: Said,
    /// Whether anything changed, here or where it was pushed to.
    is_news: bool,
    /// The last commit of the server that was looked at.
    upto: CommitId,
}

struct Job<'a> {
    asked: &'a EdgeAsk,
    ledger: RemoteStore,
    origin: Origin,
    edge: AnyStore,
    hand: Hand,
    /// Where the copy is, as the person knows it.
    place: String,
}

/// Copies what is new, and with `--watch` goes on until it is stopped.
pub fn edge(
    asked: &EdgeAsk,
    here: &Path,
    author: &Author,
    clock: &Clock,
    json: bool,
) -> Result<Said, Problem> {
    let Address::Remote(server) = Address::parse(&asked.from, here)? else {
        let help = "--from is the server that holds the facts: write `https://` and its name";
        return Err(Error::Edge(help.into()).into());
    };
    let to = Address::parse(&asked.to, here)?;
    let Address::Vault(folder) = &to else {
        let help = "--to is a folder in Git for now: write `vault://` and the folder";
        return Err(Error::Edge(help.into()).into());
    };
    if !folder.is_dir() {
        let place = visible(&folder.display().to_string());
        return Err(Error::Edge(format!(
            "there is no folder {place}: make one with a branch for this copy alone, such as `git init -b shop-facts \
             {place}`"
        ))
        .into());
    }
    let hand = Hand::new(clock());
    let edge = AnyStore::open(&to, hand.clock())?;
    if let AnyStore::Vault(vault) = &edge
        && !vault.is_whole()
    {
        return Err(Error::Edge(format!(
            "{} is a folder inside a repository, so other people's commits would be pushed with the copy: give the \
             copy a branch and a folder of its own, such as `git worktree add --orphan -b shop-facts ../shop-facts`",
            visible(&folder.display().to_string())
        ))
        .into());
    }
    let (client, _) = locate::client(&server, Some(&asked.from), here, author, &locate::instance(author)?)?;
    let me: Value = client.get("/v1/me")?;
    let workspace = me["workspace"].as_str().unwrap_or_default().to_owned();
    let origin = Origin { ledger: server, workspace, scope: asked.scope.clone() };
    let place = visible(&folder.display().to_string());
    let job = Job { asked, ledger: RemoteStore::new(client), origin, edge, hand, place };
    let round = job.round()?;
    if !asked.watch {
        return Ok(round.said);
    }
    job.watch(round, json)
}

impl Job<'_> {
    fn round(&self) -> Result<Round, Problem> {
        let named = |error: Error| Problem::from(error.with_name_from(&self.edge));
        let ahead = block_on(look(&self.ledger, &self.edge, &self.origin)).map_err(named)?;
        if ahead.reached.is_none() && !self.asked.yes {
            return Err(Problem::new("not_confirmed", self.question(&ahead)?));
        }
        let (all, upto) = (ahead.commits(), ahead.upto);
        let mut made = 0;
        let mut sign = |_: &_| {
            made += 1;
            if made % SIGN == 0 && made < all {
                eprintln!("factkeep: {made} of {all} commits");
            }
        };
        let copied = block_on(copy(&self.edge, &self.hand, ahead, &mut sign)).map_err(named)?;
        let pushed = if self.asked.push { Some(self.push()?) } else { None };
        let is_news = copied.commits > 0 || pushed.as_ref().is_some_and(|pushed| pushed.changed);
        Ok(Round { said: said(&self.origin, &copied, pushed.as_ref()), is_news, upto })
    }

    /// What someone must know before the first copy.
    fn question(&self, ahead: &Ahead) -> Result<String, Problem> {
        let Origin { ledger, workspace, scope } = &self.origin;
        let push = if self.asked.push {
            let (remote, branch) = self.vault()?.goes_to().map_err(Error::Edge)?;
            format!(", and pushed as the branch `{}` to `{}`", visible(&branch), visible(&remote))
        } else {
            String::new()
        };
        let facts = if ahead.facts == 1 { "1 fact".into() } else { format!("{} facts", ahead.facts) };
        Ok(format!(
            "nothing is copied yet. {facts} in `{scope}`, with every old version, who wrote it and what was decided \
             about it, would be copied from the workspace {workspace} at {ledger} to {}{push}.\nThe rights of the \
             server do not hold there: whoever can open that place reads all of it, and what was pushed cannot be \
             called back.\nIf you want that, run the same command again with --yes",
            self.place
        ))
    }

    fn vault(&self) -> Result<&factkeep_app::VaultStore, Error> {
        match &self.edge {
            AnyStore::Vault(vault) => Ok(vault),
            _ => Err(Error::Edge("--push is for a copy in Git: leave it out".into())),
        }
    }

    /// Sends what the copy has made, and nothing that someone else may have added meanwhile.
    fn push(&self) -> Result<Pushed, Problem> {
        let upto = block_on(self.edge.get_many(&[factkeep_contract::Edge::key()], Default::default()));
        let upto = upto.map_err(Error::Store)?.pop().flatten();
        let upto = upto.ok_or_else(|| Error::Edge("there is nothing to push yet".into()))?.commit;
        self.vault()?.push(upto).map_err(|refused| {
            let code = if refused.moved { "edge" } else { "away" };
            Problem::new(code, refused.problem)
        })
    }

    /// Goes on for ever. It waits for a server or a remote that is away, and ends if a person must decide.
    fn watch(&self, first: Round, json: bool) -> Result<Said, Problem> {
        let show = |said: &Said| {
            let text = if json { show::json(&said.json) } else { said.text.clone() };
            let mut out = std::io::stdout().lock();
            out.write_all(text.as_bytes()).and_then(|()| out.flush())
        };
        let mut upto = first.upto;
        let mut next = Some(first.said);
        let mut trouble: Option<String> = None;
        loop {
            if next.take().is_some_and(|said| show(&said).is_err()) {
                // Nobody listens any more.
                return Ok(Said::new(String::new(), Value::Null));
            }
            sleep(PAUSE);
            let round = match block_on(self.ledger.changed(upto, 1)) {
                Ok(new) if new.upto == upto && trouble.is_none() => continue,
                Ok(_) => self.round(),
                Err(error) => Err(Error::Away(error.to_string()).into()),
            };
            match round {
                Ok(Round { said, is_news, upto: reached }) => {
                    upto = reached;
                    trouble = None;
                    next = is_news.then_some(said);
                }
                Err(problem) if problem.code == "away" => {
                    if trouble.as_ref() != Some(&problem.message) {
                        eprintln!("factkeep: {}", visible(&problem.message));
                    }
                    trouble = Some(problem.message);
                }
                Err(problem) => return Err(problem),
            }
        }
    }
}

fn said(origin: &Origin, copied: &Copied, pushed: Option<&Pushed>) -> Said {
    let mut text = match copied.commits {
        0 => format!("Nothing new in `{}`", origin.scope),
        1 => format!("Copied 1 commit of `{}`", origin.scope),
        many => format!("Copied {many} commits of `{}`", origin.scope),
    };
    if let Some(edge) = &copied.edge {
        text +=
            &format!(". The copy goes up to commit {} of the server, of {}", edge.commit.0, edge.recorded_at);
    }
    text.push('\n');
    if let Some(Pushed { remote, branch, changed }) = pushed {
        let (remote, branch) = (visible(remote), visible(branch));
        text += &if *changed {
            format!("Pushed the branch `{branch}` to `{remote}`\n")
        } else {
            format!("`{remote}` already has all of the branch `{branch}`\n")
        };
    }
    let mut json = json!({"commits": copied.commits, "edge": copied.edge});
    if let Some(pushed) = pushed {
        json["pushed"] = json!(pushed);
    }
    Said::new(text, json)
}
