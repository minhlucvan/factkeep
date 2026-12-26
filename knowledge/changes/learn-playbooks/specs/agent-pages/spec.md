# Spec Delta

## ADDED Requirements

### Requirement: The text shows what agents learned
The page of the playbooks SHALL have a text at the same address, with the same playbooks, words, records and names. The texts of the board and of a result SHALL say which results are in doubt and because of which playbook.

#### Scenario: An agent looks up what was learned in a scope
- **GIVEN** an approved playbook in `prices`, and one that another agent proposed
- **WHEN** an agent reads the playbooks of `prices`
- **THEN** it reads the words of both, who gets each, and how often each helped

#### Scenario: An agent reads about a result in doubt
- **GIVEN** a result whose playbook was refused
- **WHEN** an agent reads the board and the result
- **THEN** both name the playbook and its version
