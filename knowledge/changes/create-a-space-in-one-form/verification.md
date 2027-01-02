# Verification

Run in the factkeep-0.5 worktree (branch `release/0.5`), with stage 2 (`c4c6-server`, `c4c6-desktop`, `c4c6-web`), `c1b-rename`, `c2-tour` and `c4c6-walks` landing in parallel. Nothing was committed by me.

## Red

**The four pre-archive tests for `create-a-space-with-an-assistant` (added before C3's implementation), then green.**

- `web/app/frame/account.test.ts` and `web/app/handed.test.ts`: written and run together with the new `accountWhere` helper; `Test Files 2 passed (2)`, `Tests 16 passed (16)`.
- `crates/cli/tests/server/create_space.rs`: the first run compiled and failed on my setup, not on the product: the seed's `agents/admin` came back `approved:1, builtin:false`, so my helper's `assert builtin` was wrong; after calling `agent.begin` with the read version it failed again because `claim {}` took admin's care round first, then because a result waits as a `sys/drafts/…` entry whose `place` is the page, and then because the page title is under `text.title`. The product was not changed for any of these. The final green run of the pre-archive pair:

```text
running 2 tests
test create_space::the_task_page_is_the_normal_task_page_in_the_new_space ... ok
test create_space::the_assistant_builds_the_new_space_after_the_plan_is_approved ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1234 filtered out; finished in 15.69s
```

**Stage 2 caveat on this tree:** `cargo test -p factkeep --test server -- one_click::admin_is_builtin_before_its_yes` failed on the same tree (`approved:1, builtin:false` before the yes) because `seed::fill` approves `agents/admin` while stage-2's `one_click` expects `approved:null, builtin:true`. That is stage-2 server's area (`c4c6-server`), not changed here.

**C3's new web tests were run before C3's implementation and failed** (`Test Files 6 failed (6)`, `Tests 18 failed | 23 passed (41)`): `build.test.ts` could not load the new `build.ts` exports; `create-space.test.tsx` still rendered the old checkbox/Assistant page and lacked `NoDesktop`; `window.test.tsx` had no `window.tsx`; Home still linked `/create-space` and used `nameOf`, and the tour card had the old description; the space menu still went to `/create-space`. Then the implementation landed and the same files passed.

## Green

**Web:** `pnpm --dir web exec vitest run app/create-space app/welcome app/frame/account.test.ts app/handed.test.ts app/bring-in app/questions.test.ts app/tour app/agents/index`:

```text
Test Files  11 passed (11)
     Tests  75 passed (75)
```

**The whole web suite:** `pnpm --dir web exec vitest run`: `Test Files 230 passed (230)`, `Tests 1390 passed (1390)`.

**Web types:** `pnpm --dir web types` → `tsc --noEmit`, no output (clean).

**Server guard tests** (`cargo test -p factkeep --test server -- create_space::`), all four green:

```text
running 5 tests
test create_space::the_new_space_asks_for_the_deepseek_key_only_when_none_is_saved ... ok
test create_space::a_task_handed_to_admin_moves_to_claude_when_no_desktop_is_here ... ok
test create_space::claude_gets_the_onboarding_task_and_a_prompt_that_joins_the_space ... ok
test create_space::the_assistant_builds_the_new_space_after_the_plan_is_approved ... ok
test create_space::the_task_page_is_the_normal_task_page_in_the_new_space ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 1235 filtered out; finished in 12.73s
```

The three C3 server tests are guards over the stage-2 server contract (`task.give {plan:true}`, `agent.window`, `agent.prompt`, `key_ready` in the new space): the server already had all of them (the prompt builder quotes the onboarding task's page and inputs), so no server code changed and they passed on their first run. The Claude test checks: the task's `for` is `agents/claude`, its `is` is `to_do`, `order.by` is the person, and the prompt holds the space title and address, `factkeep login <address> --as agents/claude`, `handbook`, the task title, the person's prompt, `Pricing.md`, `Suppliers/Suppliers.md`, no `Ana`, and no provider or Factkeep key (also in the task page and the log). The key test checks `key_ready` false → true after `vault.add` in the new space, and that the key is never returned or in the task page, job or log. The no-desktop switch test hands the task to admin with no desktop app present, never claims it started, moves the same task to `agents/claude` with `task.change`, approves Claude with `agent.window`, asks for its prompt (which names the task, the person's words and `Pricing.md`) and checks the task is still `to_do` and handed.

**`rustfmt --edition 2024 --check crates/cli/tests/server/create_space.rs`** is clean (only my file formatted; no tree-wide fmt).

**Spec delta and validation:** the delta is at `knowledge/changes/create-a-space-in-one-form/specs/create-a-space/spec.md`. `pnpm exec openspec validate create-a-space-in-one-form --strict --no-interactive` printed `Change 'create-a-space-in-one-form' is valid` (only the INFO that archive waits for the main spec; the two long-requirement WARNINGs are gone after splitting the ADDED requirements and shortening the MODIFIED texts to at most 496 characters). `knowledge/specs/create-a-space/spec.md` does not exist yet; the lead archives `create-a-space-with-an-assistant` first.

**Scenario markers:** all new scenario markers from the delta have tests (checked with grep and by `cargo xtask check`'s scenarios check). `Creating a space without AI is the default on the page` keeps its marker on the plain-form test and the scenario is kept, with its words updated for the one form, in the MODIFIED requirement 1, so no marker needs removing between archiving the old change and archiving C3. The four scenarios of the REMOVED requirement retire with its **Reason** and their old tests are replaced. `The hidden build area is hidden from lists` stays in `crates/server/src/listing/tests.rs` and is listed in the new ADDED requirement.

**Built-app walks** (the current embedded app, with C3, in real Chrome; the walk steps are `c4c6-walks`' and I ran them against the built binary):

```text
cargo test -p factkeep --test server -- walk::frame::a_new_space_is_made_in_one_form_and_no_key_is_shown --ignored --exact --test-threads=1
running 1 test
test walk::frame::a_new_space_is_made_in_one_form_and_no_key_is_shown ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1239 filtered out; finished in 11.40s

cargo test -p factkeep --test server -- walk::a_person_looks_after_spaces --ignored --exact --test-threads=1
running 1 test
test walk::a_person_looks_after_spaces ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1239 filtered out; finished in 11.83s
```

The frame walk opens the space menu, presses New space, sees the dialog "Create a space" over `/home?create-space` with the name field focused (placeholder Tea shop), types The garden, presses Create space, sees the done screen "Made “The garden”", no `fk_`/"Your key"/"signs in", and the "Open The garden" link leads to the new space's Home. The spaces walk makes another space in the one form over Home, checks no key is shown, opens it and switches between spaces. The Built-in/Claude states after Create (key dialog, no-desktop notice, Claude prompt) are covered by the static web tests and the server tests, not by a browser walk with the desktop app: a live desktop-app click is still to check once the desktop watcher build is in.

**Budget probe** (not `cargo xtask app`: a `vite build --outDir /tmp` that I deleted): the first load was 185,220 packed bytes (limit 200,000) and the `app/create-space/index.tsx` later part 47,807 packed bytes (limit 160,000), including the shared agents chunk; the lead's `cargo xtask app` output is the real gate.

**App route tests** (the server's app-address list and c2-tour's picture tests, in `crates/cli/tests/server/app.rs`): `cargo test -p factkeep --test server -- app::` -> `test result: ok. 29 passed; 0 failed; 0 ignored` (including `the_app_has_every_address_and_its_files_are_kept` and `the_tour_pictures_are_real_captures_kept_beside_it_and_served`). The server's `/create-space` page list is unchanged, so no app.rs edit was needed.

**Repository checks:** `cargo xtask check` passed every check on this tree, including `web` (feature imports), `web words`, `web keys`, `scenarios` and `private` (no home-folder path in the files I wrote; the worktree is named `the factkeep-0.5 worktree`).

## Not run

- `cargo xtask app` and `cargo xtask verify`: only the lead runs the app build and the final gate. To be asked and the real output pasted here.
- `cargo test -p factkeep --test server` as a whole: while stage 2 and c1b-rename are in flight, the one_click failure above is theirs; my `create_space::` five pass.
- Walk tests of the old key-ending New space dialog: `c4c6-walks` replaced them with `walk/frame.rs::a_new_space_is_made_in_one_form_and_no_key_is_shown` and the `spaces` step in `walk.js`; both pass above. The other walks (agents, frame, harness, market, news) are `c4c6-walks`' and were not run by me.
- A live desktop-app click for Built-in / Claude (the stage-2 desktop watcher is `c4c6-desktop`'s): the browser-side states and the server contract are tested; a browser walk of the key dialog / no-desktop notice / Claude prompt and the opens-a-program path need the desktop watcher build and are still to check.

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
