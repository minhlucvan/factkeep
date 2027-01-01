//! Vault, Models, Profiles and how a run or a launch resolves them.
//!
//! The vault is one sealed file in the server folder. Routes, profiles, grants and use are one settings file per
//! space. A profile token opens only its profile's route at the router, and a run never holds a provider key.

pub(crate) mod db;
mod presets;
mod seal;
mod settings;
mod shapes;
mod tokens;
mod vault;

use axum::http::{HeaderMap, StatusCode};
use factkeep_contract::Clock;
use factkeep_team::shapes::Role;
use std::collections::{BTreeMap, BTreeSet};

use crate::access::settings::State;
use crate::caller::Caller;
use crate::refused::Refused;
use crate::{Server, members};

pub(crate) use settings::{Settings, StoredModel};
pub(crate) use shapes::*;
pub(crate) use vault::Vault;

/// A model door: the two protocols that the router answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Door {
    Anthropic,
    OpenAi,
}

impl Door {
    /// Reads the word that names a door.
    pub(crate) fn parse(word: &str) -> Option<Self> {
        match word {
            "anthropic" => Some(Self::Anthropic),
            "openai" => Some(Self::OpenAi),
            _ => None,
        }
    }

    /// The word that names it, as a route, a token and an attempt write it.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::Anthropic => "anthropic",
            Self::OpenAi => "openai",
        }
    }

    /// The name that people read.
    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Anthropic => "Anthropic",
            Self::OpenAi => "OpenAI",
        }
    }
}

/// One provider that the router tries for a profile's route.
#[derive(Clone)]
pub(crate) struct Attempt {
    /// The key of the provider entry in the vault.
    pub(crate) provider: String,
    /// The model, already chosen by the route.
    pub(crate) model: String,
    /// Where the provider answers.
    pub(crate) base_url: String,
    /// The protocol, which is the same as the route's door.
    pub(crate) protocol: Door,
    /// The provider's key. It is added by the router and never returned to a caller.
    pub(crate) key: String,
}

impl std::fmt::Debug for Attempt {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.debug_struct("Attempt")
            .field("provider", &self.provider)
            .field("model", &self.model)
            .field("base_url", &self.base_url)
            .field("protocol", &self.protocol)
            .field("key", &"[hidden]")
            .finish()
    }
}

/// What the router needs for one model call: the profile, its route and the providers in order.
#[derive(Clone, Debug)]
pub(crate) struct RoutePlan {
    pub(crate) workspace: String,
    pub(crate) profile: String,
    pub(crate) route: String,
    pub(crate) agent: Option<String>,
    pub(crate) door: Door,
    pub(crate) attempts: Vec<Attempt>,
}

/// The origin of the server as whoever asked reached it.
pub(crate) fn origin(server: &Server, headers: &HeaderMap) -> String {
    let host = headers.get("host").and_then(|value| value.to_str().ok()).unwrap_or("127.0.0.1").trim();
    let host = if host.is_empty() { "127.0.0.1" } else { host };
    format!("{}://{host}", if server.secure() { "https" } else { "http" })
}

/// The address of a door at the router: what an Anthropic or an OpenAI client is pointed at.
fn router_base(origin: &str, door: Door) -> String {
    match door {
        Door::Anthropic => format!("{origin}/router/anthropic"),
        Door::OpenAi => format!("{origin}/router/openai/v1"),
    }
}

impl Server {
    /// Reads a profile token and resolves the current profile, route and provider keys for one door.
    pub(crate) fn route_plan(&self, token: &str, door: Door) -> Result<RoutePlan, Refused> {
        let token_key = self.vault().token_key()?;
        let now = self.clock()().as_millis() / 1000;
        let claims = tokens::verify(token, &token_key, now).map_err(|problem| {
            let why = match problem {
                tokens::TokenProblem::Bad => "the profile key is not good: start the agent again",
                tokens::TokenProblem::Ended => "the profile key has ended: start the agent again",
            };
            Refused::new(StatusCode::UNAUTHORIZED, "no_key", why)
        })?;
        let names = self.folder().workspaces().map_err(Refused::from)?;
        if !names.iter().any(|name| name == &claims.w) {
            return Err(Refused::not_found("the space of this profile key is gone: start the agent again"));
        }
        let settings = settings::Settings::lazy(
            settings::path_in(&self.folder().workspace(&claims.w)),
            self.clock().clone(),
        );
        let (_profile, route) = settings.with(|connection| {
            let state = State::load(connection)?;
            let profile = state.profile(&claims.p).cloned().ok_or_else(|| {
                Refused::not_found(format!("the profile {} was removed: start the agent again", claims.p))
            })?;
            let route_key = profile.route.clone().ok_or_else(|| {
                Refused::new(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "not_ready",
                    format!(
                        "the profile {} has no model route: choose one in Settings > Access > Profiles",
                        profile.name
                    ),
                )
            })?;
            let route = state.route_of(&route_key).cloned().ok_or_else(|| {
                Refused::not_found(format!(
                    "the route {route_key} of the profile {} was removed: start the agent again",
                    profile.name
                ))
            })?;
            Ok((profile, route))
        })?;
        let route_door = Door::parse(&route.door)
            .ok_or_else(|| Refused::broken(&format!("the route {} has no door", route.key)))?;
        if route_door != door {
            return Err(Refused::new(
                StatusCode::NOT_FOUND,
                "not_found",
                format!(
                    "this profile has no {} route: its route {} uses the {} door",
                    door.title(),
                    route.name,
                    route_door.title()
                ),
            ));
        }
        let vault = self.vault();
        let attempts = vault.keyed(|connection, master| {
            let entries = vault::entries_in(connection)?;
            let mut attempts = Vec::new();
            for model in &route.models {
                let entry = entries
                    .iter()
                    .find(|entry| entry.key == model.provider && entry.kind == "model")
                    .ok_or_else(|| {
                        Refused::new(
                            StatusCode::SERVICE_UNAVAILABLE,
                            "not_ready",
                            format!(
                                "the route {} names the provider {}, which is no longer in the vault: add it again",
                                route.name, model.provider
                            ),
                        )
                    })?;
                let (protocol, base_url) = entry.provider().ok_or_else(|| {
                    Refused::new(
                        StatusCode::SERVICE_UNAVAILABLE,
                        "not_ready",
                        format!("the provider {} has no address: add it again", entry.name),
                    )
                })?;
                let protocol = Door::parse(&protocol)
                    .ok_or_else(|| Refused::broken(&format!("the provider {} has no protocol", entry.key)))?;
                if protocol != door {
                    return Err(Refused::new(
                        StatusCode::SERVICE_UNAVAILABLE,
                        "not_ready",
                        format!(
                            "the provider {} speaks the {} door, which does not fit the route {}",
                            entry.name,
                            protocol.title(),
                            route.name
                        ),
                    ));
                }
                let key = vault::open_secret(master, entry)?;
                attempts.push(Attempt {
                    provider: entry.key.clone(),
                    model: model.model.clone(),
                    base_url,
                    protocol,
                    key,
                });
            }
            Ok(attempts)
        })?;
        Ok(RoutePlan {
            workspace: claims.w,
            profile: claims.p,
            route: route.key,
            agent: claims.a,
            door,
            attempts,
        })
    }

    /// Adds one answered call to today's use of the route, profile and agent. It never fails a call.
    pub(crate) fn note_usage(
        &self,
        plan: &RoutePlan,
        _attempt: &Attempt,
        tokens_in: u64,
        tokens_out: u64,
        calls: u64,
    ) {
        let folder = self.folder().workspace(&plan.workspace);
        if !folder.is_dir() {
            return;
        }
        let settings = settings::Settings::lazy(settings::path_in(&folder), self.clock().clone());
        let day = settings::day_of(self.clock());
        let saved = settings.with(|connection| {
            settings::add_use(
                connection,
                &day,
                &plan.route,
                &plan.profile,
                plan.agent.as_deref().unwrap_or(""),
                tokens_in,
                tokens_out,
                calls,
            )
        });
        if let Err(refused) = saved {
            eprintln!(
                "factkeep: the use of the route {} by the profile {} was not counted: {}",
                plan.route,
                plan.profile,
                refused.message()
            );
        }
    }
}

/// Whether this person may change the vault, models and profiles: a manager with their own key.
fn may_manage(caller: &Caller) -> bool {
    caller.key.is_own() && caller.who.role >= Role::Manage
}

/// Refuses an agent key on every read of Access. An agent learns only what its own run is given.
fn ensure_human(caller: &Caller) -> Result<(), Refused> {
    if caller.key.is_agent() {
        return Err(Refused::new(
            StatusCode::FORBIDDEN,
            "forbidden",
            "an agent does not read the vault, the models or the profiles: it learns only what its own run is given",
        ));
    }
    Ok(())
}

/// Refuses a change from whoever is not a manager with their own key. The table checks this too; it is here for
/// the calls that are made without it.
fn ensure_change(caller: &Caller) -> Result<(), Refused> {
    if !may_manage(caller) {
        return Err(Refused::new(
            StatusCode::FORBIDDEN,
            "forbidden",
            "only a person who may manage the space, with their own key, changes the vault, the models or the profiles",
        ));
    }
    Ok(())
}

/// What one workspace uses of the vault, for the lists of users in the vault view and before a removal.
fn all_use(server: &Server) -> Result<Vec<settings::SpaceUse>, Refused> {
    let names = server.folder().workspaces().map_err(Refused::from)?;
    let mut all = Vec::new();
    for name in names {
        let settings = settings::Settings::lazy(
            settings::path_in(&server.folder().workspace(&name)),
            server.clock().clone(),
        );
        if let Some(one) = settings::space_use(&settings)? {
            all.push(one);
        }
    }
    Ok(all)
}

/// Which profiles and routes use a vault entry. An entry of kind model is used by routes; the others by grants.
fn entry_users(uses: &[settings::SpaceUse], entry: &vault::Entry) -> (Vec<String>, Vec<String>) {
    let (mut profiles, mut routes) = (BTreeSet::new(), BTreeSet::new());
    for space in uses {
        if entry.kind == "model" {
            for route in &space.routes {
                if route.providers.iter().any(|provider| provider == &entry.key) {
                    routes.insert(route.name.clone());
                }
            }
            for profile in &space.profiles {
                let Some(route_key) = &profile.route else { continue };
                let Some(route) = space.routes.iter().find(|route| &route.key == route_key) else { continue };
                if route.providers.iter().any(|provider| provider == &entry.key) {
                    profiles.insert(profile.name.clone());
                }
            }
        } else {
            for profile in &space.profiles {
                if profile.grants.iter().any(|grant| grant == &entry.key) {
                    profiles.insert(profile.name.clone());
                }
            }
        }
    }
    (profiles.into_iter().collect(), routes.into_iter().collect())
}

fn entry_view(entry: &vault::Entry, users: &[settings::SpaceUse], may_manage: bool) -> VaultEntry {
    let (profiles, _) = entry_users(users, entry);
    let hosts =
        if entry.kind == "service" || !entry.hosts.is_empty() { Some(entry.hosts.clone()) } else { None };
    VaultEntry {
        key: entry.key.clone(),
        name: entry.name.clone(),
        kind: entry.kind.clone(),
        recipe: entry.recipe.clone(),
        env: entry.env.clone(),
        hosts,
        protocol: if entry.kind == "model" { entry.protocol.clone() } else { None },
        base_url: if entry.kind == "model" { entry.base_url.clone() } else { None },
        status: if entry.is_saved() { "saved" } else { "not_set" }.to_owned(),
        value: if may_manage && entry.kind == "value" { entry.value.clone() } else { None },
        profiles,
    }
}

/// GET /v1/vault.
pub(crate) fn vault_view(server: &Server, caller: &Caller) -> Result<VaultView, Refused> {
    ensure_human(caller)?;
    let may_manage = may_manage(caller);
    let place = server.vault().where_word()?.to_owned();
    let entries = server.vault().entries()?;
    let uses = all_use(server)?;
    let entries = entries.iter().map(|entry| entry_view(entry, &uses, may_manage)).collect();
    Ok(VaultView { place, may_manage, entries, recipes: vault::recipes() })
}

/// POST /v1/do/vault.add.
pub(crate) fn vault_add(server: &Server, caller: &Caller, ask: &VaultAddAsk) -> Result<KeyOnly, Refused> {
    ensure_change(caller)?;
    let key = server.vault().add(caller.who.name.as_str(), ask)?;
    Ok(KeyOnly { key })
}

/// POST /v1/do/vault.replace.
pub(crate) fn vault_replace(
    server: &Server,
    caller: &Caller,
    ask: &VaultReplaceAsk,
) -> Result<KeyOnly, Refused> {
    ensure_change(caller)?;
    server.vault().replace(caller.who.name.as_str(), &ask.key, &ask.value)?;
    Ok(KeyOnly { key: ask.key.clone() })
}

/// POST /v1/do/vault.remove. Refuses while a route or a grant uses it, and names the users.
pub(crate) fn vault_remove(
    server: &Server,
    caller: &Caller,
    ask: &VaultRemoveAsk,
) -> Result<KeyOnly, Refused> {
    ensure_change(caller)?;
    let entry = server.vault().entry(&ask.key)?.ok_or_else(|| {
        Refused::not_found(format!("there is no vault entry {}: look at the list again", ask.key))
    })?;
    let uses = all_use(server)?;
    let (profiles, routes) = entry_users(&uses, &entry);
    if !profiles.is_empty() || !routes.is_empty() {
        let mut users = Vec::new();
        users.extend(profiles.iter().map(|name| format!("the profile {}", name)));
        users.extend(routes.iter().map(|name| format!("the route {}", name)));
        let who = users.join(", ");
        return Err(Refused::new(
            StatusCode::CONFLICT,
            "conflict",
            format!("the entry {} is used by {who}: remove it there first", ask.key),
        ));
    }
    server.vault().delete(&ask.key)?;
    Ok(KeyOnly { key: ask.key.clone() })
}

fn route_view(route: &settings::RouteRow, state: &State, entries: &[vault::Entry]) -> RouteView {
    let models = route
        .models
        .iter()
        .map(|model| RouteModelView {
            provider: model.provider.clone(),
            provider_name: entries
                .iter()
                .find(|entry| entry.key == model.provider)
                .map_or_else(|| model.provider.clone(), |entry| entry.name.clone()),
            model: model.model.clone(),
        })
        .collect();
    RouteView {
        key: route.key.clone(),
        name: route.name.clone(),
        door: route.door.clone(),
        models,
        profiles: state
            .profiles_using_route(&route.key)
            .into_iter()
            .map(|profile| profile.name.clone())
            .collect(),
    }
}

fn provider_view(entry: &vault::Entry) -> ProviderView {
    let recipe = entry.recipe.clone().unwrap_or_else(|| "custom".to_owned());
    let suggested = presets::provider(&recipe)
        .map(|found| found.models.iter().map(|model| (*model).to_owned()).collect::<Vec<_>>());
    let (protocol, base_url) = match entry.provider() {
        Some((protocol, base_url)) => (Some(protocol), Some(base_url)),
        None => (entry.protocol.clone(), entry.base_url.clone()),
    };
    ProviderView {
        key: entry.key.clone(),
        name: entry.name.clone(),
        recipe,
        status: if entry.is_saved() { "saved" } else { "not_set" }.to_owned(),
        models: suggested.unwrap_or_default(),
        protocol,
        base_url,
    }
}

fn usage_view(uses: &[settings::UseRow], state: &State) -> UsageView {
    let mut by_route: BTreeMap<String, (u64, u64)> = BTreeMap::new();
    let mut by_profile: BTreeMap<String, (u64, u64)> = BTreeMap::new();
    let (mut tokens, mut calls) = (0_u64, 0_u64);
    for one in uses {
        let count = one.tokens_in.saturating_add(one.tokens_out);
        tokens = tokens.saturating_add(count);
        calls = calls.saturating_add(one.calls);
        for (map, key) in [(&mut by_route, &one.route), (&mut by_profile, &one.profile)] {
            let entry = map.entry(key.clone()).or_default();
            entry.0 = entry.0.saturating_add(count);
            entry.1 = entry.1.saturating_add(one.calls);
        }
    }
    let rows = |map: BTreeMap<String, (u64, u64)>, name_of: &dyn Fn(&str) -> String| {
        let mut rows: Vec<UsageRow> = map
            .into_iter()
            .map(|(key, (tokens, calls))| UsageRow { name: name_of(&key), tokens, calls })
            .collect();
        rows.sort_by(|left, right| right.tokens.cmp(&left.tokens).then_with(|| left.name.cmp(&right.name)));
        rows
    };
    let route_name =
        |key: &str| state.route_of(key).map_or_else(|| key.to_owned(), |route| route.name.clone());
    let profile_name =
        |key: &str| state.profile(key).map_or_else(|| key.to_owned(), |profile| profile.name.clone());
    UsageView {
        tokens,
        calls,
        by_route: rows(by_route, &route_name),
        by_profile: rows(by_profile, &profile_name),
    }
}

/// GET /v1/models.
pub(crate) fn models_view(server: &Server, caller: &Caller) -> Result<ModelsView, Refused> {
    ensure_human(caller)?;
    let may_manage = may_manage(caller);
    let entries = server.vault().entries()?;
    let workspace = server.workspace(&caller.key.workspace)?;
    let day = settings::day_of(server.clock());
    let (routes, usage) = workspace.settings.with(|connection| {
        let state = State::load(connection)?;
        let uses = settings::uses_of_day(connection, &day)?;
        let routes = state.routes.iter().map(|route| route_view(route, &state, &entries)).collect();
        Ok((routes, usage_view(&uses, &state)))
    })?;
    let providers = entries.iter().filter(|entry| entry.kind == "model").map(provider_view).collect();
    Ok(ModelsView {
        router: if server.secure() { "server" } else { "local" }.to_owned(),
        may_manage,
        routes,
        providers,
        usage,
    })
}

fn profile_key_ready(profile: &settings::ProfileRow, state: &State, entries: &[vault::Entry]) -> bool {
    let Some(route) = profile.route.as_deref().and_then(|key| state.route_of(key)) else { return false };
    let Some(door) = Door::parse(&route.door) else { return false };
    !route.models.is_empty()
        && route.models.iter().all(|model| {
            entries.iter().find(|entry| entry.key == model.provider && entry.kind == "model").is_some_and(
                |entry| {
                    entry.is_saved()
                        && entry.provider().is_some_and(|(protocol, _)| Door::parse(&protocol) == Some(door))
                },
            )
        })
}

fn profile_view(profile: &settings::ProfileRow, state: &State, entries: &[vault::Entry]) -> ProfileView {
    let mut grants = Vec::new();
    let mut hosts = profile.hosts.clone();
    let mut seen_hosts: BTreeSet<String> = hosts.iter().cloned().collect();
    for grant in state.grants_of(&profile.key) {
        let Some(entry) = entries.iter().find(|entry| entry.key == grant.entry) else { continue };
        grants.push(GrantView {
            entry: entry.key.clone(),
            name: entry.name.clone(),
            kind: entry.kind.clone(),
            env: entry.env.clone().unwrap_or_default(),
            how: grant.how.clone(),
            hosts: entry.hosts.clone(),
        });
        for host in &entry.hosts {
            if seen_hosts.insert(host.clone()) {
                hosts.push(host.clone());
            }
        }
    }
    let agents = state
        .assignments
        .iter()
        .filter(|(_, profile_key)| *profile_key == &profile.key)
        .map(|(agent, _)| agent.clone())
        .collect();
    let route = profile
        .route
        .as_deref()
        .and_then(|key| state.route_of(key))
        .map(|route| route_view(route, state, entries));
    ProfileView {
        key: profile.key.clone(),
        name: profile.name.clone(),
        about: profile.about.clone(),
        route,
        grants,
        hosts,
        agents,
        is_default: profile.is_default,
        key_ready: profile_key_ready(profile, state, entries),
    }
}

/// GET /v1/profiles.
pub(crate) fn profiles_view(server: &Server, caller: &Caller) -> Result<ProfilesView, Refused> {
    ensure_human(caller)?;
    let may_manage = may_manage(caller);
    let entries = server.vault().entries()?;
    let workspace = server.workspace(&caller.key.workspace)?;
    let profiles = workspace.settings.with(|connection| {
        let state = State::load(connection)?;
        Ok(state.profiles.iter().map(|profile| profile_view(profile, &state, &entries)).collect())
    })?;
    Ok(ProfilesView { may_manage, profiles })
}

/// The profiles of each agent, for the agent list and its setup. A file that was never made shows Default only.
pub(crate) struct AgentProfiles {
    explicit: BTreeMap<String, (String, String)>,
    default: (String, String),
}

impl AgentProfiles {
    pub(crate) fn of(&self, agent: &str) -> (String, String) {
        self.explicit.get(agent).cloned().unwrap_or_else(|| self.default.clone())
    }
}

/// The profile of each agent in a space, from its settings file when it has one.
pub(crate) fn profiles_of(settings: &Settings) -> AgentProfiles {
    let fallback = ("default".to_owned(), "Default".to_owned());
    let state = match settings.state_optional() {
        Ok(Some(state)) => Some(state),
        Ok(None) => None,
        Err(refused) => {
            eprintln!("factkeep: the access settings of a space cannot be read: {}", refused.message());
            None
        }
    };
    let Some(state) = state else {
        return AgentProfiles { explicit: BTreeMap::new(), default: fallback };
    };
    let names: BTreeMap<&str, &str> =
        state.profiles.iter().map(|profile| (profile.key.as_str(), profile.name.as_str())).collect();
    let default = state
        .default_profile()
        .map(|profile| (profile.key.clone(), profile.name.clone()))
        .unwrap_or(fallback);
    let explicit = state
        .assignments
        .iter()
        .filter_map(|(agent, profile)| {
            names.get(profile.as_str()).map(|name| (agent.clone(), (profile.clone(), (*name).to_owned())))
        })
        .collect();
    AgentProfiles { explicit, default }
}

fn name_problem(what: &str, name: &str) -> Result<(), Refused> {
    presets::name_problem(name)
        .map_or(Ok(()), |problem| Err(Refused::invalid(format!("the {what} name is not right: {problem}"))))
}

fn about_problem(about: &str) -> Result<(), Refused> {
    if about.chars().count() <= 500 && !about.chars().any(char::is_control) && about.trim() == about {
        Ok(())
    } else {
        Err(Refused::invalid("the description is at most 500 letters on one line, with no space around it"))
    }
}

/// Checks a route's models against the vault and its door, and gives what the settings file keeps.
fn models_for_route(
    ask: &[RouteModelAsk],
    door: Door,
    entries: &[vault::Entry],
) -> Result<Vec<StoredModel>, Refused> {
    if ask.is_empty() || ask.len() > 8 {
        return Err(Refused::invalid("a route has 1 to 8 models"));
    }
    let mut out = Vec::new();
    for one in ask {
        if let Some(problem) = presets::model_problem(&one.model) {
            return Err(Refused::invalid(format!("the model of {} is not right: {problem}", one.provider)));
        }
        if one.model.trim() != one.model {
            return Err(Refused::invalid(format!("the model {} has a space around it", one.model)));
        }
        let entry = entries
            .iter()
            .find(|entry| entry.key == one.provider && entry.kind == "model")
            .ok_or_else(|| {
                Refused::invalid(format!(
                    "there is no model provider {} in the vault: add it first",
                    one.provider
                ))
            })?;
        let (protocol, _) = entry.provider().ok_or_else(|| {
            Refused::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "not_ready",
                format!("the provider {} has no address: add it again", entry.name),
            )
        })?;
        let speaks = Door::parse(&protocol)
            .ok_or_else(|| Refused::broken(&format!("the provider {} has no protocol", entry.key)))?;
        if speaks != door {
            return Err(Refused::invalid(format!(
                "{} speaks the {} protocol, which does not fit the {} door",
                entry.name,
                speaks.title(),
                door.title()
            )));
        }
        out.push(StoredModel { provider: entry.key.clone(), model: one.model.clone() });
    }
    Ok(out)
}

/// Refuses a host that is where a provider of the route lives: the router adds that host and the agent must not reach it.
fn provider_host_problem(
    hosts: &[String],
    route: &settings::RouteRow,
    entries: &[vault::Entry],
) -> Result<(), Refused> {
    for host in hosts {
        for model in &route.models {
            let Some(entry) =
                entries.iter().find(|entry| entry.key == model.provider && entry.kind == "model")
            else {
                continue;
            };
            let Some((_, base_url)) = entry.provider() else { continue };
            if presets::url_host(&base_url).as_deref() == Some(host.as_str()) {
                return Err(Refused::invalid(format!(
                    "{} is where the provider {} of the route {} lives: the router adds that host, and an agent must not reach it directly",
                    host, entry.name, route.name
                )));
            }
        }
    }
    Ok(())
}

fn route_key_taken(connection: &rusqlite::Connection, key: &str) -> bool {
    connection.query_row("SELECT 1 FROM routes WHERE key = ?1", rusqlite::params![key], |_| Ok(())).is_ok()
}

fn profile_key_taken(connection: &rusqlite::Connection, key: &str) -> bool {
    connection.query_row("SELECT 1 FROM profiles WHERE key = ?1", rusqlite::params![key], |_| Ok(())).is_ok()
}

/// POST /v1/do/route.add.
pub(crate) fn route_add(server: &Server, caller: &Caller, ask: &RouteAddAsk) -> Result<KeyOnly, Refused> {
    ensure_change(caller)?;
    let door = Door::parse(&ask.door).ok_or_else(|| Refused::invalid("the door is anthropic or openai"))?;
    name_problem("route", &ask.name)?;
    let entries = server.vault().entries()?;
    let models = models_for_route(&ask.models, door, &entries)?;
    let workspace = server.workspace(&caller.key.workspace)?;
    let by = caller.who.name.as_str();
    let now = server.clock()().as_millis();
    let key = workspace.settings.with(|connection| {
        if settings::name_taken_routes(connection, &ask.name, None) {
            return Err(Refused::new(
                StatusCode::CONFLICT,
                "name_taken",
                format!("there is a route named {} already: choose another name", ask.name),
            ));
        }
        let base = presets::slug(&ask.name, "route");
        let key = presets::free_key(&base, |one| route_key_taken(connection, one));
        settings::insert_route(connection, &key, &ask.name, door.word(), &models, by, now)?;
        Ok(key)
    })?;
    Ok(KeyOnly { key })
}

/// POST /v1/do/route.change. A new provider that its profiles do not know yet needs allow.
pub(crate) fn route_change(
    server: &Server,
    caller: &Caller,
    ask: &RouteChangeAsk,
) -> Result<KeyOnly, Refused> {
    ensure_change(caller)?;
    let door = Door::parse(&ask.door).ok_or_else(|| Refused::invalid("the door is anthropic or openai"))?;
    name_problem("route", &ask.name)?;
    let entries = server.vault().entries()?;
    let models = models_for_route(&ask.models, door, &entries)?;
    let workspace = server.workspace(&caller.key.workspace)?;
    let by = caller.who.name.as_str();
    let now = server.clock()().as_millis();
    workspace.settings.with(|connection| {
        let state = State::load(connection)?;
        let old = state.route_of(&ask.key).cloned().ok_or_else(|| {
            Refused::not_found(format!("there is no route {}: look at the list again", ask.key))
        })?;
        if settings::name_taken_routes(connection, &ask.name, Some(&ask.key)) {
            return Err(Refused::new(
                StatusCode::CONFLICT,
                "name_taken",
                format!("there is a route named {} already: choose another name", ask.name),
            ));
        }
        let used = state.profiles_using_route(&ask.key);
        if !used.is_empty() {
            let old_providers: BTreeSet<String> =
                old.models.iter().map(|model| model.provider.clone()).collect();
            let added: Vec<&StoredModel> = {
                let mut seen = BTreeSet::new();
                models
                    .iter()
                    .filter(|model| !old_providers.contains(&model.provider) && seen.insert(model.provider.clone()))
                    .collect()
            };
            if !added.is_empty() && !ask.allow {
                let names = added
                    .iter()
                    .map(|model| {
                        entries
                            .iter()
                            .find(|entry| entry.key == model.provider)
                            .map_or_else(|| model.provider.clone(), |entry| entry.name.clone())
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                let profiles = used.iter().map(|profile| profile.name.clone()).collect::<Vec<_>>().join(", ");
                return Err(Refused::new(
                    StatusCode::CONFLICT,
                    "needs_yes",
                    format!(
                        "this change adds the provider {names} to the route {}, which the profile {profiles} uses: say yes to the new destination before words may go there",
                        old.name
                    ),
                ));
            }
            for profile in &used {
                let mut hosts = profile.hosts.clone();
                for grant in state.grants_of(&profile.key) {
                    if let Some(entry) = entries.iter().find(|entry| entry.key == grant.entry) {
                        for host in &entry.hosts {
                            if !hosts.contains(host) {
                                hosts.push(host.clone());
                            }
                        }
                    }
                }
                let fresh = settings::RouteRow {
                    key: old.key.clone(),
                    name: ask.name.clone(),
                    door: door.word().to_owned(),
                    models: models.clone(),
                };
                provider_host_problem(&hosts, &fresh, &entries)?;
            }
        }
        settings::update_route(connection, &ask.key, &ask.name, door.word(), &models, by, now)?;
        Ok(())
    })?;
    Ok(KeyOnly { key: ask.key.clone() })
}

/// POST /v1/do/route.remove. Refuses while a profile uses it.
pub(crate) fn route_remove(
    server: &Server,
    caller: &Caller,
    ask: &RouteRemoveAsk,
) -> Result<KeyOnly, Refused> {
    ensure_change(caller)?;
    let workspace = server.workspace(&caller.key.workspace)?;
    workspace.settings.with(|connection| {
        let state = State::load(connection)?;
        state.route_of(&ask.key).ok_or_else(|| {
            Refused::not_found(format!("there is no route {}: look at the list again", ask.key))
        })?;
        let used = state.profiles_using_route(&ask.key);
        if !used.is_empty() {
            let names = used
                .iter()
                .map(|profile| format!("the profile {}", profile.name))
                .collect::<Vec<_>>()
                .join(", ");
            return Err(Refused::new(
                StatusCode::CONFLICT,
                "conflict",
                format!("the route {} is used by {names}: give those profiles another route first", ask.key),
            ));
        }
        settings::delete_route(connection, &ask.key)
    })?;
    Ok(KeyOnly { key: ask.key.clone() })
}

/// POST /v1/do/profile.add.
pub(crate) fn profile_add(server: &Server, caller: &Caller, ask: &ProfileAddAsk) -> Result<KeyOnly, Refused> {
    ensure_change(caller)?;
    name_problem("profile", &ask.name)?;
    let about = ask.about.clone().unwrap_or_default();
    about_problem(&about)?;
    let workspace = server.workspace(&caller.key.workspace)?;
    let by = caller.who.name.as_str();
    let now = server.clock()().as_millis();
    let key = workspace.settings.with(|connection| {
        let state = State::load(connection)?;
        if let Some(route) = ask.route.as_deref()
            && state.route_of(route).is_none()
        {
            return Err(Refused::not_found(format!(
                "there is no route {route}: choose one of the routes, or none"
            )));
        }
        if settings::name_taken_profiles(connection, &ask.name, None) {
            return Err(Refused::new(
                StatusCode::CONFLICT,
                "name_taken",
                format!("there is a profile named {} already: choose another name", ask.name),
            ));
        }
        let base = presets::slug(&ask.name, "profile");
        let key = presets::free_key(&base, |one| profile_key_taken(connection, one));
        settings::insert_profile(connection, &key, &ask.name, &about, ask.route.as_deref(), by, now)?;
        Ok(key)
    })?;
    Ok(KeyOnly { key })
}

/// The grants of a profile change, checked against the vault and the route.
fn grants_for_profile(
    ask: &[GrantAsk],
    hosts: &[String],
    route: Option<&settings::RouteRow>,
    entries: &[vault::Entry],
) -> Result<Vec<(String, String)>, Refused> {
    if let Some(problem) = presets::hosts_problem(hosts) {
        return Err(Refused::invalid(format!("hosts is not right: {problem}")));
    }
    let (mut seen_entries, mut seen_env) = (BTreeSet::new(), BTreeSet::new());
    let mut out = Vec::new();
    let mut effective = hosts.to_vec();
    for grant in ask {
        let entry = entries.iter().find(|entry| entry.key == grant.entry).ok_or_else(|| {
            Refused::invalid(format!("there is no vault entry {}: add it first", grant.entry))
        })?;
        if entry.kind == "model" {
            return Err(Refused::invalid(format!(
                "{} is a model provider: choose it in the profile's route, not as a grant",
                entry.name
            )));
        }
        if !matches!(grant.how.as_str(), "environment" | "tools") {
            return Err(Refused::invalid(format!(
                "{} cannot be given as {}: choose environment or tools",
                entry.name, grant.how
            )));
        }
        let env = entry
            .env
            .clone()
            .ok_or_else(|| Refused::invalid(format!("the entry {} has no environment name", entry.key)))?;
        if env.is_empty() {
            return Err(Refused::invalid(format!("the entry {} has no environment name", entry.key)));
        }
        if let Some(problem) = presets::grant_env_problem(&env) {
            return Err(Refused::invalid(problem));
        }
        if !seen_entries.insert(entry.key.clone()) {
            return Err(Refused::invalid(format!("the entry {} is granted twice", entry.name)));
        }
        if !seen_env.insert(env.clone()) {
            return Err(Refused::invalid(format!("two grants would be given as {env}: remove one of them")));
        }
        for host in &entry.hosts {
            if !effective.contains(host) {
                effective.push(host.clone());
            }
        }
        out.push((entry.key.clone(), grant.how.clone()));
    }
    if let Some(problem) = presets::hosts_problem(&effective) {
        return Err(Refused::invalid(format!("the profile reaches too many or wrong hosts: {problem}")));
    }
    if let Some(route) = route {
        provider_host_problem(&effective, route, entries)?;
    }
    Ok(out)
}

/// POST /v1/do/profile.change: the full new state of the profile's fields and grants.
pub(crate) fn profile_change(
    server: &Server,
    caller: &Caller,
    ask: &ProfileChangeAsk,
) -> Result<KeyOnly, Refused> {
    ensure_change(caller)?;
    name_problem("profile", &ask.name)?;
    about_problem(&ask.about)?;
    let entries = server.vault().entries()?;
    let workspace = server.workspace(&caller.key.workspace)?;
    let by = caller.who.name.as_str();
    let now = server.clock()().as_millis();
    workspace.settings.with(|connection| {
        let state = State::load(connection)?;
        state.profile(&ask.key).ok_or_else(|| {
            Refused::not_found(format!("there is no profile {}: look at the list again", ask.key))
        })?;
        if settings::name_taken_profiles(connection, &ask.name, Some(&ask.key)) {
            return Err(Refused::new(
                StatusCode::CONFLICT,
                "name_taken",
                format!("there is a profile named {} already: choose another name", ask.name),
            ));
        }
        let route = match ask.route.as_deref() {
            Some(key) => Some(state.route_of(key).cloned().ok_or_else(|| {
                Refused::not_found(format!("there is no route {key}: choose one of the routes, or none"))
            })?),
            None => None,
        };
        let grants = grants_for_profile(&ask.grants, &ask.hosts, route.as_ref(), &entries)?;
        settings::update_profile(
            connection,
            &ask.key,
            &ask.name,
            &ask.about,
            ask.route.as_deref(),
            &ask.hosts,
            &grants,
            by,
            now,
        )?;
        Ok(())
    })?;
    Ok(KeyOnly { key: ask.key.clone() })
}

/// POST /v1/do/profile.remove. Default and a profile that agents use are refused.
pub(crate) fn profile_remove(
    server: &Server,
    caller: &Caller,
    ask: &ProfileRemoveAsk,
) -> Result<KeyOnly, Refused> {
    ensure_change(caller)?;
    let workspace = server.workspace(&caller.key.workspace)?;
    workspace.settings.with(|connection| {
        let state = State::load(connection)?;
        let profile = state.profile(&ask.key).ok_or_else(|| {
            Refused::not_found(format!("there is no profile {}: look at the list again", ask.key))
        })?;
        if profile.is_default {
            return Err(Refused::new(
                StatusCode::CONFLICT,
                "conflict",
                "the Default profile cannot be removed: every agent falls back to it",
            ));
        }
        let used: Vec<String> = state
            .assignments
            .iter()
            .filter(|(_, key)| *key == &ask.key)
            .map(|(agent, _)| agent.clone())
            .collect();
        if !used.is_empty() {
            let names = used.iter().map(String::as_str).collect::<Vec<_>>().join(", ");
            return Err(Refused::new(
                StatusCode::CONFLICT,
                "conflict",
                format!(
                    "the profile {} is used by the agent {names}: give it another profile first",
                    profile.name
                ),
            ));
        }
        settings::delete_profile(connection, &ask.key)
    })?;
    Ok(KeyOnly { key: ask.key.clone() })
}

/// POST /v1/do/agent.profile.set. "default" clears an explicit assignment.
pub(crate) fn set_agent_profile(
    server: &Server,
    caller: &Caller,
    ask: &AgentProfileAsk,
) -> Result<AgentProfileSet, Refused> {
    ensure_change(caller)?;
    if !ask.agent.as_str().starts_with("agents/") {
        return Err(Refused::invalid(format!("{} is no agent: name one such as agents/builder", ask.agent)));
    }
    let known = members::agents_of(server, caller)?;
    if !known.agents.iter().any(|line| line.agent == ask.agent) {
        return Err(Refused::not_found(format!(
            "there is no agent {} here: look at the list again",
            ask.agent
        )));
    }
    let workspace = server.workspace(&caller.key.workspace)?;
    let agent = ask.agent.as_str().to_owned();
    workspace.settings.with(|connection| {
        let state = State::load(connection)?;
        if ask.profile == "default" {
            settings::unassign(connection, &agent)?;
        } else {
            state.profile(&ask.profile).ok_or_else(|| {
                Refused::not_found(format!("there is no profile {}: look at the list again", ask.profile))
            })?;
            settings::assign(connection, &agent, &ask.profile)?;
        }
        Ok(())
    })?;
    let after = workspace.settings.with(|connection| {
        let state = State::load(connection)?;
        Ok(state
            .profile_for_agent(&agent)
            .map(|profile| (profile.key.clone(), profile.name.clone()))
            .unwrap_or_else(|| ("default".to_owned(), "Default".to_owned())))
    })?;
    Ok(AgentProfileSet { agent, profile: after.0, profile_name: after.1 })
}

/// Starts an agent's run from its profile, with a profile token and never a provider key.
pub(crate) fn resolve_runner(
    server: &Server,
    caller: &Caller,
    ask: &RunnerAsk,
    origin: &str,
) -> Result<ResolvedRun, Refused> {
    if caller.in_browser || caller.key.is_agent() {
        return Err(Refused::new(
            StatusCode::FORBIDDEN,
            "forbidden",
            "a runner works with a person's login or a computer's login, not from a web page and not with an agent's key",
        ));
    }
    if !ask.agent.as_str().starts_with("agents/") {
        return Err(Refused::invalid(format!("{} is no agent: name one such as agents/builder", ask.agent)));
    }
    let state = current_state_or_none(server, caller)?.unwrap_or_default();
    let profile = state.profile_for_agent(ask.agent.as_str()).cloned().ok_or_else(|| {
        Refused::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "not_ready",
            format!("there is no profile for {}: choose one in Settings > Access > Profiles", ask.agent),
        )
    })?;
    let entries = server.vault().entries()?;
    let route_key = profile.route.clone().ok_or_else(|| {
        Refused::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "not_ready",
            format!(
                "the profile {} has no model route: choose one in Settings > Access > Profiles",
                profile.name
            ),
        )
    })?;
    let route = state.route_of(&route_key).cloned().ok_or_else(|| {
        Refused::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "not_ready",
            format!("the route {route_key} of the profile {} is gone: choose another route", profile.name),
        )
    })?;
    let door = Door::parse(&route.door)
        .ok_or_else(|| Refused::broken(&format!("the route {} has no door", route.key)))?;
    let first = route.models.first().ok_or_else(|| {
        Refused::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "not_ready",
            format!("the route {} has no models", route.name),
        )
    })?;
    ensure_route_keys(&route, &entries)?;
    let token = {
        let token_key = server.vault().token_key()?;
        let now = server.clock()().as_millis() / 1000;
        tokens::mint(&token_key, &caller.key.workspace, &profile.key, Some(ask.agent.as_str()), now)
    };
    let mut environment = BTreeMap::new();
    let mut tools = BTreeMap::new();
    let mut hosts = profile.hosts.clone();
    let mut seen: BTreeSet<String> = hosts.iter().cloned().collect();
    for grant in state.grants_of(&profile.key) {
        let entry = entries.iter().find(|entry| entry.key == grant.entry).ok_or_else(|| {
            Refused::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "not_ready",
                format!(
                    "the profile {} grants {}, which is no longer in the vault: remove the grant or add it back",
                    profile.name, grant.entry
                ),
            )
        })?;
        let env = entry.env.clone().filter(|env| !env.is_empty()).ok_or_else(|| {
            Refused::invalid(format!("the vault entry {} has no environment name", entry.key))
        })?;
        let value = value_of(server, entry)?;
        match grant.how.as_str() {
            "environment" => environment.insert(env, value),
            _ => tools.insert(env, value),
        };
        for host in &entry.hosts {
            if seen.insert(host.clone()) {
                hosts.push(host.clone());
            }
        }
    }
    // A host where a provider of the route lives is never granted to the agent: the router adds it.
    let blocked = provider_hosts(&route, &entries);
    hosts.retain(|host| !blocked.contains(host));
    let base_url = router_base(origin, door);
    Ok(ResolvedRun {
        profile: profile.key,
        route: route.key,
        model: ResolvedModel {
            base_url,
            model: first.model.clone(),
            key: token,
            via_router: true,
            door: door.word().to_owned(),
        },
        environment,
        tools,
        hosts,
    })
}

fn current_state_or_none(server: &Server, caller: &Caller) -> Result<Option<State>, Refused> {
    let workspace = server.workspace(&caller.key.workspace)?;
    workspace.settings.state_optional()
}

/// The faces of a route that hold a saved key, and a clear refusal if one does not.
fn ensure_route_keys(route: &settings::RouteRow, entries: &[vault::Entry]) -> Result<(), Refused> {
    if route.models.is_empty() {
        return Err(Refused::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "not_ready",
            format!("the route {} has no models", route.name),
        ));
    }
    for model in &route.models {
        let entry = entries
            .iter()
            .find(|entry| entry.key == model.provider && entry.kind == "model")
            .ok_or_else(|| {
                Refused::new(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "not_ready",
                    format!(
                        "the route {} names the provider {}, which is no longer in the vault: add it again",
                        route.name, model.provider
                    ),
                )
            })?;
        if !entry.is_saved() {
            return Err(Refused::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "not_ready",
                format!(
                    "the provider {} has no saved key: add its key in Settings > Access > Vault",
                    entry.name
                ),
            ));
        }
    }
    Ok(())
}

fn provider_hosts(route: &settings::RouteRow, entries: &[vault::Entry]) -> Vec<String> {
    let mut hosts = Vec::new();
    for model in &route.models {
        if let Some(entry) = entries.iter().find(|entry| entry.key == model.provider && entry.kind == "model")
            && let Some((_, base_url)) = entry.provider()
            && let Some(host) = presets::url_host(&base_url)
            && !hosts.contains(&host)
        {
            hosts.push(host);
        }
    }
    hosts
}

/// The value that a grant gives: a plain value, or the opened secret.
fn value_of(server: &Server, entry: &vault::Entry) -> Result<String, Refused> {
    if entry.kind == "value" {
        return entry.value.clone().ok_or_else(|| {
            Refused::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "not_ready",
                format!("the value {} is not set yet: add it in Settings > Access > Vault", entry.name),
            )
        });
    }
    if !entry.is_saved() {
        return Err(Refused::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "not_ready",
            format!("the secret {} is not set yet: add it in Settings > Access > Vault", entry.name),
        ));
    }
    server.vault().secret(entry)
}

fn program_door(program: &str) -> Result<(Door, &'static str, &'static str), Refused> {
    match program {
        "claude" => Ok((Door::Anthropic, "claude", "Claude Code")),
        "codex" => Ok((Door::OpenAi, "codex", "Codex")),
        _ => Err(Refused::invalid("the program is claude or codex")),
    }
}

const WALL_WARNING: &str = "A window agent runs outside Factkeep's wall and can read everything in its environment. Provider keys stay in Factkeep; only this profile's grants and a profile key go to the program.";

fn env_about(entry: &vault::Entry) -> String {
    if entry.kind == "service" {
        presets::service(entry.recipe.as_deref().unwrap_or_default())
            .map_or_else(|| format!("{} service token", entry.kind), |recipe| recipe.about.to_owned())
    } else if entry.kind == "value" {
        "A value of this profile".to_owned()
    } else {
        "A secret of this profile".to_owned()
    }
}

fn model_env_names(door: Door) -> [(&'static str, &'static str); 2] {
    match door {
        Door::Anthropic => [
            ("ANTHROPIC_BASE_URL", "The Factkeep router for this profile"),
            ("ANTHROPIC_AUTH_TOKEN", "A profile key for this profile, not a provider key"),
        ],
        Door::OpenAi => [
            ("OPENAI_BASE_URL", "The Factkeep router for this profile"),
            ("OPENAI_API_KEY", "A profile key for this profile, not a provider key"),
        ],
    }
}

/// GET /v1/launch: what a launch would give, by names only. It holds no value.
pub(crate) fn launch_preview(
    server: &Server,
    caller: &Caller,
    ask: &LaunchAsk,
) -> Result<LaunchPreview, Refused> {
    ensure_human(caller)?;
    let (door, program, program_name) = program_door(&ask.program)?;
    let entries = server.vault().entries()?;
    let workspace = server.workspace(&caller.key.workspace)?;
    workspace.settings.with(|connection| {
        let state = State::load(connection)?;
        let profile = state.profile(&ask.profile).ok_or_else(|| {
            Refused::not_found(format!("there is no profile {}: look at the list again", ask.profile))
        })?;
        let route = profile.route.as_deref().and_then(|key| state.route_of(key));
        let mut env = Vec::new();
        let mut why =
            vec!["The command is to be run on this Mac: factkeep launch opens the program there.".to_owned()];
        match route {
            Some(route) if Door::parse(&route.door) == Some(door) => {
                for (name, about) in model_env_names(door) {
                    env.push(EnvAbout { name: name.to_owned(), about: about.to_owned() });
                }
            }
            Some(route) => why.push(format!(
                "The profile's route {} uses the {} door, which {program_name} cannot use.",
                route.name,
                Door::parse(&route.door).map_or("another", Door::title)
            )),
            None => why.push("The profile has no model route yet.".to_owned()),
        }
        for grant in state.grants_of(&profile.key) {
            if grant.how != "environment" {
                continue;
            }
            let Some(entry) = entries.iter().find(|entry| entry.key == grant.entry) else { continue };
            let Some(name) = entry.env.clone().filter(|name| !name.is_empty()) else { continue };
            env.push(EnvAbout { name, about: env_about(entry) });
        }
        why.push(WALL_WARNING.to_owned());
        Ok(LaunchPreview {
            profile: profile.key.clone(),
            name: profile.name.clone(),
            program: program.to_owned(),
            program_name: program_name.to_owned(),
            command: format!("factkeep launch {} -- {program}", profile.key),
            env,
            may_open: false,
            why: Some(why.join(" ")),
        })
    })
}

/// POST /v1/ask/launch: the full environment for a window agent, with a profile token and never a provider key.
pub(crate) fn resolve_launch(
    server: &Server,
    caller: &Caller,
    ask: &LaunchPostAsk,
    origin: &str,
) -> Result<ResolvedLaunch, Refused> {
    if caller.in_browser || caller.key.is_agent() {
        return Err(Refused::new(
            StatusCode::FORBIDDEN,
            "forbidden",
            "a launch works with a person's login or a computer's login, not from a web page and not with an agent's key",
        ));
    }
    let (door, program, _) = program_door(&ask.program)?;
    let entries = server.vault().entries()?;
    let workspace = server.workspace(&caller.key.workspace)?;
    let (profile, route, grants) = workspace.settings.with(|connection| {
        let state = State::load(connection)?;
        let profile = state.profile(&ask.profile).cloned().ok_or_else(|| {
            Refused::not_found(format!("there is no profile {}: look at the list again", ask.profile))
        })?;
        let route_key = profile.route.clone().ok_or_else(|| {
            Refused::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "not_ready",
                format!(
                    "the profile {} has no model route: choose one in Settings > Access > Profiles",
                    profile.name
                ),
            )
        })?;
        let route = state.route_of(&route_key).cloned().ok_or_else(|| {
            Refused::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "not_ready",
                format!(
                    "the route {route_key} of the profile {} is gone: choose another route",
                    profile.name
                ),
            )
        })?;
        let grants = state.grants_of(&profile.key).into_iter().cloned().collect::<Vec<_>>();
        Ok((profile, route, grants))
    })?;
    let route_door = Door::parse(&route.door)
        .ok_or_else(|| Refused::broken(&format!("the route {} has no door", route.key)))?;
    if route_door != door {
        return Err(Refused::invalid(format!(
            "the profile {} has no {} route: its route uses the {} door",
            profile.name,
            door.title(),
            route_door.title()
        )));
    }
    ensure_route_keys(&route, &entries)?;
    let token = {
        let token_key = server.vault().token_key()?;
        let now = server.clock()().as_millis() / 1000;
        tokens::mint(&token_key, &caller.key.workspace, &profile.key, None, now)
    };
    let base_url = router_base(origin, door);
    let mut env = Vec::new();
    match door {
        Door::Anthropic => {
            env.push(EnvValue { name: "ANTHROPIC_BASE_URL".into(), value: base_url });
            env.push(EnvValue { name: "ANTHROPIC_AUTH_TOKEN".into(), value: token });
        }
        Door::OpenAi => {
            env.push(EnvValue { name: "OPENAI_BASE_URL".into(), value: base_url });
            env.push(EnvValue { name: "OPENAI_API_KEY".into(), value: token });
        }
    }
    let mut named: BTreeSet<String> = env.iter().map(|one| one.name.clone()).collect();
    for grant in &grants {
        if grant.how != "environment" {
            continue;
        }
        let entry = entries.iter().find(|entry| entry.key == grant.entry).ok_or_else(|| {
            Refused::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "not_ready",
                format!(
                    "the profile {} grants {}, which is no longer in the vault: remove the grant or add it back",
                    profile.name, grant.entry
                ),
            )
        })?;
        let name = entry.env.clone().filter(|name| !name.is_empty()).ok_or_else(|| {
            Refused::invalid(format!("the vault entry {} has no environment name", entry.key))
        })?;
        if !named.insert(name.clone()) {
            return Err(Refused::new(
                StatusCode::CONFLICT,
                "conflict",
                format!("two grants would be given as {name}: remove one of them"),
            ));
        }
        let value = value_of(server, entry)?;
        env.push(EnvValue { name, value });
    }
    Ok(ResolvedLaunch {
        env,
        command: format!("factkeep launch {} -- {program}", profile.key),
        warning: Some(WALL_WARNING.to_owned()),
    })
}

/// The vault of a server folder.
pub(crate) fn open_vault(folder: &std::path::Path, clock: Clock) -> vault::Vault {
    vault::Vault::new(folder.join(db::VAULT_FILE), clock)
}

/// Makes the settings file of a new workspace, so that a new space has its Default profile from the start.
pub(crate) fn create_settings(workspace: &std::path::Path, clock: Clock) -> Result<(), factkeep_app::Error> {
    settings::create_file(&settings::path_in(workspace), clock)
}

/// The settings file of a workspace folder.
pub(crate) fn settings_in(workspace: &std::path::Path, clock: Clock) -> Settings {
    Settings::lazy(settings::path_in(workspace), clock)
}

/// The vault master key's file name is never inside the server folder: backup copies neither the key nor the file.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_door_is_one_of_two_words() {
        for (word, door) in [("anthropic", Door::Anthropic), ("openai", Door::OpenAi)] {
            assert_eq!(Door::parse(word), Some(door));
            assert_eq!(door.word(), word);
        }
        assert_eq!(Door::parse("gemini"), None);
    }
}
