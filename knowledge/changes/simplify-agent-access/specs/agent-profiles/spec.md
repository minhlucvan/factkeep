# Spec Delta

## REMOVED Requirements

### Requirement: A profile is a route, grants and hosts
**Reason**: Profiles are gone: a named bundle of route, grants and hosts between Models and an agent was the layer comment C5 asks to drop. Its fields live on the agent's own access, and the space's default model replaces the Default profile.
**Migration**: An existing space's profiles are copied onto each agent that used them (members of Default get Default's grants and hosts and follow Default's model); no profile record survives. Named profiles cannot be created, assigned or listed.

### Requirement: Grants and hosts
**Reason**: The rules of a grant and a host stay, but they belong to an agent's own access rather than to a profile. The requirement is restated as "An agent's grants and hosts".
**Migration**: Nothing to do; an old profile's grants and hosts are copied onto each agent that had it.

### Requirement: The runner resolves the profile at each start
**Reason**: There is no profile to resolve. The runner resolves the agent's own model and access at each start.
**Migration**: The runner reads the same resolved run from the server; old `runner.toml` files that name model, model_at and key keep their direct path.

### Requirement: Setup asks no key when a profile answers
**Reason**: Setup asks no key when the agent's model resolves to a route with a saved key; the word profile and the profile answer are gone.
**Migration**: An agent whose old profile had a route with a saved key resolves the same way after migration, so `factkeep runner setup` still asks no key.

### Requirement: A window agent is launched with its profile
**Reason**: The window launch now takes an agent, not a profile: `factkeep launch <agent> -- <program>` with an agent token and the agent's own grants.
**Migration**: A saved `factkeep launch <profile> -- claude` command keeps its shape, and the name now means the agent.

### Requirement: The agent page shows its profile
**Reason**: There is no profile row or name. The agent's page and Settings show its model and access instead.
**Migration**: Nothing to do; the agent's Settings tab shows Model & access.

## ADDED Requirements

### Requirement: An agent has a model, grants and hosts
An agent's access SHALL name one model choice: the space's default model, a named route, or none. It SHALL have grants for services, secrets and values (each given as an environment variable or only to tools) and its own hosts. The space SHALL have one default model, a named route or the built-in DeepSeek · deepseek-flash. A new agent, and an agent with no access row, SHALL use the default model and have no grants and no hosts.

#### Scenario: An agent uses the default model
- **GIVEN** a space with its default model and an agent with no access of its own
- **WHEN** the agent's access is read
- **THEN** its model is the default model and it has no grants and no hosts

#### Scenario: An agent is given a model and grants
- **GIVEN** the agent builder and a named route Fast
- **WHEN** a manager sets the agent's model to Fast and grants it GitHub as environment
- **THEN** the agent's Settings name Fast, GitHub, GITHUB_TOKEN and environment, and name no profile

#### Scenario: A change applies at the next start
- **GIVEN** an agent whose model is a route with a saved key
- **WHEN** a manager changes its model to another route or to none
- **THEN** its next run and launch use the new model, and a token minted before the change resolves it on its next call

### Requirement: Only a manager changes an agent's access
Only a person who may manage the space, with their own key, SHALL change an agent's access or the space's default model. A person who may only write or read, a computer login and an agent MUST NOT. An agent MUST NOT read its own access or another's through the API.

#### Scenario: Only managers change an agent's access
- **GIVEN** a person who may write or only read, and an agent of the space
- **WHEN** either tries to change the agent's access or the default model
- **THEN** the answer is forbidden and nothing changes

#### Scenario: An agent cannot read its access
- **GIVEN** an agent login of the space
- **WHEN** it asks for its access or another agent's
- **THEN** the answer is forbidden

### Requirement: No profile exists
The app and its API SHALL NOT have a profile: no Profiles page, no Default profile, no assignment, no Profile row or field, and no `/v1/profiles`, `profile.add`, `profile.change`, `profile.remove` or `agent.profile.set` address. What an agent may use SHALL live on the agent's own Settings.

#### Scenario: No named profile remains
- **GIVEN** a space with an agent
- **WHEN** a person asks for profiles or tries to make or assign one, and reads the agent's access
- **THEN** each profile address is not found and the agent's access names no profile

### Requirement: An agent's grants and hosts
A grant SHALL name a service, secret or value and how it is given: environment (the agent can read it) or tools (only plugin and tool scripts get it). A model provider SHALL NOT be granted. A known service SHALL add its hosts; an agent's hosts are its own hosts and the hosts of its granted services. An environment name that is reserved or malformed SHALL be refused.

#### Scenario: An agent is granted a service in the environment
- **GIVEN** a saved GitHub service
- **WHEN** a manager grants GitHub to the agent builder as environment
- **THEN** the grant says GitHub, GITHUB_TOKEN and environment, and api.github.com is among the agent's hosts

#### Scenario: A tools-only secret stays out of the agent
- **GIVEN** the secret SHOP_DB granted to the agent builder as tools
- **WHEN** the agent's access is resolved for the runner
- **THEN** SHOP_DB is in the tools values and not in the agent's environment

#### Scenario: A reserved env name is refused
- **GIVEN** a general secret whose name is PATH or FACTKEEP_KEY
- **WHEN** a manager adds it
- **THEN** it is refused and the answer says the name is reserved for the computer

#### Scenario: A host of a model provider is not granted
- **GIVEN** the agent builder, whose model is a route whose provider's host is api.example
- **WHEN** a manager adds api.example to the agent's hosts
- **THEN** it is refused, because the router adds that host and the agent must not reach it directly

### Requirement: The runner resolves the agent's access at each start
When a runner's agent has no model, model_at and key in runner.toml, the runner SHALL ask the server for its resolved run at each start: the route of the agent's model through the router, with an agent token as the model key, environment grants for the agent, tools grants for its scripts and hosts for its wall. A runner.toml that names model, model_at and key SHALL keep the old direct path.

#### Scenario: The runner resolves an agent at start
- **GIVEN** the agent builder with its model on a route and a runner.toml without model, model_at or key
- **WHEN** the runner starts the agent
- **THEN** its model call goes to the router with an agent token, its environment has the environment grants, its tool scripts get the tools grants and its wall allows the agent's hosts

#### Scenario: An old runner.toml still runs directly
- **GIVEN** a runner.toml with model, model_at and key
- **WHEN** the runner starts the agent
- **THEN** the provider is called directly as before and no access of the agent is asked for

#### Scenario: A removed grant applies at the next start
- **GIVEN** a running agent with the GitHub grant
- **WHEN** the manager removes the grant and the agent starts again
- **THEN** the new start has no GITHUB_TOKEN and no api.github.com host

### Requirement: Setup asks no key when the model route answers
Where the agent's model resolves to a route and its provider has a saved key, factkeep runner setup SHALL ask only the privacy, download and daily-limit questions and write no key, model or model address in runner.toml. Without such a route it SHALL keep the older four-question path and write the old fields, so an old Mac and an old test still work.

#### Scenario: Setup asks no key with a model route
- **GIVEN** an agent whose model resolves to a route with a saved key
- **WHEN** a person runs factkeep runner setup
- **THEN** no key is asked, the three questions are asked, and runner.toml has no key, model, model_at or model key in env

#### Scenario: Setup keeps the legacy path without one
- **GIVEN** no model route and an old Mac
- **WHEN** a person runs factkeep runner setup
- **THEN** it asks for the key as before and writes the old runner.toml

### Requirement: A window agent is launched with its access
factkeep launch <agent> -- <program> SHALL run Claude Code or Codex with the agent's environment: the program's model variables pointing at the router with an agent token, and the agent's environment grants. It MUST NOT pass a provider key, MUST remove inherited model and Factkeep variables, and MUST refuse an agent login. The command and a preview SHALL name the agent and never a profile. A preview SHALL show the environment names, the warning and the command, and MUST NOT show a value.

#### Scenario: A window launch env carries the agent token, not the provider key
- **GIVEN** the agent builder with an Anthropic model route and the GitHub grant
- **WHEN** a person runs factkeep launch builder -- claude with a fake claude that records its environment
- **THEN** ANTHROPIC_BASE_URL points at the router, ANTHROPIC_AUTH_TOKEN is an agent token, GITHUB_TOKEN is the grant, no provider key or inherited ANTHROPIC_API_KEY is present, and no profile is named

#### Scenario: A preview has no values
- **GIVEN** the same agent with a secret grant
- **WHEN** the preview is read
- **THEN** it lists the environment names and the command and none of their values, and it names no profile

#### Scenario: Launch refuses an agent login
- **GIVEN** an agent's key on the command line
- **WHEN** factkeep launch runs
- **THEN** it is refused and no program starts

#### Scenario: The launch warning says the wall is not there
- **WHEN** the preview is read
- **THEN** it says that the window agent runs outside Factkeep's wall and that provider keys stay in Factkeep

### Requirement: The agent page shows its model and access
An agent's page and its Settings SHALL show the model it uses and, where a manager may change it, offer its model, its grants and its hosts. Neither SHALL show or name a profile.

#### Scenario: The agent page shows its model and access
- **GIVEN** the agent builder whose model is Fast and that is granted GitHub as environment
- **WHEN** a person opens its page and its Settings
- **THEN** its properties and its Model & access section name Fast, GitHub, GITHUB_TOKEN and its hosts, and no profile is named

### Requirement: An old space's profiles become each agent's access
Opening an older space SHALL turn every profile into each agent's own access once: an agent given a named profile gets that profile's route, grants and hosts; a member of Default gets Default's grants and hosts and follows Default's model; an agent whose old profile had no route keeps no model. The old profile records, assignments and profile tokens SHALL end. The migration MUST NOT widen any agent's access and MUST NOT lose a grant or host.

#### Scenario: An agent gets its old profile's model, grants and hosts
- **GIVEN** an old space with the profile Coder on route Slow, granted GitHub as environment, tools SHOP_DB and host github.com, given to builder
- **WHEN** the space is opened by the new server and builder's access is read
- **THEN** builder's model is Slow, its grants are GitHub and SHOP_DB with their how, its hosts include github.com and api.github.com, and no named profile remains

#### Scenario: A member of Default gets Default's access
- **GIVEN** an old space whose Default profile has route Fast, grants SHOP_BASE_URL as environment and host default.example, and an agent admin with no assignment
- **WHEN** the space is opened and admin's access is read
- **THEN** admin follows the default model, which is Fast and is marked as the default, and has SHOP_BASE_URL and default.example

#### Scenario: An agent whose old profile had no route keeps no model
- **GIVEN** an old space with a named profile that has no route, given to the agent writer
- **WHEN** the space is opened and writer's access is read and its run resolved
- **THEN** writer has no model and no run is ready for it, and its grants are kept
