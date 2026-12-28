# agent-workspace Specification

## Purpose

A task as a folder of plain files, so that any agent program can work on it, and nothing of anyone is lost.

## Requirements

### Requirement: Files are kept by what they hold
A file SHALL be stored once under the SHA-256 of its bytes. Bytes that do not fit their name MUST NOT be stored or given out.

#### Scenario: The same file comes twice
- **WHEN** two writers store the same bytes at the same time
- **THEN** both succeed, and there is one file

#### Scenario: Wrong bytes
- **WHEN** the bytes do not have the hash they were announced with, or stop early
- **THEN** nothing is stored, and what was there stays

### Requirement: A pull gives everything a task needs
A pull SHALL make a folder with the task in words, each input at the version of the claim, the folder of the agent, and one list with the version and the hash of every file.

#### Scenario: An agent gets a task
- **GIVEN** a claimed task with a document, a table and a folder as inputs
- **WHEN** it is pulled
- **THEN** each is a plain file at its version, and `TASK.md` says what to do and how to give it back

#### Scenario: A pull stops in the middle
- **WHEN** a pull ends before its last file, and is started again in the same folder
- **THEN** it brings what is missing, keeps the same claim, and leaves changed files alone

### Requirement: A push sends what changed, or nothing
A push SHALL send only new and changed files, in one commit with the end of the task. If any artifact has moved, nothing MUST be written.

#### Scenario: An agent gives back its work
- **GIVEN** a pulled task, a new document, a changed input and an input that was not touched
- **WHEN** the agent pushes
- **THEN** the first two get a version, the third does not, and a second push writes nothing

#### Scenario: Someone else was first
- **WHEN** an artifact moved after the pull
- **THEN** nothing is written, the other version stands beside the agent's file, and a push is refused until the agent has moved it away

#### Scenario: A push stops after the commit
- **WHEN** the program ends after the server has written and before the list is
- **THEN** the next push sees that its work is there, and writes no second version

#### Scenario: Two pushes at once
- **WHEN** one folder is pushed twice at the same moment
- **THEN** each file gets one version, and one push says that another is running or that nothing changed

### Requirement: No work is lost in silence
A push SHALL refuse while the folder holds files that it would not send, and name each with the place where it belongs. Files in `scratch/`, and names at the top that start with a dot, are for the agent alone. A task MUST NOT be finished without a result, unless a note says why.

#### Scenario: Work in the wrong place
- **WHEN** an agent writes `reports/may.md` beside `outputs/` and pushes
- **THEN** nothing is written, and the error names the file and `outputs/reports/may.md`

#### Scenario: Finished without a result
- **WHEN** an agent runs `push --done` and the task has no result
- **THEN** it is refused, unless a note says why there is none

#### Scenario: The examples in the task are followed
- **WHEN** an agent copies the examples of `TASK.md` as they are and pushes
- **THEN** the facts and the tasks in them are written

### Requirement: Nothing outside the folder is touched
A pull and a push MUST NOT read or write through a symbolic link, write outside the folder, or delete or overwrite a file of the agent.

#### Scenario: A name that leads outside
- **WHEN** a server gives a file a name with `..`, a name that Windows reserves, or two names that differ only in case
- **THEN** the pull is refused before a file of that artifact is written, and the error names it

#### Scenario: A link among the outputs
- **WHEN** `outputs/` holds a symbolic link
- **THEN** the push is refused and names it, and what it leads to is not read

#### Scenario: The disk is full
- **WHEN** a file cannot be written to its end
- **THEN** no part of it stands under its name, and the next pull goes on

### Requirement: The folder says where the work belongs
A pull SHALL say in `TASK.md` which scope the task has and what may be written there. The pages that apply SHALL be in one file, from the workspace down, each with its key, its version and whether it is approved. What a page says MUST NOT look like a part of the task.

#### Scenario: An agent reads its scope
- **GIVEN** a task with a scope and two pages that apply
- **WHEN** its agent pulls it
- **THEN** `TASK.md` names the scope and the file, and the file holds both pages in order

#### Scenario: A page pretends to be the task
- **GIVEN** a page whose text has headings like those of `TASK.md` and of the file itself
- **WHEN** a task in its scope is pulled
- **THEN** a reader still sees where each page begins and ends

#### Scenario: A result lies outside
- **GIVEN** a pulled task with the scope `prices`
- **WHEN** its agent puts an output for `reports/may` in the folder and pushes
- **THEN** the push is refused as over any other way, and the file stays
