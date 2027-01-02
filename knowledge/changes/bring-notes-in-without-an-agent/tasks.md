# Tasks

## 1. Contract and failing tests

- [x] 1.1 Write the proposal, the `notes-import` spec, the design and these tasks; validate the change. Test: `pnpm exec openspec validate bring-notes-in-without-an-agent --strict --no-interactive`
- [x] 1.2 Web tests for Home: a new space's Get started links “Bring in notes” to `/bring-in`; an everyday Home lists its pages before a quiet “Bring in notes from a folder” link; no account, sign-in, key or assistant appears. File: `web/app/welcome/index.test.tsx`. Test: `pnpm --dir web exec vitest run app/welcome/index.test.tsx` — keep the red output in `verification.md`.
- [x] 1.3 Web tests for the import: scanning lists only ordinary Markdown notes and counts the rest out; risky names are marked and start unticked; import saves ordinary pages under a free source folder with titles and Markdown text and sends no other action; a taken source name gets a new folder; read-only shows no chooser. Files: `web/app/bring-in/plan.test.ts`, `web/app/bring-in/index.test.tsx`. Test: `pnpm --dir web exec vitest run app/bring-in/plan.test.ts app/bring-in/index.test.tsx` — keep the red output.
- [x] 1.4 Server route test: add `/bring-in` to the app's answers meta and the loop of app addresses. File: `crates/cli/tests/server/app.rs`. Test: `cargo test -p factkeep --test server app::the_app_has_every_address_and_its_files_are_kept` — red before the route exists.

## 2. Server route

- [x] 2.1 Add `/bring-in` to `PAGES_OF_APP` and `is_page` in `crates/server/src/web.rs`, and to the people-only text route in `crates/server/src/texts.rs`. Test: `cargo test -p factkeep --test server app::the_app_has_every_address_and_its_files_are_kept`.

## 3. Web

- [x] 3.1 Build `web/app/bring-in/plan.ts`: scan Markdown names and sizes with the 2 MB, skipped-folder, hidden-file and 500-note rules; mark risky names; choose a free source prefix; derive keys and titles; save chosen notes with `POST /v1/do/page.save` through the person's own login and report failures. Test: `pnpm --dir web exec vitest run app/bring-in/plan.test.ts`.
- [x] 3.2 Build the `/bring-in` page in `web/app/bring-in/index.tsx` with its CSS and lazy part in `web/app/app.tsx`: folder picker, review list with counts, ticks and warnings, working progress and done state with links; no chooser or import for someone who may only read. Test: `pnpm --dir web exec vitest run app/bring-in/index.test.tsx`.
- [x] 3.3 Add the **Bring in notes** card to a new Home's Get started, the quiet **Bring in notes from a folder** link to an everyday Home, and **Bring in notes** to Settings → Space. Files: `web/app/welcome/index.tsx`, `web/app/welcome/home.css`, `web/app/settings/index.tsx`. Test: `pnpm --dir web exec vitest run app/welcome/index.test.tsx`.
- [x] 3.4 Type-check, rebuild the embedded app and check the first-load budget. Test: `pnpm --dir web run types` and `cargo xtask app` — it prints the app parts and `crates/review/built has 557 files` without a first-load error.

## 4. Docs, direction and checks

- [x] 4.1 Describe the copy import in `docs/desktop.md`, add the CHANGELOG entry, and record why a reviewed copy comes before app-owned two-way sync in `knowledge/decisions/D-bring-in-a-copy-first.md`; update the “Not in this entry yet” line. Test: `cargo xtask check`.
- [x] 4.2 Refresh `knowledge/00 Index.md` with `cargo xtask index`.

## 5. Verification

- [x] 5.1 Format and run the full gate. Test: `cargo fmt --all` and `cargo xtask verify` (run as a managed background job, not with `nohup`). Record the real output in `verification.md`.
- [x] 5.2 Walk the built app: open `/bring-in` from a new Home's Get started, choose a real folder of invented Markdown notes, review the names and warnings, press **Bring in N notes**, confirm ordinary pages, titles, text, subfolders, the folder path and the quiet link after returning Home; check the chosen folder is unchanged and that a second import makes `-2` rather than overwriting. Update the trial bundle, take screenshots and record it in `verification.md`.
- [x] 5.3 Commit the verified change on `release/0.5`. Do not push, tag or release without the owner's word.