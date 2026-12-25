# Spec Delta

## MODIFIED Requirements

### Requirement: What Factkeep keeps for itself stays out of the way
A search, a check, a list of due facts and a reading of every fact SHALL leave out what Factkeep keeps in its own places, such as `sys/reviews/` and `sys/tasks/`, unless the scope names it. A fact that someone else put below `sys/` SHALL be shown like all others.

#### Scenario: The store also holds tasks
- **GIVEN** a store with one fact of a person and one below `sys/tasks/`, both in need of attention
- **WHEN** someone searches, checks, asks what is due or reads all facts without a scope
- **THEN** they get only the fact of the person, and with the scope `sys` they get the other
