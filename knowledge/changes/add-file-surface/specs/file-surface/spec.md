# Spec Delta

## Purpose

Facts as plain files that any agent, person or program can read, and that say themselves when a value should not be trusted.

## ADDED Requirements

### Requirement: Facts are written as plain files
A project SHALL be able to name a path, whose ending says the shape, and a scope. Factkeep SHALL write the facts of that scope there as Markdown, CSV or JSON, after each write through any way in and with one command. The same versions MUST always give the same bytes. Files MUST be made only from the store that the project names, and only from its latest facts.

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
- **WHEN** the store holds facts below `sys/`, or a value whose single name begins with `_`
- **THEN** no file shows them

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
- **WHEN** a note is changed without Factkeep
- **THEN** the index still names the older commit, and a check says that the surface is behind

### Requirement: Nothing of a person is lost
Factkeep MUST NOT overwrite or delete a file that it did not make or that was changed since, and MUST NOT write outside the project, through a symbolic link or into the store.

#### Scenario: Someone edits a made file
- **WHEN** a person changes a made file, and then a fact in it changes
- **THEN** the file keeps the edit and is named, and the other files are written

#### Scenario: A run is stopped halfway
- **WHEN** a run ends after some files were written, and then a fact in them changes
- **THEN** the next run writes them all, and calls none of them edited

#### Scenario: A path leads elsewhere
- **WHEN** a surface leads outside the project, into the notes of the store, to a hidden name or through a symbolic link
- **THEN** nothing is written there, and the reason is given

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
