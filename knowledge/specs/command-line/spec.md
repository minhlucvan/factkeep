# command-line Specification

## Purpose

How the `factkeep` command finds its store, prints, fails and ends, so that a person can read it and an agent or a script can rely on it.

## Requirements

### Requirement: The store is named once
The command SHALL use the store given on the command line, else the one in `FACTKEEP_STORE`, else the one in the nearest `.factkeep.toml` in this folder or above. A path in that file SHALL count from the file's folder.

#### Scenario: The command runs in a folder below
- **GIVEN** a `.factkeep.toml` two folders up with a relative path
- **WHEN** the command runs
- **THEN** it uses the store beside that file

#### Scenario: Several stores are named
- **WHEN** the command line, the environment and the file each name a store
- **THEN** the command line wins, then the environment

#### Scenario: The project file has a mistake
- **WHEN** the file has an unknown setting, no store or a wrong offset
- **THEN** the command stops, names the file and says what is wrong

#### Scenario: The address is wrong
- **WHEN** an address has an unknown scheme, or names a file that does not exist
- **THEN** the command stops, says what to use, and creates nothing

#### Scenario: A project is started twice
- **WHEN** someone runs `init` where a `.factkeep.toml` exists
- **THEN** it is refused and the file stays as it was

#### Scenario: A project cannot be started
- **WHEN** someone runs `init` for a vault outside a Git repository
- **THEN** it is refused, says to run `git init`, and leaves no file or folder behind

### Requirement: Output suits its reader
Output SHALL be short text for people, or with `--json` exactly one JSON document. A failure SHALL be written to standard error, with `--json` as JSON with a stable code.

#### Scenario: An agent asks for JSON
- **WHEN** a command runs with `--json`
- **THEN** standard output holds one JSON document and nothing else

#### Scenario: A command fails in JSON
- **WHEN** a command fails with `--json`, also because of a wrong argument
- **THEN** standard output is empty and standard error holds one JSON document with a code and a message

#### Scenario: A set is refused
- **WHEN** `set` names an old version
- **THEN** the failure shows the current version and its value

#### Scenario: Stored text holds control characters
- **GIVEN** a fact whose value and text hold terminal commands
- **WHEN** it is printed, as text or as JSON
- **THEN** no control character reaches the terminal, and the JSON still means the same

#### Scenario: The reader stops early
- **WHEN** the program reading the output closes it
- **THEN** the command ends without a crash message

#### Scenario: The version is asked
- **WHEN** someone runs `factkeep --version`
- **THEN** it prints exactly `factkeep`, a space and the version of the release

### Requirement: The exit code tells the outcome
The command SHALL end with 0 when it did its work, 1 when `check` found something to fix, and 2 when it could not do what was asked.

#### Scenario: A script checks the facts
- **WHEN** `check` runs on facts that need nothing, on a proposed fact, and on a store that cannot be opened
- **THEN** it ends with 0, 1 and 2

#### Scenario: A note cannot be read
- **GIVEN** a vault where one note has a mistake that stops its fact from being read
- **WHEN** `check` runs
- **THEN** it lists every note to fix, reviews the facts that can be read, and ends with 1

### Requirement: Dates mean one moment
A day SHALL count until its end, in the offset that the vault sets, else the one in the project file, and from its start where a period begins. At most one past view may be asked for.

#### Scenario: A day is given
- **GIVEN** an offset of seven hours
- **WHEN** someone gives the day 2026-12-25
- **THEN** it means 16:59:59.999 in UTC, and as the start of a period 17:00 in UTC the day before

#### Scenario: The vault says where its days end
- **GIVEN** a vault with its own offset, and a project file without one
- **WHEN** someone gives a day for a fact
- **THEN** the note holds that day, and the fact is due at the end of it in the vault's offset

#### Scenario: Two past views are asked for
- **WHEN** someone gives both `--as-of` and `--public-by`
- **THEN** it is refused

### Requirement: The writer comes from the environment
A change SHALL name its writer from `FACTKEEP_AGENT`, `FACTKEEP_MODEL`, `FACTKEEP_SESSION` and `FACTKEEP_PERSON`, else from what the agent's own program sets. The command MUST NOT look for a person's name, address or account by itself.

#### Scenario: An agent writes without naming itself
- **GIVEN** a program that sets `AI_AGENT`
- **WHEN** it adds a fact
- **THEN** the fact shows that agent, and `FACTKEEP_AGENT` wins if both are set

#### Scenario: A given name cannot be used
- **WHEN** `FACTKEEP_AGENT` holds a line break
- **THEN** the command stops before it does anything, and the message names the variable

### Requirement: One page of help is enough to begin
`factkeep --help` SHALL name every command, every option for all commands, every kind and every status, SHALL show a working example of each daily command, and SHALL stay under 3,000 characters.

#### Scenario: An agent reads the help once
- **WHEN** an agent runs `factkeep --help`
- **THEN** it gets one short page with every command and option for all commands

#### Scenario: An agent follows the help
- **WHEN** an agent starts a project and types the examples of that page, those that write first
- **THEN** every one of them works

#### Scenario: The help is asked for in JSON
- **WHEN** someone asks for the help or the version with `--json`
- **THEN** standard output holds one JSON document with the same words

### Requirement: Every command that writes keeps reserved names free
`add`, `set`, `apply` and `mv` SHALL refuse a name of Factkeep's own that this version does not know, with and without `--dry-run`.

#### Scenario: A command uses a reserved name
- **WHEN** someone uses `_later` or a key below `sys/` in each of these commands, on a vault and on an SQLite file
- **THEN** each ends with 2, says what is reserved and what to do instead, and nothing is written

### Requirement: A vault with a folder sys can be used
Every command that reads SHALL treat facts in a folder `sys` like all others. A move that would have to write a fact in such a folder MUST be refused whole and name that fact.

#### Scenario: A vault already has a folder sys
- **GIVEN** a vault with a handwritten note `sys/notes/a` that rests on `spend`
- **WHEN** someone finds, gets, explains and checks facts, moves `spend`, and then corrects it
- **THEN** all but the move work, the move names the note and changes nothing, and the note is found stale after the correction
