# Design

## One form, one dialog over Home

`/home?create-space` is the one address of the form. `Home` reads the query and lazy-loads `web/app/create-space/index.tsx` (the feature's front file, so no other feature is reached into) as a `design/Dialog` named **Create a space**. Closing it goes to `/home` (replace, so Back does not reopen it). The old `/create-space` stays in the server page list and `questions.ts::newAddress` maps it to `/home?create-space`, so old links open the same dialog on the first load.

Every entry leads to `/home?create-space`: Home's Get started card and the quiet everyday link, Settings → Space's Create a space row, the space menu's New space, and Bring in notes' Create a space line. `web/app/app.tsx` drops the `/create-space` part and route; the form is no longer a page of its own. The first-load budget is kept because the form still loads in its own part and Home loads it only when the query asks.

**Order:** Name of the new space → What should this space be? (prompt, prefilled) → Files and folders (Add a folder… / Add files…, the list and what stays out) → How to make it? → one main button **Create space**. There is no Start with AI checkbox, no Assistant line and no Create space and task button. A reader sees why they cannot make a space; a writer is offered Bring in notes — the same as before. The prompt is never hidden; the plain way ignores it.

**Default prompt (D5):** “Set up this space: a home page, the pages that matter here, and a plan first. Ask me before inventing names, prices or facts.” `DEFAULT_PROMPT` lives in `space.ts`; `promptOf(instruction)` returns the trimmed words or the default, so an empty field means the default. A person may Reset to default when the field differs. `onboardingText` uses `promptOf` for “What I want”; the old empty fallback (“Arrange these files…”) is removed.

**How to make it?** `From a script or process` or `With AI`:
- `From a script or process` shows the one available way, **Plain space — starter pages and files copied in**, and a quiet note that a script or a playbook is not here yet (D6). No fake disabled ways.
- `With AI` shows **Built-in** (DeepSeek · deepseek-flash, works by itself; asks for a DeepSeek key once if none is saved) and **Claude** (Claude Code / Claude Cowork, works in its window, no key needed from Factkeep). Choosing Claude shows the program choice **Claude Code** / **Claude Cowork** (D7).

## The plain way

Unchanged: `createSpaceAndCopy` makes the space and copies Markdown as pages and other files as file pages, leaving the chosen folders alone. The done screen says what came in and opens the new space; no task and no key. The form is not a separate page any more, so the done screen and “Create another” stand inside the dialog.

## With AI: the task is real, plan first and handed at Create

`prepareOnboarding` makes the space first (`POST /v1/spaces`), keeps the picked files in the new space as one folder artifact under `space-builds/<id>/sources`, and makes the task with `job.begin` (`title: "Set up this space"`, `writing: true`, `plan: true`, `inputs: [space-builds/<id>/sources]`, text from `onboardingText`). It returns the task, its version and its page version. `handOver` then sends `task.change` for the chosen AI and `task.give { task, saw: <task page version>, plan: true }`. Nothing of the app approves a plan or builds pages.

The AIs get the task differently:

- **Built-in:** the task is for `agents/admin`. The app reads `GET /v1/agent/access?agent=agents/admin` and `GET /v1/agent/setup?agent=agents/admin` through a `Wire` for the new space. `key_ready === false` → show the stage-2 `KeyDialog` (it writes `vault.add { kind: "model", recipe: "deepseek", value }`, the Vault is server-level, so the new space sees the key). Save and start runs the same continue; Not now leaves the space and task standing and goes to the task page. `setup.desktop === false` → do not call `agent.start`; the task stays handed to admin, which is not approved; the dialog says the plain sentence (“A built-in agent works by itself in the Factkeep app on a Mac…”) and offers Claude instead. With a desktop present, `agent.begin { agent: "agents/admin", saw: setup.version }` (the click is the yes) and `agent.start { agent: "agents/admin" }`, then the new space's task page opens. If `agent.start` refuses with `no_desktop`, the same no-desktop notice is shown, never a claim that it started.
- **Claude:** the app adds the fixed window agent `agents/claude` to the new space before the task is for it: its folder has a short handbook (`# Claude`, what it does, the rules it follows, no key) and `agent.toml` with `place = "writes"` and `window = true`, the artifact title is “Claude” (so the page shows Claude), and `collection.change` writes `program` as `claude-code` or `cowork`. Then `task.change` for `agents/claude`, `task.give { plan: true }`, `agent.window { agent, saw: setup.version }` (the click is the yes) and `agent.prompt { agent }`. The response (`prompt`, `program`, `desktop`, `opened`) is shown with the stage-2 `PromptBody` (Copy prompt, Try again, Close) inside the dialog; on the desktop the program opens with the prompt. Closing leads to the task page; the task waits in To do until Claude claims it. No key is asked from the person and no Factkeep key, provider key, code or person's name is in the prompt or task.

The files stay in the hidden build area. The prompt builder in `crates/server/src/start.rs` already quotes the onboarding task's page (the person's prompt and the list of files) and its inputs, so C3 needs no server change; a server test in `crates/cli/tests/server/create_space.rs` guards the Claude prompt's content and the absence of secrets.

## Keys, secrets and honesty

- The DeepSeek key is only ever sent to `/v1/do/vault.add` by the reused `KeyDialog`; `build.ts` never sees it, no payload of ours carries it, and no page response, prompt, task or log holds it. The agent never sees it (the router adds it).
- The click is the person's yes; nothing starts before `agent.begin` / `agent.window`.
- Away from the desktop the Built-in path never says it started: it says one plain sentence and offers Claude. The Claude path never says the program opened unless `opened` is true.
- The plain path makes no task and no key appears anywhere a person reads.

## What stays

The plain copy rules, the hidden `space-builds` area, the ordinary task/plan/work flow and the plan-first hand-over, `Hand over` on the task page, the stage-2 key and prompt dialogs (reused through `web/app/agents/index.tsx`), the manager-only rule, and the stage-2 server contract.

## Rejected

- **A separate page or a second form for AI.** The owner asked for one card; the prompt and files are the same for both ways.
- **A Done script or playbook list.** Only the plain way exists in 0.5; disabled fake ways would promise what the app cannot do.
- **Creating the space after the key dialog.** Built-in needs the new space's `key_ready`; checking in the new space means the space and task exist first. Not now therefore leaves them waiting, never a half-made agent.
- **Handing the onboarding task over on the task page.** With AI the task is handed at Create; the person can still read and edit it first? No: handed at once. Editing after hand-over is the ordinary task change, and the plan stays the plan-first order.
- **A new server route or prompt builder for C3.** The contract already has the actions and the prompt includes the task page text and inputs.
- **Letting the app approve a plan or build.** It never did and still does not.

## Open risks

- The new space's desktop presence is in memory and per workspace; a just-made space may not yet be watched by the desktop app. Then Built-in shows the plain sentence and offers Claude, and the same Start is available on admin's page once the desktop sees the space.
- A desktop that is present but cannot open Claude Code leaves the prompt dialog; the failure is read from the setup’s `start` only if the page polls it. C3 shows the prompt and its Copy prompt in every case; a failed open keeps the prompt usable.
- The first-load budget is close; the form and dialogs stay in the lazy create-space part and the agents part.
- The order of tests in `build.test.ts` names the task and page versions distinctly so `task.change` uses the task version and `task.give` the task page version.
