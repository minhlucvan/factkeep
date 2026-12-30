# Spec Delta

## ADDED Requirements

### Requirement: The files say the same as the app
`space get` SHALL write kinds, views, rules and mandates as files, as far as the reader may read them. Reading a file that nobody changed MUST give no change.

#### Scenario: There and back
- **WHEN** an agent gets a space and hands it in unchanged
- **THEN** nothing is stored, and the answer says that nothing is different

#### Scenario: Changed in the app
- **GIVEN** a person renamed a property in the app
- **WHEN** an agent gets the space again
- **THEN** the new name stands in the file, and the comments in it are still there

#### Scenario: What the agent may not read
- **WHEN** there is a kind in a place that the agent may not read
- **THEN** it is neither in the files nor named in any answer

#### Scenario: Something closed inside a kind that the agent may read
- **GIVEN** a kind with a sum over pages of a kind that the agent may not read
- **WHEN** the agent gets the space, changes another property and hands it in
- **THEN** the file says "something here is closed to you" in that place, in the same words for a kind, a person and an agent
- **AND** the sum is stored as it was

#### Scenario: Somebody edits the closed line
- **WHEN** an agent changes the line that is closed to it, or takes it out
- **THEN** the hand-in is refused with the file and the line, the closed part is neither changed nor deleted, and the answer does not say what it is

#### Scenario: Comments of another agent
- **GIVEN** an agent wrote comments into its folder and handed in
- **WHEN** another agent gets the space for the first time
- **THEN** the files say the same without these comments, and the first folder still has them

### Requirement: One hand-in is one change
A hand-in SHALL be stored as one commit, and nothing of it MUST count before a person who may approve all of it says yes to exactly this commit.

#### Scenario: One part does not fit
- **WHEN** a hand-in has a good kind and a view that names a missing property
- **THEN** nothing is stored, and the answer names the file and the line

#### Scenario: The yes
- **WHEN** a person says yes
- **THEN** the kind, the view and the rule count from the same moment

#### Scenario: Only a part is theirs
- **WHEN** the person may approve views and not kinds
- **THEN** they cannot say yes to it, and it says who can

#### Scenario: A mandate among it
- **WHEN** a hand-in holds a mandate
- **THEN** the yes to the change does not give it, and it asks by itself

### Requirement: A person reads what will be different
The question for the yes SHALL say in plain words what is new, what changes and what goes, and SHALL name each rule and each page that no longer fits. It MUST NOT ask a person to read a file.

#### Scenario: Pages that no longer fit
- **WHEN** a choice is taken off that 12 pages have
- **THEN** the question says so before the yes, and leads to those that the person may read

### Requirement: It can be tried without any effect
`space try` MUST work on a copy, and MUST NOT write to the space, make a task, tell anybody or start an agent.

#### Scenario: A rule in the copy
- **WHEN** a value changes in the copy and a new rule fires
- **THEN** the answer says what it would have done, and there is no task in the space

### Requirement: Neither side overwrites the other
A hand-in SHALL be compared with the versions that it was got from.

#### Scenario: Both changed the same line
- **WHEN** a person changed a limit in the app and an agent changes the same limit in the file
- **THEN** the hand-in is refused, and shows both

#### Scenario: Different lines
- **WHEN** they changed different properties
- **THEN** both are kept

### Requirement: It can be taken back as a whole
A person who may approve it SHALL be able to take back an approved change as one. This MUST be a new version, and MUST NOT take away what stands in a page.

#### Scenario: Back
- **GIVEN** a change that added a property, and two pages where people filled it
- **WHEN** a person takes the change back
- **THEN** they are told of the two pages first, the property is gone from the kind, and the values still stand in the pages

### Requirement: No keys in the files
A hand-in with something that looks like a key or a password MUST be refused without showing it.

#### Scenario: A key in a script
- **WHEN** a file holds a key of a known service
- **THEN** it is refused with the name of the file, and the key is in no answer and no log
