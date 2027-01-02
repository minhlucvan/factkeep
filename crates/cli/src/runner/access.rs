//! What an agent's model and access give it, as the runner asks the server for it at each start.
//!
//! The runner never reads the vault itself: a person's computer login asks `POST /v1/ask/runner`, and the answer holds
//! the router address, an agent token and the grants of the agent for this one start.

use std::collections::BTreeMap;

use factkeep_contract::Key;
use serde::Deserialize;

use crate::locate;
use crate::problem::Problem;

/// Whether an agent's model always goes through the router in this pass.
fn is_router() -> bool {
    true
}

/// How a resolved run reaches its model. The key is an agent token, never a provider key.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ResolvedModel {
    /// Where the proxy sends a model call: the Factkeep router's Anthropic base, such as
    /// `http://127.0.0.1:4720/router/anthropic`.
    pub base_url: String,
    /// The first model of the route. The proxy writes this into the call; the router chooses the model from the token.
    pub model: String,
    /// The agent token, never a provider key.
    pub key: String,
    /// Whether the proxy must allow the router's origin even when it is loopback or private.
    #[serde(default = "is_router")]
    pub via_router: bool,
    /// `anthropic` or `openai`. A harness that speaks Anthropic needs `anthropic`.
    pub door: String,
}

/// What `POST /v1/ask/runner` answers for one agent.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ResolvedRun {
    /// The agent's key, for the report of a setup.
    pub agent: String,
    /// The route's key or name, for the report of a setup and its privacy sentence.
    pub route: String,
    pub model: ResolvedModel,
    /// Grants that the agent may read in its environment, by environment name.
    #[serde(default)]
    pub environment: BTreeMap<String, String>,
    /// Grants only for tool scripts of this agent, by environment name.
    #[serde(default)]
    pub tools: BTreeMap<String, String>,
    /// The hosts that the agent's access grants; the wall allows these and no others.
    #[serde(default)]
    pub hosts: Vec<String>,
}

/// Whether a name is one that the runner or Factkeep sets, and that an agent's access may not grant.
pub fn reserved_env(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    upper.starts_with("FACTKEEP_")
        || upper.starts_with("ANTHROPIC_")
        || upper.starts_with("OPENAI_")
        || upper.starts_with("DEEPSEEK_")
        || matches!(
            upper.as_str(),
            "PATH" | "HOME" | "TMPDIR" | "HTTP_PROXY" | "HTTPS_PROXY" | "ALL_PROXY" | "NO_PROXY"
        )
}

/// What is wrong with an environment name that an agent's access grants, if anything.
pub fn env_problem(name: &str) -> Option<String> {
    let is_first = |c: char| c.is_ascii_uppercase() || c == '_';
    let is_part = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_';
    if name.is_empty() || !name.starts_with(is_first) || !name.chars().all(is_part) {
        return Some(format!("`{name}` is no setting name: use A-Z, 0-9 and `_`, such as `SHOP_DB`"));
    }
    if reserved_env(name) {
        return Some(format!(
            "`{name}` is reserved for the computer or for Factkeep, so an agent's access may not grant it"
        ));
    }
    None
}

/// Refuses a grant whose name is malformed or reserved, before the agent starts.
pub fn grants_problem(
    environment: &BTreeMap<String, String>,
    tools: &BTreeMap<String, String>,
) -> Option<String> {
    environment.keys().chain(tools.keys()).find_map(|name| env_problem(name))
}

/// Asks the server what this agent's access gives it, with the login of this computer (a person's key, never an agent's).
pub fn resolve(store: &str, agent: &Key, instance: &str) -> Result<ResolvedRun, Problem> {
    let client = locate::computer_client(store, instance)?;
    client.ask("/v1/ask/runner", &serde_json::json!({"agent": agent})).map_err(Problem::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_agent_may_not_grant_what_the_runner_sets() {
        for good in ["SHOP_DB", "GITHUB_TOKEN", "SHOP_BASE_URL", "A_1"] {
            assert_eq!(env_problem(good), None, "{good}");
        }
        for bad in
            ["", "path", "SHOP-DB", "SHOP DB", "1SHOP", "PATH", "HOME", "TMPDIR", "NO_PROXY", "http_proxy"]
        {
            assert!(env_problem(bad).is_some(), "{bad}");
        }
        for bad in ["FACTKEEP_KEY", "ANTHROPIC_API_KEY", "OPENAI_API_KEY", "DEEPSEEK_KEY", "DEEPSEEK_KEY_2"] {
            assert!(reserved_env(bad), "{bad}");
        }
        assert!(!reserved_env("SHOP_DB"));
    }

    #[test]
    fn a_run_without_via_router_still_goes_through_the_router() {
        let run: ResolvedRun = serde_json::from_str(
            r#"{"agent":"agents/coder","route":"fast","model":{"base_url":"http://127.0.0.1:4720/router/anthropic","model":"deepseek-flash","key":"fka_x","door":"anthropic"},"environment":{"SHOP_DB":"invented"},"tools":{},"hosts":["api.github.com"]}"#,
        )
        .unwrap();
        assert!(run.model.via_router, "the agent path always goes through the router");
        assert_eq!(run.environment["SHOP_DB"], "invented");
        assert_eq!(grants_problem(&run.environment, &run.tools), None);
    }
}
