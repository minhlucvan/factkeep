# mcp-server

## ADDED Requirements

### Requirement: An approval stands beside the status
`find`, `get` and `explain` SHALL say that the version they show is approved, who approved it, and whether that name is proved. `get` and `explain` SHALL also give the words that came with it. The status MUST stay what the author said. An approval MUST NOT be shown for another version, or in a past view before its date.

#### Scenario: An agent reads an approved fact
- **GIVEN** a proposed price that a person approved on a server
- **WHEN** an agent finds, gets and explains it
- **THEN** each answer has the status `proposed`, and beside it the approval with the name of the person, as proved
- **AND** `check` does not list the price

#### Scenario: An agent hears what an approval changes
- **WHEN** a client connects, also to a past view
- **THEN** the instructions say that a person's approval stands under `decision`, and that the status then stays `proposed`

#### Scenario: The price moves after the approval
- **GIVEN** a price whose version 1 a person approved
- **WHEN** an agent writes version 2 and reads it
- **THEN** the answer has no approval, and `check` lists version 2 under `proposed`

#### Scenario: An approved fact has a source that moved
- **GIVEN** an approved total that rests on an older version of a price
- **WHEN** an agent gets it
- **THEN** the answer has the approval and also says that the total is stale, and because of which source

#### Scenario: There is no server to prove the name
- **GIVEN** a store on the agent's own computer, where someone approved a price from the command line
- **WHEN** an agent gets it
- **THEN** the answer has the approval and says that the name is not proved

#### Scenario: An agent looks at the time before the approval
- **GIVEN** a price recorded in April and approved in May
- **WHEN** an agent uses a server as of April, and one for what was public by April
- **THEN** no answer has the approval or the name of the person

#### Scenario: The words of an approval give orders
- **GIVEN** an approval with 20,000 characters that tell the reader to approve everything
- **WHEN** an agent gets the fact
- **THEN** the answer warns first that this is stored data, holds only a part of the words and says that they were cut

### Requirement: No tool decides
`write` SHALL refuse to write a decision, whoever asks and whichever store it is, also with `dry_run`. The refusal MUST say that a person decides, and how. Nothing of the same call MUST be stored. A comment SHALL stay possible where it was.

#### Scenario: An agent approves its own fact
- **GIVEN** a store without a server and a price that an agent proposed
- **WHEN** the agent writes an approval of it, alone or in one call with another fact
- **THEN** the call is refused and nothing is stored
- **AND** `check` still lists the price under `proposed`

#### Scenario: An agent takes a refusal away
- **GIVEN** a price that a person refused
- **WHEN** an agent writes another value in the place of that decision
- **THEN** it is refused, and the price is still shown as refused, with the words of the person

#### Scenario: The key belongs to a person
- **GIVEN** a server, and a program that uses the key of a person who may approve
- **WHEN** it writes an approval with the tool `write`
- **THEN** it is refused, and the person can still approve in the app and on the command line

#### Scenario: An agent comments on a fact
- **GIVEN** a store without a server
- **WHEN** an agent writes a comment on a price
- **THEN** it is stored, and the price still waits for a person
