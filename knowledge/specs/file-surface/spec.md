# file-surface Specification

## Purpose

Facts as plain files that any agent, person or program can read, and that say themselves when a value should not be trusted.

## Requirements

### Requirement: Facts are written as plain files
A project SHALL be able to name a path, whose ending says the shape, and a scope. Factkeep SHALL write the facts of that scope there as Markdown, CSV or JSON, after each write through any way in and with one command. The same versions MUST always give the same bytes. Files MUST be made only from the store that the project names, and only from its latest facts. An ending that has no shape MUST be refused with the list of those that have one.

#### Scenario: One scope in three shapes
- **GIVEN** a store with facts in two scopes, and three surfaces over one of them
- **WHEN** the files are made, twice
- **THEN** each shape holds every fact of that scope and none of the other, and the second time writes nothing

#### Scenario: A fact changes
- **WHEN** one fact is written through Factkeep
- **THEN** the files that show it or what rests on it are new, and no other file is touched but the index

#### Scenario: Time passes
- **GIVEN** a fact with a date to look again
- **WHEN** that date passes and the files are made again
- **THEN** no file changes, and the date is in them

#### Scenario: Another store is asked
- **WHEN** a fact is written to a store that the project does not name
- **THEN** no file is made or changed

#### Scenario: Two programs write at once
- **WHEN** several programs write facts at the same time
- **THEN** the files end up showing every one of those facts

#### Scenario: Our own facts
- **WHEN** the store holds facts below `sys/`
- **THEN** only a surface whose scope is there shows them

### Requirement: Programs can rely on the formats
JSON SHALL give each fact as one flat object with the names and meanings of the MCP tool `get`. The columns of CSV SHALL keep their names and order, and a new one MUST come after the last. The index SHALL carry the number of its format.

#### Scenario: The same names as an agent sees
- **WHEN** the same fact is read in a JSON file and with the MCP tool `get`
- **THEN** every field in the file has the same name and content in the answer

#### Scenario: A value with a unit
- **WHEN** a value holds only a number and a unit
- **THEN** they stand in the columns `value` and `unit`, and any other object or list is JSON text in one cell

#### Scenario: A newer index
- **WHEN** the index has a format that this version does not know
- **THEN** no file is touched, and the answer says to update Factkeep

### Requirement: A file says what not to trust
Each value SHALL stand beside its status, its version and its source. A value that is stale, disputed or only proposed MUST be marked so in the file itself, and a retired one MUST NOT look current.

#### Scenario: A source changes
- **GIVEN** a file with a fact that rests on a price
- **WHEN** the price changes
- **THEN** the line of that fact says that it is stale and because of what

#### Scenario: A change far below
- **GIVEN** a fact in one surface that rests, two steps down, on a price in another
- **WHEN** the price changes
- **THEN** both files are new, and the line of the fact says that it is stale

#### Scenario: Every reason not to trust a value
- **WHEN** facts are disputed, proposed, wrong, superseded, without a source, or cannot be read
- **THEN** one line of each shape holds the key of each and the reason, and none of them looks accepted

#### Scenario: A file is behind
- **WHEN** a note is changed without Factkeep, also one that a shown fact only rests on, or a made file is gone
- **THEN** a check compares the files with the facts and names what is behind, and `build` puts it right

### Requirement: Nothing of a person is lost
Factkeep MUST NOT overwrite or delete a file that it did not make or that was changed since, and MUST NOT write outside the project, through a symbolic link, or where the store would read the file.

#### Scenario: Someone edits a made file
- **WHEN** a person changes a made file, and then a fact in it changes
- **THEN** the file keeps the edit and is named, and the other files are written

#### Scenario: A run is stopped halfway
- **WHEN** a run ends after some files were written, and then a fact in them changes
- **THEN** the next run writes them all, and calls none of them edited

#### Scenario: A path leads elsewhere
- **WHEN** a surface leads outside the project, with Markdown into the notes of the store, to a hidden name or through a symbolic link
- **THEN** nothing is written there, and the reason is given

#### Scenario: Tables inside a vault
- **GIVEN** a vault that is the whole project folder, with a CSV and a JSON surface in it
- **WHEN** facts are written
- **THEN** the files are made, and they, the index and the lock change nothing for the vault: no note, no finding, no refusal, and no commit of ours holds them

#### Scenario: The index is broken or missing
- **WHEN** the index is gone or cannot be read, and a made file was edited
- **THEN** the edited file is kept and named, and a file that is right already is taken over

#### Scenario: Two branches are merged
- **GIVEN** two branches that each changed facts and made the files
- **WHEN** they are merged with a conflict in the index, and `build` is run
- **THEN** the files show the merged facts, and none counts as edited

#### Scenario: A page is no longer needed
- **WHEN** a page has no facts any more, or a surface is taken out of the project file
- **THEN** the page is deleted if it is as we made it, and the files of the lost surface stay and are named

#### Scenario: The files cannot be written
- **WHEN** the folder cannot be written
- **THEN** the facts are stored all the same, and the command says which files are behind

### Requirement: Text stays data in a file
Text from a fact MUST NOT become a heading, a link, a second line of facts or a formula in a made file.

#### Scenario: A value looks like code
- **WHEN** a value begins with `=` or holds Markdown
- **THEN** a spreadsheet and a Markdown reader show it as plain words
