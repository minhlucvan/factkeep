# Spec Delta

## ADDED Requirements

### Requirement: Every version says who wrote it
A commit SHALL name its writer, as far as it is known: agent, model, session and person. Every version of that commit SHALL show the names as they were given. They are what the writer said, and MUST NOT be used as proof. If a writer gives no name, a store MAY name whom its storage knows.

#### Scenario: Two agents write one fact
- **GIVEN** a fact that one agent wrote and another changed
- **WHEN** someone reads its history
- **THEN** each version shows its own writer, and an earlier view shows the earlier one

#### Scenario: Another writer repeats the same fact
- **WHEN** a second agent writes what the latest version already says
- **THEN** there is no new version, and the first writer stays

#### Scenario: A name could be mistaken for something else
- **WHEN** a name is empty, too long, or holds a line break or a space at its end
- **THEN** the commit is refused and nothing is written
