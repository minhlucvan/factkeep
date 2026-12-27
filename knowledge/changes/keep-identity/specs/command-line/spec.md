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
