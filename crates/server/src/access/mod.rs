//! Vault, Models and each agent's model and access, and how a run or a launch resolves them.
//!
//! The vault is one sealed file in the server folder. Routes, each agent's access and the default model are one
//! settings file per space. An agent token opens only its agent's model at the router, and a run never holds a provider
//! key.

pub(crate) mod db;
mod presets;
mod seal;
mod settings;
mod shapes;
mod tokens;
mod vault;

use axum::http::{HeaderMap, StatusCode};
use factkeep_contract::{Clock, Key};
use factkeep_team::shapes::Role;
use std::collections::{BTreeMap, BTreeSet};

use crate::access::settings::State;
use crate::caller::Caller;
use crate::refused::Refused;
use crate::{Server, members};

pub(crate) use settings::{Settings, StoredModel};
pub(crate) use shapes::*;
pub(crate) use vault::Vault;

/// The built-in default model of a space whose default is not another route.
const BUILTIN_PROVIDER: &str = "deepseek";
const BUILTIN_MODEL: &str = "deepseek-flash";
const BUILTIN_DOOR: &str = "anthropic";
/// Route keys that would be mistaken for `default` or `none` in an agent's model choice.
const RESERVED_ROUTE_KEYS: [&str; 2] = ["default", "none"];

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

/// One provider that the router tries for an agent's model.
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

/// What the router needs for one model call: the agent, its route and the providers in order.
#[derive(Clone, Debug)]
pub(crate) struct RoutePlan {
    pub(crate) workspace: String,
    pub(crate) agent: String,
    pub(crate) route: String,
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

/// The short name of an agent: `researcher` for `agents/researcher`.
fn agent_short(agent: &str) -> String {
    agent.strip_prefix("agents/").unwrap_or(agent).to_owned()
}

/// The route that a space uses when it names no default model of its own.
fn builtin_default_route() -> settings::RouteRow {
    settings::RouteRow {
        key: "default".to_owned(),
        name: "Default model".to_owned(),
        door: BUILTIN_DOOR.to_owned(),
        models: vec![StoredModel { provider: BUILTIN_PROVIDER.to_owned(), model: BUILTIN_MODEL.to_owned() }],
    }
}

/// The space's default model: the route it names, or the built-in DeepSeek · deepseek-flash.
fn default_route(state: &State) -> Option<settings::RouteRow> {
    match state.default_route.as_deref() {
        None => Some(builtin_default_route()),
        Some(key) => state.route_of(key).cloned(),
    }
}

/// How an agent's model is chosen.
enum ModelChoice {
    /// The space's default model.
    Default,
    /// The named route.
    Route(String),
    /// No model at all: only an agent whose old profile had no route.
    None,
}

fn model_choice(state: &State, agent: &str) -> ModelChoice {
    match state.agent(agent) {
        Some(row) if row.uses_default => ModelChoice::Default,
        Some(row) => match &row.route {
            Some(key) => ModelChoice::Route(key.clone()),
            None => ModelChoice::None,
        },
        None => ModelChoice::Default,
    }
}

/// The route an agent's model resolves to, or None when it has no model.
fn agent_route(state: &State, agent: &str) -> Result<Option<settings::RouteRow>, Refused> {
    match model_choice(state, agent) {
        ModelChoice::Default => match default_route(state) {
            Some(route) => Ok(Some(route)),
            None => Err(Refused::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "not_ready",
                "the default model's route is gone: choose another in Settings > Access > Models",
            )),
        },
        ModelChoice::Route(key) => state.route_of(&key).cloned().map(Some).ok_or_else(|| {
            Refused::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "not_ready",
                format!(
                    "the model route {key} of the agent {} is gone: choose another model in its Settings > Model & access",
                    agent_short(agent)
                ),
            )
        }),
        ModelChoice::None => Ok(None),
    }
}

/// Refuses a model route that an agent has none of, with the place where one is chosen.
fn no_model_refusal(agent: &str) -> Refused {
    Refused::new(
        StatusCode::SERVICE_UNAVAILABLE,
        "not_ready",
        format!("the agent {} has no model: choose one in its Settings > Model & access", agent_short(agent)),
    )
}

impl Server {
    /// Reads an agent token and resolves the current agent, route and provider keys for one door.
    pub(crate) fn route_plan(&self, token: &str, door: Door) -> Result<RoutePlan, Refused> {
        let token_key = self.vault().token_key()?;
        let now = self.clock()().as_millis() / 1000;
        let claims = tokens::verify(token, &token_key, now).map_err(|problem| {
            let why = match problem {
                tokens::TokenProblem::Bad => "the agent key is not good: start the agent again",
                tokens::TokenProblem::Ended => "the agent key has ended: start the agent again",
            };
            Refused::new(StatusCode::UNAUTHORIZED, "no_key", why)
        })?;
        let names = self.folder().workspaces().map_err(Refused::from)?;
        if !names.iter().any(|name| name == &claims.w) {
            return Err(Refused::not_found("the space of this agent key is gone: start the agent again"));
        }
        let settings = settings::Settings::lazy(
            settings::path_in(&self.folder().workspace(&claims.w)),
            self.clock().clone(),
        );
        let route = settings.with(|connection| {
            let state = State::load(connection)?;
            match model_choice(&state, &claims.a) {
                ModelChoice::Default => default_route(&state).ok_or_else(|| {
                    Refused::new(
                        StatusCode::SERVICE_UNAVAILABLE,
                        "not_ready",
                        "the default model's route is gone: choose another in Settings > Access > Models",
                    )
                }),
                ModelChoice::Route(key) => state.route_of(&key).cloned().ok_or_else(|| {
                    Refused::not_found(format!(
                        "the model route {key} of the agent {} was removed: start the agent again",
                        agent_short(&claims.a)
                    ))
                }),
                ModelChoice::None => Err(Refused::not_found(format!(
                    "the agent {} has no model any more: start the agent again",
                    agent_short(&claims.a)
                ))),
            }
        })?;
        let route_door = Door::parse(&route.door)
            .ok_or_else(|| Refused::broken(&format!("the route {} has no door", route.key)))?;
        if route_door != door {
            return Err(Refused::new(
                StatusCode::NOT_FOUND,
                "not_found",
                format!(
                    "this agent has no {} model: its model uses the {} door",
                    door.title(),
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
        Ok(RoutePlan { workspace: claims.w, agent: claims.a, route: route.key, door, attempts })
    }

    /// Adds one answered call to today's use of the route and agent. It never fails a call.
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
            settings::add_use(connection, &day, &plan.route, &plan.agent, tokens_in, tokens_out, calls)
        });
        if let Err(refused) = saved {
            eprintln!(
                "factkeep: the use of the route {} by the agent {} was not counted: {}",
                plan.route,
                agent_short(&plan.agent),
                refused.message()
            );
        }
    }
}

/// Whether this person may change the vault, models and agent access: a manager with their own key.
fn may_manage(caller: &Caller) -> bool {
    caller.key.is_own() && caller.who.role >= Role::Manage
}

/// Refuses an agent key on every read of Access. An agent learns only what its own run is given.
fn ensure_human(caller: &Caller) -> Result<(), Refused> {
    if caller.key.is_agent() {
        return Err(Refused::new(
            StatusCode::FORBIDDEN,
            "forbidden",
            "an agent does not read the vault, the models or an agent's access: it learns only what its own run is given",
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
            "only a person who may manage the space, with their own key, changes the vault, the models or an agent's access",
        ));
    }
    Ok(())
}

/// Refuses a name that is no agent, or an agent that is not here.
fn ensure_agent(server: &Server, caller: &Caller, agent: &Key) -> Result<(), Refused> {
    if !agent.as_str().starts_with("agents/") {
        return Err(Refused::invalid(format!("{} is no agent: name one such as agents/builder", agent)));
    }
    let known = members::agents_of(server, caller)?;
    if !known.agents.iter().any(|line| &line.agent == agent) {
        return Err(Refused::not_found(format!("there is no agent {} here: look at the list again", agent)));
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

/// Which agents and routes (or the default model) use a vault entry. An entry of kind model is used by routes and
/// the models of agents; the others by grants.
fn entry_users(uses: &[settings::SpaceUse], entry: &vault::Entry) -> (Vec<String>, Vec<String>) {
    let (mut agents, mut routes) = (BTreeSet::new(), BTreeSet::new());
    for space in uses {
        if entry.kind == "model" {
            let mut routes_with = BTreeSet::new();
            let default_uses = match space.default_route.as_deref() {
                Some(key) => {
                    space.routes.iter().any(|route| route.key == key && route.providers.contains(&entry.key))
                }
                None => {
                    let builtin = entry.key == BUILTIN_PROVIDER;
                    if builtin {
                        routes.insert("the default model".to_owned());
                    }
                    builtin
                }
            };
            for route in &space.routes {
                if route.providers.contains(&entry.key) {
                    routes.insert(route.name.clone());
                    routes_with.insert(route.key.clone());
                }
            }
            for agent in &space.agents {
                let uses = if agent.uses_default {
                    default_uses
                } else {
                    agent.route.as_ref().is_some_and(|route| routes_with.contains(route))
                };
                if uses {
                    agents.insert(agent_short(&agent.agent));
                }
            }
        } else {
            for agent in &space.agents {
                if agent.grants.contains(&entry.key) {
                    agents.insert(agent_short(&agent.agent));
                }
            }
        }
    }
    (agents.into_iter().collect(), routes.into_iter().collect())
}

fn entry_view(entry: &vault::Entry, users: &[settings::SpaceUse], may_manage: bool) -> VaultEntry {
    let (agents, _) = entry_users(users, entry);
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
        agents,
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
    let (agents, routes) = entry_users(&uses, &entry);
    if !agents.is_empty() || !routes.is_empty() {
        let mut users = Vec::new();
        users.extend(agents.iter().map(|name| format!("the agent {name}")));
        users.extend(
            routes.iter().map(|name| {
                if name.starts_with("the ") { name.clone() } else { format!("the route {name}") }
            }),
        );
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

fn provider_name(key: &str, entries: &[vault::Entry]) -> String {
    entries
        .iter()
        .find(|entry| entry.key == key)
        .map(|entry| entry.name.clone())
        .or_else(|| presets::provider(key).map(|recipe| recipe.name.to_owned()))
        .unwrap_or_else(|| key.to_owned())
}

fn route_models_view(route: &settings::RouteRow, entries: &[vault::Entry]) -> Vec<RouteModelView> {
    route
        .models
        .iter()
        .map(|model| RouteModelView {
            provider: model.provider.clone(),
            provider_name: provider_name(&model.provider, entries),
            model: model.model.clone(),
        })
        .collect()
}

/// The agents whose model is this route: those that picked it, and those that follow the default when it is the default.
fn route_agents(route: &settings::RouteRow, state: &State, is_default: bool) -> Vec<String> {
    state
        .agents
        .iter()
        .filter(
            |one| {
                if one.uses_default { is_default } else { one.route.as_deref() == Some(route.key.as_str()) }
            },
        )
        .map(|one| agent_short(&one.agent))
        .collect()
}

fn route_view(
    route: &settings::RouteRow,
    state: &State,
    entries: &[vault::Entry],
    is_default: bool,
) -> RouteView {
    RouteView {
        key: route.key.clone(),
        name: route.name.clone(),
        door: route.door.clone(),
        models: route_models_view(route, entries),
        agents: route_agents(route, state, is_default),
        default: is_default,
    }
}

fn builtin_default_view(state: &State, entries: &[vault::Entry]) -> RouteView {
    let route = builtin_default_route();
    RouteView {
        key: route.key.clone(),
        name: route.name.clone(),
        door: route.door.clone(),
        models: route_models_view(&route, entries),
        agents: state
            .agents
            .iter()
            .filter(|one| one.uses_default)
            .map(|one| agent_short(&one.agent))
            .collect(),
        default: true,
    }
}

/// The default model as the Models page and an agent's Settings show it.
fn default_model_view(state: &State, entries: &[vault::Entry]) -> Option<RouteView> {
    match state.default_route.as_deref() {
        None => Some(builtin_default_view(state, entries)),
        Some(key) => state.route_of(key).map(|route| route_view(route, state, entries, true)),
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
    let mut by_agent: BTreeMap<String, (u64, u64)> = BTreeMap::new();
    let (mut tokens, mut calls) = (0_u64, 0_u64);
    for one in uses {
        let count = one.tokens_in.saturating_add(one.tokens_out);
        tokens = tokens.saturating_add(count);
        calls = calls.saturating_add(one.calls);
        for (map, key) in [(&mut by_route, &one.route), (&mut by_agent, &one.agent)] {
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
    let route_name = |key: &str| {
        state.route_of(key).map_or_else(
            || if key == "default" { "Default model".to_owned() } else { key.to_owned() },
            |route| route.name.clone(),
        )
    };
    UsageView {
        tokens,
        calls,
        by_route: rows(by_route, &route_name),
        by_agent: rows(by_agent, &|key| agent_short(key)),
    }
}

/// GET /v1/models.
pub(crate) fn models_view(server: &Server, caller: &Caller) -> Result<ModelsView, Refused> {
    ensure_human(caller)?;
    let may_manage = may_manage(caller);
    let entries = server.vault().entries()?;
    let workspace = server.workspace(&caller.key.workspace)?;
    let day = settings::day_of(server.clock());
    let (default_model, routes, usage) = workspace.settings.with(|connection| {
        let state = State::load(connection)?;
        let uses = settings::uses_of_day(connection, &day)?;
        let default = default_model_view(&state, &entries);
        let default_key = state.default_route.clone();
        let routes = state
            .routes
            .iter()
            .map(|route| {
                route_view(route, &state, &entries, default_key.as_deref() == Some(route.key.as_str()))
            })
            .collect();
        Ok((default, routes, usage_view(&uses, &state)))
    })?;
    let providers = entries.iter().filter(|entry| entry.kind == "model").map(provider_view).collect();
    Ok(ModelsView {
        router: if server.secure() { "server" } else { "local" }.to_owned(),
        may_manage,
        default_model,
        routes,
        providers,
        usage,
    })
}

fn name_problem(what: &str, name: &str) -> Result<(), Refused> {
    presets::name_problem(name)
        .map_or(Ok(()), |problem| Err(Refused::invalid(format!("the {what} name is not right: {problem}"))))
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
    RESERVED_ROUTE_KEYS.contains(&key)
        || connection
            .query_row("SELECT 1 FROM routes WHERE key = ?1", rusqlite::params![key], |_| Ok(()))
            .is_ok()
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

/// The agents whose model resolves to this route: those that picked it, and (when it is the default) those that follow
/// the default. An agent with no access row follows the default too.
fn agents_using_route(state: &State, route_key: &str) -> Vec<String> {
    let is_default = state.default_route.as_deref() == Some(route_key);
    let mut users: Vec<String> = state
        .agents
        .iter()
        .filter(|one| if one.uses_default { is_default } else { one.route.as_deref() == Some(route_key) })
        .map(|one| one.agent.clone())
        .collect();
    if is_default {
        users.push("the default model".to_owned());
    }
    users
}

/// The hosts that an agent may reach: its own and those of its granted services.
fn effective_hosts(state: &State, agent: &str, entries: &[vault::Entry]) -> Vec<String> {
    let mut hosts = state.agent(agent).map(|row| row.hosts.clone()).unwrap_or_default();
    let mut seen: BTreeSet<String> = hosts.iter().cloned().collect();
    for grant in state.grants_of(agent) {
        if let Some(entry) = entries.iter().find(|entry| entry.key == grant.entry) {
            for host in &entry.hosts {
                if seen.insert(host.clone()) {
                    hosts.push(host.clone());
                }
            }
        }
    }
    hosts
}

fn user_words(users: &[String]) -> String {
    let words: Vec<String> =
        users
            .iter()
            .map(|one| {
                if one == "the default model" {
                    one.clone()
                } else {
                    format!("the agent {}", agent_short(one))
                }
            })
            .collect();
    match words.len() {
        0 => String::new(),
        1 => words[0].clone(),
        _ => format!("{} and {}", words[..words.len() - 1].join(", "), words[words.len() - 1]),
    }
}

/// POST /v1/do/route.change. A new provider that the agents using the route do not know yet needs allow.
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
        let users = agents_using_route(&state, &ask.key);
        if !users.is_empty() {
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
                    .map(|model| provider_name(&model.provider, &entries))
                    .collect::<Vec<_>>()
                    .join(", ");
                return Err(Refused::new(
                    StatusCode::CONFLICT,
                    "needs_yes",
                    format!(
                        "this change adds the provider {names} to the route {}, which {} uses: say yes to the new destination before words may go there",
                        old.name,
                        user_words(&users)
                    ),
                ));
            }
            let fresh = settings::RouteRow {
                key: old.key.clone(),
                name: ask.name.clone(),
                door: door.word().to_owned(),
                models: models.clone(),
            };
            let is_default = state.default_route.as_deref() == Some(ask.key.as_str());
            for one in &state.agents {
                let affected = if one.uses_default {
                    is_default
                } else {
                    one.route.as_deref() == Some(ask.key.as_str())
                };
                if affected {
                    let hosts = effective_hosts(&state, &one.agent, &entries);
                    provider_host_problem(&hosts, &fresh, &entries)?;
                }
            }
        }
        settings::update_route(connection, &ask.key, &ask.name, door.word(), &models, by, now)?;
        Ok(())
    })?;
    Ok(KeyOnly { key: ask.key.clone() })
}

/// POST /v1/do/route.remove. Refuses while the default model or an agent uses it.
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
        let users = agents_using_route(&state, &ask.key);
        if !users.is_empty() {
            return Err(Refused::new(
                StatusCode::CONFLICT,
                "conflict",
                format!(
                    "the route {} is used by {}: give those agents another model first",
                    ask.key,
                    user_words(&users)
                ),
            ));
        }
        settings::delete_route(connection, &ask.key)
    })?;
    Ok(KeyOnly { key: ask.key.clone() })
}

/// The grants of an agent's access, checked against the vault and its model's route.
fn grants_for_agent(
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
                "{} is a model provider: choose it as the agent's model, not as a grant",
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
        return Err(Refused::invalid(format!("the agent reaches too many or wrong hosts: {problem}")));
    }
    if let Some(route) = route {
        provider_host_problem(&effective, route, entries)?;
    }
    Ok(out)
}

/// One grant, as the Settings tab shows it.
fn grant_views(state: &State, agent: &str, entries: &[vault::Entry]) -> Vec<GrantView> {
    let mut grants = Vec::new();
    for grant in state.grants_of(agent) {
        let Some(entry) = entries.iter().find(|entry| entry.key == grant.entry) else { continue };
        grants.push(GrantView {
            entry: entry.key.clone(),
            name: entry.name.clone(),
            kind: entry.kind.clone(),
            env: entry.env.clone().unwrap_or_default(),
            how: grant.how.clone(),
            hosts: entry.hosts.clone(),
        });
    }
    grants
}

/// Whether the route's providers all have a saved key.
fn route_key_ready(route: Option<&RouteView>, entries: &[vault::Entry]) -> bool {
    let Some(route) = route else { return false };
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

/// GET /v1/agent/access: one agent's model, grants and hosts, as its Settings tab shows them.
pub(crate) fn agent_access_view(
    server: &Server,
    caller: &Caller,
    agent: &Key,
) -> Result<AgentAccessView, Refused> {
    ensure_human(caller)?;
    ensure_agent(server, caller, agent)?;
    let may_manage = may_manage(caller);
    let entries = server.vault().entries()?;
    let workspace = server.workspace(&caller.key.workspace)?;
    workspace.settings.with(|connection| {
        let state = State::load(connection)?;
        let model = match model_choice(&state, agent.as_str()) {
            ModelChoice::Default => "default".to_owned(),
            ModelChoice::Route(key) => key,
            ModelChoice::None => "none".to_owned(),
        };
        let default_model = default_model_view(&state, &entries);
        let route = match model_choice(&state, agent.as_str()) {
            ModelChoice::Default => default_model.clone(),
            ModelChoice::Route(key) => state.route_of(&key).map(|one| {
                route_view(one, &state, &entries, state.default_route.as_deref() == Some(key.as_str()))
            }),
            ModelChoice::None => None,
        };
        let hosts = effective_hosts(&state, agent.as_str(), &entries);
        let default_key = state.default_route.clone();
        let routes = state
            .routes
            .iter()
            .map(|one| route_view(one, &state, &entries, default_key.as_deref() == Some(one.key.as_str())))
            .collect();
        Ok(AgentAccessView {
            agent: agent.as_str().to_owned(),
            name: agent_short(agent.as_str()),
            may_manage,
            model,
            key_ready: route_key_ready(route.as_ref(), &entries),
            route,
            default_model,
            routes,
            grants: grant_views(&state, agent.as_str(), &entries),
            hosts,
        })
    })
}

/// POST /v1/do/agent.access.set: the full new state of an agent's model, grants and hosts.
pub(crate) fn set_agent_access(
    server: &Server,
    caller: &Caller,
    ask: &AgentAccessAsk,
) -> Result<KeyOnly, Refused> {
    ensure_change(caller)?;
    ensure_agent(server, caller, &ask.agent)?;
    let entries = server.vault().entries()?;
    let workspace = server.workspace(&caller.key.workspace)?;
    let by = caller.who.name.as_str();
    let now = server.clock()().as_millis();
    let agent = ask.agent.as_str().to_owned();
    workspace.settings.with(|connection| {
        let state = State::load(connection)?;
        let (route, uses_default) = match ask.model.as_str() {
            "default" => (None, true),
            "none" => (None, false),
            key => {
                state.route_of(key).ok_or_else(|| {
                    Refused::not_found(format!(
                        "there is no route {key}: choose one of the models, or the default"
                    ))
                })?;
                (Some(key.to_owned()), false)
            }
        };
        let effective = match (&route, uses_default) {
            (Some(key), _) => state.route_of(key).cloned(),
            (None, true) => default_route(&state),
            (None, false) => None,
        };
        let grants = grants_for_agent(&ask.grants, &ask.hosts, effective.as_ref(), &entries)?;
        settings::update_agent_access(
            connection,
            &settings::AgentAccessSet {
                agent: &agent,
                route: route.as_deref(),
                uses_default,
                hosts: &ask.hosts,
                grants: &grants,
                by,
                now,
            },
        )
    })?;
    Ok(KeyOnly { key: agent })
}

/// POST /v1/do/model.default.set: the space's default model, or the built-in DeepSeek · deepseek-flash when absent.
pub(crate) fn set_default_model(
    server: &Server,
    caller: &Caller,
    ask: &DefaultModelAsk,
) -> Result<KeyOnly, Refused> {
    ensure_change(caller)?;
    let workspace = server.workspace(&caller.key.workspace)?;
    workspace.settings.with(|connection| {
        let state = State::load(connection)?;
        if let Some(route) = ask.route.as_deref() {
            state.route_of(route).ok_or_else(|| {
                Refused::not_found(format!(
                    "there is no route {route}: choose one of the models, or the default"
                ))
            })?;
        }
        settings::set_default_route(connection, ask.route.as_deref())
    })?;
    Ok(KeyOnly { key: ask.route.clone().unwrap_or_else(|| "default".to_owned()) })
}

/// Starts an agent's run from its own model and access, with an agent token and never a provider key.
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
    ensure_agent(server, caller, &ask.agent)?;
    let agent = ask.agent.as_str().to_owned();
    let state = current_state_or_none(server, caller)?.unwrap_or_default();
    let route = agent_route(&state, &agent)?.ok_or_else(|| no_model_refusal(&agent))?;
    let entries = server.vault().entries()?;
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
        tokens::mint(&token_key, &caller.key.workspace, &agent, now)
    };
    let mut environment = BTreeMap::new();
    let mut tools = BTreeMap::new();
    let mut hosts = state.agent(&agent).map(|row| row.hosts.clone()).unwrap_or_default();
    let mut seen: BTreeSet<String> = hosts.iter().cloned().collect();
    for grant in state.grants_of(&agent) {
        let entry = entries.iter().find(|entry| entry.key == grant.entry).ok_or_else(|| {
            Refused::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "not_ready",
                format!(
                    "the agent {} is granted {}, which is no longer in the vault: remove the grant or add it back",
                    agent_short(&agent),
                    grant.entry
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
        agent,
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
                        "the provider {} is not in the vault: add its key in Settings > Access > Vault",
                        provider_name(&model.provider, entries)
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

const WALL_WARNING: &str = "A window agent runs outside Factkeep's wall and can read everything in its environment. Provider keys stay in Factkeep; only this agent's grants and an agent key go to the program.";

fn env_about(entry: &vault::Entry) -> String {
    if entry.kind == "service" {
        presets::service(entry.recipe.as_deref().unwrap_or_default())
            .map_or_else(|| format!("{} service token", entry.kind), |recipe| recipe.about.to_owned())
    } else if entry.kind == "value" {
        "A value of this agent".to_owned()
    } else {
        "A secret of this agent".to_owned()
    }
}

fn model_env_names(door: Door) -> [(&'static str, &'static str); 2] {
    match door {
        Door::Anthropic => [
            ("ANTHROPIC_BASE_URL", "The Factkeep router for this agent"),
            ("ANTHROPIC_AUTH_TOKEN", "A key for this agent, not a provider key"),
        ],
        Door::OpenAi => [
            ("OPENAI_BASE_URL", "The Factkeep router for this agent"),
            ("OPENAI_API_KEY", "A key for this agent, not a provider key"),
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
    ensure_agent(server, caller, &ask.agent)?;
    let (door, program, program_name) = program_door(&ask.program)?;
    let entries = server.vault().entries()?;
    let workspace = server.workspace(&caller.key.workspace)?;
    let agent = ask.agent.as_str().to_owned();
    let name = agent_short(&agent);
    workspace.settings.with(|connection| {
        let state = State::load(connection)?;
        let route = match model_choice(&state, &agent) {
            ModelChoice::Default => default_route(&state),
            ModelChoice::Route(key) => state.route_of(&key).cloned(),
            ModelChoice::None => None,
        };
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
                "The agent's model uses the {} door, which {program_name} cannot use.",
                Door::parse(&route.door).map_or("another", Door::title)
            )),
            None => why.push("The agent has no model yet.".to_owned()),
        }
        for grant in state.grants_of(&agent) {
            if grant.how != "environment" {
                continue;
            }
            let Some(entry) = entries.iter().find(|entry| entry.key == grant.entry) else { continue };
            let Some(env_name) = entry.env.clone().filter(|name| !name.is_empty()) else { continue };
            env.push(EnvAbout { name: env_name, about: env_about(entry) });
        }
        why.push(WALL_WARNING.to_owned());
        Ok(LaunchPreview {
            agent: agent.clone(),
            name: name.clone(),
            program: program.to_owned(),
            program_name: program_name.to_owned(),
            command: format!("factkeep launch {name} -- {program}"),
            env,
            may_open: false,
            why: Some(why.join(" ")),
        })
    })
}

/// POST /v1/ask/launch: the full environment for a window agent, with an agent token and never a provider key.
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
    ensure_agent(server, caller, &ask.agent)?;
    let (door, program, _) = program_door(&ask.program)?;
    let entries = server.vault().entries()?;
    let workspace = server.workspace(&caller.key.workspace)?;
    let agent = ask.agent.as_str().to_owned();
    let name = agent_short(&agent);
    let (route, grants) = workspace.settings.with(|connection| {
        let state = State::load(connection)?;
        let route = agent_route(&state, &agent)?.ok_or_else(|| no_model_refusal(&agent))?;
        let grants = state.grants_of(&agent).into_iter().cloned().collect::<Vec<_>>();
        Ok((route, grants))
    })?;
    let route_door = Door::parse(&route.door)
        .ok_or_else(|| Refused::broken(&format!("the route {} has no door", route.key)))?;
    if route_door != door {
        return Err(Refused::invalid(format!(
            "the agent {} has no {} model: its model uses the {} door",
            name,
            door.title(),
            route_door.title()
        )));
    }
    ensure_route_keys(&route, &entries)?;
    let token = {
        let token_key = server.vault().token_key()?;
        let now = server.clock()().as_millis() / 1000;
        tokens::mint(&token_key, &caller.key.workspace, &agent, now)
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
                    "the agent {} is granted {}, which is no longer in the vault: remove the grant or add it back",
                    name, grant.entry
                ),
            )
        })?;
        let env_name = entry.env.clone().filter(|name| !name.is_empty()).ok_or_else(|| {
            Refused::invalid(format!("the vault entry {} has no environment name", entry.key))
        })?;
        if !named.insert(env_name.clone()) {
            return Err(Refused::new(
                StatusCode::CONFLICT,
                "conflict",
                format!("two grants would be given as {env_name}: remove one of them"),
            ));
        }
        let value = value_of(server, entry)?;
        env.push(EnvValue { name: env_name, value });
    }
    Ok(ResolvedLaunch {
        env,
        command: format!("factkeep launch {name} -- {program}"),
        warning: Some(WALL_WARNING.to_owned()),
    })
}

/// The vault of a server folder.
pub(crate) fn open_vault(folder: &std::path::Path, clock: Clock) -> vault::Vault {
    vault::Vault::new(folder.join(db::VAULT_FILE), clock)
}

/// Makes the settings file of a new workspace, so that a new space is ready for Access.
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

    #[test]
    fn an_agent_name_is_short_for_people() {
        assert_eq!(agent_short("agents/researcher"), "researcher");
        assert_eq!(agent_short("people/ana"), "people/ana");
    }
}
