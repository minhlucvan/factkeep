# Spec Delta

## ADDED Requirements

### Requirement: A space and a person can be renamed
A person who may manage a space SHALL be able to rename it, with the title rule of the first space. A person SHALL be able to change their own name with their own key only; an agent or the login of a computer MUST be refused. A taken or unfit name MUST be refused. A rename SHALL move every key, owner reference and personal state row of the person in one step, keep key ids, and leave the author on old facts.

#### Scenario: The space is renamed
- **GIVEN** a space and a person who may manage it
- **WHEN** the person renames the space
- **THEN** `/v1/me` and `/v1/spaces` give the new name to everyone in it, a workspace made by hand has one too, and a title that the first space would not take is refused in those words

#### Scenario: Someone who may not manage renames no space
- **GIVEN** a person who may only read or work, and an agent
- **WHEN** each tries to rename the space
- **THEN** each is refused, and the name stays

#### Scenario: A person renames themselves
- **GIVEN** a person with keys, a computer login, an agent and another person in the space
- **WHEN** they rename themselves
- **THEN** `/v1/me`, `/v1/spaces`, `/v1/members`, the owners of the agents and the logins show the new name, every key of theirs has it, and a person who may only read can do the same for their own name

#### Scenario: Only the person changes their own name
- **GIVEN** the login of a computer and the key of an agent
- **WHEN** each tries to rename the person that they belong to
- **THEN** each is refused, and the name stays

#### Scenario: A name that is already taken is refused
- **GIVEN** another key in the workspace with a name, also one that ended, and a key with that name in another workspace
- **WHEN** a person tries to rename themselves to it
- **THEN** a name that another key here has is refused and nothing changes, a name that only another workspace has is free here, and the same name again changes nothing

#### Scenario: A name that does not fit is refused
- **WHEN** a person types a name that the first person would not take
- **THEN** it is refused in those words, and the name stays

#### Scenario: A rename keeps what the person had
- **GIVEN** a person with a favourite, a task put aside, a task taken for a day and what they saw
- **WHEN** they rename themselves
- **THEN** what they keep at hand and put aside is still theirs under the new name, and every row that named them, including what they saw, what they took for a day and when they were heard, has moved

#### Scenario: A rename keeps the old author in history
- **GIVEN** a page that a person wrote before they renamed themselves
- **WHEN** anyone reads its versions
- **THEN** the author is the name that stood on it when it was written

#### Scenario: The old key and session go on after a rename
- **GIVEN** a person with a key and a signed-in browser
- **WHEN** they rename themselves
- **THEN** both still work with the same key id, the browser's `/v1/me` gives the new name, and it still reads and writes
