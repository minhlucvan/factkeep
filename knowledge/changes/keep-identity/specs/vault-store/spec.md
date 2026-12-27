# Spec Delta

## ADDED Requirements

### Requirement: A vault keeps a move in Git
A move SHALL rename the note, and the message of its commit SHALL name both keys. The words of the note MUST stay byte for byte. If the note names its own key, only that line changes. The id MUST NOT stand in a note.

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
If the settings hold a date for it, a commit from that date on that renames a note without changing its content SHALL count as a move. If more than one note fits, it MUST NOT count. Without the date, nothing in the history SHALL mean something else than before.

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
