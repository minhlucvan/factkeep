# Spec Delta

## ADDED Requirements

### Requirement: Numbers come back exactly
A store SHALL return every whole number and every fraction exactly as it was written.

#### Scenario: Numbers have many digits
- **WHEN** an agent commits the largest and smallest whole numbers and fractions that are hard to round
- **THEN** every one comes back exactly

### Requirement: A value has at most 64 levels
A store SHALL accept a value with up to 64 lists or objects inside each other. It MUST refuse a deeper one and name its key, because some storage could write it and never read it again.

#### Scenario: A value is nested too deeply
- **WHEN** one commit holds a simple fact and a value with 65 lists inside each other
- **THEN** it is refused, the error names the deep fact, and nothing is written

#### Scenario: A value is as deep as allowed
- **WHEN** an agent commits a value with 64 lists or objects inside each other
- **THEN** it comes back exactly
