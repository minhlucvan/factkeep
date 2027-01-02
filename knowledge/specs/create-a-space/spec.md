# create-a-space Specification

## Purpose

Create a space from folders and files of any kind, on your own or by handing its onboarding task to the assistant.

## Requirements

### Requirement: Create a space is offered where a new one is made
Home SHALL offer **Create a space** in **Get started** for someone who may manage the space, linking to `/create-space`; **Settings → Space**, the Bring in notes page and the space menu SHALL also lead there. The old key-ending New space dialog MUST NOT be shown. AI SHALL NOT be the default: **Start with AI** starts off. No account, sign-in, key or assistant setup stands in the way of creating a space without AI.

#### Scenario: A new space offers Create a space without AI as the default
- **GIVEN** a new personal space whose person may manage it
- **WHEN** Home is opened
- **THEN** Get started links “Create a space” to `/create-space`, and no key, account or assistant setup stands there

#### Scenario: An everyday Home keeps Create a space within reach
- **GIVEN** an everyday space whose person may manage it
- **WHEN** Home is opened
- **THEN** a quiet link “Create a space” leads to `/create-space` beside Bring in notes and the tour

#### Scenario: Creating a space without AI is the default on the page
- **GIVEN** `/create-space` is opened
- **WHEN** the page is read before anything is chosen
- **THEN** Start with AI is off, no assistant or instruction is asked for, and the main button says Create space

#### Scenario: The space menu opens Create a space instead of a key dialog
- **GIVEN** someone who may manage the space opens the space menu
- **WHEN** they choose New space
- **THEN** the app leads to `/create-space` and no “Your key” dialog appears

### Requirement: A space can be created on your own from files of every kind
At `/create-space`, someone who may manage SHALL name a space and add folders and files of any kind. Markdown SHALL become pages with their words kept; other files SHALL become file pages. Folders SHALL keep their names and subfolders, loose files SHALL stand at the top, and colliding names SHALL get a number; hidden names and `node_modules` SHALL be counted as left out. **Create space** SHALL make the space without a key and leave the chosen folders unchanged.

#### Scenario: Files of several kinds are copied into a new space
- **GIVEN** a folder “Tea notes” with `Shop/Evening.md` and a picture `photo.png`, and a loose `Pricing.md`
- **WHEN** Create space is pressed
- **THEN** a new space is made with pages under `tea-notes/…` and `pricing` at the top, the picture is a file page, no key is shown, and the folders that were chosen still hold the same files

#### Scenario: Every kind of file is accepted
- **GIVEN** Markdown notes, a picture, a spreadsheet and other files
- **WHEN** they are added
- **THEN** all of them are listed and accepted, with no ending filter, and hidden names and `node_modules` are counted as left out

#### Scenario: Only someone who may manage creates a space
- **GIVEN** a person who may only read, and a person who may write but not manage
- **WHEN** `/create-space` is opened
- **THEN** each sees why they cannot make a new space and no chooser or Create action, and the writer is offered Bring in notes

### Requirement: Start with AI creates the space first with an onboarding task
With **Start with AI** on, the form SHALL name the assistant of the new space (admin) and ask what the space is for. **Create space and task** SHALL make the new space first, without a key, keep the files under `space-builds/<id>` in it, and make a real plan-first task page, **Set up this space**, not yet handed over, for admin, with the files as inputs. The new space’s task page SHALL open next. The build area SHALL be hidden from lists while pages can be saved there.

#### Scenario: The form names the assistant and what the space is for
- **GIVEN** Start with AI is on
- **WHEN** the page is read
- **THEN** it names admin as the assistant, asks what the space should be for, and the main button says Create space and task

#### Scenario: Start with AI creates the space first with an onboarding task
- **GIVEN** a name “Tea shop”, files, and Start with AI on
- **WHEN** Create space and task is pressed
- **THEN** the space is made first, the files are kept in it under `space-builds/<id>/sources`, and a plan-first task page “Set up this space” is made for admin with those files as inputs, then opened in the new space

#### Scenario: The onboarding task waits for the person to hand it over
- **GIVEN** the onboarding task was made
- **WHEN** the form has finished
- **THEN** the task is on its page, not handed over, and the app has given it to no agent yet

#### Scenario: The hidden build area is hidden from lists
- **GIVEN** pages under `space-builds/<id>`
- **WHEN** the pages of the space are listed
- **THEN** none of them is listed, while a page at `space-builds/<id>/sources` can still be saved and read by its key

### Requirement: The onboarding task is handed over and planned like any task
The onboarding task SHALL be an ordinary task page of the new space: the person may read and edit it and press **Hand over** there. Because it starts plan first, handing it over SHALL ask the assistant for a plan, not pages. The plan SHALL be read, changed and approved on the normal task and plan pages; the app MUST NOT approve or build by itself. After approval the steps SHALL be ordinary tasks and the assistant SHALL build the space there.

#### Scenario: Hand over asks the assistant for a plan first
- **GIVEN** the onboarding task on its page in the new space
- **WHEN** the person presses Hand over
- **THEN** the task goes to admin plan first, and the normal plan review asks the person to approve it

#### Scenario: The assistant builds the new space after the plan is approved
- **GIVEN** an approved plan for the new space
- **WHEN** the assistant does its steps
- **THEN** the pages and files the plan names, the home page and the page about what the space is for stand in the new space, the files it left out are not there, and the source folders are unchanged

#### Scenario: The task page is the normal task page in the new space
- **GIVEN** the new space was made with a task
- **WHEN** its task page is open
- **THEN** the ordinary task page shows the task, its Hand over, and later its plan, with no separate build page
