# Spec Delta

## MODIFIED Requirements

### Requirement: A vault keeps a move in Git
A page SHALL be the note `teas.md`, and what stands below it SHALL lie in the folder `teas/` beside it. Either MAY be missing. A move SHALL rename both at once, and the message of its commit SHALL name both keys once. The words of each note MUST stay byte for byte. If a note names its own key, only that line changes. An id MUST NOT stand in a note. What is not ours in the folder SHALL go along unchanged. A page without words and with nothing below it SHALL be kept by an empty file `.gitkeep` in its folder.

#### Scenario: A page with a folder beside it moves
- **GIVEN** `teas.md`, and in `teas/` two notes, one that names its key, and a picture that is no fact
- **WHEN** it moves
- **THEN** the note has its new name, all three stand in the folder beside it, only the line with the key differs, and the commit has one line about the move

#### Scenario: Something lies in the new place
- **WHEN** a file that nobody committed lies where a note would go
- **THEN** the move is refused and names the file, and nothing on the disk has changed

#### Scenario: The move is cut short
- **WHEN** the program is killed at any moment of it
- **THEN** the next start finds the folder in one place, whole, with nothing lost

#### Scenario: A page without words
- **WHEN** someone makes a page `teas` and writes nothing, or moves the last page out of `teas/`
- **THEN** the page is there with its id, also in a fresh copy of the repository. The first word written there makes `teas.md` with version 1

#### Scenario: A page goes into the trash
- **WHEN** someone puts `teas` into the trash and brings it back
- **THEN** in between neither `teas.md` nor `teas/` is there, and afterwards each file is back byte for byte. If `teas/` holds a file that Git does not have, the first is refused and names it

#### Scenario: An older program opens the vault
- **GIVEN** a vault in which a page with others below it has moved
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
If the settings hold a date for it, a commit from that date on that renames a note without changing its content SHALL count as a move. If all that a folder held stands so in one new folder, nothing is left, and the note beside it went along, it SHALL be one move of the page. A page that has something below it MUST NOT move or go away because of its note alone. If more than one note fits, it MUST NOT count. Without the date, nothing in the history SHALL mean something else than before.

#### Scenario: A person renames a page and its folder
- **WHEN** they rename `teas` to `drinks` and commit
- **THEN** there is one entry, and every page keeps its id

#### Scenario: Only the note is deleted or renamed
- **GIVEN** `teas.md`, and `teas/green.md` with a yes
- **WHEN** a person deletes `teas.md`, or renames it to `drinks.md`, and commits
- **THEN** the page `teas` stays with its id and its rights, and has no words now. Its earlier versions can be read, `teas/green` keeps its yes, and `drinks` is a new page. `check` names the case

#### Scenario: Only the folder is deleted or renamed
- **WHEN** a person deletes `teas/`, or renames it to `drinks/`, and leaves `teas.md`
- **THEN** the page `teas` stays as it was. The notes below it are gone, or each has moved by itself and keeps its id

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
