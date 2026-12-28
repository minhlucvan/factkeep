# Spec Delta

## ADDED Requirements

### Requirement: The tools are made from the same types
The shape of what a tool takes SHALL be made from the type that reads it. Each tool that changes something MUST be one or more of the described actions and give their refusals. All tools together SHALL stay below 10,000 characters.

#### Scenario: A field of a tool changes
- **WHEN** a field is added to the type that a tool reads, or its name changes
- **THEN** the list of the tools shows it without another change, and a check says if the list has become too long

#### Scenario: Tools keep what agents know
- **WHEN** the tools are made in the new way for the first time
- **THEN** their names, fields, needed fields, choices and words are the same as before
