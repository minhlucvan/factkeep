# Spec Delta

## ADDED Requirements

### Requirement: Every command that writes keeps reserved names free
`add`, `set`, `apply` and `mv` SHALL refuse a name of Factkeep's own that this version does not know, with and without `--dry-run`.

#### Scenario: A command uses a reserved name
- **WHEN** someone uses `_later` or a key below `sys/` in each of these commands, on a vault and on an SQLite file
- **THEN** each ends with 2, says what is reserved and what to do instead, and nothing is written

### Requirement: A vault with a folder sys can be used
Every command that reads SHALL treat facts in a folder `sys` like all others. A move that would have to write a fact in such a folder MUST be refused whole and name that fact.

#### Scenario: A vault already has a folder sys
- **GIVEN** a vault with a handwritten note `sys/notes/a` that rests on `spend`
- **WHEN** someone finds, gets, explains and checks facts, moves `spend`, and then corrects it
- **THEN** all but the move work, the move names the note and changes nothing, and the note is found stale after the correction
