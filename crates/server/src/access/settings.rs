//! The settings of one space: routes, profiles, grants, assignments and the use of models.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use factkeep_app::Error;
use factkeep_contract::Clock;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::access::db::{SETTINGS_FILE, db_failed, open_db};
use crate::refused::Refused;

/// Marks the file as ours: "Fkst" in ASCII.
const APPLICATION: i64 = 0x466b_7374;
const STEPS: [&str; 1] = ["CREATE TABLE routes (
    key TEXT PRIMARY KEY, name TEXT NOT NULL UNIQUE, door TEXT NOT NULL,
    models_json TEXT NOT NULL, updated_at INTEGER NOT NULL, updated_by TEXT NOT NULL
) STRICT;
CREATE TABLE profiles (
    key TEXT PRIMARY KEY, name TEXT NOT NULL UNIQUE, about TEXT NOT NULL DEFAULT '',
    route TEXT, is_default INTEGER NOT NULL DEFAULT 0, hosts_json TEXT NOT NULL DEFAULT '[]',
    updated_at INTEGER NOT NULL, updated_by TEXT NOT NULL
) STRICT;
CREATE TABLE grants (
    profile TEXT NOT NULL, entry TEXT NOT NULL, how TEXT NOT NULL, PRIMARY KEY (profile, entry)
) STRICT, WITHOUT ROWID;
CREATE TABLE assignments (agent TEXT PRIMARY KEY, profile TEXT NOT NULL) STRICT, WITHOUT ROWID;
CREATE TABLE usage (
    day TEXT NOT NULL, route TEXT NOT NULL, profile TEXT NOT NULL, agent TEXT NOT NULL,
    tokens_in INTEGER NOT NULL DEFAULT 0, tokens_out INTEGER NOT NULL DEFAULT 0, calls INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (day, route, profile, agent)
) STRICT, WITHOUT ROWID;
INSERT OR IGNORE INTO profiles (key, name, about, route, is_default, hosts_json, updated_at, updated_by)
    VALUES ('default', 'Default', '', NULL, 1, '[]', 0, 'server')"];

/// One model of a route, as the route keeps it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct StoredModel {
    pub provider: String,
    pub model: String,
}

/// A route in the settings file.
#[derive(Clone, Debug)]
pub(crate) struct RouteRow {
    pub key: String,
    pub name: String,
    pub door: String,
    pub models: Vec<StoredModel>,
}

/// A profile in the settings file.
#[derive(Clone, Debug)]
pub(crate) struct ProfileRow {
    pub key: String,
    pub name: String,
    pub about: String,
    pub route: Option<String>,
    pub is_default: bool,
    pub hosts: Vec<String>,
}

/// One grant in the settings file.
#[derive(Clone, Debug)]
pub(crate) struct GrantRow {
    pub profile: String,
    pub entry: String,
    pub how: String,
}

/// Today's row of use.
#[derive(Clone, Debug, Default)]
pub(crate) struct UseRow {
    pub route: String,
    pub profile: String,
    pub tokens_in: u64,
    pub tokens_out: u64,
    pub calls: u64,
}

/// What one space has in its settings file, at one moment.
#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub routes: Vec<RouteRow>,
    pub profiles: Vec<ProfileRow>,
    pub grants: Vec<GrantRow>,
    pub assignments: BTreeMap<String, String>,
}

impl State {
    /// Reads all of it. Used by every view and by each change, so that the checks see the same moment.
    pub(crate) fn load(connection: &Connection) -> Result<Self, Refused> {
        let routes = {
            let mut query = connection
                .prepare("SELECT key, name, door, models_json FROM routes ORDER BY rowid")
                .map_err(db)?;
            let rows = query
                .query_map([], |row| {
                    let models: String = row.get(3)?;
                    Ok(RouteRow {
                        key: row.get(0)?,
                        name: row.get(1)?,
                        door: row.get(2)?,
                        models: serde_json::from_str(&models).unwrap_or_default(),
                    })
                })
                .map_err(db)?;
            rows.collect::<Result<Vec<_>, _>>().map_err(db)?
        };
        let profiles = {
            let mut query = connection
                .prepare(
                    "SELECT key, name, about, route, is_default, hosts_json FROM profiles ORDER BY is_default DESC, rowid",
                )
                .map_err(db)?;
            let rows = query
                .query_map([], |row| {
                    let hosts: String = row.get(5)?;
                    Ok(ProfileRow {
                        key: row.get(0)?,
                        name: row.get(1)?,
                        about: row.get(2)?,
                        route: row.get(3)?,
                        is_default: row.get::<_, i64>(4)? != 0,
                        hosts: serde_json::from_str(&hosts).unwrap_or_default(),
                    })
                })
                .map_err(db)?;
            rows.collect::<Result<Vec<_>, _>>().map_err(db)?
        };
        let grants = {
            let mut query = connection
                .prepare("SELECT profile, entry, how FROM grants ORDER BY profile, entry")
                .map_err(db)?;
            let rows = query
                .query_map([], |row| {
                    Ok(GrantRow { profile: row.get(0)?, entry: row.get(1)?, how: row.get(2)? })
                })
                .map_err(db)?;
            rows.collect::<Result<Vec<_>, _>>().map_err(db)?
        };
        let assignments = {
            let mut query =
                connection.prepare("SELECT agent, profile FROM assignments ORDER BY agent").map_err(db)?;
            let rows = query
                .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))
                .map_err(db)?;
            rows.collect::<Result<BTreeMap<_, _>, _>>().map_err(db)?
        };
        Ok(Self { routes, profiles, grants, assignments })
    }

    pub(crate) fn route_of(&self, key: &str) -> Option<&RouteRow> {
        self.routes.iter().find(|route| route.key == key)
    }

    pub(crate) fn profile(&self, key: &str) -> Option<&ProfileRow> {
        self.profiles.iter().find(|profile| profile.key == key)
    }

    pub(crate) fn default_profile(&self) -> Option<&ProfileRow> {
        self.profiles.iter().find(|profile| profile.is_default)
    }

    /// The profile that an agent gets: its own, or Default.
    pub(crate) fn profile_for_agent(&self, agent: &str) -> Option<&ProfileRow> {
        match self.assignments.get(agent) {
            Some(key) => self.profile(key).or_else(|| self.default_profile()),
            None => self.default_profile(),
        }
    }

    pub(crate) fn profiles_using_route(&self, route: &str) -> Vec<&ProfileRow> {
        self.profiles.iter().filter(|profile| profile.route.as_deref() == Some(route)).collect()
    }

    pub(crate) fn grants_of(&self, profile: &str) -> Vec<&GrantRow> {
        self.grants.iter().filter(|grant| grant.profile == profile).collect()
    }
}

/// The settings file of one space. It is opened when Access first reads it, so an older folder is untouched until then.
pub(crate) struct Settings {
    path: PathBuf,
    connection: Mutex<Option<Connection>>,
}

impl Settings {
    pub(crate) fn lazy(path: PathBuf, _clock: Clock) -> Self {
        Self { path, connection: Mutex::new(None) }
    }

    pub(crate) fn exists(&self) -> bool {
        self.path.is_file()
    }

    /// Does work on the file, making it when it is not there yet.
    pub(crate) fn with<T>(
        &self,
        work: impl FnOnce(&mut Connection) -> Result<T, Refused>,
    ) -> Result<T, Refused> {
        let mut guard = self.connection.lock().unwrap_or_else(PoisonError::into_inner);
        if guard.is_none() {
            let connection =
                open_db(&self.path, APPLICATION, &STEPS, "access settings").map_err(Refused::from)?;
            *guard = Some(connection);
        }
        let connection = guard.as_mut().unwrap_or_else(|| unreachable!("the connection is open"));
        work(connection)
    }

    /// The same, but gives nothing when the file does not exist yet. It never makes the file.
    pub(crate) fn with_optional<T>(
        &self,
        work: impl FnOnce(&mut Connection) -> Result<T, Refused>,
    ) -> Result<Option<T>, Refused> {
        if !self.exists() {
            return Ok(None);
        }
        self.with(work).map(Some)
    }

    /// The state of this space, or nothing when Access never touched it.
    pub(crate) fn state_optional(&self) -> Result<Option<State>, Refused> {
        self.with_optional(|connection| State::load(connection))
    }
}

/// Makes the settings file of a new workspace, with its Default profile.
pub(crate) fn create_file(path: &Path, clock: Clock) -> Result<(), Error> {
    let connection = open_db(path, APPLICATION, &STEPS, "access settings")?;
    drop(connection);
    let _ = clock;
    Ok(())
}

/// The settings path of a workspace folder.
pub(crate) fn path_in(workspace: &Path) -> PathBuf {
    workspace.join(SETTINGS_FILE)
}

/// Inserts a route. The caller checked its name and models.
pub(crate) fn insert_route(
    connection: &Connection,
    key: &str,
    name: &str,
    door: &str,
    models: &[StoredModel],
    by: &str,
    now: i64,
) -> Result<(), Refused> {
    connection
        .execute(
            "INSERT INTO routes (key, name, door, models_json, updated_at, updated_by) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![key, name, door, models_json(models), now, by],
        )
        .map_err(db)?;
    Ok(())
}

pub(crate) fn update_route(
    connection: &Connection,
    key: &str,
    name: &str,
    door: &str,
    models: &[StoredModel],
    by: &str,
    now: i64,
) -> Result<(), Refused> {
    connection
        .execute(
            "UPDATE routes SET name = ?2, door = ?3, models_json = ?4, updated_at = ?5, updated_by = ?6 WHERE key = ?1",
            params![key, name, door, models_json(models), now, by],
        )
        .map_err(db)?;
    Ok(())
}

pub(crate) fn delete_route(connection: &Connection, key: &str) -> Result<(), Refused> {
    connection.execute("DELETE FROM routes WHERE key = ?1", params![key]).map_err(db)?;
    Ok(())
}

/// Inserts a profile without grants or hosts yet.
pub(crate) fn insert_profile(
    connection: &Connection,
    key: &str,
    name: &str,
    about: &str,
    route: Option<&str>,
    by: &str,
    now: i64,
) -> Result<(), Refused> {
    connection
        .execute(
            "INSERT INTO profiles (key, name, about, route, is_default, hosts_json, updated_at, updated_by) \
             VALUES (?1, ?2, ?3, ?4, 0, '[]', ?5, ?6)",
            params![key, name, about, route, now, by],
        )
        .map_err(db)?;
    Ok(())
}

/// Replaces the fields of a profile and all of its grants, as one step.
#[allow(clippy::too_many_arguments, reason = "the fields of a profile are written together, as one change")]
pub(crate) fn update_profile(
    connection: &mut Connection,
    key: &str,
    name: &str,
    about: &str,
    route: Option<&str>,
    hosts: &[String],
    grants: &[(String, String)],
    by: &str,
    now: i64,
) -> Result<(), Refused> {
    let change = connection.transaction().map_err(db)?;
    change
        .execute(
            "UPDATE profiles SET name = ?2, about = ?3, route = ?4, hosts_json = ?5, updated_at = ?6, updated_by = ?7 \
             WHERE key = ?1",
            params![key, name, about, route, hosts_text(hosts), now, by],
        )
        .map_err(db)?;
    change.execute("DELETE FROM grants WHERE profile = ?1", params![key]).map_err(db)?;
    for (entry, how) in grants {
        change
            .execute("INSERT INTO grants (profile, entry, how) VALUES (?1, ?2, ?3)", params![key, entry, how])
            .map_err(db)?;
    }
    change.commit().map_err(db)?;
    Ok(())
}

pub(crate) fn delete_profile(connection: &mut Connection, key: &str) -> Result<(), Refused> {
    let change = connection.transaction().map_err(db)?;
    change.execute("DELETE FROM grants WHERE profile = ?1", params![key]).map_err(db)?;
    change.execute("DELETE FROM profiles WHERE key = ?1", params![key]).map_err(db)?;
    change.commit().map_err(db)?;
    Ok(())
}

pub(crate) fn assign(connection: &Connection, agent: &str, profile: &str) -> Result<(), Refused> {
    connection
        .execute(
            "INSERT INTO assignments (agent, profile) VALUES (?1, ?2) \
             ON CONFLICT(agent) DO UPDATE SET profile = excluded.profile",
            params![agent, profile],
        )
        .map_err(db)?;
    Ok(())
}

pub(crate) fn unassign(connection: &Connection, agent: &str) -> Result<(), Refused> {
    connection.execute("DELETE FROM assignments WHERE agent = ?1", params![agent]).map_err(db)?;
    Ok(())
}

/// Adds one answered call to today's row.
#[allow(
    clippy::too_many_arguments,
    reason = "a use row is counted by its day, route, profile, agent and counts"
)]
pub(crate) fn add_use(
    connection: &Connection,
    day: &str,
    route: &str,
    profile: &str,
    agent: &str,
    tokens_in: u64,
    tokens_out: u64,
    calls: u64,
) -> Result<(), Refused> {
    let to_i64 = |value: u64| i64::try_from(value).unwrap_or(i64::MAX);
    connection
        .execute(
            "INSERT INTO usage (day, route, profile, agent, tokens_in, tokens_out, calls) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7) \
             ON CONFLICT(day, route, profile, agent) DO UPDATE SET \
             tokens_in = tokens_in + excluded.tokens_in, tokens_out = tokens_out + excluded.tokens_out, \
             calls = calls + excluded.calls",
            params![day, route, profile, agent, to_i64(tokens_in), to_i64(tokens_out), to_i64(calls)],
        )
        .map_err(db)?;
    Ok(())
}

/// Today's rows of use in one space.
pub(crate) fn uses_of_day(connection: &Connection, day: &str) -> Result<Vec<UseRow>, Refused> {
    let mut query = connection
        .prepare(
            "SELECT route, profile, tokens_in, tokens_out, calls FROM usage WHERE day = ?1 ORDER BY route, profile",
        )
        .map_err(db)?;
    let rows = query
        .query_map(params![day], |row| {
            Ok(UseRow {
                route: row.get(0)?,
                profile: row.get(1)?,
                tokens_in: row.get::<_, i64>(2)?.max(0) as u64,
                tokens_out: row.get::<_, i64>(3)?.max(0) as u64,
                calls: row.get::<_, i64>(4)?.max(0) as u64,
            })
        })
        .map_err(db)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(db)
}

/// Whether a route name is taken by another route, for a clear refusal.
pub(crate) fn name_taken_routes(connection: &Connection, name: &str, except: Option<&str>) -> bool {
    let found: Option<String> = connection
        .query_row("SELECT key FROM routes WHERE name = ?1", params![name], |row| row.get(0))
        .optional()
        .ok()
        .flatten();
    found.is_some_and(|key| Some(key.as_str()) != except)
}

pub(crate) fn name_taken_profiles(connection: &Connection, name: &str, except: Option<&str>) -> bool {
    let found: Option<String> = connection
        .query_row("SELECT key FROM profiles WHERE name = ?1", params![name], |row| row.get(0))
        .optional()
        .ok()
        .flatten();
    found.is_some_and(|key| Some(key.as_str()) != except)
}

/// The profile names of a workspace, for the vault view: which profiles use which entries.
#[derive(Clone, Debug, Default)]
pub(crate) struct ProfileUse {
    pub name: String,
    pub route: Option<String>,
    pub grants: Vec<String>,
}

/// A route's provider keys and name, for the vault view.
#[derive(Clone, Debug, Default)]
pub(crate) struct RouteUse {
    pub key: String,
    pub name: String,
    pub providers: Vec<String>,
}

/// What one space uses of the vault.
#[derive(Clone, Debug, Default)]
pub(crate) struct SpaceUse {
    pub routes: Vec<RouteUse>,
    pub profiles: Vec<ProfileUse>,
}

/// Reads what a space uses, without making a settings file that is not there.
pub(crate) fn space_use(settings: &Settings) -> Result<Option<SpaceUse>, Refused> {
    settings.with_optional(|connection| {
        let state = State::load(connection)?;
        Ok(SpaceUse {
            routes: state
                .routes
                .iter()
                .map(|route| RouteUse {
                    key: route.key.clone(),
                    name: route.name.clone(),
                    providers: route.models.iter().map(|model| model.provider.clone()).collect(),
                })
                .collect(),
            profiles: state
                .profiles
                .iter()
                .map(|profile| ProfileUse {
                    name: profile.name.clone(),
                    route: profile.route.clone(),
                    grants: state
                        .grants_of(&profile.key)
                        .into_iter()
                        .map(|grant| grant.entry.clone())
                        .collect(),
                })
                .collect(),
        })
    })
}

fn models_json(models: &[StoredModel]) -> String {
    serde_json::to_string(models).unwrap_or_else(|_| "[]".to_owned())
}

fn hosts_text(hosts: &[String]) -> String {
    serde_json::to_string(hosts).unwrap_or_else(|_| "[]".to_owned())
}

fn db(error: rusqlite::Error) -> Refused {
    let message = db_failed("access settings", error).to_string();
    Refused::broken(&message)
}

/// The day in UTC, for the use table.
pub(crate) fn day_of(clock: &Clock) -> String {
    let now = clock().to_string();
    now.chars().take_while(|letter| *letter != 'T').collect()
}
