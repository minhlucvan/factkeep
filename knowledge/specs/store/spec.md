# store Specification

## Purpose

How facts are read, listed and committed. Every store, over any storage, behaves this way, so an agent never needs to know which one it is using.

## Requirements

### Requirement: Facts are read by key
A store SHALL return the latest record of each key asked for, in the order asked, and SHALL say when a key has no fact.

#### Scenario: Facts are read back in the order asked
- **GIVEN** facts named `spend` and `pace`
- **WHEN** an agent reads `pace`, `none` and `spend`
- **THEN** it gets the record of `pace`, then nothing, then the record of `spend`

### Requirement: Keys have one format
A key SHALL be segments of lower case letters, digits, `.`, `_` or `-`, joined by `/`. Anything else MUST be refused with the reason. A key that is written SHALL have at most 500 characters, or 600 below `sys/`. A longer one that a store holds already can still be read.

#### Scenario: A malformed key is refused
- **WHEN** someone uses an empty key, an upper case key, or one that climbs with `..`
- **THEN** it is refused before it reaches any store

#### Scenario: A key is too long
- **WHEN** someone writes a fact under a key of 501 characters
- **THEN** it is refused, the error names the limit, and one of 500 is stored

### Requirement: No update is lost
A commit SHALL name the version its author saw for each key it writes. If any named version has moved, the commit MUST be refused.

#### Scenario: Someone else wrote first
- **GIVEN** two agents that both read version 1 of `spend`
- **WHEN** the first writes version 2 and the second then writes
- **THEN** the second is refused, told which key moved and to which version, and the first agent's value stays

#### Scenario: The author did not read first
- **WHEN** a commit writes a key without naming the version seen
- **THEN** it is refused and nothing is written

#### Scenario: A source moved while a derived fact was being written
- **GIVEN** an agent that worked out `pace` from version 1 of `spend`
- **WHEN** `spend` moves to version 2 before the agent commits `pace` and names both
- **THEN** the commit is refused and `pace` is not written

#### Scenario: Many writers try at once
- **WHEN** 16 agents claim the same new key at the same moment
- **THEN** exactly one of them succeeds

### Requirement: A commit is all or nothing
A commit SHALL write every fact in it or none of them.

#### Scenario: One write in a batch is refused
- **WHEN** a commit writes `a` and `b`, and `b` has moved
- **THEN** neither is written

#### Scenario: One batch writes a key twice
- **WHEN** a commit holds two writes to the same key
- **THEN** it is refused and nothing is written

### Requirement: The past stays readable
A commit SHALL add versions and MUST NOT change or remove an earlier one. Reads and lists SHALL accept an earlier commit.

#### Scenario: An earlier commit is read
- **GIVEN** `spend` was 1 at the first commit and 2 at the second, and `later` came third
- **WHEN** someone reads and lists as of the first or second commit
- **THEN** they see the value of that commit, and `later` does not appear

#### Scenario: The commit does not exist
- **WHEN** someone reads or lists as of a commit the store never made
- **THEN** it is refused, and the latest facts are not returned in its place

### Requirement: Keys are listed by scope
A store SHALL list keys in order, limited to a scope and to a page. A scope SHALL match whole segments only.

#### Scenario: Two scopes have similar names
- **GIVEN** facts under `team/4`, `team/42` and `team/4-x`
- **WHEN** someone lists `team/4`
- **THEN** only `team/4` and the keys below it are listed

#### Scenario: A long list is read in parts
- **GIVEN** five keys
- **WHEN** someone lists two at a time, each time after the last key seen
- **THEN** they get every key once, in order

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

### Requirement: Everything an author wrote comes back
A store SHALL return the value, text, evidence, dates and links of a fact exactly as they were written.

#### Scenario: A fact uses every field
- **GIVEN** a fact with a nested value, text in several scripts, two pieces of evidence and every date
- **WHEN** an agent commits it and reads it again
- **THEN** nothing has changed

### Requirement: Writing the same fact again changes nothing
A write that repeats the latest version exactly MUST NOT add a version. Its author SHALL get the version that is already there. If a whole commit repeats what is there, the store MUST NOT make a commit.

#### Scenario: The same fact is written again
- **GIVEN** `pace` rests on version 1 of `spend`
- **WHEN** an agent works `spend` out again, gets the same result and commits it
- **THEN** `spend` stays at version 1, so `pace` does not become stale

#### Scenario: Only one fact in a commit has changed
- **WHEN** a commit repeats `spend` and changes `pace`
- **THEN** only `pace` gets a new version

### Requirement: Numbers come back exactly
A store SHALL return every whole number and every fraction exactly as it was written.

#### Scenario: Numbers have many digits
- **WHEN** an agent commits the largest and smallest whole numbers and fractions that are hard to round
- **THEN** every one comes back exactly

### Requirement: A value has at most 64 levels
A store SHALL accept a value with up to 64 lists or objects inside each other. It MUST refuse a deeper one and name its key, because some storage could write it and never read it again.

#### Scenario: A value is nested too deeply
- **WHEN** one commit holds a simple fact and a value with 65 lists inside each other
- **THEN** it is refused, the error names the deep fact, and nothing is written

#### Scenario: A value is as deep as allowed
- **WHEN** an agent commits a value with 64 lists or objects inside each other
- **THEN** it comes back exactly

### Requirement: Every version says who wrote it
A commit SHALL name its writer, as far as it is known: agent, model, session and person. Every version of that commit SHALL show the names as they were given. They are what the writer said, and MUST NOT be used as proof. If a writer gives no name, a store MAY name whom its storage knows.

#### Scenario: Two agents write one fact
- **GIVEN** a fact that one agent wrote and another changed
- **WHEN** someone reads its history
- **THEN** each version shows its own writer, and an earlier view shows the earlier one

#### Scenario: Another writer repeats the same fact
- **WHEN** a second agent writes what the latest version already says
- **THEN** there is no new version, and the first writer stays

#### Scenario: A name could be mistaken for something else
- **WHEN** a name is empty, too long, or holds a line break or a space at its end
- **THEN** the commit is refused and nothing is written

### Requirement: Factkeep has names of its own
A value that is an object with one single name starting with `_`, the key `sys` and every key below it belong to Factkeep. Every store SHALL accept the ones it knows and MUST refuse to write any other. The error SHALL say what is reserved and what to do instead.

#### Scenario: A value has a name that is not known
- **WHEN** one commit holds a simple fact and a value with the single name `_later`
- **THEN** it is refused, the error names the fact and `_later`, and nothing is written

#### Scenario: A key is in a place that is not known
- **WHEN** one commit holds a simple fact and a fact `sys/later/a` or `sys`
- **THEN** it is refused, the error names that key, and nothing is written

#### Scenario: A known name is written
- **WHEN** an artifact is written, and a review of it below `sys/reviews/`
- **THEN** both come back exactly

#### Scenario: Data only looks reserved
- **WHEN** values have a `_name` beside another name or deeper inside, and keys are `system/a` and `team/sys/a`
- **THEN** all are written and come back exactly

### Requirement: Reserved names never stop reading
A store SHALL read a fact with a name that it would refuse to write, and return it as ordinary data.

#### Scenario: A stored fact already has a reserved name
- **GIVEN** storage that already holds facts `sys` and `sys/notes/a` and a value with the single name `_later`
- **WHEN** someone lists, reads and corrects facts
- **THEN** all are shown as they are, other facts can be written, and only a write to these is refused

### Requirement: A store says what changed
A store SHALL give the newest version of each fact that changed after a commit, in the order of the commits, and the commit to ask from next. It SHALL say too which commit is its newest, so that a reading in parts ends while others go on writing. Nobody who asks again from there SHALL miss a change. A changed fact that cannot be read SHALL be named with the problem, and MUST NOT keep the others from being given.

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

### Requirement: A store can be spoken to from afar
The requests, answers and refusals of a store SHALL have one form as JSON, from which each comes back exactly.

#### Scenario: A refusal crosses the wire
- **WHEN** any refusal of a store is written as JSON and read again
- **THEN** it is the same refusal, with the same key and versions

### Requirement: Every part of a key fits a file name
A store SHALL refuse to write a key that has more than 240 bytes between two slashes, also below `sys/`, so that a store of files can hold every fact that a database can. Such a key that a store holds already can still be read.

#### Scenario: A part of a key is too long
- **WHEN** someone writes facts, and one key has a part of 241 bytes
- **THEN** nothing is written, the error names the limit, and a part of 240 is stored

#### Scenario: A long part is there already
- **GIVEN** a store that holds a fact whose key has a part of more than 240 bytes
- **WHEN** someone reads it, lists it and asks for its history
- **THEN** they get it like every other fact, and only a write to it is refused
