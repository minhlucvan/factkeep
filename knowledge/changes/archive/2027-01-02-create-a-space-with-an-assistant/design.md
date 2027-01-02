# Design

## Context

The owner rejected the custom build page: the flow was right — name, files, instruction, an assistant's plan, a yes, the space — but the UX was not. The plan and its approval must happen where every other plan does: in a task. The wanted UX is: create the space first; make a real task in it; the person taps **Hand over**; the assistant brings its plan in the normal task flow; the person approves; the assistant builds the space. It is 90% the ordinary task flow, and the 10% is that the task is an onboarding task, already written and given the files.

## Goals / Non-Goals

**Goals:** one generic Create a space; all file kinds; create directly or start with AI through a real task; the space exists first; the task is handed over, planned and approved in the normal flow; the assistant builds the space; no key shown; manager only.

**Non-Goals:** a custom build page or plan format; the app executing a plan; choosing another assistant for a brand-new space; a hosted model; sync; changing the task or plan machinery.

## Decisions

### One page, two ways to create
`/create-space` is a lazy part of the app. It holds a name, folders and files of every kind, and **Start with AI**, off by default.

### The plain path copies deterministically
**Create space** makes the space and copies the files: Markdown becomes pages, other files become file pages; folder sources become folders with subfolders, loose files stand at the top, collisions get a number, hidden names and `node_modules` stay out and are counted. The one-time key is ignored and never shown.

### Start with AI creates the space first
With **Start with AI** on, the form names the assistant of the new space — **admin**, the built-in one — and asks what the space should be for. **Create space and task** calls `POST /v1/spaces` first. Through a `Wire` for the new space it then keeps the files (`PUT /v1/files/{sha}`) in one folder artifact at `space-builds/<id>/sources`, inside the new space, and makes the onboarding task with `POST /v1/do/job.begin`: `{ title: "Set up this space", text, writing: true, plan: true, inputs: [sourcesKey] }`. `task.change` names `agents/admin` as the one it is for. The app opens `/s/<new address>/pages/<task page>` — the ordinary task page in the new space. Nothing is handed over and no plan is read or executed by the app.

**Why the space first:** the task, its inputs and the assistant must live together. A task in the old space could not be done by the new space's admin, and the old app-side build page existed only because the space was made last. Creating the space first removes that page and lets the normal task, plan and step machinery do the work. The sources folder stays inside the space it belongs to.

### The task page is the normal task page
`job.begin` with `writing: true` makes a page of its own, not handed over, so the person reads and may edit the words before handing it over. The page text is both what the person sees and the task's goal: what I want, the files I brought (the inputs), and how the assistant works — plan first, then build. `task.change` gives it to admin, the new space's built-in assistant.

### Hand over asks for the plan first
`task.plan.first` is set when the task is made. `give_task` keeps a task plan first if it was already planned (`is_planned`), so the ordinary **Hand over** button hands the onboarding task over plan first without any change to the task machinery. The menu's **Hand over, plan first** does the same. Admin writes a plan; the task page links to its plan page; the person reads it, may say what should be different and, when it is right, presses **Approve and start** there. The app shows no plan review of its own and no Ask for changes form: those are the plan page's.

The onboarding page tells the assistant to name where each step writes. Without that, the normal plan parser scopes the step under the task page (it says so in a note), and the person can say what should be different in a plan comment; the trial walk did exactly that and got version 2 with all five places.

### After the yes, the assistant builds the space
The plan's steps become ordinary tasks in the new space. The assistant does them there: it writes the pages and files the plan names, the home page, an overview and a page called “What this space is for”, and leaves out what the plan left out. The app does not parse or apply the plan. The task wording tells the assistant to keep Markdown words exactly and bring other files in as file pages.

### The assistant is admin
A brand-new space has only its built-in **admin**; other agents of the old space are not in it, and a task for them would wait forever. The form therefore names admin instead of offering agents that cannot do the work. Choosing or copying another assistant into a new space is left for a later pass; admin itself may work in a window or by itself (DeepAgent) as any admin does.

### The hidden build area
The files stay in a folder artifact under `space-builds/<id>` in the new space. `listing::is_listed` hides that top-level area and `editor::is_page` still lets pages be saved there by key, so the task inputs are readable, the list stays calm and nothing can be saved over them by the normal page route. The folder is an input while the task lives and stays hidden afterwards; it is no page that anyone lists.

### What the app no longer does
The old build page, `?build=` waiting and plan review, the machine-readable plan block, the brief, app-side plan validation and `createSpaceFromPlan`, and the custom Ask for changes task are removed. `web/app/create-space` keeps the scan, key helpers, plain copy, onboarding text and `prepareOnboarding`.

## Risks / Trade-offs

- **No model was connected in the trial.** The task, inputs, hand-over, plan page, approval and steps are real and were walked with `agents/admin` driven through the CLI; a model following the onboarding task wording still has to be run. If the built-in assistant's own prompt conflicts, a skill can teach it this task.
- **Admin has to be running for the plan to come.** The task waits in the new space; its page and the admin page there say how to set it up. Creating without AI always works.
- **The person can edit the task page before handing it over.** That is the normal task promise; the plan first remains.
- **An abandoned task leaves the space and the hidden files.** The space is real and can be deleted; the hidden area is never listed.
- **The first load is near its limit.** The page stays a lazy part and the old build UI left it; the build checks the budget.

## Migration Plan

No data migration and no contract change. The old custom build page and its code are removed; spaces and pages already made, including those made by the previous build page, are ordinary. Roll back by restoring the old files and route; the task and plan flow are untouched.
