//! What only the server can add to the agents of a team: which of them have a login, and when each was last heard from.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use axum::extract::{Request, State};
use axum::routing::post;
use axum::{Extension, Router};
use factkeep_contract::{Frame, Key, Timestamp};
use factkeep_team::is_quiet;
use factkeep_team::shapes::{
    AgentLine, AgentList, BriefShown, HarnessAgents, Messages, SetMember, Threads, ThreadsAsk, Under,
    UnderAsk,
};
use pollster::block_on;

use crate::asking;
use crate::caller::Caller;
use crate::faces;
use crate::refused::Refused;
use crate::routes::{Answered, Json, Nothing};
use crate::{Server, body};

pub(crate) fn router() -> Router<Arc<Server>> {
    Router::new()
        .route("/v1/team/agents", post(agents))
        .route("/v1/team/member", post(member))
        .route("/v1/team/under", post(under))
}

/// When the names of the caller's workspace were heard from, as of now.
struct Heard {
    names: HashMap<String, Timestamp>,
    now: Timestamp,
}

impl Heard {
    fn of(server: &Server, caller: &Caller) -> Result<Self, factkeep_app::Error> {
        let names = server.folder.keys().heard_in(&caller.key.workspace)?;
        Ok(Self { names, now: server.clock()() })
    }

    fn say(&self, name: &Key, heard_at: &mut Option<Timestamp>, quiet: &mut bool) {
        *heard_at = self.names.get(name.as_str()).copied();
        *quiet = is_quiet(*heard_at, self.now);
    }

    fn line(&self, mut line: AgentLine) -> AgentLine {
        self.say(&line.agent, &mut line.heard_at, &mut line.quiet);
        line
    }
}

async fn agents(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<AgentList> {
    let Nothing {} = body::json(request.into_body()).await?;
    let own = Arc::clone(&server);
    Ok(Json(caller.run(&server, move |caller| agents_of(&own, caller)).await?))
}

pub(crate) fn agents_of(server: &Server, caller: &Caller) -> Result<AgentList, Refused> {
    let logins = server.folder.keys().good_ones(&caller.key.workspace)?;
    let logins: BTreeSet<Key> = logins.into_iter().map(|line| line.name).collect();
    let all = block_on(caller.workspace.team.agents(&caller.who, &logins))?.agents;
    let heard = Heard::of(server, caller)?;
    let names: Vec<Key> = all.iter().map(|line| line.agent.clone()).collect();
    let frames = faces::of_agents(caller, &names)?;
    let profiles = crate::access::profiles_of(&caller.workspace.settings);
    let told = |(line, frame): (AgentLine, Frame)| {
        // What its folder names runs it, whatever somebody said before.
        let program = frame.program.filter(|_| line.seat.runs.is_none());
        let (profile, profile_name) = profiles.of(line.agent.as_str());
        AgentLine {
            look: frame.look,
            program,
            profile: Some(profile),
            profile_name: Some(profile_name),
            ..heard.line(line)
        }
    };
    Ok(AgentList { agents: all.into_iter().zip(frames).map(told).collect() })
}

async fn member(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<AgentLine> {
    let ask: SetMember = body::json(request.into_body()).await?;
    let own = Arc::clone(&server);
    Ok(Json(caller.run(&server, move |caller| placed(&own, caller, &ask)).await?))
}

/// Says how an agent stands from now on.
pub(crate) fn placed(server: &Server, caller: &Caller, ask: &SetMember) -> Result<AgentLine, Refused> {
    let line = block_on(caller.workspace.team.set_member(&caller.who, ask))?;
    Ok(Heard::of(server, caller)?.line(line))
}

/// The talk with an agent, with when its runner was last heard from.
pub(crate) fn heard(server: &Server, caller: &Caller, mut talk: Messages) -> Result<Messages, Refused> {
    Heard::of(server, caller)?.say(&talk.agent, &mut talk.heard_at, &mut talk.quiet);
    Ok(talk)
}

/// The agents of a harness, with what their runners told.
pub(crate) fn heard_all(
    server: &Server,
    caller: &Caller,
    mut found: HarnessAgents,
) -> Result<HarnessAgents, Refused> {
    let (heard, now) = (Heard::of(server, caller)?, server.clock()());
    for one in &mut found.agents {
        heard.say(&one.agent, &mut one.heard_at, &mut false);
        one.work = server.works.of(&caller.key.workspace, &one.agent, now);
    }
    Ok(found)
}

/// The questions under a page. Each says whether its agent is there, because nobody else may answer.
async fn under(
    State(server): State<Arc<Server>>,
    Extension(caller): Extension<Caller>,
    request: Request,
) -> Answered<Under> {
    let ask: UnderAsk = body::json(request.into_body()).await?;
    let own = Arc::clone(&server);
    Ok(Json(caller.run(&server, move |caller| questions(&own, caller, &ask)).await?))
}

/// The first questions under a page.
pub(crate) fn questions(server: &Server, caller: &Caller, ask: &UnderAsk) -> Result<Under, Refused> {
    Ok(questions_after(server, caller, &ask.page, None, 100)?.0)
}

/// The same brief, with when its agent was heard from.
pub(crate) fn heard_of(
    server: &Server,
    caller: &Caller,
    mut brief: BriefShown,
) -> Result<BriefShown, Refused> {
    all_heard_of(server, caller, std::slice::from_mut(&mut brief))?;
    Ok(brief)
}

/// The same for several.
pub(crate) fn all_heard_of(
    server: &Server,
    caller: &Caller,
    briefs: &mut [BriefShown],
) -> Result<(), Refused> {
    let heard = Heard::of(server, caller)?;
    for brief in briefs {
        // For nobody in particular, it is not said of anyone that they were not heard from.
        if let Some(agent) = &brief.agent {
            heard.say(agent, &mut brief.heard_at, &mut brief.quiet);
        }
    }
    Ok(())
}

/// The threads of a page, with when each agent was heard from that has not answered.
pub(crate) fn threads(server: &Server, caller: &Caller, ask: &ThreadsAsk) -> Result<Threads, Refused> {
    caller.must_see(&ask.page)?;
    let mut threads = block_on(caller.workspace.team.threads(&caller.who, ask))?;
    asking::show_answers(caller, &ask.page, &mut threads)?;
    let heard = Heard::of(server, caller)?;
    for one in threads.threads.iter_mut().flat_map(|thread| &mut thread.asked) {
        heard.say(&one.agent, &mut one.heard_at, &mut one.quiet);
    }
    Ok(threads)
}

/// The questions under a page after this one, and whether there are more.
pub(crate) fn questions_after(
    server: &Server,
    caller: &Caller,
    page: &Key,
    after: Option<&Key>,
    most: usize,
) -> Result<(Under, bool), Refused> {
    let (mut under, more) = block_on(caller.workspace.team.under_after(&caller.who, page, after, most))?;
    let heard = Heard::of(server, caller)?;
    for one in &mut under.questions {
        heard.say(&one.agent, &mut one.heard_at, &mut one.quiet);
    }
    Ok((under, more))
}
