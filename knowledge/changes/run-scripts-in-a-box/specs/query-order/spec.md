# Spec Delta

## Purpose

How a question over many facts is answered with as little work as possible, so that many agents can ask without slowing each other or the people.

## ADDED Requirements

### Requirement: The order never changes the answer
A query SHALL say what is wanted: where to look, conditions, fields, groups, sums, a script, an order and a limit. Factkeep chooses the order of the work. The answer MUST be the same as if each step had run over everything, in the order in which it was written.

#### Scenario: A condition stands after a script
- **GIVEN** a query whose condition stands after a script, and is about a field that the script did not make or change
- **WHEN** it runs
- **THEN** the answer is that of the written order, and the script got only the facts that meet the condition

#### Scenario: The script makes that field
- **GIVEN** a query with a condition about a field that its script makes
- **WHEN** it runs
- **THEN** the condition is looked at after the script

#### Scenario: Invented questions
- **WHEN** 1,000 invented queries run in the chosen order and in the written one
- **THEN** each pair of answers is the same

### Requirement: Cheap work comes first
A query SHALL look for a kept answer first, then narrow by view, scope and rights, then by built-in conditions, then take only the fields it needs, then do built-in sums, and only then run a script. A script MUST NOT get a fact or a field that the query already ruled out.

#### Scenario: One month of many
- **GIVEN** 10,000 orders, 200 of them in May
- **WHEN** someone asks for the sum of May by a script
- **THEN** the script gets 200 orders, and only the fields that the query names

#### Scenario: No script is needed
- **WHEN** a query asks for a count, a sum, the smallest or the largest by group
- **THEN** no script starts

#### Scenario: A limit is enough
- **GIVEN** a query for any 5 facts that a script accepts, one by one
- **WHEN** the first part holds 5
- **THEN** no further part is given to the script

### Requirement: An answer is used again while it holds
An answer SHALL be kept with the script, the versions of its input, the view and the version of the box. It MUST be used again only if all are the same, and only inside the same space for someone who may read all of the input.

#### Scenario: Ten agents ask the same
- **WHEN** ten agents ask the same question at the same moment
- **THEN** the script runs once, and all ten get the answer

#### Scenario: One fact changed
- **GIVEN** a script that looks at each of 1,000 facts alone
- **WHEN** one of them gets a new version and the question is asked again
- **THEN** the script runs for that one

#### Scenario: A fact changed under a sum
- **GIVEN** a kept answer of a script that needs all facts together
- **WHEN** one of them changes
- **THEN** the kept answer is not used

#### Scenario: Another space asks the same
- **GIVEN** two spaces with the same script and the same facts
- **WHEN** the second asks
- **THEN** it gets an answer of its own, and nothing tells it that the first one asked

### Requirement: People come before routines
Work with scripts SHALL have its own places, apart from ordinary requests. A person who waits goes first, then an agent who waits, then mandates, then what runs by itself. No space MUST take all places, and what waits longest MUST get its turn.

#### Scenario: A night of routines
- **GIVEN** 500 scripts of routines that wait
- **WHEN** a person asks a question with a script
- **THEN** it is the next one to run

#### Scenario: One space is busy
- **GIVEN** a space that asks for more scripts than there are places
- **WHEN** another space asks for one
- **THEN** it runs without waiting for all of the first

#### Scenario: Pages stay quick
- **WHEN** every place for scripts is taken
- **THEN** pages, reading and writing of facts are as fast as with none

### Requirement: A space has a share for each day
A space SHALL have a limit of steps for each day. Close to it, what runs by itself waits first. At the limit, a question says so and when it goes on. Mandates MUST then send their changes to a person, and MUST NOT accept them unchecked.

#### Scenario: The share is used up
- **GIVEN** a space that used up its steps for the day
- **WHEN** a mandate would check a change by a script
- **THEN** the change waits for a person, and the reason names the limit

### Requirement: The cost can be seen before and after
A query SHALL be able to say its order without running a script: each step, how many facts go in, and whether an answer is kept. After a run it SHALL say how many facts were read, how many went to the script, and the steps used.

#### Scenario: Someone looks first
- **WHEN** someone asks for the order of a query
- **THEN** no script runs, and the answer names the step that costs most and how to make it smaller

#### Scenario: A script does what a rule can
- **GIVEN** a query whose script gets every fact of a scope because it has no condition
- **WHEN** it has run
- **THEN** the answer says so, and shows how a condition is written
