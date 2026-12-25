# Spec Delta

## ADDED Requirements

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
