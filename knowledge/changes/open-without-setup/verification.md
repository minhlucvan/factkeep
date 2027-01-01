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
