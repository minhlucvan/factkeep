# Bring notes in without an agent

## Why

People arrive with notes in a folder, and today the only way in is a folder rule an agent keeps in step and a person approves. That puts an agent, a rule and two-way sync in front of a simple act. 0.5 needs a folder of notes to come in from the app itself, with no terminal, key, agent or approval.

## What Changes

- **Bring in notes from Home.** A new space's **Get started** section adds a second card, **Bring in notes**, beside the tour; an everyday Home keeps a quiet **Bring in notes from a folder** link beside the tour link. **Settings → Space** offers it too. All lead to `/bring-in`.
- **Review the note names first.** `/bring-in` opens the system folder picker. Factkeep lists only the Markdown notes that can come in, with their names, a count and how many other files stay out. Names that may hold secrets or other people's information are marked and start unticked. No page is written before **Bring in N notes** is pressed.
- **A copy becomes ordinary pages.** The chosen files are read in the browser and saved through the existing page-save action as ordinary pages under a folder named after the source, keeping subfolders, Markdown text and the first heading (or file name) as title. A source name that is taken gets a new folder name.
- **No agent, key, rule or approval.** The import creates no folder rule, agent, key or approval. The chosen folder is only read, never changed, and later changes in it do not come across. Someone who may only read sees no chooser or import action.
- **Routes, docs and tests follow.** `/bring-in` joins the app and server route lists; `docs/desktop.md`, `CHANGELOG.md` and a decision note describe the copy-first choice; tests cover scanning, risky names, review, import, read-only refusal and the route.

## Capabilities

### New Capabilities

- `notes-import`: Home's Bring in notes entry, the reviewed folder import, ordinary pages under the source folder, and the read-only refusal.

### Modified Capabilities

None. Home's first-day promise stays as it is; bringing notes in is optional and asks for no setup.

## Impact

- **Where:** `web/app` owns `/bring-in`, the review and import, and the Home and Settings entries; `crates/server` adds `/bring-in` to the app's page list and people-only text route; docs and changelog mention it. No new crate, dependency or import rule.
- **No contract, store or server action change.** Import uses the existing `POST /v1/do/page.save` with Markdown text, under the person's own login. The chosen folder is read through the browser's folder picker and never sent to a server path.
- **Not in this change:** keeping a folder in step (two-way sync) from the app, a native desktop command, background watching, non-Markdown attachments or PDF/Office conversion, Obsidian settings, folders over 500 notes, templates, the one-sheet assistant, accounts or cloud, phone pairing, and the version bump.
