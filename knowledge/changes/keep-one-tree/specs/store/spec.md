# Spec Delta

## MODIFIED Requirements

### Requirement: A store says what changed
A store SHALL give the newest version of each fact that changed after a commit and each entry after it, in the order of the commits, and the commit to ask from next. An entry MUST NOT bring the facts below its item. It SHALL say too which commit is its newest, so that a reading in parts ends while others go on writing. Nobody who asks again from there SHALL miss a change. A changed fact that cannot be read SHALL be named with the problem, and MUST NOT keep the others from being given.

#### Scenario: A watcher hears of a move
- **GIVEN** a watcher that knows a page with 10,000 below it
- **WHEN** it moves and one page below it changes
- **THEN** the watcher gets one entry and one fact, and knows every address from them

#### Scenario: One commit moves a page and the one above it
- **WHEN** one commit renames `teas` to `drinks` and moves `list` below it
- **THEN** a watcher is told that `list` went to `drinks/list`, and nothing names `teas/list`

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
- **THEN** they get the first, and the name and the id of the second with its problem

#### Scenario: A fact only moved
- **GIVEN** a list that someone keeps from what changed
- **WHEN** a fact moves without a new version
- **THEN** they get one entry with its id and its new place, and can take the old line out of the list

### Requirement: Every version of a fact can be read
A store SHALL return all versions of each key asked for, oldest first, in the order the keys were asked, each with the key it was written at. The newest record of a history SHALL name each entry of the item, with its date and its writer, and the key that it went to, and the items that stood at one of its keys before. It SHALL accept an earlier commit or date and leave out later versions and entries. No other answer MUST hold a list that grows with moves.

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

## ADDED Requirements

### Requirement: The place of an item can be checked
Each answer SHALL say for each part of a key since which commit it stands so, and whether the item is in the trash. A move MUST change nothing else in what a store says of the pages below it.

#### Scenario: A page above another one moves
- **GIVEN** `teas/green`, read before and after `teas` became `drinks`
- **WHEN** someone compares both answers
- **THEN** only the key and the commit of its first part differ

#### Scenario: Two histories differ in a move only
- **GIVEN** two copies of a store that were the same, and a page that moved to `a` in one and to `b` in the other
- **WHEN** an index of the first is opened on the second
- **THEN** it is not taken, and is built anew

### Requirement: A page without words can be found
A list SHALL be able to give pages in which nobody has written yet, and what is in the trash. Two items in the trash with one address MUST both be in it.

#### Scenario: Nobody has written yet
- **WHEN** someone makes a page and writes nothing, or moves the last page out from below one without words
- **THEN** a list that asks for such pages has it. A list of facts and `check` do not, because it says nothing

#### Scenario: One address twice in the trash
- **WHEN** someone puts `plan` in the trash, writes a new `plan` and puts that in the trash too
- **THEN** both are listed, and each can come back


### Requirement: Every store keeps the same tree
For the same commits, every store SHALL give the same ids, entries and addresses, at each moment of the past.

#### Scenario: Four stores, one log
- **WHEN** the same random moves, writes and returns from the trash go into each store
- **THEN** each gives the same answer to each read, as of each date
