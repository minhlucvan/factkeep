# mcp-over-http

## ADDED Requirements

### Requirement: What a task works from says what was decided
`read` and the inputs of a claimed task SHALL say whether a person approved or refused exactly the version that they show, who it was, and the words that came with it. They MUST NOT take a decision about another version, or one that no person made, for it.

#### Scenario: An agent claims a task with an approved input
- **GIVEN** a task with two inputs, a price that a person approved and a note that nobody decided about
- **WHEN** an agent claims it
- **THEN** the price has the approval with the name of the person, and the note has none

#### Scenario: An agent reads an older version
- **GIVEN** a document whose version 1 is approved and whose version 2 is refused
- **WHEN** an agent reads each of them
- **THEN** the first answer has the approval, and the second the refusal with its reason

#### Scenario: An approval cannot be read from elsewhere
- **GIVEN** two workspaces with a document of the same key, approved in only one of them
- **WHEN** an agent of the other workspace reads its own
- **THEN** the answer has no approval
