# Verification

On 1 January 2027, on the Apple silicon Mac of this session, in the worktree of `release/0.5` starting from `72a08581`. The owner asked for the opening screen of a new space to be less empty: a Company part and one or a few starter pages. The change is committed at the end without a push, tag or release.

## Red

**The server tests were written before the seed had the pages.** `cargo test -p factkeep --test server company`: 4 failed of the new tests. A new space listed only `handbook/how-we-work` where the three starter pages were expected (`handbook/about`, `handbook/how-we-work`, `handbook/offer`); reading `handbook/about` answered `404 unknown_name: there is no page 'handbook/about'`; the bare-workspace test found the old single handbook page where the new space now had three.

**The web tests were written before Home and the side list showed Company.** `pnpm --dir web test app/welcome/index.test.tsx app/frame/side.test.tsx`: 2 failed, 14 passed. `a new space opens on its Company pages` failed because the rendered Home went straight from Welcome/Write a page to Get started with no Company section; `a personal space keeps Company at the side` failed because Company, Handbook, Policies and Mandates were absent from the side list. The two guards that assert existing or absent behaviour (a page of the person's own hides the Company section; a team space keeps both Company and Team) already passed red, as they should.

## Green

**Focused runs:**

| Run | Result |
| --- | --- |
| `cargo test -p factkeep --test server company` | 4 passed, 0 failed (three `company-starters` scenarios and the bare-workspace/existing-space guard) |
| `cargo test -p factkeep --test server starting` | 12 passed, 0 failed (the admin order now names About the company and Products and services too) |
| `cargo test -p factkeep --test server` | 978 passed, 0 failed, 221 ignored (browser walks) |
| `cargo clippy -p factkeep-server -p factkeep --all-targets -- -D warnings` | clean |
| `pnpm --dir web test` | 222 files, 1353 tests passed |
| `pnpm --dir web run types` | no errors |
| `cargo xtask check` | 18 checks ok, including `scenarios` and the web rules |
| `cargo xtask app` | 565 files; the first load is 199,501 bytes packed, of 200,000 |

**The full gate passed on the tree of this change.** `cargo xtask verify` ran as a managed background job in a fresh target directory without debug info (the target was built by this change's server work); its output, shortened to the headings and totals, is below, and the last line says `verify passed`:

**The full gate passed on the tree of this change.** `cargo xtask verify` ran as a managed background job on 1 January 2027, in a fresh target directory without debug info:

```text
CARGO_TARGET_DIR=/tmp/fk-company-target CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 cargo xtask verify
```

Its output, shortened to the headings, the checks and the totals, is below; the full log had 1085 lines and no `FAILED`, and the last line says `verify passed`:

```text
== format
== lint
== checks
ok    desktop / update key / boundaries / purity / routes / page links / web / web words / web keys / web hands / packages / scenarios / notes / evidence / links / index / constitution / private   (18 ok)
== app types
== app types of the views
== app tests
 Test Files  222 passed (222)
      Tests  1353 passed (1353)
== app
the first load: 199501 bytes packed, of 200000
== tests
test result: ok. 95 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.54s   (factkeep bin)
...
test result: ok. 65 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.23s   (xtask)
...
running 1199 tests (factkeep server)
test result: ok. 978 passed; 0 failed; 221 ignored; 0 measured; 0 filtered out; finished in 273.28s
... (all other packages and test binaries: 0 failed)
== desktop format
== desktop lint
== desktop tests
test result: ok. 27 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.28s
test result: ok. 0 passed; 0 failed; 19 ignored; 0 measured; 0 filtered out; finished in 0.00s
== specs
✓ change/start-a-space-with-a-company
...
Totals: 92 passed, 0 failed (92 items)
not run: the walks of the packed desktop app, see desktop/tests/packed.rs
verify passed
```

```text
VERIFY_EXIT=0
```

## Walkthrough

The change was walked through the tests and the built app, not by hand in a browser:

- **A new space's Company pages.** The server test creates a new space through `/begin` and `/v1/spaces`, reads `handbook/about`, `handbook/how-we-work` and `handbook/offer` and sees their titles, approved and readable; a second test reads the three texts and finds each asks what to fill in ("To fill in"), with no digit, price sign or invented fact; a third has the person change `handbook/about` and sees the new words the next version, and remove another starter page and sees it stay gone. A bare workspace (`factkeep server workspace add`) and a space that already existed keep their pages: the seed runs only when a space is made. (Before the follow-up below; see it for the final rule.)
- **Side list.** The web test draws the real `SideList` for a personal space (one member, only the built-in admin, no folder) and sees Company with Handbook, Policies and Mandates and no Members, Tasks or Journal; with another member the Team rows come back beside Company. `isPersonalSpace` itself is unchanged.
- **Home.** The web test draws the real `Home` for a new personal space with the three handbook pages and sees the Company section (heading, quiet line, sign + title and link for each page) between the welcome and Get started, with Welcome to Factkeep, Write a page and the tour still there; with a page of the person's own ("Prices") Home lists Prices, has no Company section and keeps the tour within reach. Home with no handbook answer (loading) shows no empty Company heading.
- **Docs and app.** `docs/desktop.md` (first start) and `docs/start.md` describe the Company section and the three starter pages; the open `first-day` and `tour` wording was updated for Company and "a page of its own"; the built app was rebuilt (`crates/review/built`), and the first load stayed under 200,000 bytes.

## Not run

- **No hand walk in a browser** of the built app. The Home and side-list screens are covered by the web tests above (the real components rendered) and by the app build and first-load check. The ignored browser walks (`crates/cli/tests/server/walk/`) were not run; the one whose count the new seed changes (`walk/graph.rs`, `6 things, 3 lines` → `8 things, 3 lines`) was updated by reasoning, not executed.
- **No existing space is given the starter pages.** Only spaces made from now on are seeded; a space that already exists keeps its pages. This is deliberate (design.md) and tested by the bare-workspace/existing-space guard; a versioned seed for old spaces was not built. (Changed by the follow-up below: a blank space that a person opens in the app now gets the starter pages once; a space with pages of its own still keeps them.)
- **No hand walk in a browser of the follow-up.** The new Home, the page Start here and the blank-space fill are covered by the server and web tests and by the re-recorded film; the ignored browser walks were not run.
- **No mobile port or other client** was changed; only the web app and the server seed.
- **`cargo xtask archive start-a-space-with-a-company` was not run.** The change stays open for the owner to read (workflow follow-up in tasks.md); no decision note was written yet.
- **Nothing was pushed, tagged, released or published.**


## Follow-up: the blank space has a starter page

Later on 1 January 2027 the owner read the 0.5 result and said: “the blank space should have a starter page.” Asked where, the owner chose both: a space that is blank and was made before this version (or with `factkeep server workspace add`) also gets the three Company pages, once; and a new space gets one starter page of the person's own, **Start here**, beside the three.

### Red

**The server tests were written before the seed had Start here or filled a blank space.** `cargo test -p factkeep --test server company`: 5 failed of the 9 (`a_new_space_starts_with_a_page_of_your_own`, `the_page_of_your_own_asks_and_invents_nothing`, `a_blank_space_gets_the_starter_pages_once`, `a_space_that_already_has_a_page_of_its_own_gets_none`, `a_removed_starter_page_does_not_come_back`). The new space's own pages were `[]` where `("start-here", "Start here")` was expected; a bare workspace listed no handbook pages; `start-here` answered `404 unknown_name: there is no page 'start-here'`; the trash of `start-here` was refused.

**The web tests were written before Home read the starter page as new.** `pnpm --dir web test app/welcome/index.test.tsx`: 2 failed of 15 (`a new space opens on its Company pages`, `Start here does not take the Company away`). With Start here in the person's pages, Home showed no Company section and did not list Start here under Your pages.

**The first trigger filled a blank space on every workspace open, and the suite said no.** With `seed::once` in `Server::workspace`, `cargo test -p factkeep --test server` failed 47 of 982: bare workspaces that tests and scripts use gained four pages and four approvals on the first key or agent request (lists, graphs, maps, commit counts, activity). The trigger moved to the first time a person opens the space in the app (`caller::opened`, a browser session); a key or an agent alone does not fill a space. Six browser-session tests then saw the starter pages and were changed to the new behaviour: `app::a_broken_store_tells_the_page_nothing_of_the_inside` (reads a page the space has, so the read comes from the broken store, after a new server opens it), `app::the_activity_says_who_did_what` (lets the person open the space before the work it looks at), `editing::pages_are_listed_place_by_place` (lists the handbook and Start here in a workspace opened in the app), `people::another_page_can_do_nothing_with_the_cookie` (expects the starter pages as the only keys the first look wrote), `people_actions::no_action_is_taken_for_a_foreign_page` (looks once in the app before it keeps what no action may change), and `web/client/shapes.test.ts` (the `activity` sample gained an artifact by a person and a review; the web type already allowed them).

### Green

| Command | Result |
| --- | --- |
| `cargo test -p factkeep --test server company` | 9 passed, 0 failed, 1 ignored (the 8 company tests and one other) |
| `cargo test -p factkeep-server seed` | 1 passed, 0 failed (`an_old_space_with_only_a_handbook_page_completes_the_set`) |
| `cargo test -p factkeep --test server` | 982 passed, 0 failed, 221 ignored |
| `pnpm --dir web test` | 222 files passed, 1354 tests passed |
| `pnpm --dir web run types` | clean |
| `cargo xtask app` | 222 files, 1354 tests; the first load: 199488 bytes packed, of 200000; `crates/review/built` has 565 files |
| `cargo xtask check` | 18 ok |
| `cargo fmt --all -- --check` | clean (after `cargo fmt --all`) |

**The full gate passed on the tree of this follow-up.** `cargo xtask verify` ran as a managed background job on 1 January 2027, in the target directory used for the release preparation without debug info:

`@text
CARGO_TARGET_DIR=/tmp/fk-release-target CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 cargo xtask verify
`@

Its output, shortened to the headings, the checks and the totals, is below; the full log had 1085 lines and no `FAILED`, and the last line says `verify passed`:

`@text
== format
== lint
== checks
ok    desktop / update key / boundaries / purity / routes / page links / web / web words / web keys / web hands / packages / scenarios / notes / evidence / links / index / constitution / private   (18 ok)
== app types
== app types of the views
== app tests
 Test Files  222 passed (222)
      Tests  1354 passed (1354)
== app
the first load: 199488 bytes packed, of 200000
== tests
test result: ok. 95 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.55s   (factkeep bin)
...
test result: ok. 65 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.27s   (xtask)
...
running 1203 tests (factkeep server)
test result: ok. 982 passed; 0 failed; 221 ignored; 0 measured; 0 filtered out; finished in 276.15s
... (all other packages and test binaries: 0 failed)
== desktop format
== desktop lint
== desktop tests
== specs
✓ change/start-a-space-with-a-company
...
Totals: 92 passed, 0 failed (92 items)
not run: the walks of the packed desktop app, see desktop/tests/packed.rs
verify passed
`@

`@text
VERIFY_EXIT=0
`@

### Walkthrough

- **Start here.** The server tests read `start-here` in two new spaces (`/begin` and `/v1/spaces`): title "Start here", version 1, approved in the maker's name and readable by a reader; its text asks what to fill in ("What do you want to write down?", "What happens to it?", "To fill in") and holds no digit or price sign. A unit test in `seed.rs` gives an old space only `handbook/how-we-work`, leaves no mark, and finds after `seed::once` the three Company pages and Start here at version 1, How we work here at version 1 with its words, and no `agents/admin`.
- **A blank space, once.** The server test opens a workspace made with `factkeep server workspace add`: with a key alone it stays empty and unmarked; with a browser sign-in the app lists the three handbook pages and Start here, approved in the key owner's name; the mark `starters` is in the workspace folder, `agents/admin` is not; after a restart a new browser look adds no second copy (versions stay 1). A space with a page of its own ("Prices") and its mark removed gets no starter page back and is marked; a removed Start here and `handbook/about` do not come back after a restart.
- **Home.** The web tests draw the real `Home` with Start here and the handbook: Your pages lists Start here before Company, the Company section and Get started stay while Start here is the only page of the person's own, and a page beyond it ("Prices") takes Home back to Your pages with the quiet tour link. The film `first-day` was recorded again with the program: 33.1 s, 1.89 MB, still 102 KB; it shows Start here on Home, then the page itself, then About the company with a line added, then the first page, then Home listing both pages.
- **Docs and app.** `README.md` (What is new in 0.5 and the first-day demo), `CHANGELOG.md`, `docs/desktop.md`, `docs/start.md` and `docs/film/SCRIPT.md` describe Start here and the blank-space fill; `cargo xtask app` rebuilt `crates/review/built`.

### Not run

- **No hand walk in a browser.** The new Home, the page Start here and the blank-space fill are covered by the server and web tests and by the re-recorded film. The ignored browser walks were not run: `walk/graph.rs` was updated by reasoning (`8 things, 3 lines` → `9 things, 3 lines`) and `walk/frame.rs` (`["Pages", "There are no pages yet."]` → `["Pages", "Start here"]`).
- **The `access` film was not recorded again.** The Access screens did not change; the 0.5 recording from before this follow-up stays in `docs/pictures`. The `first-day` film was recorded again.
- **No mobile port or other client** was changed.
- **`cargo xtask archive start-a-space-with-a-company` was not run.** The change stays open for the owner to read; no decision note was written yet.
- **Nothing was pushed, tagged, released or published.**
