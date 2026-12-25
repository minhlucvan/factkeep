# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: An approval is its own act`
- TO: `### Requirement: An approval is a person's word on one version`

## MODIFIED Requirements

### Requirement: An approval is a person's word on one version
A version SHALL be approved if a person decided so, or if a person who may approve wrote it as `supported`. A decision about that version MUST count more than how it was written. Claims, the inbox, the outbox and the review app SHALL give the same answer. A decision SHALL need the role `approve`, and a comment `work`.

#### Scenario: An agent changes itself
- **GIVEN** an agent whose version 1 a person approved
- **WHEN** it pushes version 2 and claims a task
- **THEN** the claim names version 1, and version 2 waits for approval

#### Scenario: A person takes an approval back
- **GIVEN** an agent with two approved versions
- **WHEN** a person refuses the second, or marks the same content as wrong
- **THEN** the next claim names the first, and after both are taken back no claim is given

#### Scenario: An agent was never approved
- **GIVEN** an agent with a proposed version, and an approval that no person wrote
- **WHEN** it claims a task
- **THEN** it gets the task, and the claim names no version of the agent

#### Scenario: An agent decides
- **WHEN** a caller with an agent's name approves or refuses, whatever its role
- **THEN** it is refused, and a comment from it is stored under its name

#### Scenario: A person writes a version
- **WHEN** a person who may approve pushes an artifact or an agent
- **THEN** it is approved without a decision, does not wait in any inbox, and the next claim of that agent names it

#### Scenario: A person refuses what a person wrote
- **GIVEN** an agent with a version that a person wrote
- **WHEN** a person refuses exactly that version
- **THEN** it is no longer approved, and the approved version before it counts again

### Requirement: Tasks come after others
A task SHALL be ready only when every task it comes after is done. The claim SHALL then hold the exact version of each input, and the outputs of the tasks before it. Tasks of one request SHALL be claimed and listed in the order they were asked for.

#### Scenario: A sequence
- **GIVEN** a task that comes after another
- **WHEN** the first is done and gave an artifact
- **THEN** the second is ready, and its claim names that artifact at its exact version

#### Scenario: A fan-out
- **WHEN** 199 tasks are asked for together with one that comes after all of them
- **THEN** the last one is ready only when all 199 are done, and gets all their outputs

#### Scenario: Tasks wait for each other
- **WHEN** a request holds tasks that come after each other in a circle
- **THEN** it is refused, the circle is named, and no task is made

#### Scenario: A task before it was dropped
- **WHEN** a task is dropped that another comes after
- **THEN** the other one waits for a person, who can let it go on without the first

#### Scenario: The input moves before the next claim
- **GIVEN** a claim that took the newest version of an input and ended without a result
- **WHEN** the input gets a new version and someone else claims the task
- **THEN** the new claim holds the new version, and an input whose version was given stays

#### Scenario: Twelve months in one request
- **WHEN** a request holds a task for each month, from January to December
- **THEN** they are claimed from January on, and the inbox, the outbox, the board and the chain list them in that order

### Requirement: A push is all or nothing
A push SHALL write artifacts, facts, the state of the task and new tasks in one commit, or nothing. A task MUST NOT end without a result, a new task or a note.

#### Scenario: Two artifacts moved
- **GIVEN** a push with three artifacts, of which two got a new version since they were read
- **WHEN** it is sent
- **THEN** it is refused, both are named with their versions, and nothing is written

#### Scenario: Work leads back to its sources
- **WHEN** a task with an input is finished with an artifact
- **THEN** the artifact rests on the claimed version of the input, names the task, and is stale as soon as the input moves

#### Scenario: A push ends a task and asks for the next
- **WHEN** a push holds an artifact, a fact that rests on it, the end of the task and a new task
- **THEN** all are in one commit, and the new task names the old one as the one that asked

#### Scenario: Bytes are missing
- **WHEN** an artifact names a file that was not sent
- **THEN** the push is refused and nothing is written

#### Scenario: A task ends with nothing
- **WHEN** a push only says that the task is done
- **THEN** it is refused, and with a note that says why it is accepted
