# agent-profiles Specification

## Purpose

What an agent gets from a profile: its model route, the services, secrets and values granted to it and the hosts it may reach; how the runner resolves it and how a window agent is launched with it.

## Requirements

### Requirement: A profile is a route, grants and hosts
A profile SHALL have a name, an optional description, one model route or none, grants for services, secrets and values (each given as an environment variable or only to tools), and hosts. Every space SHALL have a Default profile that cannot be removed. Every agent SHALL have one profile: its own assignment or Default. Only a manager SHALL change a profile or assign one; an agent MUST NOT read a profile.

#### Scenario: A new agent gets Default
- **GIVEN** a space with its Default profile and an agent with no assignment
- **WHEN** the agent is listed or its setup is read
- **THEN** its profile is Default

#### Scenario: An agent is given a profile
- **GIVEN** the profile Coder and the agent builder
- **WHEN** a manager assigns Coder to builder
- **THEN** the agent's line says Coder, and the profile lists builder among its agents

#### Scenario: A used profile is not removed
- **GIVEN** the profile Coder used by builder
- **WHEN** a manager tries to remove it
- **THEN** it is refused and the answer names the agent; Default cannot be removed at all

### Requirement: Grants and hosts
A grant SHALL name a service, secret or value and how it is given: environment (the agent can read it) or tools (only plugin and tool scripts get it). A model provider SHALL NOT be granted. A known service SHALL add its hosts; a profile's hosts are its own hosts and the hosts of its granted services. An environment name that is reserved or malformed SHALL be refused.

#### Scenario: A profile grants a service in the environment
- **GIVEN** a saved GitHub service
- **WHEN** a manager grants GitHub to Coder as environment
- **THEN** the grant says GitHub, GITHUB_TOKEN and environment, and api.github.com is among the profile's hosts

#### Scenario: A tools-only secret stays out of the agent
- **GIVEN** the secret SHOP_DB granted to a profile as tools
- **WHEN** the profile is resolved for the runner
- **THEN** SHOP_DB is in the tools values and not in the agent's environment

#### Scenario: A reserved env name is refused
- **GIVEN** a general secret whose name is PATH or FACTKEEP_KEY
- **WHEN** a manager adds it
- **THEN** it is refused and the answer says the name is reserved for the computer

#### Scenario: A host of a model provider is not granted
- **GIVEN** a profile and a route whose provider's host is api.example
- **WHEN** a manager adds api.example to the profile's hosts
- **THEN** it is refused, because the router adds that host and the agent must not reach it directly

### Requirement: The runner resolves the profile at each start
When a runner's agent has no model, model_at and key in runner.toml, the runner SHALL ask the server for its resolved run at each start: the profile's route through the router, with a profile token as the model key, environment grants for the agent, tools grants for its scripts and hosts for its wall. A runner.toml that names model, model_at and key SHALL keep the old direct path.

#### Scenario: The runner resolves a profile at start
- **GIVEN** an agent with profile Coder and a runner.toml without model, model_at or key
- **WHEN** the runner starts the agent
- **THEN** its model call goes to the router with a profile token, its environment has the environment grants, its tool scripts get the tools grants and its wall allows the profile's hosts

#### Scenario: An old runner.toml still runs directly
- **GIVEN** a runner.toml with model, model_at and key
- **WHEN** the runner starts the agent
- **THEN** the provider is called directly as before and the profile is not asked for

#### Scenario: A removed grant applies at the next start
- **GIVEN** a running agent with the GitHub grant
- **WHEN** the manager removes the grant and the agent starts again
- **THEN** the new start has no GITHUB_TOKEN and no api.github.com host

### Requirement: Setup asks no key when a profile answers
Where the agent resolves a profile with a model route and its provider has a saved key, factkeep runner setup SHALL ask only the privacy, download and daily-limit questions and write no key, model or model address in runner.toml. Without such a profile it SHALL keep the older four-question path and write the old fields, so an old Mac and an old test still work.

#### Scenario: Setup asks no key with a profile
- **GIVEN** an agent with a profile whose route resolves
- **WHEN** a person runs factkeep runner setup
- **THEN** no key is asked, the three questions are asked, and runner.toml has no key, model, model_at or model key in env

#### Scenario: Setup keeps the legacy path without one
- **GIVEN** no profile route and an old Mac
- **WHEN** a person runs factkeep runner setup
- **THEN** it asks for the key as before and writes the old runner.toml

### Requirement: A window agent is launched with its profile
factkeep launch <profile> -- <program> SHALL run Claude Code or Codex with the profile's environment: the program's model variables pointing at the router with a profile token, and the profile's environment grants. It MUST NOT pass a provider key, MUST remove inherited model and Factkeep variables, and MUST refuse an agent login. A preview SHALL show the environment names, the warning and the command, and MUST NOT show a value.

#### Scenario: A window launch env carries the profile key, not the provider key
- **GIVEN** a profile with an Anthropic route and the GitHub grant
- **WHEN** a person runs factkeep launch coder -- claude with a fake claude that records its environment
- **THEN** ANTHROPIC_BASE_URL points at the router, ANTHROPIC_AUTH_TOKEN is a profile token, GITHUB_TOKEN is the grant, no provider key or inherited ANTHROPIC_API_KEY is present

#### Scenario: A preview has no values
- **GIVEN** the same profile with a secret grant
- **WHEN** the preview is read
- **THEN** it lists the environment names and the command and none of their values

#### Scenario: Launch refuses an agent login
- **GIVEN** an agent's key on the command line
- **WHEN** factkeep launch runs
- **THEN** it is refused and no program starts

#### Scenario: The launch warning says the wall is not there
- **WHEN** the preview is read
- **THEN** it says that the window agent runs outside Factkeep's wall and that provider keys stay in Factkeep

### Requirement: The agent page shows its profile
An agent's page and setup SHALL show the name of its profile and, where a manager may change it, offer the profiles.

#### Scenario: The agent page shows its profile
- **GIVEN** an agent assigned Coder
- **WHEN** a person opens its page
- **THEN** its properties name Coder
