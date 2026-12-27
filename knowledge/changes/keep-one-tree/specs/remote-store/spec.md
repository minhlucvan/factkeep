# Spec Delta

## ADDED Requirements

### Requirement: Both sides know what an entry is
A server and a program SHALL say which protocol they speak. If one of them does not know entries, the other MUST refuse with what to do, before anything is written.

#### Scenario: An older program meets a new server
- **WHEN** it reads or writes
- **THEN** it is told to update, and nothing is stored
