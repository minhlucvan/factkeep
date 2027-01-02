# Simplify agent access: no profiles

## Why

The owner's comment C5 (2 January 2027) says Access and the agent's profile are too complex, and that the profile
concept may not be needed: a person had to learn Vault, Models, Profiles, Default, an assignment and a launch dialog
before one agent could answer. The approved plan ([onboarding-fix-plan.md](../../../../docs/plans/onboarding-fix-plan.md)
section 5, D8/D9/D12) drops the profile layer: Vault keeps keys and values, Models keeps one default model, and what an
agent may use — model, services and secrets, hosts — lives on the agent's own Settings.

## What changes

- **Profiles go from the app and its API.** There is no Profiles page, no Default profile, no Assign an agent, no
  Profile row or field on an agent, and no `/v1/profiles`, `profile.add/change/remove` or `agent.profile.set`.
- **Settings → Access has two pages:** Vault (keys, services, secrets and values, as before) and Models (one default
  model — DeepSeek · deepseek-flash unless another route is chosen — with named routes under Another model).
- **An agent's Settings → Model & access** holds its model (the default model, another route, or none), its grants
  (Environment or Tools only) and its hosts. Only a manager changes them.
- **Window launch is the agent's own button.** `factkeep launch <agent> -- claude` opens the program with an agent
  token (not a provider key), the agent's environment grants, and the same outside-the-wall warning. The preview and
  command name the agent, never a profile.
- **Existing spaces migrate without loss or widening.** Each agent gets its old profile's route, grants and hosts
  copied into its own access; members of Default follow Default's model and get Default's grants and hosts. An agent
  whose old profile had no route keeps no model. Old profile tokens no longer open the router.
- **Every security rule stays:** the provider key never reaches an agent (the router adds it); a tools-only secret
  never reaches the environment; reserved or malformed env names are refused; a host of a model provider is never
  granted; only managers change access; agents never read Vault, Models or an agent's access; a change applies at the
  next start; a removed model ends its token.
- **Open change wording:** the open `built-in-agents` change names an agent's own access instead of a profile.

## Out of scope

- One-click setup, the single agent page, the Create a space form and the tour: those are later stages of
  [onboarding-fix-plan.md](../../../../docs/plans/onboarding-fix-plan.md) and stay in their own changes. This change keeps
  the current setup page and runner behavior; it only removes the profile layer they named.
- Any change to what may be kept in Vault, or to the rules of the wall, fallback, approval or the router's fallback
  behavior.
- A cloud account, hosted runner or billing.
- The first-screen files and wording the lead owns (C1), README, CHANGELOG, `docs/start.md`, `docs/desktop.md` and
  `docs/plans/**`.

## Which crate owns it

`crates/server` owns the API shapes, the settings migration, tokens, the router and the vault user lists;
`crates/cli` owns `factkeep launch` and the runner's access resolution; `web/` owns the screens. No new import rule
is needed: the server already depends on what it needs, and the CLI keeps its existing access to the server.
