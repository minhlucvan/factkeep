# Spec Delta

## Purpose

How information from outside comes in through connectors, again and again, so that nothing is lost or doubled and the raw content stays with the person who has it.

## ADDED Requirements

### Requirement: A source works only after two approvals
A source SHALL name its connector, its settings, how often it is read, and the scope of its facts. It MUST NOT be read before a person approved that version, and the computer of the runner allowed it and the exact version of its connector.

#### Scenario: An agent suggests a source
- **WHEN** an agent hands in a source for an invented shop feed
- **THEN** it waits for a person, and nothing is fetched

#### Scenario: Approved but not allowed here
- **GIVEN** a source that a person approved
- **WHEN** a runner that does not allow it looks for work
- **THEN** it fetches nothing, and names the command that allows it

#### Scenario: A password stands in the settings
- **WHEN** someone hands in a source with a password among its settings
- **THEN** it is refused, and the message says to name the setting in `env` and keep its value on the computer of the runner

### Requirement: A look sends nothing
`factkeep source look` SHALL run one round and say how many items came, how large they are, and what would be held back and why. It MUST NOT write to the store or move the bookmark.

#### Scenario: Someone looks first
- **GIVEN** a feed with three items
- **WHEN** someone looks at the source twice
- **THEN** both looks name three items, and the store has no new version

### Requirement: A round loses and doubles nothing
A round SHALL store its items before its bookmark, and its bookmark before its entry. An item that comes again with the same content MUST add nothing.

#### Scenario: The runner is killed
- **GIVEN** a source with ten new items
- **WHEN** the runner is killed after any step of the round and starts again
- **THEN** each of the ten items is in the tray once, and the store has one entry for them

#### Scenario: Nothing is new
- **WHEN** a round finds no new item
- **THEN** the store gets no new version

#### Scenario: More than fits
- **GIVEN** a source with more items than one round may bring
- **WHEN** its rounds have run
- **THEN** all items are there, and no round was over the limit

#### Scenario: A second computer
- **GIVEN** a source that one runner reads
- **WHEN** a runner on another computer is allowed to read it too
- **THEN** the second fetches nothing and names the first, until a person moves the source

### Requirement: Raw content stays out of the store
The store SHALL keep for each round only its source, number, time, counts and a hash. The content, the names of the items and the bookmark MUST stay in the tray.

#### Scenario: Someone looks for the content
- **GIVEN** a round with an item that says "blue teapot"
- **WHEN** someone reads every version in the store
- **THEN** those words are nowhere, and the entry says that one item came

#### Scenario: Old items are cleared
- **GIVEN** an item that a fact quotes and that is older than the source keeps items
- **WHEN** the tray is cleared
- **THEN** the item is gone from the tray, and the fact still has its quote and its link

### Requirement: Keys and passwords are held back
An item with something that looks like a key or a password MUST NOT reach a reader. The round SHALL count it and give the reason, and MUST NOT show what was found.

#### Scenario: An item holds a password
- **GIVEN** two items, and one has a line with a password
- **WHEN** the round ends
- **THEN** one item can be read, one is held back, and the password is in no message and not in the store

### Requirement: A changed item reaches its facts
An item that a fact rests on SHALL have an entry of its own with its hash. If the item changes or its source removes it, the entry MUST get a new version, so that the fact needs attention.

#### Scenario: A price in a feed is corrected
- **GIVEN** a fact that rests on an item
- **WHEN** a later round brings that item with other words
- **THEN** the fact is stale, and the reason names the item

#### Scenario: An item is gone
- **GIVEN** a fact that rests on an item
- **WHEN** the connector says that the item was removed
- **THEN** the fact needs attention, and it keeps its value and its history

#### Scenario: The source cannot be reached
- **WHEN** a round fails because the source does not answer
- **THEN** no item counts as gone, and no fact changes

### Requirement: A failing source is seen and harms no other
A failed round MUST leave the bookmark where it was. The runner SHALL wait longer after each failure, up to an hour, and go on with other sources. After five failures in a row a person SHALL see the source under "Today", with the reason.

#### Scenario: One of two sources fails
- **GIVEN** two sources, and one whose connector always fails
- **WHEN** its fifth round in a row has failed
- **THEN** a person sees that source with the reason, and the other one was read on time

#### Scenario: It works again
- **GIVEN** a source that failed five times
- **WHEN** a round succeeds
- **THEN** it brings all that came since the last good round, and the note is gone

#### Scenario: A connector gives a wrong answer
- **WHEN** a connector is too slow, names a file outside its folder, or breaks the shape of the answer
- **THEN** nothing of the round is kept, and the reason says which of these it was

### Requirement: A person can stop a source
Whoever may approve SHALL be able to pause a source and go on with it. A pause MUST keep the facts, the tray and the bookmark.

#### Scenario: A pause
- **GIVEN** a source that is paused while two items arrive
- **WHEN** a person goes on with it
- **THEN** nothing was fetched during the pause, and the next round brings both

### Requirement: A private source stays with one person
A source that is marked private SHALL work only in a space where no second person has a key. If a second person gets one, the source MUST stop before its next round and say why.

#### Scenario: A team space
- **GIVEN** a space with the keys of two people
- **WHEN** someone hands in a private source there
- **THEN** it is refused, and the message says to use a space of one's own

#### Scenario: A second person comes later
- **GIVEN** a private source in a space of one person
- **WHEN** a second person gets a key for that space
- **THEN** the message to whoever gives the key names the source, and no further round runs
