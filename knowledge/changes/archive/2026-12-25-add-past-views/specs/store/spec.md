# Spec Delta

## ADDED Requirements

### Requirement: The store records when each commit was made
A store SHALL stamp every record with the date of its commit, taken from the store's own clock. An author MUST NOT be able to set it. The date MUST NOT be earlier than that of the commit before.

#### Scenario: A commit is stamped by the store
- **GIVEN** a store whose clock says noon
- **WHEN** an agent commits two facts
- **THEN** both records say they were recorded at noon

#### Scenario: The clock goes back
- **GIVEN** a commit recorded at noon
- **WHEN** the clock says eleven and an agent commits again
- **THEN** the second commit is recorded at noon, so it cannot appear in a view of eleven

### Requirement: The past is readable by date
Reads and lists SHALL accept a date, and SHALL return what the store held after the last commit recorded on or before it. The status MUST be the one held then.

#### Scenario: The store is read as of a date
- **GIVEN** `spend` was written as supported at noon and marked wrong at two
- **WHEN** someone reads it as of one o'clock
- **THEN** they get the noon version, still marked supported

#### Scenario: The date is the moment of a commit
- **GIVEN** two commits recorded at the same moment
- **WHEN** someone reads as of exactly that moment
- **THEN** they see both

#### Scenario: The date is before the first commit
- **WHEN** someone reads and lists as of a date before anything was recorded
- **THEN** they get no facts, and no error

#### Scenario: A fact was recorded late
- **GIVEN** a fact that became public in April and was recorded in December
- **WHEN** someone reads as of June
- **THEN** it is not there, because we did not know it yet

### Requirement: Every version of a fact can be read
A store SHALL return all versions of each key asked for, oldest first, in the order the keys were asked. It SHALL accept an earlier commit or date and leave out later versions.

#### Scenario: A fact has several versions
- **GIVEN** `spend` with three versions and `pace` with one
- **WHEN** someone asks for the history of `pace`, `none` and `spend`
- **THEN** they get one version, then none, then three from oldest to newest

#### Scenario: A history is read as of an earlier commit
- **GIVEN** `spend` with three versions, each from its own commit
- **WHEN** someone asks for its history as of the second commit
- **THEN** they get the first two versions
