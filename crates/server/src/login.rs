//! How a computer and an agent log in, and how a person sees and ends what logged in through them. What is made
//! here never decides anything.

use std::collections::BTreeMap;
use std::sync::Arc;

use axum::Extension;
use axum::Router;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::routing::post;
use factkeep_contract::{Artifact, At, Author, Key, MAX_NAME, Review, Timestamp};
use factkeep_review::OnlyPeople;
use factkeep_team::approved_version;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::caller::Caller;
use crate::keys::{KeyLine, Login, MOST_NAMES, Naming};
use crate::refused::Refused;
use crate::routes::{Json, may_write};
use crate::{Server, body};

type Made = Result<Json<NewLogin>, Refused>;

/// These need a key like every other route.
pub(crate) fn router() -> Router<Arc<Server>> {
    Router::new().route("/v1/login/computer", post(computer)).route("/v1/login/agent", post(agent))
}

/// A login for one computer.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ComputerAsk {
    /// What the person knows this computer by.
    #[serde(default)]
    computer: Option<String>,
}

/// Swaps the own key of a person for the login of one computer.
async fn computer(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Made {
    let ask = body::json(request.into_body()).await?;
    let own = Arc::clone(&server);
    Ok(Json(caller.run(&server, move |caller| for_computer(&own, caller, &ask)).await?))
}

pub(crate) fn for_computer(
    server: &Server,
    caller: &Caller,
    ComputerAsk { computer }: &ComputerAsk,
) -> Result<NewLogin, Refused> {
    if !caller.key.is_own() {
        return Err(Refused::only_people(OnlyPeople::LetComputerIn, "log in again with that key"));
    }
    if computer.as_ref().is_some_and(|name| !Author::fits(name)) {
        let help =
            format!("the name of a computer is one line of 1 to {MAX_NAME} characters: choose another");
        return Err(Refused::invalid(help));
    }
    let keys = server.folder.keys();
    let made = keys.add_computer(&caller.key, computer.as_deref())?;
    let (line, secret) = made.ok_or_else(Refused::no_key)?;
    Ok(NewLogin { key: keys.shown(line)?, secret, earlier: None })
}

/// A login that was made.
#[derive(JsonSchema, Serialize)]
pub(crate) struct NewLogin {
    key: Login,
    /// What to send as the key. It is shown only here.
    secret: String,
    /// The keys that others have for a name that was just taken.
    #[serde(skip_serializing_if = "Option::is_none")]
    earlier: Option<Earlier>,
}

/// Keys that go on under a name that was just taken.
#[derive(JsonSchema, Serialize)]
struct Earlier {
    keys: Vec<EarlierKeys>,
    /// The same in words, with what to do.
    message: String,
}

/// How many of them someone has.
#[derive(JsonSchema, Serialize)]
struct EarlierKeys {
    /// Nobody, if they were made by hand.
    owner: Option<Key>,
    keys: usize,
}

/// A login for an agent.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct AgentAsk {
    /// Such as `agents/researcher`.
    #[serde(rename = "as")]
    name: Key,
}

/// Gives an agent a key of its own, because a person who may work vouches for it.
async fn agent(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Made {
    let ask = body::json(request.into_body()).await?;
    let own = Arc::clone(&server);
    Ok(Json(caller.run(&server, move |caller| for_agent(&own, caller, &ask)).await?))
}

pub(crate) fn for_agent(
    server: &Server,
    caller: &Caller,
    AgentAsk { name }: &AgentAsk,
) -> Result<NewLogin, Refused> {
    if caller.key.is_agent() {
        let help =
            "an agent cannot log in as another agent: that needs the login of a person on this computer";
        return Err(forbidden(help));
    }
    may_write(&caller.who)?;
    if !name.as_str().starts_with("agents/") {
        let help = format!("`{name}` is not the name of an agent: use one such as agents/researcher");
        return Err(Refused::invalid(help));
    }
    give(server, caller, name)
}

fn give(server: &Server, caller: &Caller, name: &Key) -> Result<NewLogin, Refused> {
    let (keys, workspace) = (server.folder.keys(), &caller.key.workspace);
    // Once a name had a key, only the keys say whose it is.
    // In a space a person read the handbook, so it does not matter who wrote it.
    let others = !has_a_yes(server, caller, name)?
        && keys.owner(workspace, name)?.is_none()
        && is_instructed_by_others(server, caller, name)?;
    match keys.add_agent(&caller.key, name, others)? {
        Naming::Given { line, secret, earlier } => {
            let earlier = (!earlier.is_empty()).then(|| still_working(&earlier));
            Ok(NewLogin { key: keys.shown(*line)?, secret, earlier })
        }
        Naming::Taken => Err(Refused::new(
            StatusCode::CONFLICT,
            "taken",
            format!(
                "`{name}` is not yours: choose another name. A person who may manage can take it with their own key"
            ),
        )),
        Naming::TooMany => Err(Refused::invalid(format!(
            "you own {MOST_NAMES} names of agents, and that is the most: log in as one of them. Many programs can \
             share a name"
        ))),
        Naming::Ended => Err(Refused::no_key()),
    }
}

/// Says whose keys go on under a name that was just taken. Taking it ends none of them.
fn still_working(earlier: &[KeyLine]) -> Earlier {
    let mut owners: BTreeMap<Option<&Key>, usize> = BTreeMap::new();
    earlier.iter().for_each(|line| *owners.entry(line.owner.as_ref()).or_default() += 1);
    let whose = owners.iter().map(|(owner, keys)| match owner {
        Some(owner) => format!("{keys} of {owner}"),
        None => format!("{keys} made by hand"),
    });
    let many = match earlier.len() {
        1 => "1 earlier key of this name still works".into(),
        many => format!("{many} earlier keys of this name still work"),
    };
    let message = format!(
        "{many}: {}. End what should stop on the page /agents of this server, or with \
         `factkeep server key end ID` where the server runs",
        whose.collect::<Vec<_>>().join(", "),
    );
    let keys = owners.into_iter().map(|(owner, keys)| EarlierKeys { owner: owner.cloned(), keys });
    Earlier { keys: keys.collect(), message }
}

/// Whether this is a space, where an agent comes in only after a person said yes to its handbook. Without the yes this
/// is a refusal. For an agent that was never in, the yes must be to the newest version: what it reads first is then
/// what the person read last.
pub(crate) fn has_a_yes(server: &Server, caller: &Caller, name: &Key) -> Result<bool, Refused> {
    let (keys, workspace) = (server.folder.keys(), &caller.key.workspace);
    if !keys.is_space(workspace)? {
        return Ok(false);
    }
    let both = [name.clone(), Review::decision_key(name)];
    let mut histories = caller.store().read_history(&both, At::Latest)?;
    let decisions = histories.pop().unwrap_or_default();
    let versions = histories.pop().unwrap_or_default();
    let approved = approved_version(&versions, &decisions);
    let newest = versions.last().map(|record| record.version);
    let was_in = keys.owner(workspace, name)?.is_some();
    if approved.is_some() && (was_in || approved == newest) {
        return Ok(true);
    }
    let first = match (newest, approved) {
        (None, _) => {
            format!("`{name}` has no handbook yet: ask admin to write one, and a person reads it at")
        }
        (_, None) => format!("nobody said yes to the handbook of `{name}` yet: a person reads it at"),
        _ => format!("the handbook of `{name}` changed after the yes: a person reads it again at"),
    };
    let (rule, needs) = (OnlyPeople::LetAgentIn.words(), OnlyPeople::LetAgentIn.needs().words());
    let help = format!("{first} `/w/{name}`. No agent comes in before that: {rule}, needs {needs}");
    Err(Refused::new(StatusCode::FORBIDDEN, "needs_yes", help))
}

/// Whether anyone but this person and their own agents wrote a version of the instructions under this name.
fn is_instructed_by_others(server: &Server, caller: &Caller, name: &Key) -> Result<bool, Refused> {
    let person = &caller.key.name;
    let is_theirs = |by: &Author| match (&by.agent, &by.person) {
        (None, Some(name)) => Ok(name == person.as_str()),
        (Some(agent), None) => {
            let Ok(agent) = Key::parse(agent) else { return Ok(false) };
            Ok(server.folder.keys().owner(&caller.key.workspace, &agent)?.flatten().as_ref() == Some(person))
        }
        _ => Ok::<_, Refused>(false),
    };
    for version in caller.store().read_history(std::slice::from_ref(name), At::Latest)?.iter().flatten() {
        if Artifact::read(&version.fact).is_some() && !is_theirs(&version.by)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// What logged in through this person and is good, with any of their own keys.
fn theirs(server: &Server, caller: &Caller) -> Result<Vec<KeyLine>, Refused> {
    if !caller.key.is_own() {
        return Err(forbidden(
            "only a person's own key shows and ends their logins: sign in to the page with it",
        ));
    }
    let mut lines = server.folder.keys().good_ones(&caller.key.workspace)?;
    lines.retain(|line| line.owner.as_ref() == Some(&caller.key.name));
    Ok(lines)
}

/// The computers and agents of whoever asks.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Logins {
    /// Each computer, with the agents that logged in there.
    logins: Vec<ComputerLogin>,
    /// The agents that logged in without a computer.
    agents: Vec<AgentLogin>,
}

/// The login of one computer.
#[derive(JsonSchema, Serialize)]
pub(crate) struct ComputerLogin {
    /// Names the login, such as to end it.
    id: String,
    /// `computer`, or `person` for a key of one's own.
    kind: &'static str,
    /// The person.
    name: Key,
    /// What the computer calls itself.
    computer: Option<String>,
    made_at: Timestamp,
    /// When it ends by itself.
    ends_at: Option<Timestamp>,
    agents: Vec<AgentLogin>,
}

/// The login of one agent.
#[derive(JsonSchema, Serialize)]
pub(crate) struct AgentLogin {
    /// Names the login, such as to end it.
    id: String,
    /// Such as `agents/writer`.
    name: Key,
    made_at: Timestamp,
}

pub(crate) fn logins(server: &Server, caller: &Caller) -> Result<Value, Refused> {
    Ok(json!(login_list(server, caller)?))
}

pub(crate) fn login_list(server: &Server, caller: &Caller) -> Result<Logins, Refused> {
    let (agents, computers): (Vec<_>, Vec<_>) =
        theirs(server, caller)?.into_iter().partition(KeyLine::is_agent);
    let shown = |of: &dyn Fn(&KeyLine) -> bool| -> Vec<AgentLogin> {
        let own = agents.iter().filter(|line| of(line));
        own.map(|line| AgentLogin { id: line.id.clone(), name: line.name.clone(), made_at: line.made_at })
            .collect()
    };
    let is_below = |line: &KeyLine, computer: &KeyLine| line.parent.as_ref() == Some(&computer.id);
    let direct = shown(&|line| !computers.iter().any(|computer| is_below(line, computer)));
    let logins = computers.iter().map(|computer| ComputerLogin {
        id: computer.id.clone(),
        kind: computer.kind(),
        name: computer.name.clone(),
        computer: computer.computer.clone(),
        made_at: computer.made_at,
        ends_at: computer.ends_at,
        agents: shown(&|line| is_below(line, computer)),
    });
    Ok(Logins { logins: logins.collect(), agents: direct })
}

/// Which of your logins shall end.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct EndLogin {
    /// As `logins` lists it.
    id: String,
}

/// The logins that ended, with those that came from them.
#[derive(JsonSchema, Serialize)]
pub(crate) struct EndedLogins {
    ended: Vec<String>,
}

/// Ends one of them, and says all that ended with it.
pub(crate) fn end(
    server: &Server,
    caller: &Caller,
    EndLogin { id }: &EndLogin,
) -> Result<EndedLogins, Refused> {
    let known = theirs(server, caller)?;
    if !known.iter().any(|line| line.id == *id) {
        let help = "you have no such login: it has ended already, or it is not yours. Look at the list again";
        return Err(Refused::not_found(help));
    }
    server.folder.keys().end(id)?;
    let gone = known.iter().filter(|line| line.id == *id || line.parent.as_ref() == Some(id));
    Ok(EndedLogins { ended: gone.map(|line| line.id.clone()).collect() })
}

fn forbidden(help: &str) -> Refused {
    Refused::new(StatusCode::FORBIDDEN, "forbidden", help)
}
