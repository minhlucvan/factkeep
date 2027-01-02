---
id: D-a-model-call-carries-a-profile-token
type: decision
date: 2027-01-01
status: superseded
title: A model call goes through Factkeep's router with a profile token, and no agent holds a provider key
---

# A model call goes through Factkeep's router with a profile token, and no agent holds a provider key

## Decision

**Superseded on 2 January 2027 by [D-access-belongs-to-the-agent](D-access-belongs-to-the-agent.md)** (owner comment C5; change `simplify-agent-access`): the profile layer is gone and agent tokens (`fka_`) replace profile tokens. What stays: the two router doors, the fallback rules, the provider key added by the router and never held by an agent. The rest records why that shape was chosen.

The owner accepted this on 1 January 2027, with the change `secrets-models-and-profiles` (decisions V3, V4, V8 and V10 of [the plan](../../docs/plans/secrets-models-and-profiles.md)).

- **Two doors in the server.** The Anthropic Messages door at `/router/anthropic/v1/messages` and the OpenAI Chat Completions door at `/router/openai/v1/chat/completions` (and `/router/openai/v1/models`), in the shape each protocol shapes its errors. A route has one door and one to eight models of providers that speak it; calls that fail before a 2xx answer fall back in order, a 400 does not, and a stream that has begun is never tried again.
- **A profile token, not a provider key.** An agent, a runner's proxy or a window program gets `fkp_` + an HMAC-SHA256 of `{workspace, profile, agent?, exp}` under a key derived from the vault master key. It lasts seven days, is minted at each start or launch, and names only its profile and route. A key of the server (`fk_`) opens no door.
- **The router adds the provider key.** It reads the current settings and vault for every call, so a removed profile, route, provider or grant applies at the next call. A wrong door is 404; a missing key is 503 with the provider's name.
- **One route for one profile, one key for one provider.** Cross-protocol translation, OAuth and several accounts per provider are not there; a provider that speaks neither door is called by the legacy `runner.toml` path.
- **A window program is given the same profile.** `factkeep launch <profile> -- claude` or `-- codex` sets the program's base URL to the router and its API key to a profile token, with the profile's environment grants and none of its tools-only ones. It runs outside the wall and has no daily limit; runner agents keep `tokens_per_day` in the proxy.
- **Usage counts tokens and calls, not money.** Today's tokens and calls stand per route and profile; there is no price table.

## Why

- The owner asked for a model door that agents and external programs can both use, with keys kept in one place (V3, V4, V8).
- Claude Code and Codex take a base URL and an API key from the environment. A profile token gives them the route without giving them the key.
- Fallback and usage need one place to see each call. A route that a profile uses also must ask a person before it adds another provider (V10), because calls may then go to that provider.
- Changing a key, a route or a grant takes effect without editing every agent on every computer.

## What would reverse it

- A window program needs a hard daily limit. Then the router enforces a cap per profile token (or the account), not only the runner's proxy.
- The blocking bridge to providers proves fragile on a supported macOS, or a provider requires streaming a protocol the bridge cannot pass. Then the router moves to an async client or a service gateway behind the same doors.
- A provider must be reached with a protocol that neither door speaks (for example a native gRPC or OAuth SDK) and cross-protocol translation is rejected. Then that provider is used directly through the legacy runner path or through an adapter with its own door.
