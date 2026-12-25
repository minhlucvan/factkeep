# Spec Delta

## ADDED Requirements

### Requirement: Two versions stand side by side
A person SHALL be able to choose any earlier version of an artifact and see it beside the one they read, with each changed part on the same height in both.

#### Scenario: A person compares two versions
- **GIVEN** a document of which one paragraph changed, one is new and one is gone
- **WHEN** a person puts the versions side by side
- **THEN** the old text is on one side and the new one on the other, and the new and the gone paragraph have an empty place beside them
