# Design

## Context

The owner rejected **Make a clean space** and its immediate copy: a space can be for anything, and people arrive with folders and files of every kind. The wanted flow is: name, what the assistant should do, attachments, then a task with a plan that the person approves before the space exists. The assistant is optional: the default is to create the space directly.

The agent stack is already here. `admin` is seeded in every space; DeepAgent runs admin through the runner; Claude Code or Codex can work in a window for a code; tasks carry inputs and results; plan-first tasks are how existing agents hold work back for a yes. This change uses that stack and adds no model, account or key screen.

## Goals / Non-Goals

**Goals:** one generic Create a space; all file kinds; create directly or choose an assistant and begin; a real task with inputs; a reviewed plan; the new space made only after approval; no key shown; manager only.

**Non-Goals:** a hosted or bundled model; an account wall; AI that edits source files or pages outside the approved plan; sync; moving or deleting sources; changing the task or plan-first machinery.

## Decisions

### One page, two ways to create
`/create-space` is a lazy part of the app (`web/app/create-space/`). It holds a name, sources (folders and loose files) and a **Start with AI** switch that starts off. Off: **Create space** makes the space and copies the files. On: the page asks for an assistant (the space's agents, admin first) and what the assistant should do, and the button becomes **Start with AI**. The old key-ending `NewSpace` dialog is removed from the space menu and Settings; they open `/create-space` instead. No account, key or setup stands in the way of the plain path.

### Every kind of file
Files are accepted whatever their ending. `.md` and `.markdown` become pages; everything else becomes a file page through the existing `PUT /v1/files/{sha}` plus a file artifact. Hidden names and `node_modules` are skipped, counted as left out. The server's file-size limit is reported in words; the browser does not silently drop a kind of file.

### The plain path copies deterministically
Folder sources become folders named after them (`freeTop`), with subfolders kept; loose files stand at the top; collisions get `-2`, `-3`. Markdown titles come from the first heading or the file name. File pages keep their original name as title. Sources are only read through the browser, never changed.

### Start with AI: hidden build area and a real task
A build id (random letters) names `space-builds/<id>/` in the current space. The page uploads the bytes, keeps every path in one **folder artifact** at `.../sources`, writes a **brief** page at `.../brief` with the name, instruction and a JSON list of files (path, size, SHA-256, whether Markdown, media type), and makes a task for the chosen assistant through `POST /v1/do/task.assign`:

- title: `Plan the new space “Name”`; `for`: the chosen agent; `scope`: `space-builds/<id>`;
- inputs: the sources folder artifact;
- goal: the person's instruction, the exact input paths, the plan page key, and the two parts of the plan.

The goal asks the assistant to write one Markdown page at `space-builds/<id>/plan` and then end the task: nothing else is written and no space is made. The agent may read every input through its task folder or the space. Any agent that takes tasks works: admin, DeepAgent, a window agent, or another agent of the space.

`space-builds/` is hidden from page lists and search by `listing::is_listed`, while `editor::is_page` lets pages be saved there by key. So `/v1/do/page.save` and the agent's writes work, and *My space* stays calm. On approval or failure the build pages are moved to the trash by key.

### The plan has words for the person and a list for the app
The plan page ends with `## For the program` and one fenced JSON block:

```json
{"title": "Tea shop", "purpose": "…", "pages": [{"from": "Suppliers/Suppliers.md", "key": "suppliers/suppliers", "title": "Suppliers"}, {"key": "overview", "title": "Overview", "text": "…"}], "left_out": [{"from": "…", "why": "…"}]}
```

A page has either `from` (one exact input path) or `text` (a new page the assistant writes). Keys are lowercase words with hyphens and `/`; no duplicate keys; `home`, `handbook/`, `agents/`, `people/`, `sys/` and `space-builds/` are reserved for the app and the space. Every `from` must be an input and appear once, in `pages` or `left_out`. The app validates all of it and explains every problem in words; an unusable plan offers no Create action. The human part before `## For the program` is what the person reads, together with a structured list of pages and left-out files.

**Rejected:** a fixed page/folder template with no AI choice. **Rejected:** letting the assistant apply its own plan through its tools: agents cannot receive a new space's key without showing it, and a new space's agent is set up separately. The assistant does the investigation and the design; the person's own browser makes the space with the person's rights, after the person's yes.

### The approved plan is executed by the app
On **Create the space**, for the first valid plan the person saw: `POST /v1/spaces` with the name, then through a `Wire` for `/s/<new address>`: write `home` (a short page built from the plan's purpose and what the folders hold), write `about` (the person's instruction and the assistant's purpose; an ordinary page, so a new space has nothing waiting for a yes), write each new text page, copy each Markdown source as a page word for word, and push each other source as a file page using the same stored SHA-256. Left-out files are not written. Failures are listed and do not undo the new space. The page then links to `/s/<address>/home` and moves the plan page and the brief to the trash. The folder artifact of files is no text and no listed page, so it cannot go through the trash; it stays hidden in the current space and is listed nowhere.

### Review and change
The build page polls the brief, plan and task answers (every few seconds, and on demand). No plan yet: it says the assistant is planning and who it is. The plan is there: it shows what the space will hold, what stays out, the assistant's words and **Create the space** / **Ask for changes**. If a task for this build is done and there is no plan, it says the assistant finished without a plan. **Ask for changes** makes a follow-up task for the same assistant with the previous plan and the files as inputs and the words in the goal; the page waits for a newer version of the plan page.

### Where it is offered
Home's Get started third card is **Create a space** (teal, home sign) for a manager, with the quiet line gaining a link to it; Settings → Space has **Create a space** and New space leads there; the Bring in notes page links there; the space menu's New space opens it. Read-only and writing members see why they cannot make one; a writer is offered Bring in notes.

## Risks / Trade-offs

- **A running assistant may write the plan in another shape.** The goal states the plan page key and the JSON block plainly; the review says what is missing and Ask for changes repeats the rules. The built-in admin handbook and DeepAgent's own space flow are not changed here; a later pass can teach the assistant this task shape directly.
- **The task waits if the chosen assistant is not connected.** The form names the assistant and the task stays in its list; creating without AI always works. The page does not ask for a key.
- **The plan is a page in the current space.** It lives under hidden `space-builds/`. After approval the plan and brief are moved to the trash; the hidden folder of files stays hidden and is listed nowhere. A failed or abandoned build can remain hidden until cleaned.
- **Files can be large or many.** The browser keeps them in memory and uploads them one at a time; the server's largest-file limit is reported; a failed file is listed, not silently skipped.
- **The first load is near its limit.** The new page is a lazy part, the old clean-space code leaves Bring in notes, and the build checks the first-load budget.

## Migration Plan

No data migration. Remove the old `/clean-space` route, page and change; the pages and spaces already made are ordinary and stay. Roll back by restoring the old route and page; no store or contract changed.

