# Spec Delta

## MODIFIED Requirements

### Requirement: An approved proposal is not waiting
A review SHALL NOT list a proposed fact as waiting for a decision when its latest decision approves exactly that version, or a mandate accepted exactly that version and no person refused it. Its other reasons SHALL still be given.

#### Scenario: A proposal was approved
- **GIVEN** a proposed artifact whose decision approves version 1
- **WHEN** the facts are reviewed at version 1, and again at version 2
- **THEN** the artifact is listed as waiting for a decision only the second time

#### Scenario: A mandate accepted the version
- **GIVEN** a proposed fact whose version 1 a mandate accepted
- **WHEN** someone reviews, and again after an agent writes a version 2 that no mandate covers
- **THEN** the first list does not name the fact as proposed, and the second does
