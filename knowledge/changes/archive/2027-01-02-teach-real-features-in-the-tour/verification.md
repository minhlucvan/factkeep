# Verification

On 2 January 2027, in the release/0.5 worktree, macOS, Node 24.21.0, Chrome 159.0.8154.113. The six pictures were captured only after stage 2 and C3 were in and the lead had built the app with `cargo xtask app`; no picture is drawn or copied from another flow.

## Red

**The tour was still five text steps and the panel did not read `panel=history`.** Before the implementation, `pnpm --dir web exec vitest run app/tour/index.test.tsx app/page/panel.test.tsx`:

```text
 RUN  v5.1.2 <worktree>/web
 ❯ app/tour/index.test.tsx (9 tests | 7 failed) 35ms
   × the tour starts at Write a page 11ms
   × the tour has six steps in order 0ms
   × every step has a picture, a text and a Try it action 0ms
   × the tour's pictures are real captures kept beside it 0ms
   × each Try it opens the real action 0ms
   × the tour ends at Home or a first page 3ms
   ✓ the tour asks for no setup 11ms
   ✓ the tour adds no page and sends no request 6ms
   × someone who may only read can take the tour and sees no write action 2ms
 ❯ app/page/panel.test.tsx (6 tests | 1 failed) 9ms
   × a page address with panel=history opens the panel on History and keeps the rest of the address 1ms
 Test Files  2 failed (2)
      Tests  8 failed | 7 passed (15)
```

**The pictures were not there and not served.** `cargo test -p factkeep --test server --locked app::the_tour_pictures -- --nocapture`:

```text
running 1 test
test app::the_tour_pictures_are_real_captures_kept_beside_it_and_served ... FAILED
thread 'app::the_tour_pictures_are_real_captures_kept_beside_it_and_served' panicked at crates/cli/tests/server/app.rs:871:37:
crates/cli/../../web/app/tour/pictures/tour-1-write-a-page.webp is missing: No such file or directory (os error 2)
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1235 filtered out; finished in 6.12s
```

**Repository checks found two mistakes in the first test draft.** `cargo xtask check` reported `web/app/tour/index.test.tsx` reaching into another feature's internal `app/frame/finder.ts` and naming `fetch`; both were removed from the test (the space's throwing answers/act and the `tourActions` spies keep the guard). It also reported home-folder strings in the binary path check of `crates/review/src/built.rs`; those are now built from folder names as the text check does. The `tour:` markers are known once the delta is in place.

## Green

**Focused web tests.** `pnpm --dir web exec vitest run app/tour/index.test.tsx app/page/panel.test.tsx`:

```text
 ✓ app/tour/index.test.tsx (9 tests) 55ms
 ✓ app/page/panel.test.tsx (6 tests) 8ms
 Test Files  2 passed (2)
      Tests  15 passed (15)
```

**Types.** `pnpm --dir web run types` printed `$ tsc --noEmit` and exited 0.

**The tour, page and Home tests together.** `pnpm --dir web exec vitest run app/tour app/page app/welcome`: `Test Files 66 passed (66)`, `Tests 447 passed (447)`.

**All web tests.** `node_modules/.bin/vitest run --root web --reporter dot` (the same command `cargo xtask app` runs) in the committed tree: `Tests 1390 passed (1390)`. An earlier `pnpm --dir web test` printed the same counts (230 files, 1390 tests) before the pictures were added; a later `pnpm --dir web test` hung in its package-manager wrapper, so the direct vitest run was used.

**Repository checks.** The check run on the committed tree (`cargo xtask check`, saved to `/tmp/fk-check-final.txt`) printed `ok` for all 17 checks, including `web`, `web words`, `scenarios` and `private`.

**Review and xtask.** `cargo test -p factkeep-review --locked` passed 31 tests (including the new `a_picture_is_a_webp_of_its_own` and the WebP-aware built-file checks). `cargo test -p xtask --locked app::` passed 8 tests (including a WebP in the licence-check test).

**Spec delta.** `pnpm exec openspec validate teach-real-features-in-the-tour --strict --no-interactive` printed `Change 'teach-real-features-in-the-tour' is valid` and one note: archiving this change waits for `knowledge/specs/tour/spec.md`, which the lead writes by archiving `add-a-three-minute-tour`. The delta is in place early so the scenario check knows the new `tour:` markers; `xtask check` then reports no `tour:` finding.

**The six real pictures.** After the lead's stage-2 + C3 build (`cargo xtask app`), `node docs/film/tour.mjs --program target/debug/factkeep --work target/tour --to web/app/tour/pictures` wrote the six captures from a fresh invented Fernhill space:

```text
tour-1-write-a-page.webp 22164
tour-2-find-anything.webp 18754
tour-3-look-back.webp 29692
tour-4-bring-in-notes.webp 32648
tour-5-ask-a-helper.webp 21920
tour-6-make-it-yours.webp 34486
total 159664 bytes (each <= 80 KB; together <= 400 KB); all 1200x750 WebP at quality 80
```

Inspection of the six files:
- **Write a page** — the real editor after writing the title “Spring seed list” and the first line: “Writing. Esc when done”, Saved, the side list with Spring seed list, and the text “Broad beans and sweet peas arrive in March. The first boxes go to the market on Saturday.”
- **Find anything** — Search open over that page after typing `spring`: Pages > Spring seed list, then Or > New page “spring” and Ask “spring” on this page.
- **Look back** — Start here with the panel open on History: Newest “Bo changed the page” and “Ana made the page”, and “Nothing is lost. Bringing one back adds a new version.” Two people made two real lines; the app groups one person's saves within ten minutes into one line.
- **Bring in notes** — the review after choosing the folder Seed notes: “4 notes found in “Seed notes”. 1 other file stays out.”, the warning about one risky name, and customer-list.md marked “May hold private information” and unticked.
- **Ask a helper** — Today with “1 thing waits for you”: “Which seeds should we order first?” and “admin would make 2 pages”, with Look at it.
- **Make it yours** — the Create a space dialog over Home with Name of the new space (placeholder Tea shop), the prefilled prompt, Files and folders, and How to make it? (From a script or process / With AI).

The first run after the build failed at Look back because `target/debug/factkeep` was being relinked while it ran; with the current binary `?panel=history` opens History (checked directly: `#pan` holds Contents/Comments/Links/History and “Nothing is lost”). The set was retaken once more to show two real History lines and to type the body text as one insertion (the first char-by-char typing dropped a full stop).

**The app with the pictures embedded.** The lead ran `cargo xtask app` again; `crates/review/built` then had 561 files, the six `tour-*.webp` beside their `.gz` and their `include_bytes!` entries in `list.rs`, and the built copies were byte-identical to `web/app/tour/pictures`. `cargo test -p factkeep --test server --locked app::`:

```text
test app::the_tour_pictures_are_real_captures_kept_beside_it_and_served ... ok
test result: ok. 29 passed; 0 failed; 0 ignored; 0 measured; 1211 filtered out; finished in 10.80s
```

**A fixed-name picture is no content-hashed file.** Once the pictures were embedded, `cargo test -p factkeep-review --locked` failed `built::tests::only_a_file_with_a_mark_in_its_name_is_kept`: the names `tour-4-bring-in-notes.webp` and `tour-6-make-it-yours.webp` end in a dash and eight characters, which looked like a Vite hash, and the test assumed every kept file except `licences.txt` was immutable. Pictures keep their names when retaken and are served `no-store` on purpose. The test now treats `.webp` as a fixed name (as it already did for `licences.txt`) and `has_mark` returns false for `.webp`; the hashed js/css/svg/txt assertions are unchanged. `cargo test -p factkeep-review --locked` then passed 31 tests.

**Walk of the built `/tour`.** A headless Chrome walk against `target/debug/factkeep` (fresh invented Fernhill space; a manager and a read-only person) reported:

```text
ok manager: tour opens at Write a page, Step 1 of 6, picture loaded 1200x750
ok manager: all six steps in order via Next, each with its picture and a Try it
ok manager: Back returns to Step 5
ok manager: last step offers Back to Home and Write your first page, no Next
ok manager: Skip tour leads to Home
ok Try it: Write a page opens a new page (title box)
ok Try it: Find anything opens Search
ok Try it: Look back opens /pages/start-here?panel=history with the History panel ready
ok Try it: Bring in notes opens /bring-in
ok Try it: Hand work to a helper opens the hand-over line
ok Try it: Open Today leads to /today
ok Try it: Create a space opens the one form over Home (/home?create-space)
ok Try it: Open Settings opens the Settings window
ok read-only: every step shows its picture and text, only read Try its, no Write your first page; last step has Back to Home
ok read-only: Open Search works
ok read-only: Open History beside Start here works
ok read-only: Open Today works
ok read-only: Open Settings works
no page errors
```

The walk also confirmed the pictures at 1200×750 in the browser (`naturalWidth` 1200, `naturalHeight` 750) for both people and that the tour added no page until its Write it was pressed.
**Full gate (the lead's `cargo xtask verify` on the committed tree).** The run printed the sections below; the server suite reported `1019 passed; 0 failed; 221 ignored`, desktop unit tests `35 passed; 0 failed`, and the specs check `Totals: 98 passed, 0 failed (98 items)`:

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

The earlier attempts on the way to that gate failed on other work or the machine, not on C2: a link ran out of disk space (`No space left on device`), the CLI help was 3003 characters against its < 3000 check, and the new `GET /v1/desktop/next` read accepted an unknown `colour` query; the lead fixed those in the commits that followed (`ca9a56fa`, `518fce2b`, and the read fix) and the gate above passed.
## Not run

- Re-validation of our delta after `add-a-three-minute-tour` is archived and `knowledge/specs/tour/spec.md` exists: our change cannot be archived before that main spec; the delta is in place early so the scenario check knows the new `tour:` markers. (To update when the archive completes.)
- The walks of the packed desktop app, as `cargo xtask verify` prints.
