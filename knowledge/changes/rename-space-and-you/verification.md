# Verification

On 2 January 2027, in the `factkeep-0.5` worktree on the Apple silicon Mac of this session, while stage 2 (C4+C6), C3 and C2 were being edited in the same tree. No commits were made.

## Red

**Web.** The new `web/app/settings/rename.test.tsx` was written first and run with `pnpm --dir web exec vitest run app/settings/rename.test.tsx` before `rename.tsx` existed:

```text
 FAIL  app/settings/rename.test.tsx [ app/settings/rename.test.tsx ]
Error: Cannot find module './rename.tsx' imported from web/app/settings/rename.test.tsx
 Test Files  1 failed (1)
      Tests  no tests
```

**Server.** The new `crates/cli/tests/server/rename.rs` (registered as `mod rename;`) was run before the actions existed. The worktree's `server` test target did not compile then because of another stage's work in progress (`one_click_desktop.rs` imported `client::err`, which was not yet there), so the red run was made on a clean copy of `HEAD` (4bc25c2e) with only the new test file and `mod rename;` added, sharing the worktree's target folder (`CARGO_TARGET_DIR` set to the worktree's `target`: `cargo test -p factkeep --test server -- rename::`):

```text
test result: FAILED. 0 passed; 8 failed; 0 ignored; 0 measured; 1206 filtered out; finished in 5.89s

---- rename::the_old_key_and_session_go_on_after_a_rename stdout ----
… HTTP/1.1 404 Not Found
{"code":"unknown_name","kind":"action","message":"there is no action `person.rename`, and nothing here has a name like it: docs/openapi.json has all of them","name":"person.rename","nearest":[]}

---- rename::the_space_is_renamed_by_who_may_manage stdout ----
… {"code":"unknown_name","kind":"action","message":"there is no action `space.rename`, and nothing here has a name like it: …"}

failures:
    rename::a_name_that_does_not_fit_is_refused
    rename::a_person_renames_themselves
    rename::a_rename_keeps_what_the_person_had
    rename::a_taken_name_is_refused
    rename::a_workspace_made_by_hand_gets_a_title_too
    rename::only_the_person_changes_their_own_name
    rename::the_old_key_and_session_go_on_after_a_rename
    rename::the_space_is_renamed_by_who_may_manage
```

The first green run then caught one wrong test expectation: a newline in a typed person name is stripped by the same slug rule as the first person (`Ana\nLee` becomes `people/analee`), so the invalid-name test now uses `!!!`; and a task's `for` is a fact that keeps the old name, so the API state test checks the favourite and the aside while the moved `task_days` row is checked in the keys unit test.

## Green

**Server rename tests.** `cargo test -p factkeep --test server -- rename::` (after adding the two actions, the routes, the fixed rule and `docs/openapi.json`):

```text
running 8 tests
test rename::a_name_that_does_not_fit_is_refused ... ok
test rename::a_workspace_made_by_hand_gets_a_title_too ... ok
test rename::only_the_person_changes_their_own_name ... ok
test rename::the_space_is_renamed_by_who_may_manage ... ok
test rename::a_rename_keeps_what_the_person_had ... ok
test rename::the_old_key_and_session_go_on_after_a_rename ... ok
test rename::a_person_renames_themselves ... ok
test rename::a_taken_name_is_refused ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 1228 filtered out; finished in 14.11s
```

**Keys unit tests.** `cargo test -p factkeep-server --lib -- keys::` — 9 passed, including `keys::tests::a_rename_moves_every_row_that_names_a_person` (every key, owner reference and all five state tables `heard`, `seen`, `favourites`, `aside`, `task_days`; old name gone; another person untouched; same name is a no-op; a taken name, an agent key and an ended key are refused).

**Server description and role guards.** `cargo test -p factkeep --test server -- described::` — 2 passed (`an_answer_that_does_not_fit_is_noticed`, `a_program_without_a_key_reads_it`), so `docs/openapi.json` matches the server with the two new routes. `cargo test -p factkeep --test server -- actions::a_role_is_looked_at_before_anything_else` — 1 passed, so `space.rename` is still refused before the body is read for a key that may not manage.

**Trust page rules.** `cargo test -p factkeep --test server -- trust::` — 9 passed, 2 ignored (browser walks); `the_rules_that_the_server_holds_are_in_the_list` now tries `/v1/do/space.rename` as an agent and hears “renaming the space” in its refusal and in the list of what always needs a person.

**Core fixed rules.** `cargo test -p factkeep-core --lib fixed` — 5 passed, including `each_rule_has_words_of_its_own` and `the_list_has_all_of_them_by_kind` with the new `OnlyPeople::RenameSpace`.

**Web.** `pnpm --dir web exec vitest run app/settings app/words.test.ts app/frame` — 20 files, 64 tests passed, including the 3 new tests in `app/settings/rename.test.tsx` and the unchanged `app/words.test.ts` (nameOf still gives `people/you` for `people/you`; `ownName` gives `You`). `pnpm --dir web exec vitest run app/settings/rename.test.tsx app/words.test.ts` — 2 files, 12 tests passed.

**Web type-check.** `pnpm --dir web types` (`tsc --noEmit`) passed with no errors at the end; earlier in the session it reported only C3's in-progress `app/create-space/*.test.ts(x)`, none in this change's files (`web/app/settings/rename.tsx`, `web/app/settings/rename.test.tsx`, `web/app/settings/index.tsx`, `web/client/space.ts`, `web/app/words.ts`, `web/app/frame/me.tsx`, `web/app/app.tsx`).

**OpenSpec.** `pnpm exec openspec validate rename-space-and-you --strict`: `Change 'rename-space-and-you' is valid`.

**Repository checks.** `cargo xtask check`, after `cargo xtask index`: the `scenarios` check names only C2/C3 scenarios (`create-a-space`, `tour`) and no scenario of this change; the `web` check names only C2's `web/app/tour/index.test.tsx`; the `private` check names only `knowledge/changes/create-a-space-in-one-form/verification.md` and `crates/review/src/built.rs`; the `index` check passes after `cargo xtask index`. No finding names this change, its files or its scenarios.

**What the tests prove.**
- The server: a manager renames the space and `/v1/me` and `/v1/spaces` give the new name to everyone; a reader, a worker and an agent are refused; a hand-made workspace gets a title on its first rename; a person renames themselves with the same slug rule (`Zoë Đặng` → `people/zoe-dang`), every key of theirs and their computer login and agent keep working and show the new name in `/v1/me`, `/v1/spaces`, `/v1/members`, `/v1/agents` and `/api/agents` (owner) and `/v1/logins`; a person who may only read can rename themselves; an agent, a hand-made agent and the login of a computer are refused; a taken name (also accents that make the same key, and a name whose key ended) is refused with nothing changed, while a name that only another workspace has is free and the same name again is a quiet success; names with no letters from a to z or more than 60 letters, and a title with no letters or more than 60 letters, are refused in the first day's words; a favourite and a task put aside are still the person's under the new name, and the old name is on the page's versions; the old key and a browser session signed in before the rename keep working with the same key id.
- The web: the two Name settings render the current value with an **Edit** button; `saveName` sends `/v1/do/space.rename` or `/v1/do/person.rename` with the trimmed typed name, asks again for `SPACES`, `MEMBERS`, `AGENTS`, `AT_WORK` and `LOGINS`, and then calls `refreshMe`; `NameEditor` shows the refusal with `role="alert"` beside the field and keeps what was typed; a refusal from the server is passed on and nothing is asked again; `ownName('people/you')` is `You` while `nameOf('people/you')` stays `people/you`.

## Not run

- **The full gate (`cargo xtask verify`)**: not run, as the lead asked; stage 2, C3 and C2 are in flight in the same tree.
- **The full web suite (`pnpm --dir web test`)**: not run in full; the targeted settings, frame and words tests passed, and the type-check errors at the time were only in C3's `app/create-space` tests.
- **Coordinated ownName edits** were made by the owners of the other files as requested: c3-create-space changed the Home greeting in `web/app/welcome/index.tsx` (`ownName(me.name)`; `pnpm --dir web exec vitest run app/welcome` passed), and c4c6-web changed `web/app/people/people.tsx` and `here.tsx` (ownName only where the reader's own name stands, other members keep nameOf).
- **Ignored browser walks**: the new Edit controls in a real browser are covered by vitest markup and the action/refresh helper tests, not a browser walk; no walk was added.
- **Docs, README and CHANGELOG**: not edited (the lead owns them). Lines are below.

## Noted limitation for the lead (decided by the plan's scope)

Facts are never rewritten, so a task whose `for` (or asker) names the old name keeps that old name after a rename: its day row in `task_days` moves with the person, but the task itself leaves My tasks and Today until it is given to the new name again. The same holds for a policy's `only_for`, a page's author, and any other fact that names the person. If tasks should follow a rename, that needs its own change (new versions of those task facts, and a rule about which facts name a person). The tests assert the decided behaviour and `design.md` records it.

## Doc lines for the lead

- `docs/start.md:42` — after “the link signs this browser in as **You** in **My space** and opens **Home**.” add: “Both names can be changed later: the space's under **Settings → Space → Name**, yours under **Settings → You → Your account → Name**.”
- `docs/people.md:7` — after “The app says Ana for `people/ana`, and reporter for `agents/reporter`. Press a name to see the one that programs use.” add a short paragraph: “To change your own name, open **Settings → Your account → Name** and press **Edit**. The name you type becomes your name in the space (for example `people/mai-tran`), and the side list, Members, your logins and the agents you look after show it. What was already written keeps the name it had: old versions keep their author, and a task that names the old name stays there until it is given again.”
- `docs/people.md:11` — optional one line at the end of the invite paragraph: “A person can change their own name later under **Settings → Your account → Name**.”
- `docs/settings.md:10` — “**Your account:** your name, what you may do, and **Sign out**.” → “**Your account:** your name, with **Edit** to change what others see (it becomes `people/<slug>`, keeps you signed in and moves your favourites, what you put aside and what you have seen; old pages and tasks keep the old name), what you may do, and **Sign out**.”
- `docs/settings.md:29` — “**Space:** its name, the handbook, all pages in one table.” → “**Space:** its name, with **Edit** to rename it for everyone (the same rule as the first space: 1 to 60 letters on one line), the handbook, all pages in one table.”
- `docs/settings.md:60` (under **What can go wrong**) — add: “**A name says that it is already taken, or that it needs letters from a to z.** Another key in this space has that name (also a key that ended), or the name has no letters a to z, more than 60 letters, or a space title is empty. Choose another name; nothing changed.”
- `docs/settings.md:60` — add: “**An old page, comment or task still shows your old name.** Facts keep the name that was on them when they were written, and a task that names the old name leaves My tasks until it is given again. Your new name is on Members, your logins and the agents you look after.”
- `README.md:36` — in the **A simpler first day in the browser.** bullet, after “signs this browser in as **You** in **My space** and opens **Home**” add: “both names can be changed later in **Settings** (**Space → Name**; **Your account → Name**)”.
- `CHANGELOG.md:11` — in the **A simpler first day in the browser.** bullet, add: “**You** and **My space** can be changed in **Settings → Space → Name** and **Settings → You → Your account → Name**; a rename keeps you signed in and history keeps the old author.”

## Final gate (lead)

On 2 January 2027 the lead ran the full gate on the integrated tree (`cargo xtask verify` with `CARGO_INCREMENTAL=0` and no debug info in the test profile):

```text
== format
== lint
== checks
== app types
== app types of the views
== app tests
== app
== tests
== desktop format
== desktop lint
== desktop tests
== specs
Totals: 98 passed, 0 failed (98 items)
not run: the walks of the packed desktop app, see desktop/tests/packed.rs
verify passed
```

The server test binary: 1019 passed, 0 failed, 221 ignored. Web: 230 files, 1390 tests passed. Desktop unit tests: 35 passed, 21 ignored. The two prerequisite changes `add-a-three-minute-tour` and `create-a-space-with-an-assistant` were archived after this gate (their post-archive checks found only plan links to the moved folders, which were fixed); this change's delta is re-validated against the new main specs before its own archive.
