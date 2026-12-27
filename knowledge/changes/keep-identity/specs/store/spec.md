# Spec Delta

## MODIFIED Requirements

### Requirement: Facts are read by key
A store SHALL return the latest record of each key asked for, in the order asked, and SHALL say when a key has no fact. For a key that a fact left, it SHALL give the fact with its key of now.

#### Scenario: Facts are read back in the order asked
- **GIVEN** facts named `spend` and `pace`
- **WHEN** an agent reads `pace`, `none` and `spend`
- **THEN** it gets the record of `pace`, then nothing, then the record of `spend`

#### Scenario: An old key and a new one are asked together
- **GIVEN** `spend` moved to `costs/spend`
- **WHEN** an agent reads `spend`, `none` and `costs/spend`
- **THEN** it gets the same record twice with the key `costs/spend`, and nothing in between

### Requirement: The past is readable by date
Reads and lists SHALL accept a date, and SHALL return what the store held after the last commit recorded on or before it. The status and the key MUST be the ones held then.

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

#### Scenario: The date is before a move
- **GIVEN** `spend` moved to `costs/spend` in July
- **WHEN** someone reads both keys and lists as of June
- **THEN** `spend` is there under this key, `costs/spend` is not, and nothing in the answer tells of the move

### Requirement: Every version of a fact can be read
A store SHALL return all versions of each key asked for, oldest first, in the order the keys were asked, each with the key it was written at. The newest record SHALL name the earlier keys, with the last version, the date and the writer of each move, and the key that it went to. It SHALL accept an earlier commit or date and leave out later versions and moves.

#### Scenario: A fact has several versions
- **GIVEN** `spend` with three versions and `pace` with one
- **WHEN** someone asks for the history of `pace`, `none` and `spend`
- **THEN** they get one version, then none, then three from oldest to newest

#### Scenario: A history is read as of an earlier commit
- **GIVEN** `spend` with three versions, each from its own commit
- **WHEN** someone asks for its history as of the second commit
- **THEN** they get the first two versions

#### Scenario: A history has a move in it
- **GIVEN** `spend` with two versions, moved to `costs/spend`, and then changed
- **WHEN** someone asks for the history of either key
- **THEN** they get three versions, two with the key `spend` and one with `costs/spend`, and who moved it when

#### Scenario: A history ends with a move
- **GIVEN** `spend` with two versions, moved to `costs/spend` and then to `archive/spend`, and not changed since
- **WHEN** someone asks for its history
- **THEN** both versions have the key `spend`, and the newest names both moves, each with the key that it went to

### Requirement: A store says what changed
A store SHALL give the newest version of each fact that changed or moved after a commit, in the order of the commits, and the commit to ask from next. It SHALL say too which commit is its newest, so that a reading in parts ends while others go on writing. Nobody who asks again from there SHALL miss a change. A changed fact that cannot be read SHALL be named with the problem, and MUST NOT keep the others from being given.

#### Scenario: Someone asks what changed
- **GIVEN** three commits, of which the last two changed two facts
- **WHEN** someone asks what changed after the first
- **THEN** they get the newest version of each of the two facts once, and asking from the new point gives nothing

#### Scenario: Someone asks in parts
- **GIVEN** many facts from several commits
- **WHEN** someone asks for a few at a time, always from where the last part ended
- **THEN** they get every fact, and no commit is cut in two

#### Scenario: A changed fact cannot be read
- **GIVEN** a store with a readable fact and a damaged one
- **WHEN** someone asks what changed
- **THEN** they get the first, and the name of the second with its problem

#### Scenario: A fact only moved
- **GIVEN** a list that someone keeps from what changed
- **WHEN** a fact moves without a new version
- **THEN** they get it with its new key and the earlier one, and can take the old entry out of the list
