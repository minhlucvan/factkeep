# Spec Delta

## MODIFIED Requirements

### Requirement: A person gives a task its place
A new task SHALL take a scope. The app writes work in one line and does not ask for a scope. Asking for a task again SHALL keep its scope.

#### Scenario: A task with a scope is asked for again
- **GIVEN** a finished task with the scope `prices`
- **WHEN** a person asks for it again and changes nothing
- **THEN** the new task has the scope `prices`

#### Scenario: A scope is not allowed
- **WHEN** a program asks for a task with the scope `sys/reviews`, with the key of a person
- **THEN** it gets the reason, and no task is made
