# Spec Delta

## ADDED Requirements

### Requirement: An agent is told about reserved names
The `write` tool SHALL refuse a name of Factkeep's own that this version does not know, with and without `dry_run`, and say what to do instead.

#### Scenario: An agent writes a reserved name
- **WHEN** an agent writes a value with the single name `_later`, or a key `sys/later/a`
- **THEN** it is refused as invalid with that advice, and nothing is written
