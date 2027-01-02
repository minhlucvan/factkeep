# Spec Delta

## Purpose

Bring a copy of Markdown notes from a folder into a space as ordinary pages, without an agent, key or folder rule, after a person has reviewed the note names.

## ADDED Requirements

### Requirement: Home offers Bring in notes without setup
Home SHALL show **Bring in notes** in **Get started** on a new space and keep a quiet **Bring in notes from a folder** link to `/bring-in` below the pages on an everyday Home. It MUST NOT ask for an account, sign-in, key, folder rule or assistant to start.

#### Scenario: A new space offers Bring in notes
- **GIVEN** a new personal space
- **WHEN** Home opens
- **THEN** Get started links “Bring in notes” to `/bring-in`, and no account, sign-in, key or assistant setup stands there

#### Scenario: An everyday Home keeps Bring in notes within reach
- **GIVEN** a personal space with a page
- **WHEN** Home opens
- **THEN** its pages are listed before a quiet “Bring in notes from a folder” link to `/bring-in`

### Requirement: A folder is reviewed before anything comes in
At `/bring-in`, a person who may write SHALL choose a folder in the system picker. Factkeep SHALL list Markdown notes that can come in (`.md` or `.markdown`, not hidden, not in skipped folders, at most 2 MB), with their names, a count and how many other files stay out. Names that may hold secrets or other people's information SHALL be marked and start unticked. No page SHALL be written before **Bring in N notes** is pressed.

#### Scenario: Only Markdown notes are listed
- **GIVEN** a folder with two Markdown notes, a picture, a hidden note, a note in `node_modules` and a note over 2 MB
- **WHEN** the folder is scanned
- **THEN** only the two ordinary Markdown notes are listed, with a count of two and four other files left out

#### Scenario: Risky names start unticked
- **GIVEN** a folder with `Tea.md` and `Customers.md`
- **WHEN** it is reviewed
- **THEN** `Customers.md` is marked as possibly private and starts unticked, while `Tea.md` starts ticked

### Requirement: Bring in a copy creates ordinary pages and asks no agent
Pressing **Bring in N notes** SHALL save one ordinary page for each chosen file under a folder named after the source, keeping subfolders, Markdown text, and the first heading or file name as title. A taken source name SHALL get a new folder. It MUST NOT create a folder rule, agent, key or approval, change the chosen folder, or receive its later changes.

#### Scenario: Bringing notes in creates ordinary pages under the source folder
- **GIVEN** three chosen notes in a folder named “Tea notes”, with one note in a subfolder
- **WHEN** Bring in is pressed
- **THEN** three pages are saved under new keys below `tea-notes`, with their titles and Markdown text, and no action other than saving pages is sent

#### Scenario: A taken source name gets a new folder
- **GIVEN** a page or folder already at `tea-notes`
- **WHEN** notes from a folder named “Tea notes” come in
- **THEN** the new pages go under `tea-notes-2`, and the page or folder at `tea-notes` is not changed

#### Scenario: Someone who may only read sees no way to bring notes in
- **GIVEN** a person who may only read
- **WHEN** `/bring-in` opens
- **THEN** the page says that they may only read and shows no choose-folder or import action
