//! The settings of one space: routes, each agent's model and access, the default model and the use of models.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use factkeep_app::Error;
use factkeep_contract::Clock;
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::access::db::{SETTINGS_FILE, db_failed, open_db};
use crate::refused::Refused;

/// Marks the file as ours: "Fkst" in ASCII.
const APPLICATION: i64 = 0x466b_7374;

/// The first format kept profiles. The second turns them into each agent's own access, once, and removes them.
const STEPS: [&str; 2] = [
    "CREATE TABLE routes (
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
    VALUES ('default', 'Default', '', NULL, 1, '[]', 0, 'server')",
    "CREATE TABLE space_model (
    id INTEGER PRIMARY KEY CHECK (id = 1), route TEXT
) STRICT;
INSERT OR IGNORE INTO space_model (id, route) SELECT 1, route FROM profiles WHERE is_default = 1;
CREATE TABLE agent_access (
    agent TEXT PRIMARY KEY, route TEXT, uses_default INTEGER NOT NULL DEFAULT 0,
    hosts_json TEXT NOT NULL DEFAULT '[]', updated_at INTEGER NOT NULL DEFAULT 0, updated_by TEXT NOT NULL DEFAULT 'server'
) STRICT;
CREATE TABLE agent_grants (
    agent TEXT NOT NULL, entry TEXT NOT NULL, how TEXT NOT NULL, PRIMARY KEY (agent, entry)
) STRICT, WITHOUT ROWID;
INSERT OR IGNORE INTO agent_access (agent, route, uses_default, hosts_json, updated_at, updated_by)
    SELECT a.agent, p.route, 0, p.hosts_json, p.updated_at, p.updated_by
    FROM assignments a JOIN profiles p ON p.key = a.profile WHERE p.is_default = 0;
INSERT OR IGNORE INTO agent_grants (agent, entry, how)
    SELECT a.agent, g.entry, g.how FROM assignments a JOIN profiles p ON p.key = a.profile
    JOIN grants g ON g.profile = a.profile WHERE p.is_default = 0;
CREATE TABLE legacy_default (
    id INTEGER PRIMARY KEY CHECK (id = 1), route TEXT, hosts_json TEXT NOT NULL DEFAULT '[]',
    updated_at INTEGER NOT NULL DEFAULT 0, updated_by TEXT NOT NULL DEFAULT 'server'
) STRICT;
INSERT OR IGNORE INTO legacy_default (id, route, hosts_json, updated_at, updated_by)
    SELECT 1, route, hosts_json, updated_at, updated_by FROM profiles WHERE is_default = 1;
CREATE TABLE legacy_default_grants (
    entry TEXT PRIMARY KEY, how TEXT NOT NULL
) STRICT, WITHOUT ROWID;
INSERT OR IGNORE INTO legacy_default_grants (entry, how)
    SELECT entry, how FROM grants WHERE profile = (SELECT key FROM profiles WHERE is_default = 1);
CREATE TABLE migrated (id INTEGER PRIMARY KEY CHECK (id = 1), done INTEGER NOT NULL DEFAULT 0) STRICT;
INSERT OR IGNORE INTO migrated (id, done) VALUES (1, 0);
ALTER TABLE usage RENAME TO usage_old;
CREATE TABLE usage (
    day TEXT NOT NULL, route TEXT NOT NULL, agent TEXT NOT NULL,
    tokens_in INTEGER NOT NULL DEFAULT 0, tokens_out INTEGER NOT NULL DEFAULT 0, calls INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (day, route, agent)
) STRICT, WITHOUT ROWID;
INSERT OR IGNORE INTO usage (day, route, agent, tokens_in, tokens_out, calls)
    SELECT day, route, CASE WHEN agent <> '' THEN agent ELSE profile END, tokens_in, tokens_out, calls FROM usage_old;
DROP TABLE usage_old;",
];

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

/// One agent's access in the settings file. Absent means the agent uses the default model and has no grants or hosts.
#[derive(Clone, Debug)]
pub(crate) struct AgentAccessRow {
    pub agent: String,
    /// The route it picks, or nothing when it uses the default model or has no model.
    pub route: Option<String>,
    /// True when it uses the space's default model.
    pub uses_default: bool,
    pub hosts: Vec<String>,
}

/// One grant in the settings file.
#[derive(Clone, Debug)]
pub(crate) struct GrantRow {
    pub agent: String,
    pub entry: String,
    pub how: String,
}

/// Today's row of use.
#[derive(Clone, Debug, Default)]
pub(crate) struct UseRow {
    pub route: String,
    pub agent: String,
    pub tokens_in: u64,
    pub tokens_out: u64,
    pub calls: u64,
}

/// What one space has in its settings file, at one moment.
#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub routes: Vec<RouteRow>,
    pub agents: Vec<AgentAccessRow>,
    pub grants: Vec<GrantRow>,
    /// The route that is the space's default model, or None for the built-in DeepSeek model.
    pub default_route: Option<String>,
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
        let agents = {
            let mut query = connection
                .prepare("SELECT agent, route, uses_default, hosts_json FROM agent_access ORDER BY agent")
                .map_err(db)?;
            let rows = query
                .query_map([], |row| {
                    let hosts: String = row.get(3)?;
                    Ok(AgentAccessRow {
                        agent: row.get(0)?,
                        route: row.get(1)?,
                        uses_default: row.get::<_, i64>(2)? != 0,
                        hosts: serde_json::from_str(&hosts).unwrap_or_default(),
                    })
                })
                .map_err(db)?;
            rows.collect::<Result<Vec<_>, _>>().map_err(db)?
        };
        let grants = {
            let mut query = connection
                .prepare("SELECT agent, entry, how FROM agent_grants ORDER BY agent, entry")
                .map_err(db)?;
            let rows = query
                .query_map([], |row| {
                    Ok(GrantRow { agent: row.get(0)?, entry: row.get(1)?, how: row.get(2)? })
                })
                .map_err(db)?;
            rows.collect::<Result<Vec<_>, _>>().map_err(db)?
        };
        let default_route: Option<String> = connection
            .query_row("SELECT route FROM space_model WHERE id = 1", [], |row| row.get(0))
            .optional()
            .map_err(db)?
            .flatten();
        Ok(Self { routes, agents, grants, default_route })
    }

    pub(crate) fn route_of(&self, key: &str) -> Option<&RouteRow> {
        self.routes.iter().find(|route| route.key == key)
    }

    /// One agent's own row, when it has one.
    pub(crate) fn agent(&self, agent: &str) -> Option<&AgentAccessRow> {
        self.agents.iter().find(|one| one.agent == agent)
    }

    pub(crate) fn grants_of(&self, agent: &str) -> Vec<&GrantRow> {
        self.grants.iter().filter(|grant| grant.agent == agent).collect()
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

    /// Does work on the file, making it when it is not there yet, and turning an old space's profiles into each
    /// agent's own access once.
    pub(crate) fn with<T>(
        &self,
        work: impl FnOnce(&mut Connection) -> Result<T, Refused>,
    ) -> Result<T, Refused> {
        let mut guard = self.connection.lock().unwrap_or_else(PoisonError::into_inner);
        if guard.is_none() {
            let mut connection =
                open_db(&self.path, APPLICATION, &STEPS, "access settings").map_err(Refused::from)?;
            migrate(&mut connection, &self.path)?;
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

/// Makes the settings file of a new workspace, with no route and no agent access yet.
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

/// The agent keys that have a page under `agents/` in this space's facts, as an old space's members of Default.
fn agents_in_facts(settings_path: &Path) -> Result<BTreeSet<String>, Refused> {
    let mut found = BTreeSet::new();
    let Some(workspace) = settings_path.parent() else { return Ok(found) };
    let facts = workspace.join(crate::folder::FACTS);
    if !facts.is_file() {
        return Ok(found);
    }
    let failed = |why: String| {
        Refused::new(
            axum::http::StatusCode::SERVICE_UNAVAILABLE,
            "not_ready",
            format!(
                "the profiles of this space cannot be moved onto its agents yet: its facts could not be read ({why}). Try again once the folder can be read; nothing was changed"
            ),
        )
    };
    let connection = Connection::open_with_flags(
        &facts,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|error| failed(format!("{error}: {}", facts.display())))?;
    let keys = connection
        .prepare("SELECT DISTINCT key FROM versions")
        .and_then(|mut query| {
            let rows = query.query_map([], |row| row.get::<_, String>(0))?;
            rows.collect::<Result<Vec<_>, _>>()
        })
        .map_err(|error| failed(error.to_string()))?;
    for key in keys {
        if let Some(rest) = key.strip_prefix("agents/")
            && !rest.is_empty()
            && !rest.contains('/')
        {
            found.insert(key);
        }
    }
    Ok(found)
}

/// Turns the profiles of an older space into each agent's own access, once, and removes the profile tables.
///
/// An agent that was given a named profile already has its route, grants and hosts copied by the format step. Every
/// other agent was a member of Default and gets Default's grants and hosts and follows Default's model. Nothing is
/// widened and nothing is lost: a named profile with no route leaves its agent with no model.
fn migrate(connection: &mut Connection, settings_path: &Path) -> Result<(), Refused> {
    let done: Option<i64> = connection
        .query_row("SELECT done FROM migrated WHERE id = 1", [], |row| row.get(0))
        .optional()
        .map_err(db)?;
    if done != Some(0) {
        return Ok(());
    }
    let legacy: Option<(Option<String>, String, i64, String)> = connection
        .query_row(
            "SELECT route, hosts_json, updated_at, updated_by FROM legacy_default WHERE id = 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .optional()
        .map_err(db)?;
    let legacy_grants: Vec<(String, String)> = {
        let mut query =
            connection.prepare("SELECT entry, how FROM legacy_default_grants ORDER BY entry").map_err(db)?;
        let rows = query.query_map([], |row| Ok((row.get(0)?, row.get(1)?))).map_err(db)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(db)?
    };
    let mut agents = agents_in_facts(settings_path)?;
    {
        let mut query = connection.prepare("SELECT agent FROM assignments ORDER BY agent").map_err(db)?;
        let rows = query.query_map([], |row| row.get::<_, String>(0)).map_err(db)?;
        for agent in rows {
            agents.insert(agent.map_err(db)?);
        }
    }
    let already: BTreeSet<String> = {
        let mut query = connection.prepare("SELECT agent FROM agent_access").map_err(db)?;
        let rows = query.query_map([], |row| row.get::<_, String>(0)).map_err(db)?;
        rows.collect::<Result<BTreeSet<_>, _>>().map_err(db)?
    };
    let change = connection.transaction().map_err(db)?;
    for agent in agents.difference(&already) {
        if let Some((_, hosts, at, by)) = &legacy {
            change
                .execute(
                    "INSERT OR IGNORE INTO agent_access (agent, route, uses_default, hosts_json, updated_at, updated_by)                      VALUES (?1, NULL, 1, ?2, ?3, ?4)",
                    params![agent, hosts, at, by],
                )
                .map_err(db)?;
            for (entry, how) in &legacy_grants {
                change
                    .execute(
                        "INSERT OR IGNORE INTO agent_grants (agent, entry, how) VALUES (?1, ?2, ?3)",
                        params![agent, entry, how],
                    )
                    .map_err(db)?;
            }
        } else {
            change
                .execute(
                    "INSERT OR IGNORE INTO agent_access (agent, route, uses_default, hosts_json) VALUES (?1, NULL, 0, '[]')",
                    params![agent],
                )
                .map_err(db)?;
        }
    }
    for table in ["profiles", "grants", "assignments", "legacy_default", "legacy_default_grants"] {
        change.execute(&format!("DROP TABLE IF EXISTS {table}"), []).map_err(db)?;
    }
    change.execute("UPDATE migrated SET done = 1 WHERE id = 1", []).map_err(db)?;
    change.commit().map_err(db)?;
    Ok(())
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

/// Sets the space's default model: a route's key, or None for the built-in DeepSeek model.
pub(crate) fn set_default_route(connection: &Connection, route: Option<&str>) -> Result<(), Refused> {
    connection
        .execute(
            "INSERT INTO space_model (id, route) VALUES (1, ?1) ON CONFLICT(id) DO UPDATE SET route = excluded.route",
            params![route],
        )
        .map_err(db)?;
    Ok(())
}

/// The new state of one agent's access, written as one step.
pub(crate) struct AgentAccessSet<'a> {
    /// The agent, such as `researcher`.
    pub agent: &'a str,
    /// The route it picks, or nothing for the default model or no model.
    pub route: Option<&'a str>,
    /// Whether it uses the space's default model.
    pub uses_default: bool,
    /// The hosts it may reach.
    pub hosts: &'a [String],
    /// The grants that go into its environment or its tools.
    pub grants: &'a [(String, String)],
    /// Who changed it.
    pub by: &'a str,
    /// When, in milliseconds since the start of 1970.
    pub now: i64,
}

/// Replaces the fields and grants of one agent's access, as one step.
pub(crate) fn update_agent_access(connection: &mut Connection, set: &AgentAccessSet) -> Result<(), Refused> {
    let AgentAccessSet { agent, route, uses_default, hosts, grants, by, now } = *set;
    let change = connection.transaction().map_err(db)?;
    change
        .execute(
            "INSERT INTO agent_access (agent, route, uses_default, hosts_json, updated_at, updated_by)              VALUES (?1, ?2, ?3, ?4, ?5, ?6)              ON CONFLICT(agent) DO UPDATE SET route = excluded.route, uses_default = excluded.uses_default,              hosts_json = excluded.hosts_json, updated_at = excluded.updated_at, updated_by = excluded.updated_by",
            params![agent, route, i64::from(uses_default), hosts_text(hosts), now, by],
        )
        .map_err(db)?;
    change.execute("DELETE FROM agent_grants WHERE agent = ?1", params![agent]).map_err(db)?;
    for (entry, how) in grants {
        change
            .execute(
                "INSERT INTO agent_grants (agent, entry, how) VALUES (?1, ?2, ?3)",
                params![agent, entry, how],
            )
            .map_err(db)?;
    }
    change.commit().map_err(db)?;
    Ok(())
}

/// Adds one answered call to today's row of the route and agent.
pub(crate) fn add_use(
    connection: &Connection,
    day: &str,
    route: &str,
    agent: &str,
    tokens_in: u64,
    tokens_out: u64,
    calls: u64,
) -> Result<(), Refused> {
    let to_i64 = |value: u64| i64::try_from(value).unwrap_or(i64::MAX);
    connection
        .execute(
            "INSERT INTO usage (day, route, agent, tokens_in, tokens_out, calls) VALUES (?1, ?2, ?3, ?4, ?5, ?6)              ON CONFLICT(day, route, agent) DO UPDATE SET              tokens_in = tokens_in + excluded.tokens_in, tokens_out = tokens_out + excluded.tokens_out,              calls = calls + excluded.calls",
            params![day, route, agent, to_i64(tokens_in), to_i64(tokens_out), to_i64(calls)],
        )
        .map_err(db)?;
    Ok(())
}

/// Today's rows of use in one space.
pub(crate) fn uses_of_day(connection: &Connection, day: &str) -> Result<Vec<UseRow>, Refused> {
    let mut query = connection
        .prepare("SELECT route, agent, tokens_in, tokens_out, calls FROM usage WHERE day = ?1 ORDER BY route, agent")
        .map_err(db)?;
    let rows = query
        .query_map(params![day], |row| {
            Ok(UseRow {
                route: row.get(0)?,
                agent: row.get(1)?,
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

/// One agent's access, for the lists of users in the vault view.
#[derive(Clone, Debug, Default)]
pub(crate) struct AgentUse {
    pub agent: String,
    pub route: Option<String>,
    pub uses_default: bool,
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
    pub agents: Vec<AgentUse>,
    pub default_route: Option<String>,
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
            agents: state
                .agents
                .iter()
                .map(|one| AgentUse {
                    agent: one.agent.clone(),
                    route: one.route.clone(),
                    uses_default: one.uses_default,
                    grants: state
                        .grants_of(&one.agent)
                        .into_iter()
                        .map(|grant| grant.entry.clone())
                        .collect(),
                })
                .collect(),
            default_route: state.default_route.clone(),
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
