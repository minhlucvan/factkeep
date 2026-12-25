# Spec Delta

## ADDED Requirements

### Requirement: An approved proposal is not waiting
A review SHALL NOT list a proposed fact as waiting for a decision when its latest decision approves exactly that version. Its other reasons SHALL still be given.

#### Scenario: A proposal was approved
- **GIVEN** a proposed artifact whose decision approves version 1
- **WHEN** the facts are reviewed at version 1, and again at version 2
- **THEN** the artifact is listed as waiting for a decision only the second time
