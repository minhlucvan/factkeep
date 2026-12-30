//! What the person does. Each act is one commit, for exactly the version they saw.

use std::collections::BTreeSet;

use factkeep_contract::{
    Act, Artifact, At, Author, Dependency, Expected, Fact, Key, Kind, Place, Record, Review, Status, Store,
    StoreError, Value, Version, Write,
};
use factkeep_core::{Standing, about, find};
use serde::Deserialize;
use serde_json::json;

use crate::api::{Answer, parse};
use crate::desk::{
    Bad, Desk, Ground, Refusal, Reviewed, comment, commented, here, shown, under, unmoved, whole,
};
use crate::view::{at_version, read, shown_blocks};

/// How often to try again when an agent wrote at the same moment.
const TRIES: usize = 5;
const MOST_WORDS: usize = 10_000;

#[derive(Deserialize)]
pub struct Said {
    key: Key,
    version: Version,
    /// What the page showed, as `/api/artifact` named it. A version can change in place while the person reads.
    shown: String,
    #[serde(default)]
    words: String,
    #[serde(default)]
    at: Option<Place>,
}

#[derive(Deserialize)]
pub struct Decided {
    act: Act,
    #[serde(flatten)]
    said: Said,
}

#[derive(Deserialize)]
pub struct Settled {
    key: Key,
}

/// What a decision needs once every check has passed.
struct Ready {
    record: Record,
    reviewed: Reviewed,
    /// The name of what is under the version, which an approval covers too.
    under: String,
    /// What must not have changed until the decision is written.
    unmoved: Vec<Dependency>,
}

/// A decision or a comment that the person may make, and that is not written yet.
pub struct Checked {
    /// What it is about.
    pub key: Key,
    /// The version that the person saw.
    pub version: Version,
    /// What they do.
    pub act: Act,
    /// What they say. Empty only with a decision.
    pub words: String,
    /// Where in the artifact, if it is about one place.
    pub at: Option<Place>,
    /// What must still be at these versions when it is written: with a decision the version itself, and with an
    /// approval everything under it.
    pub unmoved: Vec<Dependency>,
}

impl Checked {
    fn new(act: Act, Said { key, version, words, at, .. }: Said, unmoved: Vec<Dependency>) -> Self {
        Self { key, version, act, words, at, unmoved }
    }
}

impl<S: Store> Desk<S> {
    /// The person as the author of what they do here. It is only a name: the seal is what counts.
    fn person(&self) -> Author {
        Author { person: Some(self.by.clone()), ..Author::default() }
    }

    pub(crate) async fn say(&self, said: Said) -> Result<Value, Refusal> {
        words(&said.words)?;
        for _ in 0..TRIES {
            let reviewed = self.open(&said.key, &mut Bad::new()).await?;
            let record = at_version(&reviewed.versions, said.version)?;
            self.as_shown(record, &said).await?;
            let write = self.comment_on(record, &said).await?;
            let key = write.key.clone();
            match self
                .store
                .commit(vec![write], vec![Expected { key: key.clone(), version: None }], self.person())
                .await
            {
                Err(StoreError::Conflict { .. }) => {}
                done => return done.map(|_| json!({"key": key})).map_err(Refusal::from),
            }
        }
        Err(busy())
    }

    pub(crate) async fn decide(&self, Decided { act, said }: Decided) -> Result<Value, Refusal> {
        let spoken = !said.words.trim().is_empty();
        for _ in 0..TRIES {
            let Some(Ready { record, reviewed, under, unmoved }) = self.ready(act, &said).await? else {
                return Ok(json!({}));
            };
            let record = &record;

            let mut writes = Vec::new();
            if spoken {
                writes.push(self.comment_on(record, &said).await?);
            }
            let key = Review::decision_key(&said.key);
            let last = reviewed.decisions.last().map(|decision| decision.version);
            let mut fact = on(&said.key, record.version);
            fact.status = if act == Act::Refuse { Status::Disputed } else { Status::Supported };
            if act == Act::Refuse {
                let scope = Review::scope(&said.key);
                fact.text = format!("Refused. The open comments below `{scope}` say what is wrong.");
            }
            let review = Review::new(act, self.by.clone());
            let under = if act == Act::Approve { under.as_str() } else { "" };
            self.room.trust.close(&key, next(last.or(reviewed.left)), &mut fact, review, record, under);
            let still = |Dependency { key, version, .. }| Expected { key, version: Some(version) };
            let mut expected: Vec<_> = unmoved.into_iter().map(still).collect();
            expected
                .extend(writes.iter().map(|comment| Expected { key: comment.key.clone(), version: None }));
            expected.push(Expected { key: key.clone(), version: last });
            writes.push(Write { anew: last.is_none() && reviewed.left.is_some(), ..Write::new(key, fact) });
            match self.store.commit(writes, expected, self.person()).await {
                // Something moved between reading and writing. Look again: the reason may be one the person must see.
                Err(StoreError::Conflict { .. }) => {}
                done => return done.map(|_| json!({})).map_err(Refusal::from),
            }
        }
        Err(busy())
    }

    /// Checks everything about a decision that only the page knows: that the person saw this very version and what is
    /// under it, that both still hold, and that a refusal says why. `None` if it is decided like that already.
    async fn ready(&self, act: Act, said: &Said) -> Result<Option<Ready>, Refusal> {
        if act == Act::Comment {
            return Err(Refusal::new(400, "a decision is `approve` or `refuse`"));
        }
        let spoken = !said.words.trim().is_empty();
        if spoken {
            words(&said.words)?;
        }
        let mut bad = Bad::new();
        let reviewed = self.open(&said.key, &mut bad).await?;
        whole(bad)?;
        let record = at_version(&reviewed.versions, said.version)?.clone();
        let newest = reviewed.newest();
        if newest.version != record.version {
            let newest = newest.version.0;
            return Err(Refusal::new(
                409,
                format!("version {newest} arrived while you were reading. Look at it, then decide"),
            ));
        }
        let under = self.as_shown(&record, said).await?;
        let asked = match act {
            Act::Approve => Standing::Approved,
            _ => Standing::Refused,
        };
        if !spoken && self.stand(&record, &reviewed).standing == asked {
            return Ok(None);
        }
        // Whether a page may go is no question of what is wrong with it, or below it.
        let asks = Artifact::asks(&record.fact).is_some();
        if act == Act::Refuse && !spoken && !asks && !self.has_open_comment(record.version, &reviewed).await?
        {
            return Err(Refusal::new(400, "say what is wrong, so that an agent can fix it"));
        }
        let mut still = vec![Dependency::new(said.key.clone(), record.version)];
        if act == Act::Approve && !asks {
            let mut bad = Bad::new();
            let underneath = self.underneath(std::slice::from_ref(&record), &mut bad).await?;
            // What cannot be read also counts as moved, so say this first.
            whole(bad)?;
            let moved = Ground::under(&record, &underneath).moved;
            if !moved.is_empty() {
                let moved = moved.iter().map(Key::as_str).collect::<Vec<_>>().join(", ");
                let problem = format!(
                    "this artifact no longer holds, because these facts moved: {moved}. Refuse it, so that an agent brings it up to date"
                );
                return Err(Refusal::new(409, problem));
            }
            still.extend(unmoved(&underneath));
        }
        Ok(Some(Ready { record, reviewed, under, unmoved: still }))
    }

    /// Checks a decision or a comment for whoever writes it in another way. `None` if there is nothing to write.
    pub async fn checked(&self, decides: bool, body: &[u8]) -> Result<Option<Checked>, Answer> {
        let checked = async {
            if decides {
                let Decided { act, said } = parse(body)?;
                return Ok(self.ready(act, &said).await?.map(|ready| Checked::new(act, said, ready.unmoved)));
            }
            let said: Said = parse(body)?;
            words(&said.words)?;
            let reviewed = self.open(&said.key, &mut Bad::new()).await?;
            self.as_shown(at_version(&reviewed.versions, said.version)?, &said).await?;
            Ok(Some(Checked::new(Act::Comment, said, Vec::new())))
        };
        checked.await.map_err(|refusal: Refusal| refusal.into())
    }

    pub(crate) async fn settle(&self, Settled { key }: Settled) -> Result<Value, Refusal> {
        for _ in 0..TRIES {
            let history = self.store.history(std::slice::from_ref(&key), At::Latest).await?.remove(0);
            let not_a_comment = || Refusal::new(400, format!("`{key}` is not a comment"));
            if !Review::is_review_key(&key) {
                return Err(not_a_comment());
            }
            let (Some(first), Some(last)) = (history.first(), history.last()) else {
                return Err(Refusal::new(404, format!("there is no comment named `{key}`")));
            };
            let review =
                Review::read(&first.fact).and_then(Result::ok).filter(|review| review.act == Act::Comment);
            let review = review.ok_or_else(not_a_comment)?;
            let of = commented(&key).ok_or_else(not_a_comment)?;
            if *last.now() != key {
                return Err(moved(&key, last.now()));
            }
            let reviewed = self.one(&of, &mut Bad::new()).await?;
            // An agent can name a version that never was. Its comment must not stay open for ever.
            let newest = reviewed.newest();
            let version = about(first, newest).unwrap_or(newest.version);
            let record = at_version(&reviewed.versions, version).unwrap_or(newest);
            let (mut fact, review) = if self.sealed(first, &reviewed.versions) {
                // The words the person wrote, whatever an agent wrote on top of them.
                (first.fact.clone(), review)
            } else {
                // The seal says that the person wrote this, so none of an agent's words may be under it.
                let mut fact = on(&of, record.version);
                fact.text = "Settled. The app did not write this comment.".into();
                (fact, Review::new(Act::Comment, self.by.clone()))
            };
            fact.status = Status::Superseded;
            self.room.trust.close(&key, next(Some(last.version)), &mut fact, review, record, "");
            let expected = vec![Expected { key: key.clone(), version: Some(last.version) }];
            match self.store.commit(vec![Write::new(key.clone(), fact)], expected, self.person()).await {
                Err(StoreError::Conflict { .. }) => {}
                done => return done.map(|_| json!({})).map_err(Refusal::from),
            }
        }
        Err(busy())
    }

    /// The page that a person has before them. Refuses if it is gone, or stands elsewhere now: another place can give it
    /// another weight.
    async fn open(&self, key: &Key, bad: &mut Bad) -> Result<Reviewed, Refusal> {
        let reviewed = self.one(key, bad).await?;
        if reviewed.now() != key {
            return Err(moved(key, reviewed.now()));
        }
        self.present(key).await?;
        Ok(reviewed)
    }

    /// Refuses unless the record and what it rests on are what the person was shown. Returns the name of the latter.
    async fn as_shown(&self, record: &Record, said: &Said) -> Result<String, Refusal> {
        let sources = self.follow(&record.fact.rests_on, true, &mut Bad::new()).await?;
        let under = under(record, &sources);
        if shown(record, &under) == said.shown {
            return Ok(under);
        }
        Err(Refusal::new(
            409,
            "this version, or a fact it rests on, changed while you were reading, so nothing was saved. Open it again and look at it, then decide",
        ))
    }

    async fn comment_on(&self, record: &Record, said: &Said) -> Result<Write, Refusal> {
        if let Some(at) = &said.at {
            let artifact = read(&record.fact).map_err(|problem| Refusal::new(400, problem))?;
            if shown_blocks(&artifact.body).is_none_or(|blocks| find(&artifact.body, &blocks, at).is_none()) {
                return Err(Refusal::new(
                    400,
                    "this place is not in that version, or could be more than one. Comment on the whole artifact instead",
                ));
            }
        }
        let taken = self.keys(Some(&Review::scope(&said.key))).await?;
        let taken: BTreeSet<u64> = taken.iter().filter_map(|key| comment(&said.key, key)).collect();
        // The first free number, not the one after the last: an agent could take the last there is.
        let free = (1..).find(|number| !taken.contains(number)).unwrap_or_default();
        let key = Review::comment_key(&said.key, free);
        let before = self.store.history(std::slice::from_ref(&key), At::Latest).await?.remove(0);
        let (_, left) = here(&key, before);
        let mut fact = on(&said.key, record.version);
        fact.text = said.words.trim().to_owned();
        let review = Review { at: said.at.clone(), ..Review::new(Act::Comment, self.by.clone()) };
        self.room.trust.close(&key, next(left), &mut fact, review, record, "");
        Ok(Write { anew: left.is_some(), ..Write::new(key, fact) })
    }

    async fn has_open_comment(&self, version: Version, reviewed: &Reviewed) -> Result<bool, StoreError> {
        Ok(self.comments(reviewed.now(), &mut Bad::new()).await?.iter().any(|history| {
            let on_this =
                history.first().is_some_and(|first| about(first, reviewed.newest()) == Some(version));
            on_this
                && history.first().is_some_and(|first| self.sealed(first, &reviewed.versions))
                && self.is_open(history, &reviewed.versions)
        }))
    }
}

/// A fact that a person states about one exact version. It is open until its status says otherwise.
fn on(key: &Key, version: Version) -> Fact {
    let mut fact = Fact::new(Value::Null, Kind::Asserted, Status::Proposed);
    fact.rests_on = vec![Dependency::new(key.clone(), version)];
    fact
}

fn moved(from: &Key, to: &Key) -> Refusal {
    let problem = format!(
        "`{from}` moved to `{to}` while you were reading, so nothing was saved. Look at it there, then decide"
    );
    Refusal::new(409, problem)
}

fn next(last: Option<Version>) -> Version {
    Version(last.map_or(0, |last| last.0) + 1)
}

fn words(words: &str) -> Result<(), Refusal> {
    if words.trim().is_empty() {
        Err(Refusal::new(400, "a comment needs words"))
    } else if words.chars().count() > MOST_WORDS {
        Err(Refusal::new(400, format!("a comment can have at most {MOST_WORDS} characters")))
    } else {
        Ok(())
    }
}

fn busy() -> Refusal {
    Refusal::new(
        409,
        "agents are writing to this artifact right now, so nothing was saved. Try again in a moment",
    )
}
