//! What one name, and one person with all of their names, may take of the server at once, and what is kept free for people.
//!
//! A person is whoever comes with their own key, or with a browser that is signed in with it. The login of a computer
//! counts as a program, because nobody can tell who types there.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use factkeep_team::shapes::Role;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use crate::Server;
use crate::keys::KeyLine;
use crate::refused::Refused;

/// How long a request waits for its turn. Standing in line costs little, and a refusal makes the client come again.
const PATIENCE: Duration = Duration::from_secs(30);

/// How long someone who waits believes that a key is still good.
pub(crate) const FRESH: Duration = Duration::from_millis(900);

/// The most of each at once.
struct Most {
    /// Requests inside, also those that are still coming. More wait for a moment.
    inside: usize,
    /// How many of them work. A slow line takes none of these places.
    working: usize,
    /// Files on their way out.
    downloads: usize,
    /// Requests that wait for news.
    waiting: usize,
}

/// For one name, however often its owner logs in with it. A key that was made by hand for an agent counts alone.
const NAME: Most = Most { inside: 64, working: 16, downloads: 64, waiting: 2_000 };
/// For one person with all their names and computers. It leaves others half of what works in a workspace, and half
/// of the connections of the server.
const PERSON: Most = Most { inside: 256, working: 16, downloads: 128, waiting: 2_000 };

/// For a person alone, on top. None of their agents and computers can take these.
const ALONE: Most = Most { inside: 16, working: 4, downloads: 0, waiting: 0 };

/// How much work of one workspace runs at once: some places only for people, some only for programs, and the others for
/// whoever comes. So neither can keep the other out.
const ONLY_PEOPLE: usize = 8;
const ONLY_PROGRAMS: usize = 8;
const FOR_ALL: usize = 16;

struct Places {
    inside: Arc<Semaphore>,
    working: Arc<Semaphore>,
    downloads: Arc<Semaphore>,
    waiting: Arc<Semaphore>,
}

impl Places {
    fn new(most: &Most) -> Arc<Self> {
        let places = |many| Arc::new(Semaphore::new(many));
        Arc::new(Self {
            inside: places(most.inside),
            working: places(most.working),
            downloads: places(most.downloads),
            waiting: places(most.waiting),
        })
    }
}

/// A place for the name, and one for the person if there is one.
pub(crate) type Place = Vec<OwnedSemaphorePermit>;

/// The places to work in one workspace. They bound the threads that it can hold, so that the others go on.
pub(crate) struct Turns {
    people: Arc<Semaphore>,
    programs: Arc<Semaphore>,
    all: Arc<Semaphore>,
}

impl Default for Turns {
    fn default() -> Self {
        let places = |many| Arc::new(Semaphore::new(many));
        Self { people: places(ONLY_PEOPLE), programs: places(ONLY_PROGRAMS), all: places(FOR_ALL) }
    }
}

impl Turns {
    /// A place for whoever this load is of, after waiting for it.
    pub(crate) async fn take(&self, load: &Load) -> Option<OwnedSemaphorePermit> {
        let own = if load.is_person() { &self.people } else { &self.programs };
        tokio::select! {
            biased;
            place = Arc::clone(own).acquire_owned() => place.ok(),
            place = Arc::clone(&self.all).acquire_owned() => place.ok(),
        }
    }
}

/// How many cores the searches of programs leave to everyone else.
const LEFT: usize = 2;

/// The most searches of programs that one space brings to the places for all. It leaves some of its own places to their
/// other requests.
const OF_ONE_SPACE: usize = 16;

/// How many searches and tables of programs work at once. All spaces share one processor: more at once give no more
/// answers, and slow down every page and every save.
fn searches() -> usize {
    // If the system does not say how many cores there are, one at a time is safe.
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    cores.saturating_sub(LEFT).max(1)
}

/// The places for the searches of programs in all spaces together. Whoever takes one works at once and waits for nothing
/// else, or one busy space would hold up all others.
pub(crate) struct Searches(Arc<Semaphore>);

impl Default for Searches {
    fn default() -> Self {
        Self(Arc::new(Semaphore::new(searches())))
    }
}

/// The line of one space in front of them. So however many wait here, few of them stand before those of another space.
pub(crate) struct Line(Arc<Semaphore>);

impl Default for Line {
    fn default() -> Self {
        Self(Arc::new(Semaphore::new(searches().min(OF_ONE_SPACE))))
    }
}

impl Searches {
    pub(crate) async fn take(&self) -> Option<OwnedSemaphorePermit> {
        Arc::clone(&self.0).acquire_owned().await.ok()
    }
}

impl Line {
    pub(crate) async fn take(&self) -> Option<OwnedSemaphorePermit> {
        Arc::clone(&self.0).acquire_owned().await.ok()
    }
}

/// Bounds what a request can take, together with all others of its name and its person.
pub(crate) struct Load {
    name: Arc<Places>,
    person: Option<Arc<Places>>,
    /// Only if a person asks, and no program of theirs.
    alone: Option<Arc<Places>>,
    /// Which ready tasks were offered to this name.
    pub(crate) offers: Arc<tokio::sync::Mutex<Offers>>,
    /// What this very key was last seen to allow. No other login of the name may answer for it.
    looked: Arc<tokio::sync::Mutex<Option<Look>>>,
}

/// One look at a key.
struct Look {
    /// Before it was looked at.
    at: Instant,
    /// Nothing, if the key has ended.
    role: Option<Role>,
}

/// What a key allows now, or nothing if it has ended. Many may wait with one key, so one look counts for all of them: if
/// it is not older than `since`, or else for a moment.
pub(crate) async fn role_of(
    server: &Arc<Server>,
    load: &Load,
    key: &str,
    since: Option<Instant>,
) -> Result<Option<Role>, Refused> {
    let mut looked = load.looked.lock().await;
    let is_new = |look: &&Look| since.map_or(look.at.elapsed() < FRESH, |since| look.at >= since);
    if let Some(look) = looked.as_ref().filter(is_new) {
        return Ok(look.role);
    }
    let at = Instant::now();
    let role = server.still_good(key.to_owned()).await?.map(|line| line.role);
    *looked = Some(Look { at, role });
    Ok(role)
}

impl Load {
    /// Whether a person asks, and no program of theirs.
    pub(crate) fn is_person(&self) -> bool {
        self.alone.is_some()
    }

    fn all(&self) -> impl Iterator<Item = &Arc<Places>> {
        // Everyone takes the place of the name first, so nobody waits for someone who waits for them.
        [Some(&self.name), self.person.as_ref()].into_iter().flatten()
    }

    async fn wait_for(&self, kind: fn(&Places) -> &Arc<Semaphore>) -> Place {
        let shared = async {
            let mut place = Place::new();
            for places in self.all() {
                place.extend(Arc::clone(kind(places)).acquire_owned().await.ok());
            }
            place
        };
        let Some(alone) = &self.alone else { return shared.await };
        // Whichever is free first. The other wait ends, and gives back what it had.
        tokio::select! {
            biased;
            place = Arc::clone(kind(alone)).acquire_owned() => place.into_iter().collect(),
            place = shared => place,
        }
    }

    fn try_for(&self, kind: fn(&Places) -> &Arc<Semaphore>, refusal: &str) -> Result<Place, Refused> {
        if let Some(place) =
            self.alone.as_ref().and_then(|alone| Arc::clone(kind(alone)).try_acquire_owned().ok())
        {
            return Ok(vec![place]);
        }
        let taken = self.all().map(|places| Arc::clone(kind(places)).try_acquire_owned());
        taken.collect::<Result<_, _>>().map_err(|_| Refused::busy(refusal))
    }

    /// A place to work, after waiting for it.
    pub(crate) async fn work(&self) -> Place {
        self.wait_for(|places| &places.working).await
    }

    /// A place to wait for news.
    pub(crate) fn waits(&self) -> Result<Place, Refused> {
        let help = "you, or all your logins together, wait too often at once: wait in one place";
        self.try_for(|places| &places.waiting, help)
    }

    /// A place to read a file, to keep until its last byte is sent.
    pub(crate) fn download(&self) -> Result<Place, Refused> {
        self.try_for(
            |places| &places.downloads,
            "you, or all your logins together, read too many files at once: finish some first",
        )
    }
}

/// Which ready tasks were offered to waiting programs of this name. One task wakes one of them, not a thousand.
#[derive(Default)]
pub(crate) struct Offers {
    /// The commit and the moment of the last look.
    pub(crate) looked: Option<(u64, Instant)>,
    pub(crate) ready: usize,
    /// When each offer was made that nobody has taken yet.
    pub(crate) open: Vec<Instant>,
}

/// The right to run now. A request gives it back while it waits for news.
pub(crate) struct Turn {
    pub(crate) load: Load,
    running: tokio::sync::Mutex<Place>,
}

impl Turn {
    pub(crate) async fn take(load: Load) -> Result<Self, Refused> {
        let turn = tokio::time::timeout(PATIENCE, load.wait_for(|places| &places.inside)).await;
        let help = "you, or all your logins together, have too many requests at once: wait, then send fewer";
        let turn = turn.map_err(|_| Refused::busy(help))?;
        Ok(Self { load, running: tokio::sync::Mutex::new(turn) })
    }

    /// Lets others run while this one waits, as long as the result lives.
    pub(crate) async fn wait(&self) -> Result<Place, Refused> {
        let place = self.load.waits()?;
        self.running.lock().await.clear();
        Ok(place)
    }

    /// Takes a turn again after waiting.
    pub(crate) async fn go_on(&self) {
        *self.running.lock().await = self.load.wait_for(|places| &places.inside).await;
    }
}

/// The loads of everyone who asked since the server started.
#[derive(Default)]
pub(crate) struct Loads {
    known: Mutex<Known>,
}

#[derive(Default)]
struct Known {
    names: HashMap<String, (Arc<Places>, Arc<tokio::sync::Mutex<Offers>>)>,
    people: HashMap<String, Arc<Places>>,
    alone: HashMap<String, Arc<Places>>,
    looked: HashMap<String, Arc<tokio::sync::Mutex<Option<Look>>>>,
}

impl Loads {
    pub(crate) fn of(&self, key: &KeyLine) -> Load {
        let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        // No name holds a space, so none of these can be taken for another.
        let person = key.person().map(|person| format!("{} {person}", key.workspace));
        let name = person.as_ref().map_or_else(|| key.id.clone(), |person| format!("{person} {}", key.name));
        let (name, offers) =
            known.names.entry(name).or_insert_with(|| (Places::new(&NAME), Arc::default())).clone();
        let alone = person.clone().filter(|_| key.is_own());
        let alone =
            alone.map(|person| Arc::clone(known.alone.entry(person).or_insert_with(|| Places::new(&ALONE))));
        let person = person
            .map(|person| Arc::clone(known.people.entry(person).or_insert_with(|| Places::new(&PERSON))));
        let looked = Arc::clone(known.looked.entry(key.id.clone()).or_default());
        Load { name, person, alone, offers, looked }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use factkeep_contract::{Key, Timestamp};

    fn key(id: &str, name: &str, owner: Option<&str>) -> KeyLine {
        KeyLine {
            id: id.into(),
            workspace: "acme".into(),
            name: Key::parse(name).unwrap(),
            role: Role::Work,
            made_at: Timestamp::from_millis(0).unwrap(),
            ends_at: None,
            ended_at: None,
            parent: owner.map(|_| "parent".into()),
            owner: owner.map(|owner| Key::parse(owner).unwrap()),
            computer: None,
        }
    }

    /// How many places of each kind these keys get together: inside, working, downloads and waiting.
    async fn get(loads: &Loads, keys: &[KeyLine]) -> [usize; 4] {
        let kinds: [fn(&Places) -> &Arc<Semaphore>; 4] = [
            |places| &places.inside,
            |places| &places.working,
            |places| &places.downloads,
            |places| &places.waiting,
        ];
        let mut got = [0; 4];
        for (got, kind) in got.iter_mut().zip(kinds) {
            let mut held = Vec::new();
            for load in keys.iter().map(|key| loads.of(key)) {
                // The first wait that is not over at once is the end of what this one gets.
                while let Ok(place) = load.try_for(kind, "") {
                    held.push(place);
                }
                let more = tokio::time::timeout(Duration::from_millis(5), load.wait_for(kind)).await;
                assert!(more.is_err(), "waiting gives more than asking");
            }
            *got = held.len();
        }
        got
    }

    /// Scenario: server: Someone logs in again and again
    #[test]
    fn one_person_has_one_share() {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap();
        runtime.block_on(async {
            let loads = Loads::default();
            let (ana, bo) = (Some("people/ana"), Some("people/bo"));
            let name = [64, 16, 64, 2_000];
            let again: Vec<_> = (0..5).map(|id| key(&format!("a{id}"), "agents/a", ana)).collect();
            assert_eq!(get(&loads, &again).await, name);
            let own = ["o1", "o2"].map(|id| key(id, "people/ana", None));
            let computers = ["c1", "c2"].map(|id| key(id, "people/ana", ana));
            assert_eq!(get(&loads, &computers).await, name);
            // The person alone has a few on top, however many own keys and browsers there are.
            assert_eq!(get(&loads, &[own, computers].concat()).await, [64 + 16, 16 + 4, 64, 2_000]);

            let many: Vec<_> =
                (0..9).map(|id| key(&format!("n{id}"), &format!("agents/n{id}"), ana)).collect();
            let all = [256, 16, 128, 2_000];
            assert_eq!(get(&loads, &many).await, all);
            // Everyone else has their own, also under the same name.
            let held = loads.of(&again[0]).work().await;
            let others = [key("b", "agents/a", bo), key("h", "agents/a", None), key("i", "agents/a", None)];
            assert_eq!(get(&loads, &others[..1]).await, name);
            assert_eq!(get(&loads, &others[1..]).await, name.map(|most| 2 * most));
            drop(held);
        });
    }

    /// How many places this one gets in a workspace, and keeps.
    async fn fill(turns: &Turns, load: &Load) -> Vec<OwnedSemaphorePermit> {
        let mut held = Vec::new();
        while let Ok(place) = tokio::time::timeout(Duration::from_millis(5), turns.take(load)).await {
            held.extend(place);
        }
        held
    }

    /// Scenario: server: Agents take every place they can get
    /// Scenario: server: The agents of one person are busy
    /// Scenario: server: A program uses the login of a computer
    /// Scenario: server: Many people are busy
    #[test]
    fn neither_people_nor_programs_keep_the_others_out() {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_time().build().unwrap();
        runtime.block_on(async {
            let loads = Loads::default();
            let person = loads.of(&key("p", "people/ana", None));
            let computer = loads.of(&key("c", "people/ana", Some("people/ana")));
            let agent = loads.of(&key("a", "agents/a", Some("people/ana")));

            // Their own agent and computer have all that both may have, and the person still gets in.
            let busy: Vec<_> = {
                let mut held = Vec::new();
                while let Ok(place) = tokio::time::timeout(Duration::from_millis(5), agent.work()).await {
                    held.push(place);
                }
                held
            };
            assert_eq!(busy.len(), 16);
            assert!(tokio::time::timeout(Duration::from_millis(5), computer.work()).await.is_err());
            assert_eq!(person.work().await.len(), 1);

            // Programs first, then people.
            let turns = Turns::default();
            let programs = fill(&turns, &agent).await;
            assert_eq!(programs.len(), 24);
            assert_eq!(fill(&turns, &computer).await.len(), 0, "a computer stands in the line of the agents");
            assert_eq!(fill(&turns, &person).await.len(), 8);
            drop(programs);
            // People first, then programs.
            let people = fill(&turns, &person).await;
            assert_eq!(people.len(), 24);
            assert_eq!(fill(&turns, &computer).await.len(), 8);
            drop(people);
            // Whoever waits for either place takes nothing of the other when it comes.
            assert_eq!(fill(&turns, &person).await.len(), 24);
            assert_eq!(fill(&turns, &agent).await.len(), 24);
        });
    }
}
