# Spec Delta

## MODIFIED Requirements

### Requirement: One page of help is enough to begin
`factkeep --help` SHALL name every command, every option for all commands, every kind and every status, SHALL show a working example of each daily command, and SHALL stay under 3,300 characters.

#### Scenario: An agent reads the help once
- **WHEN** an agent runs `factkeep --help`
- **THEN** it gets one short page with every command and option for all commands

#### Scenario: An agent follows the help
- **WHEN** an agent starts a project and types the examples of that page, those that write first
- **THEN** every one of them works

#### Scenario: The help is asked for in JSON
- **WHEN** someone asks for the help or the version with `--json`
- **THEN** standard output holds one JSON document with the same words
