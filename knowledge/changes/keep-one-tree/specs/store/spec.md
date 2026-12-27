# Spec Delta

## MODIFIED Requirements

### Requirement: A store says what changed
A store SHALL give the newest version of each fact that changed after a commit and each entry after it, in the order of the commits, and the commit to ask from next. An entry of a folder MUST NOT bring the facts below it. It SHALL say too which commit is its newest, so that a reading in parts ends while others go on writing. Nobody who asks again from there SHALL miss a change. A changed fact that cannot be read SHALL be named with the problem, and MUST NOT keep the others from being given.

#### Scenario: A watcher hears of a folder
- **GIVEN** a watcher that knows a folder with 10,000 pages
- **WHEN** it moves and one page below it changes
- **THEN** the watcher gets one entry and one fact, and knows every address from them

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
- **THEN** they get one entry with its id and its new place, and can take the old line out of the list

## ADDED Requirements

### Requirement: Every store keeps the same tree
For the same commits, every store SHALL give the same ids, entries and addresses, at each moment of the past.

#### Scenario: Four stores, one log
- **WHEN** the same random moves, writes and returns from the trash go into each store
- **THEN** each gives the same answer to each read, as of each date
