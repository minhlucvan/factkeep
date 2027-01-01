# Spec Delta

## MODIFIED Requirements

### Requirement: Create a space is offered where a new one is made
Home SHALL offer **Create a space** in **Get started** for someone who may manage the space, and an everyday Home SHALL keep a quiet link “Create a space” within reach. **Settings → Space**, the space menu’s **New space** and Bring in notes SHALL lead to the same form. Every entry SHALL open it as one dialog over Home at `/home?create-space`; the old `/create-space` address SHALL lead there. The old key-ending New space dialog MUST NOT be shown.

#### Scenario: A new space offers Create a space without AI as the default
- **GIVEN** a new personal space whose person may manage it
- **WHEN** Home is opened
- **THEN** Get started links “Create a space” to `/home?create-space`, and no key, account or assistant setup stands there

#### Scenario: An everyday Home keeps Create a space within reach
- **GIVEN** an everyday space whose person may manage it
- **WHEN** Home is opened
- **THEN** a quiet link “Create a space” leads to `/home?create-space` beside Bring in notes and the tour

#### Scenario: The space menu opens Create a space instead of a key dialog
- **GIVEN** someone who may manage the space opens the space menu
- **WHEN** they choose New space
- **THEN** the app leads to `/home?create-space` and no “Your key” dialog appears

#### Scenario: Creating a space without AI is the default on the page
- **GIVEN** the form at `/home?create-space` is opened
- **WHEN** it is read before anything is chosen
- **THEN** From a script or process is chosen, no Start with AI or assistant stands there, and the main button says Create space

#### Scenario: The form is one dialog over Home from every entry
- **GIVEN** someone who may manage the space
- **WHEN** they open Create a space from Get started, Settings → Space, the space menu or Bring in notes, or open the old `/create-space` address
- **THEN** the same dialog named “Create a space” opens over Home at `/home?create-space`, and closing it leads back to Home

### Requirement: A space can be created on your own from files of every kind
At the form at `/home?create-space`, someone who may manage SHALL name a space and add any folders and files. Markdown SHALL become pages with their words kept; other files SHALL become file pages. Folders SHALL keep their names and subfolders, loose files SHALL stand at the top, and colliding names SHALL get a number; hidden names and `node_modules` SHALL be left out. On the plain way, **Create space** SHALL ignore the prompt, make no key and no task, and leave the chosen folders unchanged.

#### Scenario: Files of several kinds are copied into a new space
- **GIVEN** a folder “Tea notes” with `Shop/Evening.md` and a picture `photo.png`, and a loose `Pricing.md`
- **WHEN** Create space is pressed with **From a script or process**
- **THEN** a new space is made with pages under `tea-notes/…` and `pricing` at the top, the picture is a file page, no key is shown, no task is made, and the folders that were chosen still hold the same files

#### Scenario: Every kind of file is accepted
- **GIVEN** Markdown notes, a picture, a spreadsheet and other files
- **WHEN** they are added to the form
- **THEN** all of them are listed and accepted, with no ending filter, and hidden names and `node_modules` are counted as left out

#### Scenario: Only someone who may manage creates a space
- **GIVEN** a person who may only read, and a person who may write but not manage
- **WHEN** the form at `/home?create-space` is opened
- **THEN** each sees why they cannot make a new space and no chooser or Create action, and the writer is offered Bring in notes

### Requirement: The onboarding task is handed over and planned like any task
The onboarding task SHALL be an ordinary task page of the new space. Because it starts plan first, handing it over SHALL ask its AI for a plan. With AI it SHALL be created with the person’s prompt and files and handed over plan first at once (`task.give` with `plan: true`). The plan SHALL be read, changed and approved on the normal plan pages; the app MUST NOT approve it or build by itself. After approval the steps SHALL be ordinary tasks and the AI SHALL build the space.

#### Scenario: Hand over asks the assistant for a plan first
- **GIVEN** the onboarding task on its page in the new space
- **WHEN** the person presses Hand over (or Create space has handed it over with plan first)
- **THEN** the task goes to its AI plan first, and the normal plan review asks the person to approve it

#### Scenario: The assistant builds the new space after the plan is approved
- **GIVEN** an approved plan for the new space
- **WHEN** the assistant does its steps
- **THEN** the pages and files the plan names, the home page and the page about what the space is for stand in the new space, the files it left out are not there, and the source folders are unchanged

#### Scenario: The task page is the normal task page in the new space
- **GIVEN** the new space was made with a task
- **WHEN** its task page is open
- **THEN** the ordinary task page shows the task, its Hand over, and later its plan, with no separate build page

## ADDED Requirements

### Requirement: The form asks for a name, a prompt, files and how
At `/home?create-space`, the one form SHALL ask, in order: the name of the new space; one prompt field prefilled with the default prompt “Set up this space: a home page, the pages that matter here, and a plan first. Ask me before inventing names, prices or facts.” and editable, where an empty field means the default; folders and files of any kind; and **How to make it?**, with **From a script or process** or **With AI**, and one main button **Create space**.

#### Scenario: The form starts as a plain space with the default prompt
- **GIVEN** the form at `/home?create-space`
- **WHEN** it is read before anything is chosen
- **THEN** the name is empty, the prompt field holds the default prompt, **From a script or process** is chosen with Plain space as its one way, and the main button says Create space

#### Scenario: An empty prompt means the default prompt
- **GIVEN** the prompt field is cleared
- **WHEN** the task’s words are made for the space
- **THEN** its “What I want” is the default prompt

### Requirement: How to make it: a plain way, or AI with Built-in or Claude
Under **From a script or process**, only **Plain space — starter pages and files copied in** SHALL be available for now, with a quiet note that a script or a playbook is not here yet. With **With AI** the person SHALL choose **Built-in** (DeepSeek · deepseek-flash, works by itself) or **Claude** (Claude Code or Claude Cowork, works in its window, no key needed from Factkeep). There MUST be no Start with AI checkbox, no “Assistant: admin” line and no “Create space and task” button.

#### Scenario: With AI, one chooses Built-in or Claude
- **GIVEN** With AI is chosen
- **WHEN** the form is read
- **THEN** Built-in and Claude are offered with what each runs on, that Built-in works by itself while Claude works in its window without a key from Factkeep, the prompt still stands with the person’s words, and the main button still says Create space

#### Scenario: Only the plain way exists for now
- **GIVEN** From a script or process is chosen
- **WHEN** the form is read
- **THEN** Plain space — starter pages and files copied in is the one available way, and a quiet note says that a script or a playbook is not here yet

### Requirement: The AI task is made first, plan first and handed over
With **With AI** chosen, **Create space** SHALL make the new space first, without a key, keep the files under `space-builds/<id>` as the task’s inputs, and make a plan-first task page **Set up this space** with the person’s prompt (or the default) and the files. The task SHALL be for the chosen AI and handed over plan first at once (`task.give` with `plan: true`). The build area SHALL be hidden from lists while pages can be saved there.

#### Scenario: Built-in creates the space first and hands the task at once
- **GIVEN** a name “Tea shop”, a prompt, files, and Built-in chosen
- **WHEN** Create space is pressed
- **THEN** the space is made first, the files are kept in it under `space-builds/<id>/sources`, a plan-first task page “Set up this space” with the prompt and files as inputs is made for admin and handed at once with plan first, admin is approved by the click and asked to start, and the new space’s task page opens

#### Scenario: The hidden build area is hidden from lists
- **GIVEN** pages under `space-builds/<id>`
- **WHEN** the pages of the space are listed
- **THEN** none of them is listed, while a page at `space-builds/<id>/sources` can still be saved and read by its key

### Requirement: A built-in start asks for the DeepSeek key only when none is saved
For **Built-in** the task SHALL be for `agents/admin`. The app SHALL ask the new space’s admin `key_ready`; when no DeepSeek key is saved it SHALL show the one small DeepSeek key dialog (password field, a link to where to get a key, Save and start / Not now). The key SHALL be kept sealed in the Vault and never shown, returned, or put in a prompt, task or log. Save and start SHALL continue the same click; Not now MUST NOT start the agent or save a key.

#### Scenario: A built-in start asks for the DeepSeek key only when none is saved
- **GIVEN** a new space with no DeepSeek key saved
- **WHEN** Create space is pressed with Built-in
- **THEN** the one key dialog asks for a DeepSeek key once, Save and start keeps it in the Vault and continues the same click, a saved key is skipped, and the key is never shown, returned or put in a prompt, task or log

### Requirement: The click starts a built-in agent, and a Mac without the app says so
The click SHALL be admin’s yes (`agent.begin` with the version read), and the app SHALL then ask for the start (`agent.start`). When no desktop app is present for the new space, the app MUST NOT say the agent started: it SHALL say so in one plain sentence and offer Claude. The new space’s task page SHALL open next.

#### Scenario: A built-in that cannot start here says so and offers Claude
- **GIVEN** no desktop app is present for the new space
- **WHEN** Create space is pressed with Built-in
- **THEN** the task is made and handed, the app never says the agent started, says so in one plain sentence, and offers Claude instead

### Requirement: Claude gets the fixed window agent, the task and the prompt
For **Claude**, the app SHALL add a fixed window agent `agents/claude` (displayed Claude, a short handbook, program Claude Code or Claude Cowork as chosen), approve it by the same click (`agent.window`), and give it the task, which SHALL wait in To do until Claude claims it. The app SHALL ask for the prompt (`agent.prompt`): the desktop opens the program with it; a browser shows it with **Copy prompt**.

#### Scenario: Claude gets the prompt and its task waits in To do
- **GIVEN** Claude and Claude Code chosen
- **WHEN** Create space is pressed
- **THEN** a fixed window agent `agents/claude` is added and approved, the task is for it and handed plan first, the prompt is shown with Copy prompt or opened on the desktop, and the task waits in To do until Claude claims it

### Requirement: Claude’s prompt joins the space and holds no secret
The prompt SHALL name the space and its address, the task “Set up this space”, the person’s prompt and files, and how to join (`factkeep login <address> --as agents/claude`). It MUST hold no Factkeep key, provider key, code or person’s name.

#### Scenario: Claude’s prompt names the space, task, prompt, files and how to join
- **GIVEN** the onboarding task for Claude was made
- **WHEN** the prompt is asked for
- **THEN** it names the space and its address, the task “Set up this space”, the person’s prompt and files, and how to join with `factkeep login <address> --as agents/claude`, and holds no key, code or person’s name

### Requirement: No key is shown to a person and none is in the prompt or task
A DeepSeek key saved in the Vault SHALL never be shown to a person, returned in a page or payload, put in a prompt or task, or written to a log. No Factkeep key or code SHALL stand in the prompt or the task. The plain path SHALL make no key appear anywhere a person reads.

#### Scenario: No key is shown to a person and none is in the prompt or task
- **GIVEN** a DeepSeek key is saved in the Vault
- **WHEN** a space is made with Built-in or Claude
- **THEN** no page, payload, prompt, task or log holds the provider key or a Factkeep secret

## REMOVED Requirements

### Requirement: Start with AI creates the space first with an onboarding task
**Reason**: Start with AI and the separate `/create-space` page are replaced by the one form; the space is still made first, the task is still plan first and real, and the AI is now chosen (Built-in or Claude) and the task handed at once.
**Migration**: Existing `Set up this space` tasks remain ordinary tasks and build as before. Spaces and folders made with the old form are unchanged. The hidden build area stays hidden and the plain path still copies files unchanged.
