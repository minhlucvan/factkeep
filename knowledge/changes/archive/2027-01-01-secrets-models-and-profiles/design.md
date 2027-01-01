# Design

This is the implementation contract for the first pass of [the plan](../../../../docs/plans/secrets-models-and-profiles.md). The mockups are in docs/plans/mockups/secrets-models-and-profiles/. The owner approved V1–V11; the places where this pass is narrower than the concept are listed at the end.

## What is built

| Piece | Where | Owner |
| --- | --- | --- |
| Vault, Models, Profiles storage and APIs, profile tokens, runner/launch resolution | crates/server/src/access/*, new api/reads/access.rs, api/actions/access.rs, rows in api/table.rs | vault-api |
| Router doors, provider calls, fallback, streaming, usage calls | crates/server/src/router/*, store-remote forward options, wiring by the lead | router |
| Settings → Access screens, profile assignment, launch dialog | web/app/access/*, web/app/settings, web/app/agents, web/client/shapes.ts | web-ui |
| Runner, setup, proxy, factkeep launch | crates/cli/src/runner/*, crates/cli/src/launch.rs, CLI args/help, tests | runner-cli |
| OpenSpec records, wiring, OpenAPI, docs, app build, verify, commit | repository | lead |

Files are owned as above during the build; the lead integrates and fixes compile errors across the seams. Nobody else edits another owner's files without the lead's word.

## Storage

- **Vault** (vault.db, server folder, server-wide): entries(key TEXT PK, kind TEXT, recipe TEXT NULL, name TEXT, env TEXT NULL, hosts TEXT NOT NULL DEFAULT '[]', value TEXT NULL, sealed BLOB NULL, created_at INTEGER, created_by TEXT, updated_at INTEGER, updated_by TEXT), meta(key TEXT PK, value TEXT) for the vault mode and key id. Secret kinds (model, service, secret) have sealed; value has plain value; every kind has metadata. Known recipes use key = recipe (deepseek, github, …), so a second add of the same recipe replaces its secret. Other entries get keys derived from their name (lowercase slug, unique with a numeric suffix).
- **Settings** (settings.db, per workspace): routes (key PK, name UNIQUE, door, models_json, updated_at, updated_by), profiles (key PK, name UNIQUE, about, route TEXT NULL, is_default INTEGER, hosts_json, updated_at, updated_by), grants (profile, entry, how, PRIMARY KEY(profile,entry)), assignments (agent PK, profile), usage (day, route, profile, agent, tokens_in, tokens_out, calls, PRIMARY KEY(day,route,profile,agent)).
- Both databases are created lazily when access is first read, so existing folders and tests that never touch Access are unchanged. Folder::add_workspace creates settings.db; Folder::backup copies both databases (the vault key file stays outside the backup, see below). Opening a newer format refuses as keys.db does.
- **Sealing**: secrets are sealed with an AEAD (aws-lc-rs CHACHA20_POLY1305 or AES_256_GCM, random nonce, AAD = kind + key + workspace/global) using a 32-byte master key. Master key resolution, in order: env FACTKEEP_VAULT_KEY (64 hex) for tests and explicit server config; on macOS, the login Keychain item service dev.factkeep.vault, account = the vault folder path (read with /usr/bin/security find-generic-password -w, created with security -i so the key is not in argv); otherwise a key file at FACTKEEP_VAULT_KEY_FILE or ~/.config/factkeep/vault.key, mode 0600, made on first use. The key is never in the server folder that backup copies. A missing or unreadable key makes vault reads and actions refuse with a clear message; other routes keep working. Tests set FACTKEEP_VAULT_KEY in the spawned server environment (add it to the CLI test harness crates/cli/tests/server/client.rs) so they never touch the real Keychain.
- Secret values never appear in responses after save, logs, refusals, errors, OpenAPI samples, vault.db plaintext, or a backup. A wrong-typed body must not echo a secret through Refused::invalid; secret-bearing actions parse with a guard that returns a fixed message (or only_says).
- AgentLine in crates/team/src/shapes/spaces.rs gets optional profile and profile_name; the server fills them from the assignment (or Default) in members::agents_of and offered::AgentSetup. A local (server-less) team leaves them None.

## JSON shapes (server → web; crates/server/src/access/ types, mirrored in web/client/shapes.ts)

    Recipe = { key, name, about, kind: "model"|"service", env?: string, hosts?: string[],
               protocol?: "anthropic"|"openai", base_url?: string, models?: string[], get_at?: string }
    VaultEntry = { key, name, kind: "model"|"service"|"secret"|"value", recipe?: string, env?: string,
                   hosts?: string[], protocol?: "anthropic"|"openai", base_url?: string,
                   status: "saved"|"not_set", value?: string /* only value, only manage */,
                   profiles: string[] /* profile names that use it */ }
    VaultView = { where: "keychain"|"server"|"account", may_manage: bool, entries: VaultEntry[],
                   recipes: { providers: Recipe[], services: Recipe[] } }
    RouteView = { key, name, door: "anthropic"|"openai", models: [{ provider, provider_name, model }], profiles: string[] }
    ProviderView = { key, name, recipe, status: "saved"|"not_set", models: string[] /* suggested */,
                     protocol?: string, base_url?: string }
    UsageView = { tokens: number, calls: number, by_route: [{ name, tokens, calls }], by_profile: [{ name, tokens, calls }] }
    ModelsView = { router: "local"|"server", may_manage: bool, routes: RouteView[], providers: ProviderView[], usage: UsageView }
    GrantView = { entry, name, kind: "service"|"secret"|"value", env: string, how: "environment"|"tools", hosts: string[] }
    ProfileView = { key, name, about, route?: RouteView, grants: GrantView[], hosts: string[] /* effective */,
                    agents: string[] /* assigned agent keys */, is_default: bool, key_ready: bool }
    ProfilesView = { may_manage: bool, profiles: ProfileView[] }
    ResolvedRun = { profile, route, model: { base_url, model, key, via_router: true, door }, environment: map,
                    tools: map, hosts: string[] }
    ResolvedLaunch = { env: [{ name, value }], command, warning?: string }
    LaunchPreview = { profile, name, program: "claude"|"codex", program_name, command,
                      env: [{ name, about }], may_open: bool, why?: string }

status is saved when a secret is present, not_set otherwise. profiles for a model entry = profiles whose route uses it; for a service/secret/value = profiles that grant it. ProfileView.hosts is the effective list: the profile's own hosts plus service recipe hosts of its grants. key_ready says the profile has a route whose providers all have a saved key and a door the program can use.

## API

All JSON routes are rows in crates/server/src/api/table.rs (so the OpenAPI description and the tests cover them). Reads are GET, actions are POST /v1/do/…. Access reads refuse agents (caller.key.is_agent() → forbidden) and return may_manage; values appear only for a manager in GET /v1/vault for kind: value. Mutations need Role::Manage and a person's own key (browser manage session or the manager's own key; computer and agent keys refused; add OnlyPeople if that is simplest).

| Method | Path | Who | Body / answer |
| --- | --- | --- | --- |
| GET | /v1/vault | Read (not agent) | VaultView |
| GET | /v1/models | Read (not agent) | ModelsView |
| GET | /v1/profiles | Read (not agent) | ProfilesView |
| POST | /v1/do/vault.add | Manage, person | {kind, recipe?, name?, value, hosts?, protocol?, base_url?} → {key} |
| POST | /v1/do/vault.replace | Manage, person | {key, value} → {key} |
| POST | /v1/do/vault.remove | Manage, person | {key}; refuses if used by a route or a grant, naming the users |
| POST | /v1/do/route.add | Manage, person | {name, door, models} → {key} |
| POST | /v1/do/route.change | Manage, person | {key, name, door, models, allow?: bool}; if the change adds a provider to a route that profiles use and allow is not true → refused needs_yes naming the providers; returns {key} |
| POST | /v1/do/route.remove | Manage, person | {key}; refuses if profiles use it |
| POST | /v1/do/profile.add | Manage, person | {name, about?, route?} → {key} (slug of the name) |
| POST | /v1/do/profile.change | Manage, person | {key, name, about, route: string or null, grants: [{entry, how}], hosts: [string]} — full replacement of those fields; returns {key} |
| POST | /v1/do/profile.remove | Manage, person | {key}; refuses Default or a profile agents use |
| POST | /v1/do/agent.profile.set | Manage, person | {agent, profile}; both must exist; setting "default" clears an explicit assignment |
| GET | /v1/launch?profile=KEY&program=claude (or codex) | Read | LaunchPreview; no values; may_open is false in this pass and why says the command is to be run on this Mac |
| POST | /v1/ask/runner | Any login that is neither a browser cookie nor an agent key | {agent} → ResolvedRun; a person or computer login only |
| POST | /v1/ask/launch | same as /v1/ask/runner | {profile, program} → ResolvedLaunch |

New error codes reuse Refused: invalid (400), not_found (404), forbidden (403), needs_yes (409, add to the table row's refusals if the code is new), used (409 or 400 with a clear message; prefer invalid/forbidden/needs_yes over a new code). Before adding a new status or code, check crates/server/src/refused.rs.

Route and profile keys are slugs: lowercase letters, digits and -, made from the name with a numeric suffix on collision. Recipes use their preset key. General secret/value keys are slugs of their name. Names: routes/profiles/secret env names are non-empty, at most 60 chars; env names match ^[A-Z_][A-Z0-9_]*$ and are not reserved (PATH, HOME, TMPDIR, FACTKEEP_*, ANTHROPIC_*, OPENAI_*, DEEPSEEK_*, proxy vars — the CLI refuses those at start as well). Hosts are lowercase hostnames (no scheme, path or port), at most 60 each, at most 20; a route's provider host may not be granted in a profile.

### Presets

| Providers | protocol | base URL | suggested models |
| --- | --- | --- | --- |
| deepseek | anthropic | https://api.deepseek.com/anthropic | deepseek-flash, deepseek-v4-pro |
| anthropic | anthropic | https://api.anthropic.com | claude-sonnet |
| openai | openai | https://api.openai.com/v1 | gpt-5 |
| openrouter | openai | https://openrouter.ai/api/v1 | (any) |
| custom (another provider) | the person chooses | the person gives an address; http only for a loopback address | (any) |

A **custom** model provider is added with `{kind: "model", name, protocol, base_url, value}` and no recipe (or recipe `custom`): its key is the slug of the name, its recipe is stored as `custom`, and `protocol` and `base_url` are stored with it and returned on `VaultEntry` and `ProviderView`. An `http` address is allowed only for loopback or localhost; every other address is `https`. This is how a server calls another compatible address and how the router tests use a loopback stand-in provider.

Services: github (GITHUB_TOKEN, host api.github.com), stripe (STRIPE_SECRET_KEY, api.stripe.com), slack (SLACK_BOT_TOKEN, slack.com), notion (NOTION_API_KEY, api.notion.com), postgres (DATABASE_URL, no host). A route uses one door and only providers of that protocol. A route has 1..8 models; a model name is 1..100 printable characters (the route chooses the model; a client's model is ignored).

### Profile tokens

ResolvedRun.model.key, ResolvedLaunch.env and every router call use an HMAC profile token, not a provider key. Token = fkp_ + base64url(JSON {w: workspace, p: profile, a?: agent, exp: unix seconds}) + . + base64url(HMAC-SHA256(key = HMAC-SHA256(master vault key, "factkeep profile token"), payload)). Lifetime 7 days; re-minted at each runner start and launch. plan_for_token(token, door) verifies the MAC and expiry, loads the workspace's current profile/route/settings and the provider entries from the vault, and returns attempts with provider keys; removing or changing a profile/route/grant or deleting a provider takes effect on the next request. fk_ access keys are refused on /router/*; profile tokens are refused on /v1/*.

## Router contract

crates/server/src/router/ owns the two doors. The lead adds the rows to table.rs (Needs::Nothing, Holds::Other, open handler) and wires Server::route_plan and Server::note_usage to the access module.

- POST /router/anthropic/v1/messages (Anthropic Messages) and POST /router/openai/v1/chat/completions (OpenAI Chat Completions), plus GET /router/openai/v1/models answering from the profile's route. Paths do not include the space: the profile token names the workspace.
- Auth: x-api-key: <token> or Authorization: Bearer <token>; the other header, cookies and fk_ keys are ignored or refused. Errors are protocol-shaped (Anthropic {type:"error",error:{type,message}}; OpenAI {error:{message,type,code}}), never echo keys or prompts.
- Per request: parse one JSON object (20 MB cap; do not use the 8 MB limit), resolve the plan (door must match the route; protocol-shaped 401/404 errors when not), then for each attempt in order: rewrite model to the attempt's model; call Forward::pass("POST", suffix, keeps, Some(body)) against the provider base URL with the provider key header (x-api-key for Anthropic-protocol providers, Authorization: Bearer for OpenAI-protocol); on transport error/timeout or status 401,402,403,408,409,425,429,5xx before a response begins, settle as failed and try the next; on 400,413,422 return the client error without fallback; once a 2xx begins, stream it and never fall back. No cap is enforced in the router in this pass (runner agents keep tokens_per_day in the proxy; window agents are uncapped on a free desktop and the docs say so).
- Streaming: bridge Forward's blocking Read body into an axum streaming body via an mpsc channel and a blocking pump (the news/line.rs Said pattern); do not buffer SSE to count usage. Add per-read/usage parsing for Anthropic (message_start/message_delta, message_stop) and OpenAI (usage/[DONE]) as the runner proxy's Counts does. Count tokens in/out and calls; call note_usage for the successful attempt (and count calls for failed attempts if simple). Forward needs a response-header timeout option (keep current defaults), the loopback rule for local providers, and a public way to see went_out; add what is needed in crates/store-remote/src/forward.rs. The server's own address may be loopback (desktop) or the self-hosted/cloud origin.
- Provider keys are added by the router; the agent never sees them. The router's log lines name the workspace, profile and route, never the token, key, prompt or bodies.

## Runner and launcher contract

- **Legacy is kept.** If runner.toml's agent entry has model, model_at and key, everything works exactly as today (direct provider, key in bundle env or Keychain, old tests). A partial triple is refused at parse. If all three are absent (new setups), the runner resolves the agent's profile through POST /v1/ask/runner with its computer/person login (not an agent key) at each start; Harnessed::of builds the proxy plan from ResolvedRun: model_at = model.base_url, model key = profile token, via_router (the proxy must allow the loopback/private router origin), model_name = the first route model, hosts = resolved hosts, and the agent environment/tools from environment/tools. session/set_config_option for the model is skipped in profile mode (the route replaces the harness's model choice); the runner proxy keeps asked::checked, its counting and tokens_per_day.
- **runner setup**: if the agent resolves a profile with a route (the same endpoint), ask the route's privacy sentence, the harness download and the daily limit (three questions), log the agent in, write rules::set_up without key/model/model_at and without removing the bundle's sha256; rules::set_up removes legacy model/key/env-key lines when migrating. If no profile resolves, keep the old four-question path (key prompt, old file) so old tests and a Mac with no vault still work. --json reports profile/route in the new path.
- **factkeep launch <profile> -- <program> [args…]** (program claude or codex, or an absolute path to a file of that name): refuses agents/sessions and a store without a server; uses the CLI login (person or computer); posts /v1/ask/launch and runs the program with the returned env after removing inherited provider/model/Factkeep variables (ANTHROPIC_API_KEY, ANTHROPIC_AUTH_TOKEN, ANTHROPIC_BASE_URL, OPENAI_API_KEY, OPENAI_BASE_URL, OPENAI_ORG_ID, DEEPSEEK_*, FACTKEEP_*, AI_AGENT, CLAUDECODE, CLAUDE_CODE_SESSION_ID), adding NO_PROXY for loopback; exec on Unix so the terminal attaches. --show prints the preview (names and command only, no values); --show --json gives LaunchPreview; --json without --show is refused. No secret is ever in argv or help output. docs/commands.md lists it (the documents check).
- **POST /v1/ask/runner and /v1/ask/launch**: Needs::Role(Role::Work) (as built) + handler refuses caller.in_browser and caller.key.is_agent(); a computer login of a person and a person's own key are allowed. /v1/ask/runner returns ResolvedRun where model.key is a profile token, never a provider key; environment/tools are the profile's grants only. /v1/ask/launch returns the full env for the program (model env + environment grants).
- **Web launch**: GET /v1/launch preview is secret-free; the dialog copies factkeep launch <profile-key> -- claude|codex; may_open is false in this pass. The agent page and New agent show/choose the profile; agent.profile.set assigns.

## Web contract

Add Access to the Settings window (vault, models, profiles) per the web-ui report: web/app/access/{index.ts,vault.tsx,add-service.tsx,models.tsx,profiles.tsx,launch.tsx,lines.ts,looks.ts,access.css} plus its tests. Reads use useAnswer with VAULT, MODELS, PROFILES, launchOf; actions use space.act and refresh those questions. The manager flag from the server (may_manage) gates writes; the server enforces. No secret is kept in useWords, storage, URL or toast; secret inputs are local component state cleared on close/save. The agent page (agents/its-settings.tsx, face.tsx) shows the profile and its route (from the profile list; line.profile_name); a manager can change it. agents/new-agent.tsx offers a profile. The launch dialog is access/launch.tsx; it shows env names and the warning, the command to copy, and no values. Update agents/set-up.tsx and setup.test.tsx copy only where the new profile path changes the words (keep old wording for the legacy path where it still applies).

## Tests and gates

- Server tests in crates/cli/tests/server/access.rs and router.rs (new modules in main.rs): vault seal/read/replace/remove, no value in responses/logs/DB plaintext/backup, roles, route/profile validation, V10 needs_yes, tokens (good, tampered, expired, wrong door, fk_ refused, removed profile), resolution/launch env, runner resolution auth (browser and agent refused), provider key never in a response, router fallback/stream/usage with a loopback stand-in upstream, GET /router/openai/v1/models, error sanitising, OpenAPI/described/shapes gates.
- Runner/CLI tests: pure unit tests for rules/proxy/launch env; integration launch.rs with a real server, fake claude/codex scripts and a fixture vault/route/profile; set_up.rs new profile path plus legacy path; boxed.rs legacy stays green and one profile-backed test if practical. Router/runner tests may use loopback stand-ins.
- Web tests: web/app/access/*.test.tsx, lines.test.ts, plus updates to agents/*.test.tsx and web/client/shapes.test.ts; pnpm --dir web run types, pnpm --dir web test, cargo xtask app.
- cargo xtask check (routes, boundaries, scenarios, notes, web rules), cargo xtask openapi regenerated, cargo xtask verify as a managed background job with output in verification.md, then commit on release/0.5 (no push/tag/release).

## Narrower than the concept in this pass

1. **Known services are environment or tools-only, not Through Factkeep.** Header injection on an arbitrary HTTPS host needs TLS termination in the wall proxy (a local CA trusted by the agent), which is its own change. The UI and API therefore accept how: environment or tools only; the mockups' Through Factkeep pill is the target, not this pass.
2. **No cloud accounts, hosted models, billing, cloud sync or shared space vault.** The vault is server-side and sealed, so a self-hosted or future cloud server can use it; the desktop's master key is in the login Keychain when available.
3. **No price table or cost.** Usage counts tokens and calls; Models shows tokens today. Prices arrive with the pricing table.
4. **No window-agent cap.** Runner agents keep tokens_per_day; a window agent launched with a profile is uncapped on a free desktop; the docs say so.
5. **No native Open button.** The dialog copies the command; factkeep launch runs the program. The desktop updater is the separate pending change.
6. **No OAuth, multiple accounts per provider, cross-protocol translation, key-ending UI, or grant-level approval history.** One key per provider; one route per profile; tokens expire after seven days and follow the current profile.

## What would reverse the choices

Through-Factkeep becomes worth it: add a local CA and header injection in the wall proxy (or a server service gateway) and allow how: through for service recipes. A cloud account layer arrives: scope the sealed vault by account, wrap the master key in the account KMS and add login/billing. The router proxy bridge proves fragile on a macOS version: replace the blocking ureq bridge with an async hyper/rustls client behind the same handlers. A window agent needs a hard cap: add a computer/account cap to the plan and enforce it in the router.
