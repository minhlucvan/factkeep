# review Specification

## Purpose

One list of the facts that need attention and why, so that an agent or a person checks those and trusts the rest.

## Requirements

### Requirement: Every reason is given
A review SHALL name each fact that needs attention together with every reason. Facts marked superseded or wrong SHALL be left out, because nobody relies on them.

#### Scenario: A fact needs nothing
- **GIVEN** a supported fact with evidence and no date to look again
- **WHEN** the facts are reviewed
- **THEN** it is not in the list

#### Scenario: A retired fact has problems
- **GIVEN** a fact marked wrong, with no evidence and a date long past
- **WHEN** the facts are reviewed
- **THEN** it is not in the list

### Requirement: Moved sources are named
A review SHALL say which sources of a stale fact moved, are missing or are stale themselves.

#### Scenario: One source of two moved
- **GIVEN** `pace` rests on `spend`, which moved, and on `days`, which did not
- **WHEN** the facts are reviewed
- **THEN** `pace` is listed with `spend` and not with `days`

### Requirement: Weak ground is reported
A review SHALL report a supported fact that has neither evidence nor sources, and any fact that rests on a retired or disputed one. A fact stated by a person needs no evidence.

#### Scenario: A supported fact has nothing behind it
- **WHEN** a supported derived fact has no evidence and rests on nothing
- **THEN** it is listed as unsupported, and a fact stated by a person is not

#### Scenario: A source was already wrong
- **GIVEN** a fact that rests on the latest version of a source marked wrong
- **WHEN** the facts are reviewed
- **THEN** it is listed, although nothing has moved

### Requirement: Dates and open questions are reported
A review SHALL report a fact whose date to look again has come, and a fact that is proposed or disputed.

#### Scenario: The date to look again has come
- **GIVEN** a fact due at noon
- **WHEN** the facts are reviewed just before noon, and then at noon
- **THEN** it is listed only the second time

#### Scenario: A person must decide
- **WHEN** one fact is proposed and another is disputed
- **THEN** both are listed as waiting for a decision

### Requirement: An empty check does not look clean
A check SHALL say how many facts it looked at in its scope and view. If there were none, it MUST say so, and MUST NOT say that nothing needs attention.

#### Scenario: There is nothing to check
- **GIVEN** a store without facts, a scope without facts, or a past view before the first fact
- **WHEN** a person, a script or an agent asks for a check
- **THEN** the answer says that there are no facts there, and it is not an error

#### Scenario: Sound facts are checked
- **WHEN** a check finds nothing wrong with the facts in its scope
- **THEN** it says that nothing needs attention, and a script can read how many facts it looked at

### Requirement: An approved proposal is not waiting
A review SHALL NOT list a proposed fact as waiting for a decision when its latest decision approves exactly that version. Its other reasons SHALL still be given.

#### Scenario: A proposal was approved
- **GIVEN** a proposed artifact whose decision approves version 1
- **WHEN** the facts are reviewed at version 1, and again at version 2
- **THEN** the artifact is listed as waiting for a decision only the second time

### Requirement: A decision can be seen
An answer about a fact SHALL say who approved or refused the version that it shows. A review SHALL list a refused version as refused, with the words of the person if there are any, and not as waiting for a decision, whatever its status is, unless it is wrong or superseded. A decision MUST NOT be shown for another version, or in a past view before its date.

#### Scenario: Someone reads what was approved
- **GIVEN** a proposed fact whose version 1 a person approved
- **WHEN** someone reads or finds it
- **THEN** the answer names the person who approved it

#### Scenario: Someone reads what was refused
- **GIVEN** a fact, proposed or supported, whose newest version a person refused, saying why
- **WHEN** someone reads it or runs a check
- **THEN** both say who refused it and why, and the next proposed version waits for a decision again
