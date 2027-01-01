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

- **A new space's Company pages.** The server test creates a new space through `/begin` and `/v1/spaces`, reads `handbook/about`, `handbook/how-we-work` and `handbook/offer` and sees their titles, approved and readable; a second test reads the three texts and finds each asks what to fill in ("To fill in"), with no digit, price sign or invented fact; a third has the person change `handbook/about` and sees the new words the next version, and remove another starter page and sees it stay gone. A bare workspace (`factkeep server workspace add`) and a space that already existed keep their pages: the seed runs only when a space is made.
- **Side list.** The web test draws the real `SideList` for a personal space (one member, only the built-in admin, no folder) and sees Company with Handbook, Policies and Mandates and no Members, Tasks or Journal; with another member the Team rows come back beside Company. `isPersonalSpace` itself is unchanged.
- **Home.** The web test draws the real `Home` for a new personal space with the three handbook pages and sees the Company section (heading, quiet line, sign + title and link for each page) between the welcome and Get started, with Welcome to Factkeep, Write a page and the tour still there; with a page of the person's own ("Prices") Home lists Prices, has no Company section and keeps the tour within reach. Home with no handbook answer (loading) shows no empty Company heading.
- **Docs and app.** `docs/desktop.md` (first start) and `docs/start.md` describe the Company section and the three starter pages; the open `first-day` and `tour` wording was updated for Company and "a page of its own"; the built app was rebuilt (`crates/review/built`), and the first load stayed under 200,000 bytes.

## Not run

- **No hand walk in a browser** of the built app. The Home and side-list screens are covered by the web tests above (the real components rendered) and by the app build and first-load check. The ignored browser walks (`crates/cli/tests/server/walk/`) were not run; the one whose count the new seed changes (`walk/graph.rs`, `6 things, 3 lines` → `8 things, 3 lines`) was updated by reasoning, not executed.
- **No existing space is given the starter pages.** Only spaces made from now on are seeded; a space that already exists keeps its pages. This is deliberate (design.md) and tested by the bare-workspace/existing-space guard; a versioned seed for old spaces was not built.
- **No mobile port or other client** was changed; only the web app and the server seed.
- **`cargo xtask archive start-a-space-with-a-company` was not run.** The change stays open for the owner to read (workflow follow-up in tasks.md); no decision note was written yet.
- **Nothing was pushed, tagged, released or published.**
