# edge-stores Specification

## Purpose

An edge is a store that holds a copy of one scope of a server, so that people and programs can read those facts, with their history, where they already work and also when the server is away.

## Requirements

### Requirement: An edge holds the same history
An edge SHALL hold every version of each fact in its scope with the number, content, writer and sources that the ledger has, and the decisions about them. The ledger is that of a server, which names a writer on every commit. Its recorded date SHALL be that of the ledger, or the next one that the store can keep, and never an earlier one. This SHALL hold for every store that passes the shared suite.

#### Scenario: A scope is copied to Git
- **GIVEN** a server with facts in `shop` that changed several times, and an empty vault
- **WHEN** someone copies `shop` to the vault
- **THEN** each fact has the same versions there, and a view as of any whole second, or by public date, gives the same facts as the server

#### Scenario: Git keeps only whole seconds
- **GIVEN** a fact that the server recorded at half past a second
- **WHEN** it is copied to a vault
- **THEN** it has the next whole second there, and no view of the edge shows it earlier than the server does

#### Scenario: The same scope goes to a database
- **WHEN** someone copies the same scope to a SQLite file
- **THEN** both edges give the same answers

#### Scenario: A version was approved
- **WHEN** a person approved version 2 of a document and version 3 is waiting
- **THEN** the edge shows version 2 as approved and version 3 as waiting

#### Scenario: A source lies outside the scope
- **GIVEN** a fact in `shop` that rests on a fact in `power`
- **WHEN** only `shop` is copied
- **THEN** the edge names the source with its version, and says that it is not here
- **AND** a view by public date leaves out what rests on it, because nobody can know at the edge when that source was public

#### Scenario: An old key does not fit
- **GIVEN** a fact in the scope whose key was written before there was a rule against it
- **WHEN** someone copies the scope
- **THEN** nothing is written, and they see the key and why no store takes it

### Requirement: A copy goes on where it stopped
The edge SHALL keep how far it is in the same commit as the facts. A copy MUST NOT leave out a version or write it twice.

#### Scenario: The copy is stopped halfway
- **WHEN** the command is killed during a copy and started again
- **THEN** the edge has every version once

#### Scenario: Agents go on writing
- **WHEN** agents write to the server during a copy
- **THEN** the edge shows one moment of the ledger, and the next copy brings the rest

#### Scenario: The server is away
- **WHEN** the server cannot be reached
- **THEN** the command says so, and the edge still answers and says up to which date it goes

#### Scenario: Another ledger
- **WHEN** someone fills an edge from another server, workspace or scope than before
- **THEN** it is refused, and nothing is written

### Requirement: The ledger decides
A copy SHALL need only a key that may read. Nothing that is written at an edge may change the ledger, and the command MUST NOT overwrite it.

#### Scenario: Someone writes at the edge
- **GIVEN** a person who committed a change to a note on the branch of the edge
- **WHEN** the next copy runs
- **THEN** it writes nothing, names the fact and the commit, and says how to go on

#### Scenario: Only a key to read
- **WHEN** the copy runs with a key that may only read
- **THEN** it is complete, and the ledger is as before

#### Scenario: The place already holds something else
- **WHEN** someone names a store with facts that is not an edge
- **THEN** it is refused, and the store is as before
- **AND** the same holds for a branch that already has a commit, because no fact could then have an earlier date

### Requirement: Nobody shares by accident
Before the first copy the command SHALL say what it copies, where to, and that the rights of the server do not hold there. It SHALL go on only with a yes. A push MUST only add to the branch of the edge.

#### Scenario: The first copy
- **WHEN** someone names a new edge without a yes
- **THEN** nothing is copied, and they see the scope, the number of facts and the place

#### Scenario: The other side has moved
- **WHEN** the branch at the remote has commits that the edge does not have
- **THEN** the push is refused, nothing is forced, and the copy on this computer stays

#### Scenario: Keys stay out
- **WHEN** a copy, a push or an error is finished
- **THEN** neither the edge, its settings nor any message holds the key of the server
