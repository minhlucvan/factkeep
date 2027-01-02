# Tasks

## 1. Proposal and tests

- [x] 1.1 Rewrite the proposal, the `create-a-space` spec, the design, the decision and these tasks around the onboarding task; validate. Test: `pnpm exec openspec validate create-a-space-with-an-assistant --strict --no-interactive`
- [x] 1.2 Tests for scanning, keys, the plain copy, the onboarding text and the job/assignment payloads. File: `web/app/create-space/space.test.ts`. Test: `pnpm --dir web exec vitest run app/create-space/space.test.ts`
- [x] 1.3 Tests for `prepareOnboarding`: the space is made first, the files are kept in it, a plan-first task for admin is begun and not handed over. File: `web/app/create-space/build.test.ts`.
- [x] 1.4 Tests for the form and the done screen, Home, and the hidden area. Files: `web/app/create-space/create-space.test.tsx`, `web/app/welcome/index.test.tsx`, `crates/server/src/listing/tests.rs`.

## 2. Server

- [x] 2.1 Keep `/create-space` in the app and server route lists, `space-builds/` hidden from lists and pages there saveable by key. Files: `crates/server/src/web.rs`, `crates/server/src/texts.rs`, `crates/server/src/listing.rs`, `crates/server/src/editor.rs`.

## 3. Web

- [x] 3.1 Rewrite `web/app/create-space/space.ts`: scan, keys, plain copy, `onboardingText`, `onboardingJob`, `forAdmin`; remove the old plan reading/validation, brief and app-side build.
- [x] 3.2 Rewrite `build.ts`: `prepareOnboarding` creates the space, keeps the files in it and makes the onboarding job with `job.begin` and `task.change`; remove the old staging reads and drop code.
- [x] 3.3 Rewrite `index.tsx` and its CSS: form only; with AI on, **Create space and task** makes the space, stages files, makes the task and opens its page in the new space; remove the build page, plan review and Ask for changes UI.
- [x] 3.4 Keep the entries in Home, Settings, Bring in notes and the space menu; the route at `/create-space` needs no query.
- [x] 3.5 Type-check, rebuild the embedded app and check first load. Test: `pnpm --dir web run types`, `cargo xtask app`.

## 4. Docs, direction and checks

- [x] 4.1 Rewrite the Create a space section of `docs/desktop.md`, the CHANGELOG entry, the decision note `D-a-space-is-created-first-with-an-onboarding-task.md`, and refresh `knowledge/00 Index.md` with `cargo xtask index`.
- [x] 4.2 Run `cargo xtask check` and OpenSpec validation.

## 5. Verification

- [x] 5.1 Walk the built app: a plain space with mixed files; then a new space with AI — the task page opens, the files are inputs, the task is handed over, the plan comes in the normal plan page, it is approved, and admin builds the space. Record what happened in `verification.md`.
- [x] 5.2 Run `cargo fmt --all` and the full gate with `cargo xtask verify` as a managed background job; record the real output in `verification.md`.
- [x] 5.3 Commit the verified change on `release/0.5`; do not push, tag or release.