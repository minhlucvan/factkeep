//! What one name, and one person with all of their names, may take of the server at once.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use crate::keys::KeyLine;
use crate::refused::Refused;

/// How long a request waits for its turn. Standing in line costs little, and a refusal makes the client come again.
const PATIENCE: Duration = Duration::from_secs(30);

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

/// Bounds what a request can take, together with all others of its name and its person.
pub(crate) struct Load {
    name: Arc<Places>,
    person: Option<Arc<Places>>,
    /// Which ready tasks were offered to this name.
    pub(crate) offers: Arc<tokio::sync::Mutex<Offers>>,
    /// When it was last seen that this very key is good. No other login of the name may answer for it.
    pub(crate) looked: Arc<tokio::sync::Mutex<Option<Instant>>>,
}

impl Load {
    fn all(&self) -> impl Iterator<Item = &Arc<Places>> {
        // Everyone takes the place of the name first, so nobody waits for someone who waits for them.
        [Some(&self.name), self.person.as_ref()].into_iter().flatten()
    }

    async fn wait_for(&self, kind: fn(&Places) -> &Arc<Semaphore>) -> Place {
        let mut place = Place::new();
        for places in self.all() {
            place.extend(Arc::clone(kind(places)).acquire_owned().await.ok());
        }
        place
    }

    fn try_for(&self, kind: fn(&Places) -> &Arc<Semaphore>, refusal: &str) -> Result<Place, Refused> {
        let taken = self.all().map(|places| Arc::clone(kind(places)).try_acquire_owned());
        taken.collect::<Result<_, _>>().map_err(|_| Refused::busy(refusal))
    }

    /// A place to work, after waiting for it.
    pub(crate) async fn work(&self) -> Place {
        self.wait_for(|places| &places.working).await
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
        let help = "you, or all your logins together, wait too often at once: wait in one place";
        let place = self.load.try_for(|places| &places.waiting, help)?;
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
    looked: HashMap<String, Arc<tokio::sync::Mutex<Option<Instant>>>>,
}

impl Loads {
    pub(crate) fn of(&self, key: &KeyLine) -> Load {
        let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        // No name holds a space, so none of these can be taken for another.
        let person = key.person().map(|person| format!("{} {person}", key.workspace));
        let name = person.as_ref().map_or_else(|| key.id.clone(), |person| format!("{person} {}", key.name));
        let (name, offers) =
            known.names.entry(name).or_insert_with(|| (Places::new(&NAME), Arc::default())).clone();
        let person = person
            .map(|person| Arc::clone(known.people.entry(person).or_insert_with(|| Places::new(&PERSON))));
        let looked = Arc::clone(known.looked.entry(key.id.clone()).or_default());
        Load { name, person, offers, looked }
    }
}

#[cfg(test)]
mod tests {
    use factkeep_contract::{Key, Timestamp};
    use factkeep_team::shapes::Role;

    use super::*;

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
            assert_eq!(get(&loads, &[own, computers].concat()).await, name);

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
}
