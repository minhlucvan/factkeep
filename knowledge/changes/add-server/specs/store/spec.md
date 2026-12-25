# Spec Delta

## ADDED Requirements

### Requirement: A store can be spoken to from afar
The requests, answers and refusals of a store SHALL have one form as JSON, from which each comes back exactly.

#### Scenario: A refusal crosses the wire
- **WHEN** any refusal of a store is written as JSON and read again
- **THEN** it is the same refusal, with the same key and versions
