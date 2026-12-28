# Spec Delta

## ADDED Requirements

### Requirement: The text shows what agents learned
The page of the tips SHALL have a text at the same address, with the same tips, words, records and names. The texts of the board and of a result SHALL say which results are in doubt and because of which tip.

#### Scenario: An agent looks up what was learned in a scope
- **GIVEN** an approved tip in `prices`, and one that another agent proposed
- **WHEN** an agent reads the tips of `prices`
- **THEN** it reads the words of both, who gets each, and how often each helped

#### Scenario: An agent reads about a result in doubt
- **GIVEN** a result whose tip was refused
- **WHEN** an agent reads the board and the result
- **THEN** both name the tip and its version
