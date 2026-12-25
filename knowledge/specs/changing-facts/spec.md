# changing-facts Specification

## Purpose

How people and agents write facts, so that a fact is honest about what it rests on, no change is lost, and a refused author can redo the change at once.

## Requirements

### Requirement: Adding never replaces
Adding a fact SHALL be refused if its key already has one. A new fact MUST have a value and a kind, and SHALL be proposed unless its author says otherwise.

#### Scenario: An agent adds a fact
- **WHEN** an agent adds a fact with a value and a kind, and another without a kind
- **THEN** the first is stored as proposed, and the second is refused and told what is missing

#### Scenario: The key already has a fact
- **WHEN** someone adds a fact under a key that has one
- **THEN** it is refused, the fact stays as it was, and the author gets the current record

### Requirement: Setting changes only what was given
Setting a fact SHALL need the version its author saw, SHALL change only the given fields, and SHALL be able to empty a field.

#### Scenario: One field is set
- **GIVEN** a fact with a value, text, evidence and a date to look again
- **WHEN** someone sets its value, and then clears the date
- **THEN** the other fields stay as they were

#### Scenario: The author saw an old version
- **GIVEN** a fact at version 2
- **WHEN** an agent that saw version 1 sets it
- **THEN** it is refused, nothing is written, and the agent gets the record of version 2

### Requirement: A quote belongs to one value
A quote proves the value it was written with. Changing the value of a fact that has a quote MUST be refused unless the author gives the evidence again or clears it.

#### Scenario: The value changes and the quote does not
- **GIVEN** a price of 20 with the quote "$20 a month"
- **WHEN** someone sets the price to 25 and says nothing about the evidence
- **THEN** the change is refused, the price stays 20, and the author is told to give the evidence again

#### Scenario: The value and its evidence change together
- **GIVEN** the same price
- **WHEN** someone sets it to 25 with a new quote, or clears the evidence, or sets it to 20 again
- **THEN** the change is accepted

### Requirement: Sources are exact
A source named without a version SHALL be stored at its version at that moment. A source or version that does not exist, and a fact that rests on itself, MUST be refused. If a source used at its current version moves before the fact is written, the change MUST be refused.

#### Scenario: A source is named without a version
- **GIVEN** `spend` at version 2
- **WHEN** someone adds `pace` resting on `spend`
- **THEN** `pace` rests on version 2 of `spend`

#### Scenario: A source does not exist
- **WHEN** someone names a missing source, version 9 of a source at version 2, or the fact itself
- **THEN** the change is refused

#### Scenario: A source moves while a fact is written
- **GIVEN** an agent adding `pace`, which rests on `a`
- **WHEN** another agent changes `a` before `pace` is written
- **THEN** the change is refused with the new record of `a`, and `pace` is not written

#### Scenario: A source is linked to a fact
- **GIVEN** `pace` rests on version 1 of `spend`, now at version 2
- **WHEN** someone links `days` and then `spend` to `pace`
- **THEN** `pace` rests on both at their versions now, each named once

### Requirement: A batch is one commit
A batch SHALL be written whole or not at all. A fact in it may rest on another fact in it.

#### Scenario: A batch builds on itself
- **WHEN** a batch adds `pace` resting on `spend`, and `spend` after it
- **THEN** one commit holds both, and `pace` rests on version 1 of `spend`

#### Scenario: One change in a batch cannot be made
- **WHEN** a batch adds a new fact and sets another from an old version
- **THEN** nothing is written

#### Scenario: A batch runs in a circle
- **WHEN** two new facts in a batch rest on each other without versions
- **THEN** it is refused, because neither version is known first

### Requirement: Moving keeps every link
Moving a fact SHALL write it under the new key, mark the old one superseded with the new key in its text, and point the facts that rest on it to the new key, all in one commit. A move MUST NOT make a sound fact stale, and MUST NOT make a stale fact look sound.

#### Scenario: A fact with facts above it is moved
- **GIVEN** `alert` rests on `pace`, which rests on `spend`
- **WHEN** someone moves `spend` to `costs/spend`
- **THEN** one commit holds the change, `pace` rests on `costs/spend`, `spend` is superseded and names it, and no fact is stale

#### Scenario: A stale fact rests on the moved one
- **GIVEN** `pace` rests on version 1 of `spend`, now at version 2
- **WHEN** someone moves `spend`
- **THEN** `pace` is still stale, and the result names it

#### Scenario: The new key is taken
- **WHEN** someone moves a fact to a key that has a fact
- **THEN** it is refused and nothing changes

### Requirement: A change can be tried first
Every change SHALL be able to run without writing, with the same checks and the same result except for the commit.

#### Scenario: A change is only tried
- **WHEN** someone tries to add a fact, and tries to set one from an old version
- **THEN** the first says which version it would write, the second is refused, and the store is unchanged

### Requirement: The past is never written
Facts opened in a past view MUST refuse every change.

#### Scenario: Someone writes in a past view
- **WHEN** someone adds, sets, links, moves or applies a batch as of a date or as public by a date
- **THEN** each is refused and the store is unchanged

### Requirement: A move sees every fact
A move SHALL be refused while any fact in the store cannot be read, because that fact may rest on the one that moves.

#### Scenario: A move meets a fact that cannot be read
- **WHEN** someone moves a good fact while another cannot be read
- **THEN** they are told which one to fix, and nothing changes

### Requirement: A public date belongs to one value
When the value of a fact changes, its old public date MUST NOT be kept for the new value. Unless the author gives a date with it, the new value SHALL have none.

#### Scenario: A new value has no public date yet
- **GIVEN** a price of 100 that was public in March
- **WHEN** someone sets it to 200 in May and says nothing about the date
- **THEN** what was public by April is still 100, and 200 appears from the day it was recorded, unless its author gives the date

#### Scenario: The value stays and something else changes
- **GIVEN** the same price
- **WHEN** someone changes its text or its date to look again, or sets the same value
- **THEN** it keeps its public date

### Requirement: A batch understands the names of the options
A batch SHALL take `source`, `quote`, `public`, `valid_from` and `valid_until` as the options of the same names, and a source in `rests_on` as text. It MUST refuse two names for one thing, and any name it does not know.

#### Scenario: A batch uses the names of the options
- **WHEN** a batch gives a fact by the names of the options, and another gives the same by the names of the fields
- **THEN** both facts have the same content

#### Scenario: A batch says one thing twice
- **WHEN** a change gives both names of the evidence, the period or the public date
- **THEN** it is refused, nothing is written, and the message has both names

#### Scenario: A quote has no clear source
- **WHEN** a change gives a quote without a source, or with two
- **THEN** it is refused and told what to do

### Requirement: Factkeep's own names are not taken
A change that uses a name of Factkeep's own that this version does not know MUST be refused, also when it is only tried. Moving a fact into or out of `sys` MUST be refused.

#### Scenario: A reserved name is only tried
- **WHEN** someone tries to add, set or move to a name that is reserved and not known, without writing
- **THEN** each is refused as the real change is

#### Scenario: A fact would cross the border of sys
- **WHEN** someone moves a fact to `sys/reviews/a` or to `sys`, or a review to `team/a`
- **THEN** both are refused, the error says that `sys` is reserved, and nothing changes

### Requirement: Tasks are left to the team
A change to a task or a lock as if it were a plain fact MUST be refused, also when it is only tried.

#### Scenario: Someone changes a task as a fact
- **WHEN** someone adds or changes a fact below `sys/tasks/` or `sys/locks/`
- **THEN** it is refused, the error says how tasks change, and nothing is written
