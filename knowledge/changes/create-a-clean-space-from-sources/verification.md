# Verification

On 1 January 2027, on the Apple silicon Mac of this session, with Node 24, pnpm 12, a debug `factkeep` carrying the embedded app and the trial desktop bundle. The full gate ran as a managed background job with `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_PROFILE_TEST_DEBUG=0` and `CARGO_INCREMENTAL=0`.

## Red

**The page and tests did not exist.** Both new test files could not load, and the Home test failed because Make a clean space was absent:

```text
FAIL  app/bring-in/clean-space.test.tsx [ app/bring-in/clean-space.test.tsx ]
Error: Cannot find module './clean-space.tsx'
FAIL  app/bring-in/clean.test.ts [ app/bring-in/clean.test.ts ]
Error: Cannot find module './clean.ts'
FAIL  app/welcome/index.test.tsx > a new space offers Make a clean space from Get started
AssertionError: expected '<div id="bar"><button type="button" a…' to contain 'Make a clean space'
Test Files  3 failed (3)
     Tests  1 failed | 9 passed (10)
```

**The server did not serve `/clean-space`.** The app route test expected it in the answers meta and printed the old list:

```text
<meta name="answers" content="/ /activity /agents /agents/ /artifacts /bring-in /graph /home /journal /kinds /marketplace /new /pages /pages/ /people /plugins /plugins/ /start /t/ /tasks /tips /today /tour /trash /trust /trust/ /w/">
test app::the_app_has_every_address_and_its_files_are_kept ... FAILED
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1161 filtered out
```

## Green

**Focused web tests.** `pnpm --dir web exec vitest run app/bring-in/clean.test.ts app/bring-in/clean-space.test.tsx app/welcome/index.test.tsx app/bring-in/index.test.tsx app/bring-in/plan.test.ts`:

```text
Test Files  5 passed (5)
     Tests  26 passed (26)
```

**All web tests.** `pnpm --dir web test`:

```text
Test Files  212 passed (212)
     Tests  1293 passed (1293)
```

**Types.** `pnpm --dir web run types` printed `$ tsc --noEmit` and ended without an error.

**Server route.** `cargo test -p factkeep --test server --locked app::the_app_has_every_address_and_its_files_are_kept`:

```text
running 1 test
test app::the_app_has_every_address_and_its_files_are_kept ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1161 filtered out
```

**App build and first load.** `cargo xtask app` ended with `crates/review/built has 557 files` and no first-load error. The full gate reported:

```text
the first load: 199804 bytes packed, of 200000
app/bring-in/index.tsx: 7474 bytes packed, of 160000
app/welcome/index.tsx: 2291 bytes packed, of 160000
```

**Full gate.** `cargo xtask verify`, run as a managed background job (not with `nohup`), passed format, lint, repo checks, app types of the views, app tests, app build comparison, workspace tests, the review build guard, desktop format/lint/tests and every OpenSpec validation:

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
✓ change/create-a-clean-space-from-sources
Totals: 87 passed, 0 failed (87 items)
not run: the walks of the packed desktop app, see desktop/tests/packed.rs
verify passed
```

**Built app walk.** Rebuilt the trial bundle from the completed build and used the real window:

- A new Home showed **Get started** with **Take the 3-minute tour**, **Bring in notes** and **Make a clean space**; nothing asked for an account, sign-in, key or assistant. **Settings → Space** showed **Make a clean space** with a working Open link.
- **Make a clean space** opened `/clean-space` with the copy notice, **Add a folder…** and **Add files…**. Adding the invented **Tea notes** folder showed **4 notes found in 1 source. 3 other files stay out.**, with **Customers.md** marked and unticked. Adding **Suppliers** made it **6 notes found in 2 sources.** with **2 names** marked (**Customers.md**, **Invoices.md**). Adding the loose **Pricing.md** made it **7 notes found in 3 sources. 3 other files stay out.**, 5 notes ticked and **Create space with 5 notes**.
- The name field started at **Clean space**; typing **Tea shop** and pressing **Create space with 5 notes** showed **Made “Tea shop” with 5 notes**. No key or secret appeared. The old URL was settled to `/s/<old>/clean-space`, **Open Tea shop** pointed at `/s/<new>/home`, and **Back to Home** stayed in the old space.
- **Open Tea shop** loaded the new space: **Pricing** at the top, **Suppliers** with 1 page, **Tea notes** with 3 pages; no Customers or Invoices pages. The Pricing page kept its paragraph and bullet list; the Suppliers folder page showed its 1 page.
- A second pass added the same **Tea notes** folder twice: review showed **8 notes found in 2 sources. 6 other files stay out.**, 2 names marked and 6 ticked. Creating **Clean space** with 6 notes made **Tea notes** and **Tea notes 2**, each with 3 pages. The space switcher listed **My space**, **Tea shop** and **Clean space**.
- The source folders were unchanged after both clean spaces: SHA-256 checksums of the 11 files matched before and after (`diff` empty).
- Screenshots kept outside the repository: `01-first-open-home.webp` (three Get started cards), `15-clean-space-start.webp`, `16-clean-space-review.webp` (Tea shop, 3 sources, 5 ticked), `17-clean-space-done.webp`, `18-clean-space-home.webp`, `19-clean-space-pricing.webp` and `20-clean-space-duplicate.webp`.

## Not run

- The walks of the packed desktop app (`desktop/tests/packed.rs`), as `cargo xtask verify` prints. This slice walked the trial desktop bundle by hand instead.
- The old browser walks that still expect the four-step checklist in a bare space (task 4.5 of `open-without-setup`).
- A read-only or writer interactive walk. The two refusals are covered by the static test `only someone who may manage makes a clean space`; no read-only or writer account was created in the trial app.
- Light-mode and narrow-window visual review; the walk used the default dark appearance at the normal desktop window size.
- A real list over 500 notes, a real partial failure and non-Markdown attachments. The 500 limit, the Markdown filters and loose-file keys are covered by unit tests; the real walk used 11 files.
- AI organisation, summaries or rewriting. This is the deliberate foundation for it; no AI button or fake proposal was built. The clean space arranges by source and keeps the notes' text, and the older empty **New space** dialog still ends with its key dialog — this flow creates its space without that dialog.
- Keeping a folder in step from the app; that remains the separate `factkeep folder` path.
