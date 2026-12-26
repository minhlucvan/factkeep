## MODIFIED Requirements

### Requirement: An approval is its own act
Only a decision of a person about one exact version SHALL approve it. The status of an artifact, or who pushed it, MUST NOT count. Each version SHALL have its own decision, and claims, the inbox, the outbox and the review app SHALL give the same answer. A decision SHALL need the role `approve`, and a comment `work`. A refusal MUST have words, or an open comment of the same person on that version. A review MAY name facts that must not have moved.

#### Scenario: An agent changes itself
- **GIVEN** an agent whose version 1 a person approved
- **WHEN** it pushes version 2 and claims a task
- **THEN** the claim names version 1, and version 2 waits for approval

#### Scenario: A person takes an approval back
- **GIVEN** an agent with two approved versions
- **WHEN** a person refuses the second, or marks the same content as wrong
- **THEN** the next claim names the first, and after both are taken back no claim is given

#### Scenario: An agent was never approved
- **GIVEN** an agent with a proposed version, or one that a person pushed but did not approve
- **WHEN** it claims a task
- **THEN** it gets the task, and the claim names no version of the agent

#### Scenario: An agent decides
- **WHEN** a caller with an agent's name approves or refuses, whatever its role
- **THEN** it is refused, and a comment from it is stored under its name

#### Scenario: A person refuses with an open comment
- **GIVEN** a version, and an open comment on it by the same person
- **WHEN** that person refuses it without words
- **THEN** it is refused, and without such a comment the refusal is not accepted

#### Scenario: A person settles what was said
- **WHEN** a person who may approve settles a comment
- **THEN** it gets a version that is superseded, with the same words if a person wrote it, and none of them if an agent did

#### Scenario: A source moves before the decision
- **GIVEN** a review that names a source at the version that was read
- **WHEN** the source gets a new version before the review is written
- **THEN** the review is refused, the source is named with both versions, and nothing is written

#### Scenario: A person decides about an older version later
- **GIVEN** an agent whose newest version a person approved or refused
- **WHEN** a person then decides about an older version
- **THEN** the newest one does not wait again in any inbox or outbox, and the next version does
