# mcp-over-http

## ADDED Requirements

### Requirement: A document needs no task
`push` SHALL take documents and facts without a claim from every key that may work. They SHALL be proposed and wait for a person. The end of a task and the playbooks that were used SHALL need the claim. The limit on the size of the tools MUST stay as it is.

#### Scenario: The tasks are in another program
- **GIVEN** an agent whose tasks come from elsewhere, and that has never claimed one here
- **WHEN** it pushes a report that rests on `price/hosting`, with a note that names its ticket
- **THEN** the report is stored as proposed, rests on the version of the price that is the newest now, and shows the note
- **AND** it waits for a person on the board, and no task was made

#### Scenario: A person approves it
- **GIVEN** a report that was handed in without a task
- **WHEN** a person approves it, and later the price moves
- **THEN** the report was approved like any other, and is now stale because of the price

#### Scenario: A document and its facts
- **WHEN** an agent pushes a fact and a report that rests on this new fact, without a task
- **THEN** both are written in one commit, or neither

#### Scenario: A reader tries it
- **WHEN** a key with `read` lists the tools and calls `push` anyway
- **THEN** the tool is not listed, and the call is refused

#### Scenario: The key belongs to a person
- **WHEN** a program with the key of a person who may approve pushes a report without a task
- **THEN** the report still waits for a decision

#### Scenario: An agent ends a task that it does not name
- **WHEN** an agent pushes without a claim and says that it is done
- **THEN** nothing is written, and the refusal asks for the claim
