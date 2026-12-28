# Spec Delta

## Purpose

What the connector for Claude sessions takes from the sessions of a person, so that their decisions become facts and the rest of their work stays theirs.

## ADDED Requirements

### Requirement: Only named projects are read
The connector SHALL read only the projects that its settings name. Without a name it MUST read nothing, and its source MUST be private.

#### Scenario: No project is named
- **GIVEN** a computer with sessions of two invented projects
- **WHEN** a source for sessions names none
- **THEN** it is refused, and the message lists no project

#### Scenario: One project is named
- **WHEN** the source names one of the two
- **THEN** no item comes from the other

#### Scenario: It is not marked private
- **WHEN** someone hands in a source for sessions that is not private
- **THEN** it is refused

### Requirement: Only the conversation is taken
An item SHALL be one message, with its session, its time and whether a person or an agent wrote it. What tools gave back, what the model thought, and the sessions of subagents MUST NOT become items.

#### Scenario: A session with a tool
- **GIVEN** a session where a person asks, a tool returns a file, and the agent answers
- **WHEN** the session is read
- **THEN** there are two items, and the text of the file is in neither

#### Scenario: A message that no person typed
- **GIVEN** a message in the place of a person that a program put there
- **WHEN** the session is read
- **THEN** no item says that a person wrote it

### Requirement: The word of an agent is no evidence
A fact that quotes an agent SHALL say so where a person approves it. A reader MUST NOT present the words of an agent as those of a person. A mandate of this source MUST accept only facts that quote a person.

#### Scenario: A decision and a claim
- **GIVEN** a person who wrote "we use SQLite" and an agent that wrote "all tests pass"
- **WHEN** a reader proposes both
- **THEN** the first shows a person as its origin, and the second an agent

#### Scenario: A mandate meets both
- **GIVEN** a source for sessions with a mandate, and the same two proposals
- **WHEN** they are handed in
- **THEN** the decision of the person is accepted, and the claim of the agent waits

### Requirement: A session that still runs can be read
The connector SHALL take whole lines only, and go on from there in the next round. It MUST NOT change or lock a file of a session.

#### Scenario: Half a line
- **GIVEN** a session whose last line is only half written
- **WHEN** it is read, then the line is finished, and it is read again
- **THEN** the message comes once, and whole

### Requirement: An unknown form is not guessed
The files of the sessions belong to another program, which can change them. A line that the connector does not know SHALL be counted and left out. If it finds no message that it knows in a file with lines, the round MUST fail and say that the form is unknown.

#### Scenario: A new kind of line
- **WHEN** a session holds one line of a kind that the connector does not know
- **THEN** the other messages come, and the round says that one line was left out

#### Scenario: Everything is different
- **WHEN** no line of a session can be read as a message
- **THEN** the round fails with the reason, and the bookmark stays
