//! The shapes that the Access settings pages read and send. They are mirrored in `web/client/shapes.ts`.

use std::collections::BTreeMap;

use factkeep_contract::Key;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A known provider or service, as the app shows it in the add dialog.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub(crate) struct RecipeView {
    pub key: String,
    pub name: String,
    pub about: String,
    /// `model` or `service`.
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub env: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hosts: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protocol: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub models: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub get_at: Option<String>,
}

/// The recipes that come with the program.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub(crate) struct RecipesView {
    pub providers: Vec<RecipeView>,
    pub services: Vec<RecipeView>,
}

/// One entry of the vault. No secret is ever part of it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub(crate) struct VaultEntry {
    pub key: String,
    pub name: String,
    /// `model`, `service`, `secret` or `value`.
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipe: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub env: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hosts: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protocol: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    /// `saved` when the secret or value is there, `not_set` otherwise.
    pub status: String,
    /// Only a plain value, and only for a person who may manage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    /// The short names of the agents that use it: through their model for a provider, or as a grant.
    pub agents: Vec<String>,
}

/// `GET /v1/vault`: the vault as its reader may see it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub(crate) struct VaultView {
    /// `keychain`, `server` or `account`.
    #[serde(rename = "where")]
    pub place: String,
    pub may_manage: bool,
    pub entries: Vec<VaultEntry>,
    pub recipes: RecipesView,
}

/// One model of a route, by the key of its provider.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub(crate) struct RouteModelView {
    pub provider: String,
    pub provider_name: String,
    pub model: String,
}

/// One model of a route, as a request names it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RouteModelAsk {
    pub provider: String,
    pub model: String,
}

/// A named route: one door and the models in the order in which they are tried.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub(crate) struct RouteView {
    pub key: String,
    pub name: String,
    pub door: String,
    pub models: Vec<RouteModelView>,
    /// The short names of the agents whose model is this route.
    pub agents: Vec<String>,
    /// Whether this route is the space's default model.
    pub default: bool,
}

/// A model provider, with what is known of its key.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub(crate) struct ProviderView {
    pub key: String,
    pub name: String,
    pub recipe: String,
    pub status: String,
    /// The models the recipe suggests. Empty for a custom address.
    pub models: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protocol: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
}

/// The tokens and calls of one route or agent today.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub(crate) struct UsageRow {
    pub name: String,
    pub tokens: u64,
    pub calls: u64,
}

/// Today's use of the models, in UTC.
#[derive(Clone, Debug, Default, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub(crate) struct UsageView {
    pub tokens: u64,
    pub calls: u64,
    pub by_route: Vec<UsageRow>,
    pub by_agent: Vec<UsageRow>,
}

/// `GET /v1/models`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub(crate) struct ModelsView {
    /// `local` or `server`.
    pub router: String,
    pub may_manage: bool,
    /// The model every agent uses unless it picks another: either a named route or the built-in DeepSeek model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_model: Option<RouteView>,
    pub routes: Vec<RouteView>,
    pub providers: Vec<ProviderView>,
    pub usage: UsageView,
}

/// One service, secret or value that an agent's access grants.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub(crate) struct GrantView {
    pub entry: String,
    pub name: String,
    /// `service`, `secret` or `value`.
    pub kind: String,
    pub env: String,
    /// `environment` or `tools`.
    pub how: String,
    pub hosts: Vec<String>,
}

/// `GET /v1/agent/access`: what one agent's model may use, as the Settings tab shows it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub(crate) struct AgentAccessView {
    pub agent: String,
    /// Its short name, such as `researcher`.
    pub name: String,
    pub may_manage: bool,
    /// `default`, `none` or the key of a route.
    pub model: String,
    /// The route that its model resolves to, when it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub route: Option<RouteView>,
    /// Whether the route's providers all have a saved key.
    pub key_ready: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_model: Option<RouteView>,
    pub routes: Vec<RouteView>,
    pub grants: Vec<GrantView>,
    /// Its own hosts and those of its granted services.
    pub hosts: Vec<String>,
}

/// The model that a run calls: the router, with an agent token and never a provider key.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub(crate) struct ResolvedModel {
    pub base_url: String,
    pub model: String,
    pub key: String,
    pub via_router: bool,
    pub door: String,
}

/// `POST /v1/ask/runner`: what the runner starts an agent with.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub(crate) struct ResolvedRun {
    pub agent: String,
    pub route: String,
    pub model: ResolvedModel,
    /// The grants that go into the agent's environment.
    pub environment: BTreeMap<String, String>,
    /// The grants that only its tool scripts get.
    pub tools: BTreeMap<String, String>,
    pub hosts: Vec<String>,
}

/// One environment variable of a launch, with its value. Never in a preview.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub(crate) struct EnvValue {
    pub name: String,
    pub value: String,
}

/// `POST /v1/ask/launch`: the environment that a window agent starts with.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub(crate) struct ResolvedLaunch {
    pub env: Vec<EnvValue>,
    pub command: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

/// One environment variable of a preview, by its name alone.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub(crate) struct EnvAbout {
    pub name: String,
    pub about: String,
}

/// `GET /v1/launch`: what launching this agent would give a window agent. It holds no value.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub(crate) struct LaunchPreview {
    /// The agent's key, such as `agents/researcher`.
    pub agent: String,
    /// Its short name, which the command names: `researcher`.
    pub name: String,
    pub program: String,
    pub program_name: String,
    pub command: String,
    pub env: Vec<EnvAbout>,
    pub may_open: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// The key of what an action made or changed.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
pub(crate) struct KeyOnly {
    pub key: String,
}

// Requests

/// `POST /v1/do/vault.add`. A secret-bearing request, read by hand so that no error can echo a value.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct VaultAddAsk {
    /// `model`, `service`, `secret` or `value`.
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipe: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hosts: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protocol: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
}

/// `POST /v1/do/vault.replace`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct VaultReplaceAsk {
    pub key: String,
    pub value: String,
}

/// `POST /v1/do/vault.remove`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct VaultRemoveAsk {
    pub key: String,
}

/// `POST /v1/do/route.add`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RouteAddAsk {
    pub name: String,
    pub door: String,
    pub models: Vec<RouteModelAsk>,
}

/// `POST /v1/do/route.change`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RouteChangeAsk {
    pub key: String,
    pub name: String,
    pub door: String,
    pub models: Vec<RouteModelAsk>,
    /// Yes to a new provider that the agents using the route do not have yet.
    #[serde(default)]
    pub allow: bool,
}

/// `POST /v1/do/route.remove`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RouteRemoveAsk {
    pub key: String,
}

/// One grant, as an agent access change names it.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct GrantAsk {
    pub entry: String,
    /// `environment` or `tools`.
    pub how: String,
}

/// `POST /v1/do/agent.access.set`: the full new state of an agent's model, grants and hosts.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AgentAccessAsk {
    pub agent: Key,
    /// `default`, `none` or the key of a route.
    pub model: String,
    #[serde(default)]
    pub grants: Vec<GrantAsk>,
    #[serde(default)]
    pub hosts: Vec<String>,
}

/// `POST /v1/do/model.default.set`: the route every agent uses unless it picks another. Absent or `null` means the
/// built-in DeepSeek · deepseek-flash.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DefaultModelAsk {
    #[serde(default)]
    pub route: Option<String>,
}

/// `GET /v1/agent/access?agent=KEY`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AgentAccessQuery {
    pub agent: Key,
}

/// `GET /v1/launch`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LaunchAsk {
    pub agent: Key,
    pub program: String,
}

/// `POST /v1/ask/runner`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RunnerAsk {
    pub agent: Key,
}

/// `POST /v1/ask/launch`.
#[derive(Clone, Debug, PartialEq, Eq, JsonSchema, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LaunchPostAsk {
    pub agent: Key,
    pub program: String,
}
