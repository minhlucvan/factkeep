# Spec Delta

## Purpose

Agent changes to a canvas wait outside the accepted canvas as proposals, so that a person can accept, reject or undo them without a silent write.

## ADDED Requirements

### Requirement: A proposal is not a canvas version
A proposal SHALL be a record of changes for a canvas, naming the canvas key, the version it saw, its operations, its author and its status. It MUST NOT be part of the accepted canvas version: a pending, rejected or accepted proposal MUST NOT leave unaccepted content in the newest accepted version, and an agent's direct write of a canvas MUST be refused.

#### Scenario: An agent proposes changes
- **GIVEN** a canvas at version 2
- **WHEN** an agent proposes a new sticky
- **THEN** the proposal waits based on version 2, and the newest canvas version is still version 2 without the sticky

#### Scenario: An agent writes the canvas directly
- **WHEN** an agent with the role to work writes or pushes a canvas version
- **THEN** it is refused, the canvas is unchanged, and the agent is told to propose the change

#### Scenario: A pending proposal is read
- **WHEN** a reader who may read the canvas opens it
- **THEN** the pending proposal is shown separately from the accepted elements; a key of another space sees nothing

#### Scenario: A proposal makes no version by itself
- **WHEN** a proposal is made or rejected
- **THEN** the canvas has no new version

### Requirement: Only a person accepts or rejects a proposal
Only a person who may work SHALL accept or reject a canvas proposal. An agent, a reader and a mandate MUST NOT accept one, and a canvas proposal MUST NOT be applied without a person's yes in this change. A person who accepts or rejects SHALL be named with the proposal and the agent that made it.

#### Scenario: An agent tries to accept
- **WHEN** an agent accepts or rejects a proposal
- **THEN** it is refused, and the answer says that a person decides

#### Scenario: A reader tries to accept
- **WHEN** a person who may only read accepts or rejects a proposal
- **THEN** it is refused, and nothing is stored

#### Scenario: A person accepts
- **WHEN** a person who may work accepts a proposal
- **THEN** one new canvas version applies it, naming the proposal, the agent and the person

#### Scenario: A mandate covers the agent
- **GIVEN** a mandate that covers the agent's edits to the canvas
- **WHEN** the agent proposes a change
- **THEN** the proposal still waits for a person, and no canvas version is written until a person accepts

#### Scenario: A person rejects
- **WHEN** a person who may work rejects a proposal
- **THEN** the proposal is marked rejected, the canvas is unchanged, and no version is added

### Requirement: A proposal applies to the version it saw
An accepted proposal SHALL apply to the version it saw. If the canvas has moved, accepting MUST be refused with both versions named and MUST NOT rebase or overwrite the newer version; the proposal can be rejected or made again against the current version. All operations of one accept MUST be written as one version or none.

#### Scenario: The canvas moved
- **GIVEN** a proposal based on version 1 and a canvas at version 2
- **WHEN** a person accepts the proposal
- **THEN** it is refused with version 1 and version 2 named, version 2 is unchanged, and the proposal can be rejected or made again

#### Scenario: One operation does not fit
- **WHEN** one of several operations of a proposal cannot be applied
- **THEN** no new version is written, and the answer names the operation and the reason

#### Scenario: The proposal is accepted on its base
- **WHEN** a proposal is based on the current version and a person accepts it
- **THEN** one new version holds every operation of the proposal

### Requirement: An accepted proposal is one version and can be undone
An accepted proposal SHALL make one new canvas version, and undo SHALL make a further version that restores the earlier content. Old versions MUST stay, and rejecting or undoing MUST NOT erase what was accepted.

#### Scenario: Undo an accepted change
- **WHEN** a person who may work undoes an accepted proposal
- **THEN** a further version restores the canvas as it was before the accepted version, and the accepted version is still in the history

#### Scenario: A reader tries to undo
- **WHEN** a person who may only read tries to undo an accepted change
- **THEN** it is refused, and the canvas is unchanged

#### Scenario: One accept is one version
- **WHEN** a person accepts a proposal with five operations
- **THEN** exactly one new version holds all five, and no earlier version is changed
