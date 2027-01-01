# Spec Delta

## Purpose

Make a new space from a reviewed list of folders and files: a clean copy of the chosen notes, arranged by source, without mixing them into My space or changing the source folders.

## ADDED Requirements

### Requirement: Home offers Make a clean space
Home on a new space SHALL show **Make a clean space** in **Get started**, linking to `/clean-space`, for someone who may manage the space. **Settings → Space** and the Bring in notes page SHALL also offer it. It MUST NOT ask for an account, sign-in, key or assistant.

#### Scenario: A new space offers Make a clean space
- **GIVEN** a new personal space whose person may manage it
- **WHEN** Home is opened
- **THEN** Get started links “Make a clean space” to `/clean-space`, and no account, sign-in, key or assistant setup stands there

### Requirement: A list of sources is reviewed before a space is made
At `/clean-space`, someone who may manage SHALL add one or more folders and individual files. Factkeep SHALL list each source and its eligible Markdown notes (`.md` or `.markdown`, not hidden, not in skipped folders, at most 2 MB each and at most 500 notes across sources), with counts and other files left out. Names that may hold secrets or other people's information SHALL be marked and start unticked. No space or page SHALL be made before **Create space with N notes** is pressed.

#### Scenario: Sources are reviewed by name before a space is made
- **GIVEN** a folder source and a source of individual files with Markdown notes
- **WHEN** they are reviewed
- **THEN** each source and its notes are listed by name with the counts, and **Create space with N notes** is offered; nothing has been created yet

#### Scenario: Only Markdown notes are listed
- **GIVEN** sources with ordinary Markdown notes, a picture, a hidden note, a note in a skipped folder and a note over 2 MB
- **WHEN** they are scanned
- **THEN** only the ordinary Markdown notes are listed, with the rest counted as left out

#### Scenario: Risky names start unticked
- **GIVEN** a source with `Tea.md` and `Customers.md`
- **WHEN** it is reviewed
- **THEN** `Customers.md` is marked and starts unticked, while `Tea.md` starts ticked

#### Scenario: A list over 500 notes is refused
- **GIVEN** sources that hold more than 500 eligible notes together
- **WHEN** they are scanned
- **THEN** no notes are offered to bring in and the page says that the list is over the limit

### Requirement: Only someone who may manage makes a clean space
Only someone who may manage the current space SHALL make a clean space. Someone who may only read or only write SHALL see why they cannot make one, with no source chooser and no Create action; someone who may write SHALL be offered Bring in notes into this space instead.

#### Scenario: Only someone who may manage makes a clean space
- **GIVEN** a person who may only read, and a person who may write but not manage
- **WHEN** `/clean-space` is opened
- **THEN** each sees why they cannot make a new space and no chooser or Create action, and the writer is offered Bring in notes

### Requirement: Creating a clean space copies notes into a new space
Pressing **Create space with N notes** SHALL make a new space with the typed name (default “Clean space”) without showing a key, and copy each chosen note as an ordinary page. A folder source SHALL become a folder named after it with subfolders kept; individual files SHALL stand at the top. A repeated folder name SHALL get a number. Titles and Markdown text SHALL be kept, source folders MUST NOT change, and no agent, key or folder rule SHALL be made.

#### Scenario: Creating a clean space copies notes into their source folders
- **GIVEN** a folder source “Tea notes” and an individual file `Pricing.md`
- **WHEN** Create space with 3 notes is pressed
- **THEN** a new space is made, its pages are copied under `tea-notes/…` and at the top `pricing`, and the only actions sent are making the space and saving pages

#### Scenario: A repeated source folder gets a number
- **GIVEN** two folder sources both named “Tea notes”
- **WHEN** both are copied into the new space
- **THEN** the first pages go under `tea-notes` and the second under `tea-notes-2`, and neither replaces the other
