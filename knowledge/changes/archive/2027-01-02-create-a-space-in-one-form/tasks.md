# Tasks

Filled in as the work lands; see verification.md for red/green evidence and what did not run.

## 1. Change and pre-archive tests

- [x] 1.1 Proposal, design and these tasks; `create-a-space` delta at `specs/create-a-space/spec.md` (validated; the main spec is written when `create-a-space-with-an-assistant` is archived first).
- [x] 1.2 Pre-archive scenario tests for `create-a-space-with-an-assistant`: `web/app/frame/account.test.ts`, `web/app/handed.test.ts`, `crates/cli/tests/server/create_space.rs` (and `mod create_space` in `tests/server/main.rs`). Test: `pnpm --dir web exec vitest run app/frame/account.test.ts app/handed.test.ts` and `cargo test -p factkeep --test server -- create_space::`.

## 2. Web: the one form over Home

- [x] 2.1 `web/app/create-space/window.tsx` (the dialog over Home at `/home?create-space`, closing to `/home`), Home lazy-loads the front file, and `web/app/app.tsx` drops the `/create-space` part and route. Test: `web/app/create-space/window.test.tsx`, `web/app/welcome/index.test.tsx`.
- [x] 2.2 The form in `web/app/create-space/index.tsx` and CSS: order Name → prompt → files → How to make it? → Create space; default prompt with Reset; plain / Built-in / Claude (+ Claude Code / Cowork); no Start with AI, Assistant or Create space and task. Test: `web/app/create-space/create-space.test.tsx`.
- [x] 2.3 `space.ts`: `DEFAULT_PROMPT`, `promptOf`, `onboardingText` default, `forAgent`, `planFirst`, `claudeFiles`; the old empty fallback goes. Test: `web/app/create-space/space.test.ts`.
- [x] 2.4 `build.ts`: `prepareOnboarding` (space → files → job), `handOver` (`task.change` + `task.give { plan: true }`), `runBuiltIn` (key check, desktop check, `agent.begin` + `agent.start`), `addClaude` / `startClaude` / `moveToClaude` (`agent.window` + `agent.prompt`), no key in any payload. Test: `web/app/create-space/build.test.ts`.
- [x] 2.5 Entries lead to `/home?create-space`: Home Get started and the quiet link (+ tour card copy), Settings → Space, the space menu's New space, Bring in notes; Home greets with `ownName`. Files: `web/app/welcome/index.tsx` + test, `web/app/settings/index.tsx`, `web/app/frame/account.tsx` + test, `web/app/bring-in/index.tsx`. (`questions.ts::newAddress` was done by c4c6-web.)

## 3. Server guard tests (in my file, no server code change expected)

- [x] 3.1 `crates/cli/tests/server/create_space.rs`: the Built-in flow hands the task at once and starts admin with a desktop present; the key-missing and no-desktop cases; the Claude agent, window yes, prompt and To do task; the prompt names space, task, prompt, files and join and holds no secret.

## 4. Verification and docs

- [x] 4.1 Run the targeted web tests, the whole web suite, `pnpm --dir web types`, `cargo test -p factkeep --test server -- create_space::`, `cargo xtask check` and `pnpm exec openspec validate create-a-space-in-one-form --strict --no-interactive`; all green (see verification.md). The old `Creating a space without AI is the default on the page` scenario is kept (its words updated for the one form) in the MODIFIED requirement 1 with its marker on the plain-form test, so no marker needs removing between the two archives.
- [x] 4.2 The lead built the app (`cargo xtask app`) and ran the full `cargo xtask verify`: `verify passed`; server 1019 passed, web 230 files/1390 tests passed, desktop 35 unit passed, openspec 98 passed. The built-app walks (`walk::frame::a_new_space_is_made_in_one_form_and_no_key_is_shown`, `walk::a_person_looks_after_spaces`) passed in real Chrome.
- [x] 4.3 Docs updated by the lead (README, CHANGELOG, docs/start.md, docs/people.md, docs/settings.md) and the create-a-space decision note amended; the old change `create-a-space-with-an-assistant` was archived first.
