# Teach real features in the tour

## Why

The three-minute tour at `/tour` is five steps of text that teach principles — Welcome to Factkeep, Write anything, Every page keeps its story, Helpers ask first, Make it yours — with static EXAMPLE cards and no link to the real screens. The owner asked (C2) for the tour to be made again as a guide to using the real features, with pictures and text and more value for the person: the work of the space is shown, not described.

## What Changes

- **Six value-first steps at `/tour`.** Write a page, Find anything, Look back, Bring in notes, Ask a helper, Make it yours. Each step shows a real picture of a screen of the app, two to four sentences on what the person can do and why it matters, and one **Try it** action that opens the real thing. The clickable step index, “Step n of 6 · about 3 minutes”, Skip tour, Back and Next stay; the EXAMPLES and principle-only steps go.
- **Try it opens the real feature.** Write a page uses the same action as Home; Find anything opens Search; Look back opens a page with its History panel beside it at `/pages/start-here?panel=history` (and the page reads `panel=history`); Bring in notes leads to `/bring-in`; Ask a helper opens Hand work and Today; Make it yours opens the one Create a space form (`/home?create-space`) and Settings. Read-only hides every write or create action and the final write; the read actions (Search, History, Today, Settings, Back to Home) stay.
- **The tour still asks for nothing and changes nothing.** No form, sign-in, key, account or assistant setup; no page, action or request to the space when a step is viewed; no demo space; Try it only acts when clicked.
- **Real captures, served beside the tour.** Six pictures at `web/app/tour/pictures/tour-{1-write-a-page,2-find-anything,3-look-back,4-bring-in-notes,5-ask-a-helper,6-make-it-yours}.webp`, each 1200×750 WebP at most 80 KB (at most 400 KB together). They are copied flat to the app by `publicDir` and embedded by `cargo xtask app`, outside the Vite manifest and the first load; `Answer::picture` serves them as `image/webp` under the app's own CSP to a signed-in session. `docs/film/tour.mjs` retakes them from the built app in a fresh invented space after any screen change; `docs/film/README.md` says how.
- **The pictures stay true.** Tests check every step names a picture, each source picture exists and is a 1200×750 WebP within budget, each is in the app and served only to a signed-in session, and the six stay off the first load. A capture test or a changed screen that was not retaken fails these checks.
- **Home's tour card copy follows.** The Get started description names what the tour shows: “Six short steps with the real screens: write a page, find it, keep its history, and see how helpers ask first.” The entry and quiet revisit link stay; `welcome/index.tsx` is changed by the C3 work, which applies these exact words.

## Capabilities

### Modified Capabilities

- `tour`: the six-step, picture-and-Try-it guide at `/tour`; the real actions each Try it opens; the read-only rules; the pictures as real captures kept beside the tour and served by the app; and the promises that the tour asks for nothing, adds nothing and ends at Home or a first page.

## Impact

- **Where:** `web/app/tour` owns the six steps, their CSS, the pictures and their tests; `web/app/page/{panel,one}.tsx` teach a page address `panel=history`; `web/vite.config.ts` copies the flat pictures outside the manifest; `crates/review/src/{built,api}.rs` serve WebP with a new `Answer::picture`; `xtask/src/app.rs` names WebP as ours so it is not treated as a licence-carrying package asset; `crates/cli/tests/server/app.rs` checks the pictures are in the app and served; `docs/film/tour.mjs` and `docs/film/README.md` capture them; `knowledge/changes/teach-real-features-in-the-tour` holds this change. The Get started card copy lives in `web/app/welcome/index.tsx`, changed by the C3 work with the exact words above.
- **No contract, store, protocol, route or server API change.** `/tour` is already an app page. No new crate, dependency, import rule or setting. Pictures are static app files, not user data and not in the Vite manifest.
- **Not in this change:** a seeded demo space, tracking whether the tour was seen, a guided overlay or arrow-key walk, a new route, changes to `/bring-in` or Create a space themselves, the film/story captures of other flows, and the version bump.
