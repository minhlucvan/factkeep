# Tasks

## 1. Spec and failing tests

- [x] 1.1 Server test for the browser first run: the ready page has one Open button to Home, no key to save, no admin prompt; a bad name makes no space. File: `crates/cli/tests/server/spaces.rs`. Test: `cargo test -p factkeep --test server spaces::`
- [x] 1.2 Desktop tests: first open asks nothing and shows Home; later open lands on Home. File: `desktop/tests/packed.rs`. Test: `cargo test --manifest-path desktop/Cargo.toml` and the packed first-start and later-start tests
- [x] 1.3 Web tests: Home offers writing and pages; waiting shows only when something waits; read-only hides writing; personal/team frame decisions; a personal page has no Draft/Approve line; a new space shows no account, key or assistant entry. Files: `web/app/welcome/index.test.tsx`, `web/app/frame/personal.test.ts`, `web/app/page/state.test.tsx`. Test: `pnpm --dir web test`

## 2. Server and landing

- [x] 2.1 `/begin` copy without the admin bullet; the ready page, its script and `space.rs::make` without the admin prompt; Open leads to the space's Home. Test: `cargo test -p factkeep --test server spaces::`
- [x] 2.2 Sign-in defaults and window sign-in lead to Home; add `/home` to the app's route list. Files: `crates/server/src/page.rs`, `crates/server/src/web.rs`, `crates/server/src/texts.rs`. Test: `cargo test -p factkeep --test server`
- [x] 2.3 Ready page without a key to save: the key panel and copy script are gone; the hidden sign-in form still signs the browser in; Open leads to Home. Files: `crates/server/src/begun.html`, `crates/cli/tests/server/spaces.rs`. Test: `cargo test -p factkeep --test server spaces::`

## 3. Desktop zero-setup

- [x] 3.1 Desktop HTTP helper makes the first space (`My space`) with the system name and falls back to `You`. File: `desktop/src/line.rs`. Test: packed first-start test
- [x] 3.2 `main.rs`/`window.rs`: start the server and make a first space before the window opens; sign in at once, while the window still loads its empty page; no folder chooser; the watcher keeps the server alive and handles restarts. Files: `desktop/src/main.rs`, `desktop/src/window.rs`, `desktop/src/server.rs`, `desktop/src/mac.rs`. Test: `cargo test --manifest-path desktop/Cargo.toml` and the packed tests

## 4. Web

- [x] 4.1 Home route, page and style; sidebar Home link and `g h`; Write a page, pages list, waiting block only when non-zero, read-only handling. No assistant, account, sign-in or key entry sits on Home. Files: `web/app/welcome/`, `web/app/app.tsx`, `web/app/frame/side.tsx`, `web/app/looks.ts`, `web/app/commands.json`, `web/app/by-keys/index.tsx`. Test: `pnpm --dir web test`
- [x] 4.2 `isPersonalSpace` and calm frame: hide Team/Company/checklist/PeopleHere/Set up this space for a personal space; keep team spaces as before. Files: `web/app/frame/personal.ts`, `web/app/frame/side.tsx`, `web/app/space/index.tsx`, `web/app/space/first-steps.tsx`, `web/app/today/today.tsx`. Test: `pnpm --dir web test`
- [x] 4.3 A personal page carries no “Draft, only you wrote here” or “Approve” line; the page tree and new-page place are called Pages. Files: `web/app/page/state.tsx`, `web/app/page/judged.tsx`, `web/app/frame/place-items.ts`, `web/app/new-page-window.tsx`, `web/app/frame/place-menu.tsx`. Test: `pnpm --dir web test`
- [x] 4.4 No assistant entry on Home: the old Add an assistant link led to a terminal, sign-in code and model-key flow; removed from the first day. Files: `web/app/welcome/index.tsx`, `web/app/welcome/home.css`, `web/app/welcome/index.test.tsx`. Test: `pnpm --dir web test`
- [ ] 4.5 Bring the old browser walks that still set up admin from `.steps` in a bare space in line with the calm frame. File: `crates/cli/tests/server/walk/frame.rs` (also `admin_starts_where_the_steps_are`). Test: `cargo test --release -p factkeep --test server walk:: -- --ignored --test-threads=1`

## 5. Docs, direction, app and gate

- [x] 5.1 Update `docs/desktop.md` and `docs/start.md`; a release user is not told to choose a folder, save a key or build from source first. Test: `cargo xtask check`
- [x] 5.2 Record the owner's direction: free account-free desktop, try first, normal cloud accounts, no keys for people, account-based assistants. Files: `knowledge/decisions/D-desktop-is-free-and-no-key-stands-first.md`, `docs/plans/accounts-and-cloud.md`. Test: `cargo xtask check` and `cargo xtask index`
- [x] 5.3 Build the web app into the program: `cargo xtask app`; type-check and test the web: `pnpm --dir web test`. The first load stays under its 200 KB budget.
- [x] 5.4 Run the full gate: `cargo xtask verify`; run the packed first-start and later-start tests; walk the real app and record it in `verification.md`.
