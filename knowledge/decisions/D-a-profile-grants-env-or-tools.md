---
id: D-a-profile-grants-env-or-tools
type: decision
date: 2027-01-01
status: superseded
title: A profile grants a service as an environment variable or only to tools, and never a host of a model provider
---

# A profile grants a service as an environment variable or only to tools, and never a host of a model provider

## Decision

**Superseded on 2 January 2027 by [D-access-belongs-to-the-agent](D-access-belongs-to-the-agent.md)** (owner comment C5; change `simplify-agent-access`): a grant now belongs to the agent (`Settings → Model & access`), not to a named profile; the rules below still hold. A service or value is given in the agent's environment or only to its tools, never a host of a model provider, and the provider key is added by the router.

The owner accepted this on 1 January 2027, with the change `secrets-models-and-profiles` (decisions V3, V6 and V7 of [the plan](../../docs/plans/secrets-models-and-profiles.md)).

- **A grant names one entry and one way.** A service, general secret or value is given either in the agent's environment (it can read it) or only to the agent's tool scripts. A model provider is never granted: its key is added by the router.
- **A known service is not added by Factkeep itself in this pass.** GitHub, Stripe, Slack and Notion reach an agent as `GITHUB_TOKEN` and the like, or only a tool sees them. Adding their header to the agent's calls needs TLS termination in the wall proxy, which is its own change.
- **A profile's hosts are its own and those of its service grants.** A host of a model provider in the profile's route is refused: the router is the only way to it.
- **Names that belong to the computer or to Factkeep are refused.** `PATH`, `HOME`, `TMPDIR`, the proxy variables and anything starting with `FACTKEEP_`, `ANTHROPIC_`, `OPENAI_` or `DEEPSEEK_` cannot be granted.
- **A profile never widens the limits of the computer.** `tokens_per_day`, `memory_mb`, `disk_mb`, `hours` and `per_day` stand in `runner.toml`; a removed grant or a changed route applies at the next start or call.
- **An agent gets Default or its own profile; a used profile is not removed.** An agent's page and setup show its profile, and a person who looks after the space changes it.

## Why

- The owner asked for one profile per agent that says what it may use, without putting a key in its files or environment (V3, V6).
- An environment variable is readable by the agent and by everything that runs behind its wall; a tools-only grant is narrower for a secret that only a tool script needs.
- The limits of the computer are the machine's, not a page's (V7). A profile that could raise them would be a way around the wall.
- A model provider's key never reaching an agent also means the agent never needs its host to call the model.

## What would reverse it

- Through Factkeep becomes worth its cost: a local CA and header injection in the wall proxy, or a server service gateway. Then `through` joins `environment` and `tools`, and a known service no longer puts its token in the agent's environment.
- A window agent needs a hard cap or a narrower set of hosts than the profile says. Then the launcher enforces the cap or a window-specific grant at start.
- Services need OAuth accounts or several accounts per provider. Then a grant names the account as well as the entry.
