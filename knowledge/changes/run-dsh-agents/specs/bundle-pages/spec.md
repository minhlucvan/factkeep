# Spec Delta

## Purpose

How an approved bundle brings pages into the app, without bringing code that runs in the browser of a person, and what the pages of an agent with a harness show.

## ADDED Requirements

### Requirement: An approved bundle brings its pages
A bundle SHALL be able to name pages, each with a title and a part of the app that it shows. A page SHALL stand in the app of its space from the approval on, and go when the approval is taken back.

#### Scenario: The bundle is approved
- **GIVEN** a bundle with a page that waits for a yes
- **WHEN** a person approves it
- **THEN** the page stands in the app of that space, and in no other space

#### Scenario: The bundle is taken back
- **GIVEN** a bundle whose agent is at work
- **WHEN** a person takes the approval back
- **THEN** its page is gone and its agent stops, and the messages and results are still there

#### Scenario: A part that the app does not have
- **WHEN** someone hands in a bundle with a page that shows an unknown part
- **THEN** it is refused, and the message names the parts that there are

### Requirement: A bundle brings no code for the browser
A page of a bundle MUST NOT hold a script, a style, HTML or an address to load something from. Its title SHALL be shown as plain words.

#### Scenario: A title with a script
- **WHEN** a bundle has a title that holds HTML with a script
- **THEN** the app shows its letters, and nothing runs

#### Scenario: A page with a script
- **WHEN** someone hands in a bundle whose page has a field for a script or an address
- **THEN** it is refused by the name of that field

### Requirement: The page of a harness shows its agents
The part `agents` SHALL list the agents of the harness of that bundle: what each does now, its runner and when that was last seen, and the tokens of the day with the limit. The limits MUST be shown only to read.

#### Scenario: Three agents
- **GIVEN** an agent at work, one that waits, and one whose runner is off
- **WHEN** a person opens the page
- **THEN** each of the three says so, with its tokens of the day and its limit

#### Scenario: A check is no runner
- **GIVEN** an agent whose runner is off
- **WHEN** somebody tries its walls with `factkeep runner check`, and a person opens the page
- **THEN** it says that the computer is off, and not that the agent is ready

#### Scenario: An agent stopped by itself
- **GIVEN** an agent that reached its limit
- **WHEN** a person opens Today
- **THEN** it stands there with the reason and the name of its computer

#### Scenario: No agent yet
- **GIVEN** an approved bundle that no computer allows
- **WHEN** a person opens the page
- **THEN** it says what to type on a computer to allow it

#### Scenario: The server began anew
- **GIVEN** a server that started after the runner last told something
- **WHEN** a person opens the page
- **THEN** it says that the tokens are not known yet, and shows no number

#### Scenario: Whose computer it is
- **WHEN** the runner of an agent tells of its work
- **THEN** the name of the computer comes from its login, and not from what it tells

### Requirement: Messages are talk and tasks are work
The page of an agent SHALL show what people wrote to it in Inbox, and what it wrote in Outbox. Tasks MUST stand in neither of them, and a message MUST NOT become a task by itself.

#### Scenario: Inbox and Outbox
- **GIVEN** an agent with a message that waits and one that it answered
- **WHEN** a person opens Inbox and then Outbox
- **THEN** both messages stand in Inbox with their state, and the answer stands in Outbox with the message that it is for

#### Scenario: A message makes no task
- **WHEN** a person writes a message to an agent and it answers
- **THEN** the space has as many tasks as before

### Requirement: The space of an agent is its folder
The space of an agent SHALL show the approved handbook as its text, and in it the tasks for this agent, its skills, its knowledge, its drafts and its journal. The tasks SHALL be the same as on the page of all tasks.

#### Scenario: What lies in the folder
- **GIVEN** an agent with two approved skills and a task
- **WHEN** a person opens its space
- **THEN** the handbook, both skills and the task stand there, and none of another agent

#### Scenario: A skill that waits
- **GIVEN** a newer version of the folder with other words for a skill, which nobody approved
- **WHEN** a person opens its space
- **THEN** the approved words count, and the space says that a version waits

### Requirement: A person writes knowledge for one agent
A person who may work SHALL be able to write knowledge into the folder of an agent. That agent gets it with its next task, and no other agent gets it. An agent MUST NOT write into the folder of another agent.

#### Scenario: Knowledge from a person
- **WHEN** a person writes knowledge into the folder of an agent
- **THEN** its next task brings it, in any scope, and the task of another agent does not

#### Scenario: Knowledge from another agent
- **WHEN** an agent writes knowledge into the folder of another agent
- **THEN** it is refused, and the message says to suggest it to a person
