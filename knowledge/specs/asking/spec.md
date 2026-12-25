# asking Specification

## Purpose

What people and agents can ask of the facts in any store, and what every answer promises, so that nobody relies on a fact without seeing that it needs attention.

## Requirements

### Requirement: Every question uses one view
A question SHALL be asked of the latest facts, as of a date, or as public by a date, and the whole answer MUST come from that view. Whoever holds a past view MUST NOT be able to reach another view through it.

#### Scenario: A question is asked as of a date
- **GIVEN** `spend` was 1 in March and 2 in May, and `pace` was added in May
- **WHEN** someone gets, finds, explains, lists the history and reviews as of April
- **THEN** every answer holds version 1 of `spend` and nothing about `pace`

#### Scenario: A question is asked of what was public
- **GIVEN** `team/pace` rests on `outside/spend`, which became public in May
- **WHEN** someone searches `team` as public by April, and then by June
- **THEN** the first answer is empty and the second holds `team/pace` only

#### Scenario: Someone tries to leave a past view
- **GIVEN** facts opened as of April
- **WHEN** someone asks them for the latest view
- **THEN** it is refused

### Requirement: An answer comes from one moment
An answer that takes several reads SHALL hold only facts that were in the store together. If the store does not stay still, the question MUST be refused and never answered with a mixture.

#### Scenario: Facts change while they are read
- **GIVEN** `a`, and another agent that changes `a` and adds `b` in one commit
- **WHEN** that commit lands while someone is finding facts
- **THEN** the answer holds the old `a` alone, or the new `a` with `b`, and never the new `a` alone

#### Scenario: The store never stays still
- **WHEN** another agent writes between every two reads
- **THEN** the question ends with an error that says to try again

### Requirement: An answer says what needs attention
Every fact in an answer SHALL come with the reasons it needs attention, also when the cause lies outside the scope that was asked. In a past view, dates SHALL be judged on the date of the view.

#### Scenario: A stale fact is read
- **GIVEN** `team/pace` rests on version 1 of `outside/spend`, which is now at version 2
- **WHEN** someone gets `team/pace`, or searches `team`
- **THEN** the fact comes with the reason that `outside/spend` moved

### Requirement: Facts are found by words
A search SHALL return the facts whose key, value, text or evidence hold every word, without regard to case or accents, in key order. It SHALL accept a scope, a status and a kind.

#### Scenario: Words are typed without accents
- **GIVEN** a fact whose text says "Đà Nẵng" and one that says "Café"
- **WHEN** someone searches `da nang`, and then `CAFÉ`
- **THEN** each search finds its fact

#### Scenario: One word is missing
- **WHEN** a fact holds one of two words
- **THEN** it is not found

#### Scenario: A search is narrowed
- **WHEN** someone searches with a scope, a status or a kind
- **THEN** only facts that fit all of them are returned, and the status `stale` also finds facts whose sources moved

#### Scenario: There are more facts than asked for
- **GIVEN** more facts than one page of a store
- **WHEN** someone searches with a limit, each time after the last key of the answer before
- **THEN** each answer says how many there are and where to go on, and together they hold every fact once

### Requirement: A fact can be explained
An explanation SHALL show the versions a fact was built from at every step, the version each has now, their evidence, and which facts rest on it.

#### Scenario: A fact is explained
- **GIVEN** `alert` rests on `pace`, which rests on version 1 of `spend`, now at version 2
- **WHEN** someone explains `pace`
- **THEN** they see the value and evidence of version 1 of `spend`, that it is now at version 2, and that `alert` rests on `pace`

#### Scenario: An explanation meets a loop
- **GIVEN** two facts that rest on each other
- **WHEN** someone explains one of them
- **THEN** the answer ends and shows the sources of each version once

### Requirement: The versions of a fact are listed
A history SHALL list the versions of a fact that its view may show, oldest first.

#### Scenario: Some versions were public
- **GIVEN** three versions of `spend`, public in January, March and May
- **WHEN** someone lists its history as public by April
- **THEN** they get the first two versions

### Requirement: Dates to look again are listed ahead of time
A list of due facts SHALL hold only facts whose date to look again has come, or comes within the days asked.

#### Scenario: A fact is due soon
- **GIVEN** a fact due in ten days
- **WHEN** someone asks what is due now, and then within 14 days
- **THEN** only the second answer holds it

### Requirement: One bad fact does not stop the rest
If the store holds a fact that cannot be read, an answer SHALL use every fact that can, and SHALL name each one that cannot, with the reason. An answer MUST NOT treat it as missing without saying so.

#### Scenario: A search meets a fact that cannot be read
- **GIVEN** good facts and one that cannot be read
- **WHEN** someone searches, explains a good fact or lists what is due
- **THEN** they get the good facts, and the bad one by name with what to fix

#### Scenario: The bad fact itself is asked for
- **WHEN** someone gets or explains the fact that cannot be read
- **THEN** it is an error that says what to fix, not a missing fact

#### Scenario: A public view meets a fact that cannot be read
- **WHEN** someone asks what was public by a date
- **THEN** they are refused and told to run a check, and the refusal does not name the fact

### Requirement: Facts are found by their writer
A search SHALL be able to return only facts whose shown version was written by a given agent, model, session or person. Part of a name is enough, and case and accents do not matter.

#### Scenario: The facts of one agent are wanted
- **GIVEN** facts by two agents, one of which changed a fact of the other
- **WHEN** someone searches for one of them by part of its name
- **THEN** they get the facts whose shown version that agent wrote, and no others

### Requirement: Many facts can be read at once
Getting without a key SHALL give every fact of the view, and a key with a slash at the end SHALL mean that key and everything below it, wherever a scope is taken. An answer of more than 50 facts from a folder MUST be refused with the command that lists them, and MUST NOT be cut off without a word.

#### Scenario: Everything is wanted
- **WHEN** someone gets without a key
- **THEN** every fact comes in full with their number, and an empty store gives an empty answer

#### Scenario: A folder of keys is wanted
- **GIVEN** facts `birch/price`, `birch/seats` and `birchwood`
- **WHEN** someone gets `birch/`, or gives `birch/` as a scope to find, check or list what is due
- **THEN** the answer is about the two facts below `birch` only

#### Scenario: A folder overlaps with a key
- **WHEN** someone gets a folder, a key in it, a key without a fact and an empty folder
- **THEN** each fact comes once, and the missing key and folder are named

#### Scenario: A folder holds too many facts
- **GIVEN** 51 facts below `many`
- **WHEN** someone gets `many/`
- **THEN** it is refused, and the command that it names lists them

#### Scenario: A folder holds a fact that cannot be read
- **GIVEN** a vault with a good and a bad note
- **WHEN** someone gets everything, and then everything and the bad fact by its key
- **THEN** the first answer has the good fact and names the bad one, and the second is refused

### Requirement: What Factkeep keeps for itself stays out of the way
A search, a check, a list of due facts and a reading of every fact SHALL leave out what Factkeep keeps in its own places, such as `sys/reviews/` and `sys/tasks/`, unless the scope names it. A fact that someone else put below `sys/` SHALL be shown like all others.

#### Scenario: The store also holds tasks
- **GIVEN** a store with one fact of a person and one below `sys/tasks/`, both in need of attention
- **WHEN** someone searches, checks, asks what is due or reads all facts without a scope
- **THEN** they get only the fact of the person, and with the scope `sys` they get the other
