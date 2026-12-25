# Spec Delta

## ADDED Requirements

### Requirement: Tasks are left to the team
A change to a task or a lock as if it were a plain fact MUST be refused, also when it is only tried.

#### Scenario: Someone changes a task as a fact
- **WHEN** someone adds or changes a fact below `sys/tasks/` or `sys/locks/`
- **THEN** it is refused, the error says how tasks change, and nothing is written
