# Spec Delta

## ADDED Requirements

### Requirement: The server understands the command line's words
The server SHALL take the same names in a change, and the same scopes, as the command line.

#### Scenario: An agent brings words from the command line
- **WHEN** an agent writes with `source`, `quote` and `public`, and then finds and checks with a scope that ends with a slash
- **THEN** the fact is stored with its evidence and public date, and both answers are about that folder
