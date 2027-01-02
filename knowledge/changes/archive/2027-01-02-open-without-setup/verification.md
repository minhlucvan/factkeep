# Verification

On 1 January 2027, on the Apple silicon Mac of this session; debug builds with the `trial` feature for the app, the shared Cargo target cache, Node 24 and pnpm 12. Both full gates ran with `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_PROFILE_TEST_DEBUG=0` and `CARGO_INCREMENTAL=0`.

## Red

**The first start showed the sign-in page.** Before the server and first space were made before the window opened, the first navigation carried no session cookie. The packed first-start test failed:

```text
test a_first_start_makes_a_space_and_shows_home ... FAILED
left: "/home|false|false|false|false|false"
right: "/home|true|true|false|false|false"
```

An earlier attempt with a second sign-in after the first navigation showed Home, but the trial script died on the intermediate sign-in page, and the app did not end within 25 s. Starting the server and space before opening the window made the first page Home.

**A personal page asked for approval.** On the running app a newly written page showed “Draft, only you wrote here” beside an “Approve” button. The new test in `web/app/page/state.test.tsx` checks that a personal page has neither and that a team space keeps them; it passed after the header learned whether the space is personal.

**The key and assistant wall.** After the first slice the owner named the remaining wall: Home’s “Add an assistant” led to a terminal prompt, an eight-letter sign-in code and a model key, and the browser ready page printed the person’s key to save. The ready page now shows no key and one Open button; Home shows no assistant, account, sign-in or key entry. `web/app/welcome/index.test.tsx` asserts the absence of those entries and of a marketplace link; `crates/cli/tests/server/spaces.rs` asserts the ready page has no key panel or admin prompt. Those tests pass.

**Disk, not the change.** A first server-test run failed 45 tests when 1.7 GB was free; the boxed tests require 5 GB (`the disk of this computer has 1743 MB left, and free_mb ... wants 5120`). After clearing only rebuildable caches and rerunning the affected tests (48 boxed, set_up, bytes_once, looks), all passed.

## Green

**The full gate passed twice.** Once after the first slice (commit `4940986e`) and again after the key/assistant removal. `cargo xtask verify`: format, clippy, every repository check, app types and app tests, the app build comparison, workspace tests, desktop format, lint and tests, and OpenSpec validation of 84 items. The last lines of the second run:

```text
== tests
== desktop format
== desktop lint
== desktop tests
== specs
Totals: 84 passed, 0 failed (84 items)
not run: the walks of the packed desktop app, see desktop/tests/packed.rs
verify passed
```

Note: the first gate attempts were launched with `nohup`; that makes the inherited `SIGHUP` ignored, so the review app in the PTY tests never ended when its terminal closed (5 failed, “the app went on after its terminal closed”). Run without `nohup`, the same review tests pass (7 passed) and the full gate passes. A cold build under load also made them slow once; the warm gate passed.

**Web tests.** `pnpm --dir web test`: 207 files, 1266 tests passed, including:

- Home offers a page and lists the pages; what waits shows only when something waits; someone who may only read sees no writing action. In `web/app/welcome/index.test.tsx`.
- A new space welcomes without setup, account, key or assistant: no “Add an assistant”, “Sign in”, “Keep your key”, “Your key”, “account” or marketplace link; only Home, Write a page and the greeting. In `web/app/welcome/index.test.tsx`.
- One person with only the built-in admin and no folder in step is personal; another member, an added assistant or a folder in step makes it a full space. In `web/app/frame/personal.test.ts`.
- A page in a personal space carries no draft or approval line; a team space keeps both. In `web/app/page/state.test.tsx`.

**Server tests.** `cargo test -p factkeep --test server --locked spaces::`: 7 passed. The first-space test checks the ready page has no key panel, no `<pre>`, no admin prompt, and a button whose sign-in leads to the space's Home; the browser is signed in by the response. The bad-name test keeps a space unmade. The other first-space, key and multi-space tests passed.

**Packed desktop tests.** With the rebuilt trial bundle as `FACTKEEP_APP`:

```text
test a_first_start_makes_a_space_and_shows_home ... ok
test a_packed_app_shows_the_space_and_stays_signed_in ... ok
```

The first start made one workspace and showed Home (“Welcome to Factkeep”) with no code field, no setup steps and no “Set up ” text. A later start landed on Home, stayed signed in and kept the same address.

**The real app, walked by hand with Computer Use.** Fresh app data and the rebuilt app: the app made one workspace, made the first space and loaded Home with no folder chooser, form, sign-in page, key, account or assistant entry. The sidebar showed My space, Search, New page, Home, Today, Graph, Pages, Trash and the person; no Team or Company. “Write a page” opened an empty page with the title focused; typing “Tea notes” and “We sell three teas: Spring, Evening and Mint.” saved it (“Saved”). Home then showed “Good morning, Mac”, Write a page and “Tea notes” under “Your pages”, with no assistant link. Quitting and relaunching with the same data landed on Home, authenticated. Opening the page showed no Draft/Approve line and the page tree was labelled “Pages”.

**Not the first-day code.** Task 4.5 below remains; no store, protocol, contract or trust rule changed. The owner’s account/cloud direction is recorded, not implemented: no account or login UI has been added yet.

## Not run

- The ignored browser walks of the packed desktop app: `cargo xtask verify` does not run them. The old walk `walk/frame.rs::admin_starts_where_the_steps_are` still expects the four-step checklist in a new bare space and was not updated; task 4.5 records that.
- A release build and the GitHub release workflow, signing for distribution and the unpacked release assets. This session used debug and trial builds.
- Normal cloud accounts, guest spaces on the web, account-based assistants, hosted billing and the phone pairings: planned in `docs/plans/accounts-and-cloud.md`, not built.
- Windows, Linux and Intel Macs; the phone app.

## C1 revision — the first screen without a form (2 January 2027)

The owner approved the onboarding fix (`docs/plans/onboarding-fix-plan.md`, comments C1–C8) and said “ok implement đi”. C1 revises this change in place. Work was on the same Apple silicon Mac, in the worktree `factkeep-0.5`, branch `release/0.5`; debug test builds with `CARGO_TARGET_DIR=/tmp/fk-check-target`, `CARGO_INCREMENTAL=0`, `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_PROFILE_TEST_DEBUG=0`.

### Red

The new tests were run against the code before the revision (commit `54b26a4a`) in a scratch worktree, with only the three changed test files copied in. They failed as expected:

```text
test spaces::the_first_space_is_made_in_the_browser ... FAILED
  assertion failed: !page.text().contains("name=\"name\"") &&
test spaces::the_link_works_once ... FAILED
test spaces::a_server_without_a_space_gives_a_new_link ... FAILED
test spaces::a_second_space_says_nothing_about_others ... FAILED
test people::a_browser_that_is_not_signed_in_is_asked_for_a_link ... FAILED
test people::a_person_signs_in_and_out ... FAILED
test people::an_address_writes_nothing_into_the_page ... FAILED
test logins::a_login_works_and_decides_nothing ... FAILED
test result: FAILED. 25 passed; 8 failed; 0 ignored; 0 measured; 0 filtered out
```

The old page had the name and space fields; the old sign-in page had “Your key”; the old `/begin` returned 200 with the ready page and a key; and `/begun.js` still stood in the route list.

### Green

- `cargo test -p factkeep --test server --locked -- spaces:: people::`: 16 passed, 0 failed. `the_first_space_is_made_in_the_browser` checks the page behind the link has no form or field, the code is not in the page, one `/begin.js` sends it on, the answer is a 303 to `/s/<address>/home` with a cookie, `/v1/me` is `people/you`, `manage`, title `My space`, Home loads, and neither the log nor the folder holds `fk_` or the code. `the_link_works_once` checks bad/used links give 410 with no cookie, a foreign origin is refused 403, eight clicks at once make exactly one 303, the used link gives 410 (“factkeep server new”), and one key exists. A named `/begin` (as the desktop sends it) still makes the space, and a server without a space prints a new link. `people::` checks the fieldless fallback for `/` and `/sign-in` (no email, passcode, passkey or visible field; only the hidden form and `/begin.js`; CSP `default-src 'none'` and `script-src 'self'`), a sign-in link's secret still signs in, and the address-injection test now checks the only script is ours.
- `cargo test -p factkeep --test server --locked -- spaces:: pages:: joining:: keys::`: 52 passed, 0 failed. After the people.rs fallback test was added, `people:: spaces::` ran again: 16 passed.
- `cargo check -p factkeep-server --lib`: clean (no errors). The full server suite was also run: its failures were only the C5 work in progress (`access::`, `launch::`, `router::`, `set_up::`, `shapes::`, `described::`, `boxed::`), not C1.
- `cargo test --manifest-path desktop/Cargo.toml` and the packed desktop first-start test were not run in this pass; the desktop change accepts the 303 that `/begin` now answers (commit follows).
- `cargo xtask check`: run before the commit; no check failures (scenario pairing and links checked).

### Not run yet

- The packed desktop first-start/later-start tests and the ignored browser walks: the packed app must be rebuilt with `cargo xtask app`; the journey walk still types the old form and is updated with the one-click agent story (stage 2).
- The web tests: C1 changes no web screen; C5 and C7 change them and record their own runs.

## Final gate (lead)

On 2 January 2027 the integrated tree passed the full gate (`cargo xtask verify`): `verify passed`; server test binary 1019 passed / 0 failed / 221 ignored; web 230 files / 1390 tests passed; desktop 35 unit passed; openspec 98 passed; format, lint, checks, app types/tests and the app build all green. The two prerequisite changes `add-a-three-minute-tour` and `create-a-space-with-an-assistant` were archived first. Still open and recorded in tasks: 7.1, the ignored journey walk (`walk/journey.rs` + `walk.js::journey`) still describes the old first-day form and admin paste text; it is refreshed with the films and the review screenshots, after the final screens.
