# Tasks

## 1. Contract and failing tests

- [x] 1.1 Write the proposal, design, these tasks and the `tour` spec delta. The delta is placed at `specs/tour/spec.md` before `add-a-three-minute-tour` is archived so the repository's scenario check knows the new markers while stage 2 and C3 land; OpenSpec reports only that archiving this change waits for `knowledge/specs/tour/spec.md`. Test: `pnpm exec openspec validate teach-real-features-in-the-tour --strict --no-interactive`
- [x] 1.2 Rewrite the tour web tests: six steps in order, the first step, every step's picture, text and Try it, each Try it's real action, the ending, no setup, no request or page on view, and the read-only rules. File: `web/app/tour/index.test.tsx`. Test: `pnpm --dir web exec vitest run app/tour` — keep the red output in `verification.md`.
- [x] 1.3 Add the `panel=history` tests: `panelIn` strips the panel from the page query and returns History; `usePanel` opens on History once; an unknown name opens nothing. File: `web/app/page/panel.test.tsx`. Test: `pnpm --dir web exec vitest run app/page` — keep the red output.
- [x] 1.4 Add the picture test: every source picture exists at `web/app/tour/pictures`, is a 1200×750 WebP of at most 80 KB (400 KB together), is in `FILES` and answers a signed-in request with `image/webp`; a signed-out request is refused; no picture is on the first load. File: `crates/cli/tests/server/app.rs`. Test: `cargo test -p factkeep --test server -- app::` — keep the red output.

## 2. Serving the pictures

- [x] 2.1 Add `publicDir: "app/tour/pictures"` to the app build in `web/vite.config.ts`, flat and outside the manifest.
- [x] 2.2 Add `Answer::picture` in `crates/review/src/api.rs` (`image/webp`, the `OWN` CSP, not `kept`) and serve `.webp` through it in `crates/review/src/built.rs`; teach `built.rs`'s tests the WebP kind, the no-pack rule for pictures and the binary-safe path check. Test: `cargo test -p factkeep-review`
- [x] 2.3 Name `webp` as ours in `xtask/src/app.rs` so a picture is not treated as a licence-carrying package asset, with a test. Test: `cargo test -p xtask app::`

## 3. The six-step tour

- [x] 3.1 Rebuild `web/app/tour/index.tsx` and `tour.css`: six steps (Write a page, Find anything, Look back, Bring in notes, Ask a helper, Make it yours), picture beside the copy, 2–4 sentences, Try it, clickable step index, Step n of 6, Skip tour, Back/Next, ending, read-only rules, no request on view. Export `STEPS` and `tourActions` for the tests. Test: `pnpm --dir web exec vitest run app/tour`
- [x] 3.2 Teach `?panel=history`: `panelIn` and an initial History tab in `web/app/page/panel.tsx`, and `OnePage` in `web/app/page/one.tsx` reads it without passing it to the page query. Test: `pnpm --dir web exec vitest run app/page`
- [x] 3.3 Type-check the web. Test: `pnpm --dir web run types`

## 4. Real pictures and the capture script

- [x] 4.1 Write `docs/film/tour.mjs` reusing `World` and headless Chrome: a fresh invented Fernhill space, the six real screens, WebP 1200×750 at most 80 KB each and 400 KB together, written to `--to`; add the note in `docs/film/README.md`.
- [x] 4.2 After stage 2 and C3 are green and the lead has built the app, run `node docs/film/tour.mjs --program target/debug/factkeep --work target/tour --to web/app/tour/pictures`, inspect the six pictures, and record the command, sizes and any re-run in `verification.md`. Ask the lead to rebuild the app with the pictures, then run `cargo test -p factkeep --test server -- app::` and `cargo test -p factkeep-review`. (Captured and inspected: six WebPs in `web/app/tour/pictures`, 159664 bytes together; the lead's second `cargo xtask app` embedded them; `cargo test -p factkeep --test server --locked app::` passed 29 and `cargo test -p factkeep-review --locked` passed 31 after the fixed-name picture test fix.)

## 5. Docs, guards and verification

- [ ] 5.1 After `knowledge/specs/tour/spec.md` exists (lead archives `add-a-three-minute-tour`), check the delta's MODIFIED and REMOVED requirement names against the archived spec, update them if the archive differs, and validate: `pnpm exec openspec validate teach-real-features-in-the-tour --strict --no-interactive`
- [x] 5.2 Run the targeted checks and record the outputs in `verification.md`: `pnpm --dir web exec vitest run app/tour app/page app/welcome`, `pnpm --dir web exec vitest run`, `pnpm --dir web run types`, `cargo test -p factkeep --test server -- app::`, `cargo test -p factkeep-review`, `cargo test -p xtask app::`, and `cargo xtask check`.
- [x] 5.3 Walk the built tour: `/tour` six steps with pictures, Try it of each step, Skip/Back/Next, the ending, a read-only view if possible, and `/pages/start-here?panel=history`. Record what was seen in `verification.md`. (Walked as manager and read-only: all six steps, pictures loaded 1200x750, every Try it, Skip/Back/Next, ending; recorded under Green.)
- [ ] 5.4 Ask the lead for the final `cargo xtask verify` (the owner of that run); paste what it printed in `verification.md` under Green and Not run. Do not commit, push, tag or release.