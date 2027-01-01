# Create a clean space from sources

## Why

People arrive with notes spread across several folders and loose files, and want a tidy new space without mixing them into *My space*. The reviewed folder import now handles one folder; this adds a list of folders and files, a grouped review, and a **new space** that holds the clean copy. The AI arrangement the owner asked for needs a real assistant or cloud account that does not exist yet; this change builds the trustworthy foundation that an AI proposal can fill later, without pretending to be AI.

## What Changes

- **Make a clean space from Home, Settings and Bring in notes.** A new space's **Get started** adds a **Make a clean space** card beside the tour and Bring in notes; **Settings → Space** and the Bring in notes page link to it. It leads to `/clean-space`.
- **A list of sources, reviewed before anything is made.** At `/clean-space`, someone who looks after the space adds one or more folders and individual files. Factkeep lists each source and its eligible Markdown notes by name, with counts and other files left out; names that may hold secrets or other people's information are marked and start unticked. A space name (default **Clean space**) is typed here. Nothing is made before **Create space with N notes**.
- **A new space, not a mess in My space.** The button makes a new space through the existing spaces action, without showing a key, signs the browser in to it, and copies the chosen notes into it as ordinary pages. A folder source becomes a folder named after it, keeping subfolders; individual files become pages at the top. A repeated folder name gets a number; titles and Markdown text are kept; the source folders are never changed.
- **Only someone who looks after the space may make one.** Someone who may only read or only write sees why they cannot make a new space and no chooser; a writer is offered Bring in notes instead.
- **AI is explicitly out of scope.** The page arranges by source and keeps the text as it is. No model can suggest or rewrite anything here; the next change can add **Organise with AI** on the same reviewed list once a real local or cloud assistant path exists.
- **Routes, docs and tests follow.** `/clean-space` joins the app and server route lists; `docs/desktop.md`, `CHANGELOG.md` and a decision note describe the new-space copy; tests cover the entry, source scan, risky names, refusal, duplicate folders, loose files and the import.

## Capabilities

### New Capabilities

- `clean-space`: Home's Make a clean space entry, the multi-source review, manager-only refusal, and copying chosen notes into a new space.

### Modified Capabilities

None. Bring in notes into the current space keeps its promise; this is a new optional path.

## Impact

- **Where:** `web/app` adds the clean-space flow under the Bring in notes feature and the Home, Settings and Bring in notes entries; `crates/server` adds `/clean-space` to the app page list and people-only text route; docs and changelog mention it. No new crate, dependency or import rule.
- **No contract, store or server action change.** It uses the existing `POST /v1/spaces` to make the space and `POST /v1/do/page.save` to copy the notes, with the browser's sessions. The chosen folders are read through the browser's picker and never handed to a server path.
- **Not in this change:** AI organisation, summaries or rewriting, app-owned two-way sync, moving or deleting source files, non-Markdown attachments or PDF/Office conversion, folders over 500 notes total, merging duplicates, automatic switching after creation, a key dialog, accounts or cloud, phone pairing, and the version bump.
