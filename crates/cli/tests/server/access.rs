//! Vault, models and each agent's access: what is kept, who may change it, what a run or a launch gets, and how an old
//! space's profiles become each agent's own access.

use std::thread;
use std::time::Duration;

use rusqlite::Connection;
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

    fn access(&self, agent: &str) -> Value {
        self.get(&format!("/v1/agent/access?agent={agent}")).is(200).json()
    }

    fn set_access(&self, body: Value) -> Answer {
        self.act("/v1/do/agent.access.set", body)
    }
}

/// The vault of a space with everything that an agent and a route need, and one agent that has all of it.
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
    space
        .set_access(json!({
            "agent": "agents/builder",
            "model": "fast",
            "grants": [
                {"entry": "github", "how": "environment"},
                {"entry": "shop-db", "how": "tools"},
                {"entry": "shop-base-url", "how": "environment"}
            ],
            "hosts": ["github.com"]
        }))
        .is(200);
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
    assert_eq!(github["agents"], json!(["builder"]));
    assert!(github.get("value").is_none(), "a secret has no value in an answer");

    let secret = space.entry("shop-db");
    assert_eq!((secret["kind"].as_str(), secret["env"].as_str()), (Some("secret"), Some("SHOP_DB")));
    assert_eq!(secret["status"], "saved");
    assert_eq!(secret["agents"], json!(["builder"]));
    assert!(secret.get("value").is_none());

    let value = space.entry("shop-base-url");
    assert_eq!(value["kind"], "value");
    assert_eq!(value["env"], "SHOP_BASE_URL");
    assert_eq!(value["value"], SHOP_BASE_URL_VALUE);

    // A model provider says which agents use it through their model.
    let deepseek = space.entry("deepseek");
    assert_eq!(deepseek["kind"], "model");
    assert_eq!(deepseek["status"], "saved");
    assert_eq!(deepseek["agents"], json!(["builder"]));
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

    // A reader sees the entries and their users, and no value.
    let seen = space.server.get_once(&space.reader, "/v1/vault").is(200).json();
    assert_eq!(seen["may_manage"], false);
    let value = seen["entries"].as_array().unwrap().iter().find(|one| one["key"] == "shop-base-url").unwrap();
    assert!(value.get("value").is_none(), "a reader sees no value: {value}");
    for secret in [PROVIDER_KEY, GITHUB_TOKEN, SHOP_DB_SECRET, SHOP_BASE_URL_VALUE] {
        assert!(!seen.to_string().contains(secret), "a reader sees no value: {}", seen);
    }
    assert_eq!(seen["entries"].as_array().unwrap().len(), 4);

    // Models answers a reader too, and carries no secret.
    let models = space.server.get_once(&space.reader, "/v1/models").is(200).json();
    assert_eq!(models["router"], "local");
    assert_eq!(models["may_manage"], false);
    assert_eq!(models["default_model"]["key"], "default");
    assert_eq!(models["default_model"]["default"], true);
    assert_eq!(models["default_model"]["models"][0]["provider_name"], "DeepSeek");
    let route = &models["routes"][0];
    assert_eq!((route["key"].as_str(), route["door"].as_str()), (Some("fast"), Some("anthropic")));
    assert_eq!(route["models"][0]["provider"], "deepseek");
    assert_eq!(route["models"][0]["provider_name"], "DeepSeek");
    assert_eq!(route["models"][0]["model"], "deepseek-flash");
    assert_eq!(route["agents"], json!(["builder"]));
    assert_eq!(route["default"], false);
    let provider =
        models["providers"].as_array().unwrap().iter().find(|one| one["key"] == "deepseek").unwrap();
    assert_eq!(provider["status"], "saved");
    assert_eq!(models["usage"]["tokens"], 0);
    assert_eq!(models["usage"]["calls"], 0);
    for secret in [PROVIDER_KEY, GITHUB_TOKEN, SHOP_DB_SECRET] {
        assert!(!models.to_string().contains(secret), "a secret is in the models answer");
    }

    // The agent's access says its model, its grants and its hosts, and names no profile.
    let access = space.access("agents/builder");
    assert_eq!(access["agent"], "agents/builder");
    assert_eq!(access["name"], "builder");
    assert_eq!(access["may_manage"], true);
    assert_eq!(access["model"], "fast");
    assert_eq!(access["route"]["key"], "fast");
    assert_eq!(access["key_ready"], true);
    assert_eq!(access["default_model"]["key"], "default");
    let grant = access["grants"].as_array().unwrap().iter().find(|one| one["entry"] == "github").unwrap();
    assert_eq!(grant["name"], "GitHub");
    assert_eq!(grant["kind"], "service");
    assert_eq!(grant["env"], "GITHUB_TOKEN");
    assert_eq!(grant["how"], "environment");
    assert_eq!(grant["hosts"], json!(["api.github.com"]));
    let hosts: Vec<&str> =
        access["hosts"].as_array().unwrap().iter().filter_map(|one| one.as_str()).collect();
    for host in ["github.com", "api.github.com", "db.example"] {
        assert!(hosts.contains(&host), "{host} is not in {hosts:?}");
    }
    for secret in [PROVIDER_KEY, GITHUB_TOKEN, SHOP_DB_SECRET, SHOP_BASE_URL_VALUE] {
        assert!(!access.to_string().contains(secret), "a secret is in the access answer");
    }
    assert!(!access.to_string().to_lowercase().contains("profile"), "no profile is named: {access}");
    // A reader sees the same access, and may change nothing.
    let seen = space.server.get_once(&space.reader, "/v1/agent/access?agent=agents/builder").is(200).json();
    assert_eq!(seen["may_manage"], false);
    // The old profiles list is gone.
    assert_eq!(space.server.get_once(&space.ana, "/v1/profiles").status, 404);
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
/// Scenario: agent-profiles: Only managers change an agent's access
/// Scenario: agent-profiles: An agent cannot read its access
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

    // Only a manager changes an agent's access or the default model.
    for (who, path, body) in [
        (
            &space.ben,
            "/v1/do/agent.access.set",
            json!({"agent": "agents/builder", "model": "default", "grants": [], "hosts": []}),
        ),
        (
            &space.reader,
            "/v1/do/agent.access.set",
            json!({"agent": "agents/builder", "model": "default", "grants": [], "hosts": []}),
        ),
        (
            &space.agent,
            "/v1/do/agent.access.set",
            json!({"agent": "agents/builder", "model": "default", "grants": [], "hosts": []}),
        ),
        (&space.ben, "/v1/do/model.default.set", json!({"route": null})),
        (&space.agent, "/v1/do/model.default.set", json!({"route": null})),
        (
            &computer,
            "/v1/do/agent.access.set",
            json!({"agent": "agents/builder", "model": "default", "grants": [], "hosts": []}),
        ),
    ] {
        space.server.post(who, path, &body).refused(403, "forbidden");
    }

    // An agent reads neither the vault, nor the models, nor an agent's access, nor a launch preview.
    for path in [
        "/v1/vault",
        "/v1/models",
        "/v1/agent/access?agent=agents/builder",
        "/v1/launch?agent=agents/builder&program=claude",
    ] {
        space.server.get_once(&space.agent, path).refused(403, "forbidden");
    }
    // A reader may read them, and change nothing.
    space.get("/v1/vault").is(200);
    space.server.get_once(&space.reader, "/v1/vault").is(200);
    space.server.get_once(&space.reader, "/v1/models").is(200);
    space.server.get_once(&space.reader, "/v1/agent/access?agent=agents/builder").is(200);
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
    assert!(used.text().contains("builder"), "the answer names the agent: {}", used.text());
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
    // A route named Default gets another key, so an agent's model choice can never mistake it for the word.
    let reserved = space.act(
        "/v1/do/route.add",
        json!({"name": "Default", "door": "anthropic", "models": [{"provider": "deepseek", "model": "deepseek-flash"}]}),
    );
    assert_eq!(reserved.status, 200, "{}", reserved.text());
    assert_eq!(reserved.json()["key"], "default-2");

    // A new provider on a route that agents use needs a person's yes.
    let changed = space.act(
        "/v1/do/route.change",
        json!({"key": "fast", "name": "Fast", "door": "anthropic", "models": [
            {"provider": "deepseek", "model": "deepseek-flash"},
            {"provider": "anthropic", "model": "claude-sonnet"}
        ]}),
    );
    changed.refused(409, "needs_yes");
    assert!(changed.text().contains("Anthropic"), "{}", changed.text());
    assert!(changed.text().contains("builder"), "{}", changed.text());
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
    // A route that an agent uses cannot be removed.
    let removed = space.act("/v1/do/route.remove", json!({"key": "fast"}));
    removed.refused(409, "conflict");
    assert!(removed.text().contains("builder"), "{}", removed.text());

    // A provider without a saved key may be stored in a route, and a run that would use it says so.
    let not_set = space.add(json!({"kind": "model", "recipe": "openrouter"}));
    assert_eq!(not_set["key"], "openrouter");
    assert_eq!(space.entry("openrouter")["status"], "not_set");
    space
        .act("/v1/do/route.add", json!({"name": "Slow", "door": "openai", "models": [{"provider": "openrouter", "model": "any-model"}]}))
        .is(200);
    space.set_access(json!({"agent": "agents/builder", "model": "slow", "grants": [], "hosts": []})).is(200);
    let launch = space.server.post(
        &space.ana,
        "/v1/ask/launch",
        &json!({"agent": "agents/builder", "program": "codex"}),
    );
    launch.refused(503, "not_ready");
    assert!(launch.text().contains("OpenRouter"), "the provider is named: {}", launch.text());
    assert!(launch.text().contains("no saved key"), "{}", launch.text());
}

/// Scenario: agent-profiles: An agent uses the default model
/// Scenario: agent-profiles: An agent is given a model and grants
/// Scenario: agent-profiles: An agent is granted a service in the environment
/// Scenario: agent-profiles: A tools-only secret stays out of the agent
/// Scenario: agent-profiles: A reserved env name is refused
/// Scenario: agent-profiles: A host of a model provider is not granted
/// Scenario: agent-profiles: A removed grant applies at the next start
#[test]
fn agent_access_grants_hosts_and_the_default_model_are_checked() {
    let space = Space::new();
    // A new agent uses the default model, with no grants and no hosts.
    let fresh = space.access("agents/builder");
    assert_eq!(fresh["model"], "default");
    assert_eq!(fresh["default_model"]["key"], "default");
    assert_eq!(fresh["grants"], json!([]));
    assert_eq!(fresh["hosts"], json!([]));
    assert_eq!(fresh["key_ready"], false);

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
    // The default model can be a named route. Every agent that uses the default then follows it.
    space.act("/v1/do/model.default.set", json!({"route": "fast"})).is(200);
    let followed = space.access("agents/builder");
    assert_eq!(followed["model"], "default");
    assert_eq!(followed["route"]["key"], "fast");
    assert_eq!(followed["key_ready"], true);
    // A model provider is chosen as the agent's model and cannot be granted.
    let provider_grant = space.set_access(json!({
        "agent": "agents/builder", "model": "fast",
        "grants": [{"entry": "deepseek", "how": "environment"}], "hosts": []
    }));
    provider_grant.refused(400, "invalid");
    // A host where the route's provider lives cannot be a host of the agent.
    let host_taken = space.set_access(json!({
        "agent": "agents/builder", "model": "fast", "grants": [], "hosts": ["api.deepseek.com"]
    }));
    host_taken.refused(400, "invalid");
    assert!(host_taken.text().contains("api.deepseek.com"), "{}", host_taken.text());
    // A grant knows how it is given: environment or tools.
    space
        .set_access(json!({
            "agent": "agents/builder", "model": "fast",
            "grants": [{"entry": "github", "how": "through"}], "hosts": []
        }))
        .refused(400, "invalid");

    space
        .set_access(json!({
            "agent": "agents/builder", "model": "fast",
            "grants": [
                {"entry": "github", "how": "environment"},
                {"entry": "shop-db", "how": "tools"},
                {"entry": "shop-base-url", "how": "environment"}
            ],
            "hosts": ["github.com"]
        }))
        .is(200);

    // The agent's access says what it grants, how, and which hosts it reaches.
    let access = space.access("agents/builder");
    let grant = access["grants"].as_array().unwrap().iter().find(|one| one["entry"] == "github").unwrap();
    assert_eq!(grant["env"], "GITHUB_TOKEN");
    assert_eq!(grant["how"], "environment");
    let hosts: Vec<&str> =
        access["hosts"].as_array().unwrap().iter().filter_map(|one| one.as_str()).collect();
    assert!(hosts.contains(&"api.github.com"), "a known service adds its hosts: {hosts:?}");
    assert!(hosts.contains(&"github.com"), "{hosts:?}");
    assert_eq!(access["key_ready"], true);

    // The runner gets the environment grants for the agent and the tools grants for its scripts.
    let run =
        space.server.post(&space.ana, "/v1/ask/runner", &json!({"agent": "agents/builder"})).is(200).json();
    assert_eq!(run["agent"], "agents/builder");
    assert_eq!(run["route"], "fast");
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
        .set_access(json!({
            "agent": "agents/builder", "model": "fast",
            "grants": [{"entry": "shop-db", "how": "tools"}, {"entry": "shop-base-url", "how": "environment"}],
            "hosts": []
        }))
        .is(200);
    let run =
        space.server.post(&space.ana, "/v1/ask/runner", &json!({"agent": "agents/builder"})).is(200).json();
    assert!(run["environment"].get("GITHUB_TOKEN").is_none(), "the removed grant is gone: {run}");
    let hosts: Vec<&str> = run["hosts"].as_array().unwrap().iter().filter_map(|one| one.as_str()).collect();
    assert!(!hosts.contains(&"api.github.com"), "the removed service takes its host with it: {hosts:?}");

    // An agent can be given no model at all; then no run or launch is ready.
    space.set_access(json!({"agent": "agents/builder", "model": "none", "grants": [], "hosts": []})).is(200);
    let run = space.server.post(&space.ana, "/v1/ask/runner", &json!({"agent": "agents/builder"}));
    run.refused(503, "not_ready");
    assert!(run.text().contains("no model"), "{}", run.text());
    // An unknown agent or route is refused.
    space
        .set_access(json!({"agent": "agents/nobody", "model": "default", "grants": [], "hosts": []}))
        .refused(404, "not_found");
    space
        .set_access(json!({"agent": "agents/builder", "model": "nobody", "grants": [], "hosts": []}))
        .refused(404, "not_found");
    space.get("/v1/agent/access?agent=agents/nobody").refused(404, "not_found");
    space.act("/v1/do/model.default.set", json!({"route": "nobody"})).refused(404, "not_found");
}

/// Scenario: agent-profiles: The runner resolves an agent at start
/// Scenario: agent-profiles: A window launch env carries the agent token, not the provider key
/// Scenario: agent-profiles: A preview has no values
/// Scenario: agent-profiles: Launch refuses an agent login
/// Scenario: agent-profiles: The launch warning says the wall is not there
/// Scenario: vault: A key is replaced
#[test]
fn a_run_and_a_launch_get_an_agent_token_and_never_a_provider_key() {
    let space = ready();
    let origin_url = format!("http://{}", space.server.address);

    // The runner resolves the agent at start.
    let run =
        space.server.post(&space.ana, "/v1/ask/runner", &json!({"agent": "agents/builder"})).is(200).json();
    assert_eq!(run["agent"], "agents/builder");
    assert_eq!(run["route"], "fast");
    assert_eq!(run["model"]["door"], "anthropic");
    assert_eq!(run["model"]["model"], "deepseek-flash");
    assert_eq!(run["model"]["via_router"], true);
    assert_eq!(run["model"]["base_url"], format!("{origin_url}/router/anthropic"));
    let token = run["model"]["key"].as_str().unwrap();
    assert!(token.starts_with("fka_"), "the model key is an agent token: {token}");
    assert_eq!(run["environment"]["GITHUB_TOKEN"], GITHUB_TOKEN);
    assert_eq!(run["environment"]["SHOP_BASE_URL"], SHOP_BASE_URL_VALUE);
    assert!(run["environment"].get("SHOP_DB").is_none());
    assert_eq!(run["tools"]["SHOP_DB"], SHOP_DB_SECRET);
    let hosts: Vec<&str> = run["hosts"].as_array().unwrap().iter().filter_map(|one| one.as_str()).collect();
    assert!(hosts.contains(&"api.github.com") && hosts.contains(&"github.com"), "{hosts:?}");
    assert!(!hosts.contains(&"api.deepseek.com"), "the provider host is never granted: {hosts:?}");
    assert!(!run.to_string().contains(PROVIDER_KEY), "no provider key is in a run: {run}");
    assert!(!run.to_string().to_lowercase().contains("profile"), "no profile is named: {run}");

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

    // A window launch carries the agent token and the grants, and no provider key.
    let launch = space
        .server
        .post(&space.ana, "/v1/ask/launch", &json!({"agent": "agents/builder", "program": "claude"}))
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
    assert!(auth.starts_with("fka_"), "the auth token is an agent token: {auth}");
    assert_eq!(env["GITHUB_TOKEN"], GITHUB_TOKEN);
    assert_eq!(env["SHOP_BASE_URL"], SHOP_BASE_URL_VALUE);
    assert!(!env.contains_key("SHOP_DB"), "a tools-only secret is not in a window's environment: {env:?}");
    assert!(!launch.text().contains(PROVIDER_KEY), "no provider key is in a launch: {}", launch.text());
    assert_eq!(launched["command"], "factkeep launch builder -- claude");
    assert!(launched["warning"].as_str().unwrap().contains("outside Factkeep's wall"));
    assert!(!launch.text().to_lowercase().contains("profile"));
    // The same agent has no OpenAI model for Codex.
    space
        .server
        .post(&space.ana, "/v1/ask/launch", &json!({"agent": "agents/builder", "program": "codex"}))
        .refused(400, "invalid");
    // A browser cookie and an agent key cannot launch either.
    let launch_body = json!({"agent": "agents/builder", "program": "claude"}).to_string();
    space
        .server
        .ask("POST", "/v1/ask/launch", &browser_headers, launch_body.as_bytes())
        .refused(403, "forbidden");
    space
        .server
        .post(&space.agent, "/v1/ask/launch", &json!({"agent": "agents/builder", "program": "claude"}))
        .refused(403, "forbidden");

    // The preview names the environment and the command, and holds no value.
    let preview = space.get("/v1/launch?agent=agents/builder&program=claude").is(200);
    let said = preview.json();
    assert_eq!(preview.text().matches("fka_").count(), 0, "no token is in a preview");
    assert_eq!(said["agent"], "agents/builder");
    assert_eq!(said["name"], "builder");
    assert_eq!(said["program"], "claude");
    assert_eq!(said["program_name"], "Claude Code");
    assert_eq!(said["command"], "factkeep launch builder -- claude");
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
    assert!(!preview.text().to_lowercase().contains("profile"), "no profile is named: {}", preview.text());
    // A reader may see the preview; an agent may not.
    space.server.get_once(&space.reader, "/v1/launch?agent=agents/builder&program=claude").is(200);
    space
        .server
        .get_once(&space.agent, "/v1/launch?agent=agents/builder&program=claude")
        .refused(403, "forbidden");

    // A key is replaced: the next start uses the new one, and the old one is gone.
    space.act("/v1/do/vault.replace", json!({"key": "github", "value": GITHUB_TOKEN_TWO})).is(200);
    let launch = space
        .server
        .post(&space.ana, "/v1/ask/launch", &json!({"agent": "agents/builder", "program": "claude"}))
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
    let launch = space.server.post(
        &space.ana,
        "/v1/ask/launch",
        &json!({"agent": "agents/builder", "program": "claude"}),
    );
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

/// Scenario: agent-profiles: No named profile remains
#[test]
fn no_named_profile_remains_in_the_app_or_its_api() {
    let space = ready();
    for path in [
        "/v1/profiles",
        "/v1/do/profile.add",
        "/v1/do/profile.change",
        "/v1/do/profile.remove",
        "/v1/do/agent.profile.set",
    ] {
        let answer = if path == "/v1/profiles" {
            space.server.get_once(&space.ana, path)
        } else {
            space.server.post(
                &space.ana,
                path,
                &json!({"name": "Coder", "key": "coder", "agent": "agents/builder", "profile": "default"}),
            )
        };
        assert_eq!(answer.status, 404, "{path} answered: {}", answer.text());
    }
    let access = space.access("agents/builder");
    assert!(access.get("profile").is_none() && access.get("profile_name").is_none());
    assert!(!access.to_string().to_lowercase().contains("profile"), "a profile is named: {access}");
    let models = space.get("/v1/models").is(200).json();
    assert!(!models["routes"][0].to_string().to_lowercase().contains("profile"), "{models}");
    let agents = space.server.post(&space.ana, "/v1/team/agents", &json!({})).is(200).json();
    let line = agents["agents"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["agent"] == "agents/builder")
        .expect("no builder line");
    assert!(line.get("profile").is_none() && line.get("profile_name").is_none(), "{line}");
}

/// The old settings of one space: profiles, assignments, grants and usage as 0.5 kept them.
const OLD_SETTINGS: &str = r#"PRAGMA application_id = 0x466b7374;
PRAGMA user_version = 1;
CREATE TABLE routes (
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
INSERT INTO routes VALUES ('fast','Fast','anthropic','[{"provider":"deepseek","model":"deepseek-flash"}]',0,'server');
INSERT INTO routes VALUES ('slow','Slow','anthropic','[{"provider":"deepseek","model":"deepseek-v4-pro"}]',0,'server');
INSERT INTO profiles VALUES ('default','Default','','fast',1,'["default.example"]',0,'server');
INSERT INTO profiles VALUES ('coder','Coder','Code and GitHub.','slow',0,'["github.com"]',0,'server');
INSERT INTO profiles VALUES ('quiet','Quiet','No model.',NULL,0,'[]',0,'server');
INSERT INTO grants VALUES ('default','shop-base-url','environment');
INSERT INTO grants VALUES ('coder','github','environment');
INSERT INTO grants VALUES ('coder','shop-db','tools');
INSERT INTO grants VALUES ('quiet','github','tools');
INSERT INTO assignments VALUES ('agents/builder','coder');
INSERT INTO assignments VALUES ('agents/writer','quiet');
INSERT INTO usage VALUES ('2027-01-02','fast','coder','agents/builder',10,20,1);
"#;

/// Scenario: agent-profiles: An agent gets its old profile's model, grants and hosts
/// Scenario: agent-profiles: A member of Default gets Default's access
/// Scenario: agent-profiles: An agent whose old profile had no route keeps no model
#[test]
fn an_old_space_migrates_profiles_to_each_agents_own_access() {
    let space = Space::new();
    for (key, title) in
        [("agents/admin", "admin"), ("agents/builder", "builder"), ("agents/writer", "writer")]
    {
        space.server.write(&space.ana, key, &json!({"title": title}), "supported").is(200);
    }
    // The vault entries that the old profiles used.
    space.add(json!({"kind": "model", "recipe": "deepseek", "value": PROVIDER_KEY}));
    space.add(json!({"kind": "service", "recipe": "github", "value": GITHUB_TOKEN}));
    space.add(json!({"kind": "secret", "name": "SHOP_DB", "value": SHOP_DB_SECRET}));
    space.add(json!({"kind": "value", "name": "SHOP_BASE_URL", "value": SHOP_BASE_URL_VALUE}));
    // Write the old settings in place of the new file, as an upgrade finds them.
    let settings = space.folder.path.join("workspaces/acme/settings.db");
    let _ = std::fs::remove_file(&settings);
    let _ = std::fs::remove_file(settings.with_extension("db-wal"));
    let _ = std::fs::remove_file(settings.with_extension("db-shm"));
    {
        let connection = Connection::open(&settings).unwrap();
        connection.execute_batch(OLD_SETTINGS).unwrap();
    }

    // Every agent now has its own access; no named profile remains.
    let admin = space.access("agents/admin");
    assert_eq!(admin["model"], "default");
    assert_eq!(admin["default_model"]["key"], "fast");
    assert_eq!(admin["grants"][0]["entry"], "shop-base-url");
    assert_eq!(admin["grants"][0]["how"], "environment");
    assert_eq!(admin["hosts"], json!(["default.example"]));

    let builder = space.access("agents/builder");
    assert_eq!(builder["model"], "slow");
    assert_eq!(builder["route"]["name"], "Slow");
    let grants: Vec<(&str, &str)> = builder["grants"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| (one["entry"].as_str().unwrap(), one["how"].as_str().unwrap()))
        .collect();
    assert_eq!(grants, [("github", "environment"), ("shop-db", "tools")]);
    let hosts: Vec<&str> =
        builder["hosts"].as_array().unwrap().iter().filter_map(|one| one.as_str()).collect();
    for host in ["github.com", "api.github.com"] {
        assert!(hosts.contains(&host), "{host} is not in {hosts:?}");
    }

    // The quiet profile had no route: its agent keeps no model, and gains none.
    let writer = space.access("agents/writer");
    assert_eq!(writer["model"], "none");
    assert_eq!(writer["key_ready"], false);
    assert!(writer.get("route").is_none() || writer["route"].is_null(), "no route: {writer}");
    assert_eq!(writer["grants"][0]["entry"], "github");
    assert_eq!(writer["grants"][0]["how"], "tools");
    let run = space.server.post(&space.ana, "/v1/ask/runner", &json!({"agent": "agents/writer"}));
    run.refused(503, "not_ready");
    assert!(run.text().contains("no model"), "{}", run.text());

    // The default model is the old Default route, and the named profiles are gone from the API.
    let models = space.get("/v1/models").is(200).json();
    assert_eq!(models["default_model"]["key"], "fast");
    assert_eq!(models["default_model"]["default"], true);
    let fast = models["routes"].as_array().unwrap().iter().find(|one| one["key"] == "fast").unwrap();
    assert_eq!(fast["agents"], json!(["admin"]));
    assert_eq!(fast["default"], true);
    let slow = models["routes"].as_array().unwrap().iter().find(|one| one["key"] == "slow").unwrap();
    assert_eq!(slow["agents"], json!(["builder"]));
    assert_eq!(space.server.get_once(&space.ana, "/v1/profiles").status, 404);
    assert_eq!(space.server.post(&space.ana, "/v1/do/profile.add", &json!({"name": "X"})).status, 404);
    // The vault names the agents that use each entry, and the default model's provider names the default model.
    assert_eq!(space.entry("github")["agents"], json!(["builder", "writer"]));
    assert_eq!(space.entry("deepseek")["agents"], json!(["admin", "builder"]));
    let remove = space.act("/v1/do/vault.remove", json!({"key": "github"}));
    remove.refused(409, "conflict");
    assert!(remove.text().contains("builder"), "{}", remove.text());

    // The runner of the migrated agent gets its route, its grants and its hosts, and no provider key.
    let run =
        space.server.post(&space.ana, "/v1/ask/runner", &json!({"agent": "agents/builder"})).is(200).json();
    assert_eq!(run["route"], "slow");
    assert_eq!(run["model"]["model"], "deepseek-v4-pro");
    assert_eq!(run["environment"]["GITHUB_TOKEN"], GITHUB_TOKEN);
    assert_eq!(run["tools"]["SHOP_DB"], SHOP_DB_SECRET);
    assert!(!run.to_string().contains(PROVIDER_KEY), "{run}");

    // The migration happens once: the next read is the same, and old tables stay gone.
    let again = space.access("agents/builder");
    assert_eq!(again["model"], "slow");
    let tables: Vec<String> = {
        let connection = Connection::open(&settings).unwrap();
        let mut query =
            connection.prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name").unwrap();
        let rows = query.query_map([], |row| row.get::<_, String>(0)).unwrap();
        rows.collect::<Result<Vec<_>, _>>().unwrap()
    };
    for gone in ["profiles", "assignments", "legacy_default", "legacy_default_grants"] {
        assert!(!tables.iter().any(|name| name == gone), "{gone} is still there: {tables:?}");
    }
    for kept in ["agent_access", "agent_grants", "routes", "space_model", "usage"] {
        assert!(tables.iter().any(|name| name == kept), "{kept} is missing: {tables:?}");
    }
}
