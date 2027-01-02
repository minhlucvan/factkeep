# Secrets, models and profiles

**A vault, a model router and agent profiles — a concept and staged plan, 1 January 2027**

Direction from the owner on 1 January 2027: “the system needs to manage many envs or profiles, to give agents access to different services … provider-based for known services, general secrets and values, and call by profile to grant an agent … for LLM, reference 9router or some way to make an LLM router easier … external agents like Claude also need env and secrets configuration.” This page answers that with one concept for the desktop, Factkeep Cloud and a self-hosted server. It is a plan and a set of mockups; it changes no code.

It builds on [No login until you want one](accounts-and-cloud.md), [Agents that run by themselves](../agents-that-run.md), [DeepAgent](../deepagent.md), [Limits](../limits.md) and [People and agents](../people.md). The narrow proposal `help-set-up-a-model` is folded into slice 1 below and is not a separate change any more.

**First pass being built (1 January 2027):** the change [secrets-models-and-profiles](../../knowledge/changes/archive/2027-01-01-secrets-models-and-profiles/proposal.md) builds the Vault, Models/router, Profiles, the runner and `factkeep launch`, and the Access screens on the desktop and on a server. It is narrower than the mockups in five places: known services are given as environment variables or only to tools (Through Factkeep needs TLS interception in the wall proxy and waits for its own change); there are no cloud accounts, hosted models, billing, sync or shared space vault; usage counts tokens and calls, with no price table; a window agent has no daily cap; and the launch dialog copies the command while `factkeep launch` runs it (no native Open button). The desktop updater is its own change, built and archived after this pass: [update-the-desktop-app](../../knowledge/changes/archive/2027-01-01-update-the-desktop-app/proposal.md). The mockups show the target of the concept; [the mockup note](mockups/secrets-models-and-profiles/README.md) lists the five places where this pass differs from them.

## What we have today

- **Keys are per computer and per agent, not per service.** `runner.toml` on a Mac holds each bundle's `env` (for plugin tools, such as `SHOP_DB`), and for each agent its `model`, `model_at`, the name of its key and its `tokens_per_day`. The DeepSeek key sits in that file (or, with the earlier proposal, in the Keychain). A second agent or a second space asks for it again.
- **The model is DeepSeek Flash, fixed.** `factkeep runner setup` asks whether the pages may go to DeepSeek, whether it may download the harness, for the key, and for the daily limit. There is no other provider, no route, no fallback and no use of one model by many agents from one place.
- **The runner's proxy adds the model key; the agent never holds it.** Tool scripts run by the runner get the `env` names their bundle declares. That part works and stays.
- **An agent in a window is on its own.** Claude Code and Codex are started by the person with their own sign-in, their own provider key and their own environment. Factkeep only gives them a line to paste. There is no way to hand one a profile, a route or a service key, and no way to open it with an environment.
- **There is no model router.** Each agent names one model address and one key; the proxy adds the key. Nothing counts or routes across providers, falls back, or shows usage by route.
- **There is no vault, profile or Access setting.** Settings has the space, people, agents, plugins and safety. Nothing manages services, environments or models as reusable things.
- **Cloud has no home for keys.** The accounts plan says the cloud account carries hosted models and billing, and the free desktop keeps a key in the Keychain; no design exists for a vault that both can use.

## The concept in one picture

```text
   VAULT  (this Mac's Keychain on desktop, your account's encrypted vault in the cloud)
     Services (known providers):  DeepSeek · Anthropic · OpenAI · OpenRouter
                                  GitHub · Stripe · Slack · Notion · Postgres
     Other secrets:               SHOP_DB = …
     Other values:                SHOP_BASE_URL = shop.example
            │  one entry per service, entered once, never shown again
            ▼
   MODELS  (per space; the router)
     Providers → models → routes:  Fast = DeepSeek Flash
                                  Smart = Claude Sonnet → DeepSeek V4 Pro (if it fails)
                                  Codex = OpenAI GPT-5
            │  a profile chooses one route
            ▼
   PROFILES  (per space; what an agent gets)
     Coder = route Smart + GitHub (through Factkeep) + SHOP_DB (environment)
             + SHOP_BASE_URL (environment) + hosts github.com, api.github.com
            │  given to an agent once
            ▼
   AGENTS
     runner agents behind the wall  ·  Claude Code and Codex in a window  ·  hosted agents in the cloud
```

One entry per service serves every space and every agent that a profile grants. A person never enters the same key again for a new agent, and a new space reuses the vault they already have.

## The three levels

### 1. Services: provider-based, for the ones we know

A **service** is a known provider with a small, written-down recipe: how its key is obtained, what env name it usually takes, where it may be sent, how to check it, and how Factkeep hands it over. The app never asks a person to invent an environment variable for a service it knows.

| Kind | Examples in the concept | What the recipe knows |
| --- | --- | --- |
| **Model provider** | DeepSeek, Anthropic, OpenAI, OpenRouter, another OpenAI- or Anthropic-compatible address | Which protocol it speaks; where the key goes (the router, never an agent); its models and prices; how to get a key; a fallback chain |
| **Service** | GitHub, Stripe, Slack, Notion, Postgres | The token or key, the address it is for, the usual env name (`GITHUB_TOKEN`, `STRIPE_SECRET_KEY`, …), where to get it, and how it is given (below) |

**Get a key** is one press and opens the provider's page. **Check** tries the credential the least way it can. A new service arrives with its recipe; an unknown one is a general secret (next).

### 2. General secrets and values

For anything without a recipe: a name and a value, used as an environment variable or by a tool that asks for it by name.

| | Secret | Value |
| --- | --- | --- |
| Stored | Hidden; never readable again; written to the Keychain (desktop) or the encrypted vault (cloud) | In the vault; readable in Settings |
| Shown after save | No, only its name, kind and who uses it | Yes, it is not secret |
| Example | `SHOP_DB` | `SHOP_BASE_URL = shop.example` |
| Goes to | The agent's environment, or only plugin/tool scripts, as the profile says | The agent's environment or a tool script |

### 3. Profiles: the thing an agent is given

A **profile** is a named bundle that says what an agent of this space gets:

- **one model route** from Models (for example `Smart`);
- **grants**: services and secrets, each with how it is given: `Through Factkeep`, `Environment`, or `Tools only`;
- **hosts** it may reach (known services add theirs; a general secret or value names the hosts it needs);
- **agents** that use it.

Every agent has one profile. A new agent gets **Default** (a route only) unless a person picks another. Changing a profile changes every agent that uses it and never touches an agent's handbook or the limits of the computer. Only a person who may manage the space can change the vault, models and profiles, or give a profile to an agent. An agent never reads the vault, edits a profile or learns a key.

### How a value is given to an agent

| What | Runner agent (behind the wall) | Window agent (Claude Code, Codex, outside the wall) |
| --- | --- | --- |
| **Model provider key** | Never in the agent. The router (or the runner's proxy) adds it to the model call. The agent gets a profile and a route, not a key | Never in the agent. The program is pointed at the Factkeep router with a **profile key** (not a provider key) and inherits the route |
| **Known service** (GitHub, Stripe, …) | **Through Factkeep** by default: the key is added on requests to that service's hosts; the agent never sees it. May be given in the environment instead, when a tool requires that | In its environment when Factkeep starts it with the profile, because it is outside the wall. The dialog says so |
| **General secret** | `Environment` (the agent can read it; hosts restrict where it can go) or `Tools only` (only plugin/tool scripts get it; the agent never sees it) | In its environment when started with the profile; it can read it |
| **Value** | Environment or tools only | In its environment |

The wall still holds: a runner agent reaches only its model and the hosts its profile grants. A window agent is not behind the wall, so a profile's hosts are a promise and not a fence; the launcher dialog says that plainly. A profile never raises a wall limit or the daily cap of the computer or account.

## The model router

Factkeep gets a small router inside its own server: in the desktop app's local server on this Mac, in Factkeep Cloud for cloud spaces, and on a self-hosted server. It is not a separate program, port, dashboard or database, and it borrows the model of [9Router](https://github.com/decolua/9router) without embedding it.

### What 9Router teaches, and what we borrow

9Router is a local AI gateway with a dashboard. It gives many command-line tools (Claude Code, Codex, Cursor, …) one endpoint, keeps provider connections (API keys and OAuth), maps model aliases and ordered fallback combinations, supports several accounts per provider, translates between request formats, and tracks usage and cost. We borrow:

- **one door for every agent and tool**, so no program carries a provider key;
- **providers, models and named routes**, where a route is an ordered list (a *combo*) that falls back when the first model fails or is out of budget;
- **usage and cost beside the route**, counted as the call happens;
- **one place to change a provider key**, used by every route and profile;
- **several accounts per provider** and **format translation** as later steps, on the same shapes.

We leave: the separate Next.js dashboard and its store (our Settings replace it), RTK token compression, free or promotional providers, round-robin over accounts in the first version, OAuth subscription sign-in in the first version, and 9Router's own cloud sync (Factkeep already syncs spaces and profiles).

**Rejected: embedding 9Router or another gateway (LiteLLM, a hosted router).** It would be a second service with its own keys, database and dashboard, outside Factkeep's vault, profiles and wall, and would have to be made multi-tenant for the cloud. **Rejected: only OpenRouter or only one vendor.** A single provider per space makes fallback and privacy choices impossible; OpenRouter can still be added as one provider. **Reversed if:** protocol translation across vendors becomes the main need; then a translator like the one in 9Router is borrowed as a module behind the same routes, or a gateway is called as one provider behind the router.

### Two doors, compatible routes, fallback

The router exposes two compatible doors, because the programs already speak them:

- **Anthropic Messages** for the DeepSeek Harness (`dsh`), Claude Code and any Anthropic-compatible client. `POST …/router/anthropic/v1/messages`.
- **OpenAI** for Codex and any OpenAI-compatible client: `/router/openai/v1/chat/completions` (and `/models`).

A route belongs to one door, and every model in it speaks that protocol. So an Anthropic route can hold Anthropic, DeepSeek's Anthropic-compatible endpoint, or any Anthropic-compatible address; an OpenAI route can hold OpenAI, DeepSeek's OpenAI-compatible endpoint, OpenRouter, or any OpenAI-compatible address. **Cross-protocol routing** (for example, Claude Code to an OpenAI-only model) needs translation and is a later step. This keeps the first router small, streaming and testable instead of guessing at two formats at once.

| Piece | What it is | Example |
| --- | --- | --- |
| **Provider connection** | One model provider and its key (or later, an account) | DeepSeek, Anthropic, OpenAI, OpenRouter, a custom address |
| **Model** | A provider and the name the provider knows it by | DeepSeek · `deepseek-flash`; Anthropic · Claude Sonnet; DeepSeek · `deepseek-v4-pro` |
| **Route** | A name, a door and an ordered list of models | `Fast` → DeepSeek Flash; `Smart` → Claude Sonnet, then DeepSeek V4 Pro |
| **Profile key** | A key Factkeep makes for a profile; it opens only that profile's route through the router | Given to Claude Code as `ANTHROPIC_AUTH_TOKEN`, never a provider key |

**Fallback** tries the next model when the current one fails, times out, is rate-limited or runs out at the provider. It does not move past the profile's or the computer's daily cap: that is a stop, as today. A route change that adds a provider to profiles that use it shows the new destination on the profile and needs a person's yes before any words go there.

### What the agents see

- **A runner agent.** Nothing changes for the harness: it is pointed at the router (or the runner's proxy does it on its behalf), names a model or route, and has no provider key. Its model key is read from the vault by the router. Its tool scripts get the profile's `Tools only` and `Environment` grants they name, never provider keys.
- **Claude Code or Codex in a window.** The desktop app's **Open Claude Code** (or `factkeep launch coder -- claude`) starts the program with the profile's environment:

  ```sh
  ANTHROPIC_BASE_URL=http://127.0.0.1:<port>/router/anthropic
  ANTHROPIC_AUTH_TOKEN=<a profile key for Coder>
  GITHUB_TOKEN=<GitHub, from the profile>
  SHOP_DB=<secret, from the profile>
  SHOP_BASE_URL=shop.example
  ```

  The command carries no secret; the launcher reads the vault at that moment. Codex gets the OpenAI door (`OPENAI_BASE_URL` and `OPENAI_API_KEY` with the profile key). A window that was opened by hand keeps its own environment; to give it a profile, start it with the profile. The existing Factkeep line to paste into the agent is unchanged.
- **A hosted agent in the cloud.** It runs with a space profile and the cloud router; the account may add **Factkeep models** as a provider that needs no key and is billed to the account.
- **Usage.** The router counts tokens in and out and, where a price is known, an estimate of money, per profile, agent and route. Counts appear in Models and on the agent's page. The computer's wall limits and the daily cap stay where they are; a profile never widens them.

## Reuse without entering keys again

- **One vault per person.** On the desktop it is this Mac's Keychain (through its local vault); in the cloud it is your account's encrypted vault. Every space you own draws from it. A new agent or a new space reuses the entry; it does not ask again.
- **Profiles only grant.** A profile names the entries it may use; it never copies a value. Changing a key in the vault changes every profile that uses it, at the agent's next start. Removing a grant or an entry takes it away at the next start, and ends a profile key if one exists.
- **A shared team space** needs a vault that belongs to the space, so a manager who did not enter a key can still use it. That is a later slice; until then a profile that grants vault entries is managed by the person whose vault it uses (the screen says so).
- **Moving a space to the cloud** is chosen by a person. A local space's vault stays in this Mac's Keychain; nothing is uploaded to the account until the person chooses to keep that space in the cloud and lets its entries move with it. Signing out leaves local spaces and their vault usable, as the accounts plan says.

## Where each thing lives

| | Desktop (free) | Factkeep Cloud | Self-hosted server |
| --- | --- | --- | --- |
| **Vault** | This Mac's login Keychain (secrets) and the local space store (metadata, values) | Encrypted with the account on the server; per-account key; values never returned by the API | A vault on the server, opened by a key file the administrator keeps |
| **Reuse** | Every local space on this Mac | Every space of the account, on every Mac and phone signed in | Every space of that server |
| **Router** | Local server, on loopback, while the app runs | Cloud server, over HTTPS, always on | Server, over HTTPS |
| **Profile keys** | Local; revocable | Revocable in the account; usable by Claude Code, Codex or a local connector | Revocable by the server |
| **External agents** | The app opens Claude Code or Codex with `factkeep launch` on this Mac | A Mac's CLI signs in and uses `factkeep launch`; or the app on that Mac starts it with the profile | Same as cloud, on the server's address |
| **Usage and billing** | Counted on this Mac; no bill | Counted to the account and its spaces; hosted Factkeep models billed to the account; bring-your-own provider keys billed by that provider | Counted on the server; no hosted billing |
| **Account** | None; no network account or sign-in | Required for a cloud space | No account layer; keys and roles as today |
| **What leaves the Mac** | Only the requests to the providers and hosts that the profile grants | The encrypted vault and usage, to the account's cloud | To the server the space is on |
| **When offline** | Vault and router work; a model still needs its provider | Vault and router need the cloud | Needs the server |

The same screens appear in all three. Only the small pill at the top changes: **On this Mac · Keychain**, **Factkeep Cloud · encrypted with your account**, or **On this server**; and **Router on this Mac** or **Router in Factkeep Cloud**.

## Security and privacy

- **Values are never in a page, a fact, a task, a message, a log, an export or an API answer after they are saved.** The vault holds them; only the router, the runner's proxy and the launcher read them, and only for the profile that grants them. The API returns a name, kind, how given and who uses it, never a value. A value is shown once when typed and never again.
- **The vault is where secrets are meant to be.** The earlier `built-in-agents` promise said the model key must not reach the server. That held while keys lived only in a terminal on one Mac. A cloud vault and a cloud router, and a profile that a person configures in Settings, put the key in the vault: on this Mac's Keychain for a free desktop space; encrypted on the server for a cloud or self-hosted space. The promise that replaces it: values never appear in pages, facts, logs or answers; they never leave the vault except to the provider or the program the profile grants; a local desktop space keeps its vault on the Mac. This needs the owner's explicit yes and a new decision note.
- **Who may manage.** A person who may manage the space edits the vault, models and profiles and assigns a profile to an agent. Other people see a profile's name and what it grants, never a value. An agent can read neither the vault nor the profiles; it learns only what its own run is given. Every change of a route, grant or profile is recorded with who made it.
- **What an agent can leak.** A runner agent gets its `Environment` grants and may send them only to the hosts its profile names (and its model). A `Tools only` secret never enters the agent. A known service given `Through Factkeep` never enters the agent, for runner agents. A window agent runs outside the wall: its environment values and its network are open to it, and the launcher says so before opening it. Provider keys are never in any agent's environment on any surface.
- **Rotation and ending.** Replacing a value in the vault takes effect at the next start of every agent that uses it. Removing a grant or an entry, or ending a profile key, stops future use; the running turn ends as it does today. The old value is not kept in a page or a log.
- **Limits.** Wall limits (memory, disk, time, starts) and the daily token cap stay with the computer; in the cloud the account/spaces caps stay with the account. A profile, a route or an agent can never raise them. The router enforces the cap where the model is called.
- **Backups.** A desktop vault is in the Mac's Keychain and is not copied by a backup of the data folder; a copy of the space needs the person to enter the keys again, or the cloud vault. A cloud backup includes the encrypted vault, never the values in clear. The same rules are written into [backup](../backup.md).
- **A key on the server is not a promise against the server.** On a cloud or self-hosted space the provider key is held by the server, encrypted at rest; this is the trade for a router that works anywhere. A person who wants provider keys to stay on one Mac uses a local desktop space; the cloud can still be used for pages and collaboration without putting a provider key there.

## Mockups

All seven are in [mockups/secrets-models-and-profiles/mockup.html](mockups/secrets-models-and-profiles/mockup.html) (open it with `?screen=vault`, `models`, `profiles`, `profile`, `add-service`, `launch` or `vault-cloud`). They use the app's own stylesheet and the first-open Home screen behind a Settings window, so the size, colours and words follow the app. They are a concept, not a promise of every pixel.

### The Vault, on this Mac

![Vault on this Mac](mockups/secrets-models-and-profiles/01-vault.png)

Services are the known providers; other secrets and values are the general ones. Every row says what the entry is and who uses it; no value is shown. **On this Mac · Keychain** says where it lives. The small print says who may change it and what happens when a key is replaced.

### The same Vault in Factkeep Cloud

![Vault in Factkeep Cloud](mockups/secrets-models-and-profiles/07-vault-cloud.png)

The same screen with **Factkeep Cloud · encrypted with your account** and **Factkeep models** as a provider that comes with the account. The entries are reused in every space of the account.

### Adding a service

![Add a service](mockups/secrets-models-and-profiles/02-add-service.png)

Known providers come first: models on top, services below. Choosing GitHub fills the form: where to get a token, what it is stored as, and how the agent receives it. A person does not type an environment variable name for a service Factkeep knows.

### Models: routes, providers and use

![Models](mockups/secrets-models-and-profiles/03-models.png)

**Routes** are what profiles choose; **Fast**, **Smart** with a fallback, and **Codex** each show the models in order and where the words may go. **Providers** hold the keys; the small print repeats that a provider key never reaches an agent and that limits stay with the computer or the account.

### Profiles

![Profiles](mockups/secrets-models-and-profiles/04-profiles.png)

Each profile says its model, its services and the agents that use it. A profile is given once; it never contains a key.

### One profile: Coder

![Profile Coder](mockups/secrets-models-and-profiles/05-profile-coder.png)

The model route and where its words may go; then the grants, each with how it is given. **GitHub** goes through Factkeep for the builder, and in its environment for Claude Code when started with this profile. **SHOP_DB** is a secret in the environment and says that the agent can read it. **Hosts** come from the grants; **Agents using it** lists the builder and Claude Code, with **Open Claude Code** one press away.

### Opening Claude Code with the profile

![Open Claude Code with Coder](mockups/secrets-models-and-profiles/06-open-claude-code.png)

**Open Claude Code** starts a new terminal with these environment variables. The model goes through Factkeep's router with a profile key, not a provider key; the other grants are in the environment. The warning states that a window agent is outside the wall and can read them. The command carries no secret.

## What changes in the docs and the app

- `docs/agents-that-run.md` and `docs/deepagent.md`: the setup questions and where the key, the model and a bundle's `env` come from; a profile replaces the per-agent key and env; the wall limits stay on the computer.
- `docs/limits.md`: the list of what the vault does not promise (a window agent's environment is readable, a server holds a cloud key, a host list is no fence around a window agent) and the limits that stay.
- `docs/people.md` and `docs/settings.md`: Access settings, giving a profile to an agent, opening Claude Code or Codex with a profile; the first day still shows none of this.
- `docs/backup.md`: vaults and what a copy of a space does and does not include.
- `docs/plans/accounts-and-cloud.md`: the assistant item (A6) now points at the vault, models and profiles; the cloud account owns the vault, hosted models and billing.
- `docs/releasing.md` is untouched; the model router is not a new service to deploy for the desktop.
- A future change updates the `built-in-agents` scenarios that promise the key never reaches the server, the four terminal questions and `env` in `runner.toml`; this plan records why they change.

## Staged plan

Each slice is its own OpenSpec change, with its own tests and walk; the owner says go for each. Nothing below is implemented by this page.

| Slice | What it gives | What is still missing |
| --- | --- | --- |
| **0. Concept** | This page and the mockups; the owner picks the decisions below | Code |
| **1. One vault and profiles on this Mac** | Vault with DeepSeek and GitHub as known providers plus general secrets and values, in the Keychain; one model route (DeepSeek Flash) and fallback to no one; profiles with model, grants and hosts; assign a profile to an agent; the runner reads the model key, tool env and hosts from the profile and writes no key in `runner.toml`; setup asks no key; Settings → Vault, Models, Profiles; an agent page shows its profile. Replaces the narrow `help-set-up-a-model`. | Other providers, routes and fallback, external agents, cloud |
| **2. The router and window agents** | The router's Anthropic and OpenAI doors; providers Anthropic, OpenAI, OpenRouter and custom addresses; routes, fallback and usage; profile keys; known services GitHub, Stripe and more; `factkeep launch` and **Open Claude Code** / **Open Codex** with a profile; known services through Factkeep for runner agents and in the environment for window agents; tests with a real provider and a stand-in router. | Cloud, team vault |
| **3. Cloud vault and sync** | The account's encrypted vault; the cloud router; the same profiles and routes for cloud spaces; hosted **Factkeep models** billed to the account; usage and caps; a local space moved to the cloud with its vault when a person chooses; self-hosted vault; a Mac's CLI and the app use a cloud profile on that Mac. | Shared team vault, more providers |
| **4. Shared and more** | A vault owned by a space for its managers; OAuth provider accounts and several keys per provider with account fallback; cross-protocol translation; more service presets and proxy injection; the phone. | — |

The order can change. The vault and profiles (slice 1) are useful before the router; the router and window agents (slice 2) are useful before the cloud. Nothing in slice 3 needs slice 2 finished if the owner wants cloud vault first, though hosted agents do.

## Decisions for the owner

| # | Decision | Recommendation |
| --- | --- | --- |
| V1 | Who owns a vault? | **The person**: this Mac on desktop, the account in the cloud; every space of that person reuses it. A space-owned shared vault is slice 4. |
| V2 | Where is a secret typed, and does it reach the server? | **In Settings → Vault.** On a free desktop space it reaches only the local app and is stored in this Mac's Keychain; on a cloud or self-hosted space it reaches that server, is encrypted at rest and is never returned. This changes the old “key must not reach the server” promise; say yes to the change and to the decision note. |
| V3 | How is a service given to an agent? | **Model keys through the router always; a known service through Factkeep for runner agents and in the environment for window agents; a general secret in the environment or tools only, as the profile says.** |
| V4 | What does the first router speak? | **Anthropic and OpenAI doors, each compatible pass-through; fallback in a route; cross-protocol translation later.** |
| V5 | Which providers and services arrive first? | Models: **DeepSeek**, then Anthropic, OpenAI and OpenRouter. Services: **GitHub**, then Stripe, Slack, Notion and Postgres. Start slice 1 with DeepSeek, GitHub and the general secret/value. |
| V6 | Who may manage the vault, models and profiles? | **A person who may manage the space**; others see what a profile grants but never a value; an agent sees neither. Assignment of a profile to an agent: the same manager, or also who may approve. |
| V7 | Do profiles own limits? | **No.** Wall limits and the daily cap stay with the computer or the account; a profile or a route never raises them; usage is shown in Models and on the agent. |
| V8 | How does a window agent get a profile? | **Factkeep opens it with `factkeep launch`**, and the app's **Open Claude Code** / **Open Codex** does the same; a window opened by hand keeps its own environment. |
| V9 | Are there hosted Factkeep models? | **Yes, in the cloud slice**, as a provider that needs no key and is billed to the account; a desktop space keeps bring-your-own keys. |
| V10 | May a route add a provider without a new yes? | **No for profiles that use it**: the profile shows the new destination and a person says yes before words may go there. |
| V11 | Is a desk vault shared between local spaces? | **Yes**: one vault for this Mac, used by all its spaces; a local space moved to the cloud takes only the entries a person chooses. |

## What this plan does not decide

The account, billing, cloud service and self-hosted deployment itself (see the accounts plan); prices of models beyond what the trial measured; the exact list of service recipes in each slice; OAuth subscription sign-in, several accounts per provider and cross-protocol translation in the first router; a shared space vault; the phone; Windows and Linux runners. Each is either in a later slice or an owner decision above.

## Existing docs and code this concept rests on

- Plans and user docs: [No login until you want one](accounts-and-cloud.md), [Agents that run by themselves](../agents-that-run.md), [DeepAgent](../deepagent.md), [Limits](../limits.md), [People and agents](../people.md), [Settings and plugins](../settings.md), [Backup](../backup.md).
- Kits: [the DeepSeek Harness](../../kits/dsh/README.md), [the shop plugin](../../kits/shop-plugin/README.md).
- Code: `crates/cli/src/runner/rules.rs` (`env`, `model`, `model_at`, `key`, `tokens_per_day` in `runner.toml`), `setup.rs` (the questions), `harness.rs` and `mod.rs` (the proxy adds the model key; tool `env` from a bundle), `web/app/agents/set-up.tsx` and `its-settings.tsx` (what the page shows today), `desktop/src/` (the app and the native dialogs).
- The external reference: [9Router](https://github.com/decolua/9router) and its architecture note, read on 1 January 2027 for the gateway, routes, fallback and usage ideas.
