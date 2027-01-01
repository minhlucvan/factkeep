# Tasks

## 1. Contract and failing tests

- [x] 1.1 Write the proposal, the `clean-space` spec, the design and these tasks; validate the change. Test: `pnpm exec openspec validate create-a-clean-space-from-sources --strict --no-interactive`
- [x] 1.2 Web tests for Home: a new space's Get started links “Make a clean space” to `/clean-space` and still shows no account, sign-in, key or assistant. File: `web/app/welcome/index.test.tsx`. Test: `pnpm --dir web exec vitest run app/welcome/index.test.tsx` — keep the red output in `verification.md`.
- [x] 1.3 Web tests for clean spaces: source scan and counts, risky names unticked, over-500 refusal, manager-only refusal, create-space-and-copy (including loose files and a repeated folder name). Files: `web/app/bring-in/clean.test.ts`, `web/app/bring-in/clean-space.test.tsx`. Test: `pnpm --dir web exec vitest run app/bring-in/clean.test.ts app/bring-in/clean-space.test.tsx` — keep the red output.
- [x] 1.4 Server route test: add `/clean-space` to the app's answers meta and the loop of app addresses. File: `crates/cli/tests/server/app.rs`. Test: `cargo test -p factkeep --test server app::the_app_has_every_address_and_its_files_are_kept` — red before the route exists.

## 2. Server route

- [x] 2.1 Add `/clean-space` to `PAGES_OF_APP` and `is_page` in `crates/server/src/web.rs`, and to the people-only text route in `crates/server/src/texts.rs`. Test: `cargo test -p factkeep --test server app::the_app_has_every_address_and_its_files_are_kept`.

## 3. Web

- [x] 3.1 Build `web/app/bring-in/clean.ts`: `scanSources` (multi-source scan with 500 total), `cleanStartsTicked`, `importClean` (folder source prefixes, loose files at top, unique keys, per-note failures) and `createCleanSpaceAndCopy` (calls `/v1/spaces`, then copies through the new-space saver). Add the shared `freeTop` helper to `plan.ts`. Test: `pnpm --dir web exec vitest run app/bring-in/clean.test.ts`.
- [x] 3.2 Build `web/app/bring-in/clean-space.tsx` with its CSS: space-name field, Add folder / Add files, grouped review with counts, ticks, warnings and Remove, Create space with N notes, working and done screens, manager-only refusal, and `startWith` for tests. It calls `/v1/spaces`, ignores the secret, settles the old URL, imports through `new Wire('/s/<address>')`, and links to `/s/<address>/home`. Test: `pnpm --dir web exec vitest run app/bring-in/clean-space.test.tsx`.
- [x] 3.3 Add the **Make a clean space** card to a new Home's Get started (manage only), the Settings → Space entry, the Bring in notes cross-link, and the `/clean-space` route in `web/app/app.tsx` using the existing `BRING_IN` lazy part. Files: `web/app/welcome/`, `web/app/settings/index.tsx`, `web/app/bring-in/index.tsx`, `web/app/app.tsx`. Test: `pnpm --dir web exec vitest run app/welcome/index.test.tsx`.
- [x] 3.4 Type-check, rebuild the embedded app and check the first-load budget. Test: `pnpm --dir web run types` and `cargo xtask app` — it prints the app parts and `crates/review/built has 557 files` without a first-load error.

## 4. Docs, direction and checks

- [x] 4.1 Describe the clean space in `docs/desktop.md`, add the CHANGELOG entry, and record the new-space copy and the deferred AI step in `knowledge/decisions/D-a-clean-space-is-a-new-space-copy.md`; update the “Not in this entry yet” line. Test: `cargo xtask check`.
- [x] 4.2 Refresh `knowledge/00 Index.md` with `cargo xtask index`.

## 5. Verification

- [x] 5.1 Format and run the full gate. Test: `cargo fmt --all` and `cargo xtask verify` (run as a managed background job, not with `nohup`). Record the real output in `verification.md`.
- [x] 5.2 Walk the built app: open `/clean-space` from a new Home's Get started, add a real folder and loose files, review the grouped names and warnings, name the new space, press Create, confirm the new space, its pages, subfolders and loose page, the one-time key is not shown, the source folders are unchanged, and a repeated folder name gets a number. Update the trial bundle, take screenshots and record it in `verification.md`.
- [x] 5.3 Commit the verified change on `release/0.5`. Do not push, tag or release without the owner's word.