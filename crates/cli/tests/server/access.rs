//! Vault, models and profiles: what is kept, who may change it, and what a run or a launch gets.

use std::thread;
use std::time::Duration;

use serde_json::{Value, json};

use crate::client::{Answer, Folder, Server, VAULT_KEY, contains, everything, factkeep, run};
use crate::keys::origin;
use crate::people::sign_in;

const PROVIDER_KEY: &str = "sk-provider-not-in-any-answer-7f3a";
const PROVIDER_KEY_TWO: &str = "sk-second-provider-key-not-in-answers-44c1";
const GITHUB_TOKEN: &str = "ghp_github-token-not-in-answers-9d21";
const GITHUB_TOKEN_TWO: &str = "ghp_second-github-token-not-in-answers-0b77";
const SHOP_DB_SECRET: &str = "postgres://shop:secret-not-in-answers@db.example/orders";
const SHOP_BASE_URL_VALUE: &str = "shop.example";

/// A space with a manager (own key), a writer, a reader and an agent.
struct Space {
    server: Server,
    folder: Folder,
    ana: String,
    ben: String,
    reader: String,
    agent: String,
}

impl Space {
    fn new() -> Self {
        let folder = Folder::new();
        let ana = folder.key("acme", "people/ana", "manage").1;
        let ben = folder.key("acme", "people/ben", "work").1;
        let reader = folder.key("acme", "people/reader", "read").1;
        let agent = folder.key("acme", "agents/builder", "work").1;
        let server = folder.serve();
        Self { server, folder, ana, ben, reader, agent }
    }

    fn add(&self, body: Value) -> Value {
        self.server.post(&self.ana, "/v1/do/vault.add", &body).is(200).json()
    }

    fn act(&self, path: &str, body: Value) -> Answer {
        self.server.post(&self.ana, path, &body)
    }

    fn get(&self, path: &str) -> Answer {
        self.server.get_once(&self.ana, path)
    }

    fn vault(&self) -> Value {
        self.get("/v1/vault").is(200).json()
    }

    fn entry(&self, key: &str) -> Value {
        let vault = self.vault();
        vault["entries"]
            .as_array()
            .unwrap()
            .iter()
            .find(|one| one["key"] == key)
            .cloned()
            .unwrap_or(Value::Null)
    }

    fn agent_line(&self, agent: &str) -> Value {
        let all = self.server.post(&self.ana, "/v1/team/agents", &json!({})).is(200).json();
        all["agents"]
            .as_array()
            .unwrap()
            .iter()
            .find(|line| line["agent"] == agent)
            .cloned()
            .unwrap_or(Value::Null)
    }

    fn setup(&self, agent: &str) -> Value {
        self.get(&format!("/v1/agent/setup?agent={agent}")).is(200).json()
    }
}

/// The vault of a space with everything that a profile and a route need.
fn ready() -> Space {
    let space = Space::new();
    assert_eq!(
        space.add(json!({"kind": "model", "recipe": "deepseek", "value": PROVIDER_KEY}))["key"],
        "deepseek"
    );
    assert_eq!(
        space.add(json!({"kind": "service", "recipe": "github", "value": GITHUB_TOKEN}))["key"],
        "github"
    );
    assert_eq!(
        space.add(
            json!({"kind": "secret", "name": "SHOP_DB", "value": SHOP_DB_SECRET, "hosts": ["db.example"]})
        )["key"],
        "shop-db"
    );
    assert_eq!(
        space.add(json!({"kind": "value", "name": "SHOP_BASE_URL", "value": SHOP_BASE_URL_VALUE}))["key"],
        "shop-base-url"
    );
    assert_eq!(
        space.act(
            "/v1/do/route.add",
            json!({"name": "Fast", "door": "anthropic", "models": [{"provider": "deepseek", "model": "deepseek-flash"}]})
        )
        .is(200)
        .json()["key"],
        "fast"
    );
    assert_eq!(
        space
            .act(
                "/v1/do/profile.add",
                json!({"name": "Coder", "about": "Code and files for the shop", "route": "fast"})
            )
            .is(200)
            .json()["key"],
        "coder"
    );
    space
        .act(
            "/v1/do/profile.change",
            json!({
                "key": "coder", "name": "Coder", "about": "Code and files for the shop", "route": "fast",
                "grants": [
                    {"entry": "github", "how": "environment"},
                    {"entry": "shop-db", "how": "tools"},
                    {"entry": "shop-base-url", "how": "environment"}
                ],
                "hosts": ["github.com"]
            }),
        )
        .is(200);
    space.act("/v1/do/agent.profile.set", json!({"agent": "agents/builder", "profile": "coder"})).is(200);
    space
}

/// A server on the folder with a master key of its own, or none. Used for the refusals of a bad key.
fn server_with_key(folder: &Folder, key: Option<&str>) -> Server {
    let args = ["server", "run", folder.text(), "--listen", "127.0.0.1:0"];
    let mut command = factkeep(&args);
    match key {
        Some(key) => {
            command.env("FACTKEEP_VAULT_KEY", key);
        }
        None => {
            command.env_remove("FACTKEEP_VAULT_KEY");
        }
    }
    Server::run(command)
}

fn leak_secrets(vault: &Space) {
    let vault = vault.vault();
    let text = vault.to_string();
    for secret in [PROVIDER_KEY, GITHUB_TOKEN, SHOP_DB_SECRET] {
        assert!(!text.contains(secret), "a secret is in the vault answer: {text}");
    }
    assert!(text.contains(SHOP_BASE_URL_VALUE), "a manager sees a plain value");
}

/// Scenario: vault: A known service is added
/// Scenario: vault: A general secret and a value are added
/// Scenario: vault: A secret is never returned
/// Scenario: vault: A read-only person sees no value
/// Scenario: vault: A value is shown only to a manager
#[test]
fn the_vault_lists_known_services_and_general_entries_without_their_secrets() {
    let space = ready();
    leak_secrets(&space);

    let vault = space.vault();
    assert_eq!(vault["where"], "server");
    assert_eq!(vault["may_manage"], true);
    let github = space.entry("github");
    assert_eq!(github["kind"], "service");
    assert_eq!(github["name"], "GitHub");
    assert_eq!(github["recipe"], "github");
    assert_eq!(github["env"], "GITHUB_TOKEN");
    assert_eq!(github["hosts"], json!(["api.github.com"]));
    assert_eq!(github["status"], "saved");
    assert_eq!(github["profiles"], json!(["Coder"]));
    assert!(github.get("value").is_none(), "a secret has no value in an answer");

    let secret = space.entry("shop-db");
    assert_eq!((secret["kind"].as_str(), secret["env"].as_str()), (Some("secret"), Some("SHOP_DB")));
    assert_eq!(secret["status"], "saved");
    assert!(secret.get("value").is_none());

    let value = space.entry("shop-base-url");
    assert_eq!(value["kind"], "value");
    assert_eq!(value["env"], "SHOP_BASE_URL");
    assert_eq!(value["value"], SHOP_BASE_URL_VALUE);

    // A model provider says which profiles use it through their routes.
    let deepseek = space.entry("deepseek");
    assert_eq!(deepseek["kind"], "model");
    assert_eq!(deepseek["status"], "saved");
    assert_eq!(deepseek["profiles"], json!(["Coder"]));
    assert_eq!(deepseek["protocol"], "anthropic");
    assert_eq!(deepseek["base_url"], "https://api.deepseek.com/anthropic");

    // The recipes that the add dialog offers come with the vault.
    let providers: Vec<&str> = vault["recipes"]["providers"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|one| one["key"].as_str())
        .collect();
    for name in ["deepseek", "anthropic", "openai", "openrouter", "custom"] {
        assert!(providers.contains(&name), "{name} is not among {providers:?}");
    }
    let services: Vec<&str> = vault["recipes"]["services"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|one| one["key"].as_str())
        .collect();
    for name in ["github", "stripe", "slack", "notion", "postgres"] {
        assert!(services.contains(&name), "{name} is not among {services:?}");
    }

    // A reader sees the entries and their grants, and no value.
    let seen = space.server.get_once(&space.reader, "/v1/vault").is(200).json();
    assert_eq!(seen["may_manage"], false);
    let value = seen["entries"].as_array().unwrap().iter().find(|one| one["key"] == "shop-base-url").unwrap();
    assert!(value.get("value").is_none(), "a reader sees no value: {value}");
    for secret in [PROVIDER_KEY, GITHUB_TOKEN, SHOP_DB_SECRET, SHOP_BASE_URL_VALUE] {
        assert!(!seen.to_string().contains(secret), "a reader sees no value: {}", seen);
    }
    assert_eq!(seen["entries"].as_array().unwrap().len(), 4);

    // Models and profiles answer to a reader too, and carry no secret.
    let models = space.server.get_once(&space.reader, "/v1/models").is(200).json();
    assert_eq!(models["router"], "local");
    assert_eq!(models["may_manage"], false);
    let route = &models["routes"][0];
    assert_eq!((route["key"].as_str(), route["door"].as_str()), (Some("fast"), Some("anthropic")));
    assert_eq!(route["models"][0]["provider"], "deepseek");
    assert_eq!(route["models"][0]["provider_name"], "DeepSeek");
    assert_eq!(route["models"][0]["model"], "deepseek-flash");
    assert_eq!(route["profiles"], json!(["Coder"]));
    let provider =
        models["providers"].as_array().unwrap().iter().find(|one| one["key"] == "deepseek").unwrap();
    assert_eq!(provider["status"], "saved");
    assert_eq!(models["usage"]["tokens"], 0);
    assert_eq!(models["usage"]["calls"], 0);
    for secret in [PROVIDER_KEY, GITHUB_TOKEN, SHOP_DB_SECRET] {
        assert!(!models.to_string().contains(secret), "a secret is in the models answer");
    }

    let profiles = space.server.get_once(&space.reader, "/v1/profiles").is(200).json();
    assert_eq!(profiles["may_manage"], false);
    let coder = profiles["profiles"].as_array().unwrap().iter().find(|one| one["key"] == "coder").unwrap();
    assert_eq!(coder["name"], "Coder");
    assert_eq!(coder["about"], "Code and files for the shop");
    assert_eq!(coder["route"]["key"], "fast");
    assert_eq!(coder["is_default"], false);
    assert_eq!(coder["key_ready"], true);
    assert_eq!(coder["agents"], json!(["agents/builder"]));
    let grant = coder["grants"].as_array().unwrap().iter().find(|one| one["entry"] == "github").unwrap();
    assert_eq!(grant["name"], "GitHub");
    assert_eq!(grant["kind"], "service");
    assert_eq!(grant["env"], "GITHUB_TOKEN");
    assert_eq!(grant["how"], "environment");
    assert_eq!(grant["hosts"], json!(["api.github.com"]));
    let hosts: Vec<&str> = coder["hosts"].as_array().unwrap().iter().filter_map(|one| one.as_str()).collect();
    for host in ["github.com", "api.github.com", "db.example"] {
        assert!(hosts.contains(&host), "{host} is not in {hosts:?}");
    }
    let default =
        profiles["profiles"].as_array().unwrap().iter().find(|one| one["is_default"] == true).unwrap();
    assert_eq!(default["key"], "default");
    assert_eq!(default["name"], "Default");
    assert_eq!(default["key_ready"], false);
    assert!(default.get("route").is_none(), "Default has no route yet");
    for secret in [PROVIDER_KEY, GITHUB_TOKEN, SHOP_DB_SECRET, SHOP_BASE_URL_VALUE] {
        assert!(!profiles.to_string().contains(secret), "a secret is in the profiles answer");
    }
}

/// Scenario: vault: The vault is sealed at rest
#[test]
fn the_vault_and_a_backup_hold_no_secret_in_clear() {
    let space = ready();
    for (path, bytes) in everything(&space.folder.path) {
        for secret in [PROVIDER_KEY, GITHUB_TOKEN, SHOP_DB_SECRET] {
            assert!(!contains(&bytes, secret), "{path:?} holds a secret in clear");
        }
        assert!(!contains(&bytes, VAULT_KEY), "{path:?} holds the master key");
    }
    let to = space.folder.path.with_file_name("access-backup");
    let output = run(&["server", "backup", space.folder.text(), to.to_str().unwrap()]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let files = everything(&to);
    let names: Vec<String> = files
        .iter()
        .map(|(path, _)| path.strip_prefix(&to).unwrap().display().to_string().replace('\\', "/"))
        .collect();
    for wanted in ["vault.db", "workspaces/acme/settings.db", "workspaces/acme/facts.db", "keys.db"] {
        assert!(names.iter().any(|name| name == wanted), "{wanted} is not in the backup: {names:?}");
    }
    for (path, bytes) in &files {
        for secret in [PROVIDER_KEY, GITHUB_TOKEN, SHOP_DB_SECRET] {
            assert!(!contains(bytes, secret), "{path:?} holds a secret in clear in the backup");
        }
        assert!(!contains(bytes, VAULT_KEY), "{path:?} holds the master key in the backup");
        assert!(!contains(bytes, "dev.factkeep.vault"), "{path:?} names a Keychain item in the backup");
    }
}

/// Scenario: vault: A missing master key refuses with a clear message
/// Scenario: vault: A wrong key is reported, not hidden
#[test]
fn a_missing_or_wrong_master_key_is_a_clear_refusal_and_the_server_goes_on() {
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    {
        let server = server_with_key(&folder, Some("not-a-vault-key"));
        let vault = server.get_once(&ana, "/v1/vault");
        vault.refused(503, "vault_key");
        assert!(vault.text().contains("FACTKEEP_VAULT_KEY"), "{}", vault.text());
        assert!(vault.text().contains("64 hex digits"), "{}", vault.text());
        server
            .post(
                &ana,
                "/v1/do/vault.add",
                &json!({"kind": "service", "recipe": "github", "value": GITHUB_TOKEN}),
            )
            .refused(503, "vault_key");
        // The rest of the server still answers, and models reads metadata only.
        server.get_once(&ana, "/v1/me").is(200);
        server.get_once(&ana, "/v1/models").is(200);
    }
    // A vault sealed with one key cannot be read with another.
    let folder = Folder::new();
    let ana = folder.key("acme", "people/ana", "manage").1;
    {
        let server = folder.serve();
        server
            .post(
                &ana,
                "/v1/do/vault.add",
                &json!({"kind": "service", "recipe": "github", "value": GITHUB_TOKEN}),
            )
            .is(200);
    }
    let other = "f".repeat(64);
    let server = server_with_key(&folder, Some(&other));
    let vault = server.get_once(&ana, "/v1/vault");
    vault.refused(503, "vault_key");
    assert!(vault.text().contains("not the one that sealed"), "{}", vault.text());
    server.get_once(&ana, "/v1/me").is(200);
    server
        .post(&ana, "/v1/do/vault.replace", &json!({"key": "github", "value": GITHUB_TOKEN_TWO}))
        .refused(503, "vault_key");
}

/// Scenario: vault: A writer cannot change the vault
/// Scenario: vault: An agent cannot read the vault
#[test]
fn only_a_manager_changes_the_vault_and_agents_never_read_it() {
    let space = Space::new();
    let secret = "browser-secret-not-in-answers-5e1c";

    // A person who may work but not manage cannot add, replace or remove.
    for (path, body) in [
        ("/v1/do/vault.add", json!({"kind": "secret", "name": "SHOP_ONE", "value": secret})),
        ("/v1/do/vault.replace", json!({"key": "github", "value": secret})),
        ("/v1/do/vault.remove", json!({"key": "github"})),
    ] {
        space.server.post(&space.ben, path, &body).refused(403, "forbidden");
        space.server.post(&space.reader, path, &body).refused(403, "forbidden");
        space.server.post(&space.agent, path, &body).refused(403, "forbidden");
    }
    assert_eq!(space.get("/v1/vault").is(200).json()["entries"], json!([]));

    // A computer's login decides nothing either.
    let computer = space.server.post(&space.ana, "/v1/login/computer", &json!({})).is(200).json()["secret"]
        .as_str()
        .unwrap()
        .to_owned();
    space
        .server
        .post(&computer, "/v1/do/vault.add", &json!({"kind": "secret", "name": "SHOP_ONE", "value": secret}))
        .refused(403, "forbidden");

    // A browser session of the manager is own key enough.
    let cookie = sign_in(&space.server, &space.ana);
    let origin = origin(&space.server.address);
    let headers = [("Cookie", cookie.as_str()), origin[0], ("Content-Type", "application/json")];
    let body = json!({"kind": "secret", "name": "SHOP_ONE", "value": secret}).to_string();
    let made = space.server.ask("POST", "/v1/do/vault.add", &headers, body.as_bytes()).is(200);
    assert!(!made.text().contains(secret), "the answer echoes no secret: {}", made.text());
    assert!(space.entry("shop-one")["status"] == "saved");
    assert!(space.entry("shop-one")["value"].is_null(), "a secret has no value, not even for its manager");

    // An agent reads neither the vault, nor the models, nor the profiles.
    for path in ["/v1/vault", "/v1/models", "/v1/profiles", "/v1/launch?profile=default&program=claude"] {
        space.server.get_once(&space.agent, path).refused(403, "forbidden");
    }
    // A reader may read the vault but not change it.
    space.get("/v1/vault").is(200);
    space.server.get_once(&space.reader, "/v1/vault").is(200);
    space.server.get_once(&space.reader, "/v1/models").is(200);
    space.server.get_once(&space.reader, "/v1/profiles").is(200);
}

/// Scenario: vault: A manager changes a value
/// Scenario: vault: A secret is never returned
#[test]
fn a_wrong_field_is_named_and_no_secret_is_echoed_or_logged() {
    let space = ready();
    // A secret typed into the wrong shape is refused without echoing it.
    let answer = space.server.post(
        &space.ana,
        "/v1/do/vault.add",
        &json!({"kind": "secret", "name": "SHOP_BAD", "value": 987654321}),
    );
    answer.refused(400, "invalid");
    assert!(answer.text().contains("value"), "the field is named: {}", answer.text());
    assert!(!answer.text().contains("987654321"), "the value is not echoed: {}", answer.text());
    // A field the action does not take is refused by name.
    let extra = space.server.post(
        &space.ana,
        "/v1/do/vault.add",
        &json!({"kind": "secret", "name": "SHOP_BAD", "value": "x-not-in-answers", "nope": 1}),
    );
    extra.refused(400, "invalid");
    assert!(extra.text().contains("nope"), "{}", extra.text());
    assert!(!extra.text().contains("x-not-in-answers"));
    // The secret is not in the vault database, the answers or the log.
    thread::sleep(Duration::from_millis(150));
    let log = space.server.log.lock().unwrap().join("\n");
    for secret in [PROVIDER_KEY, GITHUB_TOKEN, SHOP_DB_SECRET] {
        assert!(!log.contains(secret), "the log holds a secret: {log}");
        assert!(!space.vault().to_string().contains(secret));
    }
    for (path, bytes) in everything(&space.folder.path) {
        for secret in [PROVIDER_KEY, GITHUB_TOKEN, SHOP_DB_SECRET] {
            assert!(!contains(&bytes, secret), "{path:?} holds a secret in clear");
        }
    }
    // A rejected body wrote nothing.
    assert!(space.vault()["entries"].as_array().unwrap().iter().all(|one| one["key"] != "shop-bad"));
}

/// Scenario: vault: A used entry is not removed
/// Scenario: vault: An unused entry is removed
#[test]
fn a_used_entry_is_not_removed_and_an_unused_one_is() {
    let space = ready();
    let used = space.act("/v1/do/vault.remove", json!({"key": "github"}));
    used.refused(409, "conflict");
    assert!(used.text().contains("Coder"), "the answer names the profile: {}", used.text());
    // A provider used by a route is refused too, and names the route.
    let provider = space.act("/v1/do/vault.remove", json!({"key": "deepseek"}));
    provider.refused(409, "conflict");
    assert!(provider.text().contains("Fast"), "the answer names the route: {}", provider.text());

    let made =
        space.add(json!({"kind": "secret", "name": "UNUSED_ONE", "value": "unused-secret-not-in-answers"}));
    assert_eq!(made["key"], "unused-one");
    space.act("/v1/do/vault.remove", json!({"key": "unused-one"})).is(200);
    assert!(space.vault()["entries"].as_array().unwrap().iter().all(|one| one["key"] != "unused-one"));
    // Removing one that is gone is a clear refusal.
    space.act("/v1/do/vault.remove", json!({"key": "unused-one"})).refused(404, "not_found");
}

/// Scenario: model-router: A route is added
/// Scenario: model-router: A route mixes only its protocol
/// Scenario: model-router: A route change needs a yes for a new provider
/// Scenario: model-router: A provider route key
#[test]
fn routes_are_checked_against_their_providers_and_a_new_provider_needs_a_yes() {
    let space = ready();
    space.add(json!({"kind": "model", "recipe": "openai", "value": "openai-key-not-in-answers"}));
    space.add(json!({"kind": "model", "recipe": "anthropic", "value": "anthropic-key-not-in-answers"}));

    // A route of one door refuses a provider of the other protocol, and names it.
    let mixed = space.act(
        "/v1/do/route.add",
        json!({"name": "Mixed", "door": "anthropic", "models": [
            {"provider": "deepseek", "model": "deepseek-flash"},
            {"provider": "openai", "model": "gpt-5"}
        ]}),
    );
    mixed.refused(400, "invalid");
    assert!(mixed.text().contains("OpenAI"), "the provider is named: {}", mixed.text());
    // An unknown provider is refused.
    space
        .act(
            "/v1/do/route.add",
            json!({"name": "Ghost", "door": "anthropic", "models": [{"provider": "nobody", "model": "x"}]}),
        )
        .refused(400, "invalid");
    // A route needs 1 to 8 models, and a model has a name.
    space
        .act("/v1/do/route.add", json!({"name": "Empty", "door": "anthropic", "models": []}))
        .refused(400, "invalid");
    space
        .act("/v1/do/route.add", json!({"name": "Long", "door": "anthropic", "models": [{"provider": "deepseek", "model": "x".repeat(101)}]}))
        .refused(400, "invalid");
    // The name is taken.
    space
        .act("/v1/do/route.add", json!({"name": "Fast", "door": "anthropic", "models": [{"provider": "deepseek", "model": "deepseek-flash"}]}))
        .refused(409, "name_taken");

    // A new provider on a route that a profile uses needs a person's yes.
    let changed = space.act(
        "/v1/do/route.change",
        json!({"key": "fast", "name": "Fast", "door": "anthropic", "models": [
            {"provider": "deepseek", "model": "deepseek-flash"},
            {"provider": "anthropic", "model": "claude-sonnet"}
        ]}),
    );
    changed.refused(409, "needs_yes");
    assert!(changed.text().contains("Anthropic"), "{}", changed.text());
    assert!(changed.text().contains("Coder"), "{}", changed.text());
    // The same change with the yes is accepted, and keeps the order of the models.
    space
        .act(
            "/v1/do/route.change",
            json!({"key": "fast", "name": "Fast", "door": "anthropic", "allow": true, "models": [
                {"provider": "deepseek", "model": "deepseek-flash"},
                {"provider": "anthropic", "model": "claude-sonnet"}
            ]}),
        )
        .is(200);
    let models = space.get("/v1/models").is(200).json();
    let route = models["routes"].as_array().unwrap().iter().find(|one| one["key"] == "fast").unwrap();
    let names: Vec<&str> =
        route["models"].as_array().unwrap().iter().filter_map(|one| one["provider"].as_str()).collect();
    assert_eq!(names, ["deepseek", "anthropic"]);
    // A route that a profile uses cannot be removed.
    let removed = space.act("/v1/do/route.remove", json!({"key": "fast"}));
    removed.refused(409, "conflict");
    assert!(removed.text().contains("Coder"), "{}", removed.text());

    // A provider without a saved key may be stored in a route, and a run that would use it says so.
    let not_set = space.add(json!({"kind": "model", "recipe": "openrouter"}));
    assert_eq!(not_set["key"], "openrouter");
    assert_eq!(space.entry("openrouter")["status"], "not_set");
    space
        .act("/v1/do/route.add", json!({"name": "Slow", "door": "openai", "models": [{"provider": "openrouter", "model": "any-model"}]}))
        .is(200);
    space.act("/v1/do/profile.add", json!({"name": "Slow", "route": "slow"})).is(200);
    let launch =
        space.server.post(&space.ana, "/v1/ask/launch", &json!({"profile": "slow", "program": "codex"}));
    launch.refused(503, "not_ready");
    assert!(launch.text().contains("OpenRouter"), "the provider is named: {}", launch.text());
    assert!(launch.text().contains("no saved key"), "{}", launch.text());
}

/// Scenario: agent-profiles: A new agent gets Default
/// Scenario: agent-profiles: An agent is given a profile
/// Scenario: agent-profiles: A used profile is not removed
/// Scenario: agent-profiles: A profile grants a service in the environment
/// Scenario: agent-profiles: A tools-only secret stays out of the agent
/// Scenario: agent-profiles: A reserved env name is refused
/// Scenario: agent-profiles: A host of a model provider is not granted
/// Scenario: agent-profiles: A removed grant applies at the next start
/// Scenario: agent-profiles: The agent page shows its profile
#[test]
fn profiles_grants_hosts_and_assignments_are_checked() {
    let space = Space::new();
    // A new agent gets Default, on its line and in its setup.
    assert_eq!(space.agent_line("agents/builder")["profile"], "default");
    assert_eq!(space.agent_line("agents/builder")["profile_name"], "Default");
    assert_eq!(space.setup("agents/builder")["profile"], "default");
    assert_eq!(space.setup("agents/builder")["profile_name"], "Default");

    // A general secret whose name the computer keeps is refused.
    for name in ["PATH", "FACTKEEP_KEY", "ANTHROPIC_AUTH_TOKEN", "OPENAI_API_KEY"] {
        let answer =
            space.act("/v1/do/vault.add", json!({"kind": "secret", "name": name, "value": "not-in-answers"}));
        answer.refused(400, "invalid");
        assert!(answer.text().contains("name"), "the field is named: {}", answer.text());
    }

    space.add(json!({"kind": "model", "recipe": "deepseek", "value": PROVIDER_KEY}));
    space.add(json!({"kind": "service", "recipe": "github", "value": GITHUB_TOKEN}));
    space.add(json!({"kind": "secret", "name": "SHOP_DB", "value": SHOP_DB_SECRET}));
    space.add(json!({"kind": "value", "name": "SHOP_BASE_URL", "value": SHOP_BASE_URL_VALUE}));
    space
        .act("/v1/do/route.add", json!({"name": "Fast", "door": "anthropic", "models": [{"provider": "deepseek", "model": "deepseek-flash"}]}))
        .is(200);
    space.act("/v1/do/profile.add", json!({"name": "Coder", "about": "For code", "route": "fast"})).is(200);
    // A model provider is chosen by the route and cannot be granted.
    let provider_grant = space.act(
        "/v1/do/profile.change",
        json!({"key": "coder", "name": "Coder", "about": "For code", "route": "fast",
               "grants": [{"entry": "deepseek", "how": "environment"}], "hosts": []}),
    );
    provider_grant.refused(400, "invalid");
    // A host where the route's provider lives cannot be a host of the profile.
    let host_taken = space.act(
        "/v1/do/profile.change",
        json!({"key": "coder", "name": "Coder", "about": "For code", "route": "fast",
               "grants": [], "hosts": ["api.deepseek.com"]}),
    );
    host_taken.refused(400, "invalid");
    assert!(host_taken.text().contains("api.deepseek.com"), "{}", host_taken.text());
    // A grant knows how it is given: environment or tools.
    space
        .act(
            "/v1/do/profile.change",
            json!({"key": "coder", "name": "Coder", "about": "For code", "route": "fast",
                   "grants": [{"entry": "github", "how": "through"}], "hosts": []}),
        )
        .refused(400, "invalid");

    space
        .act(
            "/v1/do/profile.change",
            json!({"key": "coder", "name": "Coder", "about": "For code", "route": "fast",
                   "grants": [
                       {"entry": "github", "how": "environment"},
                       {"entry": "shop-db", "how": "tools"},
                       {"entry": "shop-base-url", "how": "environment"}
                   ],
                   "hosts": ["github.com"]}),
        )
        .is(200);

    // The profile says what it grants, how, and which hosts it reaches.
    let profiles = space.get("/v1/profiles").is(200).json();
    let coder = profiles["profiles"].as_array().unwrap().iter().find(|one| one["key"] == "coder").unwrap();
    let grant = coder["grants"].as_array().unwrap().iter().find(|one| one["entry"] == "github").unwrap();
    assert_eq!(grant["env"], "GITHUB_TOKEN");
    assert_eq!(grant["how"], "environment");
    let hosts: Vec<&str> = coder["hosts"].as_array().unwrap().iter().filter_map(|one| one.as_str()).collect();
    assert!(hosts.contains(&"api.github.com"), "a known service adds its hosts: {hosts:?}");
    assert!(hosts.contains(&"github.com"), "{hosts:?}");
    assert_eq!(coder["key_ready"], true);

    // The runner gets the environment grants for the agent and the tools grants for its scripts.
    let run = space.server.post(&space.ana, "/v1/ask/runner", &json!({"agent": "agents/builder"}));
    run.refused(503, "not_ready"); // no assignment yet: Default has no route
    space.act("/v1/do/agent.profile.set", json!({"agent": "agents/builder", "profile": "coder"})).is(200);
    assert_eq!(space.agent_line("agents/builder")["profile"], "coder");
    assert_eq!(space.agent_line("agents/builder")["profile_name"], "Coder");
    assert_eq!(space.setup("agents/builder")["profile"], "coder");
    assert_eq!(space.setup("agents/builder")["profile_name"], "Coder");
    let profiles = space.get("/v1/profiles").is(200).json();
    let coder = profiles["profiles"].as_array().unwrap().iter().find(|one| one["key"] == "coder").unwrap();
    assert_eq!(coder["agents"], json!(["agents/builder"]));

    let run =
        space.server.post(&space.ana, "/v1/ask/runner", &json!({"agent": "agents/builder"})).is(200).json();
    assert_eq!(run["profile"], "coder");
    assert_eq!(run["environment"]["GITHUB_TOKEN"], GITHUB_TOKEN);
    assert_eq!(run["environment"]["SHOP_BASE_URL"], SHOP_BASE_URL_VALUE);
    assert!(
        run["environment"].get("SHOP_DB").is_none(),
        "a tools-only secret is not in the agent's environment: {run}"
    );
    assert_eq!(run["tools"]["SHOP_DB"], SHOP_DB_SECRET);
    assert!(!run.to_string().contains(PROVIDER_KEY), "no provider key is in a run: {run}");

    // A removed grant applies at the next start.
    space
        .act(
            "/v1/do/profile.change",
            json!({"key": "coder", "name": "Coder", "about": "For code", "route": "fast",
                   "grants": [{"entry": "shop-db", "how": "tools"}, {"entry": "shop-base-url", "how": "environment"}],
                   "hosts": []}),
        )
        .is(200);
    let run =
        space.server.post(&space.ana, "/v1/ask/runner", &json!({"agent": "agents/builder"})).is(200).json();
    assert!(run["environment"].get("GITHUB_TOKEN").is_none(), "the removed grant is gone: {run}");
    let hosts: Vec<&str> = run["hosts"].as_array().unwrap().iter().filter_map(|one| one.as_str()).collect();
    assert!(!hosts.contains(&"api.github.com"), "the removed service takes its host with it: {hosts:?}");

    // A profile that an agent uses cannot be removed, and Default never can.
    let used = space.act("/v1/do/profile.remove", json!({"key": "coder"}));
    used.refused(409, "conflict");
    assert!(used.text().contains("agents/builder"), "{}", used.text());
    space.act("/v1/do/profile.remove", json!({"key": "default"})).refused(409, "conflict");
    // An unknown agent or profile is refused.
    space
        .act("/v1/do/agent.profile.set", json!({"agent": "agents/nobody", "profile": "default"}))
        .refused(404, "not_found");
    space
        .act("/v1/do/agent.profile.set", json!({"agent": "agents/builder", "profile": "nobody"}))
        .refused(404, "not_found");
    // Assigning Default explicitly is clearing the assignment: the agent falls back to Default again.
    space.act("/v1/do/agent.profile.set", json!({"agent": "agents/builder", "profile": "default"})).is(200);
    assert_eq!(space.agent_line("agents/builder")["profile"], "default");
    assert_eq!(space.agent_line("agents/builder")["profile_name"], "Default");
    // Now the profile can be removed.
    space.act("/v1/do/profile.remove", json!({"key": "coder"})).is(200);
    space
        .act("/v1/do/profile.change", json!({"key": "default", "name": "Default", "about": "", "route": null, "grants": [], "hosts": []}))
        .is(200);
}

/// Scenario: agent-profiles: The runner resolves a profile at start
/// Scenario: agent-profiles: A window launch env carries the profile key, not the provider key
/// Scenario: agent-profiles: A preview has no values
/// Scenario: agent-profiles: Launch refuses an agent login
/// Scenario: agent-profiles: The launch warning says the wall is not there
/// Scenario: vault: A key is replaced
#[test]
fn a_run_and_a_launch_get_a_profile_token_and_never_a_provider_key() {
    let space = ready();
    let origin_url = format!("http://{}", space.server.address);

    // The runner resolves the profile at start.
    let run =
        space.server.post(&space.ana, "/v1/ask/runner", &json!({"agent": "agents/builder"})).is(200).json();
    assert_eq!(run["profile"], "coder");
    assert_eq!(run["route"], "fast");
    assert_eq!(run["model"]["door"], "anthropic");
    assert_eq!(run["model"]["model"], "deepseek-flash");
    assert_eq!(run["model"]["via_router"], true);
    assert_eq!(run["model"]["base_url"], format!("{origin_url}/router/anthropic"));
    let token = run["model"]["key"].as_str().unwrap();
    assert!(token.starts_with("fkp_"), "the model key is a profile token: {token}");
    assert_eq!(run["environment"]["GITHUB_TOKEN"], GITHUB_TOKEN);
    assert_eq!(run["environment"]["SHOP_BASE_URL"], SHOP_BASE_URL_VALUE);
    assert!(run["environment"].get("SHOP_DB").is_none());
    assert_eq!(run["tools"]["SHOP_DB"], SHOP_DB_SECRET);
    let hosts: Vec<&str> = run["hosts"].as_array().unwrap().iter().filter_map(|one| one.as_str()).collect();
    assert!(hosts.contains(&"api.github.com") && hosts.contains(&"github.com"), "{hosts:?}");
    assert!(!hosts.contains(&"api.deepseek.com"), "the provider host is never granted: {hosts:?}");
    assert!(!run.to_string().contains(PROVIDER_KEY), "no provider key is in a run: {run}");

    // A person or a computer logs in, not a browser and not an agent.
    let cookie = sign_in(&space.server, &space.ana);
    let origin_header = origin(&space.server.address);
    let browser_headers =
        [("Cookie", cookie.as_str()), origin_header[0], ("Content-Type", "application/json")];
    let body = json!({"agent": "agents/builder"}).to_string();
    space.server.ask("POST", "/v1/ask/runner", &browser_headers, body.as_bytes()).refused(403, "forbidden");
    space
        .server
        .post(&space.agent, "/v1/ask/runner", &json!({"agent": "agents/builder"}))
        .refused(403, "forbidden");
    let computer = space.server.post(&space.ana, "/v1/login/computer", &json!({})).is(200).json()["secret"]
        .as_str()
        .unwrap()
        .to_owned();
    space.server.post(&computer, "/v1/ask/runner", &json!({"agent": "agents/builder"})).is(200);

    // A window launch carries the profile token and the grants, and no provider key.
    let launch = space
        .server
        .post(&space.ana, "/v1/ask/launch", &json!({"profile": "coder", "program": "claude"}))
        .is(200);
    let launched = launch.json();
    let env: std::collections::BTreeMap<String, String> = launched["env"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| (one["name"].as_str().unwrap().to_owned(), one["value"].as_str().unwrap().to_owned()))
        .collect();
    assert_eq!(env["ANTHROPIC_BASE_URL"], format!("{origin_url}/router/anthropic"));
    let auth = env.get("ANTHROPIC_AUTH_TOKEN").unwrap_or_else(|| panic!("no auth token in {env:?}"));
    assert!(auth.starts_with("fkp_"), "the auth token is a profile token: {auth}");
    assert_eq!(env["GITHUB_TOKEN"], GITHUB_TOKEN);
    assert_eq!(env["SHOP_BASE_URL"], SHOP_BASE_URL_VALUE);
    assert!(!env.contains_key("SHOP_DB"), "a tools-only secret is not in a window's environment: {env:?}");
    assert!(!launch.text().contains(PROVIDER_KEY), "no provider key is in a launch: {}", launch.text());
    assert_eq!(launched["command"], "factkeep launch coder -- claude");
    assert!(launched["warning"].as_str().unwrap().contains("outside Factkeep's wall"));
    // The same profile has no OpenAI route for Codex.
    space
        .server
        .post(&space.ana, "/v1/ask/launch", &json!({"profile": "coder", "program": "codex"}))
        .refused(400, "invalid");
    // A browser cookie and an agent key cannot launch either.
    let launch_body = json!({"profile": "coder", "program": "claude"}).to_string();
    space
        .server
        .ask("POST", "/v1/ask/launch", &browser_headers, launch_body.as_bytes())
        .refused(403, "forbidden");
    space
        .server
        .post(&space.agent, "/v1/ask/launch", &json!({"profile": "coder", "program": "claude"}))
        .refused(403, "forbidden");

    // The preview names the environment and the command, and holds no value.
    let preview = space.get("/v1/launch?profile=coder&program=claude").is(200);
    let said = preview.json();
    assert_eq!(preview.text().matches("fkp_").count(), 0, "no token is in a preview");
    assert_eq!(said["profile"], "coder");
    assert_eq!(said["name"], "Coder");
    assert_eq!(said["program"], "claude");
    assert_eq!(said["program_name"], "Claude Code");
    assert_eq!(said["command"], "factkeep launch coder -- claude");
    assert_eq!(said["may_open"], false);
    let names: Vec<&str> =
        said["env"].as_array().unwrap().iter().filter_map(|one| one["name"].as_str()).collect();
    for wanted in ["ANTHROPIC_BASE_URL", "ANTHROPIC_AUTH_TOKEN", "GITHUB_TOKEN", "SHOP_BASE_URL"] {
        assert!(names.contains(&wanted), "{wanted} is not among {names:?}");
    }
    assert!(!names.contains(&"SHOP_DB"), "tools-only secret not in preview");
    for secret in [PROVIDER_KEY, GITHUB_TOKEN, SHOP_DB_SECRET, SHOP_BASE_URL_VALUE] {
        assert!(!preview.text().contains(secret), "a preview holds no value: {}", preview.text());
    }
    let why = said["why"].as_str().unwrap();
    assert!(why.contains("outside Factkeep's wall"), "{why}");
    assert!(why.contains("Provider keys stay in Factkeep"), "{why}");
    assert!(why.contains("run on this Mac"), "{why}");
    // A reader may see the preview; an agent may not.
    space.server.get_once(&space.reader, "/v1/launch?profile=coder&program=claude").is(200);
    space.server.get_once(&space.agent, "/v1/launch?profile=coder&program=claude").refused(403, "forbidden");

    // A key is replaced: the next start uses the new one, and the old one is gone.
    space.act("/v1/do/vault.replace", json!({"key": "github", "value": GITHUB_TOKEN_TWO})).is(200);
    let launch = space
        .server
        .post(&space.ana, "/v1/ask/launch", &json!({"profile": "coder", "program": "claude"}))
        .is(200);
    assert!(launch.text().contains(GITHUB_TOKEN_TWO), "the new token is used at the next start");
    assert!(!launch.text().contains(GITHUB_TOKEN), "the old token is gone");
    // The old secret is not in the vault file in clear, and the new one is sealed.
    for (path, bytes) in everything(&space.folder.path) {
        assert!(!contains(&bytes, GITHUB_TOKEN_TWO), "{path:?} holds the new token in clear");
        assert!(!contains(&bytes, PROVIDER_KEY), "{path:?} holds a provider key in clear");
    }
}

/// Scenario: vault: A key is replaced
#[test]
fn an_empty_secret_takes_it_away_for_the_next_start() {
    let space = ready();
    space.act("/v1/do/vault.replace", json!({"key": "github", "value": ""})).is(200);
    assert_eq!(space.entry("github")["status"], "not_set");
    let launch =
        space.server.post(&space.ana, "/v1/ask/launch", &json!({"profile": "coder", "program": "claude"}));
    launch.refused(503, "not_ready");
    assert!(launch.text().contains("GitHub"), "the entry is named: {}", launch.text());
}

/// Scenario: vault: A key is replaced
#[test]
fn a_known_provider_and_service_can_be_added_again_to_replace_their_key() {
    let space = ready();
    // A second add of the same recipe replaces its secret and does not make another entry.
    assert_eq!(
        space.add(json!({"kind": "model", "recipe": "deepseek", "value": PROVIDER_KEY_TWO}))["key"],
        "deepseek"
    );
    let vault = space.vault();
    let deepseek: Vec<&Value> =
        vault["entries"].as_array().unwrap().iter().filter(|one| one["key"] == "deepseek").collect();
    assert_eq!(deepseek.len(), 1);
    assert_eq!(deepseek[0]["status"], "saved");
    assert!(!vault.to_string().contains(PROVIDER_KEY_TWO));
    // A custom provider gets its own key from its name, with its address and protocol.
    let custom = space.add(json!({
        "kind": "model", "recipe": "custom", "name": "Stand-in", "protocol": "anthropic",
        "base_url": "http://127.0.0.1:9876/v1", "value": "custom-key-not-in-answers"
    }));
    assert_eq!(custom["key"], "stand-in");
    let entry = space.entry("stand-in");
    assert_eq!(entry["recipe"], "custom");
    assert_eq!(entry["protocol"], "anthropic");
    assert_eq!(entry["base_url"], "http://127.0.0.1:9876/v1");
    assert_eq!(entry["status"], "saved");
    let models = space.get("/v1/models").is(200).json();
    let provider =
        models["providers"].as_array().unwrap().iter().find(|one| one["key"] == "stand-in").unwrap();
    assert_eq!(provider["recipe"], "custom");
    assert_eq!(provider["base_url"], "http://127.0.0.1:9876/v1");
    // A custom provider over http that is not this computer is refused.
    for address in ["http://api.example.com", "ftp://api.example.com", "https://api.example.com/a b"] {
        let answer = space.act(
            "/v1/do/vault.add",
            json!({"kind": "model", "recipe": "custom", "name": "Bad", "protocol": "anthropic",
                   "base_url": address, "value": "key"}),
        );
        answer.refused(400, "invalid");
    }
}
