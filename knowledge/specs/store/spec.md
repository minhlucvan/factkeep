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
A key SHALL be segments of lower case letters, digits, `.`, `_` or `-`, joined by `/`. Anything else MUST be refused with the reason.

#### Scenario: A malformed key is refused
- **WHEN** someone uses an empty key, an upper case key, or one that climbs with `..`
- **THEN** it is refused before it reaches any store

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
