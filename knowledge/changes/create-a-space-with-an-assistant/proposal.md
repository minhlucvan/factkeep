# Create a space, with or without an assistant

## Why

“Make a clean space” was the wrong idea: a space can be for anything, and “clean” is only one use. The owner wants one generic **Create a space**: people type a name, add any files or folders, and either create the space themselves or choose **Start with AI**. With AI the person chooses an assistant and begins; the assistant investigates the files and writes a plan; the person approves the plan; the space is created from it. AI is not the default. No model, account or key is needed to create a space.

The agent stack already exists: `admin` is in every space, DeepAgent runs through the runner, window agents such as Claude Code and Codex connect with a code, and tasks carry inputs and results. This change uses that stack. It adds no runtime, no hosted model and no key screen.

## What Changes

- **One Create a space page replaces Make a clean space and the key-ending New space dialog.** `/create-space` takes a name, folders and individual files of every kind, and an optional **Start with AI**. Home's Get started, Settings → Space, the Bring in notes page and the space menu lead to it. Only someone who may manage the space can make one.
- **Without AI, Create space makes the space and brings the files in.** Markdown notes become pages; every other kind of file becomes a file page. A folder keeps its name and subfolders, loose files stand at the top, names that collide get a number, and the chosen folders are not changed. No key is shown.
- **Start with AI makes a task with the files as inputs.** The person chooses an assistant from the space's agents (admin by default, or another agent that is there), says what the space is for, and presses **Start with AI**. Factkeep keeps the files in a hidden build area (`space-builds/<id>`) in the current space and assigns a task to the chosen assistant, with the files as its inputs and a goal to write a plan. Nothing new exists yet.
- **The assistant's plan is reviewed before anything is created.** The assistant writes a plan page with its plan in its own words and a short machine-readable list: which files become which pages, where they go, any new pages it writes, and which files stay out and why. The build page waits, then shows the plan with its pages, sources and exclusions. The person presses **Create the space** or **Ask for changes**; a plan the app cannot read says why.
- **The approved plan becomes the new space.** On approval Factkeep makes the space without showing a key, writes the pages and files the plan names, writes a home page and a page that says what the space is for, opens the new space, moves the plan and brief to the trash, and leaves the hidden folder of files hidden. A file that is left out is not brought in.
- **Every kind of file is accepted.** No extension filter and no Markdown-only limit: Markdown becomes pages, other files become file pages, and the server's size limit is said in words. Hidden names and `node_modules` are skipped and counted.
- **Routes, docs and tests follow.** `/create-space` replaces `/clean-space` in the app and server route lists; `space-builds/` is hidden from lists while pages can still be saved there; `docs/desktop.md`, `CHANGELOG.md`, the decision note and tests describe the flow.

## Capabilities

### New Capabilities

- `create-a-space`: the Create a space page and its entries, creating a space without AI from folders and files of every kind, starting with an assistant, reviewing its plan, approving it into a new space, and who may do it.

### Modified Capabilities

None. Bring in notes into the current space keeps its promise; its page only links to Create a space instead.

## Impact

- **Where:** `web/app/create-space` holds the page, the file scan, the copy, the task and the plan execution; `web/app/app.tsx` adds its lazy part; Home, Settings, the space menu and Bring in notes link to it; `crates/server` swaps `/clean-space` for `/create-space` in the app route lists and hides `space-builds/` from lists while letting pages be saved there. The old clean-space page and change are removed.
- **No new contract, store action or server action.** It uses `POST /v1/spaces`, `POST /v1/do/page.save`, `PUT /v1/files/{sha}`, `POST /v1/team/push`, `POST /v1/do/task.assign` and `POST /v1/do/page.trash` with the browser's sessions and the person's rights.
- **Not in this change:** a hosted assistant, account or key screen; AI that changes source files; two-way sync; moving or deleting the source folders; assistants writing pages outside the approved plan; and running a model in the test suite. The trial walk uses a task and a plan written through the same API when no assistant is connected, and says so.
