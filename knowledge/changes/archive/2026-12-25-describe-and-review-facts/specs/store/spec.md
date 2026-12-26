# Spec Delta

## ADDED Requirements

### Requirement: Everything an author wrote comes back
A store SHALL return the value, text, evidence, dates and links of a fact exactly as they were written.

#### Scenario: A fact uses every field
- **GIVEN** a fact with a nested value, text in several scripts, two pieces of evidence and every date
- **WHEN** an agent commits it and reads it again
- **THEN** nothing has changed

### Requirement: Writing the same fact again changes nothing
A write that repeats the latest version exactly MUST NOT add a version. Its author SHALL get the version that is already there. If a whole commit repeats what is there, the store MUST NOT make a commit.

#### Scenario: The same fact is written again
- **GIVEN** `pace` rests on version 1 of `spend`
- **WHEN** an agent works `spend` out again, gets the same result and commits it
- **THEN** `spend` stays at version 1, so `pace` does not become stale

#### Scenario: Only one fact in a commit has changed
- **WHEN** a commit repeats `spend` and changes `pace`
- **THEN** only `pace` gets a new version
