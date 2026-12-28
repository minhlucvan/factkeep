//! What changed, for whoever listens: over a line that stays open, or by asking again and again.
//!
//! Both ways use the same [`Listener`] with the same marks, so a change between them loses nothing. A listener has no
//! queue. It knows up to which commit it told, and asks for what is newer when someone takes it.

use std::collections::BTreeMap;
use std::fmt;
use std::future::{Future, poll_fn};
use std::pin::Pin;
use std::sync::Arc;
use std::task::Poll;
use std::time::Duration;

use factkeep_contract::{CommitId, Key, is_today, today_of};
use factkeep_team::shapes::Role;
use pollster::block_on;
use schemars::JsonSchema;
use serde::Serialize;
use tokio::sync::watch;
use tokio::time::Instant;

use crate::Server;
use crate::keys::KeyLine;
use crate::load::{FRESH, Load, role_of};
use crate::news::ring::{Named, News};
use crate::page::{Browser, Held};
use crate::refused::Refused;
use crate::workspace::Workspace;

pub(crate) mod line;
pub(crate) mod ring;

/// After a message, the next one about the same space waits so long. What changes meanwhile comes with it.
const JOINED: Duration = Duration::from_millis(100);
/// How long someone who comes with an old mark waits for the index.
const CATCH_UP: Duration = Duration::from_secs(2);

/// One thing that a listener is told.
#[derive(JsonSchema, Serialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub(crate) enum Event {
    /// The news begin here. It comes at once.
    Hello { spaces: Vec<Standing> },
    /// These changed. It is time to read what one shows of them.
    Changed {
        space: String,
        /// The commit up to which this tells.
        upto: CommitId,
        /// Each once, the latest change last. Empty if there are more than 100.
        pages: Vec<Named>,
        /// Whether there are too many to name: read everything again that one shows.
        more: bool,
    },
    /// The role of whoever listens is another one now.
    Access { space: String, role: Role },
    /// Whoever listens may no longer read this space.
    Ended { space: String },
    /// The mark does not fit: the server started again since, or has another store. Forget what is known, and read
    /// again.
    Again { space: String, upto: CommitId },
    /// Nothing happened, and the line works.
    Beat {},
}

impl Event {
    fn name(&self) -> &'static str {
        match self {
            Self::Hello { .. } => "hello",
            Self::Changed { .. } => "changed",
            Self::Access { .. } => "access",
            Self::Ended { .. } => "ended",
            Self::Again { .. } => "again",
            Self::Beat {} => "beat",
        }
    }
}

/// Where the news of a space begin.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Standing {
    space: String,
    role: Role,
    /// What changed after this commit is told.
    upto: CommitId,
}

/// Up to where someone heard. It is a word for the server alone, and no secret.
///
/// It names the run of the server, because a store that was put back can go on past the commit that someone heard of.
/// The role is in it, so that a change of it is not missed either.
struct Mark {
    run: String,
    spaces: BTreeMap<String, (CommitId, Role)>,
}

impl Mark {
    fn read(text: &str) -> Option<Self> {
        let (run, all) = text.split_once('.')?;
        let space = |one: &str| {
            let mut parts = one.split(':');
            let (name, commit, role) = (parts.next()?, parts.next()?, parts.next()?);
            let role = serde_json::from_value(role.into()).ok()?;
            parts.next().is_none().then_some((name.to_owned(), (CommitId(commit.parse().ok()?), role)))
        };
        let spaces = all.split(',').filter(|one| !one.is_empty()).map(space).collect::<Option<_>>()?;
        Some(Self { run: run.to_owned(), spaces })
    }
}

impl fmt::Display for Mark {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "{}.", self.run)?;
        for (at, (space, (upto, role))) in self.spaces.iter().enumerate() {
            write!(to, "{}{space}:{}:{}", if at > 0 { "," } else { "" }, upto.0, role.word())?;
        }
        Ok(())
    }
}

/// Whether a space may still be told of.
enum Seat {
    Here(Role),
    Ended,
    /// The browser signed in anew, so it must come again with its new cookie.
    Other,
}

struct Space {
    name: String,
    key: String,
    /// The Today of whoever listens. They hear that it changed, because they may have it open in another window, and
    /// nobody else does.
    today: Option<Key>,
    /// Whose login it is.
    you: Key,
    load: Load,
    workspace: Arc<Workspace>,
    heard: watch::Receiver<CommitId>,
    told: CommitId,
    role: Role,
    /// Not before this.
    next: Instant,
}

impl Space {
    async fn open(server: &Arc<Server>, line: &KeyLine) -> Result<Self, Refused> {
        let name = line.workspace.clone();
        let workspace = server.blocking(move |server| server.workspace(&name)).await?;
        // The bell first, so a commit that comes in between rings.
        let heard = workspace.index.heard();
        Ok(Self {
            name: line.workspace.clone(),
            key: line.id.clone(),
            you: line.name.clone(),
            today: today_of(&line.name).filter(|_| line.is_own()),
            load: server.loads.of(line),
            told: workspace.store.last(),
            workspace,
            heard,
            role: line.role,
            next: Instant::now(),
        })
    }

    fn is_behind(&self) -> bool {
        self.workspace.index.upto() > self.told
    }

    /// Waits a little until the index has what is saved by now. Else whoever saves and asks for the news at once would
    /// not hear of it.
    async fn catch_up(&mut self) {
        let goal = self.workspace.store.last();
        if goal > self.told {
            // If it takes longer, the news come later.
            let _ = tokio::time::timeout(CATCH_UP, self.heard.wait_for(|heard| *heard >= goal)).await;
        }
    }

    /// Whether its login is good, seen not earlier than `since`.
    async fn seat(
        &self,
        server: &Arc<Server>,
        browser: Option<Browser>,
        since: Option<std::time::Instant>,
    ) -> Result<Seat, Refused> {
        if let Some(browser) = browser {
            match server.sessions.key_in(browser, &self.name, server.clock()) {
                Held::Nothing => return Ok(Seat::Ended),
                Held::Key(key) if key == self.key => {}
                Held::Key(_) | Held::Anew => return Ok(Seat::Other),
            }
        }
        let Some(role) = role_of(server, &self.load, &self.key, since).await? else { return Ok(Seat::Ended) };
        let (workspace, you) = (Arc::clone(&self.workspace), self.you.clone());
        let is_out = server.blocking(move |_| Ok(block_on(workspace.team.reads_nothing(&you))?)).await?;
        Ok(if is_out { Seat::Ended } else { Seat::Here(role) })
    }
}

/// Whoever listens to all spaces of one login.
pub(crate) struct Listener {
    /// The browser, if it is one. A program has one key and one space.
    browser: Option<Browser>,
    spaces: Vec<Space>,
    /// When the logins were last looked at.
    looked: Instant,
    /// Nothing more comes from this one.
    pub(crate) is_over: bool,
}

impl Listener {
    /// Begins after a mark, or else now. Gives what there is to say at once.
    pub(crate) async fn begin(
        server: &Arc<Server>,
        lines: &[KeyLine],
        browser: Option<Browser>,
        mark: Option<&str>,
    ) -> Result<(Self, Vec<Event>), Refused> {
        let mut spaces = Vec::new();
        for line in lines {
            spaces.push(Space::open(server, line).await?);
        }
        let given = mark.map(|mark| Mark::read(mark).filter(|mark| mark.run == server.run));
        let mut events = Vec::new();
        for space in &mut spaces {
            let again = |upto| Event::Again { space: space.name.clone(), upto };
            match &given {
                None => {}
                Some(None) => events.push(again(space.told)),
                Some(Some(mark)) => match mark.spaces.get(&space.name) {
                    Some((upto, _)) if *upto > space.told => events.push(again(space.told)),
                    Some((upto, role)) => {
                        space.told = *upto;
                        if *role != space.role {
                            events.push(Event::Access { space: space.name.clone(), role: space.role });
                        }
                    }
                    // Whoever knows nothing of it is told where it begins.
                    None => events.push(again(space.told)),
                },
            }
        }
        if let Some(Some(mark)) = &given {
            let gone = mark.spaces.keys().filter(|name| !spaces.iter().any(|space| space.name == **name));
            events.extend(gone.map(|name| Event::Ended { space: name.clone() }));
        }
        for space in &mut spaces {
            space.catch_up().await;
        }
        let is_over = spaces.is_empty();
        Ok((Self { browser, spaces, looked: Instant::now(), is_over }, events))
    }

    /// Where its news begin.
    pub(crate) fn hello(&self) -> Event {
        let standing =
            |space: &Space| Standing { space: space.name.clone(), role: space.role, upto: space.told };
        Event::Hello { spaces: self.spaces.iter().map(standing).collect() }
    }

    pub(crate) fn mark(&self, server: &Server) -> String {
        let spaces = self.spaces.iter().map(|space| (space.name.clone(), (space.told, space.role)));
        Mark { run: server.run.clone(), spaces: spaces.collect() }.to_string()
    }

    /// What there is to tell now.
    pub(crate) async fn events(&mut self, server: &Arc<Server>) -> Result<Vec<Event>, Refused> {
        let mut events = Vec::new();
        let now = Instant::now();
        let must_look = now.duration_since(self.looked) >= FRESH;
        if must_look {
            self.looked = now;
        }
        let mut at = 0;
        while let Some(space) = self.spaces.get_mut(at) {
            let told = if space.is_behind() && now >= space.next {
                Some(space.workspace.feed.since(server, &space.workspace, space.told).await?)
            } else {
                None
            };
            let since = match &told {
                // Someone may have lost access before this was saved, so an older look is not enough.
                Some(told) => Some(told.known),
                None if must_look => None,
                None => {
                    at += 1;
                    continue;
                }
            };
            match space.seat(server, self.browser, since).await? {
                Seat::Here(role) => {
                    if role != space.role {
                        space.role = role;
                        events.push(Event::Access { space: space.name.clone(), role });
                    }
                }
                Seat::Ended => {
                    events.push(Event::Ended { space: space.name.clone() });
                    self.spaces.remove(at);
                    self.is_over |= self.spaces.is_empty();
                    continue;
                }
                Seat::Other => {
                    self.is_over = true;
                    return Ok(events);
                }
            }
            if let Some(told) = told {
                (space.told, space.next) = (told.upto, now + JOINED);
                let (pages, more) = match told.news {
                    News::Pages(mut pages) => {
                        pages.retain(|one| !is_today(one.key()) || Some(one.key()) == space.today.as_ref());
                        (pages, false)
                    }
                    News::More => (Vec::new(), true),
                };
                if more || !pages.is_empty() {
                    let (space, upto) = (space.name.clone(), told.upto);
                    events.push(Event::Changed { space, upto, pages, more });
                }
            }
            at += 1;
        }
        Ok(events)
    }

    /// Ends when there may be something to tell, and at this moment at the latest.
    pub(crate) async fn rest(&mut self, end: Instant) {
        let waiting = self.spaces.iter().filter(|space| space.is_behind()).map(|space| space.next);
        let end = waiting.chain([self.looked + FRESH]).fold(end, Instant::min);
        let mut bells: Vec<Pin<Box<dyn Future<Output = _> + Send + '_>>> = Vec::new();
        for space in &mut self.spaces {
            // What is waiting comes at its time, and rings no more until then.
            if !(space.workspace.index.upto() > space.told) {
                bells.push(Box::pin(space.heard.changed()));
            }
        }
        let any = poll_fn(|cx| {
            let is_rung = bells.iter_mut().any(|bell| bell.as_mut().poll(cx).is_ready());
            if is_rung { Poll::Ready(()) } else { Poll::Pending }
        });
        tokio::select! {
            () = any => {}
            () = tokio::time::sleep_until(end) => {}
        }
    }
}
