# Spec Delta

## ADDED Requirements

### Requirement: An empty check does not look clean
A check SHALL say how many facts it looked at in its scope and view. If there were none, it MUST say so, and MUST NOT say that nothing needs attention.

#### Scenario: There is nothing to check
- **GIVEN** a store without facts, a scope without facts, or a past view before the first fact
- **WHEN** a person, a script or an agent asks for a check
- **THEN** the answer says that there are no facts there, and it is not an error

#### Scenario: Sound facts are checked
- **WHEN** a check finds nothing wrong with the facts in its scope
- **THEN** it says that nothing needs attention, and a script can read how many facts it looked at
