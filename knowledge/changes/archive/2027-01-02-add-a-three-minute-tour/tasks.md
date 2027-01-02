# Tasks

## 1. Contract and failing tests

- [x] 1.1 Write the proposal, the `tour` spec, the design and these tasks; validate the change. Test: `pnpm exec openspec validate add-a-three-minute-tour --strict --no-interactive`
- [x] 1.2 Web tests for Home: a new space shows Get started and a link to `/tour`; a returning space lists pages before a quiet tour link and has no Get started section; a new space still shows no account, sign-in, key or assistant setup. File: `web/app/welcome/index.test.tsx`. Test: `pnpm --dir web exec vitest run app/welcome/index.test.tsx` — keep the red output in `verification.md`.
- [x] 1.3 Web tests for the tour: five steps in order, the first step, the ending for a writer, the ending for a reader, and no setup on any step. File: `web/app/tour/index.test.tsx`. Test: `pnpm --dir web exec vitest run app/tour/index.test.tsx` — keep the red output.
- [x] 1.4 Server route test: add `/tour` to the app's answers meta and the loop of app addresses. File: `crates/cli/tests/server/app.rs`. Test: `cargo test -p factkeep --test server app::the_app_has_every_address_and_its_files_are_kept` — red before the route exists.

## 2. Server route

- [x] 2.1 Add `/tour` to `PAGES_OF_APP` and `is_page` in `crates/server/src/web.rs`, and to the people-only text route in `crates/server/src/texts.rs`. Test: `cargo test -p factkeep --test server app::the_app_has_every_address_and_its_files_are_kept`.

## 3. Web

- [x] 3.1 Build the tour at `web/app/tour/index.tsx` with its CSS and lazy part in `web/app/app.tsx`. It has five steps, “Step n of 5 · about 3 minutes”, Skip tour, Back/Next, static labelled examples, and a last step with Back to Home plus Write your first page when `useNewPage()` is available. No custom key listener and no request. Test: `pnpm --dir web exec vitest run app/tour/index.test.tsx`.
- [x] 3.2 Restore **Get started** on a new Home with the **Take the 3-minute tour** card, and add the quiet everyday tour link below a returning space's pages, in `web/app/welcome/index.tsx` and `home.css`. Test: `pnpm --dir web exec vitest run app/welcome/index.test.tsx`.
- [x] 3.3 Type-check, rebuild the embedded app and check the first-load budget. Test: `pnpm --dir web run types` and `cargo xtask app` — it prints the app parts and `crates/review/built has 553 files` without a first-load error.

## 4. Docs, direction and checks

- [x] 4.1 Say how to start the tour in `docs/desktop.md`, add the CHANGELOG entry, and record why the tour comes before a seeded demo space. Files: `docs/desktop.md`, `CHANGELOG.md`, `knowledge/decisions/D-a-tour-guides-the-first-day.md`; reconcile the “tour space” wording in `open-without-setup` and `CHANGELOG.md`. Test: `cargo xtask check`.
- [x] 4.2 Refresh `knowledge/00 Index.md` with `cargo xtask index`.

## 5. Verification

- [x] 5.1 Format and run the full gate. Test: `cargo fmt --all` and `cargo xtask verify` (run as a managed background job, not with `nohup`). Record the real output in `verification.md`.
- [x] 5.2 Walk the built app: fresh Home with Get started, open the tour, move through the steps, Skip tour, the last step's Write your first page, and Back to Home. Check the tour adds no page until the ending writes one. Update the trial bundle, take screenshots and record it in `verification.md`.
- [x] 5.3 Commit the verified change on `release/0.5`. Do not push, tag or release without the owner's word.