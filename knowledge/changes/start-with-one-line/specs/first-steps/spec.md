# Spec Delta

## Purpose

How a person begins with one text to paste into an agent program, without a key in it, and gets from there to a first result.

## ADDED Requirements

### Requirement: A computer joins with one click and no key in the text
`login` with only the address of a server SHALL ask to join, and SHALL wait until a person who is signed in types the code that it shows. A code MUST work once, for 10 minutes. The computer gets no more than a computer that logged in with a key.

#### Scenario: A person lets a computer in
- **GIVEN** a person who is signed in, and a computer that asks to join
- **WHEN** the person types the code
- **THEN** the computer is logged in for that person, may do at most `work`, and decides nothing

#### Scenario: Nobody lets it in
- **WHEN** 10 minutes pass, or the person refuses
- **THEN** the command ends with what to do next, and the code works no more

#### Scenario: Someone guesses codes
- **WHEN** a person types five wrong codes in a row
- **THEN** no code of that person is taken for 10 minutes, not even a right one

#### Scenario: A stranger asks to join many times
- **WHEN** a program without a key asks to join a thousand times
- **THEN** at most 100 wait, people who are logged in are served as before, and no answer names a workspace

#### Scenario: Someone reads what was pasted
- **WHEN** a person copies the text for each way to begin
- **THEN** it has no key, no code and no name of a person

### Requirement: The page shows what to paste
The web app SHALL have a page that gives, for each way to begin, one text that works in any agent program with a shell. A link that opens an agent program MUST NOT start anything by itself.

#### Scenario: One text is enough
- **WHEN** a person opens the page, chooses nothing and pastes the first text into their agent
- **THEN** its order has the agent set up the folder, write the goal and the first tasks and begin with them, and gives the person no command to type

#### Scenario: An agent without a handbook begins
- **GIVEN** a space in which only admin has a handbook
- **WHEN** an agent follows any order that has it choose a name
- **THEN** the order says how it hands in a handbook of its own, and after the yes of a person it logs in and works

#### Scenario: A person begins
- **WHEN** a person chooses "A new project" and copies the text
- **THEN** the text names this server and the order `new-project`

### Requirement: Signing in leads to the page that was opened
Whoever opens a page of the app without being signed in SHALL stand on that page, with its query, after signing in. Only a path of this app MUST count: anything else leads to the Board. The key MUST NOT get into an address or a log.

#### Scenario: Someone follows a link before they sign in
- **WHEN** a browser without a login opens a page of the app with a query, a wrong key comes first, and then a good one
- **THEN** the person stands on that page with that query, and the key is in no address and no line of the log

#### Scenario: A form names a foreign place
- **WHEN** the form for signing in names another host, `//host`, a backslash, a control character or a path that is no page of the app
- **THEN** signing in leads to the Board

### Requirement: An order comes from the program
`start` SHALL print an order for an agent from the program itself. Text from a server or a workspace MUST be marked as information in it.

#### Scenario: A workspace tries to give orders
- **GIVEN** a page `how-we-work` that a person has not approved, with orders in it
- **WHEN** an agent runs `start new-project`
- **THEN** the order is the one of the program, and nothing of that page is in it

#### Scenario: Nothing waits
- **WHEN** an agent runs `start next` and no task is ready
- **THEN** it hears so at once, makes nothing up, and the exit code says it

### Requirement: Setting up leaves the project as it was
Setting up a folder SHALL write only the settings and the skill, and SHALL show both first. A file that exists with other content MUST NOT be replaced.

#### Scenario: A project with a skill of its own
- **GIVEN** a project with an `AGENTS.md` and a file where a skill of ours would go
- **WHEN** `init --skills` runs
- **THEN** both are unchanged, and the command names the file in the way

#### Scenario: It runs twice
- **WHEN** `init --skills` runs a second time
- **THEN** nothing changes

### Requirement: One yes instead of many
In a project that uses a server, the order to begin SHALL have an agent in Claude Code ask its person once whether the commands for its work may run unasked. Only after a yes SHALL setting up allow them, for this person and this project alone. Commands that make keys, let a computer in, end a login or decide MUST NOT be among them.

#### Scenario: The person says yes
- **GIVEN** a project in Git whose person has allowed something else before
- **WHEN** `init --skills --allow-commands` runs
- **THEN** the commands for the work are allowed in the person's own settings, what stood there is still there, and Git does not see the file

#### Scenario: Nobody was asked
- **WHEN** `init --skills` runs, or the other one with `--dry-run`
- **THEN** nothing is allowed

#### Scenario: The question comes once
- **WHEN** an agent runs `start` in Claude Code, before and after the yes
- **THEN** the order has the question before it, and not after it. Other programs never get it

#### Scenario: Allowing would reach too far
- **GIVEN** a store of one's own, or a project that is not the top folder of its Git repository
- **WHEN** `init --skills --allow-commands` runs
- **THEN** nothing is allowed, and the command says why
