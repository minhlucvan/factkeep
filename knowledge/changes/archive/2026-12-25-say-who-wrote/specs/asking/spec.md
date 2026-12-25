# Spec Delta

## ADDED Requirements

### Requirement: Facts are found by their writer
A search SHALL be able to return only facts whose shown version was written by a given agent, model, session or person. Part of a name is enough, and case and accents do not matter.

#### Scenario: The facts of one agent are wanted
- **GIVEN** facts by two agents, one of which changed a fact of the other
- **WHEN** someone searches for one of them by part of its name
- **THEN** they get the facts whose shown version that agent wrote, and no others
