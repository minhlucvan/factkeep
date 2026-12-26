# Spec Delta

## MODIFIED Requirements

### Requirement: The board shows what waits first
The board SHALL begin with what only a person can move on: questions, tasks that failed too often, and artifacts and facts that wait for approval. Many facts MUST NOT hide the rest: then one line SHALL say how many there are and lead to them. Below it SHALL show tasks by how far they are, for one agent or one asker if the person chooses so.

#### Scenario: Several things wait
- **GIVEN** a task with a question, a task that was claimed three times in vain and an artifact that nobody decided on
- **WHEN** a person opens the app
- **THEN** all three stand first, each with why it waits, and each opens with one press

#### Scenario: A fact waits
- **GIVEN** a fact that an agent proposed and that nobody decided on
- **WHEN** a person opens the app
- **THEN** it stands with what waits, opens with one press, and is gone after a decision on that version

#### Scenario: Many facts wait
- **GIVEN** twelve such facts
- **WHEN** a person opens the app
- **THEN** one line says that 12 facts wait, stands after the questions and artifacts, and leads to the facts

#### Scenario: Someone looks for one agent's tasks
- **WHEN** a person chooses an agent, an asker or a state
- **THEN** only those tasks are listed, with how many there are, and the address can be shared

#### Scenario: There are 10,000 tasks
- **WHEN** a person opens the board of a workspace with 10,000 tasks
- **THEN** it shows the counts and the first tasks within a second, and more as they scroll

### Requirement: A person looks after the agents
The app SHALL show each agent with its approved version, the version that waits, what its instances work on now, and for a key that may manage, its keys. Such a key SHALL make and end keys of its own workspace.

#### Scenario: A new version of an agent waits
- **GIVEN** an agent with an approved version and a newer one
- **WHEN** a person opens the agents
- **THEN** both versions are named, and one press compares them

#### Scenario: A person takes back every approval of an agent
- **WHEN** no version of an agent is approved any more, though one was
- **THEN** the page says that the agent gets no task, and a claim by that agent is refused

#### Scenario: A person makes a key
- **WHEN** a person who may manage makes a key for an agent
- **THEN** the key is shown once and works, and no later page or request shows it again

#### Scenario: A person makes a key for an agent
- **WHEN** a person writes the name of an agent into the form for a key
- **THEN** the form offers only to work and to read, and a refusal for a wrong role names no option of the command line

#### Scenario: A person ends a key
- **WHEN** a person who may manage ends a key of the workspace
- **THEN** its next request is refused, and the key of the person's own page and keys of other workspaces cannot be ended here

#### Scenario: A key may not manage
- **WHEN** a key that may only read, work or approve asks for keys, or tries to make or end one
- **THEN** it is refused and learns of no key

### Requirement: The app follows what happens
Every page SHALL show a change by anyone within a few seconds, without a new start of the page. What a person is typing, and where the keyboard is, MUST stay. A text that they read MUST not change under them: the page offers the new version.

#### Scenario: An agent works while someone looks
- **WHEN** an agent claims a task, asks a question or pushes an artifact
- **THEN** the board and the activity show it with who did it, and an open answer keeps its words

#### Scenario: The server was away
- **WHEN** a page cannot reach the server for a while
- **THEN** the page says so, goes on by itself, and shows what changed meanwhile

#### Scenario: The server started again
- **WHEN** the server stops and starts again while a page is open
- **THEN** the page says that the person must sign in again, and keeps what they typed until they do

#### Scenario: A person decides while they look
- **WHEN** a person approves, refuses, comments on or settles something in the artifact they read
- **THEN** the page shows the result, and never offers their own act as news
