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

### Requirement: A result finds its place
What a task that needs a yes makes SHALL be a draft that stands only with the task. A yes SHALL put it at its place in the same space, in the same commit and with the same bytes, and the page SHALL say who made it, in which task, and who said yes. The agent SHALL suggest the place, and a person MAY choose another one in that space or leave it with the task. A step of a playbook has a rule of its own.

#### Scenario: A page goes to its place
- **GIVEN** a finished task about a page, with a report as its result and a place that the agent suggested
- **WHEN** a person says yes
- **THEN** the report stands below that page with exactly the approved words, and names its maker, the task and the person

#### Scenario: Nobody has said yes
- **WHEN** a person opens a collection or searches while a result is still a draft
- **THEN** it is not among the pages, and the task shows it

#### Scenario: A person chooses another place
- **WHEN** a person changes the place before the yes, to one where they may write
- **THEN** it goes there, and the place that the agent suggested stays empty

#### Scenario: Something stands there already
- **WHEN** a page appears at the place before the yes
- **THEN** it is not changed, and the person is asked for another place

#### Scenario: It is sent back
- **WHEN** a person refuses the result and the agent hands it in again
- **THEN** the task has one result with a second version, and nothing went to the place

#### Scenario: An agent on trial makes a page
- **GIVEN** an agent on trial that hands in a new page before its task is finished
- **WHEN** the trial ends, or another agent takes the task over
- **THEN** the page is still a draft that nobody finds among the pages, and the task needs a yes, whoever ends it

### Requirement: A step stands where its playbook says
A step of a playbook SHALL give no draft. The playbook that a person approved names the place, so the page SHALL stand there as a proposal, and what comes after a step that needs a yes MUST wait for it.

#### Scenario: A step of a playbook gives a page
- **GIVEN** a playbook that a person approved, with a step that gives a page and needs a yes
- **WHEN** the step is finished
- **THEN** the page stands where the playbook says, as a proposal, and the next step waits for the yes
