# Spec Delta

## ADDED Requirements

### Requirement: A new vault follows renames
`factkeep init` SHALL set `follow_renames_from` to the day of today in a new vault, and MUST name the file that it makes for it. In a folder that already holds something, it MUST NOT make or change that file.

#### Scenario: A new vault is started
- **WHEN** someone runs `init` for a vault in an empty folder, adds a fact, renames its note by hand and commits
- **THEN** it is the same fact at the new key, with its version

#### Scenario: Notes are there already
- **WHEN** someone runs `init` for a folder that holds notes
- **THEN** no file is made in that folder and none changes, and a rename by hand counts as before

## MODIFIED Requirements

### Requirement: A vault with a folder sys can be used
Every command that reads SHALL treat facts in a folder `sys` like all others. A move MUST NOT write a fact in such a folder that rests on what moves. Before, such a move was refused whole, because it wrote every fact above it. Now a link stays right after a move, so nothing above it is written.

#### Scenario: A vault already has a folder sys
- **GIVEN** a vault with a handwritten note `sys/notes/a` that rests on `spend`
- **WHEN** someone finds, gets, explains and checks facts, moves `spend`, and then corrects it
- **THEN** all of it works, the file of the note is the same byte for byte and the commit of the move does not name it, and the note is found stale only after the correction
