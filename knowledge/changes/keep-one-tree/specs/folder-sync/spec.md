# Spec Delta

## MODIFIED Requirements

### Requirement: A renamed file is the same page
If exactly one file is gone and exactly one new path has the bytes that both sides had last, a round SHALL move the page. If a folder is gone and all that it held stands so in one new folder, it SHALL move the folder with one entry. In every other case it MUST do what it does for a file that is gone and one that is new, and say that it could not tell. A move SHALL count in the limits for many changes, with all that is below it. The login of a folder has the rights of any other login, and a refused move MUST NOT put anything into the trash.

#### Scenario: A person renames a file
- **WHEN** they rename a file of a page with a yes and a comment, in an ordinary place
- **THEN** the page has the new address, its yes and its comment

#### Scenario: A person renames a folder
- **WHEN** they rename a folder with 300 files
- **THEN** there is one entry, and the brake counted 300

#### Scenario: Two files fit
- **WHEN** two files with the same bytes are gone and two such files are new
- **THEN** nothing is guessed, and the round names them

#### Scenario: A file goes among the rules
- **WHEN** a file is moved into a place with power, and the login of the folder may not approve
- **THEN** the server refuses it, nothing goes into the trash because of it, and the round says that a person can move the page

#### Scenario: The program is killed during a rename
- **WHEN** it is killed at any call of such a round
- **THEN** the next round ends in the same state as one that was never killed

#### Scenario: The file was renamed and changed
- **WHEN** a file has another path and other bytes
- **THEN** the old page goes to the trash and there is a new one, and the round says that it could not tell

#### Scenario: A file is moved among the rules
- **GIVEN** a file with a yes outside the handbook
- **WHEN** a person moves it into the part that goes to the handbook
- **THEN** the page moves, waits for a new yes, and no agent works by it before
