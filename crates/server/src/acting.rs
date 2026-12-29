//! The one who does what kinds of pages do by themselves, as long as a space is open.
//!
//! The rules, their yes and their brakes are those of the team. Here is only when it looks: after something was written, and
//! when a new day begins. What happened while the server stood still is done once the space is open again.

use std::io;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use factkeep_contract::{CommitId, Store};
use factkeep_team::shapes::KindsActed;
use factkeep_team::{Error, Team};
use pollster::block_on;

/// How long it rests between two looks. Several writes at once are looked at together.
const REST: Duration = Duration::from_secs(1);
/// After this long it looks also if nothing was written, for the rules that wait for a day.
const LOOK: Duration = Duration::from_secs(5 * 60);

/// Acts until it is dropped.
pub(crate) struct Acting {
    stop: Arc<(Mutex<bool>, Condvar)>,
    thread: Option<JoinHandle<()>>,
}

impl Acting {
    /// Begins. `last` is the newest commit, and `say` gets what belongs into the log.
    pub(crate) fn start<S: Store + Send + Sync + 'static>(
        team: Arc<Team<S>>,
        last: impl Fn() -> CommitId + Send + 'static,
        say: impl Fn(&str) + Send + 'static,
    ) -> io::Result<Self> {
        let stop = Arc::new((Mutex::new(false), Condvar::new()));
        let own = Arc::clone(&stop);
        let work = move || {
            let (mut seen, mut looked) = (None, Instant::now());
            let mut said = String::new();
            while rests(&own) {
                let now = last();
                if seen == Some(now) && looked.elapsed() < LOOK {
                    continue;
                }
                (seen, looked) = (Some(now), Instant::now());
                let says = told(block_on(team.act_for_kinds()));
                // What it says each time is said once.
                if !says.is_empty() && says != said {
                    say(&says);
                }
                said = says;
            }
        };
        let thread = thread::Builder::new().name("kinds".into()).spawn(work)?;
        Ok(Self { stop, thread: Some(thread) })
    }
}

impl Drop for Acting {
    fn drop(&mut self) {
        let (stop, bell) = &*self.stop;
        *stop.lock().unwrap_or_else(PoisonError::into_inner) = true;
        bell.notify_all();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Rests a little. Says whether to go on.
fn rests((stop, bell): &(Mutex<bool>, Condvar)) -> bool {
    let stop = stop.lock().unwrap_or_else(PoisonError::into_inner);
    let slept = bell.wait_timeout_while(stop, REST, |stop| !*stop);
    let (stop, _) = slept.unwrap_or_else(PoisonError::into_inner);
    !*stop
}

/// What whoever runs the server should know. A task says the rest to the people of the space.
fn told(done: Result<KindsActed, Error>) -> String {
    match done {
        Ok(done) => {
            let quiet = done.quiet.iter().map(|(rule, why)| format!("the rule {rule} does nothing: {why}"));
            quiet.collect::<Vec<_>>().join("; ")
        }
        // The next look does it.
        Err(Error::Busy) => String::new(),
        Err(problem) => format!("the rules of kinds did nothing: {problem}"),
    }
}
