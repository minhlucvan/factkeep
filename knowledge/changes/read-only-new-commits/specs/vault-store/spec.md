# Spec Delta

## ADDED Requirements

### Requirement: An open store reads only what is new
A store that stays open SHALL read only the commits that came after the last one it has read, whoever made them. Its answers MUST be those of a store that was opened just now. If the history was rewritten, it SHALL read all of it again.

#### Scenario: A long history is not read again
- **GIVEN** an open store that has read its history
- **WHEN** it commits a fact and reads it back
- **THEN** it does not read the old commits again

#### Scenario: People use Git beside an open store
- **GIVEN** a store that stays open
- **WHEN** people commit, amend, reset, merge, switch branches and change the settings, and the store commits in between
- **THEN** after each step it gives the same facts, versions and dates as a store that was opened just now
