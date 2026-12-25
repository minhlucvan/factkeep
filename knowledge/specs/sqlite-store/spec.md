# sqlite-store Specification

## Purpose

How facts live in one SQLite file: what survives a crash, how several programs share the file, and which files are refused. What every store does is in the `store` spec.

## Requirements

### Requirement: Commits survive
A commit that the store reported SHALL still be there when the file is opened again. A commit that was cut short MUST leave nothing behind.

#### Scenario: The file is opened again
- **GIVEN** a store with two versions of `spend`
- **WHEN** it is closed and the file is opened again
- **THEN** both versions, their commits and their recorded dates are unchanged, and the next commit follows them

#### Scenario: The writer is killed part way
- **GIVEN** a program that keeps committing 200 facts at a time
- **WHEN** it is killed and the file is opened again
- **THEN** every fact is at the version of the last whole commit

#### Scenario: The newest part of the file is lost
- **GIVEN** a store whose latest commits are cut off at any point, as in a power cut
- **WHEN** it is opened
- **THEN** it holds the commits before the cut, each of them whole

### Requirement: Several programs share one file
Handles and programs SHALL be able to read and commit to one file at the same time. They MUST NOT lose an update, and MUST wait for each other instead of failing.

#### Scenario: Handles race for one key
- **WHEN** 8 threads, each with its own handle, claim the same new key at the same moment
- **THEN** exactly one succeeds and the others are told it is at version 1

#### Scenario: Programs add to one fact
- **WHEN** 4 programs each add one to the same fact 25 times, reading again after each refusal
- **THEN** the fact ends at 100, with 100 versions

#### Scenario: Several handles create the file
- **WHEN** 8 threads open the same new path at the same moment
- **THEN** all of them get a working store on the same file

#### Scenario: A read meets a writer
- **GIVEN** a writer that always changes `a` and `z` together
- **WHEN** someone reads both, with many keys between them, while it writes
- **THEN** both always come from the same commit

#### Scenario: Another program does not let go
- **WHEN** another program holds the file for longer than the store waits
- **THEN** the commit fails, writes nothing, and says to try again

### Requirement: Only Factkeep files are used
The store SHALL mark its files and their format. It MUST refuse any other file and any newer format, say what to do, and leave the file as it was.

#### Scenario: The file belongs to something else
- **WHEN** someone opens a text file, or an SQLite file made by another program
- **THEN** it is refused as not a Factkeep store, and not one byte of it changes

#### Scenario: The file is from a newer Factkeep
- **WHEN** someone opens a file with a newer format
- **THEN** it is refused with the advice to update Factkeep, and not one byte of it changes

#### Scenario: The file is upgraded while it is open
- **GIVEN** an open store
- **WHEN** a newer Factkeep upgrades the file, and the open store then reads or commits
- **THEN** it is refused with the same advice

#### Scenario: A new file is private
- **WHEN** a store creates its file on a Unix system
- **THEN** only the file's owner can read or write it

### Requirement: The file protects its history
The file SHALL refuse to change, remove or replace a stored version or commit, whichever tool asks.

#### Scenario: Another tool tries to change history
- **WHEN** another SQLite tool updates, deletes or replaces a version or a commit, or adds one out of order
- **THEN** it is refused and the history is unchanged

### Requirement: Large reads work
One read SHALL accept thousands of keys.

#### Scenario: Thousands of keys are read at once
- **GIVEN** 5,000 facts
- **WHEN** someone reads all of them and their histories in one call each
- **THEN** every fact comes back, in the order asked

### Requirement: A fact comes back exactly or is refused
The store SHALL return every number exactly as written. It MUST refuse a fact it could not return exactly.

#### Scenario: Numbers have many digits
- **WHEN** an agent commits the largest and smallest whole numbers and fractions that are hard to round
- **THEN** every one comes back exactly

#### Scenario: A fact is nested too deeply
- **WHEN** an agent commits a value with 200 lists inside each other
- **THEN** it is refused with the reason, and nothing is written
