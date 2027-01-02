# Tasks — simplify agent access

## 1. Contract and plan

- [x] 1.1 Write the deltas for `agent-profiles`, `model-router` and `vault`, and the wording of the open `built-in-agents` change. Done when `pnpm exec openspec validate simplify-agent-access --strict` passes.
- [x] 1.2 Record the design: fields move onto the agent, the space keeps one default model, old profiles migrate once, tokens become agent tokens. Done with `design.md`.

## 2. Failing tests first

- [x] 2.1 Rewrite `crates/cli/tests/server/access.rs` for the new API: default model, agent access, grants and hosts, launch and runner without a provider key, and the old-settings migration. Done when the tests fail on the old server and pass on the new one.
- [x] 2.2 Rewrite the launch, router, set-up, boxed and shapes tests for agent names and agent tokens (`launch.rs`, `router.rs`, `set_up.rs`, `boxed.rs`, `shapes.rs`). Done when `cargo test -p factkeep --test server -- access:: launch:: router:: set_up:: shapes::` is green.
- [x] 2.3 Update the web tests: `web/app/access`, `web/app/agents/its-settings.test.tsx`, `face.test.tsx`, `new-agent.test.tsx`, `setup.test.tsx`, `settings-show.test.ts` and `web/client/shapes.test.ts`. Done when `pnpm --dir web test` and `pnpm --dir web types` are green.

## 3. Server: shapes, migration and router

- [x] 3.1 Replace the profile shapes with `AgentAccessView`, `AgentAccessAsk`, `DefaultModelAsk`; change `VaultEntry.agents`, `RouteView.agents/default`, `ModelsView.default_model`, `UsageView.by_agent`, `LaunchPreview.agent/name` and `ResolvedRun.agent`. Done when `cargo check -p factkeep-server` is green.
- [x] 3.2 Make settings format 2: agent access and grants, the space's default model, usage by route and agent, and a one-time migration of profiles (assigned agents, members of Default, and named profiles with no route). Done when the migration test in `access.rs` passes.
- [x] 3.3 Add `/v1/agent/access`, `/v1/do/agent.access.set` and `/v1/do/model.default.set`; remove `/v1/profiles`, `profile.add/change/remove` and `agent.profile.set`; keep the route yes and the used-entry refusal, naming agents. Done when the API table and `docs/openapi.json` match: `cargo xtask openapi`.
- [x] 3.4 Make tokens agent tokens (`fka_`, "factkeep agent token"); the router resolves the agent's current model on each call and ends a token whose model is removed. Done when the router tests pass.
- [x] 3.5 Remove profile fields from `AgentLine` and `AgentSetup`; update members and the offered agents. Done when `cargo test -p factkeep-server` is green.

## 4. CLI and web

- [x] 4.1 `factkeep launch <agent>` accepts a short name or key, asks `/v1/launch?agent=...` and `/v1/ask/launch`, and its preview names the agent and never a profile. Done when `launch::` tests pass.
- [x] 4.2 The runner resolves the agent's access (`runner/access.rs`) and setup writes `agent` and `route` in its `--json` answer. Done when `set_up::` and the boxed tests pass.
- [x] 4.3 Web: Access is Vault + Models; Models shows the default model and Another model; an agent's Settings has **Model & access**; the agent page has its own **Open Claude Code**; the Profiles page and the Profile field/row are gone. Done when `pnpm --dir web test` and `pnpm --dir web types` are green.
- [x] 4.4 Docs: `docs/settings.md`, `docs/agents-that-run.md`, `docs/commands.md`, `docs/people.md`, `docs/deepagent.md`. Done when no profile is named as a concept in them.

## 5. Guards and evidence

- [x] 5.1 Every test carries its `/// Scenario:` or `// Scenario:` mark that a living or open spec names, and every living scenario has a test. Done when `cargo xtask check` reports no scenarios finding.
- [x] 5.2 Run the targeted red and green tests, the web tests and types, `cargo xtask check` and `pnpm exec openspec validate simplify-agent-access --strict`, and record them in `verification.md`. Done when `verification.md` has Red, Green and Not run.
