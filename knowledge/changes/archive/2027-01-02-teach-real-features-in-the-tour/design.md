# Design

## Context

The tour is an ordinary app page (`web/app/tour/index.tsx`, a lazy part) behind Home's Get started card and quiet revisit link. Today it is five text steps with static EXAMPLE cards and a final write action. Stages 2 and 3 change the screens the tour should teach — one agent page and one-click setup, and one Create a space form over Home — so the tour is rebuilt last and its pictures are captured from the final screens. The app renders static markup in its web tests rather than driving a browser; the pictures are real captures of the built program, taken by a script under `docs/film`, not drawn by hand.

## Goals / Non-Goals

**Goals:** six short value-first steps; a real picture, two to four sentences and one Try it for every step; Try it opens the real feature; read-only hides every write or create action; the tour stays a guide that asks nothing and changes nothing; real pictures that are retaken when a screen changes; pictures served without entering the Vite manifest or the first load.

**Non-Goals:** a seeded demo space, stored progress or “seen” state, a forced overlay, keyboard shortcuts of its own, a new route, and drawing mock screenshots in the repo.

## Decisions

### Six steps with the picture below the copy, not a two-column mockup

Each step is a heading, two to four sentences, a **Try it** row and then a full-width picture (1200×750) of the real screen, with a clickable six-step index above and Back / Next / Skip below. The step names and order are fixed: Write a page, Find anything, Look back, Bring in notes, Ask a helper, Make it yours. The copy is stored as text with `**bold**` markers so tests can count sentences and check that each step has a picture, a text and an action; the picture's alt text describes what the capture shows. The copy names only labels the app really uses (Write a page, New page, Search, ⌘K, History, Bring in notes, Hand work to the team, H, Today, Settings, Create a space).

The mockup's two-column layout was drawn for small close mocks. A real 1200×750 capture at that width would be unreadable, so the real picture spans the tour card and the copy sits above it. **Rejected:** keeping close mocks; the owner asked for the real screens and the plan says the pictures are captures of the app. **Rejected:** importing pictures through Vite's manifest so the HTML can use hashed names; it would count their bytes in the 160 KB part budget and change the addresses on every capture. **Reversible if:** a narrow viewport needs a smaller crop; then the script can take a second size and the `<img>` can offer a `srcset`, without changing the six step promises.

### Pictures live flat beside the tour and are served at `/built/`

The six source files are `web/app/tour/pictures/tour-<n>-<name>.webp`, flat. `web/vite.config.ts` sets `publicDir: "app/tour/pictures"` for the app build, so Vite copies them to `target/web-app` at the root without listing them in `manifest.json`; `cargo xtask app` embeds every file, so they land in `crates/review/built` and `FILES` next to the JS and CSS. `crates/review/src/built.rs` sends `.webp` through the new `Answer::picture` (`image/webp`, the app's `OWN` CSP with `img-src 'self' blob:`, and no `kept()` because the file name never changes — a browser must ask again after a recapture). `xtask/src/app.rs` counts `webp` as ours so the licence check does not treat a picture as a package asset. The tour accesses them by their fixed `/built/tour-…webp` names; the browser requests only the current step's picture because only the current step is drawn.

**Rejected:** storing pictures under `crates/review/built/` by hand or inlining them in TS as data URLs; the first bypasses `cargo xtask app`, the second grows the lazy part and loses caching. **Rejected:** keeping them in the Vite manifest; a picture would be counted in the part's 160 KB budget and its hash would be rewritten in tests and pictures. **Reversible if:** pictures need cache-busting; then hash them at capture time and keep `kept()`, accepting the same-name invariant change.

### Try it goes to the real action; the tour view sends nothing

`tourActions({ newPage, find, settings })` is a small pure function that turns the app's own hooks into the actions the tour calls: `newPage("", { isAtOnce: true })` (the same call as Home's Write a page), `find()` (the same command as ⌘K/Search), `keys.run("hand", "click")` (the same command as H and Hand work to the team), and `opening.settings("space")` (the same Settings window). Links use `useGoing().link()` for `/pages/start-here?panel=history`, `/bring-in`, `/today`, `/home` and `/home?create-space`. The component reads no answer, sends no action and makes no request while it is drawn; its only load is the current step's picture. A test renders every step against a space whose `answers.read` and `act` throw and with `fetch` replaced, and calls `tourActions` with spies to prove the wiring.

The Try it for Look back opens **Start here** with `?panel=history` rather than asking the server for the newest page: a request to find “newest” would make viewing the step send something, and Start here exists in every new space. `panelIn` in `web/app/page/panel.tsx` removes `panel` from the page's query and returns `history`; `OnePage` passes it to `usePanel`, which opens the panel on History once when the page mounts, and the rest of the address (`v`, view parameters) is unchanged. **Rejected:** finding the newest page on the server; **rejected:** a demo page seeded for the tour.

### Read-only keeps every step and only read actions

Every step is drawn for someone who may only read. Their Try its are Open Search, Open History beside Start here, Open Today and Open Settings; the final step is Back to Home with no Write your first page. The write or create Try its are hidden when `me.role === "read"`: Write a page, Bring in notes, Hand work to a helper and Create a space. A person with the work role sees the write Try its and Settings but not Create a space (managing the space is a manager's action, as on Home); a manager sees Create a space and Settings. The decision uses the same role rules as the app's own controls (`useNewPage()` is absent for read-only; `me.role === "manage"` for a new space).

### The pictures are captured by a script, not drawn

`docs/film/tour.mjs` reuses `World` from `docs/film/world.mjs` and the headless Chrome/CDP pattern of `guide.mjs`. It starts a fresh invented Fernhill space (the film's invented company, no private data), writes the page “Spring seed list” through the real editor, prepares versions of Start here, a folder for Bring in notes with one risky name left unticked, and a waiting brief in Today, then opens each real screen and captures the viewport at 1200×750 as WebP (quality 80, lowered only if a picture would exceed 80 KB). It writes the six files into `--to` (default `web/app/tour/pictures`) and fails if a screen is not there, a picture is not a WebP of 1200×750, one is over 80 KB or all six are over 400 KB. `docs/film/README.md` records the command and says to run it again after a screen changes.

**Rejected:** copying `docs/pictures` stills; they show other flows and are not the six states this tour teaches. **Rejected:** hand-drawn SVGs or mockups; the tour promises real captures. **Reversible if:** the app gets a stable capture fixture that is cheaper to run than a fresh World; the script can use it without changing the pictures' promise.

### Home's entry text stays with the Home change

The Get started card and quiet link stay exactly where they are (`web/app/welcome/index.tsx`). The C3 work owns that file and applies the exact description line sent by this work: “Six short steps with the real screens: write a page, find it, keep its history, and see how helpers ask first.” The tour itself has no entry logic and no Home file.

## Risks / Trade-offs

- **Pictures drift from the screens.** → The capture script is one command; the README says to run it after any screen change; tests pin the six names, size, dimensions and serving. A future screen change that alters a captured state should run the script in the same change.
- **First-load budget.** → Pictures are public files, not manifest assets; only the lazy tour part names them, and only the current step's `<img>` is in the DOM. `cargo xtask app` must print the first-load and part budgets without an error, and `crates/cli/tests/server/app.rs` asserts no `.webp` is on the first-load page.
- **The WebP in the binary grows the program.** → Six pictures at most 400 KB plain, twice that when packed beside them in `FILES`; `pack` keeps the smaller bytes for sending, and `built` does not send a larger gzip. The total stays under 1 MB.
- **A tour picture can show invented example content only.** → The script uses the Fernhill company and its own invented notes; no home folder path, real name or key is written into a picture. The built-file test keeps checking that no built file names a computer path; pictures are binary and are checked byte-wise for the same forbidden paths, while the date check stays for text files only (a screenshot shows content dates, not the build date).
- **The tour copy can mention something the app does not do.** → Every Try it and label refers to a real control tested in the app; the review of the built screens happens in the same change, and the final walk is recorded in verification.

## Migration Plan

No stored data or route changes. Add the tests and the tour, add the serving and panel handling, then capture the six pictures from the built app and rebuild it. Rollback removes the six step component, the publicDir/picture serving and the panel query handling; `/tour` falls back to the previous tour and no data needs repair. Existing bookmarks and links to `/tour` keep working throughout.
