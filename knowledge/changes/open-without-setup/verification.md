# Verification

On 1 January 2027, on the Apple silicon Mac of this session; debug builds with the `trial` feature for the app, the shared Cargo target cache, Node 24 and pnpm 12. The full gate ran with `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_PROFILE_TEST_DEBUG=0` and `CARGO_INCREMENTAL=0`.

## Red

**The first start showed the sign-in page.** Before the server and first space were made before the window opened, the first navigation carried no session cookie. The packed first-start test failed:

```text
test a_first_start_makes_a_space_and_shows_home ... FAILED
left: "/home|false|false|false|false|false"
right: "/home|true|true|false|false|false"
```

An earlier attempt with a second sign-in after the first navigation showed Home, but the trial script died on the intermediate sign-in page, and the app did not end within 25 s. Starting the server and space before opening the window made the first page Home.

**A personal page asked for approval.** On the running app a newly written page showed “Draft, only you wrote here” beside an “Approve” button. The new test in `web/app/page/state.test.tsx` now checks that a personal page has neither and that a team space keeps them; it passed after the header learned whether the space is personal.

**Disk, not the change.** A first server-test run failed 45 tests when 1.7 GB was free; the boxed tests require 5 GB (`the disk of this computer has 1743 MB left, and free_mb ... wants 5120`). After clearing only rebuildable caches and rerunning the affected tests (48 boxed, set_up, bytes_once, looks), all passed.

## Green

**The full gate.** `cargo xtask verify` passed: format, clippy, every repository check, app types and app tests, the app build comparison, workspace tests, desktop format, lint and tests, and the OpenSpec validation of 84 items. The last lines:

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

**Web tests.** `pnpm --dir web test`: 207 files, 1267 tests passed, including:

- Home offers a page and lists the pages; what waits shows only when something waits; someone who may only read sees no writing action; a new space welcomes without setup. In `web/app/welcome/index.test.tsx`.
- One person with only the built-in admin and no folder in step is personal; another member, an added assistant or a folder in step makes it a full space. In `web/app/frame/personal.test.ts`.
- A page in a personal space carries no draft or approval line; a team space keeps both. In `web/app/page/state.test.tsx`.

**Server tests.** The browser first-space test now checks the ready page has the key, no admin prompt and an Open button whose sign-in leads to the space's Home; the bad-name test keeps a space unmade; the sign-in tests expect Home. All passed in the workspace run.

**Packed desktop tests.** With a trial bundle as `FACTKEEP_APP`, ignoring the rest:

```text
test a_first_start_makes_a_space_and_shows_home ... ok
test a_packed_app_shows_the_space_and_stays_signed_in ... ok
```

The first start made one workspace and showed Home (“Welcome to Factkeep”) with no code field, no setup steps and no “Set up ” text. A later start landed on Home, stayed signed in and kept the same address.

**The real app, walked by hand with Computer Use.** Fresh app data: the app made one workspace, made the first space and loaded Home without a folder chooser, form, sign-in page or checklist. The sidebar showed My space, Search, New page, Home, Today, Graph, Pages, Trash and the person; no Team or Company. “Write a page” opened an empty page with the title focused; typing “Tea notes” and “We sell three teas: Spring, Evening and Mint.” saved it (“Saved”). Home then showed “Good morning, Mac”, Write a page, and “Tea notes” under “Your pages”. Quitting and relaunching with the same data landed on Home, authenticated. Opening the page showed no Draft/Approve line and the page tree was labelled “Pages”.

**Not the first-day code.** The one remaining browser-walk task (4.4) is below; no store, protocol, contract or trust rule changed.

## Not run

- The ignored browser walks of the packed desktop app: `cargo xtask verify` does not run them. The old walk `walk/frame.rs::admin_starts_where_the_steps_are` still expects the four-step checklist in a new bare space and was not updated; task 4.4 records that.
- A release build and the GitHub release workflow, signing for distribution and the unpacked release assets. This session used debug and trial builds.
- Windows, Linux and Intel Macs; the phone app.
- A model-run agent and folder import; those are later changes for 0.5.
