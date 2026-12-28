# Spec Delta

## ADDED Requirements

### Requirement: A tip is whole
A tip SHALL say when it applies, what to do, why it works and what would end it. A missing or empty part MUST be refused by name. It SHALL lie in a `tips` folder of its scope.

#### Scenario: An agent writes down what it learned
- **WHEN** an agent pushes a tip with all its parts
- **THEN** it is kept as a proposal, and says which task it comes from

#### Scenario: A part has no words
- **WHEN** someone writes a tip whose `ends_if` is empty
- **THEN** it is refused, and the error names `ends_if`

#### Scenario: Someone writes the old name
- **WHEN** someone writes a value under the name `_playbook`, which a tip had before
- **THEN** it is refused, and the error says that it is a tip now and what to write. One that is there already is read as any other data

### Requirement: An agent has its own vault
What an agent wrote and no person decided about SHALL be given to every instance of that agent, and MUST NOT be given to another agent. What a person approved SHALL be given to every agent, in the approved version. Anyone who may read SHALL be able to look up both.

#### Scenario: An agent comes back
- **GIVEN** an agent whose first instance wrote a tip in its last task
- **WHEN** another instance of it claims a task in that scope
- **THEN** the tip comes with the task, marked as not approved

#### Scenario: Another agent works in the same scope
- **GIVEN** the same tip
- **WHEN** another agent claims a task there
- **THEN** it does not get the tip, and gets it after a person approved it

#### Scenario: A better version waits
- **GIVEN** an approved tip, and a newer version that its writer proposed
- **WHEN** the writer and another agent each claim a task
- **THEN** the writer gets the new version, and the other one the approved version

### Requirement: What fits comes with the task
A claim SHALL give at most five tips, from the scope of the task and the scopes above it: proven ones first, then by the words they share with the task, then by their record. The task SHALL keep which ones were given.

#### Scenario: Many tips fit
- **GIVEN** seven tips in the scope of a task, two of them approved
- **WHEN** their writer claims the task
- **THEN** it gets five, the two approved ones first, and is told that there are more

#### Scenario: A tip belongs elsewhere
- **GIVEN** a tip in the scope `reports`
- **WHEN** an agent claims a task with the scope `prices`
- **THEN** it does not get the tip

### Requirement: A result says what it used
A push SHALL be able to name the tips that were used, at the versions the agent had. A task MAY demand one: then it MUST NOT end without one that was used or newly written.

#### Scenario: A task demands a tip
- **GIVEN** a task that demands a tip
- **WHEN** its agent ends it and names none
- **THEN** nothing is written, and the error says to name one or to write one

#### Scenario: An agent names what it never had
- **WHEN** a push names a tip that does not exist, or a version that does not
- **THEN** it is refused, and nothing is written

### Requirement: The record comes from decisions
The record of a tip SHALL count the tasks that used it and whose results a person approved or refused. Nobody can write it. It MUST be shown with its count wherever the tip is given.

#### Scenario: A result is approved
- **GIVEN** a task that used a tip
- **WHEN** a person approves its result
- **THEN** the record says one more that helped, and says so also after the server starts again

#### Scenario: Nobody decided yet
- **WHEN** an agent says that a tip helped, and no person decided about the result
- **THEN** the record does not change

#### Scenario: A person changes their mind
- **GIVEN** an approved result of a task that used a tip
- **WHEN** the person takes the approval back
- **THEN** the record no longer counts it as a help

### Requirement: What does not help fades
A tip that a person refused, or whose last five judged uses all did not help, MUST NOT be given with a task. It SHALL stay readable with the reason. A person SHALL be able to bring it back by approving it.

#### Scenario: Five in a row
- **GIVEN** a tip whose last five judged results were refused
- **WHEN** its writer claims a task in its scope
- **THEN** it does not get the tip, and the list of tips says why

#### Scenario: A tip was wrong
- **GIVEN** three results of tasks that used version 1 of a tip
- **WHEN** a person refuses version 1
- **THEN** all three are listed for review with that reason, and none is changed
