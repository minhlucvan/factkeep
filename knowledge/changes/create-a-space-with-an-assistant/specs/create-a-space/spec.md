# Spec Delta

## Purpose

Create a space from folders and files of any kind, on your own or with an assistant whose plan you approve before the space is made.

## ADDED Requirements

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

### Requirement: An assistant can be chosen to plan a new space
With **Start with AI** on, the person SHALL choose one of the space's assistants (admin first), may say what the space is for, and press **Start with AI**. Factkeep SHALL keep the files under hidden `space-builds/<id>` and SHALL make a task for that assistant with the files as inputs and a goal to write a plan at `space-builds/<id>/plan`. That area SHALL be hidden from page lists while pages can still be saved there. No space SHALL exist before the plan is approved.

#### Scenario: An assistant can be chosen and told what the space is for
- **GIVEN** Start with AI is on
- **WHEN** the page is read
- **THEN** the space's assistants are offered, admin first, with a field for what the assistant should do, and the main button says Start with AI

#### Scenario: Start with AI makes a task with the files as inputs
- **GIVEN** a name “Tea shop”, folders and files, and the assistant admin chosen
- **WHEN** Start with AI is pressed
- **THEN** the files are kept under `space-builds/<id>/sources`, a task for `agents/admin` is made with those files as inputs and a goal naming `space-builds/<id>/plan`, and no new space has been made

#### Scenario: The build area is hidden from lists
- **GIVEN** pages under `space-builds/<id>`
- **WHEN** the pages of the current space are listed
- **THEN** none of them is listed, while a page at `space-builds/<id>/brief` can still be saved and read by its key

### Requirement: The assistant's plan is reviewed before a space is made
The build page SHALL wait for the plan and show its words, the pages it brings with their titles and places, any new pages it writes, and the files it leaves out with why. A plan the app cannot use SHALL say why and offer no Create action. The person SHALL be able to press **Create the space** or **Ask for changes**; asking SHALL make a follow-up task for the same assistant with the words and the previous plan as inputs. An assistant that finishes without a plan SHALL be reported as such.

#### Scenario: A readable plan shows what the space will hold
- **GIVEN** a plan page that maps `Suppliers/Suppliers.md` to `suppliers/suppliers` titled “Suppliers”, adds an overview page, and leaves `Tea notes/Customers.md` out
- **WHEN** the build page reads it
- **THEN** it lists the page and its source, the new page and the left-out file with why, and offers Create the space

#### Scenario: A plan the app cannot use says why
- **GIVEN** a plan page without a readable list of pages, or whose list names a file that is not an input
- **WHEN** the build page reads it
- **THEN** it says why the plan cannot be used and offers no Create the space action

#### Scenario: Asking for changes makes a follow-up task
- **GIVEN** a plan and the person's words about what should be different
- **WHEN** Ask for changes is pressed
- **THEN** a task for the same assistant is made with the files and the previous plan as inputs and the words in its goal

### Requirement: The approved plan becomes the new space
Pressing **Create the space** SHALL make a new space named by the plan or the person without showing a key, write the pages and files the plan names, a home page, a page `about` that says what the space is for, and leave out the files the plan left out. It SHALL open the new space, move the plan and brief to the trash, and keep the hidden folder of files hidden. Bytes and Markdown words SHALL be kept as they are; the chosen folders SHALL be unchanged.

#### Scenario: Approving a plan makes the space
- **GIVEN** a plan that brings `Suppliers/Suppliers.md` to `suppliers/suppliers`, writes an overview page and leaves `Customers.md` out
- **WHEN** Create the space is pressed
- **THEN** a new space is made with the home page, the purpose page, the Suppliers page and the overview page, Customers is not there, the chosen folders are unchanged, and the plan and brief are in the trash

#### Scenario: Nothing is made before the person approves
- **GIVEN** a plan is shown and nobody has pressed Create the space
- **WHEN** the space was never approved
- **THEN** no new space exists