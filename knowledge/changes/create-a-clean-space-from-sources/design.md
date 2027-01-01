# Design

## Context

`/bring-in` already reads one folder in the browser, reviews its Markdown notes, and copies chosen notes into the current space under a folder named after the source. The owner asked for a bigger move: give Factkeep a list of folders and files and have a clean space built from them. AI can suggest the arrangement later, but no real assistant or account path exists yet; no model key may return as a wall on the first day.

Home's first-day **Get started** has the tour and Bring in notes; an everyday Home has a quiet link to each. A clean space is a new destination, not another mode of the current pages: *My space* must stay calm and the source folders must never be touched.

## Goals / Non-Goals

**Goals:** add several folders and files to one list; review every source and note before anything is made; create a **new space** from the chosen notes; one folder per folder source with subfolders kept; individual files at the top; duplicate folder names numbered; no key shown; only a manager may do it; no AI claim.

**Non-Goals:** AI arrangement, summaries or rewriting; two-way sync; moving or deleting source files; non-Markdown files; reading more than 500 notes; merging duplicate notes; auto-switching to the new space; changing the existing empty New space dialog; accounts or cloud.

## Decisions

### One route in the same lazy part

`/clean-space` is a page of the app and shares the `BRING_IN` lazy part in `web/app/app.tsx`. It lives under `web/app/bring-in/` as `clean-space.tsx`, importing `./plan.ts` directly, so the feature import rule is untouched and no new chunk is made. The page adds one route branch; the server adds `/clean-space` to `PAGES_OF_APP`, `is_page`, its text refusal and the app-route test. The first load is close to its 200 KB limit, so `cargo xtask app` must still pass; if the branch does not fit, the fallback is a query mode on `/bring-in`, not a heavier first load.

### Sources are a list; folder sources become folders, loose files stand at the top

A source is either a chosen folder or a chosen group of individual files. A folder source keeps its top folder name and its relative paths (`Tea notes/Shop/Evening.md`); an individual file has only its name (`Pricing.md`). The same scan rules as Bring in notes apply per source (`scanOf`): `.md`/`.markdown`, no hidden or skipped folder, at most 2 MB each, and no more than 500 notes across the whole list. Names that may hold secrets or other people's information are marked and start unticked. Sources can be added and removed while reviewing; choices already made are kept when another source joins.

On create, every source folder gets a free top-level folder (`tea-notes`, or `tea-notes-2` when another source or reserved scope takes it) and its notes use `keyOf(prefix, path)`, keeping subfolders. Each individual file gets a free top-level key from its file name; a collision gets `-2`. All keys are unique and no page is replaced; a duplicate leaf within a folder source retries its suffix. The same `freeTop` helper backs the clean space and the earlier single-folder import.

**Rejected:** one flat pile of pages. Folders are what makes a clean space clean, and the source folder name is the clearest free structure. **Rejected:** a folder named “Files” for loose files. Loose files at the top read like pages; a synthetic folder adds a level the person did not choose. **Rejected:** asking the user to pick a prefix per source. That is a technical question; a clear default with a number on collision is enough, and they can rename in the app.

### A new space through the existing spaces action, no key shown

The page calls `POST /v1/spaces` with the typed name (default **Clean space**) through the current space's action, which signs the browser in to the new space. The answer's one-time key is ignored and never shown: the desktop and browser already hold the session, and the owner asked that keys stay out of this path. The URL is settled to `/s/<old>/clean-space` so the old space stays addressable now that the browser is signed in to two; then a fresh `Wire` for `/s/<new>` writes the chosen notes with `POST /v1/do/page.save`. Nothing is written to the old space. After the copy, the page shows the new space's name and a full link to `/s/<new>/home`; it does not reload the window mid-import.

**Rejected:** using the existing New space dialog. It ends with a “Your key” dialog and does not switch spaces; that is both the wall and the wrong ending. **Rejected:** making the space on the server in one new import action. The two existing actions already carry the checks, sessions and history; an orchestrating action would be a second write path to keep in step. **Rejected:** auto-navigating to the new space. A progress or failure list would be lost, and a person should see what was made before leaving the old space.

### What the page says, and what it does not

The page says it copies notes into a new space, gives each folder source its own folder, keeps each note's Markdown text and title, and leaves the source folders unchanged. It does not say “AI”, “organise with AI” or “clean up” in a way that promises rewriting. The structure is deterministic. A later change can put an AI proposal on the same reviewed list and plan shape, behind a real assistant or cloud account; the person will still press the Create button.

Only someone whose role is `manage` sees the page's chooser and Create action. Read-only and writing members see why they cannot make a space; a writer gets a link to `/bring-in` to bring notes into the current one. The server still checks `/v1/spaces` and `page.save`.

### Where it is offered

A new space's **Get started** gets a third card, **Make a clean space**, in teal with a home sign, after the tour and Bring in notes. **Settings → Space** and a quiet line on the Bring in notes page offer it. Everyday Home keeps its two quiet links; adding a third would crowd it, and Settings is where a new-space action belongs after the first day. The card and Settings entry appear only for someone who may manage.

## Risks / Trade-offs

- **The new space can exist with fewer pages than chosen if a save fails or the window closes.** → Each failure is listed in the done screen; the new space is real and can be opened or deleted. The source folders were never touched. No transactional rollback exists.
- **Two spaces in one browser confuse links without a prefix.** → Settle the current URL after `/v1/spaces` and link to the new space with its full `/s/<address>/home` path. `Space` already keeps its own `/s/<old>` prefix for its requests.
- **Keys can collide across sources.** → Reserve folder prefixes first, reserve loose-file keys next, retry a leaf on `exists`, and never overwrite.
- **The first load is near its limit.** → Reuse the lazy part, check `cargo xtask app`, and fall back to a query mode if needed.
- **The folder picker differs across WebViews.** → Folder and file inputs are separate. If a folder picker returns plain files, they are treated as an individual-files source; no source is silently dropped.
- **The page could look like AI when it is not.** → No AI wording, no fake proposal. The decision note records that the AI step waits for a real model path.

## Migration Plan

No data migration and no server action. Add the route, the page and entries, then test and walk. Rollback removes the route, page and links; spaces and pages already made are ordinary spaces and pages and can be deleted in the app. The decision is recorded in `knowledge/decisions/D-a-clean-space-is-a-new-space-copy.md`.
