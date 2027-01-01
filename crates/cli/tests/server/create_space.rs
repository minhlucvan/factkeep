//! The task of a new space: made plan first, handed over, planned and built in ordinary task and plan pages.

use serde_json::{Value, json};

use super::client::Answer;
use super::people::{HTML, sign_in};
use super::reads::look;
use super::spaces::Space;

const ADMIN: &str = "agents/admin";
const ONBOARDING: &str = "Set up this space";
const SOURCES: &str = "space-builds/b1/sources";
const CLAUDE: &str = "agents/claude";
const PROVIDER_KEY: &str = "sk-stage3-provider-secret-0123456789abcdefghijklmnop";

/// One action, as the person of the space.
fn act(space: &Space, path: &str, body: &Value) -> Answer {
    space.server.post(&space.key, path, body)
}

/// A key in a query value.
fn encoded(key: &str) -> String {
    key.replace('/', "%2F")
}

/// A file on the server, as a folder entry.
fn keep(space: &Space, text: &str) -> Value {
    let sha = factkeep_team::files::Hash::of(text.as_bytes()).to_string();
    let sent = space.server.with(&space.key, "PUT", &format!("/v1/files/{sha}"), text.as_bytes());
    assert!(matches!(sent.status, 200 | 201), "{sent:?}");
    json!({"sha256": sha, "size": text.len()})
}

/// A key of the new space's admin, which takes the task.
fn admin_key(space: &Space) -> String {
    space
        .server
        .post(&space.key, "/api/keys/add", &json!({"name": ADMIN, "role": "work"}))
        .is(200)
        .json()["secret"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// The person says yes to admin with one click: it is Built-in and ready.
fn approve_admin(space: &Space) {
    let how = space.server.get_once(&space.key, &format!("/v1/agent/setup?agent={ADMIN}")).is(200).json();
    act(space, "/v1/do/agent.begin", &json!({"agent": ADMIN, "saw": how["version"]})).is(200);
}

/// Makes the new space's onboarding task the way the app does: the files in the hidden area `space-builds/<id>/sources`,
/// `job.begin` plan first with the files as inputs, then `task.change` to admin.
fn begin_onboarding(space: &Space, text: &str, files: &[(&str, &str)]) -> Value {
    let folder: serde_json::Map<String, Value> =
        files.iter().map(|(path, words)| ((*path).to_owned(), keep(space, words))).collect();
    let push = json!({"artifacts": [{"key": SOURCES,
        "artifact": {"_artifact": {"title": "Files for Tea shop", "body": {"folder": folder}}}}]});
    space.server.post(&space.key, "/v1/team/push", &push).is(200);
    let job = act(
        space,
        "/v1/do/job.begin",
        &json!({"title": ONBOARDING, "text": text, "writing": true, "plan": true, "inputs": [SOURCES]}),
    )
    .is(200)
    .json();
    act(space, "/v1/do/task.change", &json!({"task": job["task"], "saw": job["version"], "for": ADMIN}))
        .is(200);
    job
}

/// The versions that are kept of one place.
fn kept_versions(space: &Space, key: &str) -> usize {
    let ask = json!({"keys": [key], "at": "latest"});
    space.server.post(&space.key, "/v1/store/history", &ask).is(200).json()["histories"][0]
        .as_array()
        .map_or(0, Vec::len)
}

/// The words of the person on the onboarding page: what they want and the files that came with it.
fn onboarding_text() -> String {
    [
        "# Set up this space",
        "",
        "## What I want",
        "",
        "Set up this space: a home page, the pages that matter here, and a plan first.",
        "",
        "## Files I brought",
        "",
        "- `Pricing.md` (15 bytes)",
        "- `Suppliers.md` (20 bytes)",
        "- `drafts/old.md` (23 bytes)",
        "",
        "Plan first. Do not write any page yet. After I approve the plan, build the space in this space.",
        "",
    ]
    .join("\n")
}

/// The hidden files of the new space: one folder artifact under `space-builds/<id>/sources`.
fn push_sources(space: &Space, files: &[(&str, &str)]) {
    let folder: serde_json::Map<String, Value> =
        files.iter().map(|(path, words)| ((*path).to_owned(), keep(space, words))).collect();
    let push = json!({"artifacts": [{"key": SOURCES,
        "artifact": {"_artifact": {"title": "Files for Tea shop", "body": {"folder": folder}}}}]});
    space.server.post(&space.key, "/v1/team/push", &push).is(200);
}

/// The plan-first onboarding task, for nobody yet and not handed over.
fn begin_task(space: &Space, text: &str) -> Value {
    act(
        space,
        "/v1/do/job.begin",
        &json!({"title": ONBOARDING, "text": text, "writing": true, "plan": true, "inputs": [SOURCES]}),
    )
    .is(200)
    .json()
}

/// Adds the fixed Claude window agent of a new space: the display name Claude, a short handbook and the chosen program.
fn add_claude(space: &Space, program: &str) {
    let folder = json!({
        "AGENTS.md": keep(space, "# Claude\n\n## Role\n\nSets up the new space from the prompt and the files.\n"),
        "agent.toml": keep(space, "place = \"writes\"\nwindow = true\n"),
    });
    let push = json!({"artifacts": [{"key": CLAUDE, "artifact": {"_artifact": {"title": "Claude", "body": {"folder": folder}}}}]});
    space.server.post(&space.key, "/v1/team/push", &push).is(200);
    let say = json!({"in": CLAUDE, "what": {"page": {"program": program}}});
    space.server.post(&space.key, "/v1/do/collection.change", &say).is(200);
}

/// Whether a text holds a run that looks like a secret: 32 or more letters, digits, dashes or underscores.
fn looks_like_a_secret(text: &str) -> bool {
    text.split(|one: char| !(one.is_ascii_alphanumeric() || one == '_' || one == '-'))
        .any(|run| run.len() >= 32)
}

/// Everything that must never be in a prompt or a task page.
fn holds_no_secret(text: &str, space: &Space) {
    for part in [PROVIDER_KEY, space.key.as_str(), "people/ana", "fk_"] {
        assert!(!text.contains(part), "it holds `{part}`: {text}");
    }
    assert!(!looks_like_a_secret(text), "it holds a run that looks like a secret: {text}");
}

/// The words of the person for the Claude path: what they want and the files that came with it.
fn claude_text() -> String {
    [
        "# Set up this space",
        "",
        "## What I want",
        "",
        "Keep prices at the top.",
        "",
        "## Files I brought",
        "",
        "- `Pricing.md` (15 bytes)",
        "- `Suppliers/Suppliers.md` (20 bytes)",
        "",
        "Plan first. Do not write any page yet. After I approve the plan, build the space in this space.",
        "",
    ]
    .join("\n")
}

/// Scenario: create-a-space: The task page is the normal task page in the new space
#[test]
fn the_task_page_is_the_normal_task_page_in_the_new_space() {
    let space = Space::start();
    approve_admin(&space);
    let files = [
        ("Pricing.md", "# Pricing\n\n2.10"),
        ("Suppliers.md", "# Suppliers\n\nA farm."),
        ("drafts/old.md", "# Old\n\nLeft out."),
    ];
    let job = begin_onboarding(&space, &onboarding_text(), &files);
    let task = job["task"].as_str().unwrap().to_owned();
    let page = job["page"]["key"].as_str().unwrap().to_owned();
    let version = job["page"]["version"].as_u64().unwrap();

    // The task page is an ordinary page of work: the task stands there, not handed over yet, with Hand over.
    let shown = look(&space.server, &space.key, &format!("page?key={}", encoded(&page))).is(200).json();
    let work = &shown["work"];
    assert_eq!((&work["task"]["key"], &work["task"]["title"]), (&json!(task), &json!(ONBOARDING)), "{shown}");
    assert_eq!((&work["writing"], &work["may_give"]), (&json!(true), &json!(true)), "{shown}");
    assert!(work.get("order").is_none(), "not handed over yet: {shown}");
    assert_eq!(work["task"]["for"], json!(ADMIN), "it belongs to admin: {shown}");
    // Its address is an ordinary page of the app, served like every other page of the space.
    let cookie = sign_in(&space.server, &space.key);
    let html = space
        .server
        .ask("GET", &format!("{}/pages/{page}", space.place), &[("Cookie", &cookie), HTML], b"")
        .is(200);
    assert!(html.text().contains("<meta name=\"answers\""), "{}", html.text());

    // The person hands it over plan first.
    act(&space, "/v1/do/task.give", &json!({"task": task, "saw": version, "plan": true})).is(200);
    let handed = look(&space.server, &space.key, &format!("page?key={}", encoded(&page))).is(200).json();
    assert_eq!(handed["work"]["order"]["by"], json!("people/ana"), "{handed}");

    // Admin writes a plan under the same task, in the ordinary plan page; the person says yes there.
    let admin = admin_key(&space);
    let claimed = space.server.tool(&admin, "claim", &json!({"task": task})).unwrap();
    assert_eq!(claimed["held"]["task"], json!(task), "{claimed}");
    let plan = "1. **Write the pricing page.** Turn the pricing note into a page.\n   - Writes: [Pricing](/pricing)\n";
    space.server.tool(&admin, "hold", &json!({"held": claimed["held"], "do": "plan", "text": plan})).unwrap();
    let job = look(&space.server, &space.key, &format!("job?task={}", encoded(&task))).is(200).json();
    assert_eq!(job["is"], json!("plan_waits"), "{job}");
    let plan_page = job["plan"]["page"]["key"].as_str().unwrap().to_owned();
    let ordinary =
        look(&space.server, &space.key, &format!("page?key={}", encoded(&plan_page))).is(200).json();
    assert_eq!(
        (&ordinary["job"]["task"], &ordinary["job"]["part"], &ordinary["job"]["is"]),
        (&json!(task), &json!("plan"), &json!("plan_waits")),
        "{ordinary}"
    );
    assert_eq!(ordinary["job"]["may_start"], json!(true), "{ordinary}");
    // There is no page of a build of the app's own: the task page and its plan are the pages of this work.
    let openapi = space.server.get_once(&space.key, "/v1/openapi.json").is(200).json();
    let paths: Vec<&String> = openapi["paths"].as_object().unwrap().keys().collect();
    assert!(paths.iter().all(|path| !path.contains("build") && !path.contains("create-space")), "{paths:?}");
    assert!(
        paths.iter().any(|path| *path == "/v1/do/plan.start"),
        "the plan is approved in the ordinary plan flow: {paths:?}"
    );
}

/// Scenario: create-a-space: The assistant builds the new space after the plan is approved
#[test]
fn the_assistant_builds_the_new_space_after_the_plan_is_approved() {
    let space = Space::start();
    approve_admin(&space);
    let files = [
        ("Pricing.md", "# Pricing\n\n2.10"),
        ("Suppliers.md", "# Suppliers\n\nA farm."),
        ("drafts/old.md", "# Old\n\nLeft out."),
    ];
    let job = begin_onboarding(&space, &onboarding_text(), &files);
    let task = job["task"].as_str().unwrap().to_owned();
    let version = job["page"]["version"].as_u64().unwrap();
    assert_eq!(kept_versions(&space, SOURCES), 1, "the files are one folder in the hidden area");

    // The person hands the task over plan first; admin writes its plan; the person says yes to the plan.
    act(&space, "/v1/do/task.give", &json!({"task": task, "saw": version, "plan": true})).is(200);
    let admin = admin_key(&space);
    let claimed = space.server.tool(&admin, "claim", &json!({"task": task})).unwrap();
    assert_eq!(claimed["held"]["task"], json!(task), "{claimed}");
    let plan = [
        "1. **Write the pages the files become.** Turn the pricing and supplier notes into pages.",
        "   - Writes: [Pricing](/pricing)",
        "   - Writes: [Suppliers](/suppliers)",
        "2. **Write the home page and what this space is for.**",
        "   - Writes: [Home](/home)",
        "   - Writes: [What this space is for](/what-this-space-is-for)",
        "",
    ]
    .join("\n");
    space.server.tool(&admin, "hold", &json!({"held": claimed["held"], "do": "plan", "text": plan})).unwrap();
    let planned = look(&space.server, &space.key, &format!("job?task={}", encoded(&task))).is(200).json();
    assert_eq!(planned["is"], json!("plan_waits"), "{planned}");
    // Nothing is built before the yes: the pages the plan names do not exist yet.
    for key in ["pricing", "home", "what-this-space-is-for"] {
        look(&space.server, &space.key, &format!("page?key={}", encoded(key))).is(404);
    }
    let yes = json!({"task": planned["task"], "saw": planned["plan"]["page"]["version"], "seal": planned["plan"]["seal"]});
    let started = act(&space, "/v1/do/plan.start", &yes).is(200).json();
    let steps: Vec<String> = started["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["key"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(steps.len(), 2, "{started}");

    // The assistant does its steps in the new space: it writes the pages the plan names, and leaves out what it left out.
    let pages = [
        ("pricing", "Pricing", "# Pricing\n\n2.10"),
        ("suppliers", "Suppliers", "# Suppliers\n\nA farm."),
        ("home", "Home", "# Welcome\n\nTea shop"),
        ("what-this-space-is-for", "What this space is for", "# What this space is for\n\nA tea shop."),
    ];
    let docs = |keys: &[&str]| -> Vec<Value> {
        keys.iter()
            .map(|key| {
                let (_, title, markdown) = pages.iter().find(|(name, _, _)| name == key).unwrap();
                json!({"key": key, "title": title, "markdown": markdown})
            })
            .collect()
    };
    let first = space.server.tool(&admin, "claim", &json!({"task": steps[0]})).unwrap()["held"].clone();
    space.server.tool(&admin, "push", &json!({"held": first, "done": true, "note": "Two pages.", "documents": docs(&["pricing", "suppliers"])})).unwrap();
    let second = space.server.tool(&admin, "claim", &json!({"task": steps[1]})).unwrap()["held"].clone();
    space.server.tool(&admin, "push", &json!({"held": second, "done": true, "note": "The home page.", "documents": docs(&["home", "what-this-space-is-for"])})).unwrap();

    // What an agent writes still waits for a person's yes; the person says yes to each page, and only then it stands.
    let today = look(&space.server, &space.key, "today").is(200).json();
    let list = today["yes"]["list"].as_array().cloned().unwrap_or_default();
    let waiting: Vec<String> =
        list.iter().filter_map(|one| one["place"].as_str().map(str::to_owned)).collect();
    for key in ["pricing", "suppliers", "home", "what-this-space-is-for"] {
        assert!(waiting.contains(&key.to_owned()), "{key} waits for a person's yes: {today}");
    }
    for one in list.iter().filter(|one| {
        matches!(one["place"].as_str(), Some("pricing" | "suppliers" | "home" | "what-this-space-is-for"))
    }) {
        let ask = json!({"key": one["key"], "saw": one["version"], "act": "approve", "place": one["place"]});
        space.server.post(&space.key, "/v1/team/review", &ask).is(200);
    }

    // The pages stand in the new space: the pages the plan names, the home page and the page about what it is for.
    for (key, title, markdown) in pages {
        let page = look(&space.server, &space.key, &format!("page?key={}", encoded(key))).is(200).json();
        assert_eq!(page["text"]["title"], json!(title), "{page}");
        assert_eq!(page["text"]["markdown"], json!(markdown), "{page}");
    }
    let listed = space.server.with(&space.key, "GET", "/api/pages", b"").is(200).json();
    let keys: Vec<String> = listed["places"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["key"].as_str().unwrap().to_owned())
        .collect();
    for key in ["pricing", "suppliers", "home", "what-this-space-is-for"] {
        assert!(keys.contains(&key.to_owned()), "{key} stands in the space: {listed}");
    }
    // The file that the plan left out is no page, and the hidden build area is no place of the list.
    look(&space.server, &space.key, &format!("page?key={}", encoded("drafts/old"))).is(404);
    assert!(
        keys.iter().all(|key| !key.starts_with("drafts") && !key.starts_with("space-builds")),
        "{listed}"
    );

    // The files that came with the task are unchanged: the assistant built from copies, and touched no source.
    assert_eq!(kept_versions(&space, SOURCES), 1, "the sources are the same one folder after the build");
    for (_, words) in files {
        let sha = factkeep_team::files::Hash::of(words.as_bytes()).to_string();
        let sent = space.server.with(&space.key, "GET", &format!("/v1/files/{sha}"), b"");
        assert_eq!(sent.status, 200, "the kept file {sha} is still here");
        assert_eq!(sent.text(), words, "the kept file still holds the same bytes");
    }
}

/// Scenario: create-a-space: A built-in start asks for the DeepSeek key only when none is saved
/// Scenario: create-a-space: No key is shown to a person and none is in the prompt or task
#[test]
fn the_new_space_asks_for_the_deepseek_key_only_when_none_is_saved() {
    let space = Space::start();
    let access = |space: &Space| {
        space.server.get_once(&space.key, &format!("/v1/agent/access?agent={ADMIN}")).is(200).json()
    };
    assert_eq!(access(&space)["key_ready"], json!(false), "a new space has no DeepSeek key yet");
    // Save a key in the server's Vault, as the key dialog does: the new space sees it, and it never comes back.
    let added = act(
        &space,
        "/v1/do/vault.add",
        &json!({"kind": "model", "recipe": "deepseek", "value": PROVIDER_KEY}),
    )
    .is(200);
    assert!(!added.text().contains(PROVIDER_KEY), "the key is never returned: {}", added.text());
    assert_eq!(access(&space)["key_ready"], json!(true), "the saved key is ready for the new space's admin");
    assert!(!access(&space).to_string().contains(PROVIDER_KEY), "the access read holds no key");
    // The key is not in the task page, the job or the log.
    let files = [("Pricing.md", "# Pricing\n\n2.10")];
    let job = begin_onboarding(&space, &onboarding_text(), &files);
    let task_page = job["page"]["key"].as_str().unwrap();
    let page = look(&space.server, &space.key, &format!("page?key={}", encoded(task_page))).is(200).json();
    assert!(!page.to_string().contains(PROVIDER_KEY), "no key in the task page");
    assert!(!job.to_string().contains(PROVIDER_KEY), "no key in the job");
    let logs = space.server.log.lock().unwrap().join("\n");
    assert!(!logs.contains(PROVIDER_KEY), "no key in the log");
    assert!(!logs.contains("fk_"), "no Factkeep key in the log");
}

/// Scenario: create-a-space: Claude gets the prompt and its task waits in To do
/// Scenario: create-a-space: Claude’s prompt names the space, task, prompt, files and how to join
/// Scenario: create-a-space: No key is shown to a person and none is in the prompt or task
#[test]
fn claude_gets_the_onboarding_task_and_a_prompt_that_joins_the_space() {
    let space = Space::start();
    act(&space, "/v1/do/vault.add", &json!({"kind": "model", "recipe": "deepseek", "value": PROVIDER_KEY}))
        .is(200);
    let files = [("Pricing.md", "# Pricing\n\n2.10"), ("Suppliers/Suppliers.md", "# Suppliers\n\nA farm.")];
    push_sources(&space, &files);
    let job = begin_task(&space, &claude_text());
    let task = job["task"].as_str().unwrap().to_owned();
    let page = job["page"]["key"].as_str().unwrap().to_owned();

    // The app adds the fixed Claude window agent, then the task is for it and handed over plan first at once.
    add_claude(&space, "claude-code");
    let setup = space.server.get_once(&space.key, &format!("/v1/agent/setup?agent={CLAUDE}")).is(200).json();
    assert_eq!((&setup["builtin"], &setup["approved"]), (&json!(false), &json!(null)), "{setup}");
    act(&space, "/v1/do/task.change", &json!({"task": task, "saw": job["version"], "for": CLAUDE})).is(200);
    act(&space, "/v1/do/task.give", &json!({"task": task, "saw": job["page"]["version"], "plan": true}))
        .is(200);
    // The click is the yes to the window agent, and then the prompt is asked for.
    act(&space, "/v1/do/agent.window", &json!({"agent": CLAUDE, "saw": setup["version"]})).is(200);
    let asked = act(&space, "/v1/do/agent.prompt", &json!({"agent": CLAUDE})).is(200).json();
    assert_eq!(
        (&asked["agent"], &asked["program"], &asked["desktop"], &asked["opened"]),
        (&json!(CLAUDE), &json!("claude-code"), &json!(false), &json!(false)),
        "{asked}"
    );
    let prompt = asked["prompt"].as_str().unwrap().to_owned();

    // The task page is the ordinary task page in the new space: it belongs to Claude, it is handed, it waits in To do.
    let shown = look(&space.server, &space.key, &format!("page?key={}", encoded(&page))).is(200).json();
    let work = &shown["work"];
    assert_eq!(&work["task"]["for"], &json!(CLAUDE), "{shown}");
    assert_eq!(&work["task"]["title"], &json!(ONBOARDING), "{shown}");
    assert_eq!(&work["task"]["is"], &json!("to_do"), "handed, and waiting for Claude: {shown}");
    assert_eq!(&work["order"]["by"], &json!("people/ana"), "the task is handed: {shown}");

    // The prompt names the space and its address, the task, the person's prompt and files, and how to join.
    let address = format!("http://{}{}", space.server.address, space.place);
    let login = format!("factkeep login {address} --as {CLAUDE}");
    for part in [
        "Seeds",
        address.as_str(),
        "agents/claude",
        login.as_str(),
        "code",
        "handbook",
        ONBOARDING,
        "Keep prices at the top.",
        "Pricing.md",
        "Suppliers/Suppliers.md",
    ] {
        assert!(prompt.contains(part), "no `{part}` in the prompt: {prompt}");
    }
    assert!(!prompt.contains("Ana"), "no person's name: {prompt}");
    holds_no_secret(&prompt, &space);
    // Nothing of the key is in the task page, the prompt or the log.
    assert!(!shown.to_string().contains(PROVIDER_KEY), "no key in the task page");
    assert!(!prompt.contains(PROVIDER_KEY), "no key in the prompt");
    let logs = space.server.log.lock().unwrap().join("\n");
    assert!(!logs.contains(PROVIDER_KEY), "no key in the log");
    assert!(!logs.contains("fk_"), "no Factkeep key in the log");
}

/// Scenario: create-a-space: A built-in that cannot start here says so and offers Claude
/// Scenario: create-a-space: Claude gets the prompt and its task waits in To do
#[test]
fn a_task_handed_to_admin_moves_to_claude_when_no_desktop_is_here() {
    let space = Space::start();
    let files = [("Pricing.md", "# Pricing\n\n2.10")];
    push_sources(&space, &files);
    let job = begin_task(&space, &claude_text());
    let task = job["task"].as_str().unwrap().to_owned();
    // Built-in: the task is for admin and handed plan first, but no desktop app is present.
    act(&space, "/v1/do/task.change", &json!({"task": task, "saw": job["version"], "for": ADMIN})).is(200);
    act(&space, "/v1/do/task.give", &json!({"task": task, "saw": job["page"]["version"], "plan": true}))
        .is(200);
    let setup = space.server.get_once(&space.key, &format!("/v1/agent/setup?agent={ADMIN}")).is(200).json();
    assert_eq!(setup["desktop"], json!(false), "no desktop app is present for the new space");
    // The app never claims admin started; offering Claude moves the same handed task to agents/claude.
    add_claude(&space, "claude-code");
    let line = look(&space.server, &space.key, &format!("task?task={}", encoded(&task))).is(200).json();
    act(&space, "/v1/do/task.change", &json!({"task": task, "saw": line["line"]["version"], "for": CLAUDE}))
        .is(200);
    let setup = space.server.get_once(&space.key, &format!("/v1/agent/setup?agent={CLAUDE}")).is(200).json();
    act(&space, "/v1/do/agent.window", &json!({"agent": CLAUDE, "saw": setup["version"]})).is(200);
    let asked = act(&space, "/v1/do/agent.prompt", &json!({"agent": CLAUDE})).is(200).json();
    let prompt = asked["prompt"].as_str().unwrap().to_owned();
    for part in [ONBOARDING, "Keep prices at the top.", "Pricing.md"] {
        assert!(prompt.contains(part), "no `{part}` in the prompt: {prompt}");
    }
    // Still the same one task, now for Claude and handed: it waits in To do.
    let page = look(
        &space.server,
        &space.key,
        &format!("page?key={}", encoded(job["page"]["key"].as_str().unwrap())),
    )
    .is(200)
    .json();
    assert_eq!(&page["work"]["task"]["for"], &json!(CLAUDE), "{page}");
    assert_eq!(&page["work"]["task"]["is"], &json!("to_do"), "{page}");
    assert_eq!(&page["work"]["order"]["by"], &json!("people/ana"), "{page}");
}
