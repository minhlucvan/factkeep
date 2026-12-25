# Spec Delta

## ADDED Requirements

### Requirement: Factkeep has names of its own
A value that is an object with one single name starting with `_`, the key `sys` and every key below it belong to Factkeep. Every store SHALL accept the ones it knows and MUST refuse to write any other. The error SHALL say what is reserved and what to do instead.

#### Scenario: A value has a name that is not known
- **WHEN** one commit holds a simple fact and a value with the single name `_later`
- **THEN** it is refused, the error names the fact and `_later`, and nothing is written

#### Scenario: A key is in a place that is not known
- **WHEN** one commit holds a simple fact and a fact `sys/later/a` or `sys`
- **THEN** it is refused, the error names that key, and nothing is written

#### Scenario: A known name is written
- **WHEN** an artifact is written, a review of it below `sys/reviews/`, a task below `sys/tasks/` and a lock below `sys/locks/`
- **THEN** all come back exactly

#### Scenario: Data only looks reserved
- **WHEN** values have a `_name` beside another name or deeper inside, and keys are `system/a` and `team/sys/a`
- **THEN** all are written and come back exactly

### Requirement: Reserved names never stop reading
A store SHALL read a fact with a name that it would refuse to write, and return it as ordinary data.

#### Scenario: A stored fact already has a reserved name
- **GIVEN** storage that already holds facts `sys` and `sys/notes/a` and a value with the single name `_later`
- **WHEN** someone lists, reads and corrects facts
- **THEN** all are shown as they are, other facts can be written, and only a write to these is refused
