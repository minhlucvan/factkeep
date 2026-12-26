# Spec Delta

## ADDED Requirements

### Requirement: A question belongs to a page
A person SHALL be able to ask an agent under a page. The question SHALL keep the exact version it is about. The answer SHALL be words and the versions of the pages it rests on, and it MUST NOT change any page.

#### Scenario: A person asks
- **GIVEN** an agent whose window is open
- **WHEN** a person asks it under a page
- **THEN** only that agent gets the question, with the page, and the answer stands there with links to what it used

#### Scenario: Nobody is there
- **WHEN** a person asks an agent that was not heard from for a while
- **THEN** the question waits, and the page says so and how to start that agent

#### Scenario: The page moved on
- **GIVEN** an answer to version 3
- **WHEN** the page has version 4
- **THEN** the answer says which version it was about

#### Scenario: An answer rests on something that is not there
- **WHEN** an agent names a page that does not exist, or a version it could not have read
- **THEN** the answer is refused, and the message says which

### Requirement: An answer can become more
A person SHALL be able to put an answer into the page, or make work of it for someone.

#### Scenario: It goes into the page
- **WHEN** a person puts an answer into the page
- **THEN** the page has a new version by that person, which names the agent and rests on what the answer rested on

#### Scenario: It becomes work
- **WHEN** a person gives the open point to another agent
- **THEN** that agent has a task with the page and the answer at their versions, and the page names the task

### Requirement: Work can wait for a yes
A task SHALL be able to need the yes of a person. A no SHALL open it again in the same commit, with the words of the person. An agent MUST NOT be able to give the yes.

#### Scenario: A person says yes
- **GIVEN** a task that needs a yes, and its finished result
- **WHEN** a person approves exactly that version
- **THEN** the task has passed, and what comes after it can begin

#### Scenario: A person says no
- **WHEN** a person refuses it with a reason
- **THEN** the task is open again, and the next one who takes it reads the reason
