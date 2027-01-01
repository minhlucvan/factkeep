//! The vault file: entries of four kinds, sealed secrets and their metadata.

use axum::http::StatusCode;
use factkeep_contract::Clock;
use rusqlite::{Connection, OptionalExtension, params};
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use crate::access::db::{db_failed, open_db};
use crate::access::presets;
use crate::access::seal::{self, KeyError, MasterKey};
use crate::access::shapes::VaultAddAsk;
use crate::refused::Refused;

/// Marks the file as ours: "Fkvl" in ASCII.
const APPLICATION: i64 = 0x466b_766c;
const STEPS: [&str; 1] = ["CREATE TABLE entries (
    key TEXT PRIMARY KEY, kind TEXT NOT NULL, recipe TEXT, name TEXT NOT NULL, env TEXT,
    hosts TEXT NOT NULL DEFAULT '[]', value TEXT, sealed BLOB, protocol TEXT, base_url TEXT,
    created_at INTEGER NOT NULL, created_by TEXT NOT NULL, updated_at INTEGER NOT NULL, updated_by TEXT NOT NULL
) STRICT;
CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL) STRICT, WITHOUT ROWID"];

/// One entry of the vault, with its secret still sealed.
#[derive(Clone, Debug)]
pub(crate) struct Entry {
    pub(crate) key: String,
    pub(crate) kind: String,
    pub(crate) recipe: Option<String>,
    pub(crate) name: String,
    pub(crate) env: Option<String>,
    pub(crate) hosts: Vec<String>,
    pub(crate) value: Option<String>,
    pub(crate) sealed: Option<Vec<u8>>,
    pub(crate) protocol: Option<String>,
    pub(crate) base_url: Option<String>,
}

impl Entry {
    /// `saved` when the secret or the plain value is there.
    pub(crate) fn is_saved(&self) -> bool {
        if self.kind == "value" { self.value.is_some() } else { self.sealed.is_some() }
    }

    /// The protocol and address of a model provider, from the recipe or from its own fields.
    pub(crate) fn provider(&self) -> Option<(String, String)> {
        if self.kind != "model" {
            return None;
        }
        if let (Some(protocol), Some(base_url)) = (&self.protocol, &self.base_url) {
            return Some((protocol.clone(), base_url.clone()));
        }
        let recipe = presets::provider(self.recipe.as_deref()?)?;
        Some((recipe.protocol?.to_owned(), recipe.base_url?.to_owned()))
    }
}

struct Inner {
    connection: Connection,
    key: Option<MasterKey>,
}

/// The vault of a server folder.
pub(crate) struct Vault {
    path: PathBuf,
    clock: Clock,
    inner: Mutex<Option<Inner>>,
}

impl Vault {
    pub(crate) fn new(path: PathBuf, clock: Clock) -> Self {
        Self { path, clock, inner: Mutex::new(None) }
    }

    fn now(&self) -> i64 {
        (self.clock)().as_millis()
    }

    fn opened(&self) -> Result<std::sync::MutexGuard<'_, Option<Inner>>, Refused> {
        let mut guard = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        if guard.is_none() {
            let connection = open_db(&self.path, APPLICATION, &STEPS, "vault").map_err(Refused::from)?;
            *guard = Some(Inner { connection, key: None });
        }
        Ok(guard)
    }

    /// Does metadata work without needing the master key. Models and profiles read this way, so they keep
    /// working when the key is missing.
    pub(crate) fn conn<T>(
        &self,
        work: impl FnOnce(&mut Connection) -> Result<T, Refused>,
    ) -> Result<T, Refused> {
        let mut guard = self.opened()?;
        let inner = guard.as_mut().unwrap_or_else(|| unreachable!("the vault is open"));
        work(&mut inner.connection)
    }

    /// Does work that needs the master key, and refuses clearly when it is missing or not the right one.
    pub(crate) fn keyed<T>(
        &self,
        work: impl FnOnce(&mut Connection, &MasterKey) -> Result<T, Refused>,
    ) -> Result<T, Refused> {
        let mut guard = self.opened()?;
        let path = self.path.clone();
        let inner = guard.as_mut().unwrap_or_else(|| unreachable!("the vault is open"));
        if inner.key.is_none() {
            let key = MasterKey::load(&path).map_err(refused_key)?;
            let stored: Option<String> = inner
                .connection
                .query_row("SELECT value FROM meta WHERE key = 'key_id'", [], |row| row.get(0))
                .optional()
                .map_err(|error| db(error, "vault"))?;
            if let Some(stored) = stored {
                if stored != key.id() {
                    return Err(refused_key(seal::wrong_key()));
                }
            } else {
                let write = |key: &str, value: &str| {
                    inner.connection.execute(
                        "INSERT INTO meta (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                        params![key, value],
                    )
                };
                write("key_id", &key.id()).map_err(|error| db(error, "vault"))?;
            }
            let mode = key.source.word();
            inner
                .connection
                .execute(
                    "INSERT INTO meta (key, value) VALUES ('mode', ?1) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                    params![mode],
                )
                .map_err(|error| db(error, "vault"))?;
            inner.key = Some(key);
        }
        let Inner { connection, key } = inner;
        let key = key.as_ref().unwrap_or_else(|| unreachable!("the vault key is loaded"));
        work(connection, key)
    }

    /// The master key for profile tokens, or the clear refusal when it is missing.
    pub(crate) fn token_key(&self) -> Result<[u8; 32], Refused> {
        self.keyed(|_, key| Ok(key.token_key()))
    }

    /// Where the master key lives, which decides the pill of the page.
    pub(crate) fn where_word(&self) -> Result<&'static str, Refused> {
        self.keyed(|_, key| Ok(key.source.word()))
    }

    /// Every entry, in the order in which the vault shows them.
    pub(crate) fn entries(&self) -> Result<Vec<Entry>, Refused> {
        self.conn(|connection| entries_in(connection))
    }

    /// One entry by its key.
    pub(crate) fn entry(&self, key: &str) -> Result<Option<Entry>, Refused> {
        self.conn(|connection| entry_in(connection, key))
    }

    /// Adds an entry, or replaces the secret of a known recipe. It answers the key of the entry.
    pub(crate) fn add(&self, by: &str, ask: &VaultAddAsk) -> Result<String, Refused> {
        let now = self.now();
        self.keyed(|connection, key| add_in(connection, key, by, now, ask))
    }

    /// Replaces the secret or value of an entry. An empty secret takes it away, for the next start.
    pub(crate) fn replace(&self, by: &str, key: &str, value: &str) -> Result<(), Refused> {
        let now = self.now();
        self.keyed(|connection, master| {
            let entry = entry_in(connection, key)?.ok_or_else(|| not_found(key))?;
            let (value, sealed) = payload(&entry, master, Some(value))?;
            connection
                .execute(
                    "UPDATE entries SET value = ?2, sealed = ?3, updated_at = ?4, updated_by = ?5 WHERE key = ?1",
                    params![key, value, sealed, now, by],
                )
                .map_err(|error| db(error, "vault"))?;
            Ok(())
        })
    }

    /// Removes an entry. Whether it is used is checked before, by the caller.
    pub(crate) fn delete(&self, key: &str) -> Result<(), Refused> {
        self.keyed(|connection, _| {
            let changed = connection
                .execute("DELETE FROM entries WHERE key = ?1", params![key])
                .map_err(|error| db(error, "vault"))?;
            if changed == 0 { Err(not_found(key)) } else { Ok(()) }
        })
    }

    /// Opens the sealed secret of a provider or service, with a message that names a missing key.
    pub(crate) fn secret(&self, entry: &Entry) -> Result<String, Refused> {
        self.keyed(|connection, master| {
            let fresh = entry_in(connection, &entry.key)?.ok_or_else(|| not_found(&entry.key))?;
            open_secret(master, &fresh)
        })
    }
}

/// Opens one sealed secret with the master key, naming a missing one.
pub(crate) fn open_secret(master: &MasterKey, entry: &Entry) -> Result<String, Refused> {
    let Some(sealed) = &entry.sealed else {
        return Err(Refused::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "not_ready",
            format!(
                "the provider `{}` has no saved key: add its key in Settings → Access → Vault",
                entry.name
            ),
        ));
    };
    let plain = seal::open(master, &aad(entry), sealed).map_err(refused_key)?;
    String::from_utf8(plain).map_err(|_| {
        Refused::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "vault_key",
            "the vault holds a secret that is not text: restore a backup or enter the key again",
        )
    })
}

fn add_in(
    connection: &mut Connection,
    master: &MasterKey,
    by: &str,
    now: i64,
    ask: &VaultAddAsk,
) -> Result<String, Refused> {
    let kind = ask.kind.as_str();
    if !matches!(kind, "model" | "service" | "secret" | "value") {
        return Err(Refused::invalid(format!(
            "`{}` is no kind of entry: choose model, service, secret or value",
            ask.kind
        )));
    }
    struct Fields {
        fixed_key: Option<String>,
        name: String,
        env: Option<String>,
        hosts: Vec<String>,
        recipe: Option<String>,
        protocol: Option<String>,
        base_url: Option<String>,
    }
    let fields = if kind == "model" {
        let named = ask.recipe.as_deref().filter(|recipe| !recipe.is_empty());
        if let Some(recipe) = named.filter(|recipe| *recipe != "custom") {
            let found = presets::provider(recipe).ok_or_else(|| {
                Refused::invalid(format!(
                    "`{recipe}` is no known model provider: choose one of the recipes, or a custom address"
                ))
            })?;
            Fields {
                fixed_key: Some(found.key.to_owned()),
                name: found.name.to_owned(),
                env: None,
                hosts: Vec::new(),
                recipe: Some(found.key.to_owned()),
                protocol: found.protocol.map(str::to_owned),
                base_url: found.base_url.map(str::to_owned),
            }
        } else {
            let name = ask
                .name
                .clone()
                .filter(|name| !name.trim().is_empty())
                .ok_or_else(|| Refused::invalid("a custom provider needs a `name`"))?;
            if let Some(problem) = presets::name_problem(&name) {
                return Err(Refused::invalid(format!("the name of the provider is not right: {problem}")));
            }
            let protocol = ask.protocol.as_deref().unwrap_or_default();
            if !matches!(protocol, "anthropic" | "openai") {
                return Err(Refused::invalid(
                    "a custom provider needs `protocol`: write `anthropic` or `openai`",
                ));
            }
            let base_url = ask.base_url.as_deref().unwrap_or_default();
            if let Some(problem) = presets::base_url_problem(base_url) {
                return Err(Refused::invalid(format!("`base_url` is not right: {problem}")));
            }
            Fields {
                fixed_key: None,
                name,
                env: None,
                hosts: Vec::new(),
                recipe: Some("custom".to_owned()),
                protocol: Some(protocol.to_owned()),
                base_url: Some(presets::clean_base_url(base_url)),
            }
        }
    } else if kind == "service" {
        let recipe_key = ask.recipe.as_deref().unwrap_or_default();
        let found = presets::service(recipe_key).ok_or_else(|| {
            Refused::invalid(format!(
                "`{recipe_key}` is no known service: choose one of the services, or add a general secret"
            ))
        })?;
        Fields {
            fixed_key: Some(found.key.to_owned()),
            name: found.name.to_owned(),
            env: found.env.map(str::to_owned),
            hosts: found.hosts.iter().map(|host| (*host).to_owned()).collect(),
            recipe: Some(found.key.to_owned()),
            protocol: None,
            base_url: None,
        }
    } else {
        if ask.recipe.is_some() {
            return Err(Refused::invalid("a general secret or value has no recipe"));
        }
        let name = ask
            .name
            .clone()
            .filter(|name| !name.trim().is_empty())
            .ok_or_else(|| Refused::invalid("a general secret or value needs a `name`"))?;
        if let Some(problem) = presets::env_problem(&name) {
            return Err(Refused::invalid(problem));
        }
        let hosts = ask.hosts.clone().unwrap_or_default();
        if let Some(problem) = presets::hosts_problem(&hosts) {
            return Err(Refused::invalid(format!("`hosts` is not right: {problem}")));
        }
        Fields {
            fixed_key: None,
            name: name.clone(),
            env: Some(name),
            hosts,
            recipe: None,
            protocol: None,
            base_url: None,
        }
    };
    let Fields { fixed_key, name, env, hosts, recipe, protocol, base_url } = fields;

    let key = if let Some(fixed) = fixed_key {
        fixed
    } else {
        let base = presets::slug(&name, kind);
        crate::access::presets::free_key(&base, |one| {
            connection
                .query_row("SELECT 1 FROM entries WHERE key = ?1", params![one], |_| Ok(()))
                .optional()
                .ok()
                .flatten()
                .is_some()
        })
    };

    let existing = entry_in(connection, &key)?;
    let (value, sealed) = payload_for(kind, master, &key, ask.value.as_deref())?;
    match existing {
        Some(old) if old.kind != kind => Err(Refused::new(
            StatusCode::CONFLICT,
            "conflict",
            format!("`{key}` is already another kind of entry: choose another name"),
        )),
        Some(_) => {
            connection
                .execute(
                    "UPDATE entries SET name = ?2, env = ?3, hosts = ?4, value = ?5, sealed = ?6, recipe = ?7, \
                     protocol = ?8, base_url = ?9, updated_at = ?10, updated_by = ?11 WHERE key = ?1",
                    params![
                        key,
                        name,
                        env,
                        hosts_json(&hosts),
                        value,
                        sealed,
                        recipe,
                        protocol,
                        base_url,
                        now,
                        by
                    ],
                )
                .map_err(|error| db(error, "vault"))?;
            Ok(key)
        }
        None => {
            connection
                .execute(
                    "INSERT INTO entries (key, kind, recipe, name, env, hosts, value, sealed, protocol, base_url, \
                     created_at, created_by, updated_at, updated_by) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
                    params![
                        key,
                        kind,
                        recipe,
                        name,
                        env,
                        hosts_json(&hosts),
                        value,
                        sealed,
                        protocol,
                        base_url,
                        now,
                        by,
                        now,
                        by
                    ],
                )
                .map_err(|error| db(error, "vault"))?;
            Ok(key)
        }
    }
}

/// What is kept for a secret: a sealed byte string, or the plain value of a value entry.
fn payload(
    entry: &Entry,
    master: &MasterKey,
    value: Option<&str>,
) -> Result<(Option<String>, Option<Vec<u8>>), Refused> {
    payload_for(&entry.kind, master, &entry.key, value)
}

fn payload_for(
    kind: &str,
    master: &MasterKey,
    key: &str,
    value: Option<&str>,
) -> Result<(Option<String>, Option<Vec<u8>>), Refused> {
    match kind {
        "value" => Ok((value.map(str::to_owned), None)),
        _ => {
            let Some(text) = value.filter(|text| !text.is_empty()) else {
                return Ok((None, None));
            };
            let sealed = seal::seal(master, &aad_key(kind, key), text.as_bytes()).map_err(refused_key)?;
            Ok((None, Some(sealed)))
        }
    }
}

fn aad(entry: &Entry) -> String {
    aad_key(&entry.kind, &entry.key)
}

/// What binds a sealed secret to its kind and place, so a row cannot be moved to another one.
fn aad_key(kind: &str, key: &str) -> String {
    format!("factkeep vault 1|{kind}|{key}|global")
}

fn hosts_json(hosts: &[String]) -> String {
    serde_json::to_string(hosts).unwrap_or_else(|_| "[]".to_owned())
}

fn hosts_of(text: &str) -> Vec<String> {
    serde_json::from_str(text).unwrap_or_default()
}

pub(crate) fn entry_in(connection: &Connection, key: &str) -> Result<Option<Entry>, Refused> {
    connection
        .query_row(
            "SELECT key, kind, recipe, name, env, hosts, value, sealed, protocol, base_url FROM entries WHERE key = ?1",
            params![key],
            |row| {
                Ok(Entry {
                    key: row.get(0)?,
                    kind: row.get(1)?,
                    recipe: row.get(2)?,
                    name: row.get(3)?,
                    env: row.get(4)?,
                    hosts: hosts_of(&row.get::<_, String>(5)?),
                    value: row.get(6)?,
                    sealed: row.get(7)?,
                    protocol: row.get(8)?,
                    base_url: row.get(9)?,
                })
            },
        )
        .optional()
        .map_err(|error| db(error, "vault"))
}

pub(crate) fn entries_in(connection: &Connection) -> Result<Vec<Entry>, Refused> {
    let mut query = connection
        .prepare(
            "SELECT key, kind, recipe, name, env, hosts, value, sealed, protocol, base_url FROM entries \
             ORDER BY CASE kind WHEN 'model' THEN 0 WHEN 'service' THEN 1 WHEN 'secret' THEN 2 ELSE 3 END, rowid",
        )
        .map_err(|error| db(error, "vault"))?;
    let rows = query
        .query_map([], |row| {
            Ok(Entry {
                key: row.get(0)?,
                kind: row.get(1)?,
                recipe: row.get(2)?,
                name: row.get(3)?,
                env: row.get(4)?,
                hosts: hosts_of(&row.get::<_, String>(5)?),
                value: row.get(6)?,
                sealed: row.get(7)?,
                protocol: row.get(8)?,
                base_url: row.get(9)?,
            })
        })
        .map_err(|error| db(error, "vault"))?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|error| db(error, "vault"))
}

fn not_found(key: &str) -> Refused {
    Refused::not_found(format!("there is no vault entry `{key}`: look at the list again"))
}

fn refused_key(error: KeyError) -> Refused {
    Refused::new(StatusCode::SERVICE_UNAVAILABLE, "vault_key", error.0)
}

fn db(error: rusqlite::Error, what: &str) -> Refused {
    let message = db_failed(what, error).to_string();
    Refused::broken(&message)
}

/// The recipes and their names, for the vault view.
pub(crate) fn recipes() -> crate::access::shapes::RecipesView {
    presets::recipes()
}
