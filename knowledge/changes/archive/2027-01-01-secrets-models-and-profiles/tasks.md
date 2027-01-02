# Tasks

## 1. Contract and records

- [x] 1.1 Write the implementation contract in design.md, the specs of vault, model-router and agent-profiles, and this list; validate with pnpm exec openspec validate secrets-models-and-profiles --strict --no-interactive
- [x] 1.2 Keep the mockups and plan in step where this pass is narrower (Through Factkeep, pricing, native Open): docs/plans/secrets-models-and-profiles.md and the mockup note.

## 2. Vault, Models, Profiles and resolution (server)

- [x] 2.1 crates/server/src/access: vault.db and per-space settings.db, sealed secrets with aws-lc-rs and a master key (env, macOS Keychain, key file), presets, slugs, validation, profile tokens. Tests: cargo test -p factkeep-server --lib access
- [x] 2.2 Reads and actions in api/table.rs: /v1/vault, /v1/models, /v1/profiles, /v1/do/vault.add|replace|remove, route.add|change|remove (needs_yes), profile.add|change|remove, agent.profile.set; role guards and no value leaks. Tests in crates/cli/tests/server/access.rs: cargo test -p factkeep --test server access
- [x] 2.3 Resolution doors: POST /v1/ask/runner, POST /v1/ask/launch, GET /v1/launch preview; auth refuses browser cookies and agent keys; profile tokens only in resolution answers. Tests in access.rs.
- [x] 2.4 AgentLine profile fields in crates/team shapes, members::agents_of and offered::AgentSetup; shapes.ts and shapes tests; cargo xtask openapi regenerated; cargo test -p factkeep-server --lib api::openapi and crates/cli/tests/server/shapes.rs.
- [x] 2.5 Cleanup after tests: test harness sets FACTKEEP_VAULT_KEY; backup copies vault.db and settings.db and not the master key. Tests: server backup test, server access tests.

## 3. Model router

- [x] 3.1 crates/server/src/router: the two doors, profile-token auth (via Server::route_plan), model rewriting, provider key headers, fallback rules, streaming bridge, OpenAI /models. Unit tests with a loopback stand-in upstream: cargo test -p factkeep-server --lib router
- [x] 3.2 Wire routes in api/table.rs (Needs::Nothing, Holds::Other) and Server::route_plan / note_usage to access; add Forward timeout/went_out options in crates/store-remote and the boundary row. Tests: crates/cli/tests/server/router.rs
- [x] 3.3 Usage recorded per UTC day, route, profile and agent; Models reads show today's tokens and calls. Tests in access.rs and router.rs.

## 4. Runner and CLI

- [x] 4.1 crates/cli runner: profile resolution at start (POST /v1/ask/runner with computer/person login), plan from ResolvedRun, via_router, model config skipped, env/tools/hosts; legacy runner.toml path untouched. Tests: cargo test -p factkeep --bin factkeep runner
- [x] 4.2 runner setup: profile path with three questions and no key/model/model_at in runner.toml; legacy path without a profile; rules::set_up migration. Tests: cargo test -p factkeep --test server set_up
- [x] 4.3 factkeep launch <profile> -- <program>: ask /v1/ask/launch, scrub env, set router/model variables and grants, exec; --show/--json preview; refused for agent logins. Tests: crates/cli/tests/server/launch.rs and unit tests. docs/commands.md updated.
- [x] 4.4 Proxy: router mode (via_router) allows the loopback router origin and uses the profile token; asked::checked and tokens_per_day kept; old proxy tests green. Tests: cargo test -p factkeep --bin factkeep proxy and one boxed profile test if practical.

## 5. Web

- [x] 5.1 web/app/access: Vault, Add a service/provider, Models, Profiles list and detail, LaunchDialog; reads/actions per design; manager gating; no secret kept. Tests: pnpm --dir web exec vitest run app/access
- [x] 5.2 Settings window Access group and deep links; questions.ts, using.tsx, client/shapes.ts; agent page profile row and menu; new-agent profile; setup copy. Tests: pnpm --dir web test and pnpm --dir web run types
- [x] 5.3 cargo xtask app; first load stays under 200 KB; crates/review/built committed.

## 6. Docs, gate and commit

- [x] 6.1 Docs and changelog: docs/agents-that-run.md, docs/deepagent.md, docs/settings.md, docs/limits.md, docs/people.md, docs/backup.md, docs/commands.md, docs/plans/secrets-models-and-profiles.md, CHANGELOG.md; the still-open offer-built-in-agents scenarios updated. Test: cargo xtask check
- [x] 6.2 Walk the CLI and the server end to end through the real binary and loopback stand-ins: a vault provider, route and profile; assign to an agent; runner setup takes the profile path; factkeep launch runs a fake claude with the profile env; a bad or missing key and a removed grant are refused. The browser of the built app was not walked by hand: see verification.md
- [x] 6.3 Run the full gate cargo xtask verify as a managed background job; record its output in verification.md; commit on release/0.5 without push, tag or release.

## Workflow follow-up

- Record the decision notes for the vault and profile tokens, and archive the change with cargo xtask archive secrets-models-and-profiles after the owner reads the result.