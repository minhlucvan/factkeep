# Spec Delta

## Purpose

What search by meaning adds, what it may never do, and what happens without it. It is built only if the test in the design says so.

## ADDED Requirements

### Requirement: Search by meaning is a choice
Search by meaning SHALL be off until a person who looks after the server names the program that makes the vectors. No text MUST be sent anywhere before that.

#### Scenario: Nobody chose it
- **WHEN** someone saves pages and searches on a new server
- **THEN** no text is sent to any program, and the search answers by words

#### Scenario: Text would leave the computer
- **WHEN** someone names an address on another computer without saying that text may leave
- **THEN** it is refused, and the refusal says what would be sent and how to allow it

### Requirement: Meaning adds hits and never changes their state
A hit by meaning SHALL say that it was found so, and MUST keep every filter, right and state of the search by words.

#### Scenario: Other words for the same
- **GIVEN** an approved page that says "time off after a birth"
- **WHEN** someone searches for "parental leave" with search by meaning
- **THEN** it can be found, and says that it was found by meaning

#### Scenario: A stale page fits perfectly
- **WHEN** a stale page is the nearest by meaning
- **THEN** the hit says that it is stale and why

#### Scenario: A filter leaves few pages
- **GIVEN** 10,000 pages, three of which are policies
- **WHEN** someone searches by meaning among policies
- **THEN** all three can be found

### Requirement: Search works without it
If the vectors are missing, behind or made by another model, a search SHALL answer by words and SHALL say so. Vectors of two models MUST NOT be compared.

#### Scenario: The program does not answer
- **WHEN** the program that makes vectors is away
- **THEN** the search answers by words within its usual time, and says that meaning was not used

#### Scenario: The model changes
- **WHEN** a person names another model
- **THEN** the old vectors answer until all new ones are there

#### Scenario: The file is deleted
- **WHEN** someone deletes the vectors and starts the server
- **THEN** nothing that the space knows is lost, and they are made again

### Requirement: What leaves the space leaves the vectors
When a passage is no longer in a page that lists may show, its vector SHALL go too.

#### Scenario: A page goes into the trash
- **WHEN** a page goes into the trash
- **THEN** it is not found by meaning, and its vector is gone
