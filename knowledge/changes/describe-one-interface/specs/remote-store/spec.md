# Spec Delta

## ADDED Requirements

### Requirement: A lost answer is asked for again
A command that changes something on a server SHALL send a number of its own with it. If no answer comes, it SHALL send the same change with the same number again, a few times. It MUST NOT tell a person to look for themselves before that.

#### Scenario: The line breaks after the change
- **GIVEN** a line that breaks after the server has done a change and before the answer arrives
- **WHEN** a command makes this change
- **THEN** it ends well, and the change is there once

#### Scenario: The line stays broken
- **WHEN** no answer comes to any of the tries
- **THEN** the command says that the change may be there, what to look at, and that typing it again makes a new one
