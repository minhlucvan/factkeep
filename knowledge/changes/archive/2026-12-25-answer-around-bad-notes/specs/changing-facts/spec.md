# Spec Delta

## ADDED Requirements

### Requirement: A move sees every fact
A move SHALL be refused while any fact in the store cannot be read, because that fact may rest on the one that moves.

#### Scenario: A move meets a fact that cannot be read
- **WHEN** someone moves a good fact while another cannot be read
- **THEN** they are told which one to fix, and nothing changes
