# Tasks

## 1. Contract and records

- [x] 1.1 Write the proposal, design, the `company-starters` spec and this list; update the still-open `first-day` and `tour` wording for Company and starter pages; validate with `pnpm exec openspec validate start-a-space-with-a-company --strict`.
- [x] 1.2 Write the follow-up into the proposal, design and spec: the page of the person's own (Start here), the starter mark, the once-only fill of a blank space, and how Home reads the starter page; update the first-day wording again; validate.

## 2. Server

- [x] 2.1 Add `crates/server/src/seed/about.md` and `seed/offer.md` and the two pages to `seed::fill`; a new space has About the company, How we work here and Products and services, approved. Tests in `crates/cli/tests/server/company.rs`.
- [x] 2.2 No other path changes: a bare workspace and an existing space keep their pages. Tests: the same server test file. (Replaced by 5.2 below.)
- [x] 5.2 Add `crates/server/src/seed/start-here.md` and `start-here` to the seed; write the mark `starters` when a space is made and copy it in `Folder::backup`. `seed::once` fills a blank space the first time a person opens it in the app (`caller::opened`, a browser session; a key or an agent alone does not fill it): missing pages only, in the name of the first person who may manage it, no admin for a space that exists, marked at the end, left unmarked when no person or index is ready. Tests: a new space's page of its own and its text; a blank space filled once by a browser look and not by a key; a space with a page of its own gets none; a removed page does not come back; an old space with only a handbook page completes the set (unit test in `seed.rs`).

## 3. Web

- [x] 3.1 Home shows a Company section with the handbook pages for a space with no page of its own, before Get started; an everyday Home shows its pages and no Company section. Tests: `web/app/welcome/index.test.tsx`.
- [x] 3.2 Side list shows Company (Handbook, Policies, Mandates) in a personal space and keeps Team hidden; a team space keeps both. Tests: `web/app/frame/side.test.tsx` (new) or `personal.test.ts`.
- [x] 5.3 Home treats only Start here as “new”, lists it under Your pages with the Company section and Get started, and lets a page of the person's own beyond it take the Home back. Tests: `web/app/welcome/index.test.tsx`.
- [x] 3.3 `pnpm --dir web test`; `pnpm --dir web run types`; `cargo xtask app` (first load stays under 200,000 bytes).

## 4. Docs, gate and commit

- [x] 4.1 Docs and changelog: `docs/desktop.md` (first start: Company and starter pages), `docs/start.md`, `CHANGELOG.md`; `cargo xtask index`; `cargo xtask check`.
- [x] 4.2 Run the full gate `cargo xtask verify` as a managed background job; record red, green and not-run in `verification.md`; commit on `release/0.5` without push, tag or release.
- [x] 5.4 Docs and demo: `docs/desktop.md`, `docs/start.md`, README `What is new in 0.5` and the first-day demo, `CHANGELOG.md`, `docs/film/SCRIPT.md`; re-record `first-day` with the new program into `docs/pictures` (33.1 s, 1.89 MB); keep the `access` recording, whose screens did not change.
- [x] 5.5 Run `cargo xtask check`, the web tests and types, `cargo xtask app`, and the full gate `cargo xtask verify` as a managed background job; record red, green and not-run for the follow-up in `verification.md`; commit on `release/0.5` without push, tag or release.

## Workflow follow-up

- After the owner reads the result, record any decision note if the seed and the Company frame outlive the change, and archive the change with `cargo xtask archive start-a-space-with-a-company`.
