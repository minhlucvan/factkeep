# Verification

On 1 January 2027, on the Apple silicon Mac of this session (macOS 27.0.1), with Node 24, pnpm 12, a debug `factkeep` carrying the embedded app, and the trial desktop bundle. The full gate ran as a managed background job with `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_PROFILE_TEST_DEBUG=0` and `CARGO_INCREMENTAL=0`.

## Red

**The tour was not there.** The new Home tests failed because Home had no Get started section or tour link, and the tour test could not load its missing component:

```text
FAIL  app/welcome/index.test.tsx > a new space offers the tour from Get started
AssertionError: expected '<div id="bar"><button type="button" a…' to contain 'Get started'
FAIL  app/welcome/index.test.tsx > a space with pages keeps the tour within reach
AssertionError: expected '<div id="bar"><button type="button" a…' to contain 'Get started'
FAIL  app/tour/index.test.tsx [ app/tour/index.test.tsx ]
Error: Cannot find module './index.tsx'
Test Files  2 failed | 206 passed (208)
     Tests  2 failed | 1266 passed (1268)
```

After the owner's note about good UI/UX on the first day and every day, the returning-space test was tightened to require the pages before a quiet link, no Get started heading, and no tour entry while the page list is loading. Those rules passed only after the two-mode Home and the loading guard were built.

**The server did not serve `/tour`.** `crates/cli/tests/server/app.rs` expected `/tour` in the app's answers meta; the test failed before the route existed, and its failure printed the old list:

```text
<meta name="answers" content="/ /activity /agents /agents/ /artifacts /graph /home /journal /kinds /marketplace /new /pages /pages/ /people /plugins /plugins/ /start /t/ /tasks /tips /today /trash /trust /trust/ /w/">
...
failures:
    app::the_app_has_every_address_and_its_files_are_kept
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1161 filtered out
```

## Green

**Focused web tests.** `pnpm --dir web exec vitest run app/tour/index.test.tsx app/welcome/index.test.tsx`:

```text
Test Files  2 passed (2)
     Tests  12 passed (12)
```

**All web tests.** `pnpm --dir web test`:

```text
Test Files  208 passed (208)
     Tests  1274 passed (1274)
```

**Types.** `pnpm --dir web run types` printed `$ tsc --noEmit` and ended without an error.

**Server route.** `cargo test -p factkeep --test server --locked app::the_app_has_every_address_and_its_files_are_kept`:

```text
running 1 test
test app::the_app_has_every_address_and_its_files_are_kept ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1161 filtered out
```

**App build and first load.** `cargo xtask app` ended with `crates/review/built has 553 files` and no first-load error. `cargo xtask verify` reported:

```text
the first load: 199700 bytes packed, of 200000
app/tour/index.tsx: 3421 bytes packed, of 160000
app/welcome/index.tsx: 2095 bytes packed, of 160000
```

**Full gate.** `cargo xtask verify`, run as a managed background job (not with `nohup`), passed format, lint, repo checks, app types of the views, app tests, app build comparison, workspace tests, desktop format/lint/tests and every OpenSpec validation:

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
✓ change/add-a-three-minute-tour
Totals: 85 passed, 0 failed (85 items)
not run: the walks of the packed desktop app, see desktop/tests/packed.rs
verify passed
```

**Built app walk.** Rebuilt the trial bundle from the final `factkeep`, launched it on a fresh data folder, and used the real window:

- A new space's Home showed **Welcome to Factkeep**, **Write a page**, then **Get started** with the **Take the 3-minute tour** card, and nothing about an account, sign-in, key, folder or assistant.
- The card opened `/tour` at **Step 1 of 5 · about 3 minutes**. **Next** moved through all five steps; **Back** was disabled on the first step, and the step count, progress rules and heading changed each time.
- The sidebar's Pages list stayed empty through all five steps: the tour itself added no page.
- The last step showed **Back to Home** and **Write your first page**. **Write your first page** opened a new blank page (`Untitled`) in writing mode and the page appeared in Pages.
- The sidebar's **Home** link led to the everyday Home: **Good morning, Mac**, **Your pages** with `Untitled`, then the quiet line “New here, or want a refresher? **Take the 3-minute tour**.” No Get started section stood there.
- The quiet link opened the tour again; **Skip tour** led to Home. A second run through **Next** to step 5 and **Back to Home** also led to Home.

Screenshots kept outside the repository: `01-first-open-home.webp` (new Home with Get started), `03-home-with-a-page.webp` (everyday Home with the quiet tour link), `04-tour-step-1-welcome.webp` through `08-tour-step-5-make-it-yours.webp`, and `09-first-page-from-tour.webp`.

## Not run

- The walks of the packed desktop app (`desktop/tests/packed.rs`), as `cargo xtask verify` itself prints. This slice walked the trial desktop bundle by hand instead.
- The old browser walks that still expect the four-step checklist in a bare space (the open task 4.5 of `open-without-setup`).
- A read-only person's interactive walk. The read-only ending is covered by the static test `someone who may only read can take the tour`; no read-only account was created in the trial app.
- Light-mode and narrow-window visual review. The walk used the default dark appearance at the normal desktop window size; the new rules use the existing colour tokens and the same 640 px and 800 px breakpoints as the rest of the app.
- Tour completion or “seen” state: deliberately out of scope, so there is nothing to store or verify.
