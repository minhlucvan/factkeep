//! Who may ask: the keys, in a file of their own beside the facts.
//!
//! The command that ends a key is another program than the server, so both read and write one SQLite file. A key
//! itself is never in it, only its SHA-256.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use factkeep_app::Error;
use factkeep_contract::{Author, Clock, Key, Timestamp};
use factkeep_team::shapes::Role;
use rusqlite::{Connection, ErrorCode, OptionalExtension, Row, TransactionBehavior, params};
use schemars::JsonSchema;
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::heard::Heard;
use crate::returning::HeardCopies;

/// Starts every key, so that a tool that looks for secrets can find a lost one.
const PREFIX: &str = "fk_";
/// Marks the file as ours: "Fkey" in ASCII.
const APPLICATION: i64 = 0x466b_6579;
/// What brings a file from one format to the next. A new file goes through all of them.
const STEPS: [&str; 13] = [
    "CREATE TABLE keys (
        id TEXT PRIMARY KEY, hash TEXT NOT NULL UNIQUE, workspace TEXT NOT NULL, name TEXT NOT NULL,
        role TEXT NOT NULL, made_at INTEGER NOT NULL, ends_at INTEGER, ended_at INTEGER
    ) STRICT",
    "ALTER TABLE keys ADD COLUMN parent TEXT; ALTER TABLE keys ADD COLUMN owner TEXT",
    "ALTER TABLE keys ADD COLUMN computer TEXT",
    // `root` is the first space of the row that this one was made from. A workspace that was made by hand has no line.
    "CREATE TABLE spaces (
        address TEXT PRIMARY KEY, title TEXT NOT NULL, made_at INTEGER NOT NULL, root TEXT NOT NULL
    ) STRICT",
    "CREATE TABLE heard (
        workspace TEXT NOT NULL, name TEXT NOT NULL, at INTEGER NOT NULL, PRIMARY KEY (workspace, name)
    ) STRICT, WITHOUT ROWID",
    "CREATE TABLE seen (
        workspace TEXT NOT NULL, name TEXT NOT NULL, page TEXT NOT NULL, upto INTEGER NOT NULL,
        PRIMARY KEY (workspace, name, page)
    ) STRICT, WITHOUT ROWID",
    "CREATE TABLE favourites (
        workspace TEXT NOT NULL, name TEXT NOT NULL, page TEXT NOT NULL, place INTEGER NOT NULL,
        PRIMARY KEY (workspace, name, page)
    ) STRICT, WITHOUT ROWID",
    // The spaces whose pages these two tables still name by address: see `kept`.
    "CREATE TABLE by_address (workspace TEXT PRIMARY KEY) STRICT, WITHOUT ROWID;
    INSERT INTO by_address SELECT workspace FROM seen UNION SELECT workspace FROM favourites",
    // The last round of each folder outside that ended: see `in_step`. Without `apart`, there were too many to name.
    "CREATE TABLE rounds (
        workspace TEXT NOT NULL, folder TEXT NOT NULL, rule INTEGER NOT NULL, upto INTEGER NOT NULL,
        told INTEGER NOT NULL, at INTEGER NOT NULL, apart TEXT, PRIMARY KEY (workspace, folder)
    ) STRICT, WITHOUT ROWID",
    // When a key that could not approve got that right. Without it, it had its role since it was made.
    "ALTER TABLE keys ADD COLUMN raised_at INTEGER",
    // What someone put aside until a day. `item` is named as in `seen`.
    "CREATE TABLE aside (
        workspace TEXT NOT NULL, name TEXT NOT NULL, item TEXT NOT NULL, version INTEGER NOT NULL,
        until TEXT NOT NULL, minutes_ahead INTEGER, PRIMARY KEY (workspace, name, item)
    ) STRICT, WITHOUT ROWID;
    -- The day for which someone took a task of theirs.
    CREATE TABLE task_days (
        workspace TEXT NOT NULL, name TEXT NOT NULL, task TEXT NOT NULL, day TEXT NOT NULL,
        PRIMARY KEY (workspace, name, task)
    ) STRICT, WITHOUT ROWID",
    // Named as in `apart`: see `in_step`. A round from before said nothing of these.
    "ALTER TABLE rounds ADD COLUMN kept_back TEXT NOT NULL DEFAULT '[]';
    ALTER TABLE rounds ADD COLUMN not_approved TEXT NOT NULL DEFAULT '[]'",
    // The running copies of each agent, with the key that each came with last, and those that write nothing more.
    "CREATE TABLE copies (
        workspace TEXT NOT NULL, name TEXT NOT NULL, instance TEXT NOT NULL, key TEXT NOT NULL,
        at INTEGER NOT NULL, PRIMARY KEY (workspace, name, instance)
    ) STRICT, WITHOUT ROWID;
    CREATE TABLE replaced (
        workspace TEXT NOT NULL, name TEXT NOT NULL, instance TEXT NOT NULL, by TEXT NOT NULL,
        at INTEGER NOT NULL, PRIMARY KEY (workspace, name, instance)
    ) STRICT, WITHOUT ROWID",
];
const FORMAT: i64 = STEPS.len() as i64;
/// A key ends with the key that it came from, and that one with its own. It may never do more than they may. There are never more than two above.
const LINES: &str = "SELECT k.id, k.workspace, k.name, k.role, k.made_at,
        (SELECT min(a.ends_at) FROM keys a WHERE a.id IN (k.id, k.parent, p.parent)),
        (SELECT min(a.ended_at) FROM keys a WHERE a.id IN (k.id, k.parent, p.parent)),
        k.parent, k.owner, k.computer, p.role, (SELECT g.role FROM keys g WHERE g.id = p.parent)
    FROM keys k LEFT JOIN keys p ON p.id = k.parent";
/// Each name of an agent belongs to whoever logged in as it last.
const OWNERS: &str = "SELECT name, owner, max(rowid) FROM keys
    WHERE workspace = ?1 AND name GLOB 'agents/*' AND owner IS NOT NULL GROUP BY name";
const DAY: i64 = 24 * 60 * 60 * 1000;
/// The longest that a key with an end may last.
const MOST_DAYS: u32 = 3650;
/// How long the login of a computer lasts.
const COMPUTER_DAYS: u32 = 90;
/// How many good logins one person may have in a workspace, of computers and agents together.
const MOST_LOGINS: usize = 1_000;
/// How many spaces can come from one, and from those that were made in them.
const MOST_SPACES: i64 = 100;
/// How many names of agents one person may own in a workspace.
pub(crate) const MOST_NAMES: i64 = 200;

/// A key as it can be shown. It cannot be used to ask for anything.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize)]
pub struct KeyLine {
    /// Names the key in commands and in `me`.
    pub id: String,
    /// The one workspace it opens.
    pub workspace: String,
    /// Who holds it, such as `agents/researcher` or `people/ana`.
    pub name: Key,
    /// What it may do.
    pub role: Role,
    /// When it was made.
    pub made_at: Timestamp,
    /// When it ends by itself, or a key that it came from does.
    pub ends_at: Option<Timestamp>,
    /// When a person ended it, or a key that it came from.
    pub ended_at: Option<Timestamp>,
    /// The key that it came from, if it was made by logging in.
    pub parent: Option<String>,
    /// The person who logged in. A key that was made by hand has none.
    pub owner: Option<Key>,
    /// What the computer calls itself, if this is the login of one and it said so.
    pub computer: Option<String>,
}

/// A new login as whoever asked for it gets it.
#[derive(JsonSchema, Serialize)]
pub(crate) struct Login {
    #[serde(flatten)]
    line: KeyLine,
    /// What people call its workspace.
    title: String,
}

/// What came of asking for the name of an agent.
pub(crate) enum Naming {
    Given {
        line: Box<KeyLine>,
        secret: String,
        /// The good keys that others have for a name that was just taken.
        earlier: Vec<KeyLine>,
    },
    /// It belongs to someone else, or to nobody who logged in.
    Taken,
    /// The person owns [`MOST_NAMES`] others.
    TooMany,
    /// The key that asked has ended meanwhile.
    Ended,
}

/// What came of a change to who may do what in a workspace.
pub(crate) enum Change {
    Done,
    /// Nobody would look after the workspace any more. Someone else in it, if there is one.
    LastOne(Option<Key>),
    /// There is no such person or key in this workspace.
    Unknown,
    /// Whoever asked has lost the right meanwhile.
    Lost,
}

/// What came of changing the name of a person in a workspace.
pub(crate) enum Renamed {
    Done,
    /// The key that asked has ended meanwhile, or is not the own key of a person.
    Lost,
    /// Another key in the workspace already has this name.
    Taken,
}

impl KeyLine {
    pub(crate) fn is_agent(&self) -> bool {
        self.name.as_str().starts_with("agents/")
    }

    /// Whether this is the own key of a person, and not the login of a computer that has their name.
    pub(crate) fn is_own(&self) -> bool {
        !self.is_agent() && self.parent.is_none()
    }

    /// The person whom all of this counts for. The key of an agent that was made by hand has none.
    pub(crate) fn person(&self) -> Option<&Key> {
        if self.is_agent() { self.owner.as_ref() } else { Some(&self.name) }
    }

    /// Whether it was made by hand, for a computer or for an agent.
    pub(crate) fn kind(&self) -> &'static str {
        match self.parent {
            None => "hand",
            Some(_) if self.is_agent() => "agent",
            Some(_) => "computer",
        }
    }

    fn is_good(&self, now: Timestamp) -> bool {
        self.ended_at.is_none() && self.ends_at.is_none_or(|end| now < end)
    }
}

/// The file with the keys.
pub struct Keys {
    connection: Mutex<Connection>,
    clock: Clock,
    heard: Mutex<Heard>,
    copies: Mutex<HeardCopies>,
}

impl Keys {
    /// Opens the file, and makes it if there is none.
    pub(crate) fn open(path: &Path, clock: Clock) -> Result<Self, Error> {
        let mut connection = Connection::open(path).map_err(failed)?;
        connection.busy_timeout(Duration::from_secs(30)).map_err(failed)?;
        connection
            .execute_batch("PRAGMA synchronous = FULL; PRAGMA fullfsync = ON; PRAGMA journal_mode = WAL;")
            .map_err(failed)?;
        // Two programs may open an old file at once, so the second looks again after the first is done.
        let update = connection.transaction_with_behavior(TransactionBehavior::Immediate).map_err(failed)?;
        let number =
            |name: &str| update.pragma_query_value(None, name, |row| row.get::<_, i64>(0)).map_err(failed);
        let (application, format) = (number("application_id")?, number("user_version")?);
        if format != 0 && application != APPLICATION || !(0..=FORMAT).contains(&format) {
            return Err(Error::Address(
                "the file with the keys is from another program or a newer Factkeep: update Factkeep, or restore \
                 a backup"
                    .into(),
            ));
        }
        for (step, next) in STEPS.iter().zip(1..).filter(|(_, next)| *next > format) {
            update
                .execute_batch(&format!(
                    "{step}; PRAGMA application_id = {APPLICATION}; PRAGMA user_version = {next};"
                ))
                .map_err(failed)?;
        }
        update.commit().map_err(failed)?;
        Ok(Self {
            connection: Mutex::new(connection),
            clock,
            heard: Mutex::default(),
            copies: Mutex::default(),
        })
    }

    pub(crate) fn now(&self) -> Timestamp {
        (self.clock)()
    }

    pub(crate) fn heard(&self) -> MutexGuard<'_, Heard> {
        self.heard.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn copies(&self) -> MutexGuard<'_, HeardCopies> {
        self.copies.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn lock(&self) -> MutexGuard<'_, Connection> {
        self.connection.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Makes a key by hand and returns it. This is the only time that anyone sees it.
    pub(crate) fn add(
        &self,
        workspace: &str,
        name: &Key,
        role: Role,
        days: Option<u32>,
    ) -> Result<(KeyLine, String), Error> {
        self.insert(&self.lock(), workspace, name, role, days, None)
    }

    /// Whether this name had a key here, also one that ended. Whoever gets another one also gets what is kept by name.
    pub(crate) fn had_one(&self, workspace: &str, name: &Key) -> Result<bool, Error> {
        let connection = self.lock();
        let mut query = connection
            .prepare_cached("SELECT 1 FROM keys WHERE workspace = ?1 AND name = ?2 AND parent IS NULL")
            .map_err(failed)?;
        query.exists([workspace, name.as_str()]).map_err(failed)
    }

    /// Makes the login of a computer from the own key of a person, or nothing if that key has ended meanwhile.
    pub(crate) fn add_computer(
        &self,
        from: &KeyLine,
        computer: Option<&str>,
    ) -> Result<Option<(KeyLine, String)>, Error> {
        let mut connection = self.lock();
        let change = connection.transaction_with_behavior(TransactionBehavior::Immediate).map_err(failed)?;
        if !self.is_still_good(&change, from)? {
            return Ok(None);
        }
        self.has_room(&change, from)?;
        let role = from.role.min(Role::Work);
        let mut made =
            self.insert(&change, &from.workspace, &from.name, role, Some(COMPUTER_DAYS), Some(from))?;
        if let Some(computer) = computer {
            change
                .execute("UPDATE keys SET computer = ?2 WHERE id = ?1", [&made.0.id, computer])
                .map_err(failed)?;
            made.0.computer = Some(computer.into());
        }
        change.commit().map_err(failed)?;
        Ok(Some(made))
    }

    /// Makes the key of an agent from the key or the login of a person who may work. `others` says whether someone
    /// else put up instructions under a name that never had a key.
    pub(crate) fn add_agent(&self, from: &KeyLine, name: &Key, others: bool) -> Result<Naming, Error> {
        let mut connection = self.lock();
        // Whose name it is and the new key are one step, also for another program with this file.
        let change = connection.transaction_with_behavior(TransactionBehavior::Immediate).map_err(failed)?;
        if !self.is_still_good(&change, from)? {
            return Ok(Naming::Ended);
        }
        let is_theirs = match owner(&change, &from.workspace, name)? {
            None => !others,
            Some(owner) => owner.as_ref() == Some(&from.name),
        };
        if !is_theirs && !(from.is_own() && from.role >= Role::Manage) {
            return Ok(Naming::Taken);
        }
        self.has_room(&change, from)?;
        let earlier = if is_theirs { Vec::new() } else { self.good_in(&change, &from.workspace)? };
        let is_earlier = |line: &KeyLine| line.name == *name && line.owner.as_ref() != Some(&from.name);
        let earlier = earlier.into_iter().filter(is_earlier).collect();
        let others_of_theirs: i64 = change
            .query_row(
                &format!("SELECT count(*) FROM ({OWNERS}) WHERE name <> ?2 AND owner = ?3"),
                [&from.workspace, name.as_str(), from.name.as_str()],
                |row| row.get(0),
            )
            .map_err(failed)?;
        if others_of_theirs >= MOST_NAMES {
            return Ok(Naming::TooMany);
        }
        let (line, secret) =
            self.insert(&change, &from.workspace, name, from.role.min(Role::Work), None, Some(from))?;
        change.commit().map_err(failed)?;
        Ok(Naming::Given { line: Box::new(line), secret, earlier })
    }

    /// The good own keys of whoever made the first space on this server, one for each space that they made, the first
    /// one first. Somebody else can have the same name in a space that a third one made, so those are left out.
    pub(crate) fn first_person(&self) -> Result<Vec<KeyLine>, Error> {
        let connection = self.lock();
        let mut query = connection
            .prepare_cached(
                "SELECT s.address, (SELECT k.name FROM keys k WHERE k.workspace = s.address AND k.parent IS NULL
                    ORDER BY k.rowid LIMIT 1)
                FROM spaces s WHERE s.root = (SELECT address FROM spaces ORDER BY rowid LIMIT 1) ORDER BY s.rowid",
            )
            .map_err(failed)?;
        let made = query.query_map([], |row| Ok((row.get(0)?, row.get(1)?))).map_err(failed)?;
        let made = made.collect::<Result<Vec<(String, Option<String>)>, _>>().map_err(failed)?;
        let Some(first) = made.first().and_then(|(_, name)| name.clone()) else { return Ok(Vec::new()) };
        let mut found = Vec::new();
        for (address, _) in made.iter().filter(|(_, name)| name.as_ref() == Some(&first)) {
            let own = self.good_in(&connection, address)?.into_iter();
            found.extend(
                own.filter(|line| line.is_own() && line.name.as_str() == first).max_by_key(|line| line.role),
            );
        }
        Ok(found)
    }

    /// Gives an empty workspace its name for people and the key of the one who looks after it. `from` is the key with
    /// which they asked for one more. Nothing is made if that one has ended meanwhile.
    pub(crate) fn add_space(
        &self,
        address: &str,
        title: &str,
        person: &Key,
        from: Option<&KeyLine>,
    ) -> Result<Option<(KeyLine, String)>, Error> {
        let mut connection = self.lock();
        let change = connection.transaction_with_behavior(TransactionBehavior::Immediate).map_err(failed)?;
        let mut root = address.to_owned();
        if let Some(from) = from {
            if !self.is_still_good(&change, from)? {
                return Ok(None);
            }
            let known =
                change.query_row("SELECT root FROM spaces WHERE address = ?1", [&from.workspace], |row| {
                    row.get(0)
                });
            root = known.optional().map_err(failed)?.unwrap_or_else(|| from.workspace.clone());
            let many: i64 = change
                .query_row("SELECT count(*) FROM spaces WHERE root = ?1", [&root], |row| row.get(0))
                .map_err(failed)?;
            if many >= MOST_SPACES {
                return Err(Error::Invalid(format!(
                    "{MOST_SPACES} spaces were made from your first one, and that is the most: use one of them"
                )));
            }
        }
        change
            .execute(
                "INSERT INTO spaces (address, title, made_at, root) VALUES (?1, ?2, ?3, ?4)",
                params![address, title, (self.clock)().as_millis(), root],
            )
            .map_err(failed)?;
        let made = self.insert(&change, address, person, Role::Manage, None, None)?;
        change.commit().map_err(failed)?;
        Ok(Some(made))
    }

    /// Changes what people call the space. The key that asks must still look after the space. A workspace made by
    /// hand has no line in `spaces` yet, and gets one here so that it has a name like any other.
    pub(crate) fn rename_space(&self, from: &KeyLine, title: &str) -> Result<Change, Error> {
        self.change(from, |change, _| {
            let changed = change
                .execute("UPDATE spaces SET title = ?2 WHERE address = ?1", params![from.workspace, title])
                .map_err(failed)?;
            if changed == 0 {
                change
                    .execute(
                        "INSERT INTO spaces (address, title, made_at, root) VALUES (?1, ?2, ?3, ?1)",
                        params![from.workspace, title, (self.clock)().as_millis()],
                    )
                    .map_err(failed)?;
            }
            Ok(Change::Done)
        })
    }

    /// Changes the name of a person in the workspace of `from`: every key of theirs, the owner of each agent that
    /// names them, and what they kept, saw, put aside or took for a day. Their keys keep their ids, so those who are
    /// signed in go on; facts keep the name that was on them. All of it is one step.
    pub(crate) fn rename_person(&self, from: &KeyLine, name: &Key) -> Result<Renamed, Error> {
        let mut connection = self.lock();
        let change = connection.transaction_with_behavior(TransactionBehavior::Immediate).map_err(failed)?;
        let now = (self.clock)();
        let Some(own) = find(&change, "id", &from.id)? else { return Ok(Renamed::Lost) };
        // The key must still be good and still be the own key of a person, and whoever asks with it may have renamed
        // it in another tab meanwhile: then its name here is the one to move.
        if !own.is_good(now) || !own.is_own() {
            return Ok(Renamed::Lost);
        }
        let (workspace, old) = (own.workspace, own.name);
        if old == *name {
            return Ok(Renamed::Done);
        }
        let taken = change
            .query_row(
                "SELECT 1 FROM keys WHERE workspace = ?1 AND name = ?2 AND name <> ?3 LIMIT 1",
                params![workspace.as_str(), name.as_str(), old.as_str()],
                |_| Ok(()),
            )
            .optional()
            .map_err(failed)?
            .is_some();
        if taken {
            return Ok(Renamed::Taken);
        }
        for sql in [
            "UPDATE keys SET name = ?3 WHERE workspace = ?1 AND name = ?2",
            "UPDATE keys SET owner = ?3 WHERE workspace = ?1 AND owner = ?2",
            "UPDATE heard SET name = ?3 WHERE workspace = ?1 AND name = ?2",
            "UPDATE seen SET name = ?3 WHERE workspace = ?1 AND name = ?2",
            "UPDATE favourites SET name = ?3 WHERE workspace = ?1 AND name = ?2",
            "UPDATE aside SET name = ?3 WHERE workspace = ?1 AND name = ?2",
            "UPDATE task_days SET name = ?3 WHERE workspace = ?1 AND name = ?2",
        ] {
            change.execute(sql, params![workspace.as_str(), old.as_str(), name.as_str()]).map_err(failed)?;
        }
        change.commit().map_err(failed)?;
        Ok(Renamed::Done)
    }

    /// A new login as whoever asked for it gets it, with what people call its workspace.
    pub(crate) fn shown(&self, line: KeyLine) -> Result<Login, Error> {
        Ok(Login { title: self.title(&line.workspace)?, line })
    }

    /// Whether a person made this workspace in the browser. In such a one no agent gets a login before a yes.
    pub(crate) fn is_space(&self, workspace: &str) -> Result<bool, Error> {
        self.lock()
            .query_row("SELECT count(*) FROM spaces WHERE address = ?1", [workspace], |row| {
                row.get::<_, i64>(0)
            })
            .map(|found| found > 0)
            .map_err(failed)
    }

    /// What people call a workspace. One that was made by hand has only the name that its folder has.
    pub fn title(&self, workspace: &str) -> Result<String, Error> {
        let connection = self.lock();
        let mut query =
            connection.prepare_cached("SELECT title FROM spaces WHERE address = ?1").map_err(failed)?;
        let title = query.query_row([workspace], |row| row.get(0)).optional().map_err(failed)?;
        Ok(title.unwrap_or_else(|| workspace.to_owned()))
    }

    /// The keys of a workspace that are good now.
    pub(crate) fn good_ones(&self, workspace: &str) -> Result<Vec<KeyLine>, Error> {
        self.good_in(&self.lock(), workspace)
    }

    fn good_in(&self, connection: &Connection, workspace: &str) -> Result<Vec<KeyLine>, Error> {
        let now = (self.clock)();
        let mut lines = list(connection)?;
        lines.retain(|line| line.workspace == workspace && line.is_good(now));
        Ok(lines)
    }

    /// The owner of each name of an agent that has one.
    pub(crate) fn owners(&self, workspace: &str) -> Result<HashMap<String, String>, Error> {
        let connection = self.lock();
        let mut query = connection.prepare_cached(OWNERS).map_err(failed)?;
        let pairs = query.query_map([workspace], |row| Ok((row.get(0)?, row.get(1)?))).map_err(failed)?;
        pairs.collect::<Result<_, _>>().map_err(failed)
    }

    /// Whose name this is. `None` if it never had a key, and `Some(None)` if all of its keys were made by hand.
    pub(crate) fn owner(&self, workspace: &str, name: &Key) -> Result<Option<Option<Key>>, Error> {
        owner(&self.lock(), workspace, name)
    }

    /// The person who looks after an agent, with the most that one of their own keys may do now. `None` if its keys were all
    /// made by hand, or if that person has no good key any more.
    pub(crate) fn carer(&self, workspace: &str, agent: &Key) -> Result<Option<(Key, Role)>, Error> {
        let connection = self.lock();
        let Some(person) = owner(&connection, workspace, agent)?.flatten() else { return Ok(None) };
        let now = (self.clock)();
        let mut query = connection
            .prepare_cached(&format!("{LINES} WHERE k.workspace = ?1 AND k.name = ?2 AND k.parent IS NULL"))
            .map_err(failed)?;
        let lines = query.query_map([workspace, person.as_str()], line).map_err(failed)?;
        let lines = lines.collect::<Result<Vec<_>, _>>().map_err(failed)?;
        let role = lines.iter().filter(|line| line.is_good(now)).map(|line| line.role).max();
        Ok(role.map(|role| (person, role)))
    }

    /// Whether this person could approve all the time since that moment, and still may. One key can end while another one goes on. Only
    /// the own keys of a person can approve: a login that came from one can at most `work`.
    pub(crate) fn approves_since(
        &self,
        workspace: &str,
        person: &Key,
        since: Timestamp,
    ) -> Result<bool, Error> {
        let connection = self.lock();
        let mut query = connection
            .prepare_cached(
                "SELECT coalesce(raised_at, made_at), min(coalesce(ended_at, ?3), coalesce(ends_at, ?3)) FROM keys
                 WHERE workspace = ?1 AND name = ?2 AND parent IS NULL AND role IN ('approve', 'manage')
                 GROUP BY id ORDER BY 1",
            )
            .map_err(failed)?;
        let times = query.query_map(params![workspace, person.as_str(), i64::MAX], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?))
        });
        let mut upto = since.as_millis();
        for time in times.map_err(failed)? {
            let (from, end) = time.map_err(failed)?;
            if from <= upto {
                upto = upto.max(end);
            }
        }
        Ok((self.clock)().as_millis() < upto)
    }

    /// Says what a person may do from now on, with every key that they have here. What came from those keys follows.
    pub(crate) fn set_role(&self, from: &KeyLine, name: &Key, role: Role) -> Result<Change, Error> {
        self.change(from, |change, own| {
            let (theirs, others): (Vec<_>, Vec<_>) = own.into_iter().partition(|line| line.name == *name);
            if theirs.is_empty() {
                return Ok(Change::Unknown);
            }
            if role < Role::Manage && !others.iter().any(|line| line.role == Role::Manage) {
                return Ok(Change::LastOne(others.into_iter().next().map(|line| line.name)));
            }
            for line in theirs {
                let raised = line.role < Role::Approve && role >= Role::Approve;
                change
                    .execute(
                        "UPDATE keys SET role = ?2, raised_at = coalesce(?3, raised_at) WHERE id = ?1",
                        params![line.id, word(role), raised.then(|| (self.clock)().as_millis())],
                    )
                    .map_err(failed)?;
            }
            Ok(Change::Done)
        })
    }

    /// Ends a key of the workspace of `from`, which stays good. So someone still looks after it.
    pub(crate) fn end_other(&self, from: &KeyLine, id: &str) -> Result<Change, Error> {
        self.change(from, |change, _| {
            let now = (self.clock)().as_millis();
            let ended = change.execute(
                "UPDATE keys SET ended_at = coalesce(ended_at, ?3) WHERE id = ?1 AND workspace = ?2",
                params![id, from.workspace, now],
            );
            Ok(if ended.map_err(failed)? == 0 { Change::Unknown } else { Change::Done })
        })
    }

    /// Does something for a key that may manage, if it still may, and with nobody else in between. It gets the good own
    /// keys of the people in that workspace.
    fn change(
        &self,
        from: &KeyLine,
        then: impl FnOnce(&Connection, Vec<KeyLine>) -> Result<Change, Error>,
    ) -> Result<Change, Error> {
        let mut connection = self.lock();
        let change = connection.transaction_with_behavior(TransactionBehavior::Immediate).map_err(failed)?;
        let mut own = self.good_in(&change, &from.workspace)?;
        own.retain(KeyLine::is_own);
        if !own.iter().any(|line| line.id == from.id && line.role == Role::Manage) {
            return Ok(Change::Lost);
        }
        let done = then(&change, own)?;
        change.commit().map_err(failed)?;
        Ok(done)
    }

    /// Refuses one more login if this person has as many good ones as one may have.
    fn has_room(&self, connection: &Connection, from: &KeyLine) -> Result<(), Error> {
        let good = self.good_in(connection, &from.workspace)?;
        if good.iter().filter(|line| line.owner.as_ref() == Some(&from.name)).count() < MOST_LOGINS {
            return Ok(());
        }
        Err(Error::Invalid(format!(
            "you have {MOST_LOGINS} logins that still work, and that is the most: end those that nobody uses on the \
             page /agents of this server"
        )))
    }

    fn is_still_good(&self, connection: &Connection, key: &KeyLine) -> Result<bool, Error> {
        Ok(find(connection, "id", &key.id)?.is_some_and(|line| line.is_good((self.clock)())))
    }

    fn insert(
        &self,
        connection: &Connection,
        workspace: &str,
        name: &Key,
        role: Role,
        days: Option<u32>,
        from: Option<&KeyLine>,
    ) -> Result<(KeyLine, String), Error> {
        let below = |place: &str| name.as_str().starts_with(place);
        if !below("agents/") && !below("people/") {
            return Err(Error::Invalid(format!(
                "`{name}` is not the name of an agent or a person: use agents/researcher or people/ana"
            )));
        }
        if below("agents/") && role > Role::Work {
            return Err(Error::Invalid(format!(
                "`{name}` is an agent, and an agent never accepts its own work: its key can have the role `work` or `read`"
            )));
        }
        if !Author::fits(name.as_str()) {
            return Err(Error::Invalid(format!(
                "a name has at most {} characters: choose a shorter one",
                factkeep_contract::MAX_NAME
            )));
        }
        if days.is_some_and(|days| days == 0 || days > MOST_DAYS) {
            return Err(Error::Invalid(format!("a key can last 1 to {MOST_DAYS} days")));
        }
        let now = (self.clock)();
        let ends_at = days
            .map(|days| Timestamp::from_millis(now.as_millis() + i64::from(days) * DAY))
            .transpose()
            .map_err(|error| Error::Invalid(error.to_string()))?;
        let secret = format!("{PREFIX}{}", random()?);
        let hash = hash(secret.as_bytes());
        let id = hash[..8].to_owned();
        connection
            .execute(
                "INSERT INTO keys (id, hash, workspace, name, role, made_at, ends_at, parent, owner)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    id,
                    hash,
                    workspace,
                    name.as_str(),
                    word(role),
                    now.as_millis(),
                    ends_at.map(Timestamp::as_millis),
                    from.map(|from| &from.id),
                    from.map(|from| from.name.as_str()),
                ],
            )
            .map_err(failed)?;
        // Read back, because it may end earlier with the key that it came from.
        let line = find(connection, "id", &id)?;
        let line = line.ok_or_else(|| Error::Address("the new key is not in its file: try again".into()))?;
        Ok((line, secret))
    }

    /// Every key, also those that ended.
    pub fn list(&self) -> Result<Vec<KeyLine>, Error> {
        list(&self.lock())
    }

    /// Ends a key now. Ending it twice changes nothing.
    pub fn end(&self, id: &str) -> Result<KeyLine, Error> {
        let now = (self.clock)().as_millis();
        self.lock()
            .execute("UPDATE keys SET ended_at = ?2 WHERE id = ?1 AND ended_at IS NULL", params![id, now])
            .map_err(failed)?;
        self.line("id", id)?.ok_or_else(|| {
            Error::Invalid(format!(
                "there is no key `{id}`: `factkeep server key list` shows the first column to use"
            ))
        })
    }

    /// Ends every key of a name in a workspace that is still good, for someone who no longer has the id.
    pub fn end_all(&self, workspace: &str, name: &Key) -> Result<Vec<KeyLine>, Error> {
        let now = (self.clock)();
        let of_name = |line: &KeyLine| line.workspace == workspace && line.name == *name && line.is_good(now);
        let good: Vec<_> = self.list()?.into_iter().filter(of_name).collect();
        if good.is_empty() {
            return Err(Error::Invalid(format!(
                "`{name}` has no key in `{workspace}` that still works: `factkeep server key list` shows all"
            )));
        }
        good.iter().map(|line| self.end(&line.id)).collect()
    }

    /// The key that someone sent, if it is good now.
    pub(crate) fn good(&self, secret: &str) -> Result<Option<KeyLine>, Error> {
        // Only a hash is looked up, so the time this takes says nothing about any key.
        Ok(self.line("hash", &hash(secret.as_bytes()))?.filter(|line| line.is_good((self.clock)())))
    }

    /// The key with this id, if it is still good.
    pub(crate) fn still_good(&self, id: &str) -> Result<Option<KeyLine>, Error> {
        Ok(self.line("id", id)?.filter(|line| line.is_good((self.clock)())))
    }

    fn line(&self, column: &str, value: &str) -> Result<Option<KeyLine>, Error> {
        find(&self.lock(), column, value)
    }
}

fn list(connection: &Connection) -> Result<Vec<KeyLine>, Error> {
    let mut query = connection
        .prepare_cached(&format!("{LINES} ORDER BY k.workspace, k.name, k.made_at, k.id"))
        .map_err(failed)?;
    let lines = query.query_map([], line).map_err(failed)?;
    lines.collect::<Result<_, _>>().map_err(failed)
}

fn find(connection: &Connection, column: &str, value: &str) -> Result<Option<KeyLine>, Error> {
    connection
        .prepare_cached(&format!("{LINES} WHERE k.{column} = ?1"))
        .and_then(|mut query| query.query_row([value], line).optional())
        .map_err(failed)
}

fn owner(connection: &Connection, workspace: &str, name: &Key) -> Result<Option<Option<Key>>, Error> {
    connection
        .query_row(
            "SELECT owner FROM keys WHERE workspace = ?1 AND name = ?2 ORDER BY owner IS NULL, rowid DESC LIMIT 1",
            [workspace, name.as_str()],
            |row| known_as(row, 0),
        )
        .optional()
        .map_err(failed)
}

/// The name in a column that may be empty.
fn known_as(row: &Row<'_>, column: usize) -> rusqlite::Result<Option<Key>> {
    let wrong = |_| rusqlite::Error::InvalidColumnType(column, String::new(), rusqlite::types::Type::Text);
    row.get::<_, Option<String>>(column)?.map(|name| Key::parse(&name).map_err(wrong)).transpose()
}

fn line(row: &Row<'_>) -> rusqlite::Result<KeyLine> {
    let wrong = |column: usize| {
        rusqlite::Error::InvalidColumnType(column, String::new(), rusqlite::types::Type::Text)
    };
    let moment = |column: usize| {
        row.get::<_, Option<i64>>(column)?
            .map(|millis| Timestamp::from_millis(millis).map_err(|_| wrong(column)))
            .transpose()
    };
    let role = |column: usize| {
        let role = row.get::<_, Option<String>>(column)?;
        role.map(|role| serde_json::from_value::<Role>(role.into()).map_err(|_| wrong(column))).transpose()
    };
    let above = [role(10)?, role(11)?];
    let own = role(3)?.ok_or_else(|| wrong(3))?;
    Ok(KeyLine {
        id: row.get(0)?,
        workspace: row.get(1)?,
        name: known_as(row, 2)?.ok_or_else(|| wrong(2))?,
        role: above.into_iter().flatten().fold(own, Role::min),
        made_at: moment(4)?.ok_or_else(|| wrong(4))?,
        ends_at: moment(5)?,
        ended_at: moment(6)?,
        parent: row.get(7)?,
        owner: known_as(row, 8)?,
        computer: row.get(9)?,
    })
}

/// A role as it is stored and shown.
pub(crate) fn word(role: Role) -> &'static str {
    match role {
        Role::Read => "read",
        Role::Work => "work",
        Role::Approve => "approve",
        Role::Manage => "manage",
    }
}

/// 256 random bits as text.
pub(crate) fn random() -> Result<String, Error> {
    let mut bytes = [0_u8; 32];
    getrandom::fill(&mut bytes)
        .map_err(|error| Error::Invalid(format!("this computer gives no random numbers: {error}")))?;
    Ok(hex(&bytes))
}

/// The SHA-256 of some bytes as text.
pub(crate) fn hash(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub(crate) fn failed(error: rusqlite::Error) -> Error {
    let advice = match error.sqlite_error_code() {
        Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt) => "restore it from a backup",
        Some(ErrorCode::DatabaseBusy) => "another program is holding it: try again",
        Some(ErrorCode::DiskFull | ErrorCode::SystemIoFailure) => {
            "look whether its disk is full, make room, then try again"
        }
        _ => "check that you may read and write it and its folder",
    };
    Error::Address(format!("the file with the keys cannot be used: {error}: {advice}"))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use serde_json::{Value, json};

    use super::*;

    /// A folder that is gone after the test.
    struct Place(std::path::PathBuf);

    impl Place {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!("factkeep-keys-{}", random().unwrap()));
            std::fs::create_dir(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for Place {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// A file as the version before made it, with a key that is good, one that a person ended, and one that is over.
    fn old_file(path: &Path) {
        let connection = Connection::open(path).unwrap();
        connection
            .execute_batch(
                "PRAGMA journal_mode = WAL;
                CREATE TABLE keys (
                    id TEXT PRIMARY KEY, hash TEXT NOT NULL UNIQUE, workspace TEXT NOT NULL, name TEXT NOT NULL,
                    role TEXT NOT NULL, made_at INTEGER NOT NULL, ends_at INTEGER, ended_at INTEGER
                ) STRICT;
                PRAGMA application_id = 0x466b6579;
                PRAGMA user_version = 1;",
            )
            .unwrap();
        let rows = [
            ("fk_good", "people/ana", "manage", Some(9_000), None),
            ("fk_agent", "agents/writer", "work", None, None),
            ("fk_ended", "people/bo", "approve", None, Some(1_500)),
            ("fk_over", "agents/reader", "read", Some(1_800), None),
        ];
        for (secret, name, role, ends_at, ended_at) in rows {
            let hash = hash(secret.as_bytes());
            connection
                .execute(
                    "INSERT INTO keys VALUES (?1, ?2, 'acme', ?3, ?4, 1000, ?5, ?6)",
                    params![&hash[..8], hash, name, role, ends_at, ended_at],
                )
                .unwrap();
        }
    }

    fn open(path: &Path) -> Result<Keys, Error> {
        Keys::open(path, Arc::new(|| Timestamp::from_millis(2_000).unwrap()))
    }

    #[test]
    fn a_name_is_heard_to_the_minute_and_stays_known() {
        use std::sync::atomic::{AtomicI64, Ordering};

        let folder = Place::new();
        let path = folder.0.join("keys.db");
        let time = Arc::new(AtomicI64::new(1_000_000));
        let read = Arc::clone(&time);
        let clock: Clock = Arc::new(move || Timestamp::from_millis(read.load(Ordering::SeqCst)).unwrap());
        let keys = Keys::open(&path, Arc::clone(&clock)).unwrap();
        let (line, _) = keys.add("acme", &Key::parse("agents/reader").unwrap(), Role::Work, None).unwrap();
        let ask = || {
            if keys.is_time_to_hear(&line) {
                keys.hear(&line).unwrap();
            }
        };
        let heard =
            |keys: &Keys| keys.heard_in("acme").unwrap().get("agents/reader").map(|at| at.as_millis());
        assert_eq!(heard(&keys), None);
        ask();
        time.fetch_add(30_000, Ordering::SeqCst);
        ask();
        assert_eq!(heard(&keys), Some(1_000_000), "not each request is written down");
        time.fetch_add(40_000, Ordering::SeqCst);
        ask();
        // The clock was an hour ahead, and is right again.
        time.fetch_sub(3_600_000, Ordering::SeqCst);
        assert_eq!(heard(&keys), Some(1_070_000));
        ask();
        assert_eq!(heard(&Keys::open(&path, clock).unwrap()), Some(1_070_000 - 3_600_000));
        assert!(keys.heard_in("beta").unwrap().is_empty());
    }

    /// Scenario: mandates: Who gave it may no longer approve
    /// Scenario: mandates: They get the right back
    /// Scenario: mandates: One of two keys ends
    #[test]
    fn a_right_that_was_gone_for_a_time_is_noticed() {
        use std::sync::atomic::{AtomicI64, Ordering};

        let folder = Place::new();
        let time = Arc::new(AtomicI64::new(1_000));
        let read = Arc::clone(&time);
        let clock: Clock = Arc::new(move || Timestamp::from_millis(read.load(Ordering::SeqCst)).unwrap());
        let keys = Keys::open(&folder.0.join("keys.db"), clock).unwrap();
        let name = |name: &str| Key::parse(name).unwrap();
        let (ana, ben) = (name("people/ana"), name("people/ben"));
        let later = || time.fetch_add(10, Ordering::SeqCst) + 10;
        let could =
            |since: i64| keys.approves_since("acme", &ben, Timestamp::from_millis(since).unwrap()).unwrap();
        let set = |from: &KeyLine, role| {
            assert!(matches!(keys.set_role(from, &ben, role).unwrap(), Change::Done));
        };
        let (boss, _) = keys.add("acme", &ana, Role::Manage, None).unwrap();
        assert!(!could(1_000), "he has no key");
        let (first, _) = keys.add("acme", &ben, Role::Approve, None).unwrap();
        // The right in another space says nothing about this one.
        keys.add("beta", &ben, Role::Manage, None).unwrap();
        let yes = later();
        assert!(could(yes));
        set(&boss, Role::Manage);
        later();
        set(&boss, Role::Approve);
        later();
        assert!(could(yes), "he could approve all the time");
        set(&boss, Role::Work);
        later();
        assert!(!could(yes));
        set(&boss, Role::Approve);
        let again = later();
        assert!(!could(yes), "a time without the right is not forgotten");
        assert!(could(again));
        // A second key before the first one ends leaves no gap, and one after it does.
        let (second, _) = keys.add("acme", &ben, Role::Approve, Some(1)).unwrap();
        later();
        keys.end(&first.id).unwrap();
        later();
        assert!(could(again));
        keys.end_other(&boss, &second.id).unwrap();
        assert!(!could(again));
        later();
        keys.add("acme", &ben, Role::Approve, Some(1)).unwrap();
        let last = later();
        assert!(!could(again));
        assert!(could(last));
        time.fetch_add(DAY, Ordering::SeqCst);
        assert!(!could(last), "its days are over");
    }

    /// Scenario: server: A server is updated
    #[test]
    fn old_keys_keep_their_name_role_and_end() {
        let folder = Place::new();
        let path = folder.0.join("keys.db");
        old_file(&path);
        // The server and a command may both be the first.
        std::thread::scope(|scope| {
            let all: Vec<_> = (0..8).map(|_| scope.spawn(|| open(&path).map(drop))).collect();
            all.into_iter().for_each(|one| one.join().unwrap().unwrap());
        });
        let keys = open(&path).unwrap();
        let is_good = |secret: &str| keys.good(secret).unwrap().is_some();
        assert!(is_good("fk_good") && is_good("fk_agent") && !is_good("fk_ended") && !is_good("fk_over"));
        let shown: Vec<Value> = keys.list().unwrap().iter().map(|line| json!(line)).collect();
        let at = |millis: i64| json!(Timestamp::from_millis(millis).unwrap());
        let wanted = [
            ("agents/reader", "read", at(1_800), Value::Null),
            ("agents/writer", "work", Value::Null, Value::Null),
            ("people/ana", "manage", at(9_000), Value::Null),
            ("people/bo", "approve", Value::Null, at(1_500)),
        ];
        for (line, (name, role, ends_at, ended_at)) in shown.iter().zip(wanted) {
            assert_eq!((&line["name"], &line["role"]), (&json!(name), &json!(role)));
            assert_eq!(
                (&line["ends_at"], &line["ended_at"], &line["made_at"]),
                (&ends_at, &ended_at, &at(1_000))
            );
            assert_eq!((line.get("parent"), line.get("owner")), (Some(&Value::Null), Some(&Value::Null)));
        }
        assert_eq!(shown.len(), 4);
    }

    /// Scenario: server: A server is updated
    #[test]
    fn a_file_of_format_9_keeps_its_keys_and_their_rights() {
        let folder = Place::new();
        let path = folder.0.join("keys.db");
        {
            let connection = Connection::open(&path).unwrap();
            // These steps are what the version before ran, word for word.
            connection.execute_batch(&STEPS[..9].join(";")).unwrap();
            let marks = format!("PRAGMA application_id = {APPLICATION}; PRAGMA user_version = 9;");
            connection.execute_batch(&marks).unwrap();
            for (secret, name, role, parent) in [
                ("fk_ana", "people/ana", "manage", None),
                ("fk_ben", "people/ben", "work", None),
                ("fk_computer", "people/ana", "work", Some("a")),
            ] {
                let id = &secret[3..4];
                let id = if parent.is_some() { "c" } else { id };
                let row = params![id, hash(secret.as_bytes()), name, role, parent];
                connection
                    .execute(
                        "INSERT INTO keys (id, hash, workspace, name, role, made_at, parent)
                         VALUES (?1, ?2, 'acme', ?3, ?4, 1000, ?5)",
                        row,
                    )
                    .unwrap();
            }
        }
        let keys = open(&path).unwrap();
        for (secret, role) in [("fk_ana", Role::Manage), ("fk_ben", Role::Work), ("fk_computer", Role::Work)]
        {
            assert_eq!(keys.good(secret).unwrap().unwrap().role, role, "{secret}");
        }
        // A yes from before the update goes on, and nobody got a right by it.
        let yes = Timestamp::from_millis(1_200).unwrap();
        let could = |name: &str| keys.approves_since("acme", &Key::parse(name).unwrap(), yes).unwrap();
        assert_eq!((could("people/ana"), could("people/ben")), (true, false));
        let format = keys.lock().pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0));
        assert_eq!(format, Ok(13));
    }

    /// The server looks at a key a moment before this, and a person may end it in that moment.
    #[test]
    fn a_key_that_just_ended_makes_nothing() {
        let folder = Place::new();
        let keys = open(&folder.0.join("keys.db")).unwrap();
        let person = Key::parse("people/ana").unwrap();
        let (own, _) = keys.add("acme", &person, Role::Work, None).unwrap();
        let (computer, _) = keys.add_computer(&own, None).unwrap().unwrap();
        keys.end(&own.id).unwrap();
        assert!(keys.add_computer(&own, None).unwrap().is_none());
        let name = Key::parse("agents/late").unwrap();
        for from in [&own, &computer] {
            assert!(matches!(keys.add_agent(from, &name, false).unwrap(), Naming::Ended));
        }
        assert_eq!(keys.list().unwrap().len(), 2);
    }

    /// Scenario: server: Logins without end
    #[test]
    fn a_person_has_at_most_1000_good_logins() {
        let folder = Place::new();
        let keys = open(&folder.0.join("keys.db")).unwrap();
        let (ana, bo) = (Key::parse("people/ana").unwrap(), Key::parse("people/bo").unwrap());
        let own = |workspace: &str, name: &Key| keys.add(workspace, name, Role::Work, None).unwrap().0;
        let (first, second) = (own("acme", &ana), own("acme", &ana));
        let others = [own("acme", &bo), own("beta", &ana)];
        // One by one would take long, because each waits for the disk.
        keys.lock()
            .execute(
                "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 999)
                INSERT INTO keys (id, hash, workspace, name, role, made_at, parent, owner)
                SELECT 'k' || i, 'h' || i, 'acme', 'agents/a', 'work', 1000, ?1, 'people/ana' FROM n",
                [&first.id],
            )
            .unwrap();
        let name = Key::parse("agents/a").unwrap();
        // A second key of the same person gives no second share.
        let last = keys.add_computer(&second, None).unwrap().unwrap().0;
        for from in [&first, &second, &last] {
            let refused = keys.add_agent(from, &name, false).err().unwrap().to_string();
            assert!(refused.contains("1000") && refused.contains("/agents"), "{refused}");
        }
        assert!(keys.add_computer(&first, None).is_err());
        for from in &others {
            assert!(keys.add_computer(from, None).unwrap().is_some());
        }
        keys.end("k7").unwrap();
        assert!(matches!(keys.add_agent(&last, &name, false).unwrap(), Naming::Given { .. }));
        assert!(keys.add_agent(&last, &name, false).is_err());
    }

    /// Scenario: server: A rename keeps what the person had
    #[test]
    fn a_rename_moves_every_row_that_names_a_person() {
        let folder = Place::new();
        let keys = open(&folder.0.join("keys.db")).unwrap();
        let parse = |name: &str| Key::parse(name).unwrap();
        let (ana, ben) = (parse("people/ana"), parse("people/ben"));
        let (own, _) = keys.add("acme", &ana, Role::Manage, None).unwrap();
        let (other, _) = keys.add("acme", &ben, Role::Read, None).unwrap();
        let writer = parse("agents/writer");
        let Naming::Given { line: agent, .. } = keys.add_agent(&own, &writer, false).unwrap() else {
            panic!("the agent did not get a key");
        };
        // One row in each thing that is kept by name: heard, seen, favourites, aside and task_days.
        keys.hear(&own).unwrap();
        keys.hear(&other).unwrap();
        keys.lock()
            .execute_batch(
                "INSERT INTO seen (workspace, name, page, upto) VALUES ('acme', 'people/ana', 'notes/tea', 3);
                 INSERT INTO favourites (workspace, name, page, place) VALUES ('acme', 'people/ana', 'notes/tea', 1);
                 INSERT INTO aside (workspace, name, item, version, until, minutes_ahead)
                     VALUES ('acme', 'people/ana', 'notes/tea', 2, '2999-01-04', 0);
                 INSERT INTO task_days (workspace, name, task, day) VALUES ('acme', 'people/ana', 'sys/tasks/call', '2999-01-04');",
            )
            .unwrap();
        let new_name = parse("people/ana-lee");
        assert!(matches!(keys.rename_person(&own, &new_name).unwrap(), Renamed::Done));
        // Every key of the person has the new name and keeps its id. The agent keeps its own name and names the new
        // owner. Another person is untouched.
        let lines = keys.list().unwrap();
        assert_eq!(lines.len(), 3);
        let ana_lines: Vec<_> = lines.iter().filter(|line| line.name == new_name).collect();
        assert_eq!(ana_lines.len(), 1);
        assert_eq!(ana_lines[0].id, own.id, "the key keeps its id");
        let agent_line = lines.iter().find(|line| line.id == agent.id).unwrap();
        assert_eq!((agent_line.name.clone(), agent_line.owner.clone()), (writer, Some(new_name.clone())));
        let ben_line = lines.iter().find(|line| line.id == other.id).unwrap();
        assert_eq!((ben_line.name.clone(), ben_line.owner.clone()), (ben, None));
        // Every table that kept something by the old name has it under the new one, and nobody else's moved.
        let count = |table: &str, who: &str| -> i64 {
            keys.lock()
                .query_row(
                    &format!("SELECT count(*) FROM {table} WHERE workspace = 'acme' AND name = ?1"),
                    [who],
                    |row| row.get(0),
                )
                .unwrap()
        };
        for table in ["heard", "seen", "favourites", "aside", "task_days"] {
            assert_eq!((count(table, "people/ana"), count(table, "people/ana-lee")), (0, 1), "{table}");
        }
        assert_eq!((count("heard", "people/ben"), count("heard", "people/ben-okoye")), (1, 0));
        // The same name again changes nothing and is no refusal. A name that another key here has is refused.
        assert!(matches!(keys.rename_person(&own, &new_name).unwrap(), Renamed::Done));
        assert!(matches!(keys.rename_person(&own, &parse("people/ben")).unwrap(), Renamed::Taken));
        assert!(matches!(keys.rename_person(&other, &new_name).unwrap(), Renamed::Taken));
        // The key of an agent changes no name, and neither does one that ended.
        assert!(matches!(keys.rename_person(&agent, &parse("people/nope")).unwrap(), Renamed::Lost));
        keys.end(&other.id).unwrap();
        assert!(matches!(keys.rename_person(&other, &parse("people/nope")).unwrap(), Renamed::Lost));
    }

    #[test]
    fn a_file_of_someone_else_is_left_alone() {
        let folder = Place::new();
        for (name, application, format) in [("other.db", 7, 1), ("newer.db", 0x466b_6579, 99)] {
            let path = folder.0.join(name);
            let connection = Connection::open(&path).unwrap();
            let marks = format!("PRAGMA application_id = {application}; PRAGMA user_version = {format};");
            connection.execute_batch(&format!("CREATE TABLE keys (id TEXT); {marks}")).unwrap();
            assert!(open(&path).err().unwrap().to_string().contains("another program or a newer Factkeep"));
            let columns =
                connection.query_row("SELECT count(*) FROM pragma_table_info('keys')", [], |row| row.get(0));
            assert_eq!(columns, Ok(1));
        }
    }
}
