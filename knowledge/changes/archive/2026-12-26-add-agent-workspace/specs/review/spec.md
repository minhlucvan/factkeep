# review

## ADDED Requirements

### Requirement: A decision can be seen
An answer about a fact SHALL say who approved or refused the version that it shows. A review SHALL list a refused version as refused, with the words of the person if there are any, and not as waiting for a decision, whatever its status is, unless it is wrong or superseded. A decision MUST NOT be shown for another version, or in a past view before its date.

#### Scenario: Someone reads what was approved
- **GIVEN** a proposed fact whose version 1 a person approved
- **WHEN** someone reads or finds it
- **THEN** the answer names the person who approved it

#### Scenario: Someone reads what was refused
- **GIVEN** a fact, proposed or supported, whose newest version a person refused, saying why
- **WHEN** someone reads it or runs a check
- **THEN** both say who refused it and why, and the next proposed version waits for a decision again
