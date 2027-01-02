# Tasks

## 1. Spec and failing tests

- [x] 1.1 Server test for the browser first run: the link signs this browser in as “You” in “My space” and lands on Home; the page behind it has nothing to fill in; a browser not signed in gets a fieldless fallback that asks for the owner's link; no key, ready page or admin prompt stands anywhere. Files: `crates/cli/tests/server/spaces.rs`, `crates/cli/tests/server/people.rs`. Test: `cargo test -p factkeep --test server -- spaces:: people::`
- [x] 1.2 Desktop tests: first open asks nothing and shows Home; later open lands on Home. File: `desktop/tests/packed.rs`. Test: `cargo test --manifest-path desktop/Cargo.toml` and the packed first-start and later-start tests
- [x] 1.3 Web tests: Home offers writing and pages; waiting shows only when something waits; read-only hides writing; personal/team frame decisions; a personal page has no Draft/Approve line; a new space shows no account, key or assistant entry. Files: `web/app/welcome/index.test.tsx`, `web/app/frame/personal.test.ts`, `web/app/page/state.test.tsx`. Test: `pnpm --dir web test`

## 2. Server and landing

- [x] 2.1 `/begin` is a page that reads the code behind `#` and sends it on, with no form; `space.rs::make` makes “My space” with “You” (the desktop's names are still taken; a bad one falls back), signs the browser in and redirects to Home; no admin prompt. Test: `cargo test -p factkeep --test server -- spaces::`
- [x] 2.2 Sign-in defaults and window sign-in lead to Home; add `/home` to the app's route list. Files: `crates/server/src/page.rs`, `crates/server/src/web.rs`, `crates/server/src/texts.rs`. Test: `cargo test -p factkeep --test server`
- [x] 2.3 No ready page and no key shown: `begun.html`, `begun.js` and the `/begun.js` route are gone; `space.rs` writes no key into a page; the sign-in page is a fieldless fallback with the link script. Files: `crates/server/src/{space.rs,page.rs,begin.html,begin.js,sign-in.html,gone.html}`, `crates/server/src/api/table.rs`, `crates/cli/tests/server/{spaces,people,logins}.rs`. Test: same

## 3. Desktop zero-setup

- [x] 3.1 Desktop HTTP helper makes the first space (`My space`) with the system name and falls back to `You`. File: `desktop/src/line.rs`. Test: packed first-start test
- [x] 3.2 `main.rs`/`window.rs`: start the server and make a first space before the window opens; sign in at once, while the window still loads its empty page; no folder chooser; the watcher keeps the server alive and handles restarts. Files: `desktop/src/main.rs`, `desktop/src/window.rs`, `desktop/src/server.rs`, `desktop/src/mac.rs`. Test: `cargo test --manifest-path desktop/Cargo.toml` and the packed tests

## 4. Web

- [x] 4.1 Home route, page and style; sidebar Home link and `g h`; Write a page, pages list, waiting block only when non-zero, read-only handling. No assistant, account, sign-in or key entry sits on Home. Files: `web/app/welcome/`, `web/app/app.tsx`, `web/app/frame/side.tsx`, `web/app/looks.ts`, `web/app/commands.json`, `web/app/by-keys/index.tsx`. Test: `pnpm --dir web test`
- [x] 4.2 `isPersonalSpace` and calm frame: hide Team/Company/checklist/PeopleHere/Set up this space for a personal space; keep team spaces as before. Files: `web/app/frame/personal.ts`, `web/app/frame/side.tsx`, `web/app/space/index.tsx`, `web/app/space/first-steps.tsx`, `web/app/today/today.tsx`. Test: `pnpm --dir web test`
- [x] 4.3 A personal page carries no “Draft, only you wrote here” or “Approve” line; the page tree and new-page place are called Pages. Files: `web/app/page/state.tsx`, `web/app/page/judged.tsx`, `web/app/frame/place-items.ts`, `web/app/new-page-window.tsx`, `web/app/frame/place-menu.tsx`. Test: `pnpm --dir web test`
- [x] 4.4 No assistant entry on Home: the old Add an assistant link led to a terminal, sign-in code and model-key flow; removed from the first day. Files: `web/app/welcome/index.tsx`, `web/app/welcome/home.css`, `web/app/welcome/index.test.tsx`. Test: `pnpm --dir web test`
- [x] 4.5 Bring the old browser walks that still set up admin from `.steps` in a bare space in line with the calm frame. Done with stage 2: the walks go to admin's page (`/agents/admin`) and the first steps point there; `walk/frame.rs::admin_starts_where_the_steps_are` checks the handbook on the page, `Start admin — you agree to this handbook`, and no `Set up admin`/three-step/`factkeep runner setup`; the walks are compiled and clippy-clean (browser runs: two C3 walks and the tour walk passed on the built app).

## 5. Docs, direction, app and gate

- [x] 5.1 Update `docs/desktop.md` and `docs/start.md`; a release user is not told to choose a folder, save a key or build from source first. Test: `cargo xtask check`
- [x] 5.2 Record the owner's direction: free account-free desktop, try first, normal cloud accounts, no keys for people, account-based assistants. Files: `knowledge/decisions/D-desktop-is-free-and-no-key-stands-first.md`, `docs/plans/accounts-and-cloud.md`. Test: `cargo xtask check` and `cargo xtask index`
- [x] 5.3 Build the web app into the program: `cargo xtask app`; type-check and test the web: `pnpm --dir web test`. The first load stays under its 200 KB budget.
- [x] 5.4 Run the full gate: `cargo xtask verify`; run the packed first-start and later-start tests; walk the real app and record it in `verification.md`.

## 6. C1 revision — the first screen without a form (2 January 2027)

- [x] 6.1 `/begin` is a page that reads the code behind `#` and posts it on: no name, space or key field, no form, no code in the page, one script of the server (`/begin.js`); a used or expired link is the gone page (410); the link works once and for 10 minutes. Files: `crates/server/src/{begin.html,begin.js,space.rs}`, `crates/cli/tests/server/spaces.rs`. Test: `cargo test -p factkeep --test server -- spaces::the_first_space_is_made_in_the_browser spaces::the_link_works_once spaces::a_server_without_a_space_gives_a_new_link`
- [x] 6.2 `/begin` makes “My space” with “You” and redirects (303) to `/home` of the space with the session cookie; a name or title the desktop sends that cannot be used falls back; no key appears in a page, log or on disk; `begun.html`, `begun.js` and the `/begun.js` route are gone. Files: `crates/server/src/{space.rs,api/table.rs}`, `desktop/src/line.rs`, `desktop/tests/packed.rs`. Test: same, and the packed desktop first-start test
- [x] 6.3 The sign-in page is a fieldless fallback for a browser that is not signed in: “You are not signed in on this browser”, Factkeep has no accounts yet, open or ask for the sign-in link the owner sent; no email, passcode, passkey or key field (C7, C8). A sign-in link (`/sign-in#<secret>`) is sent on by the same script; the error texts speak of a link, not a key. Files: `crates/server/src/{sign-in.html,begin.js,page.rs}`, `crates/cli/tests/server/{people,logins}.rs`. Test: `cargo test -p factkeep --test server -- people:: logins:: pages:: joining:: keys::`
- [x] 6.4 Spec and reconciliation: `first-day` “A space made in a browser opens Home without an agent step” rewritten (link enters Home; no form; defaults; desktop fallback); scenarios “The first page has nothing to fill in” and “A browser that is not signed in is asked for a link” added; “A bad name makes no space” retired. `spaces` in `bring-a-team-into-a-space` reconciled (“A space begins in the browser”). Files: `knowledge/changes/open-without-setup/specs/first-day/spec.md`, `knowledge/changes/bring-a-team-into-a-space/specs/spaces/spec.md`
- [x] 6.5 Docs follow: `docs/start.md` §1 and “The next day”, `README.md` and `CHANGELOG.md` no longer speak of a form or a ready page; the first link enters Home. Files: `docs/start.md`, `README.md`, `CHANGELOG.md`. Test: `cargo xtask check`

## 7. Still open from C1

- [ ] 7.1 The browser walk `crates/cli/tests/server/walk/walk.js` (`journey`, ignored) still types a name and a space into the old form; it is updated with the one-click agent story (stage 2), because the text it pastes to admin is replaced there.
