# Secrets, models and profiles

## Why

The owner approved the concept in [docs/plans/secrets-models-and-profiles.md](../../../../docs/plans/secrets-models-and-profiles.md): one vault for the keys and values agents need, a small model router inside the server, and profiles that say what each agent gets. Today every agent repeats its model and key in `runner.toml`; the model is DeepSeek Flash only; a plugin's env stands in the same file; an agent in a window gets no profile, no environment and no model door; and there is no router to fall back or count. This change builds that first real pass on the desktop and on a server (self-hosted, and ready for the cloud's encrypted vault).

## What Changes

- **Vault.** A server-wide vault of known providers (DeepSeek, Anthropic, OpenAI, OpenRouter; GitHub, Stripe, Slack, Notion, Postgres), general secrets and plain values. Values are sealed at rest (login Keychain on a Mac desktop, a key file on a server), are never returned once saved, and are managed by a person who may manage the space. The settings screen has **Access → Vault**, **Models** and **Profiles**.
- **Models.** Model provider entries become routes with an Anthropic or OpenAI door and an ordered list of models; the router at `/router/anthropic/v1/messages` and `/router/openai/v1/chat/completions` adds the provider key, follows a route and falls back before a stream begins, and counts tokens per route, profile and agent. A profile key (an HMAC token for one profile, never a provider key) is what a window agent or the runner proxy presents.
- **Profiles.** A profile is one model route, grants (services, secrets and values, given as environment variables or only to tools) and hosts. Every agent has one (Default unless assigned); a manager assigns it. Removing a route or granting new destinations is a person's yes. Known HTTP services are given as environment or tools-only in this pass; through-Factkeep header injection needs TLS termination and is deferred.
- **Runner and agents.** The runner resolves the agent's profile at each start: model route through the router, environment grants to the agent, tools-only grants to its scripts, hosts to its wall. `runner setup` takes the profile path (no key questions) when a profile with a route exists, and keeps the legacy path for a `runner.toml` that already names a model and key. The runner proxy sends the profile key to the router. `factkeep launch <profile> -- claude|codex` starts a window agent with the profile's environment and a Factkeep model door; the web dialog shows the names, the warning and the command to copy, and never a value.
- **Legacy stays.** A `runner.toml` with `model`, `model_at` and `key` keeps the old direct-provider path and its tests; old servers and folders without the new files open and seed a Default profile.
- **Docs and tests.** `docs/agents-that-run.md`, `docs/deepagent.md`, `docs/settings.md`, `docs/limits.md`, `docs/people.md`, `docs/backup.md`, `docs/commands.md`, `CHANGELOG.md`; server, CLI, router and web tests; OpenAPI.

## Capabilities

### New Capabilities

- `vault`: the keys and values a server keeps, their presets, their sealed storage, and who may change them.
- `model-router`: model providers and routes, the two model doors, profile keys, fallback and usage.
- `agent-profiles`: what an agent gets from a profile, how the runner resolves it and how a window agent is launched with it.

### Modified Capabilities

None. The still-open `offer-built-in-agents` change owns the old `built-in-agents` promise; its `The questions`, `Where the key is` and `No key yet` scenarios are updated there for the profile path, while a legacy `runner.toml` keeps its old words.

## Impact

- **Where:** `crates/server` (a new `access` module and `router` module, new reads and actions in the API table, `vault.db` and per-space `settings.db`), `crates/team` (optional profile on an agent line), `crates/cli` (runner resolution, setup, proxy, `launch`), `web/app` (Access settings, agent profile, launch dialog), `crates/store-remote` (response-timeout options for the router), `crates/core` (usage/fallback rules), `docs/`, `docs/openapi.json`.
- **New direct dependencies:** `factkeep-server` gains `factkeep-store-remote` (for the outbound client) and an AEAD from `aws-lc-rs` (already compiled for TLS); `hmac` and `base64` are already in the workspace. No new crate and no contract type changes. Import boundaries follow `xtask/src/boundaries.rs`.
- **Not in this pass:** accounts, billing, hosted Factkeep models, cloud sync or a shared space vault (the server-side sealed vault is ready for them); TLS-intercepting header injection for known HTTP services; OAuth provider accounts, several accounts per provider, cross-protocol translation; a pricing table (usage counts tokens and calls; cost shows where a price is known); the desktop updater (its own pending change); a native Open button in the window (the dialog copies the command; the CLI opens it).
