# Tasks

## 1. Failing web tests

- [x] 1.1 Web tests for the invite sign-in link and its words, the space menu with no key entry, and the Logins and keys branch (a person gets a link, an agent keeps its key). Files: `web/app/settings/invite.test.tsx`, `web/app/frame/account.test.ts`, `web/app/logins/link.test.tsx`. Test: `pnpm --dir web exec vitest run app/settings/invite.test.tsx app/frame/account.test.ts app/logins/link.test.tsx` showed 4 failed and 1 passing (the existing agent-key guard) before the screens changed.

## 2. Implementation

- [x] 2.1 One sign-in link part and its words: `web/design/sign-in-link.ts` and `web/design/sign-in-link.tsx`; invite shows the link with Copy link and never the key (`web/app/settings/invite.tsx`). Test: `pnpm --dir web exec vitest run app/settings/invite.test.tsx`.
- [x] 2.2 The space menu loses “Add one with a key” and keeps Invite a person and New space, as a pure `accountGroups` (`web/app/frame/account.tsx`). Test: `pnpm --dir web exec vitest run app/frame/account.test.ts`.
- [x] 2.3 Logins and keys shows a sign-in link for a `people/…` name and keeps the key for an `agents/…` name (`web/app/logins/index.tsx`, `web/app/logins/logins.ts`). Test: `pnpm --dir web exec vitest run app/logins/link.test.tsx`.

## 3. Guards and walks

- [x] 3.1 Add the fieldless fallback check for a stranger to the existing “team-app: Someone is not signed in” test in `crates/cli/tests/server/app.rs`. Test: `cargo test -p factkeep --test server app::` — 28 passed.
- [x] 3.2 Update the ignored browser walks that name the old key flows: the invite dialog in `crates/cli/tests/server/walk/agents.rs` (link ends `/sign-in#fk_…`, Copy link, Done, the secret still signs in), the space menu in `crates/cli/tests/server/walk/frame.rs` (last item is New space, no Add one with a key) and the non-manager menu in `crates/cli/tests/server/walk/walk.js` (no Add one with a key). Test: the test binary compiles (`cargo test -p factkeep --test server app::`), `rustfmt --check` on the Rust files and `node --check` on `walk.js` pass; the walks themselves need a browser and were not run.

## 4. Verification

- [x] 4.1 Type-check the web app: `pnpm --dir web types` reports only C5's in-progress `app/access/**`, `app/agents/**` and `client/shapes.test.ts` errors and none in this change's files; run all web tests: `pnpm --dir web test` passed 225 files and 1359 tests right after implementation, and later failed only in C5 files while C5 was edited.
- [x] 4.2 Validate the change strictly: `pnpm exec openspec validate sign-in-links-for-people --strict` — valid.
- [x] 4.3 Run the repository checks: `cargo xtask check` after `cargo xtask index`; only C5's web check and `agent-profiles`/`model-router` scenario findings remain, and no finding names this change's scenarios.
- [x] 4.4 Record red and green evidence, the not-run items and the doc lines still for the lead in `knowledge/changes/sign-in-links-for-people/verification.md`.

## Workflow follow-up

- The lead updates the docs lines listed in `verification.md` (`docs/people.md`, `docs/settings.md`, `docs/server.md`, `docs/start.md`, `docs/agent-team.md`) and the plan/walk docs.
- The ignored browser walks need a browser and the rebuilt app; they were compiled, not run, in this session.
- The full `cargo xtask verify` was not run while C5 is in progress; archive the change after C1 and C5 are ready and the full gate passes.
