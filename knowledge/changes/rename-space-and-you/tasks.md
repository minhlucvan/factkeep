# Tasks

## 1. Failing tests

- [x] 1.1 Write the server tests in `crates/cli/tests/server/rename.rs` and register `mod rename;` in `crates/cli/tests/server/main.rs`: manage renames the space; read, work and an agent cannot; a person renames themselves; an agent and a computer login are refused; a taken name is refused; an invalid name is refused; the old key and session go on; `/v1/me`, `/v1/spaces`, the members list, the agents' owner and the logins show the new name; a favourite and an aside survive; history keeps the old author. Red: 8 failed with 404 `unknown_name` for `space.rename` / `person.rename` on a clean HEAD copy (the worktree's test target was blocked by another stage's work in progress).
- [x] 1.2 Write the web tests in `web/app/settings/rename.test.tsx`: the two Edit controls, the actions they send, the questions asked again and who this is asked again, and a refusal beside the field. Red: `Cannot find module './rename.tsx'`.

## 2. Server

- [x] 2.1 The same name rules as the first day: `crates/server/src/space.rs` makes `title` and `person` shareable. Test: `cargo test -p factkeep --test server -- rename::`.
- [x] 2.2 `Keys::rename_space` and `Keys::rename_person` in `crates/server/src/keys.rs`: the space title; every key of the person, the owner references and `heard`, `seen`, `favourites`, `aside` and `task_days` in one transaction; key ids, roles and ends untouched; facts untouched; a taken name, the same name and an ended or non-own key. Test: `cargo test -p factkeep-server --lib -- keys::` (9 passed, including `a_rename_moves_every_row_that_names_a_person`).
- [x] 2.3 `crates/server/src/api/actions/rename.rs`, the new fixed rule `OnlyPeople::RenameSpace` in `crates/core/src/fixed.rs`, two route entries in `crates/server/src/api/table.rs`, and one line in `crates/cli/tests/server/trust.rs`: `POST /v1/do/space.rename` (manage) and `POST /v1/do/person.rename` (own key only). Test: `cargo test -p factkeep --test server -- rename::` (8 passed), `trust::` (9 passed, 2 ignored) and `actions::a_role_is_looked_at_before_anything_else` (1 passed).
- [x] 2.4 `docs/openapi.json` regenerated with `cargo xtask openapi` by c4c6-server after both this change's routes and stage 2's routes were in. Test: `cargo test -p factkeep --test server -- described::` (2 passed).

## 3. Web

- [x] 3.1 `Space.refreshMe()` in `web/client/space.ts` asks `/v1/me` again and tells the space's watchers to draw; `ownName` in `web/app/words.ts` shows “You” only for the reader's own `people/you` (`nameOf` unchanged). Test: `pnpm --dir web exec vitest run app/words.test.ts app/settings/rename.test.tsx` (12 passed).
- [x] 3.2 `web/app/settings/rename.tsx` (`NameSetting`, `NameEditor`, `saveName`) and `web/app/settings/index.tsx`: the two Name blocks get the Edit control; the Members row for the reader uses `ownName`; `web/app/frame/me.tsx`, `web/app/app.tsx` show the reader's own name as “You”; `web/app/people/people.tsx` and `here.tsx` were updated by c4c6-web as requested; `web/app/welcome/index.tsx` (greeting) was updated by c3-create-space as requested. Test: `pnpm --dir web exec vitest run app/settings app/words.test.ts app/frame` (20 files, 64 passed).

## 4. Spec, verification and report

- [x] 4.1 Validate the change: `pnpm exec openspec validate rename-space-and-you --strict` — valid.
- [x] 4.2 Record red and green evidence, and the not-run items, in `knowledge/changes/rename-space-and-you/verification.md`.
- [x] 4.3 Report the doc lines for the lead: `docs/start.md`, `docs/people.md`, `docs/settings.md`, `README.md` and `CHANGELOG.md` (in `verification.md` and the final report).
