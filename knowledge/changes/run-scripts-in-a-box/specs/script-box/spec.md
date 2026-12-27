# Spec Delta

## Purpose

How small scripts work on facts without being able to reach anything else, so that people and agents can use them in many places without risk for a computer or another space.

## ADDED Requirements

### Requirement: A script gets values and gives values
A script SHALL be one function that gets one value and gives one value. It MUST have no way to a file, the network, a program, the environment, a key or a store.

#### Scenario: A sum by month
- **GIVEN** a script that adds up the orders of each month
- **WHEN** it gets 200 orders
- **THEN** it gives one row for each month, and the store has no new version

#### Scenario: A script tries to get out
- **WHEN** a script tries to read a file, open an address, load a module, or read the environment
- **THEN** each attempt ends with an error that says that this does not exist in the box

### Requirement: The same input gives the same answer
The answer of a script SHALL depend only on its text, its input and the version of the box. The time and a start value for chance MUST be a part of the input, if a script needs them.

#### Scenario: A script asks for the time
- **WHEN** a script calls `Date.now()` or `Math.random()`
- **THEN** it ends with an error that says to ask for `now` or `seed` in its input

#### Scenario: Twice on two computers
- **WHEN** the same script gets the same input on two kinds of computer
- **THEN** both answers are the same, byte for byte, and both used the same number of steps

### Requirement: A script has limits that it cannot pass
A script SHALL end when it passes its limit for steps, memory, depth, input, output or time. The error MUST name the limit. Nothing of its answer SHALL be kept.

#### Scenario: A script never ends
- **WHEN** a script runs in a circle, also inside a built-in function or after it caught an error
- **THEN** it ends at its limit, and the next question is answered as fast as before

#### Scenario: A script takes all memory
- **WHEN** a script makes a list that grows without end
- **THEN** it ends at its limit, and the memory of the server is as before

#### Scenario: The time was up, not the steps
- **GIVEN** a busy computer on which a script passes its time but not its steps
- **WHEN** someone asks again later
- **THEN** it runs again, because an end by time is no answer that is kept

### Requirement: A broken box harms no store
Scripts SHALL run in a process that opened no store and has no key. If that process ends, the server MUST go on, and the question MUST say that it can be asked again.

#### Scenario: The process is killed
- **GIVEN** a script that runs for one space
- **WHEN** its process is killed
- **THEN** that question ends with an error, every other request is answered, and a new process is there

#### Scenario: Two spaces
- **GIVEN** a script of one space that left something in every place it can write to
- **WHEN** a script of another space runs next
- **THEN** it finds nothing of it

### Requirement: A script sees only what its asker may read
The input SHALL hold only facts that whoever asked may read, in the view of the question. What is stored from its answer MUST rest on facts that were in the input.

#### Scenario: A past view
- **GIVEN** a question as of April
- **WHEN** a script adds up prices
- **THEN** no price that was recorded in May is in the input

#### Scenario: An answer names a fact that it did not get
- **WHEN** a script says that its result rests on `staff/pay`, which was not in its input
- **THEN** the answer is refused, and the error names that key

### Requirement: Asking needs no yes, deciding does
Whoever may work SHALL be able to use a new script in a question that stores nothing. A script that a mandate, a source, a trigger, a playbook or a tool uses MUST be a part of something that a person approved, at that version. The one exception is an update that `script-upkeep` allows for cleaning and extracting.

#### Scenario: An agent writes a script
- **WHEN** an agent asks a question with a script that it has just written
- **THEN** it gets the answer at once, and nothing waits for a person

#### Scenario: The script of a check changes
- **GIVEN** a mandate that uses version 1 of a script
- **WHEN** an agent hands in version 2
- **THEN** version 1 goes on checking until a person approves version 2

#### Scenario: Someone who only reads
- **WHEN** a caller with the role `read` asks with a script of its own
- **THEN** it is refused, and the message names the role that it needs

### Requirement: One shape for every place
A script SHALL have the same form in every place, and each place SHALL say which answers it takes. Another answer MUST be refused, and MUST NOT count as a yes.

#### Scenario: A check answers with something else
- **GIVEN** a mandate whose script must say yes, no or unsure
- **WHEN** it gives a number, nothing, or fails
- **THEN** the change waits for a person, with the reason

#### Scenario: Cleaning keeps the original
- **GIVEN** an item that says "4,00 EUR " and a script that cleans it
- **WHEN** a fact is made from the clean value
- **THEN** its quote is the exact text of the item, and the version of the script stands beside it

### Requirement: Numbers are not changed in silence
A number that a script cannot hold exactly SHALL reach it as text, and the script MUST be told which fields these are. An answer with a number that is not finite MUST be refused.

#### Scenario: A very long number
- **GIVEN** a fact with the number 9007199254740993
- **WHEN** a script gives it back unchanged
- **THEN** the last digit is still 3

### Requirement: Text in the input gives no orders
A script SHALL get facts and items as values only. Nothing in them MUST run as code.

#### Scenario: A fact holds code
- **WHEN** a fact holds the text of a script, and a script calls `eval` on it
- **THEN** it ends with an error that says that code cannot be made from text here
