# Create a space in one form — C3

## Why

The owner read the 0.5 onboarding walk and left C3 ([the comment log](../../../docs/plans/onboarding-ux-comments.md)): Create a space should be one form close to the current new-space card — a prompt already filled with a default, folders and files below it, then how the space is made: from a script or process that exists, or with AI (Built-in or Claude). AI makes the task and hands it over; Claude gets the prompt; Built-in needs the DeepSeek key only if none is saved. The current page still hides the prompt behind a **Start with AI** checkbox, creates the task un-handed and names admin in a fixed line.

## What Changes

- **One form in a dialog over Home.** Name, then **What should this space be?** prefilled with the default prompt, then **Files and folders**, then **How to make it?**, then one button **Create space**. The **Start with AI** checkbox, the **Assistant: admin** line and **Create space and task** go. The prompt is never hidden behind a choice; the plain way ignores it.
- **The default prompt.** “Set up this space: a home page, the pages that matter here, and a plan first. Ask me before inventing names, prices or facts.” An empty field means the default.
- **How to make it.** **From a script or process**: only **Plain space — starter pages and files copied in** is available for now, with a quiet note that a script or a playbook is not here yet. **With AI**: **Built-in** (DeepSeek · deepseek-flash, works by itself) or **Claude** (Claude Code / Claude Cowork, works in its window, no key needed from Factkeep).
- **The plain path is as today**: the space is made, Markdown becomes pages and other files become file pages, the chosen folders stay unchanged, and the done screen opens the new space. It makes no task.
- **Built-in.** The space is made first, the files are kept under `space-builds/<id>` as the task's inputs, and a real plan-first task **Set up this space** with the prompt and files is created and handed to `agents/admin` at once (`task.give` with `plan: true`). The app asks admin's `key_ready` in the new space and shows the one DeepSeek key dialog only when none is saved; Save and start keeps it in the Vault and continues the same click, Not now leaves the task waiting. The click is admin's yes (`agent.begin`) and asks the server to start it (`agent.start`). With no desktop app for the new space the app says so plainly, never claims it started, and offers Claude. The new space's task page opens next.
- **Claude.** The app adds a fixed window agent `agents/claude` to the new space (displayed Claude, a short handbook, program Claude Code or Claude Cowork as chosen), approves it with `agent.window`, gives it the task (which waits in To do), and asks for its prompt (`agent.prompt`). On the desktop the app opens the program with the prompt; in a browser a dialog shows the prompt with **Copy prompt**. The prompt holds the space, the task, the person's prompt and files and how to join — no key, no code, no person's name.
- **The separate page goes; the old address leads on.** The form opens at `/home?create-space` from Get started, the everyday Home link, Settings → Space, the space menu's New space and Bring in notes. `/create-space` remains a server page so old links load, and the app maps it to `/home?create-space`.
- **The home greeting says “You”.** Home greets the first person by `ownName` so the first C1 person reads “You” and not their key.

## Capabilities

### Modified Capabilities

- `create-a-space`: the entry addresses; the one form, its default prompt and the plain path; handing the onboarding task over at Create; the new Built-in and Claude ways. Main spec `knowledge/specs/create-a-space/spec.md` is written by archiving `create-a-space-with-an-assistant` first.

### New Capabilities

None. This change updates `create-a-space` in place.

## Impact

- **Web:** `web/app/create-space` (form, window, prompt, build flow, CSS, tests), `web/app/welcome/index.tsx` (entries and the modal over Home, tour card copy), `web/app/app.tsx` (remove the `/create-space` part and route), `web/app/frame/account.tsx` (New space target), `web/app/bring-in/index.tsx`, `web/app/settings/index.tsx` (Create a space row). `web/app/questions.ts` maps the old address.
- **Server:** no new route or contract change; `POST /v1/spaces`, `job.begin`, `task.change`, `task.give`, `agent.begin`, `agent.start`, `agent.window`, `agent.prompt`, `vault.add` and the agent setup/access reads from stage 2 are reused. The prompt builder already quotes the onboarding task's page and inputs.
- **Tests:** web form, build flow and window tests; Home, account menu, bring-in, settings entries; server `create_space.rs` for the plan-first hand-over, the build, the normal task page, the Claude agent and prompt, and no key.
- **Docs and decisions:** `docs/desktop.md`, `docs/tasks.md` where the hand-over is told, `CHANGELOG.md`, and `knowledge/decisions/D-a-space-is-created-first-with-an-onboarding-task.md` (revised for the one form).
- **Out of scope:** a scripts/recipes engine, a playbook picker, a marketplace; new agent With choices (Codex/Another) in the Create form; a cloud runner; changing what the plain copy, tasks, plans, Vault or access rules promise.
