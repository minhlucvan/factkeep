# Spec Delta

## ADDED Requirements

### Requirement: A write that was cut short is taken back
If a program ends in the middle of a write to a vault, the next one SHALL bring each note that nobody touched since back to its last commit, unless Git had already made the new commit. It MUST NOT change a note that someone edited after that.

#### Scenario: The program is killed while it writes
- **WHEN** the program is killed at any moment of a write, and the vault is used again
- **THEN** the store holds the whole commit or nothing of it, no file of the write is left, and the next write works

#### Scenario: Someone changed a note after the kill
- **GIVEN** a program that was killed in the middle of a write
- **WHEN** a person edits one of its notes before the vault is used again
- **THEN** their edit stays
