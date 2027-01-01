# Tasks

## 1. Proposal and failing tests

- [x] 1.1 Write the proposal, the `create-a-space` spec, the design and these tasks; validate the change. Test: `pnpm exec openspec validate create-a-space-with-an-assistant --strict --no-interactive`
- [x] 1.2 Web tests for the pure rules: scanning folders and files of every kind, the plain copy (folders kept, loose files at the top, Markdown pages and file pages, collisions), plan reading and refusal, the task goal and brief, and creating a space from an approved plan. File: `web/app/create-space/space.test.ts`. Test: `pnpm --dir web exec vitest run app/create-space/space.test.ts`
- [x] 1.3 Web tests for the page: Start with AI off by default, assistant choice and instruction when on, manager-only refusal, waiting, plan review, unusable plan, asking for changes and the done screen. File: `web/app/create-space/create-space.test.tsx`. Test: `pnpm --dir web exec vitest run app/create-space/create-space.test.tsx`
- [x] 1.4 Web test for Home: Get started links Create a space and still shows no key or account. File: `web/app/welcome/index.test.tsx`. The space menu's New space was walked in the built app instead of a unit test (step 5.2).
- [x] 1.5 Server tests: the app's answers meta has `/create-space` and not `/clean-space`; `space-builds/` is not listed but can be saved. Files: `crates/cli/tests/server/app.rs`, `crates/server/src/listing/tests.rs` (or the page tests).

## 2. Server

- [x] 2.1 Swap `/clean-space` for `/create-space` in `crates/server/src/web.rs` and `crates/server/src/texts.rs`; hide `space-builds/` in `crates/server/src/listing.rs`; let `crates/server/src/editor.rs` save pages there.

## 3. Web

- [x] 3.1 Build `web/app/create-space/space.ts`: file scan, key helpers, plain copy, brief, task goal, plan parsing and validation, home and purpose text, creating the new space from an approved plan.
- [x] 3.2 Build `web/app/create-space/build.ts`: staging (bytes, folder artifact, brief, task), starting a build, asking for changes, reading kept bytes, dropping the plan and brief to the trash (the hidden folder artifact stays hidden).
- [x] 3.3 Build `web/app/create-space/index.tsx` and its CSS: name, attachments, Start with AI, assistant choice, instruction, working and done screens; the build page with waiting, plan review, unusable plan, ask for changes and approval; manager-only refusal. The purpose is an ordinary `about` page, so a new space has nothing waiting.
- [x] 3.4 Wire `/create-space` as its own lazy part; replace the Make a clean space entry in Home, Settings and Bring in notes; make the space menu and Settings' New space open `/create-space`; remove the old clean-space code, looks and entries.
- [x] 3.5 Type-check, rebuild the embedded app and check first load. Test: `pnpm --dir web run types`, `cargo xtask app` — reports `the first load` and the part sizes.

## 4. Docs, direction and checks

- [x] 4.1 Describe Create a space and Start with AI in `docs/desktop.md`; replace the CHANGELOG entry; record the decision in `knowledge/decisions/D-an-assistant-plans-a-new-space.md`.
- [x] 4.2 Refresh `knowledge/00 Index.md` with `cargo xtask index`; run `cargo xtask check` and OpenSpec validation.

## 5. Verification

- [x] 5.1 Format (`cargo fmt --all`) and run the full gate with `cargo xtask verify` as a managed background job; record the real output in `verification.md`.
- [x] 5.2 Walk the built app: create a space without AI with mixed files; then start one with AI, see the task, have a plan written through the same API (the trial has no model connected — say so), review it, ask for changes, approve, and confirm the new space, its pages and that no key was shown.
- [x] 5.3 Commit the verified change on `release/0.5`; do not push, tag or release.
