# Spec Delta

## MODIFIED Requirements

### Requirement: The file keeps every move
The file SHALL refuse to change or remove a stored entry, whichever tool asks. A file of an earlier format SHALL be brought to the new one when it is opened, whole or not at all, and MUST keep every stored row as it was. A program that does not know the format MUST refuse the file.

#### Scenario: The program is killed during a move
- **WHEN** it is killed at any moment of a commit that moves a page with others below it and writes one
- **THEN** the file has both or neither

#### Scenario: Another tool changes a move
- **WHEN** a tool changes, removes or replaces a move, or adds one that does not fit
- **THEN** the file refuses each

#### Scenario: A file of the earlier format is opened
- **GIVEN** a file that an earlier program wrote, and two programs that open it at once
- **WHEN** one of them is killed at any moment
- **THEN** the file has the old format or the new one, every row is the same byte for byte, and the other program works

#### Scenario: An earlier program opens the new file
- **WHEN** a program that knows only the earlier format opens it
- **THEN** it refuses, says to update, and the file is unchanged
