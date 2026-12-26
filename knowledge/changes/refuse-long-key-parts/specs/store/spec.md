# Spec Delta

## ADDED Requirements

### Requirement: Every part of a key fits a file name
A store SHALL refuse to write a key that has more than 240 bytes between two slashes, also below `sys/`, so that a store of files can hold every fact that a database can. Such a key that a store holds already can still be read.

#### Scenario: A part of a key is too long
- **WHEN** someone writes facts, and one key has a part of 241 bytes
- **THEN** nothing is written, the error names the limit, and a part of 240 is stored

#### Scenario: A long part is there already
- **GIVEN** a store that holds a fact whose key has a part of more than 240 bytes
- **WHEN** someone reads it, lists it and asks for its history
- **THEN** they get it like every other fact, and only a write to it is refused
