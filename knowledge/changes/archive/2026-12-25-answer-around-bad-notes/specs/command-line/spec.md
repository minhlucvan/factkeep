# Spec Delta

## MODIFIED Requirements

### Requirement: The exit code tells the outcome
The command SHALL end with 0 when it did its work, 1 when `check` found something to fix, and 2 when it could not do what was asked.

#### Scenario: A script checks the facts
- **WHEN** `check` runs on facts that need nothing, on a proposed fact, and on a store that cannot be opened
- **THEN** it ends with 0, 1 and 2

#### Scenario: A note cannot be read
- **GIVEN** a vault where one note has a mistake that stops its fact from being read
- **WHEN** `check` runs
- **THEN** it lists every note to fix, reviews the facts that can be read, and ends with 1
