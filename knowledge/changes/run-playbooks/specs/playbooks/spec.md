# Spec Delta

## ADDED Requirements

### Requirement: A playbook is whole
A playbook SHALL have a title, words for when to use it, a person as its owner, the kinds of artifacts it works on, and steps that each say what done looks like. A missing or wrong part MUST be refused by name before anything is written. It SHALL lie in a `playbooks` folder of its scope.

#### Scenario: Someone proposes a playbook
- **WHEN** an agent hands in a playbook with all its parts
- **THEN** it is kept as a proposal, and waits for a person

#### Scenario: A step does not say when it is done
- **WHEN** someone hands in a playbook with a step whose `done_when` is empty
- **THEN** it is refused, and the error names the step and `done_when`

#### Scenario: Nobody looks after it
- **WHEN** someone hands in a playbook without an owner, or with an agent as its owner
- **THEN** it is refused, and the error asks for a person

#### Scenario: Steps wait for each other
- **WHEN** the steps of a playbook come after each other in a circle, or name a step or a kind of artifact that it does not have
- **THEN** it is refused, and the error names them

### Requirement: Where it lies is where it applies
A playbook SHALL apply in its scope and in all below it. If several scopes have one with the same name, the nearest that is approved SHALL be used.

#### Scenario: A company playbook is used in a project
- **GIVEN** an approved playbook of the workspace
- **WHEN** someone starts it in `sales/blue-cafe`
- **THEN** the run uses it

#### Scenario: A project has its own
- **GIVEN** the same name, approved for the workspace and for `sales`
- **WHEN** someone starts it in `sales/blue-cafe`, and another in `app`
- **THEN** the first run uses the one of `sales`, and the second the one of the workspace

#### Scenario: It belongs elsewhere
- **GIVEN** a playbook that only `sales` has
- **WHEN** someone starts it in `app`
- **THEN** no run is made, and the error says where it applies

### Requirement: The record is about the process
Everyone who may read SHALL see for a playbook how many runs kept every step, how many skipped one or were stopped, and for each step how many noes it got and how long it waited for a decision. Nobody can write these numbers. They MUST NOT say that an artifact is good.

#### Scenario: Runs have ended
- **GIVEN** three runs: one kept every step, one had a step skipped, and one was stopped
- **WHEN** someone looks at the playbook
- **THEN** it says one, one and one, and says so also after the server starts again

#### Scenario: A step is often refused
- **GIVEN** a step whose result a person refused twice and then approved
- **WHEN** someone looks at the playbook
- **THEN** that step shows two noes, and the others none

#### Scenario: A person takes a decision back
- **GIVEN** the same step
- **WHEN** a person approves a version that they had refused
- **THEN** that no is no longer counted
