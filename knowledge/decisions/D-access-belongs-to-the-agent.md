---
id: D-access-belongs-to-the-agent
type: decision
date: 2027-01-02
status: proposed
title: Access belongs to the agent; there are no named profiles
---

# Access belongs to the agent; there are no named profiles

## Decision

Owner comment C5 on the 0.5 onboarding walk: the Access area (Vault, Models, Profiles), the Profile row on an agent and the “In a window” setup were too complex; drop the profile concept.

- **No named profiles.** No Profiles page, no Default profile, no profile assignment, no Profile field or row on an agent. Settings → **Access** has two pages: **Vault** (provider keys, services, secrets and values, as before) and **Models** (one Default model, DeepSeek `deepseek-flash` unless a route is chosen; named routes under Another model).
- **What an agent may use lives on the agent.** Its page → **Settings → Model & access**: its model (the default or a route), its services and secrets (in its environment or only to its tools), and the hosts it may reach. One place per agent; no named bundle to create and assign. A manager changes it; other people read the lists without secret values.
- **The window way is one button on the agent.** The dialog lists the agent’s environment names and the command for that agent (`factkeep launch <agent> -- claude` or `-- codex`); no profile name.
- **The rules stay.** The provider key never reaches an agent: the router adds it. A tools-only secret never reaches the agent. Reserved environment names are refused. A host of a model provider is not granted. The Vault is never readable by an agent. Usage is counted by route and by agent. A removed model refuses at the next call; a removed or changed grant applies at the next start.
- **Existing spaces migrate losslessly.** Each agent gets its old profile’s route, grants and hosts; Default members follow the old Default route as the new default model and get Default’s grants and hosts; a named profile with no route gives no model, never a wider one.

## Why

- A profile is a second name for the same agent, and a second place to look. The owner asked for one simple place: what this agent may use, on this agent.
- The security model does not depend on the profile layer: it depends on the router adding the provider key, the wall, and the grant rules, all of which stay.
- Vault and Models are still needed: a shop’s key is not an agent’s right to use it; a route is not an agent’s job.

## What would reverse it

- Many agents need to share one set of grants and hosts and editing each becomes a burden; a reusable bundle could return as an option on top of the agent (never as the only way).
- A future hosted runner needs a named access object to move between environments; then it is a deployment concept, not a person-facing profile.
