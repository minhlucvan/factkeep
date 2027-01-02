# Design — simplify agent access

## Where the profile's fields go

Each agent gets one row of its own access: a model choice (`default`, a named route, or `none`), grants for services,
secrets and values (each `environment` or `tools`), and its own hosts. The space keeps one **default model**: the route
it names, or the built-in **DeepSeek · deepseek-flash** (provider key `deepseek`, model `deepseek-flash`, Anthropic
door) when it names none. Agents with no row, or with `default`, follow the space's default model. Routes stay as they
were, under Another model.

- **A rejected option: keep profiles as hidden records and only collapse the UI.** That would keep the second layer
  in storage, tokens and the API, and the migration would never be forced or tested. The owner's comment and D8 say
  the concept goes, so the tables and endpoints go too.
- **A rejected option: one model for the whole space, grants only per agent.** The plan asks that an agent may pick
  another model from the same list (D8). The per-agent model choice keeps that at the cost of a single field.
- **No models for an agent** is kept as an explicit choice because a migration must not widen: an old named profile
  with no route gave its agent no model, and it still does.

## Migration

The settings file moves from format 1 to format 2 in two parts:

1. The format step (SQL) creates `agent_access`, `agent_grants`, `space_model`, a usage table keyed by route and agent,
   and the snapshots of the old Default profile. It copies every agent assigned to a named profile with that profile's
   route, grants and hosts, and turns Default's route into the space's default model. The old usage rows are carried
   over with the agent name where one was known, else the profile key.
2. A Rust step, once, reads the agent keys that have a page under `agents/` in the space's `facts.db` and the agent
   keys in `assignments`. Every agent not already copied — the members of Default, and any agent whose assignment was
   missing or to Default — gets Default's hosts and grants and follows Default's model. Then the profile tables and
   the snapshots are dropped and the step records that it is done.

The old profile tokens (`fkp_`, label "factkeep profile token") stop verifying: the token key label is now
"factkeep agent token" and the prefix is `fka_`. That is the lossless-safe choice: every old token ends and each
runner or window gets a new one at its next start, as "a removed access ends its token" asks.

## Tokens, the router and usage

An agent token names the workspace and the agent key. The router resolves that agent's current model through the
same settings at each call: a change applies at the next start (and to any token already minted, because the route is
read on every call). A token whose agent has no model, or whose route is gone, is refused with 404. The provider key is
still added by the router and never returned. Usage is counted per UTC day, route and agent.

## Launching a window

`factkeep launch <agent>` accepts the short name (`researcher`) or the key (`agents/researcher`). The command shown
and the preview name the short name: `factkeep launch researcher -- claude`. The server resolves the agent's model
and environment grants; a tools-only secret stays out; the program receives `ANTHROPIC_BASE_URL` and an
`ANTHROPIC_AUTH_TOKEN` that is an agent token, not a provider key. Inherited model and Factkeep variables are
scrubbed, an agent login is refused, and the warning that the window is outside the wall stays.

## What stays the same

Vault contents and sealing, value rules, route fallback, the "needs yes" rule for a new provider on a used model,
"only managers change access", and "agents never read Access" all stay. The "used entry" refusal now names the agents
that use it and the routes (or the default model) that do.

## What would reverse this choice

If a space needs several agents to share one bundle of grants that changes in one place, a named bundle would come
back — though likely as an optional preset over the same agent fields rather than as an assignment layer. If the
migration cannot read `facts.db` on some installation, it refuses with a clear message and leaves the Default snapshot
and the old tables in place; the next open tries again, and nothing is dropped or widened until the read succeeds.
