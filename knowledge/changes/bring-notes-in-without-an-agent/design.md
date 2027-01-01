# Design

## Context

Today a folder comes into a space only through `factkeep folder`: a local program scans a folder, hands in a folder rule (`sys/folders/NAME`), a person approves it, and that program keeps the rule's folder and the space in step in both directions. The rule names a keeper login, and `factkeep-sync` runs on the computer that has both the folder and the space. None of that belongs in the first day, and the app cannot ask a web page to read an arbitrary local path without becoming a remote file reader.

Home now has one calm first-day entry (`Get started` with the tour) and an everyday page with pages first. The new flow has to fit those two modes, be reachable later, and ask nothing of an agent or key. Pages are stored as Markdown text and the existing `POST /v1/do/page.save` action can create an ordinary page with a title and Markdown text under the person's own login.

## Goals / Non-Goals

**Goals:** choose a folder in the app's own window; list Markdown notes by name before anything changes; mark risky names and start them unticked; bring in a copy as ordinary pages under a folder named after the source; no agent, key, rule or approval; no change to the chosen folder; a read-only refusal.

**Non-Goals:** two-way sync or watching a folder, a native Tauri command, server-side scanning of arbitrary paths, non-Markdown attachments, PDF/Office conversion, Obsidian configuration, folders over 500 notes, and storing import history.

## Decisions

### The browser's folder picker reads a copy; no shell command and no server path

`/bring-in` uses an `<input type="file" webkitdirectory multiple>` opened by a normal button. The system folder picker chooses a folder, the browser returns the files with relative paths and their bytes, and the page filters and reads them. Nothing reaches the server until the person presses **Bring in N notes**; the folder itself is never handed to a server process and is never written.

**Rejected:** reusing `factkeep folder` and its rule. It requires a keeper login (an agent), a rule approval and two-way sync, which is the gate this change removes. **Rejected:** a desktop Tauri command for a folder path. The app's security promise is that no page may call the shell; exposing a filesystem command to the server-hosted page would weaken that, and it would not work in a browser. **Rejected:** a server endpoint that scans a path. A self-hosted server may be remote, and letting it read arbitrary local paths is a security hole, not a feature. **Reversible if:** people need two-way sync from the app or folders over 500 notes. Then add an app-owned sync process with its own loopback-only control channel and a real approval, as a separate change.

### One reviewed copy, through the existing page save

On selection the page scans only names and sizes: `.md` and `.markdown`, no hidden segment, no `node_modules`, at most 2 MB each, at most 500 notes. It shows the notes by path and count, how many other files stay out, and marks names that look like secrets or other people's data (password, token, customer, patient, salary and similar). Marked notes start unticked; a person may tick one after reading it. Nothing is read for import until the button is pressed.

Import computes a free top-level key from the source folder's name (`Tea notes` → `tea-notes`, or `tea-notes-2` when taken and never a reserved scope such as `handbook`, `agents`, `sys` or `people`). Each chosen file's key keeps its subfolders below that prefix (`tea-notes/shop/evening`), its title comes from the first `#` heading outside frontmatter or else the file name, and its Markdown text is sent to `POST /v1/do/page.save` as `{ key, title, text }`. The person's own login writes it; the server still checks permission, conflicts and keys. A collision retries the leaf with `-2`, `-3` and so on, and never replaces a page. A single failure is reported beside the successful notes instead of hiding them.

**Rejected:** importing only titles or flattening everything to top-level pages. Keeping subfolders and the text is what makes the copy useful, and a prefix named after the folder keeps it findable. **Rejected:** a new server action for import. `page.save` already stores Markdown pages with history, search and the normal page tree; a second path would drift from the editor's rules. **Reversible if:** import needs transaction-like all-or-nothing behaviour or background work; then add a server action with a job and a progress answer.

### Copy only, and say so

The page calls the flow **Bring in a copy** and says that the chosen folder stays where it is and later edits there do not come across. Keeping a folder in step remains the existing `factkeep folder` path for now; the app does not pretend to watch anything. The proposal and changelog say the same. **Rejected:** offering a Keep in step option that silently uses a hidden agent or copies again later. **Reversible if:** the app-owned sync exists; then the same review screen can offer both choices.

### Two Home modes and a later home in Settings

A new space shows two **Get started** cards: **Take the 3-minute tour** and **Bring in notes**. An everyday Home lists the pages first and has one quiet line with **Bring in notes from a folder** and **Take the 3-minute tour**. Settings → Space also has **Bring in notes**, so the feature is findable when Home is busy. `/bring-in` is a lazy part, so it stays out of Home's first load; Home gains only the second card's markup and the quiet link. The entry is hidden for someone who may only read, and the server's page-save permission refuses them too.

**Rejected:** showing a folder chooser on Home. A file picker in the first screen is a wall; Home offers a link and the chooser stands on its own page. **Rejected:** a modal import. The review list can be long, needs a page of its own after a failed import, and is easier to link to and to screen-read as a page.

### Files and limits

The page keeps the selected `File` objects in memory in a `Map` keyed by relative path and reads them only when the button is pressed. The 500-note limit keeps the review list usable; a larger folder is refused with a plain message and the count, not silently truncated. The 2 MB note limit and skipped folders are shown as files left out. **Rejected:** importing every file in a folder (pictures, PDFs, hidden config); that is a different change with storage and preview rules.

## Risks / Trade-offs

- **The folder picker may behave differently in the desktop WebView.** → Walk `/bring-in` on the built Mac app with a real folder. If the directory attribute is ignored, the input falls back to selecting files; the flow still imports them under an “Imported notes” folder. A browser that cannot open a folder fails with a plain message, not a silent no-op.
- **Markdown can carry frontmatter or links the editor interprets.** → Keep the text byte-for-byte and show a real imported note in the built app, including a note with frontmatter, a heading, a list and a link.
- **A large folder could be slow.** → Read only on import, cap at 500 notes and 2 MB per note, and show progress while saving.
- **A key or prefix may race with another writer.** → Choose a free prefix, retry leaf names on `exists`, never overwrite, and report what failed.
- **The first load is near its budget.** → The page is a lazy part; Home gains only markup. `cargo xtask app` must stay under 200,000 bytes.
- **Risky names are a guess.** → Mark and leave unticked, never block and never claim to know what is private; the person may tick after reading, and the page says so in plain words.

## Migration Plan

No data migration and no server action. Add `/bring-in` to the app and server route lists, write the lazy page and entries, and test. Rollback removes the page and links; imported pages are ordinary pages and can be moved to trash like any other. The copy-first choice is recorded in a decision note.
