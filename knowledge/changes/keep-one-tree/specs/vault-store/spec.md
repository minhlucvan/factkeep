# Spec Delta

## MODIFIED Requirements

### Requirement: A vault keeps a move in Git
A move SHALL rename the note or the folder, and the message of its commit SHALL name both keys once. The words of each note MUST stay byte for byte. If a note names its own key, only that line changes. An id MUST NOT stand in a note. What is not ours in a folder SHALL go along unchanged.

#### Scenario: A folder of a person moves
- **GIVEN** a folder with two notes, one that names its key, and a picture that is no fact
- **WHEN** it moves
- **THEN** all three stand in the new folder, only the line with the key differs, and the commit has one line about the move

#### Scenario: Something lies in the new place
- **WHEN** a file that nobody committed lies where a note would go
- **THEN** the move is refused and names the file, and nothing on the disk has changed

#### Scenario: The move is cut short
- **WHEN** the program is killed at any moment of it
- **THEN** the next start finds the folder in one place, whole, with nothing lost

#### Scenario: A folder without a page
- **WHEN** someone makes an empty folder in a vault
- **THEN** it is refused, and the message says that a folder begins with its first page

#### Scenario: An older program opens the vault
- **GIVEN** a vault in which a folder has moved
- **WHEN** a program that does not know such a line opens it
- **THEN** it stops with a message about its settings, and no page counts as new

#### Scenario: A note moves
- **GIVEN** a note with fields of its own and Windows line endings, and other files with changes
- **WHEN** someone moves it
- **THEN** Git shows a rename without a change, the message names both keys, the version is the same, and the other files are as before

#### Scenario: The title is the name of the file
- **GIVEN** a note without a title of its own
- **WHEN** it moves to a key with another last part
- **THEN** it has one more version, because its title is another one, and the answer says so

#### Scenario: Someone writes the line by hand
- **WHEN** a commit names a move that its files do not show
- **THEN** it is no move, and `check` names the commit

### Requirement: A note renamed by hand is recognized if the folder asks for it
If the settings hold a date for it, a commit from that date on that renames a note without changing its content SHALL count as a move. If all that a folder held stands so in one new folder and nothing is left, it SHALL be one move of the folder. If more than one note fits, it MUST NOT count. Without the date, nothing in the history SHALL mean something else than before.

#### Scenario: A person renames a folder
- **WHEN** they rename `teas` to `drinks` and commit
- **THEN** there is one entry, and every page keeps its id

#### Scenario: A person renames most of a folder
- **WHEN** one note stays in `teas` and the others go to `drinks`
- **THEN** each of the others has an entry of its own, and `teas` stays what it was

#### Scenario: A person renames a note
- **GIVEN** a folder with the date set
- **WHEN** a person renames one note in the file browser and commits it
- **THEN** it is the same fact with its versions, and links to it are sound

#### Scenario: Two notes have the same content
- **WHEN** one commit renames two notes that hold the same bytes
- **THEN** neither counts as moved, and `check` names them

#### Scenario: A vault that never asked for it
- **GIVEN** a vault with old renames, deleted notes and links, and no date
- **WHEN** the new program reads it
- **THEN** every key, version, date and link is as the earlier program gives them, and no file changed
