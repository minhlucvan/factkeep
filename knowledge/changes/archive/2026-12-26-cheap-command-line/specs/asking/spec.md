# Spec Delta

## ADDED Requirements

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
