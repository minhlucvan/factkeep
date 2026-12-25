# Spec Delta

## ADDED Requirements

### Requirement: Git shows who wrote a version
The names of a writer SHALL be in the message of the Git commit, one to a line. A commit without them SHALL show the name of its Git author as the person, and never the address.

#### Scenario: A person looks with Git
- **WHEN** an agent writes a fact and a person runs `git log`
- **THEN** the message names the agent, and the note itself does not

#### Scenario: A person edits a note by hand
- **WHEN** they commit a changed note with Git
- **THEN** that version shows their Git name as the person
