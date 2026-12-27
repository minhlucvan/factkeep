# Spec Delta

## ADDED Requirements

### Requirement: An agent tries something with the tools that are there
An agent over MCP SHALL be able to begin a suggestion and to name what it hands in as a result of one, with `push`. The list of tools MUST stay below its limit, and no tool is added.

#### Scenario: An agent suggests and hands in a result
- **WHEN** an agent pushes with a suggestion, and in its next task pushes a document that it names as a result
- **THEN** the suggestion has that result, and the answers name the suggestion and how many results it still needs

#### Scenario: The push is written and the suggestion is refused
- **WHEN** an agent pushes a good document with a suggestion for words that are not on the page
- **THEN** the document is written, and the answer says that only the suggestion was refused, and why
