# Spec Delta

## Purpose

Facts as plain files that any agent, person or program can read, and that say themselves when a value should not be trusted.

## ADDED Requirements

### Requirement: Facts are written as plain files
A project SHALL be able to name a scope, a shape and a path. Factkeep SHALL write the facts of that scope there as Markdown, CSV or JSON. The same versions MUST always give the same bytes.

#### Scenario: One scope in three shapes
- **GIVEN** a store with facts in two scopes, and three surfaces over one of them
- **WHEN** the files are made, twice
- **THEN** each shape holds every fact of that scope and none of the other, and the second time writes nothing

#### Scenario: A fact changes
- **WHEN** one fact is written through Factkeep
- **THEN** the files that show it or what rests on it are new, and no other file is touched but the index

### Requirement: A file says what not to trust
Each value SHALL stand beside its status, its version and its source. A value that is stale, disputed or only proposed MUST be marked so in the file itself, and a retired one MUST NOT look current.

#### Scenario: A source changes
- **GIVEN** a file with a fact that rests on a price
- **WHEN** the price changes
- **THEN** the line of that fact says that it is stale and because of what

#### Scenario: A file is behind
- **WHEN** a note is changed without Factkeep
- **THEN** the index still names the older commit, and a check says that the surface is behind

### Requirement: Nothing of a person is lost
Factkeep MUST NOT overwrite or delete a file that it did not make or that was changed since, and MUST NOT write outside the project, through a symbolic link or into the store.

#### Scenario: Someone edits a made file
- **WHEN** a person changes a made file, and then a fact in it changes
- **THEN** the file keeps the edit and is named, and the other files are written

#### Scenario: The files cannot be written
- **WHEN** the folder cannot be written
- **THEN** the facts are stored all the same, and the command says which files are behind

### Requirement: Text stays data in a file
Text from a fact MUST NOT become a heading, a link or a formula in a made file.

#### Scenario: A value looks like code
- **WHEN** a value begins with `=` or holds Markdown
- **THEN** a spreadsheet and a Markdown reader show it as plain words
