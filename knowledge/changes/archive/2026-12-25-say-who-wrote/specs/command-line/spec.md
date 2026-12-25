# Spec Delta

## ADDED Requirements

### Requirement: The writer comes from the environment
A change SHALL name its writer from `FACTKEEP_AGENT`, `FACTKEEP_MODEL`, `FACTKEEP_SESSION` and `FACTKEEP_PERSON`, else from what the agent's own program sets. The command MUST NOT look for a person's name, address or account by itself.

#### Scenario: An agent writes without naming itself
- **GIVEN** a program that sets `AI_AGENT`
- **WHEN** it adds a fact
- **THEN** the fact shows that agent, and `FACTKEEP_AGENT` wins if both are set

#### Scenario: A given name cannot be used
- **WHEN** `FACTKEEP_AGENT` holds a line break
- **THEN** the command stops before it does anything, and the message names the variable
